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
            layout_text('?')

    def test_options_are_exposed_and_checked(self):
        from inkcommons_cursive import CursiveOptions, layout_text
        a = layout_text('Co', options=CursiveOptions(variation=0))
        b = layout_text('Co', options=CursiveOptions(variation=0, speed=2, slant=.2))
        self.assertAlmostEqual(b[-1].time_ms, a[-1].time_ms / 2)
        self.assertAlmostEqual(b[0].x, a[0].x - a[0].y * .2)
        with self.assertRaises(ValueError):
            layout_text('Co', options=CursiveOptions(pressure_min=.8, pressure_max=.2))
