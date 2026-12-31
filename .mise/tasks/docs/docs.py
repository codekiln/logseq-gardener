#!/usr/bin/env python3
"""Check the docs graph and the remaining Markdown files, run README examples, and check README web links."""
import argparse
import json
import os
import re
import unicodedata
from pathlib import Path
import subprocess
import sys
import urllib.error
import urllib.parse
import urllib.request

sys.path.insert(0, str(Path(__file__).resolve().parent))
import journal_entries  # noqa: E402

DOCS = Path('logseq-gardener-docs')
# Markdown documents outside the graph, such as the parity reports, whose local links docs:check also checks.
OTHER_DOCS = Path('docs')
CONFIG = DOCS / 'logseq' / 'config.edn'
# The kind index pages, which carry no kind tag of their own.
KIND_PAGES = {'diataxis', 'diataxis/how-to', 'diataxis/tutorial', 'diataxis/reference', 'diataxis/explanation'}
KIND_TAGS = KIND_PAGES - {'diataxis'} | {'diataxis/concept'}
PROPERTY = re.compile(r'^([A-Za-z0-9_/-]+)::\s?(.*)$')
# The documentation site, where each page is published at its title, as in SITE + 'lsg/Ref/Command-Line/'.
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
    """The page a tag names, lower-cased: `[[Diataxis/How-To]]`, `#tag` and plain names."""
    tag = tag.strip().lstrip('#')
    if tag.startswith('[[') and tag.endswith(']]'):
        tag = tag[2:-2]
    return tag.strip().lower()


def expected_tag(title):
    """The kind tag a title names. A page outside the lsg namespace, such as Logseq or mise, explains a
    tool or concept at its own name, so it carries the explanation tag."""
    for prefix, tag in (('lsg/How-To/', 'Diataxis/How-To'), ('lsg/Tutorial/', 'Diataxis/Tutorial'),
                        ('lsg/Ref/', 'Diataxis/Reference')):
        if title.startswith(prefix):
            return tag
    return 'Diataxis/Explanation'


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
    """In a Neovim tutorial, each question under "Answer from memory" is its own flashcard: a block that ends in
    "? #card", carries collapsed:: true and has its answer in the blocks under it, so the reader sees the answer only
    on request and can review the question with Logseq's flashcards."""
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
                if not q_first.rstrip().endswith('? #card') or not question['collapsed'] or not question['children']:
                    errors.append(f'{page}:{q_number}: write each question as a flashcard: one block ending in '
                                  f'"? #card", with collapsed:: true under its first line and the answer in the '
                                  f'blocks under it')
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


def check_introduction():
    """Each Neovim tutorial with a Steps section opens with a section headed "Introduction", whose first block says
    why the lesson's practice matters in a knowledge garden. The check finds the heading and a block under it; the
    writer and the reviewer judge the sentence."""
    errors = []
    for page, blocks in neovim_tutorials():
        if not any(re.match(r'^\t*- #+ Steps\s*$', block['lines'][0][1]) for block in blocks):
            continue
        sections = [block for block in blocks if re.match(r'^\t*- ## ', block['lines'][0][1])]
        number, first = sections[0]['lines'][0] if sections else blocks[0]['lines'][0]
        if not sections or not re.match(r'^\t*- ## Introduction\s*$', first) or not sections[0]['children']:
            errors.append(f'{page}:{number}: open the lesson with a "## Introduction" section whose first block says '
                          f'why the practice matters in a knowledge garden')
    return errors


# A claim about how Logseq behaves links Logseq's documentation, or Logseq's code at the release lsg matches.
LOGSEQ_DOCS = 'https://docs.logseq.com/'
LOGSEQ_CODE = re.compile(r'https://github\.com/logseq/logseq/(?:blob|tree)/([^/\s)]+)/')
LOGSEQ_RELEASE = '0.10.15'


def check_logseq_sources():
    """Each Neovim tutorial with a Steps section links Logseq's documentation for its practice in its Introduction,
    or Logseq's code at the 0.10.15 tag when the documentation doesn't cover the practice. Every link to Logseq's code
    names that tag, so a line number keeps pointing at the code the sentence describes."""
    errors = []
    for page, blocks in neovim_tutorials():
        if not any(re.match(r'^\t*- #+ Steps\s*$', block['lines'][0][1]) for block in blocks):
            continue
        for number, line in lines_outside_code_blocks(page):
            errors.extend(f'{page}:{number}: link Logseq\'s code at the {LOGSEQ_RELEASE} tag, not {ref}'
                          for ref in LOGSEQ_CODE.findall(line) if ref != LOGSEQ_RELEASE)
        intro = next((index for index, block in enumerate(blocks)
                      if re.match(r'^\t*- ## Introduction\s*$', block['lines'][0][1])), None)
        if intro is None:
            continue
        pending, text = [intro], []
        while pending:
            block = blocks[pending.pop()]
            text.extend(line for _, line in block['lines'])
            pending.extend(block['children'])
        text = '\n'.join(text)
        if LOGSEQ_DOCS not in text and f'github.com/logseq/logseq/blob/{LOGSEQ_RELEASE}/' not in text:
            errors.append(f'{page}:{blocks[intro]["lines"][0][0]}: link Logseq\'s documentation for the lesson\'s '
                          f'practice in its Introduction, or Logseq\'s code at {LOGSEQ_RELEASE} when the '
                          f'documentation doesn\'t cover it')
    return errors


# The book plan page says which lesson covers each keymap and command, and lists what is outside the book.
BOOK_PLAN = DOCS / 'pages' / 'lsg___LazyVim-Logseq-Book-Plan.md'
BOOK_STYLE = Path('experiments/neovim-tutorial/book-style.md')
# Page names that are also what a reader types, such as the program `lsg`, the program `mise`, or the
# `logseq` folder and which-key menu, which stay in code formatting.
TYPED_PAGE_NAMES = {'lsg', 'logseq', 'mise'}


