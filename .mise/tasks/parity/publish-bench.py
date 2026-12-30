#!/usr/bin/env python3
#MISE description="Time lsg publish cold and warm, with phase times, and check them against a released lsg on the same machine"
#USAGE flag "--corpus <name>" help="gitpa-sized, encode-garden or all (default: gitpa-sized)"
#USAGE flag "--garden <path>" help="Encode garden to publish (default: the encode garden from ghq)"
#USAGE flag "--runs <count>" help="Warm builds after the cold one; the fastest counts (default: 5)"
#USAGE flag "--record" help="Append the rows to docs/parity/publication-speed.json"
#USAGE flag "--check" help="Fail when warm builds are slower than the reference release allows, or a size or memory budget is exceeded"
#USAGE flag "--output <path>" help="Write the rows as JSON to this file"
#USAGE flag "-h --help" help="Show task help"
"""Time `lsg publish` on representative gardens and check it against a released lsg on the same machine.

Each corpus is published once cold and then `--runs` times warm, with `--journals`, `--search`,
`--timings` and every top-level namespace included. The first build is the cold one: it runs
right after the garden is written or checked out, without clearing the operating system's file
cache, which needs administrator rights. The fastest warm build counts, as in parity:build-bench,
because noise on a shared machine only ever adds time.

A row records the lsg commit, the corpus and its digest or commit, the machine, the cold and warm
times, the phase times of the fastest warm build, peak memory, and the output's size with the size
of each part: page HTML at the site root, `_refs/`, `assets/`, search files, `_graph/` and everything
else. `--check` also builds each corpus with the released lsg named by `reference_lsg` in the
[publication] table, alternating with this lsg's warm builds on the same machine, and fails when the
median over the rounds of this build's time divided by the release's exceeds `slowdown_pct`, as
.mise/tasks/parity/speed.py describes. lsg/Ref/Publication-Speed
(logseq-gardener-docs/pages/lsg___Ref___Publication-Speed.md) says when to move the reference. For
the encode garden, `--check` also fails when the site, its page HTML or `_refs/` exceeds its budget
in the [site] table of budgets.toml, or when its search shards together exceed
`shards_total_gzip_mb` in the [search] table, or the build's peak memory exceeds its budget in the
[publication] table.
"""
import argparse
import hashlib
import io
import json
import os
import platform
import shutil
import statistics
import subprocess
import sys
import tarfile
import tempfile
import time
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import budgets as size_budgets  # noqa: E402
import build  # noqa: E402
import common  # noqa: E402
import metrics  # noqa: E402
import sample_garden  # noqa: E402
import speed  # noqa: E402

ROWS = common.REPO / 'docs' / 'parity' / 'publication-speed.json'
CORPORA = ('gitpa-sized', 'encode-garden')
OPTIONS = ['--filename-format', 'triple-lowbar', '--journals', '--search', '--timings']
# Options for one corpus only: the generated garden's homepage holds Gitpa's homepage query.
CORPUS_OPTIONS = {'gitpa-sized': ['--homepage', sample_garden.HOMEPAGE]}
# The release archive for each system and processor that lsg is released for.
RELEASE_TARGETS = {('Linux', 'x86_64'): 'x86_64-unknown-linux-gnu', ('Darwin', 'arm64'): 'aarch64-apple-darwin',
                   ('Darwin', 'x86_64'): 'x86_64-apple-darwin'}
RELEASE_URL = 'https://github.com/codekiln/logseq-gardener/releases/download/v{version}/logseq-gardener-{target}.tar.xz'


def cpu_model():
    """The processor's model name, which a row records."""
    if sys.platform == 'darwin':
        result = subprocess.run(['sysctl', '-n', 'machdep.cpu.brand_string'], capture_output=True, text=True)
        return result.stdout.strip() or platform.machine()
    try:
        for line in Path('/proc/cpuinfo').read_text(encoding='utf-8').splitlines():
            if line.startswith('model name'):
                return line.split(':', 1)[1].strip()
    except OSError:
        pass
    return platform.processor() or platform.machine()


def environment():
    return {
        'runner': 'github-actions' if os.environ.get('GITHUB_ACTIONS') == 'true' else 'local',
        'os': f'{platform.system()} {platform.release()}',
        'machine': platform.machine(),
        'cpu': cpu_model(),
        'cpus': os.cpu_count(),
    }


