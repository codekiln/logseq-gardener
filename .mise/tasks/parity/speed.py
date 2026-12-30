"""The one way every time budget that CI checks stays reliable on shared runners.

GitHub's runners vary in speed from one job to the next by more than a slowdown worth catching:
the warm Gitpa-sized build of two pull requests a day apart took 5.18 s and 6.21 s on runners with
the same processor model (issue #1914).
So a time budget follows two rules, and the checks that CI runs use this module for both:

1. **Compare on the same runner.** Time what is checked against a reference on the same runner, in
   interleaved rounds, and judge the median over the rounds of the difference or the ratio in
   each round. A slow runner, or a slow moment of it, slows both builds of a round, so it barely
   changes their difference or ratio (issue #1256). A budget that is a fixed number of
   milliseconds, such as a completion request's, has no reference and skips this rule.
2. **Measure a miss again before failing.** When the first measurement is over budget, measure
   once more from scratch and fail only when the new measurement is over budget too. A real
   slowdown is over budget both times; a random miss rarely is. The new measurement is judged on
   its own, never pooled with the first, so that a budget on the slowest sample stays fair.
"""
import statistics


def interleaved(commands, rounds, run):
    """Time each command once per round, all commands in each round, for `rounds` rounds.

    `commands` maps a name to an argument for `run`, which times one run and returns what it
    measured. Returns each name's list of results in round order, so that the results at one index
    come from the same round."""
    results = {name: [] for name in commands}
    for _ in range(rounds):
        for name, command in commands.items():
            results[name].append(run(command))
    return results


def median_difference(reference, measured):
    """The median over paired rounds of `measured` less `reference`, in the units given."""
    return statistics.median(m - r for r, m in zip(reference, measured, strict=True))


def median_ratio(reference, measured):
    """The median over paired rounds of `measured` divided by `reference`."""
    return statistics.median(m / r for r, m in zip(reference, measured, strict=True))


def confirm(measure, judge, log=print):
    """Judge `measure(None)` and, when it misses, judge a second measurement before failing.

    `measure(keys)` takes a new measurement from scratch and returns it. `judge(measurement)`
    returns a dict of failure messages by key, such as a variant's name, empty when the
    measurement is within budget. The second call gets the keys that missed, so a check of many
    variants can measure only those again; it may ignore them and measure everything. Returns the
    last measurement and the second measurement's failures, empty when either measurement was
    within budget."""
    measurement = measure(None)
    failures = judge(measurement)
    if not failures:
        return measurement, {}
    log('over budget, so measuring again before failing (.mise/tasks/parity/speed.py):')
    for failure in failures.values():
        log(f'  first measurement: {failure}')
    measurement = measure(set(failures))
    failures = {key: message for key, message in judge(measurement).items() if key in failures}
    log('  the second measurement is ' + ('over budget too' if failures else 'within budget, so the first was noise'))
    return measurement, failures
