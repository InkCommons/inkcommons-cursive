//! East Asian cells on a 20 by 20 grid, with the horizontal baseline at row 16.
use super::strokes::draw;
use crate::{handwriting::Pen, Gesture, LayoutError};
pub(super) const PITCH: f64 = 1.42;

pub(super) fn is_cell(c: char) -> bool {
    matches!(c,'\u{3000}'..='\u{30ff}'|'\u{3400}'..='\u{9fff}'|'가'..='힣'|'（'|'）')
}

pub(super) fn cell(c: char, index: u32) -> Result<Gesture, LayoutError> {
    draw_cell(c, index, false)
}

pub(super) fn vertical_cell(c: char, index: u32) -> Result<Gesture, LayoutError> {
    draw_cell(c, index, true)
}

fn draw_cell(c: char, index: u32, vertical: bool) -> Result<Gesture, LayoutError> {
    let mut pen = Pen::default();
    let mut part = |data, x: f64, y: f64, w: f64, h: f64| {
        draw(
            &mut pen,
            data,
            index,
            |a, b| ((x + a * w / 20.) * 0.066, (y + b * h / 20. - 16.) * 0.066),
            false,
        );
    };
    if ('가'..='힣').contains(&c) {
        hangul(c, &mut part);
    } else if matches!(c, 'ぁ'..='ゖ' | 'ァ'..='ヺ') {
        super::kana::draw(c, vertical, &mut part)?;
    } else {
        let path=match c{
            '一'=>"1 10 q 10 10 19 9",
            '二'=>"4 5 16 4;1 16 19 15",
            '三'=>"3 4 17 3;5 10 15 9;1 17 19 16",
            '十'=>"1 8 19 7;10 1 10 19",
            '人'=>"10 1 q 10 13 1 18;10 5 q 13 15 19 18",
            '大'=>"2 8 18 7;10 1 q 10 14 1 19;10 7 q 13 15 19 18",
            '山'=>"10 1 10 16;2 6 2 17 18 16;18 5 18 18",
            '川'=>"4 2 q 5 15 1 19;10 4 10 16;17 1 17 19",
            '口'=>"3 3 4 17;3 4 17 3 16 17;4 16 16 16",
            '日'=>"4 2 5 19;4 3 16 2 16 19;5 10 15 9;5 17 16 17",
            '月'=>"6 2 q 7 15 2 19;6 3 16 2 16 18 q 16 20 13 18;6 8 15 7;6 13 15 12",
            '木'=>"2 7 18 6;10 1 10 19;9 7 q 7 13 1 17;11 7 q 14 13 19 16",
            '本'=>"2 6 18 5;10 1 10 19;9 6 q 7 12 1 16;11 6 q 15 13 19 15;6 15 14 14",
            '中'=>"2 5 3 14;2 6 18 5 17 13;3 13 17 12;10 1 10 19",
            '文'=>"9 1 11 4;1 6 19 5;14 6 q 11 16 1 19;5 7 q 9 15 19 18",
            '天'=>"3 3 17 2;1 9 19 8;10 3 q 10 16 1 19;10 8 q 14 17 19 18",
            '你'=>"6 1 q 4 7 1 10;4 6 4 19;11 1 q 10 5 7 8;10 5 19 4 17 8;13 7 13 18 10 17;10 10 7 15;16 10 19 15",
            '好'=>"6 1 2 12 9 17;8 5 q 8 16 1 19;1 8 10 7;10 3 18 2 14 8;14 8 q 17 22 11 17;9 10 19 9",
            '字'=>"9 1 11 3;3 4 2 8;3 5 18 4 16 7;6 8 14 7 10 11;10 11 q 13 22 7 17;2 13 18 12",
            '。'=>"5 15 c 1 15 1 19 5 19 c 8 19 8 15 5 15",
            '、'=>"2 14 q 5 15 6 18",
            '…' if vertical => "10 3 10 4;10 9 10 10;10 15 10 16",
            '・'=>"10 9 10 11",
            'ー'=>"2 10 q 8 11 18 10",
            '「'=>"17 2 10 2 10 17",
            '」'=>"10 3 10 18 3 18",
            '『'=>"18 1 9 1 9 18;18 4 12 4 12 18",
            '』'=>"8 2 8 16 2 16;11 2 11 19 2 19",
            '（'=>"14 1 q 4 10 14 19",
            '）'=>"6 1 q 16 10 6 19",
            _=>return Err(LayoutError::UnsupportedCharacter(c)),
        };
        if vertical && matches!(c, '、' | '。') {
            part(path, 11., -12., 20., 20.);
        } else {
            part(path, 0., 0., 20., 20.);
        }
    }
    if vertical && unicode_vo::char_orientation(c) == unicode_vo::Orientation::TransformedOrRotated
    {
        // Clockwise around grid point (10, 10), with y increasing downwards.
        for p in &mut pen.points {
            (p.x, p.y) = (4. * 0.066 - p.y, p.x - 16. * 0.066);
        }
    }
    Ok(Gesture {
        points: pen.points,
        ..Default::default()
    })
}