def lsg_revision():
    commit = common.git_commit(common.REPO)
    dirty = subprocess.run(['git', '-C', str(common.REPO), 'status', '--porcelain', '--untracked-files=no'],
                           capture_output=True, text=True, check=True).stdout.strip()
    return commit + ('-modified' if dirty else '')


def source_size(garden):
    files = [p for d in ('pages', 'journals') for p in (Path(garden) / d).rglob('*.md')]
    return len(files), sum(p.stat().st_size for p in files)


def output_size(site):
    files = [p for p in Path(site).rglob('*') if p.is_file()]
    return len(files), sum(p.stat().st_size for p in files)


# The parts of a published site that a row records, in this order. Every file falls in one part.
PARTS = ('page_html', '_refs', 'assets', 'search', '_graph', 'other')


def part(route):
    """The part of the site that the file at `route`, relative to the output root, belongs to."""
    top, _, rest = route.partition('/')
    if not rest:
        if top.startswith('lsg-search-'):
            return 'search'
        return 'page_html' if top.endswith('.html') else 'other'
    return top if top in ('_refs', 'assets', '_graph') else 'other'


def site_parts(site):
    """The file count and size in MB of each part of a published site, keyed by PARTS."""
    totals = {name: [0, 0] for name in PARTS}
    for path in Path(site).rglob('*'):
        if path.is_file():
            entry = totals[part(path.relative_to(site).as_posix())]
            entry[0] += 1
            entry[1] += path.stat().st_size
    return {name: {'files': files, 'mb': round(size / 1_000_000, 1)} for name, (files, size) in totals.items()}


def run(command):
    """Run one build; return wall seconds, peak resident memory in bytes and the JSON report."""
    started = time.perf_counter()
    process = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    stdout = process.stdout.read()
    _, status, usage = os.wait4(process.pid, 0)
    elapsed = time.perf_counter() - started
    if os.waitstatus_to_exitcode(status) != 0:
        raise SystemExit(f'build failed: {" ".join(command[:6])} ...')
    # ru_maxrss is kilobytes on Linux and bytes on macOS.
    peak = usage.ru_maxrss * (1 if sys.platform == 'darwin' else 1024)
    return elapsed, peak, json.loads(stdout)


def measure(lsg, garden, runs, temp, extra=(), reference=None):
    """Publish once cold and `runs` times warm. With a `reference` binary, also publish with it
    once after the cold build to warm it, and then after each warm build, so the two alternate."""
    roots, _ = build.roots(Path(garden) / 'pages')
    selection = [option for root in roots for option in ('--include', root)] + list(extra)
    builds, reference_s = [], []

    def publish(binary, output):
        return run([binary, '--format', 'json', 'publish', '--graph', str(garden),
                    '--output', str(output), *OPTIONS, *selection])
    for attempt in range(runs + 1):
        output = Path(temp) / f'site-{attempt}'
        seconds, peak, report = publish(lsg, output)
        builds.append({'seconds': seconds, 'peak': peak, 'report': report})
        if attempt == 0:
            files, size = output_size(output)
            parts = site_parts(output)
            shards = [gzip for _, gzip in size_budgets.search_index_sizes(output)['shards']]
        shutil.rmtree(output)
        if reference:
            # After the cold build, the reference's first build only warms it.
            seconds = publish(reference, output)[0]
            if attempt > 0:
                reference_s.append(seconds)
            shutil.rmtree(output)
    cold, warm = builds[0], builds[1:]
    fastest = min(warm, key=lambda b: b['seconds'])
    report = fastest['report']
    measured = {
        'cold_s': round(cold['seconds'], 3),
        'warm_s': round(fastest['seconds'], 3),
        'warm_median_s': round(statistics.median(b['seconds'] for b in warm), 3),
        'runs': runs,
        'phases_ms': {phase['phase']: phase['ms'] for phase in report['timings']},
        'peak_mb': round(max(b['peak'] for b in builds) / 1_000_000),
        'published': {'pages': report['pages'], 'journals': report['journals'],
                      'withheld_pages': report['withheld_pages'], 'assets': report['assets']},
        'output': {'files': files, 'mb': round(size / 1_000_000, 1), 'parts': parts},
        'search': {'shards': len(shards), 'shards_gzip_mb': round(sum(shards) / 1_000_000, 3),
                   'largest_shard_gzip_kb': round(max(shards, default=0) / 1000, 1)},
    }
    if reference:
        measured['reference'] = {'warm_s': round(min(reference_s), 3),
                                 'ratio': round(speed.median_ratio(reference_s, [b['seconds'] for b in warm]), 4)}
    return measured


