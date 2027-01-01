package core

import (
	"bytes"
	"encoding/binary"
)

// ASRAudioPacket preserves ordering between PCM and ASR-only VAD endpoints.
// SoftEndpoint never denotes a business utterance commit.
type ASRAudioPacket struct {
	Audio        []byte
	SoftEndpoint bool
}

// PCM16WAV wraps mono, little-endian samples for recognition or replay.
func PCM16WAV(pcm []byte, rate int) []byte {
	if rate == 0 {
		rate = 24000
	}
	var b bytes.Buffer
	b.WriteString("RIFF")
	_ = binary.Write(&b, binary.LittleEndian, uint32(36+len(pcm)))
	b.WriteString("WAVEfmt ")
	for _, v := range []any{uint32(16), uint16(1), uint16(1), uint32(rate), uint32(rate * 2), uint16(2), uint16(16)} {
		_ = binary.Write(&b, binary.LittleEndian, v)
	}
	b.WriteString("data")
	_ = binary.Write(&b, binary.LittleEndian, uint32(len(pcm)))
	b.Write(pcm)
	return b.Bytes()
}
