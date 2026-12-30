"""Paths, title matching and routes shared by the parity tasks."""
import html
import html.parser
import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys
import unicodedata
import urllib.parse
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
PARITY_ROOT = REPO / '.try' / 'parity'
GARDEN_ADDRESS = 'github.com/codekiln/logseq-encode-garden'


def encode_garden():
    result = subprocess.run(['ghq', 'list', '--full-path', '--exact', GARDEN_ADDRESS],
                            capture_output=True, text=True, check=True)
    path = result.stdout.strip().splitlines()
    if not path:
        raise SystemExit(f'ghq has no checkout of {GARDEN_ADDRESS}; pass --garden PATH')
    return Path(path[0])


# A run on a large garden runs in a systemd scope of its own with this memory limit, and Node gets
# this share of it as its heap. A first load of logseq-encode-garden needs a heap of about 4 GB.
FULL_MEMORY = '8G'
HEAP_SHARE = 0.75
# Set in the environment of a task that runs in its own scope, to the scope's memory limit.
SCOPE_ENV = 'LSG_PARITY_SCOPE_MEMORY'
UNITS = {'K': 1 << 10, 'M': 1 << 20, 'G': 1 << 30, 'T': 1 << 40}


def memory_size(size):
    """The size in octets of a systemd memory limit such as `8G` or `6144M`."""
    match = re.fullmatch(r'\s*(\d+(?:\.\d+)?)\s*([KMGT]?)\s*', size.upper())
    if not match:
        raise SystemExit(f'--memory {size}: pass a size such as 8G or 6144M')
    return int(float(match.group(1)) * UNITS.get(match.group(2), 1))


def heap_option(memory):
    """The Node option that sets a heap that fits in `memory`."""
    return f'--max-old-space-size={int(memory_size(memory) * HEAP_SHARE) >> 20}'


def run_in_own_scope(memory, argv=None):
    """Run this task again in a systemd scope of its own with MemoryMax=`memory`, outside the
    scope of the shell or agent that started it, and exit with its status. SCOPE_ENV tells
    Logseq's export to take a heap of HEAP_SHARE of `memory`. Returns at once when the task
    already runs in such a scope; without systemd-run, as on macOS, the task goes on in place
    with that heap."""
    memory_size(memory)
    if os.environ.get(SCOPE_ENV):
        return
    os.environ[SCOPE_ENV] = memory
    systemd_run = shutil.which('systemd-run')
    if systemd_run is None:
        print(f'No systemd-run here; running in place with Node option {heap_option(memory)}', flush=True)
        return
    argv = sys.argv if argv is None else argv
    print(f'Running in a systemd scope of its own with MemoryMax={memory}', flush=True)
    result = subprocess.run([systemd_run, '--user', '--scope', '--quiet', '--collect',
                             '-p', f'MemoryMax={memory}', sys.executable, *argv])
    if result.returncode in (-9, 137):
        sys.exit(f'The run was killed, most likely because it used all of MemoryMax={memory}. '
                 'Raise the limit with --memory, such as --memory 12G.')
    sys.exit(result.returncode)


def program(name):
    """Import the parity task `<name>.py` beside this file. A task whose name has a hyphen, such
    as build-bench.py, can't be named in an import statement."""
    module_name = name.replace('-', '_')
    if module_name not in sys.modules:
        spec = importlib.util.spec_from_file_location(module_name, HERE / f'{name}.py')
        module = importlib.util.module_from_spec(spec)
        sys.modules[module_name] = module
        spec.loader.exec_module(module)
    return sys.modules[module_name]


def node_folder(source, files):
    """A folder under target/ that holds copies of `files` from `source`, where npm installs the
    packages they pin. mise would list each program in a node_modules/ folder under .mise/tasks/
    as a task."""
    folder = REPO / 'target' / source.name
    folder.mkdir(parents=True, exist_ok=True)
    for name in files:
        shutil.copyfile(source / name, folder / name)
    return folder


def install_chromium():
    """Download Playwright's Chromium the first time a task needs it."""
    print("Checking Playwright's Chromium (downloaded on first use)", flush=True)
    subprocess.run([sys.executable, '-m', 'playwright', 'install', 'chromium-headless-shell'], check=True)


def split_options(argv, flags_with_values, flags=()):
    """Split `argv` into this task's own arguments and the rest. The task's own come first,
    each flag in `flags_with_values` with its value and each flag in `flags` alone; the rest
    start at the first other word, or after `--`. mise drops a `--` before it runs a task, so the
    task can't rely on one."""
    own = []
    index = 0
    while index < len(argv):
        word = argv[index]
        if word == '--':
            return own, argv[index + 1:]
        if word in ('-h', '--help', *flags):
            own.append(word)
            index += 1
        elif word in flags_with_values:
            own += argv[index:index + 2]
            index += 2
        elif word.split('=', 1)[0] in flags_with_values:
            own.append(word)
            index += 1
        else:
            break
    return own, argv[index:]


def lsg_binary():
    target = Path(os.environ.get('CARGO_TARGET_DIR', REPO / 'target'))
    return target / 'release' / 'lsg'


def release_lsg():
    """Build the checkout's release lsg and return its path."""
    subprocess.run(['cargo', 'build', '--locked', '--release', '--bin', 'lsg'], cwd=REPO, check=True)
    return lsg_binary()


def debug_lsg():
    """Build the checkout's debug binaries and return the path of lsg."""
    subprocess.run(['cargo', 'build', '--locked'], cwd=REPO, check=True)
    return Path(os.environ.get('CARGO_TARGET_DIR', REPO / 'target')) / 'debug' / 'lsg'