def corpus_row(name, garden, digest_or_commit):
    files, size = source_size(garden)
    key = 'digest' if name == 'gitpa-sized' else 'commit'
    corpus = {'name': name, key: digest_or_commit, 'source_files': files, 'source_mb': round(size / 1_000_000, 1)}
    if name == 'gitpa-sized':
        corpus['generator_version'] = sample_garden.VERSION
    return corpus


def reference_lsg(version):
    """The released lsg `version` for this machine, downloaded once into target/reference-lsg/, or
    None when lsg has no release for this system and processor."""
    target = RELEASE_TARGETS.get((platform.system(), platform.machine()))
    if target is None:
        return None
    folder = Path(os.environ.get('CARGO_TARGET_DIR', common.REPO / 'target')) / 'reference-lsg' / version / target
    binary = folder / 'lsg'
    if binary.is_file():
        return binary
    url = RELEASE_URL.format(version=version, target=target)
    with urllib.request.urlopen(url) as response:
        archive = response.read()
    with urllib.request.urlopen(url + '.sha256') as response:
        expected = response.read().split()[0].decode()
    if hashlib.sha256(archive).hexdigest() != expected:
        raise SystemExit(f'{url}: the download does not match its published SHA-256')
    with tarfile.open(fileobj=io.BytesIO(archive), mode='r:xz') as tar:
        data = tar.extractfile(f'logseq-gardener-{target}/lsg').read()
    folder.mkdir(parents=True, exist_ok=True)
    binary.write_bytes(data)
    binary.chmod(0o755)
    return binary


def speed_failure(corpus, measured, budget):
    """A failure message when this lsg's warm builds of `corpus` are more than `slowdown_pct` slower
    than the reference release's in the same rounds, else None."""
    limit = 1 + budget['slowdown_pct'] / 100
    ratio = measured['reference']['ratio']
    if ratio > limit:
        return (f'{corpus}: warm builds take {ratio:.3f} times as long as lsg '
                f'{budget["reference_lsg"]}\'s in the same rounds, over {limit:.2f} (slowdown_pct {budget["slowdown_pct"]})')
    return None


# The parts of the site with a size budget in the [site] table, and their labels.
SIZE_BUDGETS = (('site_mb', None, 'site'), ('page_html_mb', 'page_html', 'page HTML at the site root'),
                ('refs_mb', '_refs', '_refs/'))


def check_size(row, limits):
    """Failure messages for an encode garden row whose site, page HTML or _refs/ exceeds its budget."""
    if row['corpus']['name'] != 'encode-garden':
        return []
    failures = []
    for key, part_name, label in SIZE_BUDGETS:
        size = row['output']['mb'] if part_name is None else row['output']['parts'][part_name]['mb']
        if size > limits[key]:
            failures.append(f'{row["corpus"]["name"]}: {label} {size:,.1f} MB exceeds its {limits[key]:,} MB budget')
    return failures


def check_search(row, limits):
    """Failure message for an encode garden row whose search shards together exceed their budget."""
    search = row.get('search')
    if row['corpus']['name'] != 'encode-garden' or search is None:
        return []
    if search['shards_gzip_mb'] > limits['shards_total_gzip_mb']:
        return [f'{row["corpus"]["name"]}: search shards {search["shards_gzip_mb"]:,.3f} MB gzip exceed their '
                f'{limits["shards_total_gzip_mb"]:,} MB budget']
    return []


def check_peak(row, limits, system=sys.platform):
    """Failure messages for an encode garden row whose build peaked above its memory budget.

    Linux and macOS count resident memory differently, so each has its own budget in [publication].
    """
    if row['corpus']['name'] != 'encode-garden':
        return []
    key = 'encode_garden_peak_mb_' + ('macos' if system == 'darwin' else 'linux')
    if key in limits and row['peak_mb'] > limits[key]:
        return [f'{row["corpus"]["name"]}: peak memory {row["peak_mb"]:,} MB exceeds its {limits[key]:,} MB budget ({key})']
    return []


def describe(row):
    phases = ', '.join(f'{name} {ms / 1000:.2f}' for name, ms in row['phases_ms'].items())
    return (f'{row["corpus"]["name"]}: cold {row["cold_s"]:.2f} s, warm {row["warm_s"]:.2f} s '
            f'(median {row["warm_median_s"]:.2f} s of {row["runs"]}); phases in seconds: {phases}; '
            f'peak {row["peak_mb"]} MB; {row["output"]["files"]:,} files, {row["output"]["mb"]} MB'
            + ''.join(f'; {name} {part["files"]:,} files, {part["mb"]} MB'
                      for name, part in row['output'].get('parts', {}).items()))


