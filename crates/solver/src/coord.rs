//! Coordinates: one aspect of the cube, numbered from 0.
//!
//! The two-phase search does not move cubes around. It moves a few small
//! numbers, each of which describes one aspect of the cube and is 0 when that
//! aspect is solved. Three of them describe how far a cube is from the
//! subgroup that phase 1 aims for, three more describe a cube inside it.
//!
//! | Coordinate          | Aspect                           | Values |
//! |---------------------|----------------------------------|--------|
//! | [`twist`]           | twist of every corner            | 2187   |
//! | [`flip`]            | flip of every edge               | 2048   |
//! | [`slice`](fn@slice) | where the middle-layer edges are | 495    |
//! | [`corner_perm`]     | order of the corners             | 40320  |
//! | [`ud_edge_perm`]    | order of the U and D layer edges | 40320  |
//! | [`slice_perm`]      | order of the middle-layer edges  | 24     |
//!
//! A cube is in the subgroup when the first three are 0 and solved when all
//! six are. Each one has the property that makes a lookup table possible:
//! its value after a move depends only on its value before.

use cube_core::{CubieCube, Edge};

/// Number of values of [`twist`]: 3^7.
pub(crate) const TWISTS: usize = 2187;
/// Number of values of [`flip`]: 2^11.
pub(crate) const FLIPS: usize = 2048;
/// Number of values of [`slice`](fn@slice): 12 choose 4.
pub(crate) const SLICES: usize = 495;
/// Number of values of [`corner_perm`]: 8!.
pub(crate) const CORNER_PERMS: usize = 40320;
/// Number of values of [`ud_edge_perm`]: 8!.
pub(crate) const UD_EDGE_PERMS: usize = 40320;
/// Number of values of [`slice_perm`]: 4!.
pub(crate) const SLICE_PERMS: usize = 24;

/// The twists of the first seven corners, read as a base-3 number. The eighth
/// follows from the others, because all twists add up to a multiple of 3.
///
/// After R the twists are `[2, 0, 0, 1, 1, 0, 0, 2]`, which reads as
/// 2001100 in base 3: 1494.
pub(crate) fn twist(cube: &CubieCube) -> usize {
    cube.corner_orientation()[..7]
        .iter()
        .fold(0, |number, &twist| number * 3 + usize::from(twist))
}

