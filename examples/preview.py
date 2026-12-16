"""Render a local, synthetic preview of the experimental pen trajectory."""
import argparse
from pathlib import Path
from PIL import Image, ImageDraw
from inkcommons_cursive import layout_text

parser = argparse.ArgumentParser()
parser.add_argument('text', nargs='?', default='InkCommons')
parser.add_argument('--output', type=Path, default=Path('cursive-preview'))
parser.add_argument('--seed', type=int, default=7)
args = parser.parse_args()
points = layout_text(args.text, args.seed)
scale, margin = 105, 38
min_x, max_x = min(p.x for p in points), max(p.x for p in points)
min_y, max_y = min(p.y for p in points), max(p.y for p in points)
size = (int((max_x-min_x)*scale+2*margin), int((max_y-min_y)*scale+2*margin))
canvas = Image.new('RGB', size, 'white')
draw = ImageDraw.Draw(canvas)
frames = []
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
args.output.parent.mkdir(parents=True, exist_ok=True)
canvas.save(args.output.with_suffix('.png'))
frames.append(canvas.copy())
frames[0].save(args.output.with_suffix('.gif'), save_all=True, append_images=frames[1:], duration=50, loop=0)
