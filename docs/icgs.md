# ICgs: a gesture table for OpenType fonts

**Version 2 · Status: experimental**

`ICgs` (InkCommons gestures) is a private table that a TrueType or OpenType font can carry next to its outlines. It records how each glyph is written: the order and direction of the strokes, where the pen lifts, and which strokes are secondary marks such as accents, i dots and t bars. A renderer can shape text with the font's normal layout tables and then replay the writing gesture of the shaped glyphs.

Software that does not know the table ignores it. The font then works like any other font.

This document specifies the binary format, its meaning and the checks that a reader performs. The reference writer is in [`src/font/`](../src/font/) and the reference reader in [`src/opentype.rs`](../src/opentype.rs). The tag is not registered with Microsoft or Apple. It may change until the format is declared stable.

## Why a separate table

A conventional font stores closed contours. Contours do not say where a stroke starts, in which direction it runs, when the pen leaves the paper or when a writer adds the accent of a word. Animated [SVG glyphs](https://learn.microsoft.com/en-us/typography/opentype/spec/svg) can show a drawing, but a program cannot recover letter-level movements from an arbitrary animation. [InkML](https://www.w3.org/TR/InkML/) records real handwriting, but it describes one written sample rather than the letters of a font.

`ICgs` attaches stroke skeletons to glyph IDs. Shaping, ligatures, contextual alternates and kerning stay in `GSUB` and `GPOS`. Gesture replay reuses their result.

## What the table does not contain

- **Time and pressure.** The renderer computes speed, timing and pressure with its own pen model. The same font can be replayed fast or slow, light or heavy.
- **Exact outlines.** Strokes are pen centre lines. They follow the glyph but need not coincide with its contours.
- **Scheduling of marks.** The table says which strokes are marks. The renderer decides whether to write a mark right after its letter, at the next pen lift or after the whole word.

## Conventions

The key words MUST, MUST NOT, SHOULD and MAY are to be interpreted as described in [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119).

All values are big-endian. Structures are packed without padding or alignment. The table has no offsets: a reader parses it sequentially from the first byte to the last.

| Type | Size | Meaning |
| --- | --- | --- |
| `uint16` | 2 bytes | Unsigned integer |
| `uint32` | 4 bytes | Unsigned integer |
| `int16` | 2 bytes | Signed two's complement integer |
| `Point` | 4 bytes | `int16 x`, then `int16 y`, in font units |

Coordinates are relative to the glyph origin, in the font's units per em. Positive y points up, as in glyph outlines.

## Table layout

### Header

| Type | Name | Description |
| --- | --- | --- |
| `uint16` | `version` | 1 or 2. This document describes version 2 and notes the differences of version 1. |
| `uint16` | `recordCount` | Number of gesture records, from 1 to 512. |
| `GestureRecord` | `records[recordCount]` | Records follow each other directly. |

### GestureRecord

One record describes one glyph.

| Type | Name | Description |
| --- | --- | --- |
| `uint16` | `glyphID` | Glyph described by this record. Nonzero, lower than `numGlyphs` in `maxp`, and unique in the table. |
| `uint16` | `componentCount` | Number of source characters written by this glyph, from 1 to 8. A ligature such as `li` has two components. |
| `Component` | `components[componentCount]` | In source text order. |

Writers SHOULD store records in ascending glyph ID order. Readers MUST NOT depend on that order.

### Component

A component is the gesture of one source character inside the glyph.

| Type | Name | Description |
| --- | --- | --- |
| `uint32` | `sourceScalar` | Unicode scalar value written by this component, for example `0x0069` for i. |
| `uint16` | `bodyPointCount` | Points in the main stroke. 0 for a blank character, otherwise from 2 to 1,024. |
| `uint16` | `markCount` | Mark segments, from 0 to 4. 0 for a blank character. |
| `Point` | `body[bodyPointCount]` | Main stroke, in writing order. |
| `MarkSegment` | `marks[markCount]` | Secondary strokes. |
| `uint16` | `extraStrokeCount` | **Version 2 only.** Additional body strokes, from 0 to 7. 0 for a blank character. |
| `ExtraStroke` | `extraStrokes[extraStrokeCount]` | **Version 2 only.** |

The blank characters are U+0020 SPACE, U+00A0 NO-BREAK SPACE, U+2009 THIN SPACE and U+202F NARROW NO-BREAK SPACE. Their components contain no points, which keeps them aligned with the text.

### MarkSegment

| Type | Name | Description |
| --- | --- | --- |
| `Point` | `start` | Where the pen touches the paper. |
| `Point` | `end` | Where the segment ends. |

### ExtraStroke (version 2)

| Type | Name | Description |
| --- | --- | --- |
| `uint16` | `pointCount` | At least 2. |
| `Point` | `points[pointCount]` | Stroke, in writing order. |

`bodyPointCount` plus the `pointCount` of all extra strokes of a component MUST NOT exceed 1,024.

## Meaning

### Body strokes

The body is what the writer traces without stopping to add marks: the main stroke, then the extra strokes in order. An extra stroke always starts with a pen lift. Capitals such as A, letters such as x and many symbols need extra strokes. Version 1 has only one body stroke per component.

### Joins between glyphs

When the first point of a component, after positioning, equals the last body point written before it, the renderer continues the line without lifting the pen. Any other start begins with a pen lift. Cursive fonts produce joins by giving the exit of a glyph and the entry of the next one the same coordinates, usually through contextual alternates in `GSUB`. Coordinates are compared after positioning, in font units, without tolerance.

A renderer MAY lift the pen even when the points coincide. The InkCommons reader always starts a new stroke before a character that is not a lowercase letter, such as a capital, a digit or punctuation, and after writing pending marks.

### Marks

Marks are the strokes a writer may postpone: the dot of i and j, accents, the bar of t, the cedilla. Each mark segment is drawn as a straight line from `start` to `end`. A dot is a very short segment. When a segment starts where the previous segment of the same component ended, the renderer continues without lifting the pen. A circumflex is therefore two chained segments.

The renderer chooses when to write marks. The InkCommons reader can write them immediately after their letter, or keep them until the end of the word. It can also reverse the direction of the t bar for a left-handed writer.

### Components and text

Each glyph is matched with the source characters it covers after shaping. The scalars of its components MUST equal those characters, in order. A reader MUST reject the text when they differ instead of replaying a wrong letter. This also detects tables that no longer match a modified font.

Precomposed letters such as é are one component. A reader MAY compose a base letter and a combining accent before shaping, as long as it keeps the index of the base character.

### Position

For a glyph placed at pen position `(penX, 0)` with offset `(xOffset, yOffset)` from `GPOS`, a stored point `(x, y)` is written at `(penX + xOffset + x, yOffset + y)`, in font units. The pen position then advances by the glyph's `xAdvance`. Renderers usually divide by the units per em and flip y for screen coordinates.

## Reader requirements

A reader MUST reject the table, without partial replay, when any of these conditions holds:

- `version` is not a supported version;
- `recordCount` is 0 or greater than 512;
- a `glyphID` is 0, not lower than `numGlyphs`, or repeated;
- `componentCount` is 0 or greater than 8;
- `sourceScalar` is not a Unicode scalar value;
- a blank component has points, marks or extra strokes;
- a non-blank component has fewer than 2 body points;
- a count exceeds its limit, an extra stroke has fewer than 2 points, or the points of a component exceed 1,024;
- a coordinate has an absolute value greater than twice the units per em;
- the data ends early, or bytes remain after the last record.

The InkCommons reader also rejects fonts larger than 4 MiB and fonts whose units per em are outside 16 to 16,384. It accepts runs of up to 128 characters.

When text contains a glyph without a record, or a shaped cluster does not match the components, the reader MUST report an error and identify the character. It MUST NOT skip the character silently. The application can then show ordinary text.

## Versions

| Version | Change |
| --- | --- |
| 1 | One body stroke per component, plus marks. |
| 2 | Adds `extraStrokeCount` and extra strokes after the marks of each component. |

A new version number is required for any change in layout or meaning. Readers MUST reject versions they do not know.

## Font tools

Because the table refers to glyph IDs, any change to glyph order invalidates it.

- **Subsetting** removes or renumbers glyphs. Tools may also drop unknown tables. Regenerate `ICgs` after subsetting.
- **Merging** fonts or **reordering** glyphs has the same effect.
- **Variable fonts** are not supported. The table describes the default instance only.
- **Hinting** and outline changes do not affect the table, but large outline edits can separate strokes from the visible glyph.

The table checksum in the font directory follows the usual OpenType rules.

## Security

Fonts can come from anywhere. A reader MUST check every count before reading the data it announces. The limits above bound memory use and processing time. The format contains no code, URLs or external references. The InkCommons reader runs in WebAssembly in the browser without executing anything from the font.

## Scope

Version 2 targets horizontal left-to-right text with contiguous clusters, as in Latin and French. Right-to-left text, reordering scripts such as Devanagari, vertical writing and arbitrary combining marks need extensions of the processing model. Their gestures can still be recorded per component.

## Example

The full stop of the InkCommons test font, glyph 114, with 2,048 units per em. Its record is 38 bytes long:

```text
00 72                   glyphID 114
00 01                   componentCount 1
00 00 00 2e             sourceScalar U+002E FULL STOP
00 06                   bodyPointCount 6
00 00                   markCount 0
00 81 00 5f             (129, 95)
00 81 00 58             (129, 88)
00 81 00 49             (129, 73)
00 81 00 38             (129, 56)
00 81 00 29             (129, 41)
00 81 00 22             (129, 34)
00 00                   extraStrokeCount 0
```

Other records of the same font show the remaining structures:

| Glyph | Components | Body points | Marks | Extra strokes |
| --- | --- | --- | --- | --- |
| `i` | i | 47 | 1: the dot, from (370, 1325) to (361, 1282) | 0 |
| `î` | î | 47 | 2 chained segments: (60, 1144) to (370, 1462) to (680, 1144) | 0 |
| `l_i` ligature | l, i | 194 and 63 | 0 and 1 | 0 |
| `x` | x | 102 | 0 | 1 stroke of 54 points |
| `B` | B | 134 | 0 | 2 strokes of 106 and 112 points |
| space | U+0020 | 0 | 0 | 0 |

## Implementations

- **Writer:** the Rust font generator described in [fonts.md](fonts.md) writes version 2 when its `gestures` option is set. The test font `tests/fixtures/ink-study.ttf` is produced by `examples/opentype/build_font.py`.
- **Reader:** `inkcommons_cursive::opentype::GestureFont`, with the `opentype` feature. It shapes with [HarfRust](https://github.com/harfbuzz/harfrust) and computes pressure and timing with the InkCommons pen model. See [opentype.md](opentype.md).