/// The flips of the first eleven edges, read as a base-2 number. The twelfth
/// follows from the others, because all flips add up to an even number.
///
/// After F the flips are `[0, 1, 0, 0, 0, 1, 0, 0, 1, 1, 0, 0]`, which reads
/// as 01000100110 in base 2: 550.
pub(crate) fn flip(cube: &CubieCube) -> usize {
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
pub(crate) fn slice(cube: &CubieCube) -> usize {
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
pub(crate) fn corner_perm(cube: &CubieCube) -> usize {
    permutation_rank(&cube.corner_permutation())
}

/// The order of the eight edges in the U and D layers. Only meaningful when
/// [`slice`](fn@slice) is 0, so that these slots hold no edge of the middle layer.
pub(crate) fn ud_edge_perm(cube: &CubieCube) -> usize {
    permutation_rank(&cube.edge_permutation()[..8])
}

/// The order of the four edges in the middle layer. Only meaningful when
/// [`slice`](fn@slice) is 0.
pub(crate) fn slice_perm(cube: &CubieCube) -> usize {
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

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cube_core::Move;

    use super::*;
    use crate::tables::PHASE2_MOVES;
    use crate::testing::{Rng, cube};

    /// A coordinate and its number of values.
    type Coordinate = (fn(&CubieCube) -> usize, usize);

    const PHASE1: [Coordinate; 3] = [(twist, TWISTS), (flip, FLIPS), (slice, SLICES)];
    const PHASE2: [Coordinate; 3] = [
        (corner_perm, CORNER_PERMS),
        (ud_edge_perm, UD_EDGE_PERMS),
        (slice_perm, SLICE_PERMS),
    ];

    #[test]
    fn every_coordinate_of_the_solved_cube_is_zero() {
        for (coordinate, _) in PHASE1.into_iter().chain(PHASE2) {
            assert_eq!(coordinate(&CubieCube::SOLVED), 0);
        }
    }

    #[test]
    fn twist_reads_the_first_seven_corners_as_base_3() {
        // R twists the corners to [2, 0, 0, 1, 1, 0, 0, 2].
        assert_eq!(twist(&cube("R")), 2 * 729 + 27 + 9);
        // F twists them to [1, 2, 0, 0, 2, 1, 0, 0].
        assert_eq!(twist(&cube("F")), 729 + 2 * 243 + 2 * 9 + 3);
        assert_eq!(twist(&cube("U")), 0);
        assert_eq!(twist(&cube("R2")), 0);
    }

    #[test]
    fn flip_reads_the_first_eleven_edges_as_base_2() {
        // F flips the edges to [0, 1, 0, 0, 0, 1, 0, 0, 1, 1, 0, 0].
        assert_eq!(flip(&cube("F")), 512 + 32 + 4 + 2);
        // B flips them to [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 1, 1].
        assert_eq!(flip(&cube("B")), 128 + 8 + 1);
        assert_eq!(flip(&cube("R")), 0);
        let superflip = "U R2 F B R B2 R U2 L B2 R U' D' R2 F R' L B2 U2 F2";
        assert_eq!(flip(&cube(superflip)), FLIPS - 1);
    }

    #[test]
    fn slice_ranks_where_the_middle_layer_edges_are() {
        // R leaves them in slots UR, DR, FL and BL (0, 4, 9 and 10).
        assert_eq!(slice(&cube("R")), 330 + 35 + 1 + 1);
        // F leaves them in slots UF, DF, BL and BR (1, 5, 10 and 11).
        assert_eq!(slice(&cube("F")), 210 + 20);
        // Their order does not matter, only where they are.
        assert_eq!(slice(&cube("R2")), 0);
        assert_eq!(slice(&cube("R2 F2 U D'")), 0);
        // All four in the first four slots is the last set.
        assert_eq!(slice(&cube("R L D F2 B2")), SLICES - 1);
    }

    #[test]
    fn permutation_coordinates_rank_the_order_of_the_pieces() {
        // U leaves the corners as [UBR, URF, UFL, ULB, ..]: the first is
        // larger than three later ones, and nothing else is out of order.
        assert_eq!(corner_perm(&cube("U")), 3 * 5040);
        assert_eq!(ud_edge_perm(&cube("U")), 3 * 5040);
        assert_eq!(slice_perm(&cube("U")), 0);
        // D leaves [.., DLF, DBL, DRB, DFR]: three pieces precede a smaller
        // one, each by one place.
        assert_eq!(corner_perm(&cube("D")), 6 + 2 + 1);
        assert_eq!(ud_edge_perm(&cube("D")), 6 + 2 + 1);
        // R2 exchanges FR with BR, which leaves [BR, FL, BL, FR], and UR
        // with DR, which leaves [DR, UF, UL, UB, UR, ..].
        assert_eq!(slice_perm(&cube("R2")), 3 * 6 + 2 + 1);
        assert_eq!(ud_edge_perm(&cube("R2")), 4 * 5040 + 720 + 120 + 24);
    }

    #[test]
    fn coordinates_stay_in_range() {
        let mut rng = Rng::new();
        for _ in 0..500 {
            let cube = rng.cube();
            for (coordinate, size) in PHASE1.into_iter().chain(PHASE2) {
                assert!(coordinate(&cube) < size);
            }
        }
    }

    #[test]
    fn phase_1_coordinates_take_every_value() {
        let mut rng = Rng::new();
        let mut cube = CubieCube::SOLVED;
        let mut seen: [HashSet<usize>; 3] = Default::default();
        for _ in 0..200_000 {
            cube = cube.apply(rng.pick(&Move::ALL));
            for (seen, (coordinate, _)) in seen.iter_mut().zip(PHASE1) {
                seen.insert(coordinate(&cube));
            }
        }
        for (seen, (_, size)) in seen.iter().zip(PHASE1) {
            assert_eq!(seen.len(), size);
        }
    }

    #[test]
    fn phase_1_coordinates_are_zero_exactly_in_the_subgroup() {
        let mut rng = Rng::new();
        let mut cube = CubieCube::SOLVED;
        for _ in 0..2000 {
            cube = cube.apply(rng.pick(&PHASE2_MOVES));
            assert_eq!((twist(&cube), flip(&cube), slice(&cube)), (0, 0, 0));
        }
        for quarter_turn in ["R", "R'", "F", "F'", "L", "L'", "B", "B'"] {
            let left = cube.apply(quarter_turn.parse().expect("test move must parse"));
            assert_ne!((twist(&left), flip(&left), slice(&left)), (0, 0, 0));
        }
    }

    #[test]
    fn phase_2_coordinates_identify_a_cube_of_the_subgroup() {
        let mut rng = Rng::new();
        let mut cube = CubieCube::SOLVED;
        for _ in 0..2000 {
            cube = cube.apply(rng.pick(&PHASE2_MOVES));
            let all_zero = PHASE2.iter().all(|(coordinate, _)| coordinate(&cube) == 0);
            assert_eq!(all_zero, cube.is_solved());
        }
    }
}