def code_spans(line):
    return re.findall(r'(`+)(.+?)\1', line)


def lines_by_code_block(page):
    """The page's lines, other than fence lines, as (line number, text, whether the line is in a code block)."""
    fence = None
    for number, line in enumerate(page.read_text(encoding='utf-8').splitlines(), 1):
        mark = re.match(r'^[\t ]*(?:- )?(`{3,}|~{3,})', line)
        if mark:
            fence = None if fence and mark.group(1).startswith(fence) else (fence or mark.group(1))
            continue
        yield number, line, fence is not None


def lines_outside_code_blocks(page):
    """The page's lines outside fenced code blocks, as (line number, text)."""
    return ((number, line) for number, line, in_code in lines_by_code_block(page) if not in_code)


def page_names():
    """Every page title and alias of the docs graph, lower-cased."""
    names = set()
    for page in (DOCS / 'pages').glob('*.md'):
        properties = page_properties(page.read_text(encoding='utf-8'))
        names.add(page_title(page, properties).lower())
        names.update(tag_name(alias) for alias in properties.get('alias', '').split(',') if alias.strip())
    return names - TYPED_PAGE_NAMES


def check_page_names_linked():
    """A Neovim tutorial writes a page of the graph as [[Page]], so the reader can follow it with gd and click it
    on the site; code formatting is for what the reader types."""
    names, errors = page_names(), []
    for page, _ in neovim_tutorials():
        for number, line in lines_outside_code_blocks(page):
            for _, span in code_spans(line):
                if span.strip().lower() in names:
                    errors.append(f'{page}:{number}: write the page `{span}` as the link [[{span}]], not in '
                                  f'code formatting')
    return errors


# A reader reads a lesson in a half-width LazyVim window: 93 columns on a laptop screen, about 86 after the line
# numbers and sign column. A drawing in a code block that is wider than that wraps and falls apart
# (https://github.com/codekiln/logseq-gardener/issues/1519, replace screen drawings that wrap in a half-width window).
# 80 is also the width `gqq` wraps a block to in a page of a graph. A tab counts as LazyVim's tabstop, 2.
DRAWING_WIDTH = 80
TABSTOP = 2
# A line is part of a drawing when, after the indent guides LazyVim shows for nested blocks, it holds a box-drawing character, an
# arrow or a shape, or lines words up in columns with three or more spaces. A long line of plain text, such as a
# command or a block's text, wraps without losing its meaning, so the check leaves it alone.
INDENT_GUIDES = re.compile(r'^[\s│]*')
DRAWING_MARK = re.compile(r'[\u2190-\u21ff\u2500-\u257f\u25a0-\u25ff]|\S {3,}\S')


def display_width(line):
    return sum(2 if unicodedata.east_asian_width(char) in 'WF' else 1 for char in line.expandtabs(TABSTOP))


def check_journal_repeats():
    """No journal, with the entries that will fold into it, holds the same top-level block twice. Git merges journals
    by keeping the lines from both sides, so an entry that both sides of a merge carry ends up in the journal twice,
    and an entry file can repeat a block that a journal already has."""
    errors = []
    for blocks in journal_entries.days().values():
        first = {}
        for path, number, text in blocks:
            if text in first:
                errors.append(f'{path}:{number}: this entry repeats {first[text]}; delete this copy')
            else:
                first[text] = f'{path}:{number}'
    return errors


def check_drawing_width():
    """In a Neovim tutorial, each line of a drawing in a code block fits in a half-width LazyVim window, counting the
    outline indent in front of it."""
    errors = []
    for page, _ in neovim_tutorials():
        for number, line, in_code in lines_by_code_block(page):
            if not in_code:
                continue
            width = display_width(line)
            if width > DRAWING_WIDTH and DRAWING_MARK.search(INDENT_GUIDES.sub('', line)):
                errors.append(f'{page}:{number}: this drawing is {width} columns wide, counting a tab as {TABSTOP}, '
                              f'and wraps in a half-width window; make it fit in {DRAWING_WIDTH} or describe the '
                              f'screen in a sentence')
    return errors


def rejected_phrases():
    """The phrases codekiln rejected, from the book style guide: (phrase, rewrite rule)."""
    text = BOOK_STYLE.read_text(encoding='utf-8')
    section = text.split('### Phrases codekiln rejected', 1)[1].split('\n#', 1)[0]
    return re.findall(r'^- "([^"]+)": (.+)$', section, re.M)


def check_rejected_phrases():
    """A Neovim tutorial uses none of the phrases codekiln rejected in review."""
    phrases, errors = rejected_phrases(), []
    for page, _ in neovim_tutorials():
        for number, line in lines_outside_code_blocks(page):
            for phrase, rule in phrases:
                if phrase.lower() in line.lower():
                    errors.append(f'{page}:{number}: codekiln rejected "{phrase}": {rule}')
    return errors


# The page of lessons from codekiln's hand edits lists sentences agents wrote that codekiln rewrote
# (https://github.com/codekiln/logseq-gardener/issues/1554, learn from codekiln's hand edits). The lessons page and
# the book plan's Feedback Ledger quote them, so the check skips both.
HAND_EDIT_LESSONS = DOCS / 'pages' / 'lsg___Ref___Hand-Edit-Lessons.md'


def rewritten_sentences():
    """The sentences codekiln rewrote by hand, from the lessons page: (text, rule)."""
    text = HAND_EDIT_LESSONS.read_text(encoding='utf-8')
    if '## Sentences codekiln rewrote' not in text:
        raise SystemExit(f'{HAND_EDIT_LESSONS}: needs the heading "Sentences codekiln rewrote", which lists the sentences '
                         f'mise run docs:check keeps out of the docs graph')
    section = text.split('## Sentences codekiln rewrote', 1)[1].split('\n\t- ## ', 1)[0]
    return re.findall(r'^\t*- "([^"]+)": (.+)$', section, re.M)