// Unicode §3.12. Decompose a modern syllable into leading consonant,
// vowel and optional ending. Coordinates below are local to each part.
pub(super) type Part<'a> = dyn FnMut(&'static str, f64, f64, f64, f64) + 'a;
const ONSET: [&str; 19] = [
    "g", "gg", "n", "d", "dd", "r", "m", "b", "bb", "s", "ss", "o", "j", "jj", "c", "k", "t", "p",
    "h",
];
const FINAL: [&str; 28] = [
    "", "g", "gg", "gs", "n", "nj", "nh", "d", "r", "rg", "rm", "rb", "rs", "rt", "rp", "rh", "m",
    "b", "bs", "s", "ss", "o", "j", "c", "k", "t", "p", "h",
];
fn consonant(s: &str, part: &mut Part<'_>, x: f64, y: f64, w: f64, h: f64) {
    if s.len() == 2 {
        consonant(&s[..1], part, x, y, w * 0.49, h);
        consonant(&s[1..], part, x + w * 0.51, y, w * 0.49, h);
        return;
    }
    let path = match s {
        "g" => "1 2 18 2 q 17 11 6 19",
        "n" => "2 1 2 18 19 18",
        "d" => "1 2 18 2;2 2 2 18 19 18",
        "r" => "1 2 18 2 18 10;2 10 18 10;2 10 2 18 19 18",
        "m" => "2 1 2 19;2 2 18 2 18 19;2 18 18 18",
        "b" => "2 1 2 19;18 1 18 19;2 9 18 9;2 18 18 18",
        "s" => "11 1 q 10 12 1 18;10 8 q 14 15 19 18",
        "o" => "10 2 c -1 2 -1 19 10 19 c 21 19 21 2 10 2",
        "j" => "1 2 18 2;11 2 q 10 11 1 18;10 9 19 18",
        "c" => "7 1 12 2;1 5 19 5;11 5 q 10 13 1 19;10 10 19 19",
        "k" => "1 2 18 2 q 17 11 6 19;2 9 16 9",
        "t" => "1 2 18 2;2 10 18 10;2 2 2 18 19 18",
        "p" => "1 2 19 2;5 2 6 18;15 2 14 18;1 18 19 18",
        "h" => "7 1 13 2;1 5 19 5;10 8 c 0 8 0 19 10 19 c 20 19 20 8 10 8",
        _ => unreachable!(),
    };
    part(path, x, y, w, h)
}

fn hangul(c: char, part: &mut Part<'_>) {
    let n = (c as usize) - 0xac00;
    let (a, v, b) = (n / 588, (n / 28) % 21, n % 28);
    let bottom = if b == 0 { 20. } else { 13. };
    let (under, side) = match v {
        8 | 12 | 13 | 17 | 18 => (Some(v), None),
        9..=11 => (Some(8), Some([0, 1, 20][v - 9])),
        14..=16 => (Some(13), Some([4, 5, 20][v - 14])),
        19 => (Some(18), Some(20)),
        _ => (None, Some(v)),
    };
    let w = if side.is_some() { 12. } else { 20. };
    if let Some(idx) = under {
        consonant(ONSET[a], part, 1., 0., w - 2., bottom * 0.6);
        let path = match idx {
            8 => "10 1 10 17;0 17 20 17",
            12 => "7 1 7 17;13 1 13 17;0 17 20 17",
            13 => "0 3 20 3;10 3 10 20",
            17 => "0 3 20 3;7 3 7 20;13 3 13 20",
            _ => "0 10 20 10",
        };
        part(path, 0., bottom * 0.63, w, bottom * 0.35);
    } else {
        consonant(ONSET[a], part, 0., bottom * 0.12, w - 1., bottom * 0.78);
    }
    if let Some(idx) = side {
        let path = match idx {
            0 => "7 0 7 20;7 9 20 9",
            1 => "4 0 4 20;4 9 17 9;17 0 17 20",
            2 => "7 0 7 20;7 6 20 6;7 13 20 13",
            3 => "4 0 4 20;4 6 17 6;4 13 17 13;17 0 17 20",
            4 => "0 9 12 9;12 0 12 20",
            5 => "0 9 8 9;8 0 8 20;18 0 18 20",
            6 => "0 6 12 6;0 13 12 13;12 0 12 20",
            7 => "0 6 8 6;0 13 8 13;8 0 8 20;18 0 18 20",
            20 => "10 0 10 20",
            _ => unreachable!(),
        };
        part(path, w, 0., 8., bottom);
    }
    if b != 0 {
        consonant(FINAL[b], part, 2., 14., 16., 6.)
    }
}
