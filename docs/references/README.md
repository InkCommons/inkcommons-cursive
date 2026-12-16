# Handwriting atlas

The first collection has 26 images tagged with 20 primary languages. It includes notebooks, manuscripts, letters, a museum display and historical calligraphy. A sample shows one hand or one page. It cannot represent a population. The [writing profiles](../writing-profiles.md) remain experimental.

## Open the collection

[Browse the atlas](https://inkcommons.github.io/cursive/atlas/) or use **Download offline** to save it as a single HTML file.

Run these commands from the repository root with Python 3. No download is needed.

```sh
python3 docs/references/build_atlas.py
```

Open `docs/references/atlas.html` in a browser. The single file contains the images, credits and viewer. Use the direction filters, open a page for details, or choose **Compare** and change either document. Each pane zooms independently. Only the source and licence links need a connection.

To check the browser interactions with Playwright and Chromium installed, run `node docs/references/verify-atlas.cjs docs/references/atlas.html`.

## Four starting points

| Line direction | Next line | Example | What to inspect |
| --- | --- | --- | --- |
| Left to right | Below | [Notebook in Russian](samples/russian-notebook.jpg) · [Bageense, CC BY-SA 4.0](https://commons.wikimedia.org/wiki/File:Russian_cursive.jpg) | Joined arches and spaces between words |
| Right to left | Below | [Arabic document](samples/arabic-document.jpg) · [مع السلامة, CC0](https://commons.wikimedia.org/wiki/File:Arabic_handwriting.jpg) | The handwritten body, joins and detached dots |
| Top to bottom | Left | [Kanji practice](samples/kanji-practice.jpg) · [Kanko*, CC BY 2.0](https://commons.wikimedia.org/wiki/File:KanjiPractice.jpg) | Pencil strokes in the grid, separate from the corrections |
| Top to bottom | Right | [Mongolian letter](samples/mongolian-letter.jpg) · [Scribe of Arghun, public domain](https://commons.wikimedia.org/wiki/File:LetterArghunToNicholasIV1290VaticanArchives.jpg) | Word boundaries along the vertical stem, outside the seals |

### What the catalogue records

[The catalogue](catalog.json) gives a study question, source page, image link, author or collection, reuse statement and SHA-256 for each local file. `language` records the primary language and `script` is an ISO 15924 identifier. The Japanese entry uses the composite identifier Jpan. A bilingual notebook can contain multiple scripts or languages. `inline` describes progression within the main line and `block` the movement to the next line. Neither describes the motion of the nib.

The 25 new images are unmodified files or thumbnails supplied by Wikimedia Commons. The French exercise already in this repository is a reduced image from [the Metropolitan Museum of Art](https://www.metmuseum.org/art/collection/search/735585), accession 2014.96(10), under [CC0](https://creativecommons.org/publicdomain/zero/1.0/). The images retain the terms recorded by their sources, separately from the MIT code. Keep the credits and licence links with any copies. A public domain label reports the source's assessment. Check the original entry before redistribution.

### Selection and gaps

We visually checked the candidate images against their descriptions. We excluded computer type samples, alphabet charts of uncertain origin and results whose body text used another script. We kept reproductions explicitly labelled as such. The framed Tamil display, the 1887 letter facsimile and the formal Pali manuscript serve different purposes from a school notebook. The printed Picquet model discussed in the French study is outside this collection.

The two Mongolian letters come from the same chancery. They establish a useful layout comparison but offer little writer diversity. The Korean sample is historical. The Devanagari sample is Sanskrit. Modern Korean notes and Hindi classroom samples still need separate research. Contemporary Arabic, African and Indigenous American handwriting also need more coverage. Prioritize several independent writers, review by readers of each script, and paired recordings of the same words before designing a new hand. No sample supplies recorded pen lifts, pressure or timestamps.
