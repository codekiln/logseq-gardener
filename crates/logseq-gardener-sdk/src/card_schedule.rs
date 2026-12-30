//! Scheduling a scored flashcard as Logseq 0.10.15 does, so a card reviewed with `lsg` comes
//! due in Logseq Desktop when Logseq itself would have scheduled it.
//!
//! The arithmetic copies `next-interval` and its helpers from Logseq's
//! [`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs)
//! operation for operation. Rust's `f64` and JavaScript numbers follow the same IEEE 754 rules,
//! so the same operations in the same order give the same bits. Two details matter:
//! rounding is JavaScript's `Math.round`, and the optimal-factor matrix is keyed by exact
//! numbers, as ClojureScript compares them.
//!
//! ```
//! use logseq_gardener_sdk::card_schedule::{Matrix, Score, SrsSettings, score_card};
//! use logseq_gardener_sdk::cards::Schedule;
//!
//! let now = 1_798_124_400_000; // 2026-12-24T15:00:00.000Z
//! let (values, matrix) = score_card(
//!     &Schedule::default(),
//!     Score::Remembered,
//!     now,
//!     now + 9 * 3_600_000,
//!     &Matrix::default(),
//!     SrsSettings::default(),
//! );
//! assert_eq!(values.last_interval, 4.0);
//! assert_eq!(values.next_schedule, "2026-12-28T15:00:00.000Z");
//! assert_eq!(matrix.to_edn(), "{0 {2.5 4.14}}");
//! ```

use std::fmt;

use crate::cards::Schedule;
use crate::journals::JournalDate;

/// The six `card-*` keys in the order Logseq writes them.
pub const PROPERTY_ORDER: [&str; 6] = [
    "card-last-interval",
    "card-repeats",
    "card-ease-factor",
    "card-next-schedule",
    "card-last-reviewed",
    "card-last-score",
];

/// The garden's file holding the optimal-factor matrix, relative to its root.
pub const MATRIX_FILE: &str = "logseq/srs-of-matrix.edn";

/// A review score, as Logseq's review buttons give it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Score {
    /// `f`: Forgotten.
    Forgotten,
    /// `t`: Took a while to recall.
    Hard,
    /// `r`: Remembered.
    Remembered,
}

impl Score {
    /// The score for 1, 3 or 5.
    pub fn from_quality(quality: i64) -> Option<Self> {
        match quality {
            1 => Some(Self::Forgotten),
            3 => Some(Self::Hard),
            5 => Some(Self::Remembered),
            _ => None,
        }
    }

    pub fn quality(self) -> i64 {
        match self {
            Self::Forgotten => 1,
            Self::Hard => 3,
            Self::Remembered => 5,
        }
    }
}

/// `:srs/learning-fraction` and `:srs/initial-interval` from `logseq/config.edn`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SrsSettings {
    pub learning_fraction: f64,
    pub initial_interval: f64,
}

// Both values are finite numbers, checked when read, so equality is an equivalence.
impl Eq for SrsSettings {}

impl Default for SrsSettings {
    fn default() -> Self {
        Self {
            learning_fraction: 0.5,
            initial_interval: 4.0,
        }
    }
}

impl SrsSettings {
    /// The settings from the values written in `config.edn`, each checked as Logseq checks
    /// it: a fraction strictly between 0 and 1, and an interval above 0. Anything else is
    /// the default.
    pub fn from_values(learning_fraction: Option<f64>, initial_interval: Option<f64>) -> Self {
        let defaults = Self::default();
        Self {
            learning_fraction: learning_fraction
                .filter(|f| *f < 1.0 && *f > 0.0)
                .unwrap_or(defaults.learning_fraction),
            initial_interval: initial_interval
                .filter(|i| *i > 0.0)
                .unwrap_or(defaults.initial_interval),
        }
    }
}

/// Logseq's optimal-factor matrix: for each repeats count, the optimal factor of each ease
/// factor. Rows and entries keep the order they were read or added in, so a rewritten file
/// changes only the numbers that changed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Matrix {
    rows: Vec<(f64, Vec<(f64, f64)>)>,
}

impl Matrix {
    /// The matrix's entries as `(repeats, ease factor, optimal factor)`, in order.
    pub fn entries(&self) -> Vec<(f64, f64, f64)> {
        self.rows
            .iter()
            .flat_map(|(n, row)| row.iter().map(|(ef, of)| (*n, *ef, *of)))
            .collect()
    }

