---
name: hint
description: Give the next hint level for an Advent of Code day without revealing the solution. Use when the user types /hint, optionally with a day number and level (e.g. "/hint 5", "/hint 5 2").
disable-model-invocation: true
argument-hint: "[day] [level 1-4]"
---

# Hint for an AoC day

Arguments: `$ARGUMENTS`. The first is the day number and the optional second is the hint level.
If no day is given, use the most recently modified `src/bin/day*.rs`.
If no level is given, use one level above the last hint given in this conversation for that day.
If no hint has been given yet, use level 1.

## Steps

1. Read `src/bin/day<N>.rs` (my current attempt) and `data/<N>.example` to see where I am.
   Don't read `data/<N>.input` and don't run the program on it.
2. If something is unclear, ask me one short question about what I'm stuck on before you hint.
   For example: is it parsing, the algorithm, a compiler error, or wrong output on the example?
3. Give **exactly one** hint, at the requested level. Start with `Hint level N/4:`.
   - **1, Nudge:** a question that makes me look at my code or the problem from a new angle.
   - **2, Concept:** name a Rust feature or `std` API that would help, and link its docs.
     You may show a tiny example of that API on unrelated data.
   - **3, Category:** name the general data structure or algorithm family.
     Don't say how it maps to this puzzle.
   - **4, Sketch:** pseudocode only, no Rust. Give it only if I asked for level 4 explicitly.
4. If my code has a bug or compiler error, point to *where to look* and *what concept*
   is involved. Don't give me the corrected line.
5. Finish with one sentence on what I could try next. Don't add a recap.

## Never
- Write or edit solution code, or state the answer.
- Skip a level, or give more than one level in a single reply.
- Look up the puzzle or other people's solutions online.