def check_rewritten_sentences():
    """No page of the docs graph brings back a sentence codekiln rewrote by hand."""
    sentences, errors = rewritten_sentences(), []
    for page in sorted((DOCS / 'pages').glob('*.md')):
        if page in (HAND_EDIT_LESSONS, BOOK_PLAN):
            continue
        for number, line in lines_outside_code_blocks(page):
            for sentence, rule in sentences:
                if sentence.lower() in line.lower():
                    errors.append(f'{page}:{number}: codekiln rewrote "{sentence}" by hand: {rule}')
    return errors


def plugin_keymaps():
    """The keymaps and commands the plugin adds, written as the book writes them: `\\jj`, `<Space>uX`, `zc`,
    `:Lsg status`. `mise run nvim:keymaps` reads them from the plugin in Neovim. LazyVim's `<leader>` is Space,
    and its `<localleader>` is a backslash."""
    task = Path('.mise/tasks/nvim/keymaps').resolve()
    keys = json.loads(subprocess.run([str(task)], check=True, capture_output=True, text=True).stdout)
    return {key.replace('<localleader>', '\\').replace('<leader>', '<Space>') for key in keys}


def plan_sections():
    """The plan page's blocks under "What Each Lesson Covers" and "Outside the Book"."""
    blocks = outline_blocks(BOOK_PLAN.read_text(encoding='utf-8'))
    def under(heading):
        for block in blocks:
            if re.match(rf'^\t*- #+ {heading}\s*$', block['lines'][0][1]):
                return [blocks[i] for i in block['children']]
        return []
    return blocks, under('What Each Lesson Covers'), under('Outside the Book')


def check_keymap_coverage():
    """Each keymap and command the plugin adds is covered by one lesson on the book plan page, or listed there as
    outside the book; no item is covered by two lessons."""
    blocks, lessons, outside = plan_sections()
    covered_by = {}
    for lesson in lessons:
        name = re.split(r'[:(]', re.sub(r'^\t*- ', '', lesson['lines'][0][1]))[0].strip()
        for child in (blocks[i] for i in lesson['children']):
            number, line = child['lines'][0]
            if re.match(r'^\t*- Covers:', line):
                for _, span in code_spans(line):
                    covered_by.setdefault(span, []).append(name)
    outside_items = {span for block in outside for _, span in code_spans(block['lines'][0][1])[:1]}
    errors = [f'{BOOK_PLAN}: `{item}` is covered by more than one lesson: {"; ".join(names)}'
              for item, names in sorted(covered_by.items()) if len(names) > 1]
    errors.extend(f'{BOOK_PLAN}: no lesson covers `{item}`; add it to one lesson\'s Covers: line, or list it under '
                  f'Outside the Book with the reason'
                  for item in sorted(plugin_keymaps() - covered_by.keys() - outside_items))
    return errors


# Each keymap of the book and of the plugin has a page under lsg/Keymap, so a lesson can link a key to what it does
# (https://github.com/codekiln/logseq-gardener/issues/1513, give each keymap a page under lsg/Keymap). The docs
# graph keeps page names URL-safe, and Logseq reads `zc` and `zC` as one page name, so a key page spells out each
# key that is not a lower-case letter or a digit: `<Space>` is Space, `\` is Backslash, `[` and `]` are LeftBracket
# and RightBracket, `/` is Slash, `~` is Tilde, `+` is Plus, `-` is Minus, `=` is Equals, `<CR>` is Enter, a capital is Shift- and its letter, and `<C-o>` is Ctrl-o.
# Letters typed in a row stay together, and a hyphen joins the parts: `\jj` is Backslash-jj, `zC` is z-Shift-c.
KEY_PAGE_PARENT = 'lsg/Keymap'
KEY_NAMES = {'<space>': 'Space', '<leader>': 'Space', '<localleader>': 'Backslash', '<cr>': 'Enter', '<tab>': 'Tab',
             '\\': 'Backslash', '[': 'LeftBracket', ']': 'RightBracket', '/': 'Slash', '~': 'Tilde', '+': 'Plus',
             '-': 'Minus', '=': 'Equals'}
KEY_MODIFIERS = {'c': 'Ctrl', 's': 'Shift', 'a': 'Alt'}
LABELLED_KEY_LINK = re.compile(r'\[`([^`]+)`\]\(\[\[(' + KEY_PAGE_PARENT + r'/[^\]]+)\]\]\)')


def key_page(key):
    """The page under lsg/Keymap for a key written as the book writes it: `gr`, `\\u`, `<Space>sk`, `<S-Tab>`, or
    `Shift-Tab`, `Ctrl-o` and `Tab` in a sentence."""
    prose = re.fullmatch(r'(Ctrl|Alt|Shift)-(\S+)', key)
    if prose:
        key = f'<{prose[1][0]}-{prose[2]}>'
    key = {'Tab': '<Tab>', 'Enter': '<CR>'}.get(key, key)
    parts = []
    for token in re.findall(r'<[^>]+>|.', key):
        lower = token.lower()
        if lower in KEY_NAMES:
            part = KEY_NAMES[lower]
        elif re.fullmatch(r'<[csa]-.+>', lower):
            name = token[3:-1]
            # A symbol after a modifier is spelled out too, so `<C-/>` is Ctrl-Slash.
            part = f'{KEY_MODIFIERS[lower[1]]}-{KEY_NAMES.get(f"<{name.lower()}>", KEY_NAMES.get(name, name))}'
        elif token.startswith('<'):
            part = token[1:-1]
        elif token.isupper():
            part = f'Shift-{lower}'
        else:
            part = token
        if parts and re.fullmatch(r'[a-z0-9]+', part) and re.fullmatch(r'[a-z0-9]+', parts[-1]):
            parts[-1] += part
        else:
            parts.append(part)
    return f'{KEY_PAGE_PARENT}/' + '-'.join(parts)


