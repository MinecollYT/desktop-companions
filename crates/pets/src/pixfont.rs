//! Own pixel font for speech bubbles: 5x7 capitals, 5-row lowercase with real descenders,
//! clear shapes (slashed zero, Z without hook, l with foot). Drawn 1:1 on the bubble's
//! pixel grid and scaled by whole numbers only, so it is always sharp.
//!
//! Cell: 2 rows for capital accents, 7 cap rows, 2 descender rows (11 rows, line = 12).
//! Latin-1 letters with accents are composed from base letter plus mark.

/// Rows per glyph cell.
pub const CELL_H: i32 = 11;
/// Line advance.
pub const LINE_H: i32 = 12;
/// First cap row in the cell (rows above: accents on capitals).
const TOP: usize = 2;
const SPACE_W: i32 = 3;

/// Glyph rows 0..9 (cap top .. descender), `#` = ink. Missing rows are empty.
const GLYPHS: &[(char, &str)] = &[
    ('A', ".###./#...#/#...#/#####/#...#/#...#/#...#"),
    ('B', "####./#...#/#...#/####./#...#/#...#/####."),
    ('C', ".###./#...#/#..../#..../#..../#...#/.###."),
    ('D', "####./#...#/#...#/#...#/#...#/#...#/####."),
    ('E', "#####/#..../#..../####./#..../#..../#####"),
    ('F', "#####/#..../#..../####./#..../#..../#...."),
    ('G', ".###./#...#/#..../#.###/#...#/#...#/.####"),
    ('H', "#...#/#...#/#...#/#####/#...#/#...#/#...#"),
    ('I', "###/.#./.#./.#./.#./.#./###"),
    ('J', "..###/...#./...#./...#./...#./#..#./.##.."),
    ('K', "#...#/#..#./#.#../##.../#.#../#..#./#...#"),
    ('L', "#..../#..../#..../#..../#..../#..../#####"),
    ('M', "#...#/##.##/#.#.#/#.#.#/#...#/#...#/#...#"),
    ('N', "#...#/##..#/#.#.#/#..##/#...#/#...#/#...#"),
    ('O', ".###./#...#/#...#/#...#/#...#/#...#/.###."),
    ('P', "####./#...#/#...#/####./#..../#..../#...."),
    ('Q', ".###./#...#/#...#/#...#/#.#.#/#..#./.##.#"),
    ('R', "####./#...#/#...#/####./#.#../#..#./#...#"),
    ('S', ".####/#..../#..../.###./....#/....#/####."),
    ('T', "#####/..#../..#../..#../..#../..#../..#.."),
    ('U', "#...#/#...#/#...#/#...#/#...#/#...#/.###."),
    ('V', "#...#/#...#/#...#/#...#/#...#/.#.#./..#.."),
    ('W', "#...#/#...#/#...#/#.#.#/#.#.#/##.##/#...#"),
    ('X', "#...#/#...#/.#.#./..#../.#.#./#...#/#...#"),
    ('Y', "#...#/#...#/.#.#./..#../..#../..#../..#.."),
    ('Z', "#####/....#/...#./..#../.#.../#..../#####"),
    ('a', "...../...../.###./....#/.####/#...#/.####"),
    ('b', "#..../#..../####./#...#/#...#/#...#/####."),
    ('c', "..../..../.###/#.../#.../#.../.###"),
    ('d', "....#/....#/.####/#...#/#...#/#...#/.####"),
    ('e', "...../...../.###./#...#/#####/#..../.####"),
    ('f', "..##/.#../####/.#../.#../.#../.#.."),
    ('g', "...../...../.####/#...#/#...#/#...#/.####/....#/.###."),
    ('h', "#..../#..../####./#...#/#...#/#...#/#...#"),
    ('i', "#/./#/#/#/#/#"),
    ('j', "..#/.../..#/..#/..#/..#/..#/..#/##."),
    ('k', "#.../#.../#..#/#.#./##../#.#./#..#"),
    ('l', "#./#./#./#./#./#./.#"),
    ('m', "...../...../##.#./#.#.#/#.#.#/#.#.#/#.#.#"),
    ('n', "...../...../####./#...#/#...#/#...#/#...#"),
    ('o', "...../...../.###./#...#/#...#/#...#/.###."),
    ('p', "...../...../####./#...#/#...#/#...#/####./#..../#...."),
    ('q', "...../...../.####/#...#/#...#/#...#/.####/....#/....#"),
    ('r', "..../..../#.##/##../#.../#.../#..."),
    ('s', "...../...../.####/#..../.###./....#/####."),
    ('t', ".#../.#../####/.#../.#../.#../..##"),
    ('u', "...../...../#...#/#...#/#...#/#...#/.####"),
    ('v', "...../...../#...#/#...#/#...#/.#.#./..#.."),
    ('w', "...../...../#...#/#...#/#.#.#/#.#.#/.#.#."),
    ('x', "...../...../#...#/.#.#./..#../.#.#./#...#"),
    ('y', "...../...../#...#/#...#/#...#/#...#/.####/....#/.###."),
    ('z', "...../...../#####/...#./..#../.#.../#####"),
    ('ß', ".##./#..#/#..#/#.#./#..#/#..#/#.#."),
    ('ı', "./././#/#/#/#/#"),
    ('0', ".###./#...#/#..##/#.#.#/##..#/#...#/.###."),
    ('1', "..#../.##../..#../..#../..#../..#../.###."),
    ('2', ".###./#...#/....#/...#./..#../.#.../#####"),
    ('3', "####./....#/....#/.###./....#/....#/####."),
    ('4', "...#./..##./.#.#./#..#./#####/...#./...#."),
    ('5', "#####/#..../####./....#/....#/#...#/.###."),
    ('6', ".###./#..../#..../####./#...#/#...#/.###."),
    ('7', "#####/....#/...#./..#../.#.../.#.../.#..."),
    ('8', ".###./#...#/#...#/.###./#...#/#...#/.###."),
    ('9', ".###./#...#/#...#/.####/....#/....#/.###."),
    ('.', "././././././#"),
    (',', "../../../../../../.#/#."),
    (':', "./././#/./././#"),
    (';', "../../../.#/../../.#/#."),
    ('!', "#/#/#/#/#/./#"),
    ('?', ".###./#...#/....#/...#./..#../...../..#.."),
    ('-', ".../.../.../###"),
    ('+', "...../...../..#../..#../#####/..#../..#.."),
    ('=', "..../..../####/..../####"),
    ('(', ".#/#./#./#./#./#./.#"),
    (')', "#./.#/.#/.#/.#/.#/#."),
    ('[', "##/#./#./#./#./#./##"),
    (']', "##/.#/.#/.#/.#/.#/##"),
    ('/', "....#/...#./...#./..#../.#.../.#.../#...."),
    ('%', "##..#/##.#./...#./..#../.#.../.#.##/#..##"),
    ('\'', "#/#"),
    ('"', "#.#/#.#"),
    ('*', ".../#.#/.#./#.#"),
    ('_', "...../...../...../...../...../...../#####"),
    ('&', ".#.../#.#../#.#../.#.../#.#.#/#..#./.##.#"),
    ('<', "..#/.#./#../.#./..#"),
    ('>', "#../.#./..#/.#./#.."),
    ('#', ".#.#./#####/.#.#./.#.#./#####/.#.#."),
    ('@', ".###./#...#/#.###/#.#.#/#.##./#..../.###."),
    ('€', ".###./#...#/####./#..../####./#...#/.###."),
    ('°', ".#./#.#/.#."),
    ('…', "...../...../...../...../...../...../#.#.#"),
    ('–', "..../..../..../####"),
    ('„', ".../.../.../.../.../.../#.#/#.#"),
    ('“', "#.#/#.#"),
    ('”', "#.#/#.#"),
    ('‚', "./././././././#"),
    ('‘', "#/#"),
    ('’', "#/#"),
    ('·', "./././#"),
    ('×', "...../...../#...#/.#.#./..#../.#.#./#...#"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    Grave,
    Acute,
    Circ,
    Tilde,
    Uml,
    Ring,
    Cedilla,
}

fn mark_rows(m: Mark) -> [&'static str; 2] {
    match m {
        Mark::Grave => ["#.", ".#"],
        Mark::Acute => [".#", "#."],
        Mark::Circ => [".#.", "#.#"],
        Mark::Tilde => [".#.#", "#.#."],
        Mark::Uml => ["#.#", "..."],
        Mark::Ring => [".#.", "#.#"],
        Mark::Cedilla => [".#", "#."],
    }
}

/// Latin-1 letters with accents: base letter plus mark.
fn decompose(c: char) -> Option<(char, Mark)> {
    use Mark::*;
    const T: &[(&str, char, &[Mark])] = &[
        ("ÀÁÂÃÄÅ", 'A', &[Grave, Acute, Circ, Tilde, Uml, Ring]),
        ("àáâãäå", 'a', &[Grave, Acute, Circ, Tilde, Uml, Ring]),
        ("ÈÉÊË", 'E', &[Grave, Acute, Circ, Uml]),
        ("èéêë", 'e', &[Grave, Acute, Circ, Uml]),
        ("ÌÍÎÏ", 'I', &[Grave, Acute, Circ, Uml]),
        ("ìíîï", 'ı', &[Grave, Acute, Circ, Uml]),
        ("ÒÓÔÕÖ", 'O', &[Grave, Acute, Circ, Tilde, Uml]),
        ("òóôõö", 'o', &[Grave, Acute, Circ, Tilde, Uml]),
        ("ÙÚÛÜ", 'U', &[Grave, Acute, Circ, Uml]),
        ("ùúûü", 'u', &[Grave, Acute, Circ, Uml]),
        ("ÇçÑñÝýÿ", ' ', &[]),
    ];
    for (set, base, marks) in T {
        if let Some(i) = set.chars().position(|x| x == c)
            && *base != ' '
        {
            return Some((*base, marks[i]));
        }
    }
    match c {
        'Ç' => Some(('C', Cedilla)),
        'ç' => Some(('c', Cedilla)),
        'Ñ' => Some(('N', Tilde)),
        'ñ' => Some(('n', Tilde)),
        'Ý' => Some(('Y', Acute)),
        'ý' => Some(('y', Acute)),
        'ÿ' => Some(('y', Uml)),
        _ => None,
    }
}
fn base(c: char) -> Option<&'static str> {
    GLYPHS.iter().find(|(g, _)| *g == c).map(|(_, s)| *s)
}

