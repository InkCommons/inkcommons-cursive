"""Keep docs/icgs.md consistent with the ICgs table of the test font."""

import re
import struct
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FONT = ROOT / 'tests/fixtures/ink-study.ttf'
SPEC = ROOT / 'docs/icgs.md'
BLANKS = {0x20, 0xA0, 0x2009, 0x202F}


def table(data, wanted):
    count = struct.unpack_from('>H', data, 4)[0]
    for i in range(count):
        tag, _, offset, length = struct.unpack_from('>4sIII', data, 12 + 16 * i)
        if tag == wanted:
            return data[offset:offset + length]
    raise KeyError(wanted)


def records(data):
    """Parse ICgs following the specification. Return the bytes of each record."""
    raw = table(data, b'ICgs')
    em = struct.unpack_from('>H', table(data, b'head'), 18)[0]
    glyphs = struct.unpack_from('>H', table(data, b'maxp'), 4)[0]
    version, count = struct.unpack_from('>HH', raw)
    assert version in (1, 2) and 1 <= count <= 512
    pos, out = 4, {}

    def word():
        nonlocal pos
        value = struct.unpack_from('>H', raw, pos)[0]
        pos += 2
        return value

    def points(n):
        nonlocal pos
        values = struct.unpack_from(f'>{2 * n}h', raw, pos)
        pos += 4 * n
        assert all(abs(v) <= 2 * em for v in values)

    for _ in range(count):
        start = pos
        glyph, components = word(), word()
        assert 0 < glyph < glyphs and glyph not in out and 1 <= components <= 8
        for _ in range(components):
            scalar = struct.unpack_from('>I', raw, pos)[0]
            pos += 4
            body, marks = word(), word()
            blank = scalar in BLANKS
            assert marks <= 4 and (body == marks == 0 if blank else 2 <= body <= 1024)
            points(body)
            points(2 * marks)
            if version == 2:
                total = body
                for _ in range(word()):
                    n = word()
                    total += n
                    assert not blank and n >= 2 and total <= 1024
                    points(n)
        out[glyph] = raw[start:pos]
    assert pos == len(raw)
    return out


class IcgsSpecTest(unittest.TestCase):
    def test_fixture_follows_the_specification(self):
        self.assertGreater(len(records(FONT.read_bytes())), 100)

    def test_documented_example_matches_the_fixture(self):
        text = SPEC.read_text(encoding='utf-8')
        block = re.search(r'```text\n(.*?)```', text, re.S)[1]
        example = bytes.fromhex(''.join(
            re.match(r'((?:[0-9a-f]{2} )+)', line)[1] for line in block.splitlines()
        ))
        glyph = struct.unpack_from('>H', example)[0]
        self.assertEqual(records(FONT.read_bytes())[glyph], example)


if __name__ == '__main__':
    unittest.main()