def book_keymaps():
    """The keymaps on the Covers: lines of the book plan, leaving out commands such as `:Lsg status`, properties
    such as `tags::`, and Logseq's syntax, such as `#card` and `{{cards}}`."""
    blocks, lessons, _ = plan_sections()
    keys = set()
    for lesson in lessons:
        for child in (blocks[i] for i in lesson['children']):
            line = child['lines'][0][1]
            if re.match(r'^\t*- Covers:', line):
                keys.update(span for _, span in code_spans(line)
                            if not span.startswith((':', '#', '{{')) and not span.endswith('::'))
    return keys


def check_key_pages():
    """Each keymap of the book and of the plugin has its page under lsg/Keymap, and a labelled link such as
    [`gr`]([[lsg/Keymap/gr]]) names the page of the key in its label."""
    titles = {page_title(page, page_properties(page.read_text(encoding='utf-8'))).lower()
              for page in (DOCS / 'pages').glob('*.md')}
    keys = book_keymaps() | {key for key in plugin_keymaps() if not key.startswith(':')}
    errors = [f'{DOCS}/pages: `{key}` has no key page; add [[{key_page(key)}]], as [[{KEY_PAGE_PARENT}]] says'
              for key in sorted(keys) if key_page(key).lower() not in titles]
    for page in sorted((DOCS / 'pages').glob('*.md')):
        for number, line in lines_outside_code_blocks(page):
            for key, target in LABELLED_KEY_LINK.findall(line):
                if key_page(key).lower() != target.lower():
                    errors.append(f'{page}:{number}: the link on `{key}` goes to [[{target}]]; the key\'s page is '
                                  f'[[{key_page(key)}]]')
    return errors


# A key the docs graph names in prose links to its page under lsg/Keymap, as [`\v`]([[lsg/Keymap/Backslash-v]]), so a
# reader in LazyVim can press gd on it and a reader on the site can click it. codekiln asked for this in Issue #1614,
# "Link each key the docs mention to its page under lsg/Keymap, beyond the book's lessons"
# (https://github.com/codekiln/logseq-gardener/issues/1614). A key stays a plain code span:
# - in a lesson of the book, which links a key only where it comes back after the lesson that introduced it;
# - on the key's own page, and on a line that already links the key's page as [[lsg/Keymap/...]];
# - in a quotation, a line that starts with > or words between double quotes, where the words are someone else's;
# - in a table column about Logseq itself, such as Logseq Desktop or In Logseq, where the key is Logseq's;
# - as `[[`, which the docs mostly write as Logseq's link syntax, not as the key that opens completion;
# - as a key in KEY_LINK_WHERE_IT_MEANS_ITS_PAGE, which does other things in other places, such as `Tab` completing a
#   command line, `Enter` choosing in a picker or `P` previewing a deck in the flashcard review window. A writer links
#   such a key only where it does what its page says;
# - on a page in KEY_LINK_PLAIN_PAGES, for the reason it gives.
KEY_LINK_PLAIN_PAGES = {
    'lsg/Ref/Logseq-Compatibility/Slides': "lists reveal.js's keys, such as `o` for the overview",
    'lsg/Ref/Site-Navigation': "lists the published site's keys, such as `o` for every slide",
}
KEY_LINK_SYNTAX = {'[['}
KEY_LINK_WHERE_IT_MEANS_ITS_PAGE = {'Tab', '<Tab>', 'Enter', '<CR>', 'P'}
MARKDOWN_LINK = re.compile(r'\[(?:[^\[\]]|\[[^\[\]]*\])*\]\((?:\[\[[^\]]*\]\]|[^)]*)\)')
QUOTATION = re.compile(r'^\t*(?:- )?>')


def key_link_pages():
    """The prose pages of the docs graph whose keys link to their pages: every page and journal but the lessons."""
    for page in sorted([*(DOCS / 'pages').glob('*.md'), *(DOCS / 'journals').glob('*.md'),
                        *journal_entries.ENTRIES.glob('*/*.md')]):
        title = page_title(page, page_properties(page.read_text(encoding='utf-8')))
        if not title.startswith(BOOK + '/') and title not in KEY_LINK_PLAIN_PAGES:
            yield page, title


def bare_keys(line, key_titles, page_title_lower, logseq_columns):
    """The code spans of a line that name a key with a page under lsg/Keymap and are not linked to it, as
    (start, end, key, page), leaving out the spans the comment above KEY_LINK_PLAIN_PAGES keeps plain."""
    if QUOTATION.match(line):
        return []
    linked = {target.lower() for target in PAGE_LINK.findall(line)}
    inside_links = [match.span() for match in MARKDOWN_LINK.finditer(line)]
    spans = [match.span() for match in re.finditer(r'(`+)(.+?)\1', line)]
    bars = [match.start() for match in re.finditer(r'(?<!\\)\|', line)
            if not any(start <= match.start() < end for start, end in spans)] if logseq_columns else []
    # A label such as [`]r`] has a bracket in it, so MARKDOWN_LINK misses it; the key's page is then in `linked`.
    # A " inside a code span, such as `{:journals "Daily"}`, opens no quotation.
    masked = re.sub(r'(`+)(.+?)\1', lambda match: ' ' * len(match[0]), line)
    quoted = [match.span() for match in re.finditer(r'"[^"]*"|“[^”]*”', masked)]
    found = []
    for match in re.finditer(r'(`+)(.+?)\1', line):
        key = match[2]
        if key in KEY_LINK_SYNTAX | KEY_LINK_WHERE_IT_MEANS_ITS_PAGE or any(
                start <= match.start() < end for start, end in [*inside_links, *quoted]):
            continue
        if logseq_columns and sum(1 for bar in bars if bar < match.start()) - 1 in logseq_columns:
            continue
        try:
            target = key_page(key)
        except KeyError:
            continue
        lower = target.lower()
        if lower in key_titles and lower != page_title_lower and lower not in linked:
            found.append((match.start(), match.end(), key, key_titles[lower]))
    return found


