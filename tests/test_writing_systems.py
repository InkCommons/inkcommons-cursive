import unittest

from inkcommons_cursive import layout_text, Writer


class WritingSystems(unittest.TestCase):
    def test_auto_and_explicit(self):
        for text in ['שלום', 'مرحبا', 'اردو', 'سلام']:
            a = layout_text(text)
            b = layout_text(text, flow='rtl', writer=Writer())
            self.assertEqual([(p.x, p.y) for p in a], [(p.x, p.y) for p in b])
            self.assertGreater(a[0].x, min(p.x for p in a))

    def test_brahmic_syllables(self):
        for text in ['नमस्ते', 'কর্ম', 'தமிழ்']:
            points = layout_text(text)
            self.assertEqual({p.letter for p in points} - set(range(len(text))), set())
        # The reph is written last, after the headline.
        self.assertEqual(layout_text('कर्म')[-1].letter, 1)

    def test_column_pitch(self):
        for flow, direction in [('vertical-rl', -1), ('vertical-lr', 1)]:
            p = layout_text('日本\n山川', flow=flow, line_pitch=2)
            q = layout_text('日本\n山川', flow=flow, line_pitch=3)
            for a, b in zip(p, q, strict=True):
                self.assertAlmostEqual(b.x - a.x, direction if a.letter >= 3 else 0)

    def test_errors(self):
        with self.assertRaisesRegex(ValueError, 'U\\+1F642'):
            layout_text('Bonjour 🙂')
        for opts in [dict(flow='other'), dict(line_pitch=0), dict(flow='vertical-lr')]:
            with self.assertRaises(ValueError):
                layout_text('ABC', **opts)
