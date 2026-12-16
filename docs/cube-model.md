# The cube model

`crates/cube-core` is the foundation of the project: the solver searches over
its cube type, the scanner uses it to prove that what the camera saw is a real
cube, and the UI prints its moves. It is plain Rust with no dependencies and no
browser code, so it builds and tests natively.

- [The cube model](#the-cube-model)
  - [Two models](#two-models)
  - [Conventions](#conventions)
    - [Slots and pieces](#slots-and-pieces)
    - [The three laws](#the-three-laws)
  - [Turns](#turns)
  - [From stickers to pieces](#from-stickers-to-pieces)
  - [Design decisions](#design-decisions)
  - [How it is tested](#how-it-is-tested)


## Two models

Two parts of the app think about the cube differently, so it has two types.

| | `FaceletCube` (stickers) | `CubieCube` (pieces) |
|---|---|---|
| Holds | 54 coloured squares | 8 corners and 12 edges, each in a slot with a rotation |
| Used by | the camera and the UI | turns and the solver |
| Can hold | anything, including nonsense | only states that turns can reach |
| Text form | a 54-letter string | none; convert to stickers to print |

Converting pieces to stickers always works (`From`). Converting stickers to
pieces is checked (`TryFrom`) and is where a mis-scanned cube is caught.

## Conventions

The cube is held still. The centres never move, so a colour is named after the
face whose centre has it: "the colour U" is whatever colour the upper centre
is. Unfolded, with the sticker numbers used throughout:

```
             +----------+
             | U1 U2 U3 |
             | U4 U5 U6 |
             | U7 U8 U9 |
  +----------+----------+----------+----------+
  | L1 L2 L3 | F1 F2 F3 | R1 R2 R3 | B1 B2 B3 |
  | L4 L5 L6 | F4 F5 F6 | R4 R5 R6 | B4 B5 B6 |
  | L7 L8 L9 | F7 F8 F9 | R7 R8 R9 | B7 B8 B9 |
  +----------+----------+----------+----------+
             | D1 D2 D3 |
             | D4 D5 D6 |
             | D7 D8 D9 |
             +----------+
```

The sticker string lists U1..U9, then R, F, D, L and B, which is the order
most solver tools use. In code the indices are zero-based: U9 is
`face(Face::U)[8]`.

Moves use the usual notation: a face letter for a clockwise quarter turn seen
from outside, `2` for a half turn, `'` for counter-clockwise. `Move::ALL`
lists the 18 moves as `U U2 U' R R2 R' ...`, and the solver's tables will be
indexed in that order.

### Slots and pieces

A *slot* is a place on the cube; a *piece* is the cubie currently sitting in
one. Both are named by the faces they touch, so the piece URF is at home in
the slot URF.

| Corner slot | Stickers (clockwise, U/D first) | | Edge slot | Stickers |
|---|---|---|---|---|
| URF | U9 R1 F3 | | UR | U6 R2 |
| UFL | U7 F1 L3 | | UF | U8 F2 |
| ULB | U1 L1 B3 | | UL | U4 L2 |
| UBR | U3 B1 R3 | | UB | U2 B2 |
| DFR | D3 F9 R7 | | DR | D6 R8 |
| DLF | D1 L9 F7 | | DF | D2 F8 |
| DBL | D7 B9 L7 | | DL | D4 L8 |
| DRB | D9 R9 B7 | | DB | D8 B8 |
| | | | FR | F6 R4 |
| | | | FL | F4 L6 |
| | | | BL | B6 L4 |
| | | | BR | B4 R6 |

`CubieCube` stores, for every slot, which piece is in it and how that piece is
rotated there:

- **Corner twist** (0, 1 or 2): how many places clockwise the piece's U/D
  sticker sits from the slot's U/D sticker.
- **Edge flip** (0 or 1): whether the piece's two stickers are exchanged
  relative to the slot's.

### The three laws

Taking a cube apart and reassembling it at random gives 8! · 3⁸ · 12! · 2¹²
arrangements. Turns reach exactly one twelfth of them, the ones that obey
three laws:

1. The corner twists add up to a multiple of 3.
2. The edge flips add up to an even number.
3. The corner permutation and the edge permutation are both even or both odd.

A single twisted corner, a single flipped edge or two swapped pieces therefore
cannot be solved, however long the search runs.

## Turns

A turn is stored as the same data as a cube state. Entry `i` of a permutation
names the slot whose piece moves into slot `i`, and entry `i` of an
orientation is the twist or flip that piece picks up on the way. The table for
R:

```rust
CubieCube {
    corner_permutation: [DFR, UFL, ULB, URF, DRB, DLF, DBL, UBR],
    corner_orientation: [2, 0, 0, 1, 1, 0, 0, 2],
    edge_permutation: [FR, UF, UL, UB, BR, DF, DL, DB, DR, FL, BL, UR],
    edge_orientation: [0; 12],
}
```

Applying a turn to a cube is then a few array lookups per slot:

```
piece[i]    = cube.piece[turn.piece[i]]
rotation[i] = (cube.rotation[turn.piece[i]] + turn.rotation[i]) mod 3 or 2
```

Only the six clockwise quarter turns have tables. A half turn applies the
table twice and a counter-clockwise turn three times, which keeps the
hand-written data to six entries. Only F and B change edge flips, and only U
and D leave corner twists alone; that asymmetry comes from measuring twists
against the U/D faces and is what the two-phase solver later builds on.

## From stickers to pieces

`CubieCube::try_from(facelets)` reads each slot's stickers, finds the piece
with those colours and the rotation that lines them up, and then checks the
laws. The checks run in this order and the first failure is reported:

| Check | `CubeError` |
|---|---|
| Every centre shows its own face | `Centre` |
| Every colour appears nine times | `ColourCount` |
| Every corner slot shows a real corner | `InvalidCorner` |
| No corner appears twice | `DuplicateCorner` |
| Every edge slot shows a real edge | `InvalidEdge` |
| No edge appears twice | `DuplicateEdge` |
| Twists add up to a multiple of 3 | `CornerTwist` |
| Flips add up to an even number | `EdgeFlip` |
| Corner and edge permutations have equal parity | `Parity` |

Coarse mistakes come first, because they are what a scan gets wrong most
often and the message is the most useful: a colour seen ten times points at a
misread sticker, while a parity error on the same cube would say nothing
helpful. Corners are matched by rotating their three colours only, so a
mirrored corner, which has the right colours in the wrong rotational order, is
rejected as `InvalidCorner` rather than read as a twisted one.

## Design decisions

- **Valid by construction.** `CubieCube` has private fields and three ways to
  get one: `SOLVED`, `apply` and the checked `TryFrom`. Code that receives a
  `CubieCube` never has to ask whether it is solvable, so the solver needs no
  defensive checks and cannot be handed a state on which it would search
  forever.
- **A small value type.** The state is 40 bytes of plain arrays and is `Copy`.
  `apply` takes the cube by value and returns the next one, which suits a
  search that keeps many states around and never mutates one in place.
- **Tables are constants.** Slots, turns and `Move::ALL` are `const` items
  built at compile time; nothing is initialised at start-up, which matters for
  a WebAssembly module that should be ready on load.
- **Errors say what was wrong.** Every fallible operation has its own error
  enum implementing `std::error::Error`. `ParseMovesError` carries the position
  of the bad move and exposes the cause through `source` instead of repeating
  it in its message.
- **No dependencies.** The crate uses only `std`, and the tests bring their
  own small random generator rather than pulling in `rand`.

## How it is tested

The integration tests in `crates/cube-core/tests` are grouped by topic:

| File | Covers |
|---|---|
| `notation.rs` | Faces, moves, parsing and printing sequences, parse errors |
| `stickers.rs` | The sticker model and its text form |
| `turns.rs` | Single turns against known stickers, and group laws |
| `validation.rs` | Every `CubeError`, and legal states that look wrong |
| `geometry.rs` | Cross-check against an independent 3D model |

Hand-written turn tables are easy to get subtly wrong, so they are checked
from three directions:

- **Known answers.** The stickers after each single quarter turn and after a
  25-move scramble are compared with fixed strings.
- **Group laws.** Any correct cube obeys them, whatever its representation: a
  move and its inverse cancel, opposite faces commute, `R U` repeated 105
  times returns to solved, `R U2 D' B D'` takes 1260 repetitions (the largest
  order there is), and the superflip commutes with every move.
- **Geometry.** `geometry.rs` knows nothing about pieces. It places all 54
  stickers in 3D space, turns a face by rotating the coordinates of that
  layer, and compares the result with the piece model after every move of
  long random sequences. Agreement means the turn tables and the sticker
  numbering are both right.

```
cargo test -p cube-core
```