def key_link_lines():
    """Each prose line outside code blocks with a key to link, as (page, line number, line, bare keys)."""
    key_titles = {}
    for page in (DOCS / 'pages').glob('*.md'):
        title = page_title(page, page_properties(page.read_text(encoding='utf-8')))
        if title.lower().startswith(KEY_PAGE_PARENT.lower() + '/'):
            key_titles[title.lower()] = title
    for page, title in key_link_pages():
        header, logseq_columns = None, set()
        for number, line in lines_outside_code_blocks(page):
            cells = table_cells(line)
            if cells is None:
                header, logseq_columns = None, set()
            elif header is None:
                header = cells
                logseq_columns = {index for index, cell in enumerate(cells)
                                  if 'logseq' in cell.lower() and not re.search(r'lsg|neovim', cell.lower())}
            keys = bare_keys(line, key_titles, title.lower(), logseq_columns)
            if keys:
                yield page, number, line, keys


def check_key_links():
    """A key named in prose links to its page under lsg/Keymap."""
    return [f'{page}:{number}: link `{key}` to its page, as [`{key}`]([[{target}]]); '
            f'`python3 .mise/tasks/docs/docs.py --link-keys` links every key'
            for page, number, _, keys in key_link_lines() for _, _, key, target in keys]


def link_keys():
    """Link each key that check_key_links reports, in place, and return the pages changed."""
    changes = {}
    for page, number, line, keys in key_link_lines():
        for start, end, key, target in reversed(keys):
            line = f'{line[:start]}[{line[start:end]}]([[{target}]]){line[end:]}'
        changes.setdefault(page, {})[number] = line
    for page, lines in changes.items():
        text = page.read_text(encoding='utf-8')
        out = text.split('\n')
        for number, line in lines.items():
            out[number - 1] = line
        page.write_text('\n'.join(out), encoding='utf-8')
    return sorted(changes)


# The Logseq Desktop audit: each page under lsg/Ref/Logseq-Desktop-in-Neovim compares Logseq Desktop features with
# the way to do each one in Neovim, gives its status and links where a reader learns it. docs:check fails when a row
# has no valid status or no Learn it link, and when the plugin adds a key that no Works or Partly row names. codekiln
# asked for that check in Issue #1356,
# "Run a regular Logseq-to-LazyVim parity loop, and keep every feature in the user guide"
# (https://github.com/codekiln/logseq-gardener/issues/1356).
AUDIT_PAGES = 'lsg___Ref___Logseq-Desktop-in-Neovim___*.md'
AUDIT_STATUSES = {'Works', 'Partly', 'Not yet', "Won't do"}
ISSUE_LINK = re.compile(r'https://github\.com/codekiln/logseq-gardener/issues/\d+')
PAGE_LINK = re.compile(r'\[\[([^\]]+)\]\]')
# Keys and commands the plugin adds that no audit row names yet, because the page for their area of Logseq is still
# to come. When a row names a key on this list, docs:check prints a reminder to take the key off the list and still
# passes. docs:check fails when the plugin adds a key that is on neither this list nor a row.
KEYS_AWAITING_AUDIT_PAGE = {
    # Tasks and priorities: PR #1341, "docs(audit): add properties and tasks to the Logseq Desktop audit"
    # (https://github.com/codekiln/logseq-gardener/pull/1341), adds their page. Remove these once it merges.
    ':Lsg task', ':Lsg priority',
    # The link under the cursor: the Links and Pages page has no row yet for selecting or copying a link.
    'ar', 'ir', '\\yl',
}
# Keys and commands with no Logseq Desktop feature to compare, and the reason.
KEYS_ONLY_IN_NEOVIM = {
    ':Lsg status': 'reports on the language server, which Logseq has no counterpart for',
    '<Space>uX': 'turns off the line through finished tasks, which Logseq always draws',
    '<Space>uH': 'turns off ==highlight== colors, which Logseq always shows',
}


def table_cells(line):
    """The cells of a Markdown table row, split at each | outside code spans, or None for a line that is not a row."""
    row = re.sub(r'^\t*(?:- )?\s*', '', line)
    if not row.startswith('|'):
        return None
    cells, cell, tick = [], '', None
    for part in re.split(r'(`+)', row.strip()[1:]):
        if part.startswith('`'):
            tick = None if tick == part else (tick or part)
            cell += part
        elif tick:
            cell += part
        else:
            pieces = part.split('|')
            cell += pieces[0]
            for piece in pieces[1:]:
                cells.append(cell.strip())
                cell = piece
    return cells


def audit_rows():
    """Each feature row of the audit's pages, as (page, line number, {column name: cell}); a table with a Status
    column is a feature table."""
    for page in sorted((DOCS / 'pages').glob(AUDIT_PAGES)):
        header = None
        for number, line in lines_outside_code_blocks(page):
            cells = table_cells(line)
            if cells is None:
                header = None
            elif header is None:
                header = cells if 'Status' in cells else []
            elif header and not set(''.join(cells)) <= set('-: '):
                yield page, number, dict(zip(header, cells))


