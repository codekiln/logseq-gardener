#!/usr/bin/env python3
"""Check the docs graph and the remaining Markdown files, run README examples, and check README web links."""
import argparse
import os
import re
from pathlib import Path
import subprocess
import urllib.error
import urllib.parse
import urllib.request

DOCS = Path('logseq-gardener-docs')
# Markdown documents outside the graph, such as the parity reports, whose local links docs:check also checks.
OTHER_DOCS = Path('docs')
CONFIG = DOCS / 'logseq' / 'config.edn'
# The kind index pages, which carry no kind tag of their own.
KIND_PAGES = {'diataxis', 'diataxis/how to', 'diataxis/tutorial', 'diataxis/reference', 'diataxis/explanation'}
KIND_TAGS = KIND_PAGES - {'diataxis'} | {'diataxis/concept'}
PROPERTY = re.compile(r'^([A-Za-z0-9_/-]+)::\s?(.*)$')
# The documentation site, where each page is published at its title, as in SITE + 'lsg/Ref/Command%20Line/'.
SITE = 'https://codekiln.github.io/logseq-gardener/'
HOMEPAGE = 'lsg'
# README commands that install software or change the reader's configuration go in ```bash blocks, which
# docs:check does not run; it runs every ```sh block.
CHANGES_MACHINE = re.compile(r'\b(?:mise\s+(?:use|install|trust)|cargo\s+install|brew\s+install)\b')


def old_documents():
    """Markdown files in the graph folder that are not pages yet: outside its pages/, its journals/ and Logseq's
    own folder."""
    return sorted(path for path in DOCS.rglob('*.md')
                  if path.relative_to(DOCS).parts[0] not in ('pages', 'journals', 'logseq')
                  and not any(part.startswith('.') for part in path.parts))


def hidden_entries(config_text):
    """The string entries of :hidden, each with the number of strings on its line."""
    text = re.sub(r'"(?:[^"\\]|\\.)*"|;[^\n]*', lambda m: m.group(0) if m.group(0).startswith('"') else '',
                  config_text)
    match = re.search(r':hidden\s*\[(.*?)\]', text, re.S)
    entries = []
    for line in (match.group(1).splitlines() if match else []):
        strings = re.findall(r'"((?:[^"\\]|\\.)*)"', line)
        entries.extend((entry, len(strings)) for entry in strings)
    return entries


def check_hidden(documents):
    """Every remaining document has its own :hidden line, and every :hidden document still exists."""
    errors = []
    entries = hidden_entries(CONFIG.read_text(encoding='utf-8'))
    for entry, on_line in entries:
        if on_line > 1:
            errors.append(f'{CONFIG}: put :hidden entry "{entry}" on a line of its own')
    names = {entry for entry, _ in entries}
    for document in documents:
        entry = '/' + document.relative_to(DOCS).as_posix()
        if entry not in names:
            errors.append(f'{document}: add "{entry}" to :hidden in {CONFIG}, or convert the file into pages')
    for entry in sorted(names):
        if entry.endswith('.md') and not (DOCS / entry.lstrip('/')).exists():
            errors.append(f'{CONFIG}: remove the :hidden entry "{entry}"; {DOCS}{entry} does not exist')
    return errors


def page_properties(text):
    """The page properties: the key:: value lines at the top of a page file."""
    properties = {}
    for line in text.splitlines():
        match = PROPERTY.match(line)
        if not match:
            break
        properties[match.group(1).lower()] = match.group(2).strip()
    return properties


def tag_name(tag):
    """The page a tag names, lower-cased: `[[Diataxis/How To]]`, `#tag` and plain names."""
    tag = tag.strip().lstrip('#')
    if tag.startswith('[[') and tag.endswith(']]'):
        tag = tag[2:-2]
    return tag.strip().lower()


def expected_tag(title):
    for prefix, tag in (('lsg/How To/', 'Diataxis/How To'), ('lsg/Tutorial/', 'Diataxis/Tutorial'),
                        ('lsg/Ref/', 'Diataxis/Reference')):
        if title.startswith(prefix):
            return tag
    return 'Diataxis/Explanation' if title == 'lsg' or title.startswith('lsg/') else None


def page_title(page, properties):
    """A page's title: its title:: property, or its triple-lowbar file name."""
    return properties.get('title') or urllib.parse.unquote(page.stem.replace('___', '/'))


# The LazyVim Logseq book links example pages, such as Foods/Fruits/Apple, that carry
# tags:: [[lsg/Example]]. An example page may sit outside the lsg namespace so it keeps its own name.
EXAMPLE_TAG = 'lsg/example'
BOOK = 'lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers'


def page_tags(properties):
    return {tag_name(tag) for tag in properties.get('tags', '').split(',') if tag.strip()}


