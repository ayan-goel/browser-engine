//! A single bounded run. No font bytes, font paths or text come from the shaper.
#![forbid(unsafe_code)]
mod select;
use engine::font::{Font, PositionedGlyph};
use std::io::{Read, Write};

const RUNS: [&str; 4] = ["שלום", "שָׁלוֹם", "עִבְרִית", "שלום עולם"];
const RECORD: usize = 20;

fn parse(data: &[u8]) -> Option<(&'static str, Vec<PositionedGlyph>)> {
    if data.get(..4)? != b"HBR1" {
        return None;
    }
    let text = *RUNS.get(*data.get(4)? as usize)?;
    let words = data.get(5..)?;
    if words.is_empty() || words.len() > 4096 * RECORD || words.len() % RECORD != 0 {
        return None;
    }
    let glyphs = words
        .chunks_exact(RECORD)
        .map(|record| {
            let mut parts = record.chunks_exact(4);
            let mut next = || parts.next().unwrap().try_into().unwrap();
            PositionedGlyph {
                id: u32::from_le_bytes(next()),
                cluster: u32::from_le_bytes(next()),
                x_offset: i32::from_le_bytes(next()),
                y_offset: i32::from_le_bytes(next()),
                x_advance: i32::from_le_bytes(next()),
            }
        })
        .collect();
    Some((text, glyphs))
}

fn main() -> std::process::ExitCode {
    let mut bytes = Vec::new();
    std::io::stdin()
        .take((4096 * RECORD + 6) as u64)
        .read_to_end(&mut bytes)
        .unwrap();
    let reject = std::process::ExitCode::from(2);
    let Some((text, glyphs)) = parse(&bytes) else {
        return reject;
    };
    let face = Font::bundled().unwrap();
    let mut output = Vec::new();
    for px in [24, 48] {
        let size = select::size(px);
        let Ok(mask) = face.rasterize_rtl(text, size, &glyphs, || false) else {
            return reject;
        };
        let total: i64 = glyphs.iter().map(|g| i64::from(g.x_advance)).sum();
        assert_eq!(mask.advance, total as f64 * size / 2048.);
        assert_eq!(mask.width * mask.height, mask.alpha.len());
        assert!(mask.alpha.iter().any(|&v| v > 0));
        for value in [mask.left, mask.top, mask.width as i32, mask.height as i32] {
            output.extend(value.to_le_bytes());
        }
        output.extend(mask.alpha);
    }
    std::io::stdout().write_all(&output).unwrap();
    std::process::ExitCode::SUCCESS
}
