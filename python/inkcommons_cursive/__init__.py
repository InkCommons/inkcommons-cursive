"""Experimental Python access to InkCommons cursive tracing primitives."""
from __future__ import annotations

import ctypes
from dataclasses import dataclass
import os
import sys
from pathlib import Path

import numpy as np


def _library() -> ctypes.CDLL:
    name = 'inkcommons_cursive.dll' if sys.platform == 'win32' else 'libinkcommons_cursive.dylib' if sys.platform == 'darwin' else 'libinkcommons_cursive.so'
    explicit = os.environ.get('INKCOMMONS_CURSIVE_LIBRARY')
    root = Path(__file__).resolve().parents[2]
    candidates = [Path(explicit)] if explicit else [root / 'target' / mode / name for mode in ('release', 'debug')]
    for path in candidates:
        if path.is_file():
            return ctypes.CDLL(str(path))
    raise RuntimeError('Build the Rust library with cargo build --release or set INKCOMMONS_CURSIVE_LIBRARY')


def trace_skeleton(mask: np.ndarray, band_width: int = 65) -> np.ndarray:
    """Return a synthetic visit order for the raster skeleton; -1 is background."""
    data = np.ascontiguousarray(mask, dtype=np.uint8)
    if data.ndim != 2 or not isinstance(band_width, int) or not (1 <= band_width <= 4_000_000):
        raise ValueError('Expected a two-dimensional mask and positive band width')
    out = np.empty(data.shape, dtype=np.int32)
    fn = _library().inkcommons_trace_mask
    fn.argtypes = [ctypes.POINTER(ctypes.c_uint8), ctypes.POINTER(ctypes.c_int32), ctypes.c_size_t, ctypes.c_size_t, ctypes.c_size_t, ctypes.c_size_t]
    fn.restype = ctypes.c_int32
    result = fn(data.ctypes.data_as(ctypes.POINTER(ctypes.c_uint8)), out.ctypes.data_as(ctypes.POINTER(ctypes.c_int32)), data.shape[1], data.shape[0], data.size, band_width)
    if result == 2:
        raise ValueError('The mask contains no ink')
    if result != 0:
        raise ValueError('Invalid or oversized mask')
    return out


class PenPoint(ctypes.Structure):
    """One synthetic, ordered pen event in abstract writing coordinates."""
    _fields_ = [('x', ctypes.c_double), ('y', ctypes.c_double),
                ('pressure', ctypes.c_double), ('time_ms', ctypes.c_double),
                ('letter', ctypes.c_uint32), ('pen_down', ctypes.c_uint8)]


class CursiveOptions(ctypes.Structure):
    """Parameters for the experimental synthetic gesture, not a writing profile."""
    _fields_ = [(name, ctypes.c_double) for name in (
        'width', 'slant', 'variation', 'speed', 'word_spacing',
        'pressure_min', 'pressure_max')]

    def __init__(self, width=1.0, slant=0.18, variation=1.0, speed=1.0,
                 word_spacing=0.48, pressure_min=0.18, pressure_max=0.92):
        super().__init__(width, slant, variation, speed, word_spacing, pressure_min, pressure_max)


@dataclass(frozen=True)
class FrenchStyle:
    """Select the join height, pen lifts and timing of supplementary strokes."""
    o_exit: float = 0.84
    lift_before_rounds: bool = False
    defer_marks: bool = True
    ornate_capitals: str = 'sentence'
    accents: str | None = None
    dots: str | None = None
    t_bars: str | None = None


@dataclass(frozen=True)
class Writer:
    """Optional writing gesture, independent of the selected calligraphic style."""
    handedness: str = 'right'
    position: str = 'below'
    crossbar: str = 'auto'
    paper_rotation: float = 0.0
    pen_angle: float = 0.0


class _FrenchOptionsV1(ctypes.Structure):
    _fields_ = [('pen', CursiveOptions), ('o_exit', ctypes.c_double),
                ('flags', ctypes.c_uint32)]


class _FrenchOptionsV3(ctypes.Structure):
    _fields_ = [('style', _FrenchOptionsV1), ('handedness', ctypes.c_uint32),
                ('position', ctypes.c_uint32), ('crossbar', ctypes.c_uint32),
                ('paper_rotation', ctypes.c_double), ('pen_angle', ctypes.c_double)]


class _PageOptionsV1(ctypes.Structure):
    _fields_ = [('settings', _FrenchOptionsV3), ('flow', ctypes.c_uint32),
                ('line_pitch', ctypes.c_double)]


