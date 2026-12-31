"""ZH<->EN Free Conversation (Bilingual) API client.

Streams a 16 kHz mono PCM16 WAV file over one WebSocket connection to
wss://simultrans.lunalabs.cn/v1/realtime/translate/bilingual, prints live
source transcripts and translated segments, and optionally saves translated
24 kHz mono float32 PCM audio per direction.

Docs: https://simultrans.lunalabs.cn/api-docs?doc=bilingual
"""
import argparse
import asyncio
import json
import os
import time
import wave
from contextlib import ExitStack
from pathlib import Path

DEFAULT_URL = 'wss://simultrans.lunalabs.cn/v1/realtime/translate/bilingual'


def update_pair(pairs, message):
    """Replace full source text per VAD segment and append translation chunks per segment."""
    vad = message['vad_id']
    event = message['type']
    if event == 'vad_started':
        pairs[vad] = dict(start_ms=message['start_ms'], source='', final=False, segments={})
    pair = pairs.setdefault(vad, dict(start_ms=message.get('start_ms', 0), source='', final=False, segments={}))
    if event in ('asr_partial', 'asr_final'):
        pair.update(source=message['text'], final=event == 'asr_final')
    elif event == 'direction':
        pair['segments'][message['segment_id']] = dict(
            direction=message['direction'], start_ms=message['start_ms'], text='')
    elif event == 'translation':
        pair['segments'][message['segment_id']]['text'] += message['text']
    elif event == 'vad_complete':
        pair.update(end_ms=message['end_ms'], error=message['error'])
    return pair


def build_start_message(mod='fast', enable_asr=True, enable_tts=False, hotwords=None):
    """Build the bilingual API start JSON payload."""
    payload = dict(action='start', mod=mod, enable_asr=bool(enable_asr), enable_tts=bool(enable_tts))
    if hotwords:
        payload['hotwords'] = hotwords
    return payload


def parse_hotwords(raw):
    """Parse optional JSON hotwords array (`[{"zh":"...","en":"..."}]`)."""
    if not raw or not raw.strip():
        return None
    data = json.loads(raw)
    if not isinstance(data, list):
        raise ValueError('--hotwords must be a JSON array')
    if len(data) > 20:
        raise ValueError('--hotwords supports at most 20 pairs')
    return data


async def send_audio(ws, recording):
    begin = time.monotonic()
    sent = 0
    while pcm := recording.readframes(2560):
        sent += len(pcm)
        await asyncio.sleep(max(0, begin + sent / 32000 - time.monotonic()))
        await ws.send(pcm)
    await ws.send('{"action":"finish"}')


async def run(args):
    from websockets.asyncio.client import connect

    key = os.environ.get('BILINGUAL_API_KEY') or os.environ.get('LUNA_API_KEY')
    if not key:
        raise RuntimeError('Set BILINGUAL_API_KEY or LUNA_API_KEY before running')
    url = os.environ.get('BILINGUAL_WS_URL', DEFAULT_URL)
    hotwords = parse_hotwords(args.hotwords)
    with wave.open(args.wav, 'rb') as recording, ExitStack() as files:
        if (recording.getframerate(), recording.getsampwidth(), recording.getnchannels()) != (16000, 2, 1):
            raise ValueError('Expected 16 kHz mono PCM16 WAV input')
        async with connect(url, additional_headers={'Authorization': 'Bearer ' + key}) as ws:
            opened = json.loads(await ws.recv())
            if opened['type'] != 'session_opened':
                raise RuntimeError(opened)
            print('session', opened['session_id'])
            start_payload = build_start_message(
                mod=args.mod,
                enable_asr=True,
                enable_tts=bool(args.audio_dir),
                hotwords=hotwords,
            )
            await ws.send(json.dumps(start_payload, ensure_ascii=False))
            start = json.loads(await ws.recv())
            if start['type'] != 'started':
                raise RuntimeError(start)
            outputs = {}
            pairs = {}
            async with asyncio.TaskGroup() as group:
                group.create_task(send_audio(ws, recording))
                while True:
                    message = json.loads(await ws.recv())
                    event = message['type']
                    label = message.get('direction', '')
                    segment = message.get('segment_id')
                    if event in ('vad_started', 'asr_partial', 'asr_final', 'direction', 'translation', 'vad_complete'):
                        pair = update_pair(pairs, message)
                        print(message['vad_id'], event, json.dumps(pair, ensure_ascii=False), flush=True)
                    elif event in ('speech_chunk', 'speech'):
                        pcm = await ws.recv()
                        if not isinstance(pcm, bytes) or len(pcm) != message['audio']['samples'] * 4:
                            raise RuntimeError('Missing binary PCM frame matching speech metadata')
                        if label not in outputs:
                            args.audio_dir.mkdir(exist_ok=True, parents=True)
                            path = args.audio_dir / (opened['session_id'] + '-' + label + '.f32le')
                            outputs[label] = files.enter_context(path.open('xb'))
                        outputs[label].write(pcm)
                    elif event == 'segment_complete' and message.get('error'):
                        print('segment', segment, message['error'])
                    elif event == 'usage':
                        print('usage', json.dumps(message, ensure_ascii=False), flush=True)
                    elif event == 'completed':
                        print('completed', message['input_audio_ms'], 'ms')
                        break
                    elif event == 'error':
                        raise RuntimeError(message['code'])


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('wav', help='Path to 16 kHz mono PCM16 WAV file')
    parser.add_argument('--mod', choices=['fast', 'slow'], default='fast', help='Latency/quality mode')
    parser.add_argument('--hotwords', default=os.environ.get('BILINGUAL_HOTWORDS', ''),
                        help='Optional JSON array of {"zh":"...","en":"..."} pairs (max 20)')
    parser.add_argument('--audio-dir', type=Path, help='Enable TTS and save 24 kHz mono f32le audio per direction')
    asyncio.run(run(parser.parse_args()))
