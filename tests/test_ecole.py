import json
import unittest
from pathlib import Path

from inkcommons_cursive import FrenchStyle, HANDS, hand_pen, layout_text


FIXTURE = Path(__file__).with_name('fixtures') / 'existing_hands.json'


class EcoleTest(unittest.TestCase):
    def test_round_entries_and_s(self):
        pen = hand_pen('ecole')
        pen.variation = pen.slant = 0
        for letter in 'acdgoqàçô':
            for text in (letter, letter + 'b', 'b' + letter):
                with self.subTest(text=text):
                    points = layout_text(text, options=pen, hand='ecole')
                    i = next(i for i, p in enumerate(points) if p.letter == text.index(letter))
                    self.assertFalse(points[i].pen_down)
                    self.assertLess(points[i].y, -.3)
                    self.assertLess(points[i+1].x, points[i].x)
        s = layout_text('savoir', options=pen, hand='ecole')
        self.assertEqual(s[0].y, 0)
        self.assertLess(s[1].y, 0)

    def test_open_hooks(self):
        pen = hand_pen('ecole')
        pen.variation = pen.slant = 0
        for letter in 'bvwro':
            with self.subTest(letter=letter):
                points = layout_text(letter, options=pen, hand='ecole')
                # Follow the upper stroke from the last rise. For r, stop
                # at the shoulder, before descending to the baseline.
                if letter == 'r':
                    points = points[:next(i for i, p in enumerate(points) if p.x > .34)]
                elif letter == 'o':
                    start = points[0]
                    closure = next(i for i, p in enumerate(points[1:], 1)
                                   if (p.x, p.y) == (start.x, start.y))
                    points = points[closure:]
                else:
                    points = points[max(i for i, p in enumerate(points) if p.y > -.20):]
                self.assertGreater(len(points), 3)
                self.assertTrue(all(b.x > a.x for a, b in zip(points, points[1:])))

    def test_lifts_and_timing_overrides(self):
        def lifts(text, **overrides):
            path = layout_text(text, hand='ecole', style=FrenchStyle(**overrides))
            return [p.letter for p in path if not p.pen_down]

        self.assertEqual(lifts('bonbon'), [0, 1, 4])
        self.assertEqual(lifts('arbre'), [0])
        self.assertEqual(lifts('wagon'), [0, 1, 2, 3])
        self.assertEqual(lifts('que'), [0])
        self.assertEqual(lifts('éitaxe'), [0, 3, 4, 4, 0, 1, 2])
        self.assertEqual(lifts('éitao', dots='lift'), [0, 1, 3, 4, 0, 2])
        self.assertEqual(lifts('ita', defer_marks=False), [0, 0, 1, 1, 2])

    def test_existing_hand_trajectories(self):
        # École samples starting with I, É and C track the A–Z capital review.
        # Texts with initial v or w were resampled at
        # 32c8e17 after revising fresh arches and school ornaments.
        # Sampled at c20897f and, for ecole, 2b74411. The anglaise-1900 and
        # traditionnelle entries and the f and sentence texts were sampled at
        # 05432e7, before the DGESCO 2013 f and capital fixes, which must
        # leave these hands unchanged. Use a tolerance so libm differences
        # between platforms do not fail the check.
        expected = json.loads(FIXTURE.read_text(encoding='utf-8'))
        hands = tuple(dict.fromkeys(key.split('|')[0] for key in expected))
        self.assertEqual(HANDS[:8], hands)
        for key, reference in expected.items():
            hand, text = key.split('|', 1)
            points = layout_text(text, 7, hand=hand)
            self.assertEqual(len(points), reference['count'], key)
            for i, x, y, pressure, time_ms, letter, pen_down in reference['samples']:
                p = points[i]
                with self.subTest(key=key, i=i):
                    self.assertEqual((p.letter, int(p.pen_down)), (letter, pen_down))
                    self.assertAlmostEqual(p.x, x, delta=1e-3)
                    self.assertAlmostEqual(p.y, y, delta=1e-3)
                    self.assertAlmostEqual(p.pressure, pressure, delta=1e-3)
                    self.assertAlmostEqual(p.time_ms, time_ms, delta=0.05)
