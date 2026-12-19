import unittest

from inkcommons_cursive import _library, build_font


def font_feature() -> bool:
    try:
        _library().inkcommons_font_build_v1
        return True
    except (AttributeError, RuntimeError):
        return False


def names(data: bytes) -> dict[int, str]:
    """Minimal name table reader: Windows Unicode records only."""
    count = int.from_bytes(data[4:6], 'big')
    tables = {data[12 + 16 * i:16 + 16 * i]: int.from_bytes(data[20 + 16 * i:24 + 16 * i], 'big')
              for i in range(count)}
    name = tables[b'name']
    records, strings = int.from_bytes(data[name + 2:name + 4], 'big'), name + int.from_bytes(data[name + 4:name + 6], 'big')
    out = {}
    for i in range(records):
        r = data[name + 6 + 12 * i:name + 18 + 12 * i]
        nid, length, offset = (int.from_bytes(r[j:j + 2], 'big') for j in (6, 8, 10))
        out[nid] = data[strings + offset:strings + offset + length].decode('utf-16-be')
    return out


@unittest.skipUnless(font_feature(), 'library built without the font feature')
class FontMetadataTest(unittest.TestCase):
    def test_default_and_author(self):
        base = names(build_font())
        self.assertEqual(base[0], 'Copyright (c) 2026 Sébastien Celles')
        self.assertNotIn(9, base)
        data = build_font('ecole', family='Ada Notes', metadata={
            'designer': 'Ada Example', 'copyright': '© 2027 Ada & co',
            'vendor_id': 'EXa', 'version': '1.2', 'created': '2027-01-02'})
        got = names(data)
        self.assertEqual(got[0], base[0] + '; © 2027 Ada & co')
        self.assertEqual(got[9], 'Ada Example')
        self.assertEqual(got[3], '1.2;EXa;AdaNotesRegular')
        self.assertEqual(got[5], 'Version 1.2')

    def test_errors(self):
        with self.assertRaisesRegex(ValueError, 'Vendor ID'):
            build_font(metadata={'vendor_id': 'TOOLONG'})
        with self.assertRaisesRegex(ValueError, 'Unknown metadata'):
            build_font(metadata={'author': 'x'})
        with self.assertRaisesRegex(ValueError, 'copyright_mode=replace'):
            build_font(metadata={'license_url': 'https://example.org/'})


if __name__ == '__main__':
    unittest.main()