def is_example(properties):
    return EXAMPLE_TAG in page_tags(properties)


def check_example_pages():
    """Each example page of the book, tagged [[lsg/Example]], links the book in its first block."""
    errors = []
    for page in sorted((DOCS / 'pages').glob('*.md')):
        text = page.read_text(encoding='utf-8')
        if not is_example(page_properties(text)):
            continue
        first = next((line for line in text.splitlines() if line.lstrip().startswith('- ')), '')
        if f'[[{BOOK}]]' not in first:
            errors.append(f'{page}: an example page of the book needs [[{BOOK}]] in its first block')
    return errors


def check_kind_tags():
    """Every page other than contents.md, the kind index pages and the book's examples carries the kind tag its title names."""
    errors = []
    for page in sorted((DOCS / 'pages').glob('*.md')):
        if page.name == 'contents.md':
            continue
        properties = page_properties(page.read_text(encoding='utf-8'))
        title = page_title(page, properties)
        if title.lower() in KIND_PAGES or is_example(properties):
            continue
        expected = expected_tag(title)
        if expected is None:
            errors.append(f'{page}: {title} needs a title that names its kind: lsg/How To/..., lsg/Tutorial/..., '
                          f'lsg/Ref/... or lsg/..., or the tag [[lsg/Example]] if it is an example page of the book')
            continue
        tags = page_tags(properties)
        if tags & KIND_TAGS != {expected.lower()}:
            errors.append(f'{page}: {title} needs the kind tag [[{expected}]] in tags::, and no other kind tag')
    return errors


# A Neovim tutorial's main path is the reader's own LazyVim and graph. These names belong to the optional
# practice copy, which sits in a block that carries collapsed:: true.
PRACTICE_COPY = re.compile(r'NVIM_APPNAME|lsg-lazyvim|lsg-practice|git worktree')
NEOVIM_TUTORIAL = 'lsg/Tutorial/Neovim/'
RECALL = 'Answer from memory'


def outline_blocks(text):
    """The page's blocks in order, each a dict with its parent's index, whether it carries collapsed:: true, its
    child indexes and its lines as (line number, text)."""
    blocks, stack = [], []
    for number, line in enumerate(text.splitlines(), 1):
        start = re.match(r'^(\t*)- ', line)
        if start:
            depth = len(start.group(1))
            while stack and blocks[stack[-1]]['depth'] >= depth:
                stack.pop()
            parent = stack[-1] if stack else None
            blocks.append({'depth': depth, 'parent': parent, 'collapsed': False, 'children': [], 'lines': []})
            if parent is not None:
                blocks[parent]['children'].append(len(blocks) - 1)
            stack.append(len(blocks) - 1)
        if not blocks:
            continue
        if re.match(r'^\t*\s+collapsed::\s*true\s*$', line):
            blocks[-1]['collapsed'] = True
        blocks[-1]['lines'].append((number, line))
    return blocks


def neovim_tutorials():
    for page in sorted((DOCS / 'pages').glob('*.md')):
        text = page.read_text(encoding='utf-8')
        if page_title(page, page_properties(text)).startswith(NEOVIM_TUTORIAL):
            yield page, outline_blocks(text)


def check_practice_copy_collapsed():
    """In a Neovim tutorial, every line that names the practice copy sits in a collapsed block or under one."""
    errors = []
    for page, blocks in neovim_tutorials():
        for block in blocks:
            closed, parent = block['collapsed'], block['parent']
            while not closed and parent is not None:
                closed, parent = blocks[parent]['collapsed'], blocks[parent]['parent']
            if closed:
                continue
            errors.extend(f'{page}:{number}: put the practice copy in a block with collapsed:: true; a Neovim '
                          f'tutorial starts in the reader\'s own LazyVim and graph'
                          for number, line in block['lines'] if PRACTICE_COPY.search(line))
    return errors


def check_recall_answers_collapsed():
    """In a Neovim tutorial, each question under "Answer from memory" is its own block, with its answer in a child
    block that carries collapsed:: true, so the reader sees the answer only on request."""
    errors = []
    for page, blocks in neovim_tutorials():
        for block in blocks:
            number, first = block['lines'][0]
            if RECALL not in first:
                continue
            if '?' in first:
                errors.append(f'{page}:{number}: put each recall question in its own child block')
            if not block['children']:
                errors.append(f'{page}:{number}: give each recall question a child block')
            for index in block['children']:
                question = blocks[index]
                q_number, q_first = question['lines'][0]
                answers = [blocks[i] for i in question['children'] if blocks[i]['collapsed'] and blocks[i]['children']]
                if not q_first.rstrip().endswith('?') or len(question['children']) != 1 or not answers:
                    errors.append(f'{page}:{q_number}: write one question per block, ending in "?", with its answer '
                                  f'in one child block that carries collapsed:: true and has the answer under it')
    return errors


