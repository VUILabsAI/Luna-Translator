/// Validates Windows Named Pipe paths strictly so callers cannot pass regular
/// filesystem paths, directory traversals, nested leaf separators, or NUL bytes.
pub fn validate_pipe_name(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.contains('\0') {
        return Err("pipe name must not contain NUL bytes".into());
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return Err("pipe name must not contain control characters".into());
    }
    if trimmed.len() < 10 || trimmed.len() > 240 {
        return Err("pipe name length must be between 10 and 240 characters".into());
    }
    let prefix = br"\\.\pipe\";
    let bytes = trimmed.as_bytes();
    if bytes.len() <= prefix.len() || !bytes[..prefix.len()].eq_ignore_ascii_case(prefix) {
        return Err(r"pipe name must start with \\.\pipe\ and include a non-empty leaf".into());
    }
    let leaf = &trimmed[prefix.len()..];
    if leaf.trim().is_empty() || leaf == "." || leaf == ".." {
        return Err("pipe name leaf must not be empty or dot traversal".into());
    }
    if leaf.contains('\\') || leaf.contains('/') || leaf.contains("..") {
        return Err("pipe name leaf must not contain path separators or '..'".into());
    }
    Ok(trimmed.to_string())
}

/// Builds the default per-user daemon Named Pipe name from a SID or username.
pub fn default_daemon_pipe_name(sid_or_user: &str) -> String {
    let sanitized: String = sid_or_user
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let suffix = if sanitized.trim_matches('-').is_empty() {
        "default"
    } else {
        sanitized.as_str()
    };
    let mut name = format!(r"\\.\pipe\luna-community-daemon-{suffix}");
    if name.len() > 240 {
        name.truncate(240);
    }
    name
}