    /// A matrix from `(repeats, ease factor, optimal factor)` entries, in order.
    pub fn from_entries(entries: impl IntoIterator<Item = (f64, f64, f64)>) -> Self {
        let mut matrix = Self::default();
        for (n, ef, of) in entries {
            matrix.set(n, ef, of);
        }
        matrix
    }

    fn get(&self, n: f64, ef: f64) -> Option<f64> {
        self.rows
            .iter()
            .find(|(row, _)| *row == n)
            .and_then(|(_, row)| row.iter().find(|(key, _)| *key == ef))
            .map(|(_, of)| *of)
    }

    fn set(&mut self, n: f64, ef: f64, of: f64) {
        let row = match self.rows.iter().position(|(row, _)| *row == n) {
            Some(at) => &mut self.rows[at].1,
            None => {
                self.rows.push((n, Vec::new()));
                &mut self.rows.last_mut().expect("pushed above").1
            }
        };
        match row.iter_mut().find(|(key, _)| *key == ef) {
            Some(entry) => entry.1 = of,
            None => row.push((ef, of)),
        }
    }

    /// The matrix as Logseq prints it into `logseq/srs-of-matrix.edn`.
    pub fn to_edn(&self) -> String {
        let rows: Vec<String> = self
            .rows
            .iter()
            .map(|(n, row)| {
                let entries: Vec<String> = row
                    .iter()
                    .map(|(ef, of)| format!("{} {}", js_number(*ef), js_number(*of)))
                    .collect();
                format!("{} {{{}}}", js_number(*n), entries.join(", "))
            })
            .collect();
        format!("{{{}}}", rows.join(", "))
    }

    /// Reads `logseq/srs-of-matrix.edn`. Blank text, and `nil`, are an empty matrix, as
    /// Logseq starts with none.
    pub fn parse(text: &str) -> Result<Self, MatrixError> {
        if text.trim().is_empty() || text.trim() == "nil" {
            return Ok(Self::default());
        }
        let mut reader = Reader { text, at: 0 };
        let mut matrix = Self::default();
        reader.expect('{')?;
        loop {
            reader.skip();
            if reader.eat('}') {
                break;
            }
            let n = reader.number()?;
            reader.skip();
            reader.expect('{')?;
            if !matrix.rows.iter().any(|(row, _)| *row == n) {
                matrix.rows.push((n, Vec::new()));
            }
            loop {
                reader.skip();
                if reader.eat('}') {
                    break;
                }
                let ef = reader.number()?;
                reader.skip();
                let of = reader.number()?;
                matrix.set(n, ef, of);
            }
        }
        reader.skip();
        if reader.at != text.len() {
            return Err(reader.error("text after the matrix"));
        }
        Ok(matrix)
    }
}

/// Why `logseq/srs-of-matrix.edn` could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatrixError {
    pub offset: usize,
    pub reason: &'static str,
}

impl fmt::Display for MatrixError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{MATRIX_FILE} is not a matrix Logseq wrote: {} at character {}",
            self.reason, self.offset
        )
    }
}

impl std::error::Error for MatrixError {}

struct Reader<'t> {
    text: &'t str,
    at: usize,
}

impl Reader<'_> {
    fn rest(&self) -> &str {
        &self.text[self.at..]
    }

    /// Skip white space and commas, which EDN reads as white space.
    fn skip(&mut self) {
        let rest = self.rest();
        let kept = rest.trim_start_matches(|c: char| c.is_whitespace() || c == ',');
        self.at += rest.len() - kept.len();
    }

    fn eat(&mut self, c: char) -> bool {
        if self.rest().starts_with(c) {
            self.at += c.len_utf8();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, c: char) -> Result<(), MatrixError> {
        if self.eat(c) {
            Ok(())
        } else if self.at == self.text.len() {
            Err(self.error("the text ends inside the matrix"))
        } else {
            Err(self.error("a map was expected"))
        }
    }

    fn number(&mut self) -> Result<f64, MatrixError> {
        let rest = self.rest();
        let len = rest
            .find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E')))
            .unwrap_or(rest.len());
        let number = rest[..len]
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite())
            .ok_or_else(|| {
                if rest.is_empty() {
                    self.error("the text ends inside the matrix")
                } else {
                    self.error("a number was expected")
                }
            })?;
        self.at += len;
        Ok(number)
    }

    fn error(&self, reason: &'static str) -> MatrixError {
        MatrixError {
            offset: self.at,
            reason,
        }
    }
}

