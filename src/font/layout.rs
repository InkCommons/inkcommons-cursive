use super::{
    paths::{Drawing, Entry, Form},
    Capitals, FontParams, EM,
};
use crate::letters;
use std::collections::BTreeMap;
use write_fonts::{
    tables::{gpos::*, gsub::*, layout::*},
    types::{GlyphId16 as Id, Tag},
};

const LOWER: &str = "abcdefghijklmnopqrstuvwxyzàâäçéèêëîïôöùûüÿæœ";
const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZÀÂÄÇÉÈÊËÎÏÔÖÙÛÜŸÆŒ";
const SYMBOLS: &str =
    "0123456789!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~«»‹›’‘“”€…·•°–—‐‑−×′″ \u{a0}\u{2009}\u{202f}";

pub(super) struct Plan {
    pub cmap: BTreeMap<char, Id>,
    pub glyphs: Vec<(Form, Drawing)>,
    pub gsub: Gsub,
    pub gpos: Option<Gpos>,
}

type Substitutions = BTreeMap<Id, Id>;
#[derive(Default)]
struct Rules {
    lookups: Vec<SubstitutionLookup>,
    features: BTreeMap<Tag, Vec<u16>>,
}

fn scripts(count: usize) -> ScriptList {
    let lang = LangSys::new((0..count as u16).collect());
    ScriptList::new(
        [b"DFLT", b"latn"]
            .map(|tag| ScriptRecord::new(Tag::new(tag), Script::new(Some(lang.clone()), vec![])))
            .into(),
    )
}
impl Rules {
    fn push(&mut self, tag: Option<&[u8; 4]>, lookup: SubstitutionLookup) -> u16 {
        let index = self.lookups.len() as u16;
        if let Some(tag) = tag {
            self.features.entry(Tag::new(tag)).or_default().push(index)
        }
        self.lookups.push(lookup);
        index
    }
    fn single(&mut self, tag: Option<&[u8; 4]>, map: Substitutions) -> u16 {
        let sub = SingleSubst::format_2(map.keys().copied().collect(), map.into_values().collect());
        self.push(
            tag,
            SubstitutionLookup::Single(Lookup::new(LookupFlag::empty(), vec![sub])),
        )
    }
    fn contextual(&mut self, map: Substitutions, neighbors: Vec<Id>, before: bool) {
        if map.is_empty() || neighbors.is_empty() {
            return;
        }
        let input = map.keys().copied().collect();
        let sub = self.single(None, map);
        let context = vec![CoverageTable::from(neighbors)];
        let (back, ahead) = if before {
            (vec![], context)
        } else {
            (context, vec![])
        };
        let rule = ChainedSequenceContext::format_3(
            back,
            vec![input],
            ahead,
            vec![SequenceLookupRecord::new(0, sub)],
        );
        self.push(
            Some(b"calt"),
            SubstitutionLookup::ChainContextual(Lookup::new(
                LookupFlag::empty(),
                vec![rule.into()],
            )),
        );
    }
    fn build(self) -> Gsub {
        let features = self
            .features
            .into_iter()
            .map(|(tag, ids)| FeatureRecord::new(tag, Feature::new(None, ids)))
            .collect::<Vec<_>>();
        Gsub::new(
            scripts(features.len()),
            FeatureList::new(features),
            LookupList::new(self.lookups),
        )
    }
}
/// Horizontal extent of the sampled centerline, including marks.
fn ink(drawing: &Drawing) -> Option<(f64, f64)> {
    let xs = drawing
        .components
        .iter()
        .flat_map(|c| c.bodies.iter().chain(&c.marks))
        .flatten()
        .map(|s| s.xy.x);
    xs.fold(None, |span, x| {
        let (lo, hi) = span.unwrap_or((x, x));
        Some((lo.min(x), hi.max(x)))
    })
}