/// Glyph as cell rows (CELL_H rows of equal width), `None` = not in the font.
fn glyph(c: char) -> Option<Vec<Vec<bool>>> {
    let (b, mark) = match base(c) {
        Some(s) => (s, None),
        None => {
            let (bc, m) = decompose(c)?;
            (base(bc)?, Some(m))
        }
    };
    let rows: Vec<&str> = b.split('/').collect();
    let bw = rows.iter().map(|r| r.len()).max().unwrap_or(1);
    let mw = mark.map_or(0, |m| mark_rows(m)[0].len());
    let w = bw.max(mw);
    let off = (w - bw) / 2;
    let mut cell = vec![vec![false; w]; CELL_H as usize];
    for (y, r) in rows.iter().enumerate() {
        for (x, ch) in r.chars().enumerate() {
            if ch == '#' {
                cell[TOP + y][off + x] = true;
            }
        }
    }
    if let Some(m) = mark {
        let mr = mark_rows(m);
        let lower = rows[0].chars().all(|c| c == '.');
        // Capitals: accent above the cap line; lowercase: in the free rows above the x-height.
        let y0 = match m {
            Mark::Cedilla => TOP + 7,
            _ if lower => TOP,
            _ => 0,
        };
        let mo = (w - mw) / 2 + if mw < w && m != Mark::Uml { (w - mw) % 2 } else { 0 };
        for (dy, r) in mr.iter().enumerate() {
            for (x, ch) in r.chars().enumerate() {
                if ch == '#' && mo + x < w {
                    cell[y0 + dy][mo + x] = true;
                }
            }
        }
    }
    Some(cell)
}