def load_rows(path=ROWS):
    if not Path(path).exists():
        return []
    return json.loads(Path(path).read_text(encoding='utf-8'))['rows']


def save_rows(rows, path=ROWS):
    document = {'format_version': 1,
                'about': 'Recorded by mise run parity:publish-bench --record; see publication-speed.md.',
                'rows': rows}
    Path(path).write_text(json.dumps(document, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--corpus', choices=(*CORPORA, 'all'), default='gitpa-sized',
                        help='garden to publish (default: gitpa-sized)')
    parser.add_argument('--garden', help='encode garden path (default: the encode garden from ghq)')
    parser.add_argument('--runs', type=int, default=5, help='warm builds after the cold one (default: 5)')
    parser.add_argument('--record', action='store_true', help=f'append the rows to {ROWS.relative_to(common.REPO)}')
    parser.add_argument('--check', action='store_true',
                        help='fail when warm builds are slower than the reference release allows, or a size or memory budget is exceeded')
    parser.add_argument('--output', help='write the rows as JSON to this file')
    args = parser.parse_args()
    subprocess.run(['cargo', 'build', '--locked', '--release', '--bin', 'lsg'], cwd=common.REPO, check=True)
    lsg = str(common.lsg_binary())
    names = CORPORA if args.corpus == 'all' else (args.corpus,)
    env, revision = environment(), lsg_revision()
    budgets = metrics.load_budgets()
    budget, size_limits = budgets['publication'], budgets['site']
    recorded = load_rows()
    rows, failures = [], []
    reference = None
    if args.check:
        reference = reference_lsg(budget['reference_lsg'])
        if reference is None:
            print(f'speed not checked: lsg {budget["reference_lsg"]} has no release for '
                  f'{platform.system()} {platform.machine()}')
    with tempfile.TemporaryDirectory(prefix='lsg-publish-bench-') as temp:
        for name in names:
            if name == 'gitpa-sized':
                garden = Path(temp) / 'garden'
                identity = sample_garden.generate(garden)
            else:
                garden = Path(args.garden) if args.garden else common.encode_garden()
                identity = common.git_commit(garden)
            extra = CORPUS_OPTIONS.get(name, [])

            def judge(measured):
                failure = speed_failure(name, measured, budget)
                return {name: failure} if failure else {}

            def measure_corpus(_):
                return measure(lsg, garden, args.runs, temp, extra, reference)
            if reference:
                measured, speed_failures = speed.confirm(measure_corpus, judge)
                measured['reference']['lsg'] = budget['reference_lsg']
                failures += speed_failures.values()
            else:
                measured = measure(lsg, garden, args.runs, temp, extra)
            row = {'recorded': datetime.now(timezone.utc).strftime('%Y-%m-%d'), 'lsg': revision,
                   'corpus': corpus_row(name, garden, identity), 'environment': env,
                   'options': OPTIONS[2:4] + extra, **measured}
            rows.append(row)
            print(describe(row))
            if args.check:
                if reference and not speed_failures:
                    print(f'  {row["reference"]["ratio"]:.3f} times as long as lsg {budget["reference_lsg"]} in the same rounds, '
                          f'within {1 + budget["slowdown_pct"] / 100:.2f}')
                over = check_size(row, size_limits) + check_search(row, budgets['search'])
                failures += over
                if row['corpus']['name'] == 'encode-garden' and not over:
                    print(f'  site within {size_limits["site_mb"]} MB, page HTML within '
                          f'{size_limits["page_html_mb"]} MB, _refs/ within {size_limits["refs_mb"]} MB and '
                          f'search shards within {budgets["search"]["shards_total_gzip_mb"]} MB gzip')
                peak = check_peak(row, budget)
                failures += peak
                if row['corpus']['name'] == 'encode-garden' and not peak:
                    print(f'  peak memory {row["peak_mb"]:,} MB within its budget')
    if args.output:
        Path(args.output).write_text(json.dumps(rows, indent=2) + '\n', encoding='utf-8')
    if args.record:
        save_rows(recorded + rows)
        print(f'recorded {len(rows)} rows in {ROWS.relative_to(common.REPO)}')
    if failures:
        print('\n'.join(failures), file=sys.stderr)
        raise SystemExit(1)


if __name__ == '__main__':
    main()
