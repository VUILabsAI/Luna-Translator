package local

import (
	"context"
	"encoding/binary"
	"errors"
)

const (
	bytesPerMS = 32 // mono PCM16 at 16 kHz
	frameBytes = 20 * bytesPerMS
)

// A small energy gate avoids sending silence for recognition. Keep 200 ms
// of pre-roll and count silence in the input timeline, even between clips.
func audible(frame []byte) bool {
	n := len(frame) / 2
	var sum int64
	for len(frame) >= 2 {
		sample := int64(int16(binary.LittleEndian.Uint16(frame)))
		sum += sample * sample
		frame = frame[2:]
	}
	return sum > int64(n)*130*130 // about -48 dBFS RMS
}

func (a Adapter) segment(ctx context.Context, audio <-chan []byte, submit func([]byte, int64, int64) error) error {
	var clip, frame []byte
	var offset int64
	var quiet int
	active := false
	flush := func() error {
		if !active {
			return nil
		}
		start := offset - int64(len(clip))
		err := submit(clip, start/bytesPerMS, (offset+bytesPerMS-1)/bytesPerMS)
		clip = nil
		active = false
		quiet = 0
		return err
	}
	push := func(b []byte) error {
		offset += int64(len(b))
		clip = append(clip, b...)
		if audible(b) {
			active = true
			quiet = 0
		} else if active {
			quiet += len(b)
		} else if len(clip) > 200*bytesPerMS {
			clip = clip[len(clip)-200*bytesPerMS:]
		}
		if quiet >= a.SilenceMS*bytesPerMS || len(clip) >= a.MaxSeconds*1000*bytesPerMS {
			return flush()
		}
		return nil
	}
	for {
		select {
		case <-ctx.Done():
			return context.Cause(ctx)
		case b, ok := <-audio:
			if !ok {
				if len(frame)%2 != 0 {
					return errors.New("incomplete PCM sample")
				}
				if len(frame) > 0 {
					if err := push(frame); err != nil {
						return err
					}
				}
				return flush()
			}
			// WebSocket messages need not line up with 20 ms frames.
			for len(b) > 0 {
				n := min(len(b), frameBytes-len(frame))
				frame = append(frame, b[:n]...)
				b = b[n:]
				if len(frame) == frameBytes {
					if err := push(frame); err != nil {
						return err
					}
					frame = frame[:0]
				}
			}
		}
	}
}
