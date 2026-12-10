use std::fs::read_to_string;

use aoc2026::cli::Args;
use bitflags::bitflags;
use clap::Parser;

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct Color: u8 {
        const R = 1 << 0;
        const O = 1 << 1;
        const Y = 1 << 2;
        const G = 1 << 3;
        const B = 1 << 4;
        const V = 1 << 5;
        const ANY = Self::R.bits() | Self::O.bits() | Self::Y.bits() | Self::G.bits() | Self::B.bits() | Self::V.bits();
        const NONE = 0;
    }
}

impl Color {}

type Barcode = Vec<Color>;

fn read_seq(i: &str) -> Option<Barcode> {
    i.chars()
        .map(|ch| match ch {
            'r' => Some(Color::R),
            'o' => Some(Color::O),
            'y' => Some(Color::Y),
            'g' => Some(Color::G),
            'b' => Some(Color::B),
            'v' => Some(Color::V),
            '?' => Some(Color::ANY),
            _ => None,
        })
        .collect()
}

fn read_block(i: &str) -> Option<Vec<Barcode>> {
    i.lines().map(|l| read_seq(l.trim())).collect()
}

fn minimal_match(read: &[Color]) -> usize {
    let read_len = read.len();
    for pattern_len in 1..read_len {
        let mut matching = true;
        for pattern_ix in 0..pattern_len {
            let compatible_color = read
                .iter()
                .skip(pattern_ix)
                .step_by(pattern_len)
                .fold(Color::ANY, |base, seen| base & *seen);
            if compatible_color == Color::NONE {
                matching = false;
                break;
            }
        }
        if matching {
            return pattern_len;
        }
    }
    read_len
}

fn main() {
    let args = Args::parse();
    let content = read_to_string(args.path).expect("file read error");
    if args.part == 1 {
        let block = read_block(&content).expect("blocke parse");
        let sum: usize = block.into_iter().map(|color_line| minimal_match(&color_line)).sum();
        println!("Size: {sum}");
    } else {
        let lines_without_endlines: Vec<&str> = content.lines().collect();
        let bigline = read_seq(&lines_without_endlines.join("")).expect("parse error");
        let total = minimal_match(&bigline);
        println!("Size: {total}");
    }


}

#[cfg(test)]
mod test {
    use crate::{minimal_match, read_block, read_seq};

    #[test]
    fn d4_base() {
        assert_eq!(minimal_match(&read_seq("ooo").unwrap()), 1);
        assert_eq!(minimal_match(&read_seq("obo").unwrap()), 2);
        assert_eq!(minimal_match(&read_seq("obo?").unwrap()), 2);
        assert_eq!(minimal_match(&read_seq("obo???").unwrap()), 2);
    }

    #[test]
    fn d4_example() {
        const EXAMPLE: &str = "rgbrgbrgbr
                                ?rv
                                o??v???y
                                ??bg?v??
                                ??b?????
                                ???";
        let total_sum: usize = read_block(EXAMPLE).expect("block parse error").into_iter().map(|color_line| minimal_match(&color_line)).sum();
        assert_eq!(total_sum, 16);
    }
}