class _PageOptionsV2(ctypes.Structure):
    _fields_ = [('page', _PageOptionsV1), ('max_column_cells', ctypes.c_uint32)]


FLOWS = ('auto', 'ltr', 'rtl', 'vertical-rl', 'vertical-lr')


# IDs match the public Rust FrenchHand enum.
HANDS = ('connected', 'everyday', 'anglaise', 'ronde', 'manuscript', 'ecole',
         'anglaise-1900', 'traditionnelle', 'eduscol-2013-a', 'eduscol-2013-b')
_HAND_IDS = {name: index for index, name in enumerate(HANDS)}


def hand_pen(hand: str) -> CursiveOptions:
    """Get a fresh copy of the recommended pen settings for this hand."""
    if hand not in HANDS:
        raise ValueError(f'Unsupported hand {hand!r}')
    options = CursiveOptions()
    fn = _library().inkcommons_hand_pen
    fn.argtypes = [ctypes.c_uint32, ctypes.POINTER(CursiveOptions)]
    fn.restype = ctypes.c_int32
    if fn(_HAND_IDS[hand], ctypes.byref(options)) != 0:
        raise ValueError('Unsupported hand ID')
    return options


def layout_text(text: str, seed: int = 0, options: CursiveOptions | None = None,
                *, style: FrenchStyle = FrenchStyle(), hand: str = 'connected',
                writer: Writer | None = None, flow: str = 'auto',
                line_pitch: float = 3.2, max_column_cells: int | None = None) -> list[PenPoint]:
    """Return synthetic gestures in replay order, indexed by source Unicode scalar.

    Vertical flows optionally wrap after max_column_cells upright cell heights.
    Sideways words stay intact even when longer than the column.
    """
    raw = text.encode('utf-8')
    if hand not in HANDS:
        raise ValueError(f'Unsupported hand {hand!r}')
    options = options if options is not None else hand_pen(hand)
    if not isinstance(options, CursiveOptions):
        raise TypeError('options must be CursiveOptions')
    if not 0 <= seed <= 2**64 - 1:
        raise ValueError('seed must be an unsigned 64-bit integer')
    if not isinstance(style, FrenchStyle):
        raise TypeError('style must be FrenchStyle')
    flags = int(style.lift_before_rounds) | (int(not style.defer_marks) << 1)
    modes = ('sentence', 'word', 'always', 'never')
    if style.ornate_capitals not in modes:
        raise ValueError(f'ornate_capitals must be one of {modes}')
    flags |= modes.index(style.ornate_capitals) << 8
    for shift, timing in enumerate((style.accents, style.dots, style.t_bars), 1):
        if timing not in (None, 'letter', 'lift', 'word'):
            raise ValueError(f'Unsupported mark timing {timing!r}')
        flags |= (None, 'letter', 'lift', 'word').index(timing) << (2 * shift)
    settings = _FrenchOptionsV1(options, style.o_exit, flags)
    if flow not in FLOWS:
        raise ValueError(f'Unsupported flow {flow!r}')
    library = _library()
    page = getattr(library, 'inkcommons_layout_page_v1', None)
    if max_column_cells is not None:
        if flow not in ('vertical-rl', 'vertical-lr'):
            raise ValueError('max_column_cells requires vertical flow')
        if type(max_column_cells) is not int or not 1 <= max_column_cells <= 2**32 - 1:
            raise ValueError('max_column_cells must be a positive 32-bit integer')
        page = getattr(library, 'inkcommons_layout_page_v2', None)
        if page is None:
            raise ValueError('This library does not support column wrapping')
    if page is not None and writer is None:
        writer = Writer()
    if page is None and (flow != 'auto' or line_pitch != 3.2):
        raise ValueError('This library was built without multiscript layout')
    if writer is None:
        fn = library.inkcommons_layout_french_v2
    else:
        if not isinstance(writer, Writer):
            raise TypeError('writer must be a Writer')
        settings = _FrenchOptionsV3(
            settings, ('right', 'left').index(writer.handedness),
            ('below', 'beside', 'above').index(writer.position),
            ('auto', 'ltr', 'rtl').index(writer.crossbar),
            writer.paper_rotation, writer.pen_angle)
        if page is None:
            fn = library.inkcommons_layout_french_v3
        else:
            settings = _PageOptionsV1(settings, FLOWS.index(flow), line_pitch)
            if max_column_cells is not None:
                settings = _PageOptionsV2(settings, max_column_cells)
            fn = page
    fn.argtypes = [ctypes.c_char_p, ctypes.c_size_t, ctypes.c_uint64,
                   ctypes.c_uint32, ctypes.POINTER(type(settings)), ctypes.c_size_t,
                   ctypes.POINTER(PenPoint), ctypes.c_size_t]
    fn.restype = ctypes.c_ssize_t
    args = (raw, len(raw), seed, _HAND_IDS[hand], ctypes.byref(settings), ctypes.sizeof(settings))
    count = fn(*args, None, 0)
    if count <= -4:
        raise ValueError(f'Unsupported character U+{-4-count:04X} for {flow} layout')
    if count < 0:
        raise ValueError('Invalid options or empty, oversized or unsupported text')
    output = (PenPoint * count)()
    if fn(*args, output, count) != count:
        raise RuntimeError('Could not generate cursive trajectories')
    return list(output)


