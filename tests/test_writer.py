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
