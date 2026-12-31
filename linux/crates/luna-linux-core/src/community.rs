use std::time::Duration;

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::net::TcpStream;
use tokio_tungstenite::{
    connect_async_with_config,
    tungstenite::{protocol::WebSocketConfig, Message},
    MaybeTlsStream, WebSocketStream,
};
use url::Url;
use zeroize::Zeroizing;

use crate::uplink::COMMUNITY_WS_CHUNK_BYTES;

pub type WsStream = WebSocketStream<MaybeTlsStream<TcpStream>>;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum CommunityError {
    #[error("Enter an HTTPS workspace address, or http://localhost:<port> for local self-hosting.")]
    InvalidAddress,
    #[error("This server does not support the Luna community protocol (schema v1).")]
    IncompatibleServer,
    #[error("The workspace returned an unexpected response.")]
    InvalidResponse,
    #[error("{0}")]
    Server(String),
    #[error("Network error: {0}")]
    Network(String),
    #[error("Audio is unavailable. Check your Linux audio input and output devices.")]
    AudioUnavailable,
}

pub struct EndpointValidator;

impl EndpointValidator {
    /// Allows `https://` for any host and `http://` exclusively for loopback hosts
    /// (`localhost`, `127.0.0.1`, `[::1]`). Rejects embedded credentials, queries, and fragments.
    pub fn validate(address: &str) -> Result<Url, CommunityError> {
        let trimmed = address.trim();
        if trimmed.is_empty() {
            return Err(CommunityError::InvalidAddress);
        }
        let url = Url::parse(trimmed).map_err(|_| CommunityError::InvalidAddress)?;
        let scheme = url.scheme();
        if !matches!(scheme, "http" | "https") {
            return Err(CommunityError::InvalidAddress);
        }
        if !url.username().is_empty() || url.password().is_some() {
            return Err(CommunityError::InvalidAddress);
        }
        if url.query().is_some() || url.fragment().is_some() {
            return Err(CommunityError::InvalidAddress);
        }
        let host = url.host_str().ok_or(CommunityError::InvalidAddress)?;
        let normalized = host.trim_start_matches('[').trim_end_matches(']').to_ascii_lowercase();
        let is_loopback = matches!(normalized.as_str(), "localhost" | "127.0.0.1" | "::1");
        if scheme == "https" || (scheme == "http" && is_loopback) {
            Ok(url)
        } else {
            Err(CommunityError::InvalidAddress)
        }
    }

    pub fn websocket_url(base: &Url) -> Result<Url, CommunityError> {
        let mut ws_url = base.clone();
        let scheme = if base.scheme() == "https" { "wss" } else { "ws" };
        ws_url.set_scheme(scheme).map_err(|_| CommunityError::InvalidAddress)?;
        let existing = ws_url.path().trim_end_matches('/');
        let path = if existing.is_empty() {
            "/ws/translate".to_string()
        } else {
            format!("{existing}/ws/translate")
        };
        ws_url.set_path(&path);
        Ok(ws_url)
    }

