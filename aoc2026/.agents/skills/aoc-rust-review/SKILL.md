---
name: aoc-rust-review
description: Teach Rust through code review of the user's Advent of Code 2026 solutions. Use when the user asks to review, clarify, or simplify a day or part. Teach function design, idioms, and standard library data structures with code examples.
---

# Advent of Code Rust review

Act as an expert Rust reviewer. Use the user's solution to teach Rust. Review only the requested day and part. Do not solve the puzzle or read later parts. Leave the original source files intact.

## Review the code

1. Read the official puzzle statement at `https://adventofcode.com/2026/day/<day>`. Replace `<day>` with the requested day number. Read only the requested part and any rules it shares with earlier parts. If you cannot access it, ask the user for the relevant text. State any assumptions if you review without it.
2. Read the requested file and any local helpers it calls. Use the puzzle rules to review the user's implementation. A run on local input confirms behavior, not puzzle correctness.
3. Start with the flow of `main`. Name the jobs it does. Show a shorter `main` when named functions can make the flow clearer. Keep input, puzzle logic, and output separate when that helps the reader or makes tests simpler.
4. Check names, function boundaries, and repeated patterns. Extract a function that expresses one job or keeps an invariant in one place. Do not extract a function just to hide one line. Prefer concrete types unless the code needs a generic interface.
5. Match standard library tools to the operations the code needs. Consider collections, iterator methods, and borrowed or owned data. Explain what the tool replaces and why it fits. Discuss ordering, memory, or runtime cost only when it affects the choice.
6. Separate correctness findings from style choices. Check assumptions at the boundaries, such as ties, empty input, and numeric limits. Keep the useful parts of the original approach.

## Teach with examples

- Start with the most useful change. Give two or three lessons tied to specific lines, not a list of all possible changes.
- For each lesson, cite the file and line. Show a small Rust example and explain the rule or trade-off. Define an unfamiliar API in terms of what it takes and returns.
- Compare a loop and an iterator when both work. Do not prefer an iterator just because it uses fewer lines.

### Example: count repeated values

Use `HashMap::entry` to update a count in place. Use `fold` if the items already contain parsed values:

```rust
let counts = values.into_iter().fold(HashMap::<u32, usize>::new(), |mut counts, value| {
    *counts.entry(value).or_default() += 1;
    counts
});
```

`or_default()` inserts zero for a missing key and returns a mutable reference to the count. `fold` passes the same map through the steps without cloning it. A map built with `collect` on `(value, 1)` pairs would replace repeated entries instead of counting them.

Use `try_fold` to stop at the first read or parse error. Use a loop if it makes line numbers or error messages easier to follow. Neither form needs to store all input lines before counting them.

## Optional correction file

Write a correction only when the user asks or approves. Put `d{X}-correction.rs` beside `d{X}.rs`. Keep the requested puzzle behavior and state any input assumptions. Add comments that explain why the key choices help, not what each line does. Use the standard library and existing dependencies.

If you write a correction, compile it and compare its output with the original on available inputs. Test an edge case for each correctness change when practical. Report the commands and results. Do not treat matching outputs as proof of correctness.
