//! Reading the pieces of a cube: which piece sits in which slot, and how it
//! is rotated there.

mod common;

use common::{Rng, SUPERFLIP, scrambled};
use cube_core::Corner::{self, DBL, DFR, DLF, DRB, UBR, UFL, ULB, URF};
use cube_core::CubieCube;
use cube_core::Edge::{self, BL, BR, DB, DF, DL, DR, FL, FR, UB, UF, UL, UR};

#[test]
fn pieces_are_numbered_in_slot_order() {
    for (position, corner) in Corner::ALL.into_iter().enumerate() {
        assert_eq!(corner as usize, position);
    }
    for (position, edge) in Edge::ALL.into_iter().enumerate() {
        assert_eq!(edge as usize, position);
    }
    assert!(
        Edge::ALL[8..]
            .iter()
            .all(|edge| [FR, FL, BL, BR].contains(edge))
    );
}

#[test]
fn on_the_solved_cube_every_piece_is_at_home() {
    let cube = CubieCube::SOLVED;
    assert_eq!(cube.corner_permutation(), Corner::ALL);
    assert_eq!(cube.corner_orientation(), [0; 8]);
    assert_eq!(cube.edge_permutation(), Edge::ALL);
    assert_eq!(cube.edge_orientation(), [0; 12]);
}

#[test]
fn a_right_turn_cycles_and_twists_four_corners() {
    let cube = scrambled("R");
    assert_eq!(
        cube.corner_permutation(),
        [DFR, UFL, ULB, URF, DRB, DLF, DBL, UBR]
    );
    assert_eq!(cube.corner_orientation(), [2, 0, 0, 1, 1, 0, 0, 2]);
    assert_eq!(
        cube.edge_permutation(),
        [FR, UF, UL, UB, BR, DF, DL, DB, DR, FL, BL, UR]
    );
    assert_eq!(cube.edge_orientation(), [0; 12]);
}

#[test]
fn a_front_turn_flips_four_edges() {
    let cube = scrambled("F");
    assert_eq!(
        cube.edge_permutation(),
        [UR, FL, UL, UB, DR, FR, DL, DB, UF, DF, BL, BR]
    );
    assert_eq!(
        cube.edge_orientation(),
        [0, 1, 0, 0, 0, 1, 0, 0, 1, 1, 0, 0]
    );
}

#[test]
fn the_superflip_leaves_every_piece_in_place() {
    let cube = scrambled(SUPERFLIP);
    assert_eq!(cube.corner_permutation(), Corner::ALL);
    assert_eq!(cube.corner_orientation(), [0; 8]);
    assert_eq!(cube.edge_permutation(), Edge::ALL);
    assert_eq!(cube.edge_orientation(), [1; 12]);
}

#[test]
fn scrambled_cubes_obey_the_three_laws() {
    fn is_odd<T: Ord>(permutation: &[T]) -> bool {
        let inversions = (0..permutation.len())
            .flat_map(|i| (i + 1..permutation.len()).map(move |j| (i, j)))
            .filter(|&(i, j)| permutation[i] > permutation[j])
            .count();
        inversions % 2 == 1
    }

    let mut rng = Rng::new();
    for _ in 0..200 {
        let cube = CubieCube::SOLVED.apply_all(&rng.scramble(30));
        let (corners, edges) = (cube.corner_permutation(), cube.edge_permutation());
        assert!(Corner::ALL.iter().all(|corner| corners.contains(corner)));
        assert!(Edge::ALL.iter().all(|edge| edges.contains(edge)));
        assert_eq!(cube.corner_orientation().iter().sum::<u8>() % 3, 0);
        assert_eq!(cube.edge_orientation().iter().sum::<u8>() % 2, 0);
        assert_eq!(is_odd(&corners), is_odd(&edges));
    }
}