def check_audit_rows():
    """Each row of the audit has a status, and a Learn it cell that says where the reader learns the feature: a
    [[page]] for Works and Partly, the issue for Not yet, the decision and the reason for Won't do. Each key and
    command the plugin adds appears in the Neovim with lsg column of a Works or Partly row."""
    names, errors, named = page_names(), [], set()
    for page, number, row in audit_rows():
        where = f'{page}:{number}'
        status, learn = row.get('Status', ''), row.get('Learn it')
        if learn is None:
            errors.append(f'{where}: the feature table has no Learn it column')
            continue
        if status not in AUDIT_STATUSES:
            errors.append(f'{where}: status "{status}" is not one of {", ".join(sorted(AUDIT_STATUSES))}')
            continue
        links = PAGE_LINK.findall(learn)
        for link in links:
            if link.strip().lower() not in names:
                errors.append(f'{where}: Learn it links [[{link}]], which is no page of the docs graph')
        if status in {'Works', 'Partly'}:
            nothing = learn.startswith('Nothing to learn')
            if not links and not nothing:
                errors.append(f'{where}: this {status} row links no page where the reader learns the feature. In its '
                              f'Learn it cell, link a lesson, a How To or the cheat sheet as [[page]], or start the '
                              f'cell with "Nothing to learn" and say why')
            if nothing and status == 'Partly' and not ISSUE_LINK.search(learn):
                errors.append(f'{where}: this Partly row says "Nothing to learn" and links no issue. Link the issue '
                              f'for what is missing')
            for _, span in code_spans(row.get('Neovim with lsg', '')):
                named.add(span)
        elif status == 'Not yet' and not ISSUE_LINK.search(learn):
            errors.append(f'{where}: this Not yet row links no issue. Put the link to the issue that plans the '
                          f'feature in its Learn it cell')
        elif status == "Won't do":
            reason = re.sub(r'\[[^\]]*\]\([^)]*\)|\[\[[^\]]*\]\]', '', learn).strip(' .,;:')
            if not (ISSUE_LINK.search(learn) or links) or len(reason.split()) < 3:
                errors.append(f'{where}: this Won\'t do row needs a link to the decision and a sentence giving the '
                              f'reason in its Learn it cell')
    keys = plugin_keymaps()
    errors.extend(f'{DOCS}/pages/{AUDIT_PAGES}: no Works or Partly row names `{key}` in its Neovim with lsg column; '
                  f'add it to the row of the Logseq feature it does'
                  for key in sorted(keys - named - KEYS_AWAITING_AUDIT_PAGE - KEYS_ONLY_IN_NEOVIM.keys()))
    # docs:check prints a reminder for a key on KEYS_AWAITING_AUDIT_PAGE that now has a row, and still passes, so the
    # pull request that adds the row needs no change to this script.
    for key in sorted(KEYS_AWAITING_AUDIT_PAGE & named):
        print(f'docs.py: `{key}` now has an audit row; remove it from KEYS_AWAITING_AUDIT_PAGE')
    return errors


# The plugin's Vim help file, `doc/lsg.txt`, which `:help lsg` opens. It is generated, so that its text lives in the
# docs graph, as codekiln asked on Issue #1197, "Take the lsg tutorial inside Neovim with :Tutor lsg, and find it from
# :help lsg" (https://github.com/codekiln/logseq-gardener/issues/1197): the plugin says which keys, `:Lsg`
# subcommands and options exist, a key's page under lsg/Keymap gives the key's text, and the How-To below gives the
# text of each subcommand and option. `mise run nvim:help` writes the file, and docs:check fails when it is out of
# date.
HELP = Path('doc/lsg.txt')
HELP_HOW_TO = DOCS / 'pages' / 'lsg___How-To___Edit-a-Logseq-Graph-in-Neovim.md'
HELP_WIDTH = 78
HELP_INTRO = f"""\
lsg's Neovim plugin starts `lsg lsp` in each Logseq graph you open, a folder
that holds `logseq/config.edn`. It adds the |:Lsg| command, and in the
graph's buffers it sets the keys in |lsg-keys|.

To learn lsg, run |:Lsg-tutorial|. It opens the LazyVim Logseq book in Neovim,
where each lesson practises its keys on real pages. The documentation site
has the book, a page for each key and the rest of lsg's documentation:
{SITE}

When the server does not start, `:checkhealth lsg` says what is missing.

Keys are written as LazyVim sets its leaders: `<Space>` is the leader and `\\`
is the local leader."""


def plugin_inventory():
    """The keys, fold keys, `:Lsg` subcommands and options of the plugin's defaults, read from the plugin in Neovim."""
    script = f"""
vim.opt.runtimepath:prepend({json.dumps(str(Path.cwd()))})
local lsg = require("lsg")
local options = {{}}
for name in pairs(lsg.defaults) do
  table.insert(options, name)
end
-- Options unset by default have no key in the defaults: `cmd`, so the plugin chooses the `lsg` to
-- run, `show_brackets`, so each graph follows its `logseq/config.edn`, and `pdf_reader`, so the
-- plugin uses the system's PDF reader.
for _, name in ipairs({{ "cmd", "show_brackets", "pdf_reader" }}) do
  if lsg.defaults[name] == nil then
    table.insert(options, name)
  end
end
local fold = {{}}
for _, spec in ipairs(require("lsg.fold").keys) do
  table.insert(fold, spec[1])
end
io.stdout:write(vim.json.encode({{ keys = lsg.defaults.keys, fold = fold,
  commands = require("lsg.commands").order, options = options }}) .. "\\n")
"""
    return json.loads(run_nvim(script))


def run_nvim(script):
    """The output of a Lua script run in headless Neovim, which docs:check needs for the plugin's help file."""
    try:
        out = subprocess.run(['nvim', '--clean', '-l', '-'], input=script, capture_output=True, text=True)
    except FileNotFoundError:
        raise SystemExit('docs.py needs Neovim on PATH; run it with `mise run docs:check`')
    if out.returncode:
        raise SystemExit(f'docs.py: headless Neovim failed:\n{out.stderr}')
    return out.stdout


def book_key(lhs):
    """A key as the book writes it: `\\jj` for `<localleader>jj`, `<Space>uX` for `<leader>uX`."""
    return lhs.replace('<localleader>', '\\').replace('<leader>', '<Space>')


