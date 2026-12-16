import ctypes
import math
import unittest

from inkcommons_cursive import HANDS, _library, hand_pen, layout_text


class SchoolTest(unittest.TestCase):
    def test_names_and_abi_ids(self):
        names = ('anglaise-1900', 'traditionnelle', 'eduscol-2013-a', 'eduscol-2013-b')
        self.assertEqual(HANDS[6:], names)
        lookup = _library().inkcommons_hand_id
        lookup.argtypes = [ctypes.c_char_p, ctypes.c_size_t]
        lookup.restype = ctypes.c_int32
        for index, name in enumerate(HANDS):
            with self.subTest(hand=name):
                self.assertEqual(lookup(name.encode(), len(name)), index)
                self.assertTrue(layout_text('bonbon arbre rose savoir wagon jeu zèbre',
                                            hand=name))
        self.assertEqual(lookup(b'unknown', 7), -1)

    def test_slanted_model_a_and_model_b_break(self):
        a = 'eduscol-2013-a'
        pen = hand_pen(a)
        self.assertEqual(pen.slant, 0)
        upright = layout_text('l', hand=a)
        pen.slant = math.tan(math.radians(10))
        tilted = layout_text('l', hand=a, options=pen)
        self.assertEqual(len(upright), len(tilted))
        for p, q in zip(upright, tilted):
            self.assertAlmostEqual(q.x, p.x - p.y * pen.slant)
            self.assertEqual(q.y, p.y)
        for hand, joined in [(a, True), ('eduscol-2013-b', False)]:
            path = layout_text('jeu', hand=hand)
            self.assertEqual(next(p.pen_down for p in path if p.letter == 1), joined)

    def test_model_a_regular_by_default_with_optional_variation(self):
        hand = 'eduscol-2013-a'
        pen = hand_pen(hand)
        self.assertEqual(pen.variation, 0)

        def points(seed):
            return [(p.x, p.y) for p in layout_text('InkCommons', hand=hand,
                                                   options=pen, seed=seed)]

        self.assertEqual(points(1), points(2))
        pen.variation = 0.3
        self.assertNotEqual(points(1), points(2))
