# The solver

`crates/solver` turns a `CubieCube` into a sequence of moves that solves it.
Like `cube-core` it is plain Rust with no dependencies beyond that crate, so it
builds and tests natively and compiles to WebAssembly unchanged.

- [The solver](#the-solver)
  - [Exhaustive search](#exhaustive-search)
  - [The two-phase idea](#the-two-phase-idea)
  - [How the parts fit together](#how-the-parts-fit-together)
  - [Coordinates](#coordinates)
  - [Tables](#tables)
    - [Move tables](#move-tables)
    - [Pruning tables](#pruning-tables)
  - [Search](#search)
    - [One solve, step by step](#one-solve-step-by-step)
  - [Results](#results)
  - [How it is tested](#how-it-is-tested)
  - [References](#references)


It holds two solvers.

| | `solve_optimal` | `Solver` |
|---|---|---|
| Method | Tries every sequence, shortest first | Kociemba's two-phase algorithm |
| Result | The shortest solution | A solution a few moves longer than the shortest |
| Good for | Cubes up to about seven moves from solved | Every cube |
| Needs | Nothing | Lookup tables, built once |

The exhaustive solver is small enough to be obviously right, which makes it
the yardstick for the two-phase solver on short scrambles.

## Exhaustive search

There are 18 moves, so there are 18ⁿ sequences of length n. Two rules remove
sequences that cannot be the shortest way to anything:

- **Never turn the same face twice in a row.** `R R` is `R2`, a single move.
- **Turn opposite faces in one order only.** `U D` and `D U` give the same
  cube, so only the order in which the face that comes first in `URFDLB`
  goes first is searched.

That leaves 15 moves after a turn of U, R or F and 12 after D, L or B, about
13 on average. The search is depth-first with a growing depth limit
(*iterative deepening*): look for a solution of 0 moves, then of 1, then of
2. The first one found is the shortest, and the only memory needed is the
current sequence.

A random cube is about 18 moves from solved and no cube is more than 20 away.
At 13 times the work per extra move that is out of reach, and a faster
computer would not change it.

## The two-phase idea

The moves U, D, R2, L2, F2 and B2 cannot do everything. Whatever sequence of
them is applied to the solved cube:

1. no corner is twisted,
2. no edge is flipped,
3. the four edges of the middle layer (FR, FL, BL, BR) stay in the middle
   layer.

The cubes with these three properties form a subgroup, and those ten moves
(a half turn of every face, and any turn of U or D) are enough to solve any
cube in it.

So the cube is solved in two steps:

- **Phase 1** uses all 18 moves to reach the subgroup. Only twists, flips and
  the position of the middle-layer edges matter: 2,217,093,120 cases, and
  none needs more than 12 moves.
- **Phase 2** uses the ten moves to solve the cube without leaving the
  subgroup. Only the order of the pieces is left to fix: 19,508,428,800
  cases, and none needs more than 18 moves.

Either number is small next to the 43 quintillion states of the cube, and each
phase can be guided by tables that fit in memory.

## How the parts fit together

Three layers sit on top of each other, each built from the one before.

| Layer | Question it answers | Code |
|---|---|---|
| Coordinate | "Which number describes this aspect of the cube?" | `coord.rs` |
| Move table | "This number, that move: which number comes out?" | `MoveTable` |
| Pruning table | "From these two numbers, how many moves at least?" | `PruningTable` |

```
Solver::new, once
    coordinates ──► 6 move tables ──► 4 pruning tables

Solver::solve, per cube
    cube ──► twist, flip, slice ──► phase 1 search ──► moves into the subgroup
                                                              │
                                    the real cube, turned once by those moves
                                                              │
    corner_perm, ud_edge_perm, slice_perm ──► phase 2 search ──► remaining moves
```

Inside a search, a position is three numbers. Making a move is three lookups
in the move tables, and deciding whether a position is worth following is two
lookups in the pruning tables. No cube is turned, which is why a phase can
visit tens of millions of positions per second.

## Coordinates

The search never turns a cube. It turns *coordinates*: numbers that each
describe one aspect of the cube and are 0 when that aspect is solved.

| Coordinate | Describes | Values | Phase |
|---|---|---|---|
| `twist` | Twist of every corner | 3⁷ = 2187 | 1 |
| `flip` | Flip of every edge | 2¹¹ = 2048 | 1 |
| `slice` | Which slots hold the middle-layer edges | C(12,4) = 495 | 1 |
| `corner_perm` | Order of the 8 corners | 8! = 40320 | 2 |
| `ud_edge_perm` | Order of the 8 edges of the U and D layers | 8! = 40320 | 2 |
| `slice_perm` | Order of the 4 middle-layer edges | 4! = 24 | 2 |

A cube is in the subgroup when the first three are 0, and solved when all six
are. The last two only make sense inside the subgroup, where the U and D
layers hold no middle-layer edge.

What makes a number a coordinate is that its value after a move depends only
on its value before. That allows a table lookup to stand in for a turn.

Twist shows why this holds. A turn carries the corners of one face to fixed
new slots and adds a fixed twist to each on the way. Which corner sits where
plays no part in that, so the twists after the turn follow from the twists
before it and nothing else. The same argument works for the other five,
each of which looks at the cube through one such narrow window.

**Twist and flip** are positional numbers. The twists of the first seven
corners are the digits of a base-3 number, first corner first. The eighth
corner is left out because the twists add up to a multiple of 3, so it carries
no information. Flip is the same in base 2 with the first eleven edges.

```
R twists the corners to [2, 0, 0, 1, 1, 0, 0, 2]
twist = 2·3⁶ + 0·3⁵ + 0·3⁴ + 1·3³ + 1·3² + 0·3 + 0 = 1494
```

**Why 3⁷ and 2¹¹, not 3⁸ and 2¹².** The last piece has no freedom. Every
quarter turn changes the twists of four corners by amounts that add up to a
multiple of 3: R adds `[2, 0, 0, 1, 1, 0, 0, 2]`, which sums to 6, and U adds
nothing. The solved cube starts at a sum of 0, so the sum stays a multiple of
3 whatever is turned. Seven twists therefore fix the eighth: if they are
`[2, 0, 0, 1, 1, 0, 0]`, summing to 4, the eighth must be 2. Any other value
would be a single corner twisted in place, which no turn can produce.

Edges work the same way with an even sum: F and B flip four edges each and
the other faces flip none, so eleven flips fix the twelfth.

Leaving the redundant piece out keeps the coordinate dense. With all eight
corners, twist would run to 3⁸ = 6561 and only every third value could occur,
which would triple the tables for nothing. As it is, every value from 0 to
2186 is a real state.

**Slice** numbers a set of four slots out of twelve. Go through the slots
from the last (BR, slot 11) to the first (UR, slot 0). For the k-th
middle-layer edge that turns up, in slot s, add C(11 − s, k). C(n, k) is the
number of ways to pick k things out of n, and 0 when k > n.

```
R leaves the middle-layer edges in slots 0, 4, 9 and 10
slot 10 is the 1st: C(1, 1) =   1
slot  9 is the 2nd: C(2, 2) =   1
slot  4 is the 3rd: C(7, 3) =  35
slot  0 is the 4th: C(11, 4) = 330
slice = 367
```

In their own layer (slots 8 to 11) every term is 0.

**The three permutation coordinates** number an arrangement by its position
in the sorted list of all arrangements. For each position i of n, count the
pieces to its right that are smaller, and multiply by (n − 1 − i)!.

```
R2 leaves the middle layer as [BR, FL, BL, FR]
BR has 3 smaller pieces to its right: 3 · 3! = 18
FL has 1:                             1 · 2! =  2
BL has 1:                             1 · 1! =  1
slice_perm = 21
```

`corner_perm` uses all eight corner slots, `ud_edge_perm` the first eight edge
slots and `slice_perm` the last four.

## Tables

### Move tables

A move table answers "coordinate c, move m: which coordinate comes out?".
There is one per coordinate, with a row per value and a column per move of
the phase.

```
twist table, row 0 (no corner twisted):
    U → 0      R → 1494      F → 1236      R2 → 0      ...
```

The row says what the worked example above computed by hand: a solved cube
has twist 1494 after R. It also shows why U and R2 are phase-2 moves and R is
not.

The tables are filled by walking outwards from the solved cube, breadth
first. The walk keeps one real cube for every coordinate value it meets,
applies every move to it, and records the coordinate of the result. This has
two consequences worth having:

- The tables are derived from `CubieCube::apply`, so there is no second
  description of what a turn does that could disagree with the first.
- Every cube in the walk is reached by turns. `CubieCube` stays valid by
  construction and needs no back door for setting pieces directly.

### Pruning tables

A pruning table answers "how many moves does it take, at least, from here?".
Storing that for a whole phase is too much, so each table covers a pair of
coordinates and stores the number of moves needed to bring both to 0. The
cube as a whole cannot be faster than a part of it, so the search may take
the larger of two such numbers as a lower bound and never misses a solution.

```
position: twist 1494, flip 0, slice 367       (the solved cube after R)
    twist × slice says 1 move, flip × slice says 1 move
    bound = 1: no use looking for a way into the subgroup in 0 moves
```

The bound is often lower than the true distance, because each table sees only
two of the three coordinates. That costs time, never correctness: a branch is
only dropped when it provably cannot finish in the moves it has left.

| Table | Entries | Largest distance |
|---|---|---|
| `twist` × `slice` | 1,082,565 | 9 |
| `flip` × `slice` | 1,013,760 | 9 |
| `corner_perm` × `slice_perm` | 967,680 | 14 |
| `ud_edge_perm` × `slice_perm` | 967,680 | 12 |

They are filled breadth first as well, this time over pairs of numbers using
the move tables, starting from (0, 0) at distance 0.

With two bytes per move-table entry and one per distance, all ten tables take
about 6 MB. They are computed when a `Solver` is created rather than shipped,
which keeps the WebAssembly module small.

## Search

Both phases use the same search as the exhaustive solver, with one addition:
a branch is dropped as soon as the pruning tables say it cannot finish within
the remaining moves. Iterative deepening with such a bound is known as IDA*.

```
solve(cube, effort):
    for depth = 0, 1, 2, ...
        phase1(coordinates of cube, depth)
        stop when out of effort, or when best has at most depth + 1 moves

phase1(position, remaining):
    if bound(position) > remaining: return
    if remaining = 0: finish()                  # bound is 0: in the subgroup
    else for each of the 18 moves that is not redundant:
        phase1(position after the move, remaining - 1)

finish():
    limit = PHASE2_LIMIT, or less if only a shorter solution is of interest
    for depth = bound(position) ..= limit:
        if phase2(position, depth) reaches the solved cube:
            best = the moves of both phases
            return

phase2(position, remaining):                    # as phase1, with the 10 moves
```

A few points in it matter.

- **The phases share one sequence.** Phase 2 continues the move list of
  phase 1, so the redundancy rules also apply across the join and a solution
  never turns the same face at the end of one phase and the start of the
  next.
- **Phase 2 has a length limit.** A first phase can always be completed, but
  sometimes only with a long second phase, which is slow to find and gives a
  long solution. Moving on to the next first phase is cheaper. A limit of 11
  finds solutions of about 21 moves; a lower limit finds shorter ones more
  slowly.
- **The first solution is not the last.** Once a solution of n moves is
  known, the search continues and accepts only shorter ones, which tightens
  the limit of every later phase 2. It stops when it has visited `effort`
  further positions.
- **It can prove a solution shortest.** After every first phase of up to d
  moves has been tried, a better solution would need at least d + 1 moves. If
  the best one has no more than that, nothing shorter exists and the search
  ends by itself. For cubes a few moves from solved this takes very little
  effort, so they are solved with the fewest moves.

`effort` counts positions rather than time. A count is the same on every
machine and in every browser, so a given cube always gets the same solution,
and the pure crate needs no clock, which `wasm32-unknown-unknown` does not
have.

### One solve, step by step

The smallest example that shows all of it is the solved cube after a single
R, solved with some effort to spare.

```
start                 twist 1494, flip 0, slice 367, bound 1
phase 1, 0 moves      bound 1 > 0: nothing to try
phase 1, 1 move
    U, U2, U'         not in the subgroup with 0 moves left: dropped
    R                 twist 0, flip 0, slice 0: in the subgroup
                      the cube is now R2 from solved, but phase 2 may not
                      turn R again, so it finds U2 D2 R2 L2 U2 D2 L2
                      best = R U2 D2 R2 L2 U2 D2 L2             (8 moves)
    R2                not in the subgroup: dropped
    R'                twist 0, flip 0, slice 0, and already solved
                      best = R'                                 (1 move)
done                  every first phase of 1 move is tried and best has
                      1 move: nothing shorter can exist
```

With `effort` 0 the search would have returned the 8 moves. That is the
reason the app always grants some effort: for a random cube it changes
little, but near the solved cube it is the difference between a solution and
the shortest one.

## Results

Measured with `cargo run --release -p solver --example bench` on a desktop PC,
as native code, over 1000 random cubes:

| `effort` | Average moves | Longest | Mean time | Worst time |
|---|---|---|---|---|
| 0 | 21.23 | 23 | 2.0 ms | 24 ms |
| 100,000 | 21.10 | 23 | 2.8 ms | 22 ms |
| 1,000,000 | 20.70 | 23 | 9.7 ms | 28 ms |

Building the tables takes about 0.15 s. The first solution is already close to
what more effort can find, so the effort matters most for cubes near solved,
where it buys the shortest solution.

## How it is tested

| Where | Covers |
|---|---|
| `tests/sequence.rs` | The two redundancy rules |
| `tests/coordinates.rs` | Each coordinate against values worked out by hand, ranges, and which cubes give 0 |
| `tests/tables.rs` | Move tables against turning real cubes; shape and depth of the pruning tables |
| `tests/optimal.rs` | The exhaustive solver on scrambles whose shortest solution is known |
| `tests/two_phase.rs` | The two-phase solver on random cubes, short scrambles and the superflip |

All tests live in `crates/solver/tests` and use the crate from the outside.
An application only needs `solve_optimal` and `Solver`, but the modules
`coord`, `tables` and `sequence` are public too, which lets each layer be
tested on its own before the next one is built on it.

The checks build on each other. The coordinates are compared with numbers
worked out by hand. The move tables are compared with the coordinates of
cubes that were actually turned. The pruning tables must change by at most
one with every move, as any distance does. Finally every solution the solver
returns is applied to the cube it was asked to solve, and on short scrambles
its length is compared with the exhaustive solver's.

```
cargo test -p solver
```

## References

- https://www.speedsolving.com/wiki/index.php/Kociemba%27s_Algorithm
- https://kociemba.org/cube.htm
