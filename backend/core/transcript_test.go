package core

import "testing"

func TestJoinTranscriptSpacing(t *testing.T) {
	for _, tc := range []struct{ left, right, want string }{
		{"ありがとう", "ございます", "ありがとうございます"},
		{"テスト", "マイク", "テストマイク"},
		{"これは", "Luna", "これはLuna"},
		{"你好", "世界", "你好世界"},
		{"人々", "Luna", "人々Luna"},
		{"ﾃｽﾄ", "ﾏｲｸ", "ﾃｽﾄﾏｲｸ"},
		{"𠀀", "Luna", "𠀀Luna"},
		{"안녕하세요", "여러분", "안녕하세요 여러분"},
		{"hello", "world", "hello world"},
	} {
		if got := JoinTranscript(tc.left, tc.right); got != tc.want {
			t.Errorf("JoinTranscript(%q, %q) = %q, want %q", tc.left, tc.right, got, tc.want)
		}
	}
}
