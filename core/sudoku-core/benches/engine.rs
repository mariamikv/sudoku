use criterion::{black_box, criterion_group, criterion_main, Criterion};
use sudoku_core::{count_solutions, generate_seeded, solve, Board, Difficulty};

fn benches(c: &mut Criterion) {
    let puzzles: Vec<Board> = (0..64)
        .map(|s| Board::from_cells(&generate_seeded(Difficulty::Medium, s).givens).unwrap())
        .collect();

    let mut seed = 0u64;
    c.bench_function("generate_medium", |b| {
        b.iter(|| {
            seed = seed.wrapping_add(1);
            black_box(generate_seeded(Difficulty::Medium, seed))
        })
    });
    let mut k = 0usize;
    c.bench_function("solve_medium", |b| {
        b.iter(|| {
            k = (k + 1) % puzzles.len();
            black_box(solve(&puzzles[k]))
        })
    });

    c.bench_function("uniqueness_check_medium", |b| {
        b.iter(|| {
            k = (k + 1) % puzzles.len();
            black_box(count_solutions(&puzzles[k], 2))
        })
    });
}

criterion_group!(engine, benches);
criterion_main!(engine);
