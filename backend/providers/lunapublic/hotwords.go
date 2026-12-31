package lunapublic

import (
	"encoding/json"
	"errors"
	"fmt"
	"strings"
	"unicode"
	"unicode/utf8"
)

type Hotword struct {
	Source string `json:"source"`
	Target string `json:"target"`
}

// BilingualHotword represents a bidirectional ZH<->EN terminology pair for the
// Luna Public Bilingual API (`wss://simultrans.lunalabs.cn/v1/realtime/translate/bilingual`).
type BilingualHotword struct {
	ZH string `json:"zh"`
	EN string `json:"en"`
}

func containsHan(s string) bool {
	return strings.ContainsFunc(s, func(r rune) bool {
		return unicode.Is(unicode.Han, r)
	})
}

func pairToZHEN(source, target string) (string, string) {
	if containsHan(source) && !containsHan(target) {
		return source, target
	}
	if containsHan(target) && !containsHan(source) {
		return target, source
	}
	return source, target
}

// ToBilingualHotwords converts single-direction hotwords into deduplicated
// bilingual zh/en pairs without failing startup when duplicates appear after mapping.
func ToBilingualHotwords(pairs []Hotword) []BilingualHotword {
	if len(pairs) == 0 {
		return nil
	}
	out := make([]BilingualHotword, 0, len(pairs))
	seenZH := make(map[string]bool, len(pairs))
	seenEN := make(map[string]bool, len(pairs))
	for _, pair := range pairs {
		zh, en := pairToZHEN(strings.TrimSpace(pair.Source), strings.TrimSpace(pair.Target))
		if !validHotwordTerm(zh) || !validHotwordTerm(en) || seenZH[zh] || seenEN[en] {
			continue
		}
		seenZH[zh] = true
		seenEN[en] = true
		out = append(out, BilingualHotword{ZH: zh, EN: en})
	}
	if len(out) == 0 {
		return nil
	}
	return out
}

// ParseBilingualHotwords accepts up to 20 JSON pairs in either `{"zh","en"}` or
// `{"source","target"}` format and validates uniqueness of both terms.
func ParseBilingualHotwords(value string) ([]BilingualHotword, error) {
	if strings.TrimSpace(value) == "" {
		return nil, nil
	}
	var pairs []map[string]string
	if err := json.Unmarshal([]byte(value), &pairs); err != nil || pairs == nil {
		return nil, errors.New("expected a JSON array containing zh/en or source/target objects")
	}
	if len(pairs) > 20 {
		return nil, errors.New("expected at most 20 hotword pairs")
	}
	out := make([]BilingualHotword, 0, len(pairs))
	seenZH := make(map[string]bool, len(pairs))
	seenEN := make(map[string]bool, len(pairs))
	for i, pair := range pairs {
		var zh, en string
		if len(pair) != 2 {
			return nil, fmt.Errorf("pair %d must contain exactly two fields (zh/en or source/target)", i+1)
		}
		if rawZH, okZH := pair["zh"]; okZH {
			rawEN, okEN := pair["en"]
			if !okEN {
				return nil, fmt.Errorf("pair %d must contain only zh and en", i+1)
			}
			zh, en = strings.TrimSpace(rawZH), strings.TrimSpace(rawEN)
		} else if rawSrc, okSrc := pair["source"]; okSrc {
			rawDst, okDst := pair["target"]
			if !okDst {
				return nil, fmt.Errorf("pair %d must contain only source and target", i+1)
			}
			zh, en = pairToZHEN(strings.TrimSpace(rawSrc), strings.TrimSpace(rawDst))
		} else {
			return nil, fmt.Errorf("pair %d must contain only zh/en or source/target", i+1)
		}
		if !validHotwordTerm(zh) || !validHotwordTerm(en) {
			return nil, fmt.Errorf("pair %d needs terms of 1–50 characters without control characters or prompt markers", i+1)
		}
		if seenZH[zh] || seenEN[en] {
			return nil, fmt.Errorf("pair %d repeats a zh or en term", i+1)
		}
		seenZH[zh] = true
		seenEN[en] = true
		out = append(out, BilingualHotword{ZH: zh, EN: en})
	}
	return out, nil
}

// ParseHotwords reads deployment-wide terminology in the public API's pair format.
func ParseHotwords(value string) ([]Hotword, error) {
	if strings.TrimSpace(value) == "" {
		return nil, nil
	}
	var pairs []map[string]string
	if err := json.Unmarshal([]byte(value), &pairs); err != nil || pairs == nil {
		return nil, errors.New("expected a JSON array containing source/target objects")
	}
	if len(pairs) > 20 {
		return nil, errors.New("expected at most 20 source/target pairs")
	}
	hotwords := make([]Hotword, 0, len(pairs))
	seen := make(map[string]bool, len(pairs))
	for i, pair := range pairs {
		source, hasSource := pair["source"]
		target, hasTarget := pair["target"]
		if len(pair) != 2 || !hasSource || !hasTarget {
			return nil, fmt.Errorf("pair %d must contain only source and target", i+1)
		}
		source, target = strings.TrimSpace(source), strings.TrimSpace(target)
		if !validHotwordTerm(source) || !validHotwordTerm(target) {
			return nil, fmt.Errorf("pair %d needs terms of 1–50 characters without control characters or prompt markers", i+1)
		}
		if seen[source] {
			return nil, fmt.Errorf("pair %d repeats a source term", i+1)
		}
		seen[source] = true
		hotwords = append(hotwords, Hotword{Source: source, Target: target})
	}
	return hotwords, nil
}

func validHotwordTerm(term string) bool {
	return term != "" && utf8.RuneCountInString(term) <= 50 &&
		!strings.ContainsFunc(term, unicode.IsControl) && !strings.Contains(term, "<|") && !strings.Contains(term, "{target}")
}