/// A number as JavaScript prints it, for the values a schedule holds: `4`, `-1`, `11.2`.
/// Rust's `Display` gives the shortest text that reads back as the same number, as
/// JavaScript does, and prints a whole number without a fraction.
pub fn js_number(value: f64) -> String {
    if value == 0.0 {
        return "0".to_owned();
    }
    format!("{value}")
}

/// JavaScript's `Math.round`: the nearest integer, halves rounded up.
fn js_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

/// Logseq's `fix-2f`: two decimal places.
fn fix_2f(n: f64) -> f64 {
    js_round(100.0 * n) / 100.0
}

fn get_of(matrix: &Matrix, n: f64, ef: f64, settings: SrsSettings) -> f64 {
    matrix.get(n, ef).unwrap_or(if n <= 1.0 {
        settings.initial_interval
    } else {
        ef
    })
}

fn interval(n: f64, ef: f64, matrix: &Matrix, settings: SrsSettings) -> f64 {
    if n <= 1.0 {
        get_of(matrix, 1.0, ef, settings)
    } else {
        get_of(matrix, n, ef, settings) * interval(n - 1.0, ef, matrix, settings)
    }
}

fn next_ef(ef: f64, quality: f64) -> f64 {
    let next = ef + (0.1 - (5.0 - quality) * (0.08 + 0.02 * (5.0 - quality)));
    if next < 1.3 { 1.3 } else { next }
}

fn next_of_matrix(
    matrix: &Matrix,
    n: f64,
    quality: f64,
    fraction: f64,
    ef: f64,
    settings: SrsSettings,
) -> Matrix {
    let of = get_of(matrix, n, ef, settings);
    let of_star = of * (0.72 + quality * 0.07);
    let of_star_star = (1.0 - fraction) * of + of_star * fraction;
    let mut next = matrix.clone();
    next.set(n, ef, fix_2f(of_star_star));
    next
}

/// Logseq's `next-interval`: the next interval, repeats count and ease factor, and the next
/// matrix, for a card with `repeats` and ease factor `ef` scored `quality`.
pub fn next_interval(
    repeats: f64,
    ef: f64,
    quality: i64,
    matrix: &Matrix,
    settings: SrsSettings,
) -> (f64, f64, f64, Matrix) {
    let quality = quality as f64;
    let next_ef = next_ef(ef, quality);
    let next_matrix = next_of_matrix(
        matrix,
        repeats,
        quality,
        settings.learning_fraction,
        ef,
        settings,
    );
    let next_interval = interval(repeats, next_ef, &next_matrix, settings);
    if quality < 3.0 {
        (-1.0, 1.0, ef, next_matrix)
    } else {
        (
            fix_2f(next_interval),
            1.0 + repeats,
            fix_2f(next_ef),
            next_matrix,
        )
    }
}

/// The six `card-*` values Logseq writes for a score.
#[derive(Debug, Clone, PartialEq)]
pub struct CardValues {
    pub last_interval: f64,
    pub repeats: f64,
    pub ease_factor: f64,
    pub next_schedule: String,
    pub last_reviewed: String,
    pub last_score: i64,
}

