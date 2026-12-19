# Changelog

Notable changes to the generated pen paths. Page numbers refer to DGESCO, [*Modèles d'écriture scolaire, document d'accompagnement, polices de caractères cursives*](https://eduscol.education.fr/document/15805/download), June 2013.

## Unreleased

### Changed

- **Acronyms, identifiers and units.** Ornate capitals now only begin ordinary words. A token with two or more capitals and no lowercase letter (LED, USB, DC), a token that mixes capitals and digits (TP1, R1, 5V, A4), a token with a degree sign (°C) and a short unit after a number (5 V, 20 mA, 10 kHz) keep plain, detached capitals with every ornate setting. Capitals next to digits or after a number are scaled to the height of the digits. Lone capitals such as I and mixed words such as ChatGPT still follow the setting. The rule applies to the Latin text layout; the OpenType font's own substitution rules are unchanged.
- **Écriture B f.** The f starts with a hook turned to the right at the t height (1.625 body units), descends to the lower line and ends with the left hook of g, j and y. The bar at body height is a second stroke, drawn from left to right after the stem (pp. 24 and 26, ductus p. 31). The pen lifts before f.
- **Écriture B joins after f.** The next letter joins from the end of the f bar, as in *fez* and *wharf* (pp. 44 and 48). The preset's `no_join_after` is now `gjy`, and the font codec accepts that group.
- **Écriture B capitals.** The print capitals now stand at the ascender line, 2.25 body units, like those of Écriture A (figure p. 26). They were 2.52 units tall. The first lowercase letter still starts one lift gap after the capital, except where the bar of t reaches slightly closer after T.
- **Écriture A f.** The lower loop closes on the stem at about half the body height, and the exit leaves from there at mid-height instead of from the baseline (pp. 17 and 22).
- **Documentation.** The school model notes state that only the ornate 2013 capitals have exits that join the next letter (pp. 10, 22–23, 32, 40 and 48).

Other hands, including École, Anglaise 1900 and Traditionnelle, are unchanged. Synthetic corpora and fixtures generated with Écriture A or B change for text that contains f or capitals.
