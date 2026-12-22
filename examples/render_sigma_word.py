"""Draw two generated versions of the same word; no handwriting is read."""
import csv
import sys
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

rows = list(csv.DictReader(Path(sys.argv[1]).open(encoding='utf-8')))
series = {name: [(float(row['x']), float(row['y']), float(row['time']), int(row['down']))
                 for row in rows if row['kind'] == name] for name in ('current', 'sigma')}
if any(len(points) < 2 for points in series.values()):
    raise ValueError('Both synthetic series are required')
fontdir = Path('/usr/share/fonts/truetype/dejavu')
def font(size, bold=False):
    return ImageFont.truetype(str(fontdir / ('DejaVuSans-Bold.ttf' if bold else 'DejaVuSans.ttf')), size)

points = series['current'] + series['sigma']
minx, maxx = min(p[0] for p in points), max(p[0] for p in points)
miny, maxy = min(p[1] for p in points), max(p[1] for p in points)
duration = max(p[2] for p in points)
scale = min(1270 / max(maxx-minx, 0.01), 160 / max(maxy-miny, 0.01))
width = (maxx-minx) * scale
def frame(at):
    image = Image.new('RGB', (1600, 900), '#f3f5f8')
    d = ImageDraw.Draw(image)
    d.text((62, 35), 'The same word, two movement models', font=font(39, True), fill='#25324a')
    d.text((64, 94), 'Synthetic Cursive · same word, scale, and stroke start/end times', font=font(22), fill='#58677b')
    for index, (name, label, colour) in enumerate([
        ('current', 'Current Cursive', '#2461b8'),
        ('sigma', 'Sigma-Lognormal approximation', '#c75a30'),
    ]):
        top = 155 + index * 300
        d.rounded_rectangle((48, top, 1552, top+270), radius=20, fill='white', outline='#dce2eb', width=2)
        d.text((80, top+20), label, font=font(25, True), fill=colour)
        d.text((80, top+59), 'Generated word: bonjour', font=font(17), fill='#657389')
        left, offset_y = (1600-width)/2, top+100
        d.line((80, offset_y+(0-miny)*scale, 1520, offset_y+(0-miny)*scale), fill='#d7deeb', width=2)
        previous = None
        for x, y, t, down in series[name]:
            if t > at: break
            pos = (left + (x-minx)*scale, offset_y+(y-miny)*scale)
            if down and previous is not None:
                d.line((previous, pos), fill=colour, width=5)
            previous = pos
    d.text((80, 777), 'Approximation from synthetic Cursive strokes; pressure is a placeholder.', font=font(21), fill='#526176')
    d.text((80, 820), 'Experimental: not yet fitted to recorded handwriting or enabled by default.', font=font(20, True), fill='#a34728')
    return image

frame(duration).save(sys.argv[2])
if len(sys.argv) > 3:
    frames = [frame(duration*i/45).resize((1000, 562)) for i in range(46)]
    frames.extend([frames[-1]] * 10)
    frames[0].save(sys.argv[3], save_all=True, append_images=frames[1:], duration=70, loop=0, optimize=True)
