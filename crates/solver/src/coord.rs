//! Coordinates: one aspect of the cube, numbered from 0.
//!
//! The two-phase search does not move cubes around. It moves a few small
//! numbers, each of which describes one aspect of the cube and is 0 when that
//! aspect is solved. Three of them describe how far a cube is from the
//! subgroup that phase 1 aims for, three more describe a cube inside it.
//!
//! | Coordinate       | Aspect                           | Values |
//! |------------------|----------------------------------|--------|
//! | [`TWIST`]        | twist of every corner            | 2187   |
//! | [`FLIP`]         | flip of every edge               | 2048   |
//! | [`SLICE`]        | where the middle-layer edges are | 495    |
//! | [`CORNER_PERM`]  | order of the corners             | 40320  |
//! | [`UD_EDGE_PERM`] | order of the U and D layer edges | 40320  |
//! | [`SLICE_PERM`]   | order of the middle-layer edges  | 24     |
//!
//! A cube is in the subgroup when the first three are 0 and solved when all
//! six are. Each one has the property that makes a lookup table possible:
//! its value after a move depends only on its value before.

use cube_core::{CubieCube, Edge};

/// One aspect of the cube as a number: how many values it can take, and how
/// to read it off a cube.
///
/// The two belong together, so a table is built from one of these and cannot
/// be given the size of one coordinate and the function of another.
#[derive(Clone, Copy)]
pub struct Coordinate {
    size: usize,
    read: fn(&CubieCube) -> usize,
}

impl Coordinate {
    /// Number of values. The coordinate of every cube is below this.
    #[must_use]
    pub const fn size(self) -> usize {
        self.size
    }

    /// The coordinate of `cube`.
    #[must_use]
    pub fn of(self, cube: &CubieCube) -> usize {
        (self.read)(cube)
    }
}

/// Twist of every corner: 3^7 values.
pub const TWIST: Coordinate = Coordinate {
    size: 2187,
    read: twist,
};
/// Flip of every edge: 2^11 values.
pub const FLIP: Coordinate = Coordinate {
    size: 2048,
    read: flip,
};
/// Which slots hold the middle-layer edges: 12 choose 4 values.
pub const SLICE: Coordinate = Coordinate {
    size: 495,
    read: slice,
};
/// Order of the corners: 8! values.
pub const CORNER_PERM: Coordinate = Coordinate {
    size: 40320,
    read: corner_perm,
};
/// Order of the edges of the U and D layers: 8! values.
pub const UD_EDGE_PERM: Coordinate = Coordinate {
    size: 40320,
    read: ud_edge_perm,
};
/// Order of the middle-layer edges: 4! values.
pub const SLICE_PERM: Coordinate = Coordinate {
    size: 24,
    read: slice_perm,
};

/// The twists of the first seven corners, read as a base-3 number. The eighth
/// follows from the others, because all twists add up to a multiple of 3.
///
/// After R the twists are `[2, 0, 0, 1, 1, 0, 0, 2]`, which reads as
/// 2001100 in base 3: 1494.
fn twist(cube: &CubieCube) -> usize {
    cube.corner_orientation()[..7]
        .iter()
        .fold(0, |number, &twist| number * 3 + usize::from(twist))
}

/// The flips of the first eleven edges, read as a base-2 number. The twelfth
/// follows from the others, because all flips add up to an even number.
///
/// After F the flips are `[0, 1, 0, 0, 0, 1, 0, 0, 1, 1, 0, 0]`, which reads
/// as 01000100110 in base 2: 550.
fn flip(cube: &CubieCube) -> usize {
    cube.edge_orientation()[..11]
        .iter()
        .fold(0, |number, &flip| number * 2 + usize::from(flip))
}

/// Which four slots hold the edges of the middle layer (FR, FL, BL, BR), no
/// matter in which order: the rank of that set of slots among all 495 sets
/// of four. It is 0 when the four are in their own layer.
///
/// After R they are in slots 0, 4, 9 and 10, which gives
/// C(1, 1) + C(2, 2) + C(7, 3) + C(11, 4) = 1 + 1 + 35 + 330 = 367.
fn slice(cube: &CubieCube) -> usize {
    let mut rank = 0;
    let mut found = 0;
    // From the last slot to the first: the k-th middle-layer edge that turns
    // up, in slot s, adds C(11 - s, k).
    for (slot, &edge) in cube.edge_permutation().iter().enumerate().rev() {
        if is_middle_layer(edge) {
            found += 1;
            rank += combinations_count(11 - slot, found);
        }
    }
    rank
}

/// The order of the eight corners: the rank of the arrangement among all
/// 40320, so that corners in their home slots give 0.
fn corner_perm(cube: &CubieCube) -> usize {
    permutation_rank(&cube.corner_permutation())
}

/// The order of the eight edges in the U and D layers. Only meaningful when
/// [`SLICE`] is 0, so that these slots hold no edge of the middle layer.
fn ud_edge_perm(cube: &CubieCube) -> usize {
    permutation_rank(&cube.edge_permutation()[..8])
}

/// The order of the four edges in the middle layer. Only meaningful when
/// [`SLICE`] is 0.
fn slice_perm(cube: &CubieCube) -> usize {
    permutation_rank(&cube.edge_permutation()[8..])
}

/// Whether an edge belongs in the layer between U and D.
fn is_middle_layer(edge: Edge) -> bool {
    matches!(edge, Edge::FR | Edge::FL | Edge::BL | Edge::BR)
}

/// The number of ways to pick `k` things out of `n`.
fn combinations_count(n: usize, k: usize) -> usize {
    if k > n {
        return 0;
    }
    let k = k.min(n - k);
    (0..k).fold(1, |count, i| count * (n - i) / (i + 1))
}

/// The position of an arrangement in the sorted list of all arrangements of
/// the same items, so that the sorted arrangement has rank 0.
///
/// Only the order of the items matters, not their values: each item counts
/// the smaller ones to its right, and the item at position `i` of `n` weighs
/// `(n - 1 - i)!`.
fn permutation_rank<T: Ord>(items: &[T]) -> usize {
    let n = items.len();
    items.iter().enumerate().fold(0, |rank, (i, item)| {
        let smaller_right = items[i + 1..].iter().filter(|&other| other < item).count();
        // Multiplying as we go builds up the factorial weights.
        rank * (n - i) + smaller_right
    })
}
