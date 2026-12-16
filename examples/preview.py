"""Render a local PNG and a time-based GIF of the synthetic pen path."""
import argparse
from math import ceil
from pathlib import Path
from PIL import ImageOps
from inkcommons_cursive import HANDS, CursiveOptions, FrenchStyle, Writer, hand_pen, layout_text
from inkcommons_cursive.render import masks


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('text', nargs='?', default='InkCommons')
    parser.add_argument('--output', type=Path, default=Path('cursive-preview'))
    parser.add_argument('--seed', type=int, default=7)
    parser.add_argument('--hand', choices=HANDS, default='connected')
    for name, _ in CursiveOptions._fields_:
        parser.add_argument('--'+name.replace('_', '-'), type=float)
    parser.add_argument('--o-exit', type=float, default=FrenchStyle.o_exit)
    parser.add_argument('--lift-before-rounds', action='store_true')
    parser.add_argument('--immediate-marks', action='store_true')
    for flag in ('--accents', '--dots', '--t-bars'):
        parser.add_argument(flag, choices=['letter', 'lift', 'word'])
    parser.add_argument('--handedness', choices=['right', 'left'], default='right')
    parser.add_argument('--position', choices=['below', 'beside', 'above'], default='below')
    parser.add_argument('--crossbar', choices=['auto', 'ltr', 'rtl'], default='auto')
    parser.add_argument('--paper-rotation', type=float, default=0)
    parser.add_argument('--pen-angle', type=float, default=0)
    parser.add_argument('--still', action='store_true', help='Only save the PNG')
    args = parser.parse_args()
    options = hand_pen(args.hand)
    for name, _ in CursiveOptions._fields_:
        if getattr(args, name) is not None:
            setattr(options, name, getattr(args, name))
    style = FrenchStyle(args.o_exit, args.lift_before_rounds, not args.immediate_marks,
                        accents=args.accents, dots=args.dots, t_bars=args.t_bars)
    writer = Writer(args.handedness, args.position, args.crossbar, args.paper_rotation, args.pen_angle)
    points = layout_text(args.text, args.seed, options, style=style, hand=args.hand, writer=writer)
    end = points[-1].time_ms
    args.output.parent.mkdir(parents=True, exist_ok=True)
    # Bound the number of frames for long text or slow playback.
    tick = max(30, 10 * ceil(end / 3600))
    times = [end] if args.still else [*range(0, ceil(end), tick), end]
    frames = list(masks(points, times))
    ImageOps.colorize(frames[-1], '#fffefa', '#171d25').save(args.output.with_suffix('.png'))
    if args.still:
        return
    palette = [round(a+(b-a)*t/255) for t in range(256)
               for a,b in zip((255,254,250),(23,29,37))]
    for frame in frames:
        frame.putpalette(palette)
    durations = [max(10,round((b-a)/10)*10) for a,b in zip(times,times[1:])]
    frames[0].save(args.output.with_suffix('.gif'), save_all=True, append_images=frames[1:],
                   duration=durations+[1000], loop=0, optimize=False)


if __name__ == '__main__':
    main()
