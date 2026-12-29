## ADDED Requirements

### Requirement: A release pull request waits for the newest Prepare release run

The Prepare release workflow SHALL turn off auto-merge on every open release pull request, the ones whose branch starts with `release-plz-`, before it prepares anything. At its end it SHALL turn auto-merge on only when main's newest commit is the commit the run started from; otherwise it SHALL leave auto-merge off for the run of the newer commit to turn on.

#### Scenario: A pull request merges while the release pull request waits on its checks

- **WHEN** a release pull request has auto-merge on and a feature pull request merges into main
- **THEN** the Prepare release run for the merge turns auto-merge off before the release pull request can merge, adds the feature pull request's bullets, and turns auto-merge back on

#### Scenario: Two pull requests merge during one run

- **WHEN** a pull request merges into main while the Prepare release run for an earlier commit is running
- **THEN** the earlier run leaves auto-merge off, and the run for the newer commit adds both pull requests' bullets and turns auto-merge on

#### Scenario: Nothing merges during the run

- **WHEN** main's newest commit at the end of the run is the commit the run started from
- **THEN** the run turns on squash auto-merge for the release pull request, as before