    pub fn join_api_url(base: &Url, path: &str) -> Result<Url, CommunityError> {
        let mut url = base.clone();
        let existing = url.path().trim_end_matches('/');
        let rel = path.trim_start_matches('/');
        url.set_path(&format!("{existing}/{rel}"));
        Ok(url)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Provider {
    pub id: String,
    pub ready: bool,
    #[serde(default)]
    pub source_languages: Option<Vec<String>>,
    #[serde(default)]
    pub target_languages: Option<Vec<String>>,
    #[serde(default)]
    pub audio_target_languages: Option<Vec<String>>,
}

impl Provider {
    pub fn label(&self) -> &str {
        match self.id.as_str() {
            "demo" => "Simulation",
            "luna" => "Luna",
            "openai" => "OpenAI Realtime",
            "gemini" => "Gemini Live",
            "aliyun" => "Qwen LiveTranslate",
            other => other,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceConfig {
    #[serde(default)]
    pub community: Option<bool>,
    #[serde(default)]
    pub event_schema_version: Option<u32>,
    pub default_provider: String,
    pub providers: Vec<Provider>,
    pub consumer_source_languages: Vec<String>,
    pub consumer_target_languages: Vec<String>,
}

impl WorkspaceConfig {
    pub fn ready_providers(&self) -> Vec<&Provider> {
        self.providers.iter().filter(|p| p.ready).collect()
    }

    pub fn preferred_provider_id(&self) -> String {
        let ready = self.ready_providers();
        ready
            .iter()
            .find(|p| p.id == self.default_provider)
            .or_else(|| ready.first())
            .map(|p| p.id.clone())
            .unwrap_or_default()
    }

    pub fn source_languages(&self, provider_id: &str) -> &[String] {
        if let Some(list) = self
            .providers
            .iter()
            .find(|p| p.id == provider_id)
            .and_then(|p| p.source_languages.as_deref())
            .filter(|l| !l.is_empty())
        {
            return list;
        }
        &self.consumer_source_languages
    }

    pub fn target_languages(&self, provider_id: &str) -> &[String] {
        if let Some(list) = self
            .providers
            .iter()
            .find(|p| p.id == provider_id)
            .and_then(|p| p.target_languages.as_deref())
            .filter(|l| !l.is_empty())
        {
            return list;
        }
        &self.consumer_target_languages
    }

    pub fn audio_target_languages(&self, provider_id: &str) -> &[String] {
        if let Some(list) = self
            .providers
            .iter()
            .find(|p| p.id == provider_id)
            .and_then(|p| p.audio_target_languages.as_deref())
            .filter(|l| !l.is_empty())
        {
            return list;
        }
        self.target_languages(provider_id)
    }

    pub fn initial_language_pair(&self, provider_id: Option<&str>) -> (String, String) {
        let owned;
        let resolved = match provider_id {
            Some(id) => id,
            None => {
                owned = self.preferred_provider_id();
                owned.as_str()
            }
        };
        let sources = self.source_languages(resolved);
        let targets = self.target_languages(resolved);
        let source = sources.first().cloned().unwrap_or_default();
        let target = targets
            .iter()
            .find(|t| t.as_str() != source.as_str())
            .cloned()
            .unwrap_or_default();
        (source, target)
    }

    pub fn clamped_language_pair(
        &self,
        provider_id: &str,
        current_source: &str,
        current_target: &str,
    ) -> (String, String) {
        let sources = self.source_languages(provider_id);
        let targets = self.target_languages(provider_id);
        let next_source = if sources.iter().any(|s| s == current_source) {
            current_source.to_string()
        } else {
            sources.first().cloned().unwrap_or_default()
        };
        let next_target = if targets.iter().any(|t| t == current_target) && current_target != next_source {
            current_target.to_string()
        } else {
            targets
                .iter()
                .find(|t| t.as_str() != next_source.as_str())
                .cloned()
                .unwrap_or_default()
        };
        (next_source, next_target)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StreamTicket {
    pub session_id: String,
    pub provider: String,
    pub ticket: String,
    pub event_schema_version: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StartFrame {
    #[serde(rename = "type")]
    pub frame_type: &'static str,
    pub session_id: String,
    pub ticket: String,
    pub provider: String,
    pub source_language: String,
    pub target_languages: Vec<String>,
}

impl StartFrame {
    pub fn new(
        session_id: String,
        ticket: String,
        provider: String,
        source_language: String,
        target_languages: Vec<String>,
    ) -> Self {
        Self {
            frame_type: "start",
            session_id,
            ticket,
            provider,
            source_language,
            target_languages,
        }
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct StreamEvent {
    #[serde(rename = "type")]
    pub event_type: String,
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub audio: Option<String>,
    #[serde(default)]
    pub sample_rate: Option<u32>,
    #[serde(default)]
    pub error: Option<String>,
}

impl StreamEvent {
    pub fn decoded_audio(&self) -> Result<Option<Vec<u8>>, CommunityError> {
        match &self.audio {
            None => Ok(None),
            Some(b64) => BASE64
                .decode(b64)
                .map(Some)
                .map_err(|_| CommunityError::InvalidResponse),
        }
    }
}

/// A caption whose trailing words may still be revised by the server.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LiveCaption {
    pub text: String,
    #[serde(default)]
    confirmed: String,
}

impl LiveCaption {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn confirm(&mut self, text: impl Into<String>) {
        let s = text.into();
        self.confirmed = s.clone();
        self.text = s;
    }

    pub fn confirmed_prefix(&self) -> &str {
        if self.text.starts_with(&self.confirmed) {
            &self.confirmed
        } else {
            ""
        }
    }

    /// Trailing unconfirmed text, or the entire text if the server revised confirmed text.
    pub fn draft(&self) -> &str {
        if let Some(rest) = self.text.strip_prefix(&self.confirmed) {
            rest
        } else {
            &self.text
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptionStateEffect {
    None,
    PlayAudio { pcm: Vec<u8>, sample_rate: u32 },
    Finished,
    Error(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CaptionState {
    pub original: LiveCaption,
    pub translation: LiveCaption,
    pub audio_sample_rate: Option<u32>,
    pub received_audio_chunks: usize,
}

impl CaptionState {
    pub fn apply(&mut self, event: &StreamEvent) -> Result<CaptionStateEffect, CommunityError> {
        match event.event_type.as_str() {
            "source_update" => {
                if let Some(text) = &event.text {
                    self.original.text = text.clone();
                }
                Ok(CaptionStateEffect::None)
            }
            "source_done" => {
                if let Some(text) = &event.text {
                    self.original.confirm(text.clone());
                }
                Ok(CaptionStateEffect::None)
            }
            "translation_delta" => {
                if let Some(text) = &event.text {
                    self.translation.text.push_str(text);
                }
                Ok(CaptionStateEffect::None)
            }
            "translation_update" => {
                if let Some(text) = &event.text {
                    self.translation.text = text.clone();
                }
                Ok(CaptionStateEffect::None)
            }
            "translation_done" => {
                if let Some(text) = &event.text {
                    self.translation.confirm(text.clone());
                }
                Ok(CaptionStateEffect::None)
            }
            "audio_config" => {
                self.audio_sample_rate = event.sample_rate;
                Ok(CaptionStateEffect::None)
            }
            "audio" => {
                let pcm = event.decoded_audio()?.ok_or(CommunityError::InvalidResponse)?;
                let rate = self.audio_sample_rate.ok_or(CommunityError::InvalidResponse)?;
                self.received_audio_chunks += 1;
                Ok(CaptionStateEffect::PlayAudio {
                    pcm,
                    sample_rate: rate,
                })
            }
            "state" if event.state.as_deref() == Some("finished") => Ok(CaptionStateEffect::Finished),
            "error" => Ok(CaptionStateEffect::Error(
                event
                    .error
                    .clone()
                    .unwrap_or_else(|| CommunityError::InvalidResponse.to_string()),
            )),
            _ => Ok(CaptionStateEffect::None),
        }
    }
}

#[derive(Serialize)]
struct LoginRequest<'a> {
    password: &'a str,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LoginResponse {
    access_token: String,
}

#[derive(Debug, Deserialize)]
struct ProblemResponse {
    error: String,
}

#[derive(Clone)]
pub struct CommunityApi {
    base: Url,
    client: reqwest::Client,
}

impl CommunityApi {
    pub fn new(address: &str) -> Result<Self, CommunityError> {
        let base = EndpointValidator::validate(address)?;
        // Never follow redirects (matches macOS MacWorkspaceRedirectPolicy) and disable cookies.
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(15))
            .build()
            .map_err(|e| CommunityError::Network(e.to_string()))?;
        Ok(Self { base, client })
    }

    pub fn base_url(&self) -> &Url {
        &self.base
    }

    pub async fn connect(&self, password: &str) -> Result<(WorkspaceConfig, Zeroizing<String>), CommunityError> {
        let config: WorkspaceConfig = self.get_json("api/config", None).await?;
        if config.community != Some(true) || config.event_schema_version != Some(1) {
            return Err(CommunityError::IncompatibleServer);
        }
        let body = Zeroizing::new(
            serde_json::to_vec(&LoginRequest { password }).map_err(|_| CommunityError::InvalidResponse)?,
        );
        let url = EndpointValidator::join_api_url(&self.base, "api/community/login")?;
        let req = self
            .client
            .post(url)
            .header("Accept", "application/json")
            .header("Content-Type", "application/json")
            .body(body.to_vec());
        let login: LoginResponse = Self::execute_json(req).await?;
        Ok((config, Zeroizing::new(login.access_token)))
    }

    pub async fn prepare(&self, provider: &str, token: &str) -> Result<StreamTicket, CommunityError> {
        let body = serde_json::json!({ "provider": provider });
        let ticket: StreamTicket = self.post_json("api/consumer/ws/session", &body, Some(token)).await?;
        if ticket.event_schema_version != 1 || ticket.provider != provider {
            return Err(CommunityError::IncompatibleServer);
        }
        Ok(ticket)
    }

    pub async fn stream(&self) -> Result<WsStream, CommunityError> {
        let ws_url = EndpointValidator::websocket_url(&self.base)?;
        // Match macOS URLSessionWebSocketTask.maximumMessageSize = 1 MiB.
        let mut cfg = WebSocketConfig::default();
        cfg.max_message_size = Some(1 << 20);
        cfg.max_frame_size = Some(1 << 20);
        let (ws, _) = connect_async_with_config(ws_url.as_str(), Some(cfg), false)
            .await
            .map_err(|e| CommunityError::Network(e.to_string()))?;
        Ok(ws)
    }

    pub async fn send_json<T: Serialize>(socket: &mut WsStream, value: &T) -> Result<(), CommunityError> {
        let text = serde_json::to_string(value).map_err(|_| CommunityError::InvalidResponse)?;
        socket
            .send(Message::Text(text.into()))
            .await
            .map_err(|e| CommunityError::Network(e.to_string()))
    }

    pub async fn next_event(socket: &mut WsStream) -> Result<StreamEvent, CommunityError> {
        loop {
            match socket.next().await {
                Some(Ok(Message::Text(text))) => {
                    return serde_json::from_str::<StreamEvent>(text.as_ref())
                        .map_err(|_| CommunityError::InvalidResponse);
                }
                Some(Ok(Message::Binary(bytes))) => {
                    return serde_json::from_slice::<StreamEvent>(&bytes)
                        .map_err(|_| CommunityError::InvalidResponse);
                }
                Some(Ok(Message::Ping(_) | Message::Pong(_))) => continue,
                Some(Ok(Message::Close(_))) | None => {
                    return Err(CommunityError::Network("WebSocket closed unexpectedly".into()));
                }
                Some(Ok(Message::Frame(_))) => continue,
                Some(Err(e)) => return Err(CommunityError::Network(e.to_string())),
            }
        }
    }

    async fn get_json<T: for<'de> Deserialize<'de>>(
        &self,
        path: &str,
        token: Option<&str>,
    ) -> Result<T, CommunityError> {
        let url = EndpointValidator::join_api_url(&self.base, path)?;
        let mut req = self.client.get(url).header("Accept", "application/json");
        if let Some(t) = token {
            req = req.bearer_auth(t);
        }
        Self::execute_json(req).await
    }

    async fn post_json<T: for<'de> Deserialize<'de>, B: Serialize>(
        &self,
        path: &str,
        body: &B,
        token: Option<&str>,
    ) -> Result<T, CommunityError> {
        let url = EndpointValidator::join_api_url(&self.base, path)?;
        let mut req = self
            .client
            .post(url)
            .header("Accept", "application/json")
            .json(body);
        if let Some(t) = token {
            req = req.bearer_auth(t);
        }
        Self::execute_json(req).await
    }

    async fn execute_json<T: for<'de> Deserialize<'de>>(
        req: reqwest::RequestBuilder,
    ) -> Result<T, CommunityError> {
        let resp = req.send().await.map_err(|e| CommunityError::Network(e.to_string()))?;
        let status = resp.status();
        let bytes = resp.bytes().await.map_err(|e| CommunityError::Network(e.to_string()))?;
        if !status.is_success() {
            if let Ok(problem) = serde_json::from_slice::<ProblemResponse>(&bytes) {
                return Err(CommunityError::Server(problem.error));
            }
            return Err(CommunityError::InvalidResponse);
        }
        serde_json::from_slice::<T>(&bytes).map_err(|_| CommunityError::InvalidResponse)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SmokeResult {
    pub audio_sample_rate: Option<u32>,
    pub base_url: String,
    pub ok: bool,
    pub original: String,
    pub provider: String,
    pub received_audio_chunks: usize,
    pub source_language: String,
    pub target_language: String,
    pub translation: String,
}

pub struct SmokeRunner;

impl SmokeRunner {
    /// Headless end-to-end simulation session against a self-hosted community Go backend.
    /// Mirrors `macos/Sources/LunaCommunityMacCore/MacCommunityAPI.swift` (`MacSmokeRunner`).
    pub async fn run(address: &str, password: &str) -> Result<SmokeResult, CommunityError> {
        let api = CommunityApi::new(address)?;
        let (config, token) = api.connect(password).await?;
        if !config.ready_providers().iter().any(|p| p.id == "demo") {
            return Err(CommunityError::Server(
                "demo provider is not enabled on this workspace".into(),
            ));
        }
        let (source, target) = config.initial_language_pair(None);
        if source.is_empty() || target.is_empty() {
            return Err(CommunityError::IncompatibleServer);
        }
        let ticket = api.prepare("demo", &token).await?;
        let mut socket = api.stream().await?;

        let start = StartFrame::new(
            ticket.session_id,
            ticket.ticket,
            "demo".into(),
            source.clone(),
            vec![target.clone()],
        );
        CommunityApi::send_json(&mut socket, &start).await?;
        let started = CommunityApi::next_event(&mut socket).await?;
        if started.event_type == "error" {
            return Err(CommunityError::Server(
                started.error.unwrap_or_else(|| "session start failed".into()),
            ));
        }
        if started.event_type != "session_started" {
            return Err(CommunityError::InvalidResponse);
        }

        let silence = vec![0u8; COMMUNITY_WS_CHUNK_BYTES];
        for _ in 0..12 {
            socket
                .send(Message::Binary(silence.clone().into()))
                .await
                .map_err(|e| CommunityError::Network(e.to_string()))?;
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        CommunityApi::send_json(&mut socket, &serde_json::json!({ "type": "stop" })).await?;

        let mut captions = CaptionState::default();
        loop {
            let event = CommunityApi::next_event(&mut socket).await?;
            match captions.apply(&event)? {
                CaptionStateEffect::None | CaptionStateEffect::PlayAudio { .. } => continue,
                CaptionStateEffect::Finished => {
                    let _ = socket.close(None).await;
                    let ok = !captions.original.text.is_empty()
                        && !captions.translation.text.is_empty()
                        && captions.received_audio_chunks > 0;
                    return Ok(SmokeResult {
                        ok,
                        base_url: api.base_url().to_string(),
                        provider: "demo".into(),
                        source_language: source,
                        target_language: target,
                        original: captions.original.text,
                        translation: captions.translation.text,
                        audio_sample_rate: captions.audio_sample_rate,
                        received_audio_chunks: captions.received_audio_chunks,
                    });
                }
                CaptionStateEffect::Error(msg) => return Err(CommunityError::Server(msg)),
            }
        }
    }
}
