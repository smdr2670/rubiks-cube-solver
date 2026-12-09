//! Which moves are worth trying after which.

use cube_core::Move;

/// Whether trying `next` right after `previous` can only repeat work.
///
/// Two turns of the same face are one turn, so the second is never needed.
/// Turns of opposite faces commute, so of `U D` and `D U` only one order has
/// to be searched: the face that comes first in [`Face::ALL`] goes first.
///
/// [`Face::ALL`]: cube_core::Face::ALL
pub(crate) fn is_redundant(previous: Option<Move>, next: Move) -> bool {
    if let Some(previous) = previous {
        // faces is are the same => redundant
        if previous.face == next.face {
            return true;
        }

        // opposite faces only in U->R->F->D->L->B order
        if previous.face.opposite() == next.face {
            if (previous.face as u8) > (next.face as u8) {
                return true;
            } else {
                return false;
            }
        } else {
            //neighbor face
            return false;
        }
    }
    return false;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(s: &str) -> Move {
        s.parse().expect("test move must parse")
    }

    #[test]
    fn anything_may_come_first() {
        assert!(Move::ALL.iter().all(|&next| !is_redundant(None, next)));
    }

    #[test]
    fn the_same_face_twice_is_redundant() {
        assert!(is_redundant(Some(m("R")), m("R")));
        assert!(is_redundant(Some(m("R2")), m("R'")));
        assert!(is_redundant(Some(m("B'")), m("B2")));
    }

    #[test]
    fn opposite_faces_are_searched_in_one_order_only() {
        for (first, second) in [("U", "D"), ("R2", "L'"), ("F'", "B2")] {
            assert!(!is_redundant(Some(m(first)), m(second)));
            assert!(is_redundant(Some(m(second)), m(first)));
        }
    }

    #[test]
    fn neighbouring_faces_are_never_redundant() {
        assert!(!is_redundant(Some(m("U")), m("R")));
        assert!(!is_redundant(Some(m("L")), m("U")));
        assert!(!is_redundant(Some(m("B2")), m("D'")));
    }

    #[test]
    fn twelve_or_fifteen_moves_remain_after_any_move() {
        for previous in Move::ALL {
            let remaining = Move::ALL
                .iter()
                .filter(|&&next| !is_redundant(Some(previous), next))
                .count();
            let expected = if (previous.face as usize) < 3 { 15 } else { 12 };
            assert_eq!(remaining, expected, "after {previous}");
        }
    }
}
