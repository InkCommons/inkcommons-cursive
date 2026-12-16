"""Generate an offline pen player and a comparison sheet from the same layout."""
import argparse
import json
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont
from inkcommons_cursive import layout_text
from inkcommons_cursive.render import masks

# Periods refer to inspiration. Historical hands coexisted.
HANDS = [
    ('everyday', 'Everyday', 'Today', 'Short loops, light pressure and a quick, uneven rhythm.'),
    ('connected', 'Connected', 'School-inspired', 'Looped ascenders and a high exit from o. The original connected model.'),
    ('ecole', 'École', 'School today', 'Open hooks on b, v and w. Watch the pen lift before rounds and return for marks after the word.'),
    ('anglaise', 'Anglaise', '19th century', 'A pointed pen shades the downstrokes. Look for the fine returns along the tall stems.'),
    ('ronde', 'Ronde', '18th century', 'Upright strokes, a circular o and a broad pen edge that darkens both sides of the bowl.'),
    ('manuscript', 'Manuscript', 'Early 17th century', 'Tall, slender loops and flourishes inspired by a French-language pen exercise.'),
]


def generate(texts, seed, folder, fonts):
    folder.mkdir(parents=True, exist_ok=True)
    data = []
    ink, accent = '#172831', '#953c24'
    bottom = 120 + 235 * len(HANDS)
    sheet = Image.new('RGB', (1320, bottom + 73), '#fffdf7')
    draw = ImageDraw.Draw(sheet)

    def label(x, y, text, size, face='Sans', fill=ink):
        font = ImageFont.truetype(str(fonts / f'DejaVu{face}.ttf'), size)
        draw.text((x, y), text, font=font, fill=fill)

    label(52, 33, 'InkCommons', 45, 'Serif')
    label(890, 55, 'SIX HANDS    /    FRENCH CURSIVE', 18, 'Sans-Bold', accent)
    for i, (hand, name, era, description) in enumerate(HANDS):
        top = 120 + 235*i
        draw.line((52,top,1268,top), fill='#cdc6b6')
        label(52, top+44, f'0{i+1}', 16, 'Sans-Bold', accent)
        label(52, top+79, name, 34, 'Serif')
        label(52, top+137, era, 20, fill='#4a5b62')
        samples = []
        for j, text in enumerate(texts):
            points = layout_text(text, seed=seed, hand=hand)
            if j == 0:
                mask = next(masks(points, [points[-1].time_ms], (965, 220), margin=13))
                sheet.paste(ink, (311, top+7, 1276, top+227), mask)
            samples.append([[round(p.x, 5), round(p.y, 5), round(p.pressure, 4),
                             round(p.time_ms, 3), p.pen_down] for p in points])
        data.append(dict(name=name, era=era, description=description, samples=samples))
    draw.line((52, bottom, 1268, bottom), fill='#cdc6b6')
    label(52, bottom + 22, 'Synthetic pen studies     /     Dates indicate points of reference. Different hands coexisted.', 18)
    sheet.save(folder/'six-hands.png')
    template = Path(__file__).with_name('specimens.html').read_text(encoding='utf-8')
    payload = json.dumps(dict(texts=texts, hands=data), separators=(',', ':')).replace('<', r'\u003c')
    (folder/'six-hands.html').write_text(template.replace('/*DATA*/', payload), encoding='utf-8')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('texts', nargs='*', default=['InkCommons', 'Il était une fois', 'La plume', 'bonbon arbre rose', 'savoir wagon vrai brebis', 'Obsidian', 'Ardoisix'])
    parser.add_argument('--seed', type=int, default=7)
    parser.add_argument('--output', type=Path, default=Path('specimens'))
    parser.add_argument('--fonts', type=Path, default=Path('/usr/share/fonts/ttf-dejavu'))
    args = parser.parse_args()
    generate(args.texts, args.seed, args.output, args.fonts)