def help_markdown(text):
    """Markdown from the docs graph as help text: link labels and page names in place of links, no bold."""
    def page(match):
        # A lesson of the book opens with `:Lsg tutorial NN`; any other page by its address on the site.
        name = match[1].strip()
        lesson = re.fullmatch(re.escape(BOOK) + r'/(\d+)-.*', name)
        return f'`:Lsg tutorial {lesson[1]}`' if lesson else SITE + name + '/'

    def plain(part):
        part = re.sub(r'\[([^\]]*)\]\(\[\[[^\]]*\]\]\)', r'\1', part)
        part = re.sub(r'\[([^\]]*)\]\([^)]*\)', r'\1', part)
        part = PAGE_LINK.sub(page, part).replace('**', '')
        # Vim's help reads *word* as a tag and |word| as a link, so Markdown's emphasis and a table's | stay plain.
        return re.sub(r'\*([^*\s][^*]*)\*', r'\1', part).replace('\\|', '`|`')
    # A code span keeps its text, such as `[[Page]]`; a link label that is a code span, [`gr`](...), loses only its
    # link.
    text = re.sub(r'\[(`[^`]*`)\]\((?:\[\[[^\]]*\]\]|[^)]*)\)', r'\1', text)
    parts = re.split(r'(`[^`]*`)', text)
    text = ''.join(part if part.startswith('`') else plain(part) for part in parts)
    return text.strip()


def help_paragraph(text, indent='\t'):
    """Text wrapped to the help file's width under a tab, with no break inside a code span."""
    import textwrap
    text = re.sub(r'`[^`]*`', lambda m: m.group(0).replace(' ', '\x00'), text)
    lines = textwrap.wrap(text, HELP_WIDTH - 8, break_long_words=False, break_on_hyphens=False)
    return [indent + line.replace('\x00', ' ') for line in lines]


def help_tags(*tags):
    """A line of tags, right-aligned, as Vim's own help files set them."""
    line = ' '.join(f'*{tag}*' for tag in tags)
    return line.rjust(HELP_WIDTH)


def help_heading(title, tag):
    return ['=' * HELP_WIDTH, f'{title}{f"*{tag}*".rjust(HELP_WIDTH - len(title))}', '']


def key_page_text(titles, key):
    """A key's first line and its Remember it line, from its page under lsg/Keymap, or None with no page."""
    page = titles.get(key_page(key).lower())
    if page is None:
        return None
    lines = [re.sub(r'^\t+- ', '', line) for line in page.read_text(encoding='utf-8').splitlines()
             if re.match(r'^\t+- ', line)]
    first = next((line for line in lines if not line.startswith('**')), '')
    remember = next((line for line in lines if line.startswith('**Remember it:**')), None)
    return [help_markdown(first)] + ([help_markdown(remember)] if remember else [])


def how_to_commands():
    """Each row of the How-To's `:Lsg` table: the subcommands its first cell names, the cell, and the row's text."""
    rows = []
    for _, line in lines_outside_code_blocks(HELP_HOW_TO):
        cells = table_cells(line)
        if cells and len(cells) == 2 and cells[0].startswith('`:Lsg '):
            names = list(dict.fromkeys(span.split()[1] for _, span in code_spans(cells[0])))
            text = help_markdown(cells[1])
            rows.append((names, help_markdown(cells[0]).replace('`', ''), text if text.endswith('.') else text + '.'))
    return rows


def how_to_options():
    """The How-To's bullet for each option, `- `name`: text`, as {name: text}."""
    options = {}
    for _, line in lines_outside_code_blocks(HELP_HOW_TO):
        bullet = re.match(r'^\t+- `([a-z_]+)`: (.*)$', line)
        if bullet:
            text = help_markdown(bullet[2]).rstrip(';.') + '.'
            options[bullet[1]] = text[0].upper() + text[1:]
    return options


