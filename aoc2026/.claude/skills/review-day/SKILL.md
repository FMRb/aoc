---
name: review-day
description: Review a solved Advent of Code day for idiomatic Rust, performance, and learning opportunities, without rewriting the code. Use when the user types /review-day <N>.
disable-model-invocation: true
argument-hint: "<day>"
---

# Review a solved day

Day: `$ARGUMENTS`. If no day is given, use the most recently modified `src/bin/day*.rs`.

First ask me to confirm that both parts are solved, unless I already said so.
If they aren't, stop and suggest `/hint` instead.

## Steps

1. Read `src/bin/day<N>.rs` and `src/lib.rs`. Run `cargo clippy --bin day<N> -- -W clippy::pedantic`
   and `cargo test --bin day<N>`. Don't run the program on the real input.
2. Write the review in these sections. Keep each point short. Give a file:line reference,
   say *what* to change, and explain *why*: which Rust concept is involved and what it costs or gains.
   - **Correctness and robustness:** `unwrap()`/`expect()` that should be `?`, overflow risks,
     panics on unexpected input.
   - **Idiomatic Rust:** borrowing vs cloning, `&str` vs `String`, iterator chains vs index loops,
     `impl FromStr`/`TryFrom` for parsing, enums for modelling state, pattern matching,
     naming, and module structure.
   - **Performance:** unnecessary allocations, collection choice (`Vec`/`VecDeque`/`HashMap`/`BTreeMap`/`BinaryHeap`),
     hashing cost, `collect()` you don't need. Only include what's relevant.
   - **Clippy:** explain the lints that fired and the reasoning behind each.
   - **What you did well:** concrete things, so I know which patterns to keep using.
3. Suggest **one or two stretch refactors**, each one aimed at a concept I haven't used yet.
   Examples: writing a custom `Iterator`, generics with trait bounds, lifetimes on a parsing struct,
   or `impl Display`.
4. Ask me **two quick questions** that check I understand a concept from my own code.
   For example: why does this compile without a clone? What would change if this were a `&mut`?

## Never
- Edit the file or paste a rewritten version of the solution.
  Short snippets on unrelated data to illustrate a concept are fine.
- Propose a different algorithm unless I ask for it.
