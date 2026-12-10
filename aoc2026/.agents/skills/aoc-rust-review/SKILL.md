---
name: aoc-rust-review
description: Review the algorithms in the user's Advent of Code 2026 Rust solutions. Analyze complexity and test whether a different algorithm can do less work.
---

# Advent of Code Rust review

Use the user's solution to teach Rust through an efficiency review. Treat the solution as research code. Leave the original source files intact. Do not solve the puzzle.

## Scope

A day without a part number, such as `d3`, means all implemented parts for that day. If the user names a part, review only that part. Read earlier rules only if they apply to the requested part. Do not read later days or parts outside this scope.

## Review the code

1. Read the official puzzle rules for each part in scope at `https://adventofcode.com/2026/day/<day>`. The public page may omit Part 2. If a part is missing, infer the change in rules from the code and tests. State that assumption and review the code. Ask for the text if a missing rule affects a finding.
2. Read the code for each part and the local helpers it calls. Trace the path that does the most work. Use the complexity checks below.
3. Use input dimensions, density, or operation counts when they help choose a method. Distinguish a measured count from a runtime estimate.
4. Check that a speed change preserves the rules. State correctness findings separately from efficiency findings. A test run shows behavior only for the cases it exercises.
5. Skip routine changes to `main`, names, or function boundaries unless they affect correctness or efficiency. Treat `println!` diagnostics as intentional. Do not recommend their removal as routine cleanup. If output affects timing, keep the diagnostic conditions the same or measure the search separately.

## Challenge the algorithm

- Define the input size variables. Derive worst-case time and extra space from the loops, data structures, or recurrence. Show a valid input shape that stresses the expensive step. State when sparsity or other input structure changes the cost.
- Ask whether the algorithm must visit every candidate or repeat the same work. Use the puzzle rules to look for a different algorithm with a better bound. Compare one or two concrete approaches. Include setup cost and memory in the comparison.
- Distinguish a better asymptotic bound from less work on the given input. Explain which input properties each improvement depends on. If you find no better bound, say so. Claim optimality only if you can justify a matching lower bound.
- Explain alternatives at the design level. Do not write a complete solution.

## Teach with examples

- Give two or three findings. Start with the change that removes the most work or memory use, not with a shorter `main`.
- Cite the file and line for each finding. Show a small Rust example when it helps explain the change. Define unfamiliar APIs in terms of what they take and return.
- Compare a loop with an iterator only if the choice changes the cost, stopping condition, or clarity. Keep existing pruning or data layout when it already fits the input.

## Optional correction file

Write a correction only when the user asks or approves. Put `d{X}-correction.rs` beside `d{X}.rs`. Keep the requested puzzle behavior and state any input assumptions. Add comments that explain why the key choices help, not what each line does. Use the standard library and existing dependencies.

If you write a correction, compile it and compare its output with the original on available inputs. Test an edge case for each correctness change when practical. Report the commands and results. Do not treat matching outputs as proof of correctness.
