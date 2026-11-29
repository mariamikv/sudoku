use criterion::{black_box, criterion_group, criterion_main, Criterion};
use sudoku_core::{count_solutions, generate_seeded, grade, solve, Board, Difficulty};

fn benches(c: &mut Criterion) {
    for (name, d) in [
        ("generate_easy", Difficulty::Easy),
        ("generate_medium", Difficulty::Medium),
        ("generate_hard", Difficulty::Hard),
    ] {
        let mut seed = 0u64;
        c.bench_function(name, |b| {
            b.iter(|| {
                seed = seed.wrapping_add(1);
                black_box(generate_seeded(d, seed))
            })
        });
    }

    // A mix of all three levels for the per-puzzle benches.
    let puzzles: Vec<Board> = (0..64)
        .map(|s| {
            let d = [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard][(s % 3) as usize];
            Board::from_cells(&generate_seeded(d, s).givens).unwrap()
        })
        .collect();

    let mut k = 0usize;
    c.bench_function("grade", |b| {
        b.iter(|| {
            k = (k + 1) % puzzles.len();
            black_box(grade(&puzzles[k]))
        })
    });

    c.bench_function("solve", |b| {
        b.iter(|| {
            k = (k + 1) % puzzles.len();
            black_box(solve(&puzzles[k]))
        })
    });

    c.bench_function("uniqueness_check", |b| {
        b.iter(|| {
            k = (k + 1) % puzzles.len();
            black_box(count_solutions(&puzzles[k], 2))
        })
    });
}

criterion_group!(engine, benches);
criterion_main!(engine);
