import unittest

from bilingual import build_start_message, parse_hotwords, update_pair


class TestBilingualHelpers(unittest.TestCase):
    def test_update_pair_replaces_source_and_appends_translation(self):
        pairs = {}
        update_pair(pairs, {'type': 'vad_started', 'vad_id': 1, 'start_ms': 100})
        update_pair(pairs, {'type': 'asr_partial', 'vad_id': 1, 'text': '你好'})
        update_pair(pairs, {'type': 'asr_final', 'vad_id': 1, 'text': '你好世界'})
        update_pair(pairs, {'type': 'direction', 'vad_id': 1, 'segment_id': 's1', 'direction': 'zh_to_en', 'start_ms': 100})
        update_pair(pairs, {'type': 'translation', 'vad_id': 1, 'segment_id': 's1', 'text': 'Hello '})
        update_pair(pairs, {'type': 'translation', 'vad_id': 1, 'segment_id': 's1', 'text': 'world.'})
        pair = update_pair(pairs, {'type': 'vad_complete', 'vad_id': 1, 'end_ms': 1400, 'error': None})

        self.assertEqual(pair['source'], '你好世界')
        self.assertTrue(pair['final'])
        self.assertEqual(pair['end_ms'], 1400)
        self.assertEqual(pair['segments']['s1']['text'], 'Hello world.')
        self.assertEqual(pair['segments']['s1']['direction'], 'zh_to_en')

    def test_start_message_and_hotwords(self):
        hotwords = parse_hotwords('[{"zh":"临窗席位","en":"window seats"}]')
        self.assertEqual(
            build_start_message(mod='slow', enable_asr=True, enable_tts=True, hotwords=hotwords),
            {
                'action': 'start',
                'mod': 'slow',
                'enable_asr': True,
                'enable_tts': True,
                'hotwords': [{'zh': '临窗席位', 'en': 'window seats'}],
            },
        )
        self.assertNotIn('hotwords', build_start_message())
        with self.assertRaises(ValueError):
            parse_hotwords('{"zh":"a","en":"b"}')
        with self.assertRaises(ValueError):
            parse_hotwords('[' + ','.join('{"zh":"a","en":"b"}' for _ in range(21)) + ']')


if __name__ == '__main__':
    unittest.main()
