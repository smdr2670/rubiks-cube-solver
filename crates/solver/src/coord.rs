//! Coordinates: one aspect of the cube, numbered from 0.
//!
//! The two-phase search does not move cubes around. It moves a few small
//! numbers, each of which describes one aspect of the cube and is 0 when that
//! aspect is solved. Three of them describe how far a cube is from the
//! subgroup that phase 1 aims for, three more describe a cube inside it.

use cube_core::{CubieCube, Edge};

/// Number of values of [`twist`]: 3^7.
pub(crate) const TWISTS: usize = 2187;
/// Number of values of [`flip`]: 2^11.
pub(crate) const FLIPS: usize = 2048;
/// Number of values of [`slice`]: 12 choose 4.
pub(crate) const SLICES: usize = 495;
/// Number of values of [`corner_perm`]: 8!.
pub(crate) const CORNER_PERMS: usize = 40320;
/// Number of values of [`ud_edge_perm`]: 8!.
pub(crate) const UD_EDGE_PERMS: usize = 40320;
/// Number of values of [`slice_perm`]: 4!.
pub(crate) const SLICE_PERMS: usize = 24;

/// combination count n choose k
fn combinations_count(n: usize, k: usize) -> usize {
    if k > n {
        return 0;
    }
    let k = k.min(n - k);
    let mut res = 1;
    for i in 0..k {
        res = res * (n - i) / (i + 1);
    }
    res
}

/// Calculates the 0-based lexicographical rank of a full permutation.
/// `perm`: slice containing a permutation of `0..n`
fn permutation_rank(perm: &[u8]) -> usize {
    let n = perm.len();
    let mut rank: usize = 0;

    // Precompute factorials up to (n - 1)!
    let mut fact = vec![1_usize; n];
    for i in 1..n {
        fact[i] = fact[i - 1] * (i as usize);
    }

    for i in 0..n {
        // Count how many elements to the right are smaller than perm[i]
        let mut smaller_right = 0;
        for j in (i + 1)..n {
            if perm[j] < perm[i] {
                smaller_right += 1;
            }
        }
        rank += smaller_right * fact[n - 1 - i];
    }

    rank
}

fn combination_rank_dual(n: usize, combo: &[usize]) -> usize {
    let k = combo.len() as usize;
    combo
        .iter()
        .enumerate()
        .map(|(i, &c)| combinations_count(n - 1 - c, k - i))
        .sum()
}

/// The twists of the first seven corners, read as a base-3 number. The eighth
/// follows from the others, because all twists add up to a multiple of 3.
pub(crate) fn twist(cube: &CubieCube) -> usize {
    cube.corner_orientation()
        .iter()
        .enumerate()
        .take(7)
        .map(|(i, u)| 3usize.pow((6 - i) as u32) * (*u as usize))
        .sum()
}

/// The flips of the first eleven edges, read as a base-2 number. The twelfth
/// follows from the others, because all flips add up to an even number.
pub(crate) fn flip(cube: &CubieCube) -> usize {
    cube.edge_orientation()
        .iter()
        .enumerate()
        .take(11)
        .map(|(i, u)| (*u as usize) << (10 - i))
        .sum()
}

/// Which four slots hold the edges of the middle layer (FR, FL, BL, BR), no
/// matter in which order: the rank of that set of slots among all 495 sets
/// of four. It is 0 when the four are in their own layer.
pub(crate) fn slice(cube: &CubieCube) -> usize {
    let x: Vec<usize> = cube
        .edge_permutation()
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            if *e == Edge::FR || *e == Edge::FL || *e == Edge::BL || *e == Edge::BR {
                Some(i)
            } else {
                None
            }
        })
        .collect();
    combination_rank_dual(12, x.as_slice())
}

/// The order of the eight corners.
pub(crate) fn corner_perm(cube: &CubieCube) -> usize {
    let perm: Vec<u8> = cube.corner_permutation().iter().map(|s| *s as u8).collect();
    permutation_rank(perm.as_slice())
}

/// The order of the eight edges in the U and D layers. Only meaningful when
/// [`slice`] is 0, so that these slots hold no edge of the middle layer.
pub(crate) fn ud_edge_perm(cube: &CubieCube) -> usize {
    let x: Vec<u8> = cube.edge_permutation()
        .iter()
        .filter_map(|&e| {
            if e == Edge::FR || e == Edge::FL || e == Edge::BL || e == Edge::BR {
                None
            } else {
                Some(e as u8)
            }
        })
        .collect();
    permutation_rank(x.as_slice())
}

/// The order of the four edges in the middle layer. Only meaningful when
/// [`slice`] is 0.
pub(crate) fn slice_perm(cube: &CubieCube) -> usize {
    let x: Vec<u8> = cube
        .edge_permutation()
        .iter()
        .filter_map(|&e| {
            if e == Edge::FR || e == Edge::FL || e == Edge::BL || e == Edge::BR {
                Some(e as u8)
            } else {
                None
            }
        })
        .collect();
    permutation_rank(x.as_slice())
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