def check_where_you_are():
    """Each Neovim tutorial's Steps section opens with a "Where you are" block that says where the reader should be
    and what they should see, so a reader can tell whether their screen matches before the first step."""
    errors = []
    for page, blocks in neovim_tutorials():
        steps = [block for block in blocks if re.match(r'^\t*- #+ Steps\s*$', block['lines'][0][1])]
        if not steps:
            continue
        number, _ = steps[0]['lines'][0]
        first = blocks[steps[0]['children'][0]]['lines'][0][1] if steps[0]['children'] else ''
        if not re.match(r'^\t*- #+ Where you are\s*$', first):
            errors.append(f'{page}:{number}: open the Steps section with a "### Where you are" block')
    return errors


def without_code(text):
    """Markdown text with its fenced code blocks and code spans removed, so example syntax is not a link."""
    text = re.sub(r'(?ms)^[ \t]*(`{3,}|~{3,}).*?^[ \t]*\1[ \t]*$', '', text)
    return re.sub(r'(`+).+?\1', '', text)


def check_relative_links(files):
    errors = []
    for file in files:
        for link in re.findall(r'\[[^\]]*\]\(([^)]+)\)', without_code(file.read_text(encoding='utf-8'))):
            if link.startswith(('https://', 'http://')):
                continue
            target = urllib.parse.unquote(link.split('#')[0])
            if target and not (file.parent / target).exists():
                errors.append(f'{file}: missing link {link}')
    return errors


def web_links(file):
    return sorted({link for link in re.findall(r'\[[^\]]*\]\(([^)]+)\)', file.read_text(encoding='utf-8'))
                   if link.startswith(('https://', 'http://'))})


def check_site_links(file):
    """Every link to the documentation site names a page of the docs graph by its title."""
    titles = {page_title(page, page_properties(page.read_text(encoding='utf-8')))
              for page in (DOCS / 'pages').glob('*.md')}
    errors = []
    for link in web_links(file):
        if not link.startswith(SITE):
            continue
        path = urllib.parse.unquote(link[len(SITE):].split('#')[0]).removesuffix('index.html').strip('/')
        if (path or HOMEPAGE) not in titles:
            errors.append(f'{file}: {link} names no page in {DOCS}/pages; a page is published at its title, '
                          f'such as {SITE}lsg/Ref/Command%20Line/')
    return errors


def check_web_links(file):
    """Request every web link in the file, including its links to the documentation site."""
    failures = []
    for url in web_links(file):
        request = urllib.request.Request(url, headers={'User-Agent': 'lsg-documentation-check'})
        try:
            with urllib.request.urlopen(request, timeout=30) as response:
                print(f'{response.status} {url}')
        except (urllib.error.URLError, TimeoutError) as error:
            failures.append(f'{file}: {url}: {getattr(error, "code", None) or error}')
    return failures


def run_commands(file):
    """Run every ```sh block in the file with this checkout's release build first on PATH."""
    blocks = re.findall(r'```sh\n(.*?)```', file.read_text(encoding='utf-8'), re.S)
    for block in blocks:
        if CHANGES_MACHINE.search(block):
            raise SystemExit(f'{file}: a ```sh block installs software or changes configuration, and docs:check '
                             f'runs every ```sh block; put that command in a ```bash block:\n{block}')
    release = Path(os.environ.get('CARGO_TARGET_DIR', 'target')).resolve() / 'release'
    env = {**os.environ, 'PATH': f'{release}{os.pathsep}{os.environ.get("PATH", "")}'}
    for block in blocks:
        subprocess.run(['bash', '-e', '-c', block], check=True, timeout=300, env=env)


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--remote', action='store_true', help='check README web links (requires network)')
args = parser.parse_args()
readme = Path('README.md')
if args.remote:
    failures = check_web_links(readme)
    if failures:
        raise SystemExit('\n'.join(failures))
    print('README web links, including its links to the documentation site, checked')
    raise SystemExit
documents = old_documents()
other_documents = sorted(OTHER_DOCS.rglob('*.md'))
errors = [*check_relative_links([readme, Path('CONTRIBUTING.md'), Path('THIRD_PARTY_NOTICES.md'), *documents,
                                *other_documents]),
          *check_site_links(readme), *check_hidden(documents), *check_kind_tags(), *check_example_pages(), *check_practice_copy_collapsed(),
          *check_recall_answers_collapsed(), *check_where_you_are()]
if errors:
    raise SystemExit('\n'.join(errors))
run_commands(readme)
print('README commands and site links, docs graph tags, :hidden entries and local documentation links passed')
