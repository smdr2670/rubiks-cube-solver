//! Which moves are worth trying after which.

use cube_core::Move;

/// Whether trying `next` right after `previous` can only repeat work.
///
/// Two turns of the same face are one turn, so the second is never needed.
/// Turns of opposite faces commute, so of `U D` and `D U` only one order has
/// to be searched: the face that comes first in [`Face::ALL`] goes first.
///
/// [`Face::ALL`]: cube_core::Face::ALL
#[must_use]
pub fn is_redundant(previous: Option<Move>, next: Move) -> bool {
    previous.is_some_and(|previous| {
        // The same face twice, or opposite faces out of U R F D L B order.
        // Neighbouring faces are never redundant.
        previous.face == next.face
            || (previous.face.opposite() == next.face && previous.face as u8 > next.face as u8)
    })
}
