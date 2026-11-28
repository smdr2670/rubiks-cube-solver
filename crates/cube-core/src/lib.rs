//! Cube state, moves and validation. No browser dependency: everything here
//! must build and test natively with `cargo test -p cube-core`.

/// Placeholder that proves the workspace wiring (app -> cube-core -> WASM).
/// Delete it once the real cube model exists.
pub fn wiring_check() -> &'static str {
    "cube-core is linked"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wiring_check_returns_text() {
        assert!(!wiring_check().is_empty());
    }
}
