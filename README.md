# rubiks-cube-solver

A Rubik's cube solver that runs entirely in the browser: the camera (webcam or mobile) scans the
cube, a solver finds a short solution, and the page shows which face to turn next. 
Everything is compiled to WebAssembly and runs on your device *locally*; no camera frame leaves it.


## Layout

| Crate | Content | Browser dependency |
|---|---|---|
| `crates/cube-core` | Cube state, moves, validation | none |
| `crates/solver` | Two-phase solver and its lookup tables | none |
| `crates/vision` | Face detection and colour classification on raw RGBA frames | none |
| `crates/app` | Camera, overlay and UI via `wasm-bindgen` and `web-sys` | all of it |

The three pure crates build and test natively. Only `app` targets the browser.

## Milestones

1. Toolchain and Pages deployment ✅
2. Cube model and moves ✅
3. Solver (naive search, then two-phase) ✅
4. Solver in the browser with a click-to-paint cube net ✅
5. Camera access and frame loop 🔜
6. Guided scan, colour classification, parity check 🔜
7. Automatic face detection 🔜
8. Animated step-by-step guidance 🔜
9. Stretch goals 🔜