/// Close the room of an absent lead-in after a capital that ends with a
/// lift, as the engine does. `lift` is the engine's gap after a lift in
/// font units. Classes quantize the side bearings to `STEP` units.
fn capital_gaps(glyphs: &[(Form, Drawing)], lift: f64) -> Option<PositionLookup> {
    const STEP: f64 = 8.;
    let mut firsts = BTreeMap::new();
    let mut seconds = BTreeMap::new();
    for (i, (form, drawing)) in glyphs.iter().enumerate() {
        let Some((left, right)) = ink(drawing) else {
            continue;
        };
        let id = Id::new(i as u16 + 1);
        if form.ch.is_uppercase() && drawing.exit == Entry::Fresh {
            let bearing = f64::from(drawing.advance) - right;
            firsts.insert(id, (bearing / STEP).round() as i32);
        } else if form.ch.is_lowercase() && form.entry == Entry::Fresh {
            seconds.insert(id, (left / STEP).round() as i32);
        }
    }
    let classes = |map: &BTreeMap<Id, i32>| {
        let mut keys: Vec<_> = map.values().copied().collect();
        keys.sort_unstable();
        keys.dedup();
        keys
    };
    let (rows, columns) = (classes(&firsts), classes(&seconds));
    let class = |keys: &[i32], key| keys.binary_search(&key).unwrap() as u16 + 1;
    let records = std::iter::once(None)
        .chain(rows.iter().map(Some))
        .map(|row| {
            let cells = std::iter::once(None).chain(columns.iter().map(Some));
            Class1Record::new(
                cells
                    .map(|column| {
                        let gap = match (row, column) {
                            (Some(&a), Some(&b)) => f64::from(a + b) * STEP,
                            _ => lift,
                        };
                        let value = (lift - gap).min(0.).round() as i16;
                        Class2Record::new(
                            ValueRecord::new().with_x_advance(value),
                            ValueRecord::new(),
                        )
                    })
                    .collect(),
            )
        })
        .collect::<Vec<_>>();
    if records
        .iter()
        .flat_map(|r| &r.class2_records)
        .all(|r| r.value_record1.x_advance == Some(0))
    {
        return None;
    }
    let first = firsts
        .iter()
        .map(|(&id, &k)| (id, class(&rows, k)))
        .collect();
    let second = seconds
        .iter()
        .map(|(&id, &k)| (id, class(&columns, k)))
        .collect();
    Some(PositionLookup::Pair(Lookup::new(
        LookupFlag::empty(),
        vec![PairPos::format_2(
            firsts.keys().copied().collect(),
            first,
            second,
            records,
        )],
    )))
}

fn kern(glyphs: &[(Form, Drawing)], lift: f64) -> Gpos {
    let mut stems = Vec::new();
    let mut pairs = Vec::new();
    for (i, (form, _)) in glyphs.iter().enumerate() {
        let id = Id::new(i as u16 + 1);
        if form.ch == 't' {
            stems.push(id)
        }
        if form.ch.is_uppercase() || form.ch.is_whitespace() {
            let extra = if form.ch.is_whitespace() { 64 } else { 132 };
            pairs.push(PairValueRecord::new(
                id,
                ValueRecord::new().with_x_advance(extra),
                ValueRecord::new(),
            ));
        }
    }
    let sets = vec![PairSet::new(pairs); stems.len()];
    let mut lookups = vec![PositionLookup::Pair(Lookup::new(
        LookupFlag::empty(),
        vec![PairPos::format_1(stems.into(), sets)],
    ))];
    lookups.extend(capital_gaps(glyphs, lift));
    Gpos::new(
        scripts(1),
        FeatureList::new(vec![FeatureRecord::new(
            Tag::new(b"kern"),
            Feature::new(None, (0..lookups.len() as u16).collect()),
        )]),
        LookupList::new(lookups),
    )
}

fn add(glyphs: &mut Vec<(Form, Drawing)>, p: &FontParams, form: Form) -> Result<Id, &'static str> {
    glyphs.push((form, p.draw(form)?));
    Ok(Id::new(glyphs.len() as u16))
}

