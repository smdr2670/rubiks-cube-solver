//! Prints how long the tables take to build and how the solver does on
//! random cubes. Run with `cargo run --release -p solver --example bench`.

use std::time::{Duration, Instant};

use cube_core::{CubieCube, Move};
use solver::Solver;

const CUBES: u32 = 1000;

/// Small deterministic generator, so the numbers are the same on every run.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// The solved cube after 40 random moves.
    fn cube(&mut self) -> CubieCube {
        (0..40).fold(CubieCube::SOLVED, |cube, _| {
            cube.apply(Move::ALL[(self.next() % 18) as usize])
        })
    }
}

fn main() {
    let started = Instant::now();
    let solver = Solver::new();
    println!("tables built in {:.0?}", started.elapsed());
    println!("{CUBES} random cubes per row");
    println!(
        "{:>9}  {:>7}  {:>7}  {:>9}  {:>9}",
        "effort", "average", "longest", "mean time", "worst"
    );

    for effort in [0, 10_000, 100_000, 1_000_000] {
        let mut rng = Rng(0x2545_F491_4F6C_DD1D);
        let (mut moves, mut longest) = (0, 0);
        let (mut total, mut worst) = (Duration::ZERO, Duration::ZERO);
        for _ in 0..CUBES {
            let cube = rng.cube();
            let started = Instant::now();
            let solution = solver.solve(cube, effort);
            let elapsed = started.elapsed();
            assert!(cube.apply_all(&solution).is_solved());
            moves += solution.len();
            longest = longest.max(solution.len());
            total += elapsed;
            worst = worst.max(elapsed);
        }
        #[allow(clippy::cast_precision_loss)] // small counts
        let average = moves as f64 / f64::from(CUBES);
        let mean = total / CUBES;
        println!("{effort:>9}  {average:>7.2}  {longest:>7}  {mean:>9.1?}  {worst:>9.1?}");
    }
}