impl CardValues {
    /// The six properties as Logseq writes them, in its order.
    pub fn properties(&self) -> [(&'static str, String); 6] {
        [
            (PROPERTY_ORDER[0], js_number(self.last_interval)),
            (PROPERTY_ORDER[1], js_number(self.repeats)),
            (PROPERTY_ORDER[2], js_number(self.ease_factor)),
            (PROPERTY_ORDER[3], self.next_schedule.clone()),
            (PROPERTY_ORDER[4], self.last_reviewed.clone()),
            (PROPERTY_ORDER[5], self.last_score.to_string()),
        ]
    }
}

/// The six `card-*` values Logseq 0.10.15's Reset writes, in the order it writes them
/// ([`reset-block-card-properties!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L115-L122)).
/// A reset card is due at any time, and the reset leaves the matrix alone.
pub fn reset_properties() -> [(&'static str, String); 6] {
    [
        ("card-last-interval", "-1".to_owned()),
        ("card-repeats", "0".to_owned()),
        ("card-ease-factor", "2.5".to_owned()),
        ("card-last-reviewed", "nil".to_owned()),
        ("card-next-schedule", "nil".to_owned()),
        ("card-last-score", "nil".to_owned()),
    ]
}

/// What a finished review gave: the number of cards it held and how many of each score.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReviewCounts {
    pub cards: usize,
    pub forgotten: usize,
    pub hard: usize,
    pub remembered: usize,
}

impl ReviewCounts {
    /// The three lines of the summary Logseq 0.10.15's `operation-card-info-summary!` writes
    /// after a review opened from a `{{cards}}` block
    /// ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L366-L383)):
    /// the summary block and its two children, with Logseq's spacing. `date_title` is today's
    /// journal title. Remembered counts the scores 5 and 3, and each percentage drops its
    /// fraction, as `%d` in Closure's `goog.string.format` does.
    ///
    /// ```
    /// use logseq_gardener_sdk::card_schedule::ReviewCounts;
    ///
    /// let counts = ReviewCounts { cards: 3, forgotten: 1, hard: 0, remembered: 2 };
    /// assert_eq!(
    ///     counts.summary_lines("Dec 29th, 2026"),
    ///     [
    ///         "Summary: 3 items, 3 review counts [[Dec 29th, 2026]]".to_owned(),
    ///         "Remembered:   2 (66%)".to_owned(),
    ///         "Forgotten :   1 (33%)".to_owned(),
    ///     ]
    /// );
    /// ```
    pub fn summary_lines(&self, date_title: &str) -> [String; 3] {
        let scores = self.forgotten + self.hard + self.remembered;
        let remembered = self.hard + self.remembered;
        let percent = |count: usize| (count * 100).checked_div(scores).unwrap_or(0);
        [
            format!(
                "Summary: {} items, {scores} review counts [[{date_title}]]",
                self.cards
            ),
            format!("Remembered:   {remembered} ({}%)", percent(remembered)),
            format!(
                "Forgotten :   {} ({}%)",
                self.forgotten,
                percent(self.forgotten)
            ),
        ]
    }
}

/// The values Logseq writes when a card with `schedule` is scored at `now_ms` (Unix
/// milliseconds), and the matrix after the score. `next_midnight_ms` is the start of the next
/// local day, which Forgotten schedules the card for.
pub fn score_card(
    schedule: &Schedule,
    score: Score,
    now_ms: i64,
    next_midnight_ms: i64,
    matrix: &Matrix,
    settings: SrsSettings,
) -> (CardValues, Matrix) {
    let repeats = schedule.repeats.unwrap_or(0) as f64;
    let ef = schedule.ease_factor.unwrap_or(2.5);
    let (interval, repeats, ef, matrix) =
        next_interval(repeats, ef, score.quality(), matrix, settings);
    let next_ms = if score == Score::Forgotten {
        next_midnight_ms
    } else {
        // `t/plus` adds `24 × interval` hours with `setUTCHours`, which drops the fraction.
        let hours = (24.0 * interval.max(0.0)).trunc() as i64;
        now_ms + hours * 3_600_000
    };
    (
        CardValues {
            last_interval: interval,
            repeats,
            ease_factor: ef,
            next_schedule: utc_text(next_ms),
            last_reviewed: utc_text(now_ms),
            last_score: score.quality(),
        },
        matrix,
    )
}

/// Unix milliseconds as `YYYY-MM-DDTHH:MM:SS.mmmZ`, as `cljs-time`'s `to-string` writes them.
pub fn utc_text(ms: i64) -> String {
    let days = ms.div_euclid(86_400_000);
    let within = ms.rem_euclid(86_400_000);
    let date = JournalDate::from_unix_days(days);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        date.year(),
        date.month(),
        date.day(),
        within / 3_600_000,
        within / 60_000 % 60,
        within / 1_000 % 60,
        within % 1_000
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> i64 {
        let date = JournalDate::new(
            text[0..4].parse().unwrap(),
            text[5..7].parse().unwrap(),
            text[8..10].parse().unwrap(),
        )
        .unwrap();
        let number = |r: std::ops::Range<usize>| text[r].parse::<i64>().unwrap();
        date.unix_days() * 86_400_000
            + number(11..13) * 3_600_000
            + number(14..16) * 60_000
            + number(17..19) * 1_000
            + number(20..23)
    }

    #[test]
    fn first_remembered() {
        let now = at("2026-12-21T15:00:00.000Z");
        let (values, matrix) = score_card(
            &Schedule::default(),
            Score::Remembered,
            now,
            0,
            &Matrix::default(),
            SrsSettings::default(),
        );
        let properties = values.properties();
        assert_eq!(
            properties.map(|(_, v)| v),
            [
                "4",
                "1",
                "2.6",
                "2026-12-25T15:00:00.000Z",
                "2026-12-21T15:00:00.000Z",
                "5"
            ]
            .map(str::to_owned)
        );
        assert_eq!(matrix.to_edn(), "{0 {2.5 4.14}}");
    }

    #[test]
    fn drops_the_fraction_of_an_hour() {
        let now = at("2026-06-24T07:28:53.656Z");
        let schedule = Schedule {
            repeats: Some(2),
            ease_factor: Some(2.7),
            last_interval: Some(4.0),
            ..Schedule::default()
        };
        let (values, _) = score_card(
            &schedule,
            Score::Remembered,
            now,
            0,
            &Matrix::default(),
            SrsSettings::default(),
        );
        assert_eq!(values.last_interval, 11.2);
        assert_eq!(values.next_schedule, "2026-07-05T11:28:53.656Z");
    }

    #[test]
    fn forgotten_waits_for_the_next_midnight() {
        let now = at("2026-04-12T08:33:28.864Z");
        let midnight = at("2026-04-13T04:00:00.000Z");
        let schedule = Schedule {
            repeats: Some(3),
            ease_factor: Some(2.36),
            ..Schedule::default()
        };
        let (values, _) = score_card(
            &schedule,
            Score::Forgotten,
            now,
            midnight,
            &Matrix::default(),
            SrsSettings::default(),
        );
        assert_eq!(
            values.properties().map(|(_, v)| v),
            [
                "-1",
                "1",
                "2.36",
                "2026-04-13T04:00:00.000Z",
                "2026-04-12T08:33:28.864Z",
                "1"
            ]
            .map(str::to_owned)
        );
    }

    #[test]
    fn checks_settings_as_logseq_does() {
        let settings = SrsSettings::from_values(Some(1.5), Some(2.0));
        assert_eq!(settings.learning_fraction, 0.5);
        assert_eq!(settings.initial_interval, 2.0);
        let (values, _) = score_card(
            &Schedule::default(),
            Score::Remembered,
            0,
            0,
            &Matrix::default(),
            settings,
        );
        assert_eq!(values.last_interval, 2.0);
        assert_eq!(
            SrsSettings::from_values(Some(0.0), Some(-3.0)),
            SrsSettings::default()
        );
    }

    #[test]
    fn rounds_as_javascript_does() {
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.5), -2.0);
        assert_eq!(fix_2f(4.135), (413.5_f64 + 0.5).floor() / 100.0);
        assert_eq!(js_number(3.0), "3");
        assert_eq!(js_number(-1.0), "-1");
        assert_eq!(js_number(2.36), "2.36");
    }

    #[test]
    fn rewrites_only_the_changed_number() {
        let text = "{0 {2.5 0.51}, 1 {2.5 0.56, 2.36 3.94, 2.6 5.62}, 2 {2.36 1.88}}";
        let mut matrix = Matrix::parse(text).unwrap();
        assert_eq!(matrix.to_edn(), text);
        matrix.set(1.0, 2.36, 4.01);
        assert_eq!(
            matrix.to_edn(),
            "{0 {2.5 0.51}, 1 {2.5 0.56, 2.36 4.01, 2.6 5.62}, 2 {2.36 1.88}}"
        );
        matrix.set(3.0, 2.7, 2.99);
        assert!(matrix.to_edn().ends_with(", 3 {2.7 2.99}}"));
    }

    #[test]
    fn refuses_a_broken_matrix() {
        assert!(Matrix::parse("{1 {2.5").is_err());
        assert!(Matrix::parse("{1 2}").is_err());
        assert!(Matrix::parse("[1 2]").is_err());
        assert_eq!(Matrix::parse("").unwrap(), Matrix::default());
        assert_eq!(Matrix::parse("nil\n").unwrap(), Matrix::default());
        assert_eq!(Matrix::parse("{}").unwrap(), Matrix::default());
    }

    #[test]
    fn writes_utc_text() {
        assert_eq!(utc_text(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(
            utc_text(at("2026-07-05T11:28:53.655Z")),
            "2026-07-05T11:28:53.655Z"
        );
    }
}