/// True if every character can be drawn (otherwise the caller falls back to a system font).
pub fn covers(text: &str) -> bool {
    text.chars().all(|c| c == ' ' || c == '\n' || glyph(c).is_some())
}

/// Width of a single line in font pixels (1 pixel gap between glyphs).
pub fn width(text: &str) -> i32 {
    let mut w = 0;
    let mut first = true;
    for c in text.chars() {
        let cw = if c == ' ' { SPACE_W } else { glyph(c).map_or(SPACE_W, |g| g[0].len() as i32) };
        w += cw + if first { 0 } else { 1 };
        first = false;
    }
    w
}

/// Word wrap at spaces (and `\n`), never inside a word; an overlong word gets its own line.
pub fn wrap(text: &str, max_w: i32) -> Vec<String> {
    let mut out = Vec::new();
    for para in text.split('\n') {
        let mut line = String::new();
        for word in para.split(' ').filter(|w| !w.is_empty()) {
            let cand = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && width(&cand) > max_w {
                out.push(std::mem::take(&mut line));
                line = word.to_string();
            } else {
                line = cand;
            }
        }
        out.push(line);
    }
    out
}

/// Draws one line with its cell top at (x, y) into a pixel buffer (font pixels = buffer pixels).
pub fn draw(text: &str, x: i32, y: i32, color: u32, buf: &mut [u32], bw: i32, bh: i32) {
    let mut cx = x;
    for c in text.chars() {
        if c == ' ' {
            cx += SPACE_W + 1;
            continue;
        }
        let Some(g) = glyph(c) else {
            cx += SPACE_W + 1;
            continue;
        };
        for (gy, row) in g.iter().enumerate() {
            for (gx, &on) in row.iter().enumerate() {
                let (px, py) = (cx + gx as i32, y + gy as i32);
                if on && px >= 0 && py >= 0 && px < bw && py < bh {
                    buf[(py * bw + px) as usize] = color;
                }
            }
        }
        cx += g[0].len() as i32 + 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glyph_rows_consistent() {
        for (c, s) in GLYPHS {
            let rows: Vec<&str> = s.split('/').collect();
            assert!(rows.len() <= 9, "{c}: too many rows");
            let w = rows[0].len();
            assert!(rows.iter().all(|r| r.len() == w), "{c}: ragged rows");
        }
    }

    #[test]
    fn german_and_english_covered() {
        for t in ["Wecker: Pause machen", "Du hast: Zylinder (Selten)", "Größe Übel Äpfel ß", "Update 0.2.0 is here! Right-click me.", "Doppelt! +25 Münzen", "Ça, señor, naïve café"] {
            assert!(covers(t), "{t}");
        }
        assert!(!covers("会議"));
    }

    #[test]
    fn umlaut_marks_placed() {
        // Ä: dots above the cap line, Ö/ö: dots present, base unchanged.
        let a = glyph('Ä').unwrap();
        assert!(a[0].iter().any(|&p| p), "capital accent in the top rows");
        assert_eq!(&a[2..], &glyph('A').unwrap()[2..]);
        let o = glyph('ö').unwrap();
        assert!(o[TOP].iter().any(|&p| p), "lowercase accent above x-height");
        assert!(!o[TOP + 1].iter().any(|&p| p), "gap row");
    }

    #[test]
    fn wraps_at_word_boundaries() {
        let lines = wrap("Erinnerung: Steuererklärungsunterlagen zusammensuchen", 80);
        assert_eq!(lines, vec!["Erinnerung:", "Steuererklärungsunterlagen", "zusammensuchen"]);
        assert!(lines.iter().all(|l| !l.ends_with(' ')));
        assert_eq!(wrap("a\nb", 100), vec!["a", "b"]);
        assert_eq!(width("ab"), 5 + 1 + 5);
    }
}
