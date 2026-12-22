//! Checks a report of flashcard reviews by Logseq 0.10.15 and by lsg's Neovim review against
//! lsg's scheduler. `mise run parity:flashcards` writes the report and runs this test with
//! `LSG_FLASHCARD_REPORT` set; without it the test is ignored.

use logseq_gardener_sdk::card_schedule::{Matrix, Score, SrsSettings, score_card};
use logseq_gardener_sdk::cards::Schedule;
use serde_json::Value;

/// Logseq reads the clock once for `card-next-schedule` and again for `card-last-reviewed`, so
/// the schedule can start a few milliseconds before the review time it writes.
const CLOCK_SLACK_MS: i64 = 50;

fn millis(text: &str) -> i64 {
    let date = logseq_gardener_sdk::journals::JournalDate::new(
        text[0..4].parse().unwrap(),
        text[5..7].parse().unwrap(),
        text[8..10].parse().unwrap(),
    )
    .unwrap();
    let part = |range: std::ops::Range<usize>| text[range].parse::<i64>().unwrap();
    date.unix_days() * 86_400_000
        + part(11..13) * 3_600_000
        + part(14..16) * 60_000
        + part(17..19) * 1_000
        + part(20..23)
}

fn properties(value: &Value) -> Vec<(String, String)> {
    value
        .as_object()
        .unwrap()
        .iter()
        .map(|(key, value)| (key.clone(), value.as_str().unwrap().to_owned()))
        .collect()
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
#[ignore = "needs a report from mise run parity:flashcards"]
fn reviews_match_lsg_scheduler() {
    let path = std::env::var("LSG_FLASHCARD_REPORT").expect("LSG_FLASHCARD_REPORT names a report");
    let report: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    for step in report["steps"].as_array().unwrap() {
        let name = step["step"].as_str().unwrap();
        let mut matrix = Matrix::parse(step["matrix_before"].as_str().unwrap()).unwrap();
        let reviews = step["reviews"].as_array().unwrap();
        assert!(!reviews.is_empty(), "{name}: no card was reviewed");
        for review in reviews {
            let card = review["card"].as_str().unwrap();
            let after = properties(&review["after"]);
            let written = |key: &str| {
                after
                    .iter()
                    .find(|(k, _)| k == key)
                    .map(|(_, v)| v.clone())
                    .unwrap_or_else(|| panic!("{name}: {card} has no {key}"))
            };
            let score = Score::from_quality(written("card-last-score").parse().unwrap()).unwrap();
            let reviewed = written("card-last-reviewed");
            let (values, next) = score_card(
                &Schedule::from_properties(&properties(&review["before"])),
                score,
                millis(&reviewed),
                review["next_midnight_ms"].as_i64().unwrap(),
                &matrix,
                SrsSettings::default(),
            );
            matrix = next;
            for (key, value) in values.properties() {
                let found = written(key);
                if key == "card-next-schedule" && score != Score::Forgotten {
                    let early = millis(&value) - millis(&found);
                    assert!(
                        (0..=CLOCK_SLACK_MS).contains(&early),
                        "{name}: {card} {key} is {found}, lsg computes {value}"
                    );
                } else {
                    assert_eq!(found, value, "{name}: {card} {key}");
                }
            }
            eprintln!("{name}: {card} matches lsg's schedule");
        }
        let written = Matrix::parse(step["matrix_after"].as_str().unwrap()).unwrap();
        assert_eq!(sorted(&written), sorted(&matrix), "{name}: the matrix file");
        eprintln!("{name}: the matrix file matches: {}", written.to_edn());
    }
}
