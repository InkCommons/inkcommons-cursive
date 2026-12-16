"""Render a local, synthetic preview of the experimental pen trajectory."""
import argparse
from pathlib import Path
from PIL import Image, ImageDraw
from inkcommons_cursive import CursiveOptions, layout_text

parser = argparse.ArgumentParser()
parser.add_argument('text', nargs='?', default='InkCommons')
parser.add_argument('--output', type=Path, default=Path('cursive-preview'))
parser.add_argument('--seed', type=int, default=7)
parser.add_argument('--width', type=float, default=1.0)
parser.add_argument('--slant', type=float, default=0.0)
parser.add_argument('--variation', type=float, default=1.0)
parser.add_argument('--speed', type=float, default=1.0)
parser.add_argument('--word-spacing', type=float, default=0.48)
parser.add_argument('--pressure-min', type=float, default=0.18)
parser.add_argument('--pressure-max', type=float, default=0.92)
args = parser.parse_args()
options = CursiveOptions(args.width, args.slant, args.variation, args.speed,
                         args.word_spacing, args.pressure_min, args.pressure_max)
points = layout_text(args.text, args.seed, options)
scale, margin = 105, 38
min_x, max_x = min(p.x for p in points), max(p.x for p in points)
min_y, max_y = min(p.y for p in points), max(p.y for p in points)
size = (int((max_x-min_x)*scale+2*margin), int((max_y-min_y)*scale+2*margin))
canvas = Image.new('RGB', size, 'white')
draw = ImageDraw.Draw(canvas)
frames = [canvas.copy()]
frame_times = [points[0].time_ms]
for i in range(1, len(points)):
    a, b = points[i-1], points[i]
    if b.pen_down:
        xy = [(int((p.x-min_x)*scale+margin), int((p.y-min_y)*scale+margin)) for p in (a, b)]
        width = max(1, round(1 + b.pressure * 4))
        draw.line(xy, fill=(25, 30, 36), width=width)
        radius = width // 2
        draw.ellipse((xy[1][0]-radius, xy[1][1]-radius, xy[1][0]+radius, xy[1][1]+radius), fill=(25,30,36))
    if i % 12 == 0:
        frames.append(canvas.copy())
        frame_times.append(b.time_ms)
args.output.parent.mkdir(parents=True, exist_ok=True)
canvas.save(args.output.with_suffix('.png'))
frames.append(canvas.copy())
frame_times.append(points[-1].time_ms)
durations = [max(10, round(b-a)) for a, b in zip(frame_times, frame_times[1:])] + [700]
frames[0].save(args.output.with_suffix('.gif'), save_all=True, append_images=frames[1:], duration=durations, loop=0)
