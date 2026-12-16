import importlib.util
import unittest
import numpy as np
from inkcommons_cursive import trace_skeleton

class TraceTest(unittest.TestCase):
    def test_deterministic_order_and_validation(self):
        data = np.zeros((20, 40), dtype=np.uint8)
        data[4:16, 5:9] = 255
        data[4:16, 25:29] = 255
        first = trace_skeleton(data)
        second = trace_skeleton(data)
        np.testing.assert_array_equal(first, second)
        values = np.sort(first[first >= 0])
        np.testing.assert_array_equal(values, np.arange(values.size))
        with self.assertRaises(ValueError):
            trace_skeleton(np.zeros((3, 3), dtype=np.uint8))

class LayoutTest(unittest.TestCase):
    def test_high_o_join_and_reject_unsupported(self):
        from inkcommons_cursive import layout_text
        points = layout_text('om', 3)
        last_o = max(i for i, point in enumerate(points) if point.letter == 0)
        self.assertLess(points[last_o].y, -0.3)
        self.assertEqual(points[last_o + 1].pen_down, 1)
        self.assertLess(abs(points[last_o + 1].y - points[last_o].y), 0.08)
        with self.assertRaises(ValueError):
            layout_text('☃')

    def test_french_text(self):
        from inkcommons_cursive import layout_text, HANDS
        text = "« L’Œuvre d’Éloïse » — Ça coûte 15,50 € !"
        for hand in HANDS:
            path = layout_text(text, hand=hand)
            self.assertEqual({p.letter for p in path if p.pen_down},
                             {i for i, c in enumerate(text) if not c.isspace()})

    def test_options_are_exposed_and_checked(self):
        from inkcommons_cursive import CursiveOptions, layout_text
        a = layout_text('Co', options=CursiveOptions(variation=0, slant=0))
        b = layout_text('Co', options=CursiveOptions(variation=0, speed=2, slant=.2))
        self.assertAlmostEqual(b[-1].time_ms, a[-1].time_ms / 2)
        self.assertAlmostEqual(b[0].x, a[0].x - a[0].y * .2)
        with self.assertRaises(ValueError):
            layout_text('Co', options=CursiveOptions(pressure_min=.8, pressure_max=.2))

    def test_style_and_deferred_marks(self):
        from inkcommons_cursive import layout_text, FrenchStyle
        def lifts(text, style):
            return [p.letter for p in layout_text(text, style=style) if not p.pen_down]
        self.assertEqual(lifts('été', FrenchStyle()), [0, 0, 1, 2])
        self.assertEqual(lifts('Inka', FrenchStyle(lift_before_rounds=True)), [0, 3])
        self.assertEqual(lifts('Inka', FrenchStyle()), [0])
        self.assertEqual(lifts('lit', FrenchStyle(defer_marks=False)), [0, 1, 1, 2])
        self.assertEqual(lifts('lit', FrenchStyle()), [0, 1, 2])
        with self.assertRaises(ValueError):
            layout_text('om', style=FrenchStyle(o_exit=float('nan')))


@unittest.skipUnless(importlib.util.find_spec('PIL'), 'Optional Pillow renderer')
class RenderingTest(unittest.TestCase):
    def test_partial_frames_and_lifts(self):
        from inkcommons_cursive import layout_text
        from inkcommons_cursive.render import masks
        points = layout_text('InkCommons', 7)
        start = next(i for i, p in enumerate(points) if p.letter == 3)
        before, after = points[start-1].time_ms, points[start].time_ms
        end = points[-1].time_ms
        blank, ink, paused, resumed, final = masks(
            points, [0, before, (before+after)/2, after, end], size=(420,160))
        self.assertIsNone(blank.getbbox())
        self.assertIsNotNone(ink.getbbox())
        self.assertEqual(ink.tobytes(), paused.tobytes())
        self.assertEqual(ink.tobytes(), resumed.tobytes())
        self.assertGreater(final.getbbox()[2], ink.getbbox()[2])
        still = next(masks(points, [end], size=(420,160)))
        self.assertEqual(final.tobytes(), still.tobytes())


class HandsTest(unittest.TestCase):
    def test_preset_overrides_and_default_compatibility(self):
        from inkcommons_cursive import layout_text, hand_pen, HANDS
        def signature(points):
            return [(p.x, p.y, p.pressure, p.time_ms, p.letter, p.pen_down) for p in points]
        self.assertEqual(signature(layout_text('InkCommons')),
                         signature(layout_text('InkCommons', hand='connected')))
        for hand in HANDS:
            pen = hand_pen(hand)
            original = layout_text('InkCommons', seed=7, hand=hand)
            self.assertEqual(signature(original),
                             signature(layout_text('InkCommons', 7, pen, hand=hand)))
            pen.speed *= 2
            faster = layout_text('InkCommons', 7, pen, hand=hand)
            self.assertAlmostEqual(faster[-1].time_ms * 2, original[-1].time_ms)
            self.assertNotEqual(hand_pen(hand).speed, pen.speed)
        with self.assertRaises(ValueError):
            layout_text('InkCommons', hand='missing')

class CapitalTest(unittest.TestCase):
    def test_capital_positions(self):
        from inkcommons_cursive import FrenchStyle, layout_text
        def signature(text, mode):
            return [(p.letter, p.x, p.y) for p in layout_text(text, style=FrenchStyle(ornate_capitals=mode))]
        self.assertEqual(signature('ChatGPT', 'sentence'), signature('ChatGPT', 'word'))
        self.assertNotEqual(signature('ChatGPT', 'sentence'), signature('ChatGPT', 'always'))
        self.assertEqual(signature('avec Alice', 'sentence'), signature('avec Alice', 'never'))
        self.assertNotEqual(signature('avec Alice', 'sentence'), signature('avec Alice', 'word'))
        with self.assertRaises(ValueError):
            signature('A', 'unknown')
