import json
import unittest
import xml.etree.ElementTree as ET

from inkcommons_cursive import export_inkml, layout_text


class InkmlTest(unittest.TestCase):
    def test_multiline_layout_and_provenance(self):
        text = '日本\néit & <x>'
        seed = 2**64 - 1
        points = layout_text(text, seed=seed, hand='ecole', flow='vertical-rl')
        xml = export_inkml(text, points, hand='ecole', seed=seed)
        root = ET.fromstring(xml)
        ns = '{http://www.w3.org/2003/InkML}'
        annotations = {n.get('type'): n.text for n in root.findall(ns + 'annotation')}
        self.assertEqual(annotations['truth'], text)
        self.assertEqual(annotations['language'], 'und')
        self.assertEqual(annotations['hand'], 'ecole')
        self.assertEqual(annotations['seed'], str(seed))
        profile = json.loads(annotations['inkcommons-profile'])
        self.assertEqual([s['chars']['start'] for s in profile['truthSpans']],
                         sorted({p.letter for p in points}))
        samples = [list(map(float, s.split())) for t in root.findall(ns + 'trace')
                   for s in t.text.split(',')]
        expected = [[p.x, p.y, p.time_ms, p.pressure] for p in points]
        self.assertEqual(len(samples), len(expected))
        for got, want in zip(samples, expected):
            for value, exact, places in zip(got, want, (5, 5, 2, 4)):
                self.assertAlmostEqual(value, exact, delta=0.51 * 10 ** -places)

    def test_invalid_export(self):
        points = layout_text('été')
        for options in [dict(language='fr_FR'), dict(seed=-1), dict(seed=2**64)]:
            with self.assertRaises(ValueError):
                export_inkml('été', points, **options)
        with self.assertRaises(ValueError):
            export_inkml('été', [])
        with self.assertRaises(ValueError):
            export_inkml('é', points)
