use std::collections::{BinaryHeap, HashMap};

use aoc2026::read_lines;
use clap::Parser;

type IdType = u32;

/// A weird payload type whose comparison function only looks at v
struct Payload<K: Eq, V: Ord + Eq, const REV: bool> {
    k: K,
    v: V,
}

impl<K: Eq, V: Ord + Eq, const REV: bool>PartialEq for Payload<K,V,REV> {
fn eq(&self, other: &Self) -> bool {
    self.v.eq(&other.v)
}
}

impl<K: Eq, V: Ord + Eq, const REV: bool> Eq for Payload<K, V, REV> {
}

impl<K: Eq, V: Ord + Eq, const REV: bool> Ord for Payload<K, V, REV> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let s = self.v.cmp(&other.v);
        if REV { s.reverse() } else { s }
    }
}

impl<K: Eq, V: Ord + Eq, const REV: bool> PartialOrd for Payload<K, V, REV> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn extract_top_n_from_iterator<HT: Ord>(input: impl Iterator<Item = HT>, max: usize) -> Vec<HT> {
    let mut heap: BinaryHeap<HT> = input.collect();
    let mut out = Vec::<HT>::with_capacity(max);
    for _ in 0..max {
        if let Some(ht) = heap.pop() {
            out.push(ht);
        }
    }
    out
}

fn extract_bottom_n_vals(input: &[(IdType, u32)], max: usize) -> Vec<(IdType, u32)> {
    let iter = input
        .iter()
        .map(|(k, v)| Payload::<IdType, u32, true> { k: *k, v: *v });
    extract_top_n_from_iterator(iter, max)
        .into_iter()
        .map(|Payload { k, v }| (k, v))
        .collect()
}

fn extract_top_n_vals(input: &[(IdType, u32)], max: usize) -> Vec<(IdType, u32)> {
    let iter = input
        .iter()
        .map(|(k, v)| Payload::<IdType, u32, false> { k: *k, v: *v });
    extract_top_n_from_iterator(iter, max)
        .into_iter()
        .map(|Payload { k, v }| (k, v))
        .collect()
}

#[derive(Debug, Parser)]
#[command()]
struct Args {
    /// Enable the "twist" logic (second part of the day)
    #[arg(long, default_value_t = false)]
    pm: bool,
    /// Input data path
    #[arg(long)]
    path: String,
}

fn count_values(filepath: &str) -> Vec<(IdType, u32)> {
    let data = read_lines(filepath)
        .collect::<Result<Vec<String>, _>>()
        .unwrap();
    let entry_counts = data.iter().fold(HashMap::<u32, u32>::new(), |mut acc, line| {
        let elt_as_int: u32 = line.parse().unwrap();
        let entry = acc.entry(elt_as_int).or_insert(0);
        *entry = entry.checked_add(1).unwrap();
        acc
    });
    let entry_counts_gathered: Vec<(IdType, u32)> = entry_counts.into_iter().collect();
    entry_counts_gathered
}

fn main() {
    let args = Args::parse();
    println!("{}, {}", args.pm, args.path);
    // obj: get the top 3 objects
    // we'll do that in a O(N) pass by having a set of 3 elements and dropping the smallest one
    let entry_counts = count_values(&args.path);
    let top_three = if args.pm {
        extract_bottom_n_vals(&entry_counts, 3)
    } else {
        extract_top_n_vals(&entry_counts, 3)
    };
    assert_eq!(top_three.len(), 3);
    let result = top_three[0].0 * top_three[1].0 * top_three[2].0;
    println!("-> {result}")
}
