import hashlib
import struct
import unittest

from inkcommons_cursive import FrenchStyle, HANDS, hand_pen, layout_text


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
        self.assertEqual(lifts('ita', defer_marks=False), [0, 0, 0, 1, 2])

    def test_existing_hand_trajectories(self):
        # Recorded from feat/mark-timing at c20897f. Round floating-point
        # channels to six decimal places to tolerate platform math differences.
        expected = {
            'connected': '8cf33a85e47c530ed76e9279e24849d526641ecdcb66d075c5742b1ec41c7dde',
            'everyday': '466b7a635d92619eec73a0bad1c22a6846687f182fe3ee07f531ee10e6bd3bc7',
            'anglaise': '5d90b417fbb963e6b76685a5304a9b7d0130ef773aeb2b4e69f79bf0d78216d9',
            'ronde': '3c1a02afd5f60dec362dddb8a016a7ab5b37ba64041bf4f57456872596a638de',
            'manuscript': 'e9d20fbd5489cb228ad206f40a1269716982f0a4f1c4a1009c801dec2846b979',
        }
        self.assertEqual(HANDS, (*expected, 'ecole'))
        for hand, signature in expected.items():
            digest = hashlib.sha256()
            for text in ('InkCommons', 'bonbon arbre rose savoir wagon', 'vrai brebis ow ov', 'Équité et joli'):
                for p in layout_text(text, 7, hand=hand):
                    values = (round(x * 1e6) for x in (p.x, p.y, p.pressure, p.time_ms))
                    digest.update(struct.pack('<4qIB', *values, p.letter, p.pen_down))
            self.assertEqual(digest.hexdigest(), signature, hand)