def export_inkml(text: str, points: list[PenPoint], *, hand: str = 'connected',
                 seed: int = 0, language: str = 'und') -> str:
    """Export a layout as InkML profile v1. Pass the original text, hand and seed."""
    if type(seed) is not int or not 0 <= seed < 2**64:
        raise ValueError('seed must be an unsigned 64-bit integer')
    raw, name, tag = (s.encode('utf-8') for s in (text, hand, language))
    samples = (PenPoint * len(points))(*points)
    fn = _library().inkcommons_export_inkml_v1
    fn.argtypes = [ctypes.c_char_p, ctypes.c_size_t, ctypes.POINTER(PenPoint),
                   ctypes.c_size_t, ctypes.c_char_p, ctypes.c_size_t, ctypes.c_uint64,
                   ctypes.c_char_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_char),
                   ctypes.c_size_t]
    fn.restype = ctypes.c_ssize_t
    args = (raw, len(raw), samples, len(samples), name, len(name), seed, tag, len(tag))
    size = fn(*args, None, 0)
    if size < 0:
        raise ValueError('Invalid InkML samples, text, hand or language tag')
    output = ctypes.create_string_buffer(size)
    if fn(*args, output, size) != size:
        raise RuntimeError('Could not export the layout as InkML')
    return output.raw.decode('utf-8')


FONT_METADATA_KEYS = (
    'copyright', 'copyright_mode', 'designer', 'designer_url', 'manufacturer',
    'vendor_url', 'vendor_id', 'version', 'version_label', 'description',
    'license', 'license_url', 'unique_id', 'created', 'modified')


def build_font(preset: str = 'connected', *, metadata: dict | None = None, **settings) -> bytes:
    """Build a TrueType font with the engine's font writer.

    ``settings`` take the same keys as the version 1 settings query and the
    ``make_font`` command line, for example ``slant=0.1`` or
    ``family='My notebook'``. ``metadata`` takes the optional author keys in
    ``FONT_METADATA_KEYS``; a provided ``copyright`` is appended to the base
    notice unless ``copyright_mode='replace'``. Dates accept Unix seconds,
    ``YYYY-MM-DD`` or ``YYYY-MM-DDTHH:MM:SSZ``. Requires a library built with
    ``cargo build --release --features font``.
    """
    from urllib.parse import quote
    metadata = dict(metadata or {})
    unknown = set(metadata) - set(FONT_METADATA_KEYS)
    if unknown:
        raise ValueError(f'Unknown metadata keys: {", ".join(sorted(unknown))}')
    fields = [('preset', preset), *settings.items(), *metadata.items()]

    def show(value) -> str:
        return ('true' if value else 'false') if isinstance(value, bool) else str(value)

    query = 'v=1' + ''.join(f'&{key}={quote(show(value), safe="")}' for key, value in fields)
    data = query.encode()
    library = _library()
    try:
        build, take = library.inkcommons_font_build_v1, library.inkcommons_font_take_v1
    except AttributeError:
        raise RuntimeError('Rebuild the Rust library with --features font') from None
    build.argtypes = [ctypes.c_char_p, ctypes.c_size_t]
    build.restype = ctypes.c_ssize_t
    take.argtypes = [ctypes.c_void_p, ctypes.c_size_t]
    take.restype = ctypes.c_ssize_t
    size = build(data, len(data))
    if size == -sys.maxsize - 1:
        raise ValueError('Invalid font settings')
    out = ctypes.create_string_buffer(abs(size))
    if take(out, abs(size)) != abs(size):
        raise RuntimeError('Could not read the font')
    if size < 0:
        raise ValueError(out.raw.decode())
    return out.raw
