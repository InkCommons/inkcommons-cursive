"""Generate an offline pen player and a comparison sheet from the same layout."""
import argparse
import json
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont
from inkcommons_cursive import layout_text
from inkcommons_cursive.render import masks

# Periods refer to inspiration. Historical hands coexisted.
SCHOOL_TEXT = 'bonbon arbre rose savoir wagon jeu zèbre'
SCHOOL_HANDS = [
    ('anglaise-1900', 'Anglaise 1900', 'c. 1880–1950 · interpretation', 'A pointed pen shades the sloping downstrokes. Look for eyelets and the closed s.'),
    ('traditionnelle', 'Traditionnelle', '1965–1990', 'Upright strokes. On Seyès ruling the upper loops reach three interlines and lower loops descend two.'),
    ('eduscol-2013-a', 'Écriture A', 'DGESCO 2013', 'Look for the mid-height joins, the corner on e and the missing exit on a final s.'),
    ('eduscol-2013-b', 'Écriture B', 'DGESCO 2013', 'Stems replace the tall loops. Watch the left hook and the lift after j, and the short z.'),
    ('ecole', 'École', 'Dumont · Éduscol · Marelle', 'Open hooks on b, v and w. Watch the pen lift before rounds and return for marks after the word.'),
]

HANDS = [
    ('everyday', 'Everyday', 'Today', 'Short loops, light pressure and a quick, uneven rhythm.'),
    ('connected', 'Connected', 'School-inspired', 'Looped ascenders and a high exit from o. The original connected model.'),
    *SCHOOL_HANDS,
    ('anglaise', 'Anglaise', '19th century', 'A pointed pen shades the downstrokes. Look for the fine returns along the tall stems.'),
    ('ronde', 'Ronde', '18th century', 'Upright strokes, a circular o and a broad pen edge that darkens both sides of the bowl.'),
    ('manuscript', 'Manuscript', 'Early 17th century', 'Tall, slender loops and flourishes inspired by a French-language pen exercise.'),
]


def generate(texts, seed, folder, fonts, school=False):
    hands = SCHOOL_HANDS if school else HANDS
    title = 'French school cursive' if school else 'French cursive'
    filename = 'school-variants-comparison' if school else 'french-hands'
    folder.mkdir(parents=True, exist_ok=True)
    data = []
    ink, accent = '#172831', '#953c24'
    bottom = 120 + 235 * len(hands)
    sheet = Image.new('RGB', (2200, bottom + 78), '#fffdf7')
    draw = ImageDraw.Draw(sheet)

    def label(x, y, text, size, face='Sans', fill=ink):
        font = ImageFont.truetype(str(fonts / f'DejaVu{face}.ttf'), size)
        draw.text((x, y), text, font=font, fill=fill)

    label(52, 33, 'InkCommons', 45, 'Serif')
    label(393, 52, title.upper(), 23, 'Sans-Bold', accent)
    paths = [layout_text(texts[0], seed=seed, hand=hand) for hand, *_ in hands]
    bounds = None
    if school:
        bounds = (min(p.x for path in paths for p in path),
                  min(p.y for path in paths for p in path),
                  max(p.x for path in paths for p in path),
                  max(p.y for path in paths for p in path))

    for i, (hand, name, era, description) in enumerate(hands):
        top = 120 + 235*i
        draw.line((52, top, 2148, top), fill='#cdc6b6')
        label(52, top+44, f'{i+1:02d}    /    {hand}', 17, 'Sans-Bold', accent)
        label(52, top+79, name, 36, 'Serif')
        label(52, top+137, era, 20, fill='#4a5b62')
        main = paths[i]
        mask = next(masks(main, [main[-1].time_ms], (1780, 220), margin=13, bounds=bounds))
        sheet.paste(ink, (380, top+7, 2160, top+227), mask)
        samples = []
        for j, text in enumerate(texts):
            points = main if j == 0 else layout_text(text, seed=seed, hand=hand)
            samples.append([[round(p.x, 5), round(p.y, 5), round(p.pressure, 4),
                             round(p.time_ms, 3), p.pen_down] for p in points])
        data.append(dict(name=name, era=era, description=description, samples=samples))
    draw.line((52, bottom, 2148, bottom), fill='#cdc6b6')
    note = 'Same scale and baseline in each row.' if school else 'Different hands coexisted.'
    label(52, bottom + 22, f'Synthetic pen studies     /     {note} Dates indicate points of reference.', 20)
    sheet.save(folder / f'{filename}.png')
    template = Path(__file__).with_name('specimens.html').read_text(encoding='utf-8')
    payload = json.dumps(dict(texts=texts, hands=data), separators=(',', ':')).replace('<', r'\u003c')
    (folder / f'{filename}.html').write_text(
        template.replace('/*TITLE*/', title).replace('/*DATA*/', payload), encoding='utf-8')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('texts', nargs='*')
    parser.add_argument('--school', action='store_true', help='Compare the five school models at a common scale')
    parser.add_argument('--seed', type=int, default=7)
    parser.add_argument('--output', type=Path, default=Path('specimens'))
    parser.add_argument('--fonts', type=Path, default=Path('/usr/share/fonts/ttf-dejavu'))
    args = parser.parse_args()
    default_texts = [SCHOOL_TEXT] if args.school else [
        'InkCommons', 'Il était une fois', 'La plume', SCHOOL_TEXT,
        'savoir wagon vrai brebis', 'Obsidian', 'Ardoisix']
    generate(args.texts or default_texts, args.seed, args.output, args.fonts, args.school)
