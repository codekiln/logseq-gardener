## Purpose

CI checks time budgets on shared runners whose speed varies from job to job. Each check compares what it measures with a reference on the same runner, and measures a miss again before it fails, so a slow runner or a random miss doesn't fail a pull request while a real slowdown still does.

## Requirements

### Requirement: Compare a time budget with a reference on the same runner

A time budget that CI checks and that has a reference SHALL time what it checks and the reference on the same machine, alternating the two once each per round, and SHALL judge the median over the rounds of the difference or the ratio between the two in each round. `.mise/tasks/parity/speed.py` SHALL provide this as `interleaved`, `median_difference` and `median_ratio`. The `publication-speed`, `build-plugins` and `offline-browser` jobs SHALL check their time budgets this way. A budget that is a fixed time a person notices, such as `lsp:typing`'s completion budget, has no reference.

#### Scenario: A slow runner leaves the ratio
- **WHEN** a runner is 45% slower than another for a whole job, and in each round the build checked takes 10% longer than its reference on both runners
- **THEN** the median ratio is 1.1 on both runners

#### Scenario: A slow moment in one round
- **WHEN** one round's builds are both 6 seconds slower than the other rounds' and the build checked adds 0.2 seconds in every round
- **THEN** the median difference is 0.2 seconds

### Requirement: Measure a time budget's miss again before failing

When a measurement of a time budget that CI checks is over budget, the check SHALL take a second measurement from scratch and SHALL fail only for the budgets that the second measurement is also over. The check SHALL judge the second measurement on its own, without the first measurement's samples. A check of several variants MAY measure again only the variants that missed and the builds they compare with. The log SHALL show the first measurement's misses and whether the second measurement was over budget too, and the check's report SHALL show the second measurement's result. `.mise/tasks/parity/speed.py` SHALL provide this as `confirm`, and the `publication-speed`, `build-plugins`, `offline-browser` and `lsp-replay` jobs SHALL use it for every time budget they check.

#### Scenario: A random miss
- **WHEN** the first measurement is over budget and the second is within it
- **THEN** the check passes and logs that the first measurement was over budget

#### Scenario: A real slowdown
- **WHEN** both measurements are over budget
- **THEN** the check fails with the second measurement's result

#### Scenario: Only what missed fails
- **WHEN** the first measurement misses one variant's budget and the second misses that budget and another variant's
- **THEN** the check fails only the variant the first measurement missed

#### Scenario: Injected delay
- **WHEN** `lsg publish` sleeps for one second before a Gitpa-sized build that takes about four seconds
- **THEN** `parity:publish-bench --check` fails both measurements
