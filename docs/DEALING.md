# Dealing

Tessera deals three pieces at a time from a fixed set of 37 shapes (`src/core/shape.rs`).
There's no rotation, so each orientation is its own shape. The deal must never be unfair
by construction: **every deal can be played out in full**. There is some order, and some
spot for each piece, in which all three fit, counting the rows and columns that clear
between placements. You can still lose by placing pieces badly, but never because of the
hand you were dealt.

The code is in `src/core/deal.rs`.

## Weights

Each shape has a whole-number weight, and a draw picks a shape with probability
`weight / total`. The small, common shapes weigh the most: the mono, the dominoes, the
2×2 square and the I3s. The bulky ones weigh the least: the 3×3 square, the big
corners and the I5s. A deal can repeat a shape.

## The method

1. **Draw.** Draw three shapes by weight. If the deal is *solvable* (see below), deal it.
   Try up to 16 times (`DRAW_TRIES`). On an open board the first draw almost always
   passes, so the weights alone decide what you get.
2. **Build.** On a board crowded enough that 16 draws all fail, build the deal slot by
   slot. For each slot, find every shape that keeps the deal so far solvable, and draw one
   of those by weight. If a choice leaves no way to fill the remaining slots, take it out
   and draw again. This search tries every possibility, so it finds a solvable deal
   whenever one exists.
3. **Last resort.** If not even building finds a deal, draw three plain shapes. That
   can only happen on a completely full board, which play never reaches, because a full
   board would have cleared.

**Why building always succeeds.** Every board the game can reach has at least one empty
cell, and then three monos can always be played out:

- The first mono either completes a line, which clears at least 8 cells, or its row
  still has another hole.
- The same holds for the second mono, which leaves room for the third.

A unit test checks this on random crowded boards.

## Solvability

`solvable(board, shapes)` is a depth-first search over every order of the pieces and every
position of each. After each placement it applies that placement's line clears, then
recurses on the rest, and it stops at the first success. The last piece only has to fit
somewhere.

The board is a `u64` bitboard. A placement is a shift, a fit test is an AND, and finding
full rows and columns is 16 mask compares. That keeps the search cheap: a deal takes well
under a millisecond in the worst cases measured, even on crowded boards in a debug build.

## Reproducibility

The only randomness is one xorshift64* generator (`src/core/rng.rs`), seeded once per
game. Dealing draws from it in a fixed order: the draws, then the build's choices, then
the last resort. Given the same seed and the same sequence of placements, every deal comes
out the same.

## Tests

The tests in `src/core/deal.rs` check that:

- the same seed and board give the same deal, and different seeds give different deals;
- every deal on 400 random crowded boards can be played out, checked by an independent
  brute-force search, and some of those deals had to be built;
- the solver agrees with brute force on random boards and deals;
- a line clear can make room for a later piece;
- three monos fit on any board with a hole;
- only a full board falls through to the last resort.
