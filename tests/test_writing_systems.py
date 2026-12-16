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

    def test_mixed_column(self):
        points = layout_text('「アイス」12月vite…', flow='vertical-lr')
        self.assertEqual({p.letter for p in points}, set(range(13)))
        self.assertTrue(all(a.time_ms < b.time_ms for a, b in zip(points, points[1:])))
        self.assertEqual(next(p for p in points if p.letter == 9).pen_down, 1)
        with self.assertRaisesRegex(ValueError, r'U\+672A'):
            layout_text('日本未', flow='vertical-rl')

    def test_wrap_columns(self):
        for flow, direction in [('vertical-rl', -1), ('vertical-lr', 1)]:
            text = '日12月日本'
            default = layout_text(text, flow=flow, line_pitch=2)
            wrapped = layout_text(text, flow=flow, line_pitch=2, max_column_cells=2)
            for a, b in zip(default, wrapped, strict=True):
                column = 0 if a.letter < 3 else 1 if a.letter < 5 else 2
                self.assertEqual((a.letter, a.pen_down), (b.letter, b.pen_down))
                self.assertAlmostEqual(b.x - a.x, direction * 2 * column)
                self.assertAlmostEqual(a.y - b.y, 2 * 1.42 * column)
        for limit in [True, 0, -1, 1.5, 2**32]:
            with self.assertRaises(ValueError):
                layout_text('日本', flow='vertical-rl', max_column_cells=limit)
        with self.assertRaises(ValueError):
            layout_text('日本', max_column_cells=2)

    def test_vocalized_arabic(self):
        points = layout_text('بَّتِ\u200cنُ')
        self.assertEqual({p.letter for p in points}, {0, 3, 6})
        self.assertEqual([p.letter for p in points if not p.pen_down],
                         [0, 0, 3, 3, 0, 0, 3, 6, 6, 6])
        self.assertTrue(next(p for p in points if p.letter == 3).pen_down)
        self.assertFalse(next(p for p in points if p.letter == 6).pen_down)
        with self.assertRaisesRegex(ValueError, r'U\+0656'):
            layout_text('ب\u0656')

    def test_errors(self):
        with self.assertRaisesRegex(ValueError, 'U\\+1F642'):
            layout_text('Bonjour 🙂')
        for opts in [dict(flow='other'), dict(line_pitch=0)]:
            with self.assertRaises(ValueError):
                layout_text('ABC', **opts)