def new_run_dir():
    stamp = datetime.now(timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    path = PARITY_ROOT / stamp
    path.mkdir(parents=True)
    return path


def runs():
    return sorted(p for p in PARITY_ROOT.glob('*') if (p / 'settings.json').exists())


def latest_run(explicit=None):
    if explicit:
        return Path(explicit)
    found = runs()
    if not found:
        raise SystemExit('no parity build found; run `mise run parity:build` first')
    return found[-1]


def git_commit(path, ref='HEAD'):
    return subprocess.run(['git', '-C', str(path), 'rev-parse', ref],
                          capture_output=True, text=True, check=True).stdout.strip()


LOGSEQ_REF = 'origin/gh-pages'
LOGSEQ_BUILD_FILE = 'logseq-build.json'


def logseq_build_commit(run, garden):
    """The garden commit holding the run's Logseq build: the one parity:compare extracted, or
    origin/gh-pages for a run extracted before parity:compare recorded it."""
    recorded = Path(run) / LOGSEQ_BUILD_FILE
    if recorded.exists():
        return json.loads(recorded.read_text(encoding='utf-8'))['commit']
    return git_commit(garden, LOGSEQ_REF)


def normalize(title):
    """Match page names the way Logseq does: lower case after NFC normalization."""
    return unicodedata.normalize('NFC', title).lower()


def logseq_route(title):
    return '#/page/' + urllib.parse.quote(normalize(title), safe='')


class _IndexLinks(html.parser.HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.links = {}
        self._href = None
        self._text = []

    def handle_starttag(self, tag, attrs):
        if tag == 'a':
            href = dict(attrs).get('href') or ''
            if re.fullmatch(r'p-[0-9a-f]{16}\.html', href):
                self._href = href
                self._text = []

    def handle_data(self, data):
        if self._href:
            self._text.append(data)

    def handle_endtag(self, tag):
        if tag == 'a' and self._href:
            self.links[''.join(self._text)] = self._href
            self._href = None


def lsg_pages(index_html):
    """Map each title listed in an lsg index.html to its page file."""
    parser = _IndexLinks()
    parser.feed(index_html)
    return parser.links


LIST_SRC = re.compile(r'data-list-src="([^"]+)"')


def lsg_list(list_json):
    """Map each title in an All pages data file to its page file.

    Rows are [title, route, kind, ...]; a null route is the usual lsg_route(title).
    """
    return {row[0]: row[1] or lsg_route(row[0]) for row in json.loads(list_json)}


def lsg_index(site):
    """Map normalized titles to (title, file) for an lsg site directory.

    pages.html holds only the table's first rows, so read every title from the data file it names.
    """
    site = Path(site)
    index = site / 'pages.html'
    if not index.exists():
        index = site / 'index.html'
    index_html = index.read_text(encoding='utf-8')
    pages = lsg_pages(index_html)
    source = LIST_SRC.search(index_html)
    if source and (site / html.unescape(source.group(1))).exists():
        pages.update(lsg_list((site / html.unescape(source.group(1))).read_text(encoding='utf-8')))
    return {normalize(t): (t, f) for t, f in pages.items()}


def lsg_route(title):
    """An lsg page's file: p-<FNV-1a 64 of the title's UTF-8>.html."""
    digest = 0xcbf29ce484222325
    for byte in title.encode('utf-8'):
        digest = ((digest ^ byte) * 0x100000001b3) % (1 << 64)
    return f'p-{digest:016x}.html'


# The right sidebar on tmux: a page card, a block card, a Block references card, then ten page cards.
SIDEBAR_PAGE = 'tmux'
SIDEBAR_PAGE_CARDS = 10
BLOCK_REF = re.compile(r'<a class="block-ref-link" href="([^"]*#block-[^"]+)"')
# Marks the controls to Shift-click with data-parity-sidebar: `block` (the first visible bullet),
# `refs` (a block reference link added to the page, since tmux has none) and `page-<n>` (distinct
# page links, the current page excluded). Takes [block reference href, page links wanted].
SIDEBAR_TARGETS = '''([refHref, wanted]) => {
  const main = document.querySelector('main');
  const shown = node => node.getClientRects().length > 0;
  const bullet = [...main.querySelectorAll('ul.outline .bullet')].find(shown);
  bullet?.setAttribute('data-parity-sidebar', 'block');
  if (refHref) {
    const link = document.createElement('a');
    link.className = 'block-ref-link';
    link.setAttribute('href', refHref);
    link.setAttribute('data-parity-sidebar', 'refs');
    link.textContent = 'Block reference';
    main.append(link);
  }
  const seen = new Set([location.pathname.split('/').pop()]);
  const pages = [];
  for (const link of main.querySelectorAll('a[href^="p-"]:not(.block-ref-link)')) {
    const href = link.getAttribute('href');
    if (href.includes('#') || seen.has(href) || !shown(link)) continue;
    seen.add(href);
    link.setAttribute('data-parity-sidebar', 'page-' + pages.length);
    pages.push(href);
    if (pages.length === wanted) break;
  }
  return {block: !!bullet, refs: !!refHref, pages};
}'''


def block_ref_href(site, first=()):
    """A block reference link's href from the site, as a page file and #block- fragment; the pages
    in `first` are searched before the rest."""
    site = Path(site)
    for path in [*(site / name for name in first), *sorted(site.glob('p-*.html'))]:
        if not path.exists():
            continue
        match = BLOCK_REF.search(path.read_text(encoding='utf-8'))
        if match:
            href = match.group(1)
            return path.name + href if href.startswith('#') else href
    return None
