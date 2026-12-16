"""Experimental Python access to InkCommons cursive tracing primitives."""
from __future__ import annotations

import ctypes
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
