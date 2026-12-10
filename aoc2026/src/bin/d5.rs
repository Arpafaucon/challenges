use std::collections::HashSet;

use aoc2026::cli::Args;
use clap::Parser;

use crate::Command::Multiply;

const BASE_TEN: u8 = 10;
const BASE_EIGHT: u8 = 8;

#[derive(Debug)]
enum Command {
    // [A]
    Append(u8),
    // [*A]
    Multiply(u8),
    // [/A]
    Divide(u8),
    // [A->B]
    Replace(u8, u8),
    // [oct]
    Oct,
    // [bksp]
    Bksp,
}

impl TryFrom<&str> for Command {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        println!("Parsing {value}");
        let inner = value
            .strip_prefix("[")
            .ok_or("missing prefix")?
            .strip_suffix("]")
            .ok_or("missing suffix")?;
        match inner {
            "oct" => Ok(Self::Oct),
            "bksp" => Ok(Self::Bksp),
            u if let Some(i) = u.find("->") => {
                let a: u8 = u[..i].parse().map_err(|_| "convert a->")?;
                let b: u8 = u[i + 2..].parse().map_err(|_| "convert ->b")?;
                Ok(Self::Replace(a, b))
            }
            u if u.starts_with("*") => {
                let a: u8 = u[1..].parse().map_err(|_| "convert *a")?;
                Ok(Self::Multiply(a))
            }
            u if u.starts_with("/") => {
                let a: u8 = u[1..].parse().map_err(|_| "convert /a")?;
                Ok(Self::Divide(a))
            }
            u => {
                let a: u8 = u.parse().map_err(|_| "convert [a]")?;
                Ok(Self::Append(a))
            } // _ => Err("Unrecognized : ".to_owned() + inner)
        }
    }
}

impl Command {
    fn parse_line(instruction_line: &str) -> Result<Vec<Self>, String> {
        instruction_line.split(" ").map(Command::try_from).collect()
    }
}

#[derive(Copy, Clone, Debug)]
struct Num(u64);

fn uint_to_digits(a: u64, base: u8) -> Vec<u8> {
    let base: u64 = base.into();
    let mut digits = vec![];
    if a == 0 {
        return vec![0];
    }
    let mut remainder = a;
    while remainder > 0 {
        let rightmost: u8 = (remainder % base)
            .try_into()
            .expect("Modulo to u8 conversion");
        remainder = (remainder - rightmost as u64) / base;
        digits.push(rightmost);
    }
    digits.reverse();
    digits
}

impl Num {
    fn to_digits(self, base: u8) -> Vec<u8> {
        uint_to_digits(self.0, base)
    }

    /// Always return base ten
    fn from_digits(digits: &[u8]) -> Self {
        let mut total: u64 = 0;
        for &d in digits {
            total = BASE_TEN as u64 * total + d as u64;
        }
        Self(total)
    }

    fn mutate(self, cmd: &Command) -> Self {
        match cmd {
            Command::Append(a) => {
                let new_digits = [
                    self.to_digits(BASE_TEN),
                    uint_to_digits((*a).into(), BASE_TEN),
                ]
                .concat();
                Self::from_digits(&new_digits)
            }
            Command::Bksp => {
                let mut digits = self.to_digits(BASE_TEN);
                digits.pop();
                if digits.is_empty() {
                    Self(0)
                } else {
                    Self::from_digits(&digits)
                }
            }
            Command::Oct => Self::from_digits(&self.to_digits(BASE_EIGHT)),
            Command::Multiply(a) => Self(self.0.checked_mul(*a as u64).expect("mul overflow")),
            Command::Divide(a) => Self(self.0.checked_div(*a as u64).expect("div error")),
            Command::Replace(a, b) => {
                let digits: Vec<u8> = self
                    .to_digits(BASE_TEN)
                    .into_iter()
                    .map(|d| if d == *a { *b } else { d })
                    .collect();
                Self::from_digits(&digits)
            }
        }
    }
}

fn explore(tape: &[Command]) -> u64 {
    let mut seen = HashSet::<u64>::new();
    seen.insert(0);
    let base = Num(0);
    for cmd1 in tape {
        // if matches!(cmd1, Command::Multiply(_)) || matches!(cmd1, Command::Divide(_)) || matches!(cmd1, Command::Oct) {
        //     // a bit of fast-tracking: those operations have no effect on 0
        //     //
        //     continue;
        // }
        let o1 = base.mutate(cmd1);
        for cmd2 in tape {
            let o2 = o1.mutate(cmd2);
            for cmd3 in tape {
                let o3 = o2.mutate(cmd3);
                println!("{cmd1:?} {cmd2:?} {cmd3:?} -> {}", o3.0);
                seen.insert(o3.0);
            }
        }
    }
    seen.iter().sum()
}

fn explore_part2(tape: &[Command]) -> u64 {
    let mut seen = HashSet::<u64>::new();
    seen.insert(0);
    let mut another_round = true;
    while another_round {
        let mut new_seen = HashSet::new();
        for number in &seen {
            for cmd in tape {
                let modified = Num(*number).mutate(cmd).0;
                if modified < 10000 && !seen.contains(&modified) {
                    new_seen.insert(modified);
                }
            }
        }
        another_round = !new_seen.is_empty();
        seen.extend(&new_seen);
    }
    seen.iter().sum()
}

fn main() {
    let args = Args::parse();
    let instruction_line = std::fs::read_to_string(args.path).expect("File read");
    let commands = Command::parse_line(instruction_line.trim()).expect("line parse");
    println!("{commands:?}");
    let explored_sum = if args.part == 1 {
        explore(&commands)
    } else {
        explore_part2(&commands)
    };
    println!("Sum {explored_sum}");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn d5_example() {
        let tape = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let commands = Command::parse_line(tape).expect("line parse");
        let explored_sum = explore(&commands);
        assert_eq!(explored_sum, 4268);
    }
}
