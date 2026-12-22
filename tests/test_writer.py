import unittest

from inkcommons_cursive import layout_text, Writer


class WriterTest(unittest.TestCase):
    def test_setup_and_default_abi(self):
        def path(writer):
            return [(p.x, p.y, p.pressure, p.time_ms, p.letter, p.pen_down)
                    for p in layout_text('tôt', hand='ronde', writer=writer)]
        self.assertEqual(path(None), path(Writer()))
        self.assertEqual(path(None), path(Writer('left', crossbar='ltr')))
        self.assertNotEqual(path(None), path(Writer('left')))
        self.assertNotEqual(path(None), path(Writer(position='beside')))
        self.assertEqual(path(None), path(Writer(paper_rotation=23, pen_angle=23)))

    def test_invalid_writer(self):
        for writer in [Writer('other'), Writer(crossbar='vertical'),
                       Writer(position='other'), Writer(pen_angle=float('inf'))]:
            with self.assertRaises(ValueError):
                layout_text('t', writer=writer)

    def test_independent_mark_timing(self):
        from inkcommons_cursive import FrenchStyle

        def lifts(text, **settings):
            style = FrenchStyle(lift_before_rounds=True, **settings)
            return [p.letter for p in layout_text(text, style=style) if not p.pen_down]

        self.assertEqual(lifts('ita', dots='letter', t_bars='letter'), [0, 0, 1, 1, 2])
        self.assertEqual(lifts('ita', dots='lift', t_bars='word'), [0, 0, 2, 1])
        self.assertEqual(lifts('ita', dots='word', t_bars='letter'), [0, 1, 2, 0])
        self.assertEqual(lifts('éit', dots='lift', t_bars='letter', accents='word'), [0, 2, 1, 0])
        self.assertEqual(lifts('Àit', ornate_capitals='always', dots='lift',
                               t_bars='letter', accents='word'), [0, 2, 0, 1, 0])
        self.assertEqual(lifts('Àit', ornate_capitals='never', dots='lift',
                               t_bars='letter', accents='word'), [0, 0, 1, 2, 1, 0])
        with self.assertRaises(ValueError):
            lifts('i', dots='never')
