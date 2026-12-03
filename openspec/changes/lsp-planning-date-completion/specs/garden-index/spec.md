## ADDED Requirements

### Requirement: Planning date candidates

The completion context SHALL be a planning date where the text before the cursor, after its indentation, is `SCHEDULED: <` or `DEADLINE: <` and a typed text with no white space, `<` or `>`, on a line that does not start with `- `. The replaced range SHALL hold the typed text, the rest of the date, a weekday name after it, and the `>` when nothing else stands before it; when a time or a repeater follows the weekday, the range SHALL end with the weekday. The candidates SHALL be the 14 days from today, each written `yyyy-MM-dd EEE`, kept when the date or the weekday starts with the typed text, or the one day that `today`, `tomorrow` or `yesterday` names when the typed text starts it with three or more characters. A typed `yyyy-MM-dd` SHALL come first with its weekday. Each candidate SHALL insert its text and, when the range holds the `>`, a `>`.

#### Scenario: An empty date

- **WHEN** today is 2026-12-03 and a line under a block reads `  SCHEDULED: <` with the cursor at its end
- **THEN** the candidates are `2026-12-03 Thu` for today, `2026-12-04 Fri` for tomorrow, and the days to `2026-12-16 Wed`, each inserting the date and `>`

#### Scenario: A weekday

- **WHEN** today is 2026-12-03 and the typed text is `fr`
- **THEN** the candidates are `2026-12-04 Fri` and `2026-12-11 Fri`

#### Scenario: A typed date

- **WHEN** the typed text is `2026-12-25`
- **THEN** the first candidate is `2026-12-25 Fri`

#### Scenario: A time and a repeater

- **WHEN** a line reads `  SCHEDULED: <2026-12-04 Fri 10:00 .+1d>` with the cursor after `2026-12`
- **THEN** the replaced range is `2026-12-04 Fri` and a candidate inserts no `>`

#### Scenario: A bullet

- **WHEN** a line reads `- SCHEDULED: <` with the cursor at its end
- **THEN** there is no completion context
