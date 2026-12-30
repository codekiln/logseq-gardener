#!/usr/bin/env python3
#MISE description="Print what the Logseq 0.10.15 desktop app's [[ menu offers for each query in a garden, driving the app headless"
#USAGE flag "--garden <path>" required=#true help="Garden to open in Logseq; the task opens a copy and changes none of its files"
#USAGE flag "--app <path>" help="A Logseq 0.10.15 executable (default: Logseq.app, else the official Linux release, downloaded once)"
#USAGE arg "<query>..." var=#true help="Text typed after [[, one menu per query"
#USAGE flag "-h --help" help="Show task help"
"""Print what the Logseq 0.10.15 desktop app's `[[` menu offers for each query in a garden.

The Logseq app comes from --app, otherwise from Logseq.app on macOS, otherwise from the
official Linux release archive that .mise/tasks/parity/logseq-export/source.json pins, whose
SHA-256 must match before it is unpacked into ~/.cache/logseq-gardener/logseq-app/.

The task copies the garden, without `.git` and `assets/`, into a temporary folder, because
Logseq writes into the folder it opens, and runs logseq-menu/menu.mjs, which opens the copy
in the app with a throwaway HOME, types `[[` and each query into a block, and reads the
menu. The report goes to stdout and to .try/parity/<UTC time>/logseq-menu.md and .json.
"""
import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import common  # noqa: E402

# install_driver copies the driver here and installs its packages beside it.
DRIVER = common.REPO / 'target' / 'logseq-menu'
FRONTEND = json.loads((HERE / 'logseq-export' / 'source.json').read_text(encoding='utf-8'))['frontend']
MACOS_APP = Path('/Applications/Logseq.app/Contents/MacOS/Logseq')
LINUX_FOLDER = 'Logseq-linux-x64'
SKIPPED = shutil.ignore_patterns('.git', 'assets', 'node_modules')


def cache_root():
    return Path(os.environ.get('XDG_CACHE_HOME') or Path.home() / '.cache') / 'logseq-gardener'


def download_app(cached):
    """Download the pinned Linux release, check its SHA-256, and unpack it into `cached`."""
    release = FRONTEND['release']
    cached.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=cached.parent) as work:
        work = Path(work)
        archive = work / Path(release['url']).name
        print(f"Downloading {release['url']}", file=sys.stderr)
        subprocess.run(['curl', '--fail', '--location', '--retry', '3', '--silent', '--show-error',
                        '--output', str(archive), release['url']], check=True)
        digest = hashlib.sha256()
        with open(archive, 'rb') as data:
            for chunk in iter(lambda: data.read(1 << 20), b''):
                digest.update(chunk)
        if digest.hexdigest() != release['sha256']:
            sys.exit(f"{release['url']} has SHA-256 {digest.hexdigest()}, "
                     f"but .mise/tasks/parity/logseq-export/source.json pins {release['sha256']}")
        unpacked = work / 'app'
        with zipfile.ZipFile(archive) as bundle:
            for entry in bundle.infolist():
                parts = entry.filename.split('/')
                if '..' in parts or entry.filename.startswith('/'):
                    sys.exit(f"{release['url']} holds an unsafe path: {entry.filename}")
                target = unpacked / entry.filename
                if entry.is_dir():
                    target.mkdir(parents=True, exist_ok=True)
                    continue
                target.parent.mkdir(parents=True, exist_ok=True)
                with bundle.open(entry) as source, open(target, 'wb') as out:
                    shutil.copyfileobj(source, out)
                mode = entry.external_attr >> 16
                if mode:
                    target.chmod(mode & 0o777)
        archive.unlink()
        shutil.rmtree(cached, ignore_errors=True)
        unpacked.rename(cached)
    return cached


def logseq_app(explicit=None):
    """The Logseq executable: --app, Logseq.app on macOS, or the pinned Linux release."""
    if explicit:
        return Path(explicit)
    if MACOS_APP.exists():
        return MACOS_APP
    cached = cache_root() / 'logseq-app' / FRONTEND['version']
    executable = cached / LINUX_FOLDER / 'Logseq'
    if not executable.exists():
        download_app(cached)
    return executable


def install_driver():
    common.node_folder(HERE / 'logseq-menu', ('package.json', 'package-lock.json', 'menu.mjs', 'flashcards.mjs'))
    if not (DRIVER / 'node_modules' / 'playwright').is_dir():
        subprocess.run(['npm', 'ci', '--silent', '--no-audit', '--no-fund'], cwd=DRIVER, check=True)


def read_menus(garden, queries, app=None):
    """What Logseq's `[[` menu offers for each query in `garden`, as menu.mjs prints it:
    `{"pages": <count>, "menus": {query: [{"name": ..., "new_page": true?}, ...]}}`."""
    app = app or logseq_app()
    install_driver()
    with tempfile.TemporaryDirectory(prefix='lsg-logseq-menu-') as work:
        work = Path(work)
        copy = work / 'garden'
        shutil.copytree(garden, copy, ignore=SKIPPED, symlinks=True)
        home = work / 'home'
        home.mkdir()
        found = subprocess.run(['node', DRIVER / 'menu.mjs', app, home, copy, *queries],
                               cwd=DRIVER, stdout=subprocess.PIPE, text=True)
    if found.returncode != 0:
        sys.exit(f'error: the Logseq driver exited {found.returncode}')
    return json.loads(found.stdout)


def markdown(garden, app, result):
    lines = ['# Logseq `[[` menu', '', f'- Garden: {garden}', f'- Logseq: {app}',
             f"- Pages Logseq knows: {result['pages']}", '']
    for query, items in result['menus'].items():
        lines.append(f'## `[[{query}`')
        lines.append('')
        if not items:
            lines.append('No menu.')
        for number, item in enumerate(items, 1):
            suffix = ' (New page)' if item.get('new_page') else ''
            lines.append(f"{number}. `{item['name']}`{suffix}")
        lines.append('')
    return '\n'.join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    parser.add_argument('--garden', required=True, help='garden root, the folder that holds logseq/config.edn')
    parser.add_argument('--app', help='Logseq 0.10.15 executable (default: Logseq.app, else the pinned Linux release)')
    parser.add_argument('query', nargs='+', help='text typed after [[')
    args = parser.parse_intermixed_args()

    garden = Path(args.garden).resolve()
    if not (garden / 'logseq' / 'config.edn').is_file():
        sys.exit(f'error: {garden} holds no logseq/config.edn')
    app = logseq_app(args.app)
    result = read_menus(garden, args.query, app)
    report = markdown(garden, app, result)
    run = common.new_run_dir()
    (run / 'logseq-menu.md').write_text(report + '\n', encoding='utf-8')
    (run / 'logseq-menu.json').write_text(json.dumps(result, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')
    print(report)
    print(f'Report: {run}/logseq-menu.md', file=sys.stderr)


if __name__ == '__main__':
    main()