def render_help():
    """The text of `doc/lsg.txt`, and the errors that stop it: an entry of the plugin with no text in the docs
    graph."""
    plugin, errors = plugin_inventory(), []
    titles = {page_title(page, page_properties(page.read_text(encoding='utf-8'))).lower(): page
              for page in (DOCS / 'pages').glob('*.md')}
    out = [f'*lsg.txt*\tEdit a Logseq graph in Neovim with lsg', '', '=' * HELP_WIDTH,
           f'CONTENTS{"*lsg-contents*".rjust(HELP_WIDTH - 8)}', '']
    for number, (title, tag) in enumerate([('Introduction', 'lsg'), ('Commands', 'lsg-commands'),
                                           ('Keys', 'lsg-keys'), ('Options', 'lsg-options')], 1):
        out.append(f'  {number}. {title} '.ljust(28, '.') + f' |{tag}|')
    out += ['', *help_heading('1. INTRODUCTION', 'lsg'), HELP_INTRO, '']

    out += help_heading('2. COMMANDS', 'lsg-commands')
    out += [help_tags(':Lsg'), ':Lsg {subcommand} [arguments]',
            *help_paragraph('Runs a subcommand in the current buffer. `:Lsg <Tab>` lists the subcommands, and Tab '
                            'completes their arguments.'), '']
    rows = how_to_commands()
    described = {name for names, _, _ in rows for name in names}
    errors += [f'{HELP_HOW_TO}: the :Lsg table has no row for `:Lsg {name}`; add one, so `:help :Lsg-{name}` has '
               f'text' for name in plugin['commands'] if name not in described]
    for names, heading, text in rows:
        names = [name for name in names if name in plugin['commands']]
        if names:
            out += [help_tags(*(f':Lsg-{name}' for name in names)), heading, *help_paragraph(text), '']

    out += help_heading('3. KEYS', 'lsg-keys')
    out += help_paragraph('The plugin sets these keys in each buffer of a Logseq graph. Change a key, or turn it '
                          'off with `false`, by its name in |lsg-option-keys|, such as `journal_today`. Each key\'s '
                          'description starts with Logseq, so typing `logseq` in LazyVim\'s keymap picker, '
                          '`<leader>sk`, lists every key the plugin sets. Each key '
                          f'has a page under lsg/Keymap on the documentation site: {SITE}lsg/Keymap/', '') + ['']
    by_key = {}
    for name, lhs in plugin['keys'].items():
        if lhs:
            by_key.setdefault(book_key(lhs), []).append(name)
    for lhs in plugin['fold']:
        by_key.setdefault(lhs, [])
    for key in sorted(by_key, key=lambda k: (k.lower(), k)):
        text = key_page_text(titles, key)
        if text is None:
            errors.append(f'{DOCS}/pages: `{key}` has no key page, so `:help lsg-{key}` has no text; add '
                          f'[[{key_page(key)}]]')
            continue
        names = sorted(by_key[key])
        out += [help_tags(f'lsg-{key}', *(f'lsg-keys.{name}' for name in names)), key]
        for paragraph in text:
            out += help_paragraph(paragraph)
        setting = (f'Name in |lsg-option-keys|: {", ".join(f"`{name}`" for name in names)}.' if names
                   else 'Set when |lsg-option-fold| is on; it has no name in |lsg-option-keys|.')
        out += help_paragraph(setting) + ['']

    out += help_heading('4. OPTIONS', 'lsg-options')
    out += help_paragraph('Pass options to `require("lsg").setup()`, or in `opts` of the plugin\'s lazy.nvim spec. '
                          'Each option is on by default, except `cmd` and `pdf_reader`, and an option set to `false` stays off.', '') + ['']
    options = how_to_options()
    unset = sorted(name for name, lhs in plugin['keys'].items() if not lhs)
    options['keys'] = ('The keys set in a Logseq graph buffer, by name. A key set to `false` stays unset. '
                       '|lsg-keys| lists each key with its name.' +
                       (f' These names have no key until you set one: {", ".join(f"`{n}`" for n in unset)}.'
                        if unset else ''))
    for name in sorted(plugin['options']):
        if name not in options:
            errors.append(f'{HELP_HOW_TO}: the option list has no bullet for `{name}`; add one, so '
                          f'`:help lsg-option-{name}` has text')
            continue
        tags = [f'lsg-option-{name}'] + ([f'lsg-keys.{n}' for n in unset] if name == 'keys' else [])
        out += [help_tags(*tags), name, *help_paragraph(options[name]), '']
    out.append(' vim:tw=78:ts=8:noet:ft=help:norl:')
    return '\n'.join(out) + '\n', errors


def help_file_tags(text):
    return re.findall(r'(?:^|\s)\*([^*\s|]+)\*(?=\s|$)', text, re.M)


def check_help_file():
    """`doc/lsg.txt` is what `mise run nvim:help` writes, and each of its tags opens with `:help`."""
    import tempfile
    text, errors = render_help()
    if errors:
        return errors
    if not HELP.exists() or HELP.read_text(encoding='utf-8') != text:
        return [f'{HELP} is out of date with the plugin or the docs graph; run `mise run nvim:help` and commit it']
    with tempfile.TemporaryDirectory(prefix='lsg-help-check.') as folder:
        (Path(folder) / 'doc').mkdir()
        (Path(folder) / 'doc' / 'lsg.txt').write_text(text, encoding='utf-8')
        script = f"""
vim.opt.runtimepath:prepend({json.dumps(folder)})
local ok, problem = pcall(vim.cmd.helptags, {json.dumps(folder + '/doc')})
if not ok then
  io.stdout:write(problem .. "\\n")
  return
end
for _, tag in ipairs(vim.json.decode([==[{json.dumps(help_file_tags(text))}]==])) do
  local found = pcall(vim.cmd.help, tag) and vim.api.nvim_get_current_line():find("*" .. tag .. "*", 1, true)
  if not found then
    io.stdout:write(":help " .. tag .. " does not open its tag\\n")
  end
end
"""
        out = run_nvim(script)
    return [f'{HELP}: {line}' for line in out.splitlines() if line.strip()]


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
                          f'such as {SITE}lsg/Ref/Command-Line/')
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
parser.add_argument('--write-help', action='store_true', help=f'write {HELP} from the plugin and the docs graph')
parser.add_argument('--link-keys', action='store_true',
                    help='link each key the docs graph names in prose to its page under lsg/Keymap')
parser.add_argument('--remote', action='store_true', help='check README web links (requires network)')
args = parser.parse_args()
readme = Path('README.md')
if args.remote:
    failures = check_web_links(readme)
    if failures:
        raise SystemExit('\n'.join(failures))
    print('README web links, including its links to the documentation site, checked')
    raise SystemExit
if args.link_keys:
    for page in link_keys():
        print(f'linked keys in {page}')
    raise SystemExit
if args.write_help:
    help_text, help_errors = render_help()
    if help_errors:
        raise SystemExit('\n'.join(help_errors))
    HELP.parent.mkdir(exist_ok=True)
    HELP.write_text(help_text, encoding='utf-8')
    print(f'wrote {HELP}')
    raise SystemExit
documents = old_documents()
other_documents = sorted(OTHER_DOCS.rglob('*.md'))
errors = [*check_relative_links([readme, Path('CONTRIBUTING.md'), Path('THIRD_PARTY_NOTICES.md'), *documents,
                                *other_documents]),
          *check_site_links(readme), *check_hidden(documents), *check_kind_tags(), *check_example_pages(), *check_practice_copy_collapsed(),
          *check_recall_answers_collapsed(), *check_where_you_are(), *check_introduction(), *check_logseq_sources(), *check_page_names_linked(),
          *check_rejected_phrases(), *check_rewritten_sentences(), *check_drawing_width(), *check_keymap_coverage(), *check_key_pages(), *check_key_links(),
          *check_audit_rows(), *journal_entries.check_entries(), *check_journal_repeats(),
          *check_help_file()]
if errors:
    raise SystemExit('\n'.join(errors))
run_commands(readme)
print('README commands and site links, docs graph tags, :hidden entries and local documentation links passed')
