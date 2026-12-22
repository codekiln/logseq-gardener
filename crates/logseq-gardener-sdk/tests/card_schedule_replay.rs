//! Checks that `lsg` schedules a card the way Logseq 0.10.15 does. Each case in
//! `fixtures/logseq-srs-0.10.15.json` holds the learning settings, a card's state, the
//! optimal-factor matrix and a score, with the next state and matrix that Logseq
//! 0.10.15's own scheduling functions computed from them. The test asks `lsg` for the
//! next state and matrix from the same inputs.
//! The script that recorded the fixture is
//! `openspec/changes/archive/2026-12-21-review-flashcards-in-lazyvim/experiments/replay-logseq-srs/`.

use logseq_gardener_sdk::card_schedule::{Matrix, SrsSettings, next_interval};
use serde_json::Value;

fn matrix(rows: &Value) -> Matrix {
    Matrix::from_entries(rows.as_array().unwrap().iter().map(|row| {
        let row = row.as_array().unwrap();
        (
            row[0].as_f64().unwrap(),
            row[1].as_f64().unwrap(),
            row[2].as_f64().unwrap(),
        )
    }))
}

fn sorted(matrix: &Matrix) -> Vec<(u64, u64, u64)> {
    let mut entries: Vec<_> = matrix
        .entries()
        .into_iter()
        .map(|(n, ef, of)| (n.to_bits(), ef.to_bits(), of.to_bits()))
        .collect();
    entries.sort_unstable();
    entries
}

#[test]
fn replays_logseq_0_10_15() {
    let text = include_str!("fixtures/logseq-srs-0.10.15.json");
    let cases: Vec<Value> = serde_json::from_str(text).unwrap();
    assert!(cases.len() > 50);
    for (number, case) in cases.iter().enumerate() {
        let settings = SrsSettings {
            learning_fraction: case["fraction"].as_f64().unwrap(),
            initial_interval: case["initial"].as_f64().unwrap(),
        };
        let (interval, repeats, ef, next) = next_interval(
            case["repeats"].as_f64().unwrap(),
            case["ef"].as_f64().unwrap(),
            case["score"].as_i64().unwrap(),
            &matrix(&case["matrix"]),
            settings,
        );
        let want = &case["next"];
        assert_eq!(
            (interval.to_bits(), repeats.to_bits(), ef.to_bits()),
            (
                want["interval"].as_f64().unwrap().to_bits(),
                want["repeats"].as_f64().unwrap().to_bits(),
                want["ef"].as_f64().unwrap().to_bits(),
            ),
            "case {number}: {case}"
        );
        assert_eq!(
            sorted(&next),
            sorted(&matrix(&want["matrix"])),
            "case {number}"
        );
    }
}
