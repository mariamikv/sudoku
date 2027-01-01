//! Property test for tidying (add-notes, "Tidying Notes"): a correct digit
//! removes only what it rules out, whatever notes are on the board.

use proptest::prelude::*;
use sudoku_core::board::CELLS;
use sudoku_core::session::{EnterOutcome, Session};
use sudoku_core::{generate_seeded, Difficulty};

fn share_a_unit(a: usize, b: usize) -> bool {
    let box_of = |i: usize| (i / 9 / 3, i % 9 / 3);
    a / 9 == b / 9 || a % 9 == b % 9 || box_of(a) == box_of(b)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn a_correct_digit_removes_only_the_notes_it_rules_out(
        seed in any::<u64>(),
        masks in prop::collection::vec(0u16..512, CELLS),
        order in any::<prop::sample::Index>(),
        moves in 1usize..30,
    ) {
        let mut s = Session::new(generate_seeded(Difficulty::Easy, seed));
        s.toggle_notes_mode();
        for (i, mask) in masks.iter().enumerate() {
            s.select(i as u8);
            for d in (1..=9).filter(|d| mask & (1 << (d - 1)) != 0) {
                s.enter(d);
            }
        }
        for _ in 0..moves {
            let empty: Vec<usize> = (0..CELLS).filter(|&i| s.value(i) == 0).collect();
            if empty.is_empty() {
                break;
            }
            let cell = empty[order.index(empty.len())];
            let digit = s.solution()[cell];
            let bit = 1u16 << (digit - 1);
            let before = *s.notes();
            prop_assert_eq!(s.enter_at(cell as u8, digit), EnterOutcome::Correct);
            let complete = s.snapshot().remaining[usize::from(digit) - 1] == 0;
            for (i, &was) in before.iter().enumerate() {
                let expected = if i == cell {
                    0
                } else if complete || share_a_unit(i, cell) {
                    was & !bit
                } else {
                    was
                };
                prop_assert_eq!(s.notes()[i], expected, "cell {} after {} in {}", i, digit, cell);
            }
        }
    }
}
