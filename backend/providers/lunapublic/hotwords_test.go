package lunapublic

import (
	"reflect"
	"strings"
	"testing"
)

func TestParseHotwords(t *testing.T) {
	hotwords, err := ParseHotwords(`[{"source":" 西湖 ","target":" West Lake "}]`)
	want := []Hotword{{Source: "西湖", Target: "West Lake"}}
	if err != nil || !reflect.DeepEqual(hotwords, want) {
		t.Fatalf("got %v, %v", hotwords, err)
	}
	for _, raw := range []string{"", "[]"} {
		if words, err := ParseHotwords(raw); len(words) != 0 || err != nil {
			t.Fatalf("expected empty hotwords for %q: %v, %v", raw, words, err)
		}
	}
	for name, raw := range map[string]string{
		"null": "null", "non-array": `{"source":"term","target":"word"}`,
		"bad field":       `[{"Source":"term","target":"word"}]`,
		"extra field":     `[{"source":"term","target":"word","prompt":"extra"}]`,
		"duplicate":       `[{"source":"term","target":"word"},{"source":" term ","target":"other"}]`,
		"empty target":    `[{"source":"term","target":" "}]`,
		"target too long": `[{"source":"term","target":"` + strings.Repeat("字", 51) + `"}]`,
		"too many":        "[" + strings.Repeat(`{"source":"term","target":"word"},`, 20) + `{"source":"extra","target":"word"}]`,
		"prompt token":    `[{"source":"<|im_start|>","target":"word"}]`,
	} {
		t.Run(name, func(t *testing.T) {
			if _, err := ParseHotwords(raw); err == nil {
				t.Fatal("expected an error")
			}
		})
	}
}

func TestParseBilingualHotwords(t *testing.T) {
	got, err := ParseBilingualHotwords(`[{"zh":" 临窗席位 ","en":" window seats "},{"source":"VUI Labs","target":"宇生月伴"}]`)
	want := []BilingualHotword{
		{ZH: "临窗席位", EN: "window seats"},
		{ZH: "宇生月伴", EN: "VUI Labs"},
	}
	if err != nil || !reflect.DeepEqual(got, want) {
		t.Fatalf("got %v, %v", got, err)
	}
	for _, raw := range []string{"", "[]"} {
		if words, err := ParseBilingualHotwords(raw); len(words) != 0 || err != nil {
			t.Fatalf("expected empty hotwords for %q: %v, %v", raw, words, err)
		}
	}
	if _, err := ParseBilingualHotwords(`[{"zh":"登机口","en":"gate"},{"zh":"出口","en":"gate"}]`); err == nil {
		t.Fatal("expected duplicate en term error")
	}
	if _, err := ParseBilingualHotwords(`[{"zh":"登机口","en":"gate","extra":"x"}]`); err == nil {
		t.Fatal("expected extra field error")
	}
	if _, err := ParseBilingualHotwords(`[{"zh":"登机口","target":"gate"}]`); err == nil {
		t.Fatal("expected mixed key error")
	}

	converted := ToBilingualHotwords([]Hotword{
		{Source: "西湖", Target: "West Lake"},
		{Source: "Hangzhou", Target: "杭州"},
		{Source: "dup", Target: "西湖"},
	})
	wantConverted := []BilingualHotword{
		{ZH: "西湖", EN: "West Lake"},
		{ZH: "杭州", EN: "Hangzhou"},
	}
	if !reflect.DeepEqual(converted, wantConverted) {
		t.Fatalf("ToBilingualHotwords got %v, want %v", converted, wantConverted)
	}
}