impl FontParams {
    pub(super) fn plan(&self) -> Result<Plan, &'static str> {
        let mut glyphs = Vec::new();
        let mut cmap = BTreeMap::new();
        let mut rules = Rules::default();
        for ch in [LOWER, UPPER, SYMBOLS].into_iter().flat_map(str::chars) {
            cmap.insert(ch, add(&mut glyphs, self, Form::new(ch))?);
        }
        let mut bases: Vec<_> = LOWER.chars().map(|ch| cmap[&ch]).collect();
        if self.ligatures {
            let id = add(
                &mut glyphs,
                self,
                Form {
                    li: true,
                    ..Form::new('l')
                },
            )?;
            bases.push(id);
            let li = Ligature::new(id, vec![cmap[&'i']]);
            let sub =
                LigatureSubst::format_1(vec![cmap[&'l']].into(), vec![LigatureSet::new(vec![li])]);
            rules.push(
                Some(b"liga"),
                SubstitutionLookup::Ligature(Lookup::new(LookupFlag::empty(), vec![sub])),
            );
        }
        let print_only =
            self.school_forms && self.school.print_capitals && self.capitals == Capitals::Plain;
        if self.ornate && !print_only {
            let mut ornate = Substitutions::new();
            for ch in UPPER.chars() {
                let plain = cmap[&ch];
                let decorated = add(
                    &mut glyphs,
                    self,
                    Form {
                        ornate: true,
                        ..Form::new(ch)
                    },
                )?;
                ornate.insert(plain, decorated);
                if self.capitals != Capitals::Plain {
                    cmap.insert(ch, decorated);
                }
            }
            if self.capitals == Capitals::Word {
                // Starting ornate also handles the very first glyph in a run.
                // Include both capital forms and li, already substituted by liga.
                let inside = glyphs
                    .iter()
                    .enumerate()
                    .filter(|(_, (form, _))| form.ch.is_alphanumeric())
                    .map(|(i, _)| Id::new(i as u16 + 1))
                    .collect();
                let plain = ornate.iter().map(|(&a, &b)| (b, a)).collect();
                rules.contextual(plain, inside, false);
            }
            // An explicit ss01 request can still select all ornate capitals.
            rules.single(Some(b"ss01"), ornate);
        }
        // The cmap starts at a lift, with a terminal exit. First switch to
        // outgoing forms before lowercase. Then choose the incoming stroke
        // from the actual exit of the preceding (possibly substituted) glyph.
        let mut medial = Substitutions::new();
        let mut next = Vec::new();
        let mut incoming = Vec::new();
        for id in bases {
            let form = glyphs[id.to_u16() as usize - 1].0;
            // As in the engine, the pen lifts before these letters. A hooked
            // f starts on its upper hook (Écriture B).
            let lift = self.school_forms
                && ((self.school.lift_before_rounds
                    && (letters::round(form.ch) || form.ch == 'x'))
                    || (self.school.hooked_f() && form.ch == 'f'));
            let outgoing = Form {
                terminal: false,
                ..form
            };
            let ink = self.draw(outgoing)?;
            let joins = ink.exit != Entry::Fresh;
            if joins {
                glyphs.push((outgoing, ink));
                medial.insert(id, Id::new(glyphs.len() as u16));
            }
            if !lift {
                next.push(id);
                incoming.push(id);
                if joins {
                    incoming.push(medial[&id])
                }
            }
        }
        rules.contextual(medial, next, true);
        let mut entries = Vec::new();
        for entry in [Entry::Low, Entry::High] {
            if !glyphs.iter().any(|(_, d)| d.exit == entry) {
                continue;
            }
            let mut map = Substitutions::new();
            for &id in &incoming {
                let form = glyphs[id.to_u16() as usize - 1].0;
                map.insert(id, add(&mut glyphs, self, Form { entry, ..form })?);
            }
            entries.push((entry, map));
        }
        for (entry, map) in entries {
            let exits = glyphs
                .iter()
                .enumerate()
                .filter(|(_, (_, d))| d.exit == entry)
                .map(|(i, _)| Id::new(i as u16 + 1))
                .collect();
            rules.contextual(map, exits, false);
        }
        // Keep the entire font within the gesture reader's 512-record limit.
        if self.alternates {
            let count = glyphs.len();
            for (variant, tag) in [(-1, b"ss02"), (1, b"ss03")] {
                let mut map = Substitutions::new();
                for i in 0..count {
                    let form = glyphs[i].0;
                    if "emnol".contains(form.ch) && !form.li {
                        map.insert(
                            Id::new(i as u16 + 1),
                            add(&mut glyphs, self, Form { variant, ..form })?,
                        );
                    }
                }
                rules.single(Some(tag), map);
            }
        }
        let lift = crate::handwriting::LIFT_GAP * self.pen.width * self.x_height * EM / 0.42
            * self.letter_width
            + EM * self.letter_spacing;
        let gpos = self.kerning.then(|| kern(&glyphs, lift));
        Ok(Plan {
            cmap,
            glyphs,
            gsub: rules.build(),
            gpos,
        })
    }
}
