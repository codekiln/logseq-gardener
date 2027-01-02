#!/usr/bin/env -S uv run --quiet --script
#MISE description="Verify in Chromium that site plugins, a garden's own included, hear page changes and edit blocks in the live web view"
#USAGE flag "--binary <path>" help="lsg binary to run (default: a debug build of this checkout)"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Check the plugin host in the live web view, with `lsg lsp` and Chromium.

The script plays Neovim: it starts `lsg lsp`, opens a page, starts the live view and sends each
change as Neovim would. The garden turns on two first-party plugins, and the browser gets probe
modules in their place, turned on for every page: one written for API version 1, which only
listens for adoption, and one that listens for changes. The checks follow the scenarios of the
live-plugin-host capability: the version 1 plugin gets a new <main> and a new signal after each
change while the other keeps its signal, change events name changed, added and removed blocks
with signals that end with them, block names carry the id:: and the line, and host.edit lands,
refuses a stale name, follows an id:: to its new line, and settles as stale or timeout when
Neovim drops the edit or sends nothing. host.insert adds a block where Logseq's insertBlock
puts it and names it, and host.remove takes a block with its children. host.moveBlock moves a
block with its children to each place Logseq's moveBlock puts it. host.insertBatch adds a tree
of blocks with its properties where Logseq's insertBatchBlock puts it, as one edit. host.setBlockCollapsed
folds, opens and toggles a block, and leaves a block without children open. host.upsertBlockProperty,
host.getBlockProperty and host.removeBlockProperty set, read and remove one property where
Logseq writes it. Names of one page version stay usable after an edit of another block, typing
in another block or a child added under the block, and go stale when the block itself changed. A command a plugin adds
with host.registerSlashCommand joins the block editor's `/` menu, filtered by the typed text, and
picking it saves the block without the typed text, opens the editor again and runs the plugin with the block's name.
host.insertAtEditingCursor types at the caret from a key, a palette command or a `/` command, where the text
field's undo takes it back, and host.getEditingCursorPosition and host.getEditingBlockContent read the
caret and the unsaved text. An
item a plugin adds with host.registerBlockContextMenuItem follows Collapse all in the block menu,
stays out of the selection menu, and runs with the right-clicked block's name. An item a plugin
adds with host.registerPageMenuItem follows Make public in More, is absent while zoomed, and runs
with the page's name in lower case. host.showMsg shows a notice at the top right that closes as
Logseq's does, a key replaces it, host.closeMsg closes it, and its content is text. host.getPage and
host.getPageBlocksTree read another page with its unsaved text, and the open page's blocks with
names host.edit takes. host.currentPage, host.currentBlock and host.selectedBlocks name the page
shown or the zoomed block, the block being edited and the selected blocks. host.createPage answers with a page
that exists, writes the file Logseq writes for a new page with properties, and with redirect sends
the browser to the new page. host.text reads a block's unsaved text in the form
host.edit takes, so a read, a change to part of it and an edit back keep every other character.
A second garden lists a Clear-button plugin in :lsg/live-plugins, and clicking Clear
empties its block in the buffer; a settings plugin there reads, writes and hears its file in
~/.logseq/settings, and its settings form, opened from the palette, draws each kind of
schema item with its Markdown description cleaned, saves each change and follows the file. A third garden checks that a page first-party plugins serve,
with `maturity::` and a podcast recording, redraws before a save, and that each plugin gets its
adoption call again with the page's new metadata. Prints one JSON line of results.
"""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading

from playwright.sync_api import sync_playwright, expect

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'tests'))
from browser_waits import generous_expect, wait_until  # noqa: E402

generous_expect(expect)

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'parity'))
import common as parity  # noqa: E402

UUID = '6512a0f4-0000-4000-8000-000000000001'
TEXT = f'- first\n  id:: {UUID}\n- second\n\t- child\n- third\n'
CONFIG = '{:file/name-format :triple-lowbar :lsg/plugins [:page-maturity :sequence-header]}\n'

# Stands in for page-maturity: written for API version 1, it marks every block on adoption and
# keeps a persistent region.
VERSION_1 = '''export default { id: 'page-maturity', apiVersion: 1, setup(host) {
  const calls = window.__v1 = [];
  const region = host.persistentRegion('kept').element;
  region.dataset.probe = 'kept';
  window.__v1Region = region;
  window.__v1Remove = host.onPageAdopted(({ main, signal }) => {
    for (const item of main.querySelectorAll('li')) {
      const mark = document.createElement('span');
      mark.className = 'v1-mark';
      item.append(mark);
    }
    calls.push({ main, signal });
  });
} };
'''
# Stands in for sequence-header: listens for changes and keeps each event.
LISTENER = '''export default { id: 'sequence-header', apiVersion: 1, setup(host) {
  window.__host = host;
  window.__events = [];
  host.onPageAdopted(({ signal }) => { window.__adopted = (window.__adopted ?? []).concat([signal]); });
  host.onPageChanged((event) => { window.__events.push(event); });
} };
'''


class Neovim:
    """`lsg lsp` and the editor's side of the conversation: open buffers, changes, and edits
    applied as `mode` says."""

    def __init__(self, lsg, garden, home=None):
        env = {**os.environ, 'HOME': str(home)} if home else None
        self.process = subprocess.Popen([lsg, 'lsp', '--alone'], stdin=subprocess.PIPE,
                                        stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, env=env)
        self.next_id = 0
        self.answers = {}
        self.answered = threading.Condition()
        self.lock = threading.Lock()
        # The buffer's text, its version and the number of edits applied, set together, so a test
        # that sees the new text also sees the version and the count that go with it.
        self.state = ('', 0, 0)
        self.uri = ''
        # `apply`: apply the edit and send the change; `drop`: answer applied and send another
        # change; `silent`: answer applied and send nothing.
        self.mode = 'apply'
        # Every other request the server sent, such as `lsg/zoom`, as `(method, params)`.
        self.requests = []
        threading.Thread(target=self.listen, daemon=True).start()
        root = garden.as_uri()
        self.request('initialize', {
            'processId': os.getpid(), 'rootUri': root,
            'workspaceFolders': [{'uri': root, 'name': 'garden'}],
            'capabilities': {'workspace': {'didChangeWatchedFiles': {'dynamicRegistration': True},
                                           'applyEdit': True,
                                           'workspaceEdit': {'documentChanges': True}}},
        })
        self.notify('initialized', {})

    @property
    def text(self):
        return self.state[0]

    @property
    def version(self):
        return self.state[1]

    @property
    def edits(self):
        return self.state[2]

    def wait_edits(self, page, edits):
        """Wait until Neovim has applied `edits` edits in all and the live view shows the result."""
        wait_until(page, lambda: self.edits >= edits, f'{edits} edits from the live view')
        assert self.edits == edits, (self.edits, edits, self.text)
        self.wait_drawn(page)

    def wait_drawn(self, page):
        """Wait until the live view shows the buffer's newest version. A check of the page that
        passes before the redraw, such as the number of blocks, can't tell the old page from
        the new one, and a key pressed before the redraw acts on the old page."""
        page.wait_for_function('(version) => window.logseqGardenerLive?.version >= version',
                               arg=self.version)

    def send(self, message):
        body = json.dumps(message).encode()
        with self.lock:
            self.process.stdin.write(b'Content-Length: %d\r\n\r\n' % len(body) + body)
            self.process.stdin.flush()

    def notify(self, method, params):
        self.send({'jsonrpc': '2.0', 'method': method, 'params': params})

    def request(self, method, params):
        self.next_id += 1
        mine = self.next_id
        self.send({'jsonrpc': '2.0', 'id': mine, 'method': method, 'params': params})
        with self.answered:
            self.answered.wait_for(lambda: mine in self.answers, timeout=30)
            return self.answers.pop(mine)

    def listen(self):
        while True:
            length = 0
            while True:
                line = self.process.stdout.readline()
                if not line:
                    return
                if line == b'\r\n':
                    break
                if line.lower().startswith(b'content-length:'):
                    length = int(line.split(b':')[1])
            message = json.loads(self.process.stdout.read(length))
            if 'method' in message and 'id' in message:
                self.server_request(message)
            elif 'id' in message:
                with self.answered:
                    self.answers[message['id']] = message
                    self.answered.notify_all()

    def server_request(self, message):
        if message['method'] != 'workspace/applyEdit':
            self.requests.append((message['method'], message.get('params')))
            self.send({'jsonrpc': '2.0', 'id': message['id'], 'result': None})
            return
        self.send({'jsonrpc': '2.0', 'id': message['id'], 'result': {'applied': True}})
        edit = message['params']['edit']['documentChanges'][0]['edits'][0]
        if self.mode == 'apply':
            self.change(edit['range'], edit['newText'], edit=True)
        elif self.mode == 'drop':
            self.change(None, self.text.replace('- added too', '- added too, typed meanwhile'), edit=True)
        else:
            text, version, edits = self.state
            self.state = (text, version, edits + 1)

    def open(self, uri, text):
        self.uri, self.state = uri, (text, 1, self.edits)
        self.notify('textDocument/didOpen', {'textDocument': {
            'uri': uri, 'languageId': 'markdown', 'version': 1, 'text': text}})

    def change(self, range_, text, edit=False):
        """Change the buffer as Neovim would: `range_` and its new text, or the whole text.
        `edit` counts the change as an edit the server asked for."""
        if range_ is None:
            new = text
            changes = [{'text': text}]
        else:
            lines = self.text.split('\n')
            offset = lambda position: sum(len(line) + 1 for line in lines[:position['line']]) + position['character']
            new = self.text[:offset(range_['start'])] + text + self.text[offset(range_['end']):]
            changes = [{'range': range_, 'text': text}]
            # Neovim applies an edit after the buffer's last line by adding an empty line,
            # writing the edit over the newline before it, and removing the extra line again.
            after_last = range_['start'] == range_['end'] == {'line': len(lines) - 1, 'character': 0}
            if after_last and lines[-1] == '' and len(lines) > 1 and text.endswith('\n'):
                end = {'line': len(lines) - 2, 'character': len(lines[-2])}
                extra = len(lines) - 1 + text.count('\n')
                changes = [{'range': {'start': end, 'end': {'line': len(lines) - 1, 'character': 0}},
                            'text': '\n' + text + '\n'},
                           {'range': {'start': {'line': extra, 'character': 0},
                                      'end': {'line': extra + 1, 'character': 0}}, 'text': ''}]
        _, version, edits = self.state
        self.state = (new, version + 1, edits + edit)
        self.notify('textDocument/didChange', {'textDocument': {'uri': self.uri, 'version': version + 1},
                                                'contentChanges': changes})

    def save(self, path):
        """Write the buffer to `path` and tell the server, as `:w` in Neovim does."""
        path.write_text(self.text)
        self.notify('textDocument/didSave', {'textDocument': {'uri': self.uri}, 'text': self.text})
        self.notify('workspace/didChangeWatchedFiles', {'changes': [{'uri': self.uri, 'type': 2}]})

    def stop(self):
        self.request('shutdown', None)
        self.notify('exit', None)
        self.process.wait(timeout=10)


# An episode page with no recording yet, so podcast-episode does not serve it until one is typed.
EPISODE = ('maturity:: budding\nlogseq-entity:: [[Logseq/Entity/Podcast/Episode]]\n\n'
           '- # Pilot\n\t- ### 00:01 Intro\n\t- notes\n')
# Stands in for page-maturity and podcast-episode: each keeps the metadata of every adoption.
ADOPTIONS = '''export default { id: '%s', apiVersion: 1, setup(host) {
  const calls = window['__%s'] = [];
  host.onPageAdopted(({ metadata }) => { calls.push(metadata); });
} };
'''


def first_party_redraw(lsg, results):
    """Type on a page that page-maturity and podcast-episode serve, and check it redraws."""
    with tempfile.TemporaryDirectory(prefix='lsg-live-first-party-') as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text(
            '{:file/name-format :triple-lowbar :lsg/plugins [:page-maturity :podcast-episode]}\n')
        (garden / 'pages' / 'Episode.md').write_text(EPISODE)
        uri = (garden / 'pages' / 'Episode.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, EPISODE)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch()
                page = browser.new_page()
                errors = []
                page.on('pageerror', lambda error: errors.append(str(error)))
                def probe(body):
                    return lambda route: route.fulfill(body=body, content_type='text/javascript')
                for plugin, name in [('page-maturity', 'maturity'), ('podcast-episode', 'episode')]:
                    page.route(f'**/plugins/{plugin}/{plugin}.mjs', probe(ADOPTIONS % (plugin, name)))
                page.goto(answer['result']['url'], wait_until='load')
                page.wait_for_function('window.__maturity?.length === 1')
                assert page.evaluate('window.__episode') is None, 'no episode plugin before a recording'

                # Typing in a block redraws the page before a save, and the plugin is called again.
                neovim.change(None, neovim.text.replace('- notes', '- notes, typed'))
                page.wait_for_function('() => document.querySelector("main").textContent.includes("notes, typed")')
                page.wait_for_function('window.__maturity.length === 2')
                typed = page.evaluate('''() => ({ stage: window.__maturity[1].stage,
                  notice: document.querySelector('.lsg-live-notice')?.textContent ?? '' })''')
                assert typed['stage'] == 'budding', typed
                assert 'save' not in typed['notice'], typed
                assert (garden / 'pages' / 'Episode.md').read_text() == EPISODE, 'the file stays unsaved'
                results['first_party_page_redraws'] = True

                # A typed recording starts the episode plugin on the page, before a save.
                neovim.change(None, neovim.text.replace('\t- ### 00:01', '\t- ![recording](https://example.com/pilot.mp3)\n\t- ### 00:01'))
                page.wait_for_function('window.__episode?.at(-1).chapters.length === 1')
                results['plugin_starts_serving'] = True

                # A new chapter reaches the plugin's metadata in its next adoption.
                neovim.change(None, neovim.text.replace('\t- notes', '\t- ### 02:00 Main\n\t- notes'))
                page.wait_for_function('window.__episode.at(-1).chapters.length === 2')
                results['new_metadata_reaches_plugins'] = True
                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()


def wait_events(page, count):
    page.wait_for_function('(count) => window.__events.length >= count', arg=count)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, help='lsg binary to run (default: a debug build of this checkout)')
    args = parser.parse_args()
    lsg = args.binary or parity.debug_lsg()
    parity.install_chromium()
    results = {}
    with tempfile.TemporaryDirectory(prefix='lsg-live-plugins-') as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text(CONFIG)
        (garden / 'pages' / 'Fruit.md').write_text(TEXT)
        uri = (garden / 'pages' / 'Fruit.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, TEXT)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        url = answer['result']['url']
        try:
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch()
                page = browser.new_page()
                errors, live_requests, reads = [], [], []
                page.on('pageerror', lambda error: errors.append(str(error)))
                page.on('request', lambda request: '/_lsg/live/block' in request.url and reads.append(request.url))
                page.on('request', lambda request: '/_lsg/live/host.mjs' in request.url and live_requests.append(request.url))

                # Turn both plugins on for every page, and serve the probes as their modules.
                def host_module(route):
                    body = route.fetch().text().replace('"on-demand"', '"after-load"')
                    route.fulfill(body=body, content_type='text/javascript')
                page.route('**/lsg-host-*.mjs', host_module)
                page.route('**/plugins/page-maturity/page-maturity.mjs',
                           lambda route: route.fulfill(body=VERSION_1, content_type='text/javascript'))
                page.route('**/plugins/sequence-header/sequence-header.mjs',
                           lambda route: route.fulfill(body=LISTENER, content_type='text/javascript'))
                page.goto(url, wait_until='load')
                page.wait_for_function('window.__v1?.length === 1 && window.__host')
                assert page.evaluate("typeof window.__host.edit") == 'function'
                assert page.evaluate("typeof window.__host.text") == 'function'
                assert len(live_requests) == 1, live_requests
                results['live_module_once'] = True

                # Block names carry the id:: and the line in the page version.
                names = page.evaluate(f'''() => {{
                  const host = window.__host;
                  const items = [...document.querySelectorAll('main li[data-lsg-line]')];
                  return {{
                    first: host.block(document.getElementById('block-{UUID}')),
                    second: host.block(items[1].firstElementChild),
                    title: host.block(document.querySelector('main h1')),
                  }};
                }}''')
                assert names['first'] == {'uuid': UUID, 'line': 1, 'version': 1}, names
                assert names['second'] == {'uuid': None, 'line': 3, 'version': 1}, names
                assert names['title'] is None, names
                results['block_names'] = True

                # A version 1 plugin gets a new <main> and signal after a change; the other
                # plugin keeps its adoption signal and hears every block as changed.
                neovim.change(None, TEXT.replace('- second', '- second, changed'))
                wait_events(page, 1)
                page.wait_for_function('window.__v1.length === 2')
                state = page.evaluate('''() => ({
                  aborted: window.__v1[0].signal.aborted,
                  fresh: !window.__v1[1].signal.aborted,
                  newMain: window.__v1[0].main !== window.__v1[1].main && window.__v1[1].main === document.querySelector('main'),
                  marks: [...document.querySelectorAll('main li')].map((item) => item.querySelectorAll(':scope > .v1-mark').length),
                  listenerKept: window.__adopted.length === 1 && !window.__adopted[0].aborted,
                  changes: window.__events[0].blocks.map((entry) => entry.change),
                  version: window.__events[0].version,
                  region: window.__v1Region.isConnected && document.querySelector('[data-probe=kept]') === window.__v1Region,
                  notice: Boolean(document.querySelector('[data-lsg-host-notice]')),
                })''')
                assert state['aborted'] and state['fresh'] and state['newMain'], state
                assert state['marks'] and all(count == 1 for count in state['marks']), state
                assert state['listenerKept'] and state['region'] and not state['notice'], state
                assert state['changes'] and set(state['changes']) == {'changed'}, state
                assert state['version'] == 2, state
                results['version_1_plugin_redraws'] = True

                # Without the version 1 plugin's listener, only the changed block changes.
                page.evaluate('window.__v1Remove()')
                neovim.change(None, neovim.text.replace('- third', '- third, changed'))
                wait_events(page, 2)
                event = page.evaluate('''() => {
                  const event = window.__events[1];
                  window.__held = event.blocks[0].signal;
                  window.__heldElement = event.blocks[0].element;
                  return { blocks: event.blocks.map((entry) => ({ change: entry.change, block: entry.block,
                    text: entry.element?.textContent.trim(), aborted: entry.signal.aborted })), version: event.version };
                }''')
                assert event['version'] == 3, event
                assert event['blocks'] == [{'change': 'changed', 'block': {'uuid': None, 'line': 5, 'version': 3},
                                            'text': 'third, changed', 'aborted': False}], event
                assert page.evaluate('window.__v1.length') == 2
                results['one_block_changes'] = True

                # A change to another block leaves the held signal; a change to the same block ends it.
                neovim.change(None, neovim.text.replace('- first', '- first, changed'))
                wait_events(page, 3)
                assert page.evaluate('window.__held.aborted') is False
                neovim.change(None, neovim.text.replace('- third, changed', '- third, again'))
                wait_events(page, 4)
                again = page.evaluate('''() => ({ held: window.__held.aborted,
                  fresh: !window.__events[3].blocks[0].signal.aborted,
                  replaced: !window.__heldElement.isConnected })''')
                assert again == {'held': True, 'fresh': True, 'replaced': True}, again
                results['block_signals'] = True

                # A removed block: element null and its signal aborted.
                neovim.change(None, neovim.text.replace('- third, again\n', ''))
                wait_events(page, 5)
                removed = page.evaluate('''() => window.__events[4].blocks.map((entry) => ({ change: entry.change,
                  element: entry.element, aborted: entry.signal.aborted, line: entry.block.line, version: entry.block.version }))''')
                assert removed == [{'change': 'removed', 'element': None, 'aborted': True, 'line': 5, 'version': 5}], removed
                results['removed_block'] = True

                # An edit lands in the unsaved buffer, and the page redraws.
                edit = '''async ([text, content]) => {
                  const item = [...document.querySelectorAll('main li[data-lsg-line]')].find((li) => li.textContent.trim().startsWith(text));
                  return window.__host.edit({ block: window.__host.block(item), content });
                }'''
                result = page.evaluate(edit, ['second', 'second, from a plugin'])
                assert result == {'landed': True, 'block': {'uuid': None, 'line': 3, 'version': 7}}, result
                assert '- second, from a plugin\n\t- child\n' in neovim.text, neovim.text
                assert (garden / 'pages' / 'Fruit.md').read_text() == TEXT, 'the file stays unsaved'
                page.wait_for_function('''() => [...document.querySelectorAll('main li[data-lsg-line]')]
                  .some((li) => li.textContent.trim().startsWith('second, from a plugin'))''')
                results['edit_lands'] = True

                # A name from an older version is stale, and Neovim is not asked.
                asked = neovim.edits
                stale = page.evaluate("() => window.__host.edit({ block: { uuid: null, line: 3, version: 1 }, content: 'x' })")
                assert stale == {'landed': False, 'reason': 'stale'}, stale
                assert neovim.edits == asked
                results['stale_name'] = True

                # A block with an id:: moved down two lines still takes the edit.
                old_name = page.evaluate(f"() => window.__host.block(document.getElementById('block-{UUID}'))")
                neovim.change(None, '- added\n- added too\n' + neovim.text)
                page.wait_for_function('(version) => window.__events.at(-1).version > version', arg=old_name['version'])
                moved = page.evaluate('(name) => window.__host.edit({ block: name, content: `first, moved\\nid:: %s` })' % UUID, old_name)
                assert moved['landed'] is True and moved['block']['line'] == 3 and moved['block']['uuid'] == UUID, moved
                assert f'- first, moved\n  id:: {UUID}\n' in neovim.text, neovim.text
                results['id_block_moved'] = True

                # Neovim answers applied and drops the edit: stale. It sends nothing: timeout.
                page.wait_for_function('(version) => window.__events.at(-1).version >= version', arg=moved['block']['version'])
                neovim.mode = 'drop'
                dropped = page.evaluate(edit, ['second', 'second, dropped'])
                assert dropped == {'landed': False, 'reason': 'stale'}, dropped
                page.wait_for_function('() => window.__events.at(-1).blocks.some((entry) => entry.element?.textContent.includes("typed meanwhile"))')
                neovim.mode = 'silent'
                timed_out = page.evaluate(edit, ['second', 'second, never sent back'])
                assert timed_out == {'landed': False, 'reason': 'timeout'}, timed_out
                results['dropped_and_timeout'] = True

                # A plugin reads a block's unsaved text, changes part of it and writes it back,
                # and the rest of the block's markup stays as it was. The new block names pages,
                # such as TODO, which the view shows only after a save; the next change is unsaved.
                neovim.mode = 'apply'
                neovim.change(None, neovim.text + f'- TODO Call [[Fruit]] about (({UUID}))\n  priority:: high\n')
                neovim.save(garden / 'pages' / 'Fruit.md')
                page.wait_for_function('() => [...document.querySelectorAll("main li[data-lsg-line]")].some((li) => li.textContent.includes("Call"))')
                neovim.change(None, neovim.text.replace('Call [[Fruit]] about', 'Call [[Fruit]] today about'))
                page.wait_for_function('() => [...document.querySelectorAll("main li[data-lsg-line]")].some((li) => li.textContent.includes("today"))')
                task = f'TODO Call [[Fruit]] today about (({UUID}))\npriority:: high'
                read = page.evaluate('''async () => {
                  const item = [...document.querySelectorAll('main li[data-lsg-line]')].find((li) => li.textContent.includes('Call'));
                  return window.__host.text(window.__host.block(item));
                }''')
                assert read['found'] is True and read['content'] == task, read
                assert 'today' not in (garden / 'pages' / 'Fruit.md').read_text(), 'the text came from the unsaved buffer'
                results['text_unsaved'] = True
                before = neovim.text
                written = page.evaluate('''async (read) => window.__host.edit({ block: read.block,
                  content: read.content.replace(/^TODO /, 'DONE ') })''', read)
                assert written['landed'] is True, written
                assert neovim.text == before.replace('- TODO Call', '- DONE Call'), neovim.text
                results['read_then_edit'] = True

                # Typing between the read and the edit makes the edit stale, also for a block
                # with an id::, and the typing stays.
                page.wait_for_function('(version) => window.__events.at(-1).version >= version', arg=written['block']['version'])
                read = page.evaluate(f"() => window.__host.text(window.__host.block(document.getElementById('block-{UUID}')))")
                assert read['found'] is True and read['block']['uuid'] is None, read
                neovim.change(None, neovim.text.replace('- first, moved', '- first, moved, typed'))
                page.wait_for_function('(version) => window.__events.at(-1).version > version', arg=read['block']['version'])
                asked = neovim.edits
                late = page.evaluate("(read) => window.__host.edit({ block: read.block, content: read.content + ' from a plugin' })", read)
                assert late == {'landed': False, 'reason': 'stale'}, late
                assert neovim.edits == asked and '- first, moved, typed\n' in neovim.text, neovim.text
                results['text_then_typing_stale'] = True

                # An older name without an id:: is stale once Neovim replaced the whole text.
                stale_read = page.evaluate("() => window.__host.text({ uuid: null, line: 3, version: 1 })")
                assert stale_read == {'found': False, 'reason': 'stale'}, stale_read
                results['text_stale_name'] = True

                # A block with an id:: that moved is read at its new line.
                page.wait_for_function('(version) => window.__events.at(-1).version >= version', arg=written['block']['version'])
                old_name = page.evaluate(f"() => window.__host.block(document.getElementById('block-{UUID}'))")
                neovim.change(None, '- added first\n' + neovim.text)
                page.wait_for_function('(version) => window.__events.at(-1).version > version', arg=old_name['version'])
                moved_read = page.evaluate('(name) => window.__host.text(name)', old_name)
                current = page.evaluate('window.__events.at(-1).version')
                assert moved_read == {'found': True, 'content': f'first, moved, typed\nid:: {UUID}',
                                      'block': {'uuid': None, 'line': old_name['line'] + 1, 'version': current}}, moved_read
                results['text_id_block_moved'] = True

                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()
    check_garden_plugin(lsg, results)
    insert_and_remove(lsg, results)
    move_block(lsg, results)
    insert_batch(lsg, results)
    fold_block(lsg, results)
    ui_items(lsg, results)
    block_properties(lsg, results)
    slash_command(lsg, results)
    editing_calls(lsg, results)
    block_menu_item(lsg, results)
    page_menu_item(lsg, results)
    messages(lsg, results)
    other_pages(lsg, results)
    create_pages(lsg, results)
    first_party_redraw(lsg, results)
    print(json.dumps(results))


# A garden plugin that hands its host to the page, so the test can call the settings calls.
SETTINGS_PROBE = """export default { id: 'settings-probe', apiVersion: 1, setup(host) {
  window.__settingsAtSetup = host.settings;
  window.__settingsHost = host;
  window.__settingsHeard = [];
  host.onSettingsChanged((now) => window.__settingsHeard.push(now));
} };
"""

# Plugins that call host.provideStyle. The first shows finished tasks without a line through
# and sets a rule with the same selector as the garden's custom.css, which should win the tie.
# The second uses the same key, and the third provides a style and then throws.
STYLE_PROBES = {
    'style-probe': """export default { id: 'style-probe', apiVersion: 1, setup(host) {
  window.__styleHost = host;
  host.provideStyle('.done { text-decoration: none; }')
    .provideStyle({ key: 'title', style: 'main h1 { color: rgb(255, 0, 0); }' });
} };
""",
    'style-two': """export default { id: 'style-two', apiVersion: 1, setup(host) {
  host.provideStyle({ key: 'title', style: 'main p { margin-top: 0; }' });
} };
""",
    'style-broken': """export default { id: 'style-broken', apiVersion: 1, setup(host) {
  host.provideStyle('main { outline: 1px solid red; }');
  window.__styleBrokenRan = true;
  throw new Error('fixture setup failure');
} };
""",
}
# Each stylesheet link and provided style in the head, in order: a link as its file name, a
# style as `<plugin>:<key>:<css>`.
STYLE_HEAD = """() => [...document.head.querySelectorAll('link[rel=stylesheet], style[data-lsg-plugin-style]')]
  .map((node) => node.tagName === 'LINK' ? node.getAttribute('href').split('?')[0].split('/').pop()
    : `${node.dataset.lsgPluginStyle}:${node.dataset.lsgStyleKey ?? ''}:${node.textContent}`)"""

# Garden plugins that add buttons with host.registerUIItem. The first listens only for
# adoption, so each change from Neovim redraws the whole <main>; the second uses the same key;
# the third registers an item and then throws.
UI_PROBES = {
    'ui-probe': """export default { id: 'ui-probe', apiVersion: 1, setup(host) {
  window.__uiHost = host;
  window.__uiHeard = [];
  host.onPageAdopted(() => {});
  host.provideModel({ openReview: (event) => window.__uiHeard.push(event) });
  host.registerUIItem('toolbar', { key: 'zeta', template: '<a href="https://example.com/followed" data-on-click="openReview" data-prevent-default="true">Zeta</a>' });
  window.__uiRemove = host.registerUIItem('toolbar', { key: 'review', template: '<button data-on-click="openReview" data-kind="first">Review</button>' });
  host.registerUIItem('pagebar', { key: 'count', template: '<button data-on-click="missing">Count</button><button data-on-click="broken">Broken</button><script>window.__uiScript = true;</script><img src="x" onerror="window.__uiHandler = true">' });
  host.provideModel({ broken: () => { throw new Error('fixture click failure'); } });
} };
""",
    'ui-two': """export default { id: 'ui-two', apiVersion: 1, setup(host) {
  host.registerUIItem('toolbar', { key: 'alpha', template: '<button>Alpha</button>' });
  host.registerUIItem('toolbar', { key: 'review', template: '<span>Two review</span>' });
} };
""",
    'ui-broken': """export default { id: 'ui-broken', apiVersion: 1, setup(host) {
  host.registerUIItem('toolbar', { key: 'half', template: '<span>Half done</span>' });
  window.__uiBrokenRan = true;
  throw new Error('fixture setup failure');
} };
""",
}
# The toolbar items' ids in the header's order, and what sits right after them.
UI_TOOLBAR = """() => {
  const box = document.querySelector('.lsg-header > .lsg-live-ui-items[data-type=toolbar]');
  return { ids: [...box?.children ?? []].map((item) => item.id), next: box?.nextElementSibling?.className ?? null };
}"""


def ui_items(lsg, results):
    """Garden plugins put buttons in the header and beside the page title with
    host.registerUIItem, and a click runs the plugin's model function from host.provideModel."""
    text = '- first\n- second\n\t- child\n- third\n'
    with tempfile.TemporaryDirectory(prefix='lsg-live-ui-items-') as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        for plugin_id, module in UI_PROBES.items():
            (garden / 'plugins' / plugin_id).mkdir(parents=True)
            (garden / 'plugins' / plugin_id / 'probe.mjs').write_text(module)
            (garden / 'plugins' / plugin_id / 'lsg-plugin.json').write_text(json.dumps(
                {'id': plugin_id, 'apiVersion': 1, 'version': '1.0.0', 'module': 'probe.mjs', 'activation': 'after-load'}))
        listed = ' '.join(f'"plugins/{plugin_id}/lsg-plugin.json"' for plugin_id in UI_PROBES)
        (garden / 'logseq' / 'config.edn').write_text('{:file/name-format :triple-lowbar :lsg/live-plugins [' + listed + ']}\n')
        (garden / 'pages' / 'Fruit.md').write_text(text)
        uri = (garden / 'pages' / 'Fruit.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, text)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch()
                page = browser.new_page()
                errors, warnings = [], []
                page.on('pageerror', lambda error: errors.append(str(error)))
                page.on('console', lambda message: message.type == 'warning' and warnings.append(message.text))
                page.goto(answer['result']['url'], wait_until='load')
                page.wait_for_function('() => window.__uiHost && window.__uiBrokenRan')
                page.wait_for_function("() => document.querySelectorAll('.lsg-header [data-lsg-ui-item]').length === 4")

                # Toolbar items sit just before More, in key order, one per plugin and key, in
                # Logseq's wrappers; the failed setup left none.
                toolbar = page.evaluate(UI_TOOLBAR)
                assert toolbar == {'ids': ['injected-ui-item-alpha-ui-two', 'injected-ui-item-review-ui-probe',
                                           'injected-ui-item-review-ui-two', 'injected-ui-item-zeta-ui-probe'],
                                   'next': 'lsg-more'}, toolbar
                assert page.evaluate("() => document.querySelector('#ui-probe--review').dataset.injectedUi") == 'ui-probe--review'
                assert any('fixture setup failure' in warning for warning in warnings), warnings
                results['ui_item_toolbar'] = True

                # The pagebar item stands just before the title, outside it, and shows at its
                # right; the template lost its script and handler.
                bar = page.evaluate("""() => {
                  const box = document.querySelector('main > .lsg-live-ui-items[data-type=pagebar]');
                  const title = document.querySelector('main > h1');
                  return { before: box?.nextElementSibling === title, float: box && getComputedStyle(box).float,
                    right: box && box.getBoundingClientRect().left > title.getBoundingClientRect().left,
                    script: box.querySelectorAll('script').length, handler: box.querySelector('img').hasAttribute('onerror') };
                }""")
                assert bar == {'before': True, 'float': 'right', 'right': True, 'script': 0, 'handler': False}, bar
                assert page.evaluate('() => [window.__uiScript, window.__uiHandler]') == [None, None]
                # A right-click on the button opens no page menu: the title's handler, which
                # cancels the browser's menu as it opens its own, leaves the event alone.
                opened = page.evaluate('''() => {
                  const event = new MouseEvent('contextmenu', { bubbles: true, cancelable: true, button: 2 });
                  document.querySelector('#ui-probe--count button').dispatchEvent(event);
                  return event.defaultPrevented;
                }''')
                assert opened is False, opened
                results['ui_item_pagebar'] = True

                # A click calls the model with Logseq's event, and data-prevent-default keeps
                # the link from being followed.
                page.locator('#ui-probe--review button').click()
                # A synthetic click on a link follows it unless its default is prevented.
                prevented = page.evaluate('''() => {
                  const event = new MouseEvent('click', { bubbles: true, cancelable: true });
                  document.querySelector('#ui-probe--zeta a').dispatchEvent(event);
                  return event.defaultPrevented;
                }''')
                assert prevented is True, prevented
                page.wait_for_function('() => window.__uiHeard.length === 2')
                heard = page.evaluate('() => window.__uiHeard')
                assert heard[0] == {'type': 'click', 'value': '', 'id': '', 'className': '',
                                    'dataset': {'onClick': 'openReview', 'kind': 'first'}}, heard
                assert heard[1]['dataset'] == {'onClick': 'openReview', 'preventDefault': 'true'} and heard[1]['value'] is None, heard
                assert 'example.com' not in page.url, page.url
                # A missing function and one that throws are logged, and other buttons work.
                page.locator('#ui-probe--count button', has_text='Count').click()
                page.locator('#ui-probe--count button', has_text='Broken').click()
                page.locator('#ui-probe--review button').click()
                page.wait_for_function('() => window.__uiHeard.length === 3')
                assert any('no function "missing"' in warning for warning in warnings), warnings
                assert any('fixture click failure' in warning for warning in warnings), warnings
                results['ui_item_click'] = True

                # The same key replaces, an empty template removes, and so does the remover.
                page.evaluate("""() => window.__uiHost.registerUIItem('toolbar', { key: 'zeta', template: '<b>Zeta 2</b>' })""")
                assert page.locator('[id="injected-ui-item-zeta-ui-probe"]').inner_text() == 'Zeta 2'
                page.evaluate("""() => window.__uiHost.registerUIItem('toolbar', { key: 'zeta', template: '' })""")
                page.evaluate('() => window.__uiRemove()')
                assert page.evaluate(UI_TOOLBAR)['ids'] == ['injected-ui-item-alpha-ui-two', 'injected-ui-item-review-ui-two']
                results['ui_item_replace_remove'] = True

                # A change from Neovim redraws the whole <main>, since ui-probe only listens
                # for adoption; both kinds of items still show, once each.
                page.locator('#ui-two--alpha button').focus()
                neovim.change(None, neovim.text.replace('- third', '- third, changed'))
                page.wait_for_function("() => document.querySelector('main').textContent.includes('third, changed')")
                # A focused toolbar button keeps the focus.
                assert page.evaluate("() => document.activeElement?.textContent") == 'Alpha'
                kept = page.evaluate("""() => ({ bars: document.querySelectorAll('.lsg-live-ui-items[data-type=pagebar]').length,
                  before: document.querySelector('main > .lsg-live-ui-items[data-type=pagebar]')?.nextElementSibling?.tagName,
                  count: document.querySelectorAll('[id="ui-probe--count"]').length })""")
                assert kept == {'bars': 1, 'before': 'H1', 'count': 1}, kept
                assert page.evaluate(UI_TOOLBAR)['ids'] == ['injected-ui-item-alpha-ui-two', 'injected-ui-item-review-ui-two']
                results['ui_item_after_change'] = True

                # Zoomed into a block, the pagebar items hide and the toolbar items still show.
                page.evaluate("() => { location.hash = '#live-zoom/2'; }")
                page.wait_for_function("() => document.querySelector('main').hasAttribute('data-lsg-live-zoom')")
                expect(page.locator('#ui-probe--count')).to_be_hidden()
                expect(page.locator('#ui-two--alpha')).to_be_visible()
                results['ui_item_zoomed'] = True
                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()


def check_garden_plugin(lsg, results):
    """A garden's own Clear-button plugin, listed in :lsg/live-plugins, empties a block in
    the buffer. A second garden plugin reads its settings from ~/.logseq/settings before
    setup, writes them and hears a change another program makes. Three more provide styles: each
    goes just before the garden's custom.css, which wins a tie, a key names a style within one
    plugin, a failed setup leaves no style, and the styles stay after a change from Neovim."""
    fixture = Path(__file__).resolve().parents[3] / 'tests' / 'fixtures' / 'plugins' / 'scratch-clear'
    text = '- first\n- Scratch: buy pears\n- third\n- DONE Water the plants\n'
    with tempfile.TemporaryDirectory(prefix='lsg-live-garden-plugins-') as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'plugins' / 'scratch-clear').mkdir(parents=True)
        for name in ('lsg-plugin.json', 'scratch-clear.mjs'):
            (garden / 'plugins' / 'scratch-clear' / name).write_text((fixture / name).read_text())
        (garden / 'plugins' / 'settings-probe').mkdir(parents=True)
        (garden / 'plugins' / 'settings-probe' / 'probe.mjs').write_text(SETTINGS_PROBE)
        (garden / 'plugins' / 'settings-probe' / 'lsg-plugin.json').write_text(json.dumps(
            {'id': 'settings-probe', 'apiVersion': 1, 'version': '1.0.0', 'module': 'probe.mjs', 'activation': 'after-load'}))
        for plugin_id, module in STYLE_PROBES.items():
            (garden / 'plugins' / plugin_id).mkdir(parents=True)
            (garden / 'plugins' / plugin_id / 'probe.mjs').write_text(module)
            (garden / 'plugins' / plugin_id / 'lsg-plugin.json').write_text(json.dumps(
                {'id': plugin_id, 'apiVersion': 1, 'version': '1.0.0', 'module': 'probe.mjs', 'activation': 'after-load'}))
        (garden / 'logseq' / 'custom.css').write_text('main h1 { color: rgb(0, 128, 0); }\n')
        (garden / 'logseq' / 'config.edn').write_text(
            '{:file/name-format :triple-lowbar :lsg/live-plugins ["plugins/scratch-clear/lsg-plugin.json"'
            ' "plugins/settings-probe/lsg-plugin.json" "plugins/style-probe/lsg-plugin.json"'
            ' "plugins/style-two/lsg-plugin.json" "plugins/style-broken/lsg-plugin.json"]}\n')
        (garden / 'pages' / 'Notes.md').write_text(text)
        home = garden / 'home'
        settings_file = home / '.logseq' / 'settings' / 'settings-probe.json'
        settings_file.parent.mkdir(parents=True)
        settings_file.write_text('{"tag": "board"}')
        uri = (garden / 'pages' / 'Notes.md').as_uri()
        neovim = Neovim(lsg, garden, home)
        neovim.open(uri, text)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch()
                page = browser.new_page()
                errors = []
                page.on('pageerror', lambda error: errors.append(str(error)))
                page.goto(answer['result']['url'], wait_until='load')
                button = page.locator('main li[data-lsg-line] button', has_text='Clear')
                expect(button).to_have_count(1)
                button.click()
                page.wait_for_function("""() => [...document.querySelectorAll('main li[data-lsg-line]')]
                  .some((li) => li.textContent.trim() === 'Scratch:Clear')""")
                assert neovim.text == '- first\n- Scratch:\n- third\n- DONE Water the plants\n', neovim.text
                assert (garden / 'pages' / 'Notes.md').read_text() == text, 'the file stays unsaved'
                expect(button).to_have_count(1)
                assert not errors, errors
                results['garden_plugin_clears_block'] = True

                # The provided styles sit after lsg-site.css and just before custom.css, after
                # the change the Clear button made; the failed setup left none, and both plugins
                # keep their style with the key `title`.
                page.wait_for_function('() => window.__styleHost && window.__styleBrokenRan')
                page.wait_for_function("() => document.querySelectorAll('style[data-lsg-plugin-style]').length === 3")
                order = page.evaluate(STYLE_HEAD)
                provided = order[order.index('lsg-site.css') + 1:order.index('custom.css')]
                assert sorted(provided) == sorted([
                    'style-probe::.done { text-decoration: none; }',
                    'style-probe:title:main h1 { color: rgb(255, 0, 0); }',
                    'style-two:title:main p { margin-top: 0; }',
                ]), order
                # The finished task shows without a line through, and custom.css wins the tie.
                shown = page.evaluate("""() => ({
                  done: getComputedStyle(document.querySelector('main .done')).textDecorationLine,
                  color: getComputedStyle(document.querySelector('main h1')).color })""")
                assert shown == {'done': 'none', 'color': 'rgb(0, 128, 0)'}, shown
                # A keyed call replaces its style in place, an empty style adds nothing, the
                # calls chain, and styles without a key add up in the order of the calls.
                again = page.evaluate("""() => {
                  const mine = () => document.querySelectorAll('style[data-lsg-plugin-style="style-probe"][data-lsg-style-key="title"]');
                  const before = mine()[0];
                  const back = window.__styleHost.provideStyle({ key: 'title', style: 'main h1 { color: blue; }' })
                    .provideStyle('  ').provideStyle({ key: 'title', style: '' });
                  window.__styleHost.provideStyle('a { color: red; }').provideStyle('a { color: green; }');
                  return { chained: back === window.__styleHost, same: mine().length === 1 && mine()[0] === before,
                    text: mine()[0].textContent };
                }""")
                assert again == {'chained': True, 'same': True, 'text': 'main h1 { color: blue; }'}, again
                order = page.evaluate(STYLE_HEAD)
                red, green = order.index('style-probe::a { color: red; }'), order.index('style-probe::a { color: green; }')
                assert red < green < order.index('custom.css'), order
                assert len(order[order.index('lsg-site.css') + 1:order.index('custom.css')]) == 5, order
                results['garden_plugin_style'] = True

                # The probe read its file before setup, and the schema's default fills a
                # missing key.
                page.wait_for_function('() => window.__settingsHost')
                assert page.evaluate('() => window.__settingsAtSetup') == {'tag': 'board'}
                assert page.evaluate('() => window.__settingsHost.useSettingsSchema([{ key: "columns", default: 3 }]).settings') == {'columns': 3, 'tag': 'board'}
                saved = page.evaluate('() => window.__settingsHost.updateSettings({ tag: "projects" })')
                assert saved == {'saved': True}, saved
                # The schema's default reached the file too, as Logseq writes it.
                page.wait_for_function('() => window.__settingsHost.settings.tag === "projects"')
                assert json.loads(settings_file.read_text()) == {'tag': 'projects', 'columns': 3}, settings_file.read_text()
                settings_file.write_text('{"tag": "people"}')
                page.wait_for_function('() => window.__settingsHost.settings.tag === "people"')
                assert page.evaluate('() => window.__settingsHeard.map((heard) => heard.tag)') == ['projects', 'people']
                assert not errors, errors
                results['garden_plugin_settings'] = True
                settings_form(page, settings_file, errors, results)
                browser.close()
        finally:
            neovim.stop()


SCHEMA = [
    {'key': 'tag', 'type': 'string', 'title': 'Tag', 'description': 'The tag of a **board**. See [boards](https://example.com/boards).', 'default': 'kanban'},
    {'key': 'columns', 'type': 'number', 'title': 'Columns', 'default': 3},
    {'key': 'look', 'type': 'heading', 'title': 'Look', 'description': 'How boards look'},
    {'key': 'compact', 'type': 'boolean', 'title': 'Compact', 'default': False},
    {'key': 'theme', 'type': 'enum', 'title': 'Theme', 'enumChoices': ['light', 'dark'], 'default': 'light'},
    {'key': 'lanes', 'type': 'enum', 'title': 'Lanes', 'enumPicker': 'checkbox', 'enumChoices': ['todo', 'doing', 'done'], 'default': ['todo']},
    {'key': 'colors', 'type': 'object', 'title': 'Colors', 'default': {'done': 'green'},
     'description': 'Edit `colors` by hand.<script>window.__described = 1</script><img src="javascript:window.__described = 2" onerror="window.__described = 3">'},
    {'key': 'notes', 'type': 'string', 'title': 'Notes', 'inputAs': 'textarea', 'default': ''},
    {'key': 'odd', 'type': 'date-range', 'title': 'Odd'},
]


def settings_form(page, settings_file, errors, results):
    """The palette's Settings command opens the plugin's settings form, which draws each kind
    of schema item as Logseq's panel does, saves each change to the file, follows a change
    another program makes, reports a save that fails, and closes with Escape or hideSettingsUI."""
    page.evaluate('(schema) => window.__settingsHost.useSettingsSchema(schema)', SCHEMA)
    wait_until(page, lambda: json.loads(settings_file.read_text()).get('compact') is False, 'the defaults reach the file')
    page.locator('main').click(position={'x': 5, 'y': 5})
    page.keyboard.press('ControlOrMeta+Shift+P')
    page.keyboard.type('Settings')
    option = page.locator('.lsg-live-palette-list li', has_text='Settings: settings-probe')
    expect(option).to_have_count(1)
    page.keyboard.press('Enter')
    form = page.locator('.lsg-live-settings[role=dialog]')
    expect(form).to_have_count(1)
    expect(page.locator('.lsg-live-palette')).to_have_count(0)
    rows = form.locator('.lsg-live-settings-item')
    assert rows.evaluate_all('(rows) => rows.map((row) => row.dataset.type)') == [item['type'] for item in SCHEMA]
    expect(rows.nth(0).locator('h2')).to_have_text('tag › Tag')
    expect(rows.nth(0)).to_contain_text('The tag of a board')
    tag = rows.nth(0).locator('input[type=text]')
    expect(tag).to_have_value('people')
    expect(rows.nth(0).locator('input')).to_be_focused()
    expect(rows.nth(1).locator('input[type=number]')).to_have_value('3')
    expect(rows.nth(2).locator('h2')).to_have_text('Look')
    expect(rows.nth(3).locator('input[role=switch]')).not_to_be_checked()
    expect(rows.nth(4).locator('select')).to_have_value('light')
    assert rows.nth(5).locator('input[type=checkbox]').evaluate_all('(boxes) => boxes.map((box) => box.checked)') == [True, False, False]
    expect(rows.nth(6).locator('pre')).to_have_text(json.dumps({'done': 'green'}, indent=2))
    expect(rows.nth(6)).to_contain_text('~/.logseq/settings/settings-probe.json')
    expect(rows.nth(7).locator('textarea')).to_have_count(1)
    expect(rows.nth(8)).to_have_text('#Not Handled#odd')
    results['settings_form_draws_schema'] = True

    # A description is Markdown, drawn as cleaned HTML, as Logseq's panel draws it.
    described = rows.nth(0).locator('.lsg-live-settings-description')
    expect(described.locator('strong')).to_have_text('board')
    expect(described.locator('a')).to_have_attribute('href', 'https://example.com/boards')
    expect(described.locator('a')).to_have_attribute('target', '_blank')
    unsafe = rows.nth(6).locator('.lsg-live-settings-description')
    expect(unsafe.locator('code')).to_have_text('colors')
    expect(unsafe.locator('script, [onerror], [src^=javascript]')).to_have_count(0)
    assert page.evaluate('() => window.__described') is None
    results['settings_form_draws_markdown'] = True

    # Each change saves its key; a text box saves after a second without typing, as text.
    tag.fill('projects')
    rows.nth(1).locator('input').fill('5')
    rows.nth(3).locator('input').check()
    rows.nth(4).locator('select').select_option('dark')
    rows.nth(5).locator('input[value=done]').check()
    # Each text box waits a second after its own last change, so both saves must arrive.
    wait_until(page, lambda: (lambda now: now.get('tag') == 'projects' and now.get('columns') == '5' and now.get('lanes') == ['todo', 'done'])(json.loads(settings_file.read_text())), 'the text boxes save')
    saved = json.loads(settings_file.read_text())
    assert {key: saved[key] for key in ('tag', 'columns', 'compact', 'theme', 'lanes')} == {
        'tag': 'projects', 'columns': '5', 'compact': True, 'theme': 'dark', 'lanes': ['todo', 'done']}, saved
    # The page's keys wait while the form has the focus.
    tag.press('ControlOrMeta+Shift+a')
    expect(page.locator('main li.selected')).to_have_count(0)
    results['settings_form_saves'] = True

    # A change another program makes shows in the form.
    settings_file.write_text(json.dumps({**saved, 'compact': False, 'theme': 'light'}, indent=2))
    expect(rows.nth(3).locator('input')).not_to_be_checked()
    expect(rows.nth(4).locator('select')).to_have_value('light')
    results['settings_form_follows_file'] = True

    # A save that fails shows an error notice that names the key.
    settings_file.write_text('not json')
    page.wait_for_function('() => Object.keys(window.__settingsHost.settings).length === 0 || window.__settingsHost.settings.tag === "kanban"')
    rows.nth(3).locator('input').check()
    expect(page.locator('.lsg-live-toast[data-status=error]')).to_contain_text("couldn't save compact")
    assert settings_file.read_text() == 'not json'
    results['settings_form_reports_failure'] = True

    page.keyboard.press('Escape')
    expect(form).to_have_count(0)
    page.evaluate('() => window.__settingsHost.showSettingsUI()')
    expect(form).to_have_count(1)
    page.evaluate('() => window.__settingsHost.hideSettingsUI()')
    expect(form).to_have_count(0)
    assert not errors, errors
    results['settings_form_opens_and_closes'] = True


def insert_and_remove(lsg, results):
    """A plugin adds blocks with host.insert and removes one with host.remove, in the unsaved
    buffer."""
    text = '- first\n- second\n\t- child\n- third\n'
    with tempfile.TemporaryDirectory(prefix='lsg-live-insert-') as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text(CONFIG)
        (garden / 'pages' / 'Fruit.md').write_text(text)
        uri = (garden / 'pages' / 'Fruit.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, text)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch()
                page = browser.new_page()
                errors = []
                page.on('pageerror', lambda error: errors.append(str(error)))
                def host_module(route):
                    body = route.fetch().text().replace('"on-demand"', '"after-load"')
                    route.fulfill(body=body, content_type='text/javascript')
                page.route('**/lsg-host-*.mjs', host_module)
                page.route('**/plugins/page-maturity/page-maturity.mjs',
                           lambda route: route.fulfill(body="export default { id: 'page-maturity', apiVersion: 1, setup() {} };",
                                                       content_type='text/javascript'))
                page.route('**/plugins/sequence-header/sequence-header.mjs',
                           lambda route: route.fulfill(body=LISTENER, content_type='text/javascript'))
                page.goto(answer['result']['url'], wait_until='load')
                page.wait_for_function('window.__host')
                # Find a block by the start of its first line and pass its name to host.insert or
                # host.remove with the given options.
                call = '''async ([member, text, options]) => {
                  const item = [...document.querySelectorAll('main li[data-lsg-line]')]
                    .find((li) => li.textContent.trim().startsWith(text));
                  return window.__host[member]({ block: window.__host.block(item), ...options });
                }'''

                # With neither option, the new block is the last child, and its name comes back.
                inserted = page.evaluate(call, ['insert', 'second', {'content': 'Water the plants'}])
                assert inserted == {'landed': True, 'block': {'uuid': None, 'line': 4, 'version': 2}}, inserted
                assert neovim.text == '- first\n- second\n\t- child\n\t- Water the plants\n- third\n', neovim.text
                assert (garden / 'pages' / 'Fruit.md').read_text() == text, 'the file stays unsaved'
                page.wait_for_function('() => document.querySelector("main").textContent.includes("Water the plants")')
                results['insert_lands'] = True

                # The previous sibling, with an id:: that the name carries.
                uuid = '6512a0f4-0000-4000-8000-000000000003'
                before = page.evaluate(call, ['insert', 'first', {'content': f'Call Ann\nid:: {uuid}',
                                                                   'sibling': True, 'before': True}])
                assert before == {'landed': True, 'block': {'uuid': uuid, 'line': 1, 'version': 3}}, before
                assert neovim.text.startswith(f'- Call Ann\n  id:: {uuid}\n- first\n'), neovim.text
                # A new id:: changes the page's block ids, so the view draws it after a save.
                neovim.save(garden / 'pages' / 'Fruit.md')
                page.wait_for_function(f'() => document.getElementById("block-{uuid}")')
                results['insert_names_id'] = True

                # Removing a block takes its children.
                removed = page.evaluate(call, ['remove', 'second', {}])
                assert removed == {'landed': True}, removed
                assert neovim.text == f'- Call Ann\n  id:: {uuid}\n- first\n- third\n', neovim.text
                page.wait_for_function('() => !document.querySelector("main").textContent.includes("Water the plants")')
                results['remove_lands'] = True

                # A name from before the person typed in its block is stale for both, and Neovim
                # is not asked.
                page.wait_for_function('() => !document.querySelector("main").textContent.includes("second")')
                name = page.evaluate('''() => window.__host.block([...document.querySelectorAll('main li[data-lsg-line]')]
                  .find((li) => li.textContent.trim().startsWith('first')))''')
                assert name['line'] == 3, name
                neovim.change({'start': {'line': 2, 'character': 7}, 'end': {'line': 2, 'character': 7}}, ', typed')
                asked = neovim.edits
                stale = page.evaluate('''async (name) => [
                  await window.__host.insert({ block: name, content: 'x' }),
                  await window.__host.remove({ block: name })]''', name)
                assert stale == [{'landed': False, 'reason': 'stale'}] * 2, stale
                assert neovim.edits == asked
                results['insert_remove_stale'] = True
                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()


def move_block(lsg, results):
    """A plugin moves a block with its children with host.moveBlock, to each of the three places
    Logseq's moveBlock puts it, as one edit of the unsaved buffer."""
    text = '- a\n- b\n\t- b1\n- c\n'
    with tempfile.TemporaryDirectory(prefix='lsg-live-move-') as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text(CONFIG)
        (garden / 'pages' / 'Fruit.md').write_text(text)
        uri = (garden / 'pages' / 'Fruit.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, text)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch()
                page = browser.new_page()
                errors = []
                warnings = []
                page.on('pageerror', lambda error: errors.append(str(error)))
                page.on('console', lambda message: message.type == 'warning' and warnings.append(message.text))
                def host_module(route):
                    body = route.fetch().text().replace('"on-demand"', '"after-load"')
                    route.fulfill(body=body, content_type='text/javascript')
                page.route('**/lsg-host-*.mjs', host_module)
                page.route('**/plugins/page-maturity/page-maturity.mjs',
                           lambda route: route.fulfill(body="export default { id: 'page-maturity', apiVersion: 1, setup() {} };",
                                                       content_type='text/javascript'))
                page.route('**/plugins/sequence-header/sequence-header.mjs',
                           lambda route: route.fulfill(body=LISTENER, content_type='text/javascript'))
                page.goto(answer['result']['url'], wait_until='load')
                page.wait_for_function('window.__host')
                # Name two blocks by the start of their first lines, as the page shows them once
                # it shows `version`, and move the first with the options.
                move = '''async ([src, target, options, version]) => {
                  while (window.logseqGardenerLive.version < version) await new Promise((done) => setTimeout(done, 20));
                  const items = [...document.querySelectorAll('main li[data-lsg-line]')];
                  const name = (text) => window.__host.block(items.find((li) => li.textContent.trim().startsWith(text)));
                  return window.__host.moveBlock(name(src), name(target), options);
                }'''

                # before: right before the target, at its level.
                top = page.evaluate(move, ['c', 'a', {'before': True}, 1])
                assert top == {'landed': True, 'block': {'uuid': None, 'line': 1, 'version': 2}}, top
                assert neovim.text == '- c\n- a\n- b\n\t- b1\n', neovim.text
                assert (garden / 'pages' / 'Fruit.md').read_text() == text, 'the file stays unsaved'
                results['move_block_before'] = True

                # children: first among the target's children.
                nested = page.evaluate(move, ['c', 'b', {'children': True}, 2])
                assert nested['landed'], nested
                assert neovim.text == '- a\n- b\n\t- c\n\t- b1\n', neovim.text
                results['move_block_children'] = True

                # Neither: just after the target and its children, taking its own children along.
                after = page.evaluate(move, ['a', 'b', {}, 3])
                assert after == {'landed': True, 'block': {'uuid': None, 'line': 4, 'version': 4}}, after
                assert neovim.text == '- b\n\t- c\n\t- b1\n- a\n', neovim.text
                results['move_block_after'] = True

                # A target inside the moved block moves nothing and asks Neovim for nothing.
                asked = neovim.edits
                inside = page.evaluate(move, ['b', 'c', {}, 4])
                assert inside['landed'], inside
                assert neovim.text == '- b\n\t- c\n\t- b1\n- a\n', neovim.text
                assert neovim.edits == asked
                results['move_block_into_itself'] = True

                # A block the page doesn't show, such as one on another page, moves nothing and
                # warns under the plugin's id.
                elsewhere = page.evaluate('''async () => window.__host.moveBlock('6512a0f4-0000-4000-8000-000000000099',
                  window.__host.block(document.querySelector('main li[data-lsg-line]')))''')
                assert elsewhere == {'landed': False, 'reason': 'refused'}, elsewhere
                assert neovim.edits == asked
                assert any('moveBlock moves only blocks on the page' in warning for warning in warnings), warnings
                results['move_block_other_page'] = True
                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()


def insert_batch(lsg, results):
    """A plugin adds a tree of blocks with host.insertBatch where Logseq's insertBatchBlock puts
    it, with its properties, as one edit of the unsaved buffer."""
    text = '- a\n- b\n\t- b1\n- c\n'
    uuid = '6512a0f4-0000-4000-8000-000000000007'
    # Under ~/.cache, not the RAM-backed temporary folder.
    cache = Path.home() / '.cache' / 'lsg-tests'
    cache.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='lsg-live-batch-', dir=cache) as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text(CONFIG)
        (garden / 'pages' / 'Fruit.md').write_text(text)
        uri = (garden / 'pages' / 'Fruit.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, text)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch()
                page = browser.new_page()
                errors = []
                page.on('pageerror', lambda error: errors.append(str(error)))
                def host_module(route):
                    body = route.fetch().text().replace('"on-demand"', '"after-load"')
                    route.fulfill(body=body, content_type='text/javascript')
                page.route('**/lsg-host-*.mjs', host_module)
                page.route('**/plugins/page-maturity/page-maturity.mjs',
                           lambda route: route.fulfill(body="export default { id: 'page-maturity', apiVersion: 1, setup() {} };",
                                                       content_type='text/javascript'))
                page.route('**/plugins/sequence-header/sequence-header.mjs',
                           lambda route: route.fulfill(body=LISTENER, content_type='text/javascript'))
                page.goto(answer['result']['url'], wait_until='load')
                page.wait_for_function('window.__host')
                # Name a block by the start of its first line, once the page shows `version`, and
                # add the batch next to it.
                batch = '''async ([target, tree, options, version]) => {
                  while (window.logseqGardenerLive.version < version) await new Promise((done) => setTimeout(done, 20));
                  const item = [...document.querySelectorAll('main li[data-lsg-line]')]
                    .find((li) => li.textContent.trim().startsWith(target));
                  return window.__host.insertBatch(window.__host.block(item), tree, options);
                }'''

                # sibling: false makes the tree the block's first children, in one edit.
                asked = neovim.edits
                tree = [{'content': 'x', 'properties': {'Due Date': '2027-01-05'}, 'children': [{'content': 'y'}]},
                        {'content': 'z'}]
                children = page.evaluate(batch, ['a', tree, {'sibling': False}, 1])
                assert children == {'landed': True, 'blocks': [{'uuid': None, 'line': 2, 'version': 2},
                                                               {'uuid': None, 'line': 5, 'version': 2}]}, children
                assert neovim.text == '- a\n\t- x\n\t  due-date:: 2027-01-05\n\t\t- y\n\t- z\n- b\n\t- b1\n- c\n', neovim.text
                assert neovim.edits == asked + 1, 'one edit, so one undo step'
                assert (garden / 'pages' / 'Fruit.md').read_text() == text, 'the file stays unsaved'
                results['insert_batch_children'] = True

                # sibling and before on a first child: after its parent and the parent's children.
                left = page.evaluate(batch, ['b1', {'content': 'w'}, {'sibling': True, 'before': True}, 2])
                assert left == {'landed': True, 'blocks': [{'uuid': None, 'line': 8, 'version': 3}]}, left
                assert neovim.text.endswith('- b\n\t- b1\n- w\n- c\n'), neovim.text
                results['insert_batch_before_first_child'] = True

                # sibling left out on a block without children: after it. keepUUID keeps the id.
                kept = page.evaluate(batch, ['c', [{'content': 'v', 'properties': {'id': uuid}}], {'keepUUID': True}, 3])
                assert kept == {'landed': True, 'blocks': [{'uuid': uuid, 'line': 10, 'version': 4}]}, kept
                assert neovim.text.endswith(f'- c\n- v\n  id:: {uuid}\n'), neovim.text
                results['insert_batch_keeps_id'] = True

                # The same id again is refused before Neovim hears of it.
                asked = neovim.edits
                again = page.evaluate(batch, ['a', [{'content': 'u', 'properties': {'id': uuid}}], {'keepUUID': True}, 4])
                assert again == {'landed': False, 'reason': 'refused'}, again
                assert neovim.edits == asked
                results['insert_batch_refuses_id'] = True
                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()


def fold_block(lsg, results):
    """A plugin folds, opens and toggles a block with host.setBlockCollapsed, through the fold
    request the arrow sends, and a block without children stays open, as in Logseq."""
    uuid = '6512a0f4-0000-4000-8000-000000000031'
    text = f'- Plants\n  id:: {uuid}\n\t- Water\n- Seeds\n'
    # Under ~/.cache, not the RAM-backed temporary folder.
    cache = Path.home() / '.cache' / 'lsg-tests'
    cache.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='lsg-live-fold-', dir=cache) as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text(CONFIG)
        (garden / 'pages' / 'Fruit.md').write_text(text)
        uri = (garden / 'pages' / 'Fruit.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, text)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch()
                page = browser.new_page()
                errors = []
                page.on('pageerror', lambda error: errors.append(str(error)))
                def host_module(route):
                    body = route.fetch().text().replace('"on-demand"', '"after-load"')
                    route.fulfill(body=body, content_type='text/javascript')
                page.route('**/lsg-host-*.mjs', host_module)
                page.route('**/plugins/page-maturity/page-maturity.mjs',
                           lambda route: route.fulfill(body="export default { id: 'page-maturity', apiVersion: 1, setup() {} };",
                                                       content_type='text/javascript'))
                page.route('**/plugins/sequence-header/sequence-header.mjs',
                           lambda route: route.fulfill(body=LISTENER, content_type='text/javascript'))
                page.goto(answer['result']['url'], wait_until='load')
                page.wait_for_function('window.__host')
                fold = '([uuid, flag]) => window.__host.setBlockCollapsed(uuid, flag)'

                folded = page.evaluate(fold, [uuid, True])
                assert folded == {'landed': True, 'block': {'uuid': uuid, 'line': 1, 'version': 2}}, folded
                assert neovim.text == f'- Plants\n  id:: {uuid}\n  collapsed:: true\n\t- Water\n- Seeds\n', neovim.text
                assert (garden / 'pages' / 'Fruit.md').read_text() == text, 'the file stays unsaved'
                page.wait_for_function('window.logseqGardenerLive.version >= 2')
                results['fold_block'] = True

                toggled = page.evaluate(fold, [uuid, 'toggle'])
                assert toggled['landed'], toggled
                assert neovim.text == text, neovim.text
                page.wait_for_function('window.logseqGardenerLive.version >= 3')
                again = page.evaluate(fold, [uuid, {'flag': 'toggle'}])
                assert again['landed'], again
                assert 'collapsed:: true' in neovim.text, neovim.text
                page.wait_for_function('window.logseqGardenerLive.version >= 4')
                opened = page.evaluate(fold, [uuid, {'flag': False}])
                assert opened['landed'] and neovim.text == text, (opened, neovim.text)
                page.wait_for_function('window.logseqGardenerLive.version >= 5')
                results['fold_block_toggle'] = True

                # Seeds has no children: nothing changes and Neovim is asked for nothing.
                asked = neovim.edits
                seeds = page.evaluate('''() => window.__host.setBlockCollapsed(window.__host.block(
                  [...document.querySelectorAll('main li[data-lsg-line]')].find((li) => li.textContent.trim().startsWith('Seeds'))), true)''')
                assert seeds['landed'], seeds
                assert neovim.text == text and neovim.edits == asked, neovim.text
                results['fold_block_without_children'] = True

                stale = page.evaluate('() => window.__host.setBlockCollapsed({ uuid: null, line: 1, version: 1 }, true)')
                assert stale == {'landed': False, 'reason': 'stale'}, stale
                results['fold_block_stale'] = True
                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()


def block_properties(lsg, results):
    """A plugin sets, reads and removes a block's property in the unsaved buffer, by the
    block's uuid and by its name."""
    uuid = '6512a0f4-0000-4000-8000-000000000003'
    text = f'- first\n- second\n  id:: {uuid}\n  collapsed:: true\n\t- child\n- third\n'
    with tempfile.TemporaryDirectory(prefix='lsg-live-property-') as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text(CONFIG)
        (garden / 'pages' / 'Fruit.md').write_text(text)
        # A property's key names a page; with a file for it, the view draws each change before a
        # save.
        for name in ('status',):
            (garden / 'pages' / f'{name}.md').write_text('- \n')
        uri = (garden / 'pages' / 'Fruit.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, text)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch()
                page = browser.new_page()
                errors = []
                page.on('pageerror', lambda error: errors.append(str(error)))
                def host_module(route):
                    body = route.fetch().text().replace('"on-demand"', '"after-load"')
                    route.fulfill(body=body, content_type='text/javascript')
                page.route('**/lsg-host-*.mjs', host_module)
                page.route('**/plugins/page-maturity/page-maturity.mjs',
                           lambda route: route.fulfill(body="export default { id: 'page-maturity', apiVersion: 1, setup() {} };",
                                                       content_type='text/javascript'))
                page.route('**/plugins/sequence-header/sequence-header.mjs',
                           lambda route: route.fulfill(body=LISTENER, content_type='text/javascript'))
                page.goto(answer['result']['url'], wait_until='load')
                page.wait_for_function('window.__host')
                shown = '(version) => window.logseqGardenerLive.version >= version'
                set_by_uuid = '([uuid, key, value]) => window.__host.upsertBlockProperty(uuid, key, value)'

                # A new property goes after id:: and before collapsed::, found by the uuid string.
                upserted = page.evaluate(set_by_uuid, [uuid, 'status', 'todo'])
                assert upserted == {'landed': True, 'block': {'uuid': uuid, 'line': 2, 'version': 2}}, upserted
                assert neovim.text == f'- first\n- second\n  id:: {uuid}\n  status:: todo\n  collapsed:: true\n\t- child\n- third\n', neovim.text
                assert (garden / 'pages' / 'Fruit.md').read_text() == text, 'the file stays unsaved'
                results['property_set'] = True

                # Reading it back, and changing it in place by the block's name.
                page.wait_for_function(shown, arg=2)
                read = page.evaluate('([uuid]) => window.__host.getBlockProperty(uuid, "Status")', [uuid])
                assert read == 'todo', read
                changed = page.evaluate('''([uuid]) => window.__host.upsertBlockProperty(
                  window.__host.block(document.getElementById('block-' + uuid)), 'status', 'done')''', [uuid])
                assert changed['landed'], changed
                assert f'  id:: {uuid}\n  status:: done\n  collapsed:: true\n' in neovim.text, neovim.text
                results['property_read_and_changed'] = True

                # Removing it gives the block back as it was.
                page.wait_for_function(shown, arg=3)
                removed = page.evaluate('([uuid]) => window.__host.removeBlockProperty(uuid, "status")', [uuid])
                assert removed['landed'], removed
                assert neovim.text == text, neovim.text
                results['property_removed'] = True

                # A value with a line break and a stale name ask Neovim nothing.
                page.wait_for_function(shown, arg=4)
                asked = neovim.edits
                broken = page.evaluate(set_by_uuid, [uuid, 'status', 'a\nb'])
                stale = page.evaluate('() => window.__host.upsertBlockProperty({ uuid: null, line: 2, version: 1 }, "status", "done")')
                assert [broken, stale] == [{'landed': False, 'reason': 'refused'}, {'landed': False, 'reason': 'stale'}], [broken, stale]
                assert neovim.edits == asked
                results['property_refused_and_stale'] = True

                # Names of one version, as a palette command gets them for the selection, each
                # take a property in turn: the first edit moves the other blocks down a line.
                names = page.evaluate('''() => [...document.querySelectorAll('main li[data-lsg-line]')]
                  .filter((li) => !li.querySelector(':scope > [id^="block-"]')).map((li) => window.__host.block(li))''')
                assert [name['line'] for name in names] == [1, 5, 6], names
                both = page.evaluate('''async (names) => {
                  const results = [];
                  for (const name of [names[0], names[2]]) results.push(await window.__host.upsertBlockProperty(name, 'type', 'book'));
                  return results;
                }''', names)
                assert [result['landed'] for result in both] == [True, True], both
                assert both[1]['block']['line'] == 7, both
                assert neovim.text == f'- first\n  type:: book\n- second\n  id:: {uuid}\n  collapsed:: true\n\t- child\n- third\n  type:: book\n', neovim.text
                results['names_of_one_version'] = True

                # Typing in another block, and a child added under the named block, leave the
                # name usable; typing in the block itself makes it stale.
                name = both[0]['block']
                neovim.change({'start': {'line': 7, 'character': 2}, 'end': {'line': 7, 'character': 6}}, 'kind')
                neovim.change({'start': {'line': 2, 'character': 0}, 'end': {'line': 2, 'character': 0}}, '\t- a child\n')
                edited = page.evaluate("(name) => window.__host.edit({ block: name, content: 'first, edited\\ntype:: book' })", name)
                assert edited['landed'] is True and edited['block']['line'] == 1, edited
                assert neovim.text.startswith('- first, edited\n  type:: book\n\t- a child\n- second\n'), neovim.text
                assert neovim.text.endswith('- third\n  kind:: book\n'), neovim.text
                name = edited['block']
                neovim.change({'start': {'line': 0, 'character': 7}, 'end': {'line': 0, 'character': 7}}, ' typed')
                asked = neovim.edits
                late = page.evaluate("(name) => window.__host.edit({ block: name, content: 'first' })", name)
                assert late == {'landed': False, 'reason': 'stale'}, late
                assert neovim.edits == asked and neovim.text.startswith('- first typed, edited\n'), neovim.text
                results['names_follow_other_changes'] = True
                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()


# Stands in for sequence-header: adds `/` commands to the block editor's menu.
SLASH = '''export default { id: 'sequence-header', apiVersion: 1, setup(host) {
  window.__host = host;
  window.__calls = [];
  host.registerSlashCommand('Insert weather', async ({ block }) => {
    window.__calls.push(block);
    const read = await host.text(block);
    window.__edit = await host.edit({ block: read.block, content: read.content + 'sunny' });
  });
  host.registerSlashCommand('Add a step', async ({ block }) => { window.__step = await host.insert({ block, content: 'TODO next step' }); });
  host.registerSlashCommand('Broken command', () => { window.__calls.push('broken'); throw new Error('broken on purpose'); });
  host.registerSlashCommand('Gone', () => {})();
  host.registerSlashCommand('Steps', [['editor/insert', 'x']]);
} };'''


# Stands in for page-maturity: registers a command and then fails, so the host drops the command.
HALF_DONE = '''export default { id: 'page-maturity', apiVersion: 1, setup(host) {
  host.registerSlashCommand('Half done', () => {});
  throw new Error('setup fails on purpose');
} };'''


def menu_labels(page):
    return page.evaluate("() => [...document.querySelectorAll('.lsg-live-menu .lsg-live-menu-label')].map((label) => label.textContent)")


def slash_command(lsg, results):
    """A plugin's `/` command joins the block editor's menu and runs with the saved block's name."""
    text = '- first\n- second\n- third\n'
    with tempfile.TemporaryDirectory(prefix='lsg-live-slash-') as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text(CONFIG)
        (garden / 'pages' / 'Fruit.md').write_text(text)
        uri = (garden / 'pages' / 'Fruit.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, text)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch()
                page = browser.new_page()
                errors, warnings = [], []
                page.on('pageerror', lambda error: errors.append(str(error)))
                page.on('console', lambda message: message.type == 'warning' and warnings.append(message.text))
                def host_module(route):
                    body = route.fetch().text().replace('"on-demand"', '"after-load"')
                    route.fulfill(body=body, content_type='text/javascript')
                page.route('**/lsg-host-*.mjs', host_module)
                page.route('**/plugins/page-maturity/page-maturity.mjs',
                           lambda route: route.fulfill(body=HALF_DONE,
                                                       content_type='text/javascript'))
                page.route('**/plugins/sequence-header/sequence-header.mjs',
                           lambda route: route.fulfill(body=SLASH, content_type='text/javascript'))
                page.goto(answer['result']['url'], wait_until='load')
                page.wait_for_function('window.__host')

                def type_in(line, typed):
                    page.locator(f'li[data-lsg-line="{line}"]').first.click(position={'x': 40, 'y': 10})
                    page.wait_for_function(f'() => document.activeElement?.closest("li")?.dataset.lsgLine === "{line}"')
                    page.keyboard.press('End')
                    page.keyboard.type(typed)

                # The command follows lsg's own, filtered by the typed text; a removed command and
                # one given editor steps stay out.
                type_in(2, ' /wea')
                expect(page.locator('.lsg-live-menu')).to_contain_text('Insert weather')
                assert 'Broken command' not in menu_labels(page), menu_labels(page)
                # A removed command, one given editor steps, and one from a plugin whose setup
                # threw are not offered to the menu.
                offered = page.evaluate('window.logseqGardenerLiveHost.commands()')
                assert offered == ['Insert weather', 'Add a step', 'Broken command'], offered
                results['slash_menu_filters'] = True

                # Picking saves the block without the typed text, then the plugin edits it.
                expect(page.locator('.lsg-live-menu')).to_contain_text('Insert weather')
                page.locator('.lsg-live-menu li', has_text='Insert weather').dispatch_event('mousedown')
                page.wait_for_function('() => window.__edit')
                edit = page.evaluate('window.__edit')
                assert edit['landed'], edit
                assert neovim.text == '- first\n- second sunny\n- third\n', neovim.text
                assert (garden / 'pages' / 'Fruit.md').read_text() == text, 'the file stays unsaved'
                calls = page.evaluate('window.__calls')
                assert calls == [{'uuid': None, 'line': 2, 'version': 2}], calls
                results['slash_command_runs'] = True

                # A command can add a block under the saved one.
                page.wait_for_function('() => document.querySelector("main").textContent.includes("second sunny")')
                type_in(1, ' /step')
                page.locator('.lsg-live-menu li', has_text='Add a step').dispatch_event('mousedown')
                page.wait_for_function('() => window.__step')
                step = page.evaluate('window.__step')
                assert step['landed'], (step, neovim.text)
                assert neovim.text == '- first \n\t- TODO next step\n- second sunny\n- third\n', neovim.text
                results['slash_command_inserts'] = True

                # A callback that throws is logged under the plugin's id, and editing goes on.
                page.wait_for_function('() => document.querySelector("main").textContent.includes("second sunny")')
                type_in(4, ' /broken')
                page.locator('.lsg-live-menu li', has_text='Broken command').dispatch_event('mousedown')
                page.wait_for_function('() => window.__calls.includes("broken")')
                # The editor opened again on the block, as in Logseq, and the person keeps typing.
                page.wait_for_function('() => document.activeElement?.closest("li")?.dataset.lsgLine === "4" && !document.activeElement.readOnly')
                page.wait_for_timeout(200)  # fixed-wait: the thrown error is logged after the callback's microtask
                assert any('sequence-header' in warning and 'broken on purpose' in warning for warning in warnings), warnings
                page.keyboard.type('!')
                page.keyboard.press('Escape')
                page.wait_for_function('() => document.querySelector("main").textContent.includes("!")')
                assert neovim.text.endswith('!\n'), neovim.text
                results['slash_command_error_contained'] = True

                # A command adds a block under the page's last block, which Neovim reports as
                # added at the end of the line before.
                page.evaluate('window.__step = null')
                type_in(4, ' /step')
                page.locator('.lsg-live-menu li', has_text='Add a step').dispatch_event('mousedown')
                page.wait_for_function('() => window.__step')
                step = page.evaluate('window.__step')
                assert step['landed'], (step, neovim.text)
                assert neovim.text.endswith('- third ! \n\t- TODO next step\n'), neovim.text
                results['slash_command_inserts_under_the_last_block'] = True
                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()


# Stands in for sequence-header: types at the caret from a key, a palette command and a `/` command.
TYPING = '''export default { id: 'sequence-header', apiVersion: 1, setup(host) {
  window.__host = host;
  window.__typed = [];
  host.registerCommandPalette({ key: 'time', label: 'Insert the time', keybinding: { mode: 'editing', binding: 'mod+shift+e' } },
    async () => window.__typed.push(await host.insertAtEditingCursor('at 10:30')));
  host.registerCommandPalette({ key: 'read', label: 'Read the editor', keybinding: { mode: 'editing' } }, async ({ block }) => {
    window.__read = { block, caret: await host.getEditingCursorPosition(), text: await host.getEditingBlockContent() };
  });
  host.registerSlashCommand('Insert the date', async () => {
    window.__slashRead = await host.getEditingBlockContent();
    window.__typed.push(await host.insertAtEditingCursor('2027-01-02'));
  });
} };'''


def editing_calls(lsg, results):
    """A plugin types at the caret and reads the caret and the unsaved text, from a key, the
    palette and a `/` command, and the editor stays open for it."""
    text = '- first\n- Call\n- third\n'
    # Under ~/.cache, not the RAM-backed temporary folder.
    cache = Path.home() / '.cache' / 'lsg-tests'
    cache.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='lsg-live-editing-', dir=cache) as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text(CONFIG)
        (garden / 'pages' / 'Fruit.md').write_text(text)
        uri = (garden / 'pages' / 'Fruit.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, text)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch()
                page = browser.new_page()
                errors = []
                page.on('pageerror', lambda error: errors.append(str(error)))
                def host_module(route):
                    body = route.fetch().text().replace('"on-demand"', '"after-load"')
                    route.fulfill(body=body, content_type='text/javascript')
                page.route('**/lsg-host-*.mjs', host_module)
                page.route('**/plugins/page-maturity/page-maturity.mjs',
                           lambda route: route.fulfill(body="export default { id: 'page-maturity', apiVersion: 1, setup() {} };",
                                                       content_type='text/javascript'))
                page.route('**/plugins/sequence-header/sequence-header.mjs',
                           lambda route: route.fulfill(body=TYPING, content_type='text/javascript'))
                page.goto(answer['result']['url'], wait_until='load')
                page.wait_for_function('window.__host')
                editing = '() => document.activeElement?.classList.contains("lsg-live-editor") && !document.activeElement.readOnly'
                value = '() => document.activeElement?.value'

                # No editor open: nothing changes.
                none = page.evaluate('''async () => [await window.__host.insertAtEditingCursor('x'),
                  await window.__host.getEditingCursorPosition(), await window.__host.getEditingBlockContent()]''')
                assert none == [False, None, None], none
                # Before anything is saved, the editor's text and a text that isn't a string.
                page.locator('li[data-lsg-line="1"]').first.click(position={'x': 40, 'y': 10})
                page.wait_for_function(editing)
                page.keyboard.press('End')
                page.keyboard.type(' typed')
                unsaved = page.evaluate('async () => [await window.__host.getEditingBlockContent(), await window.__host.insertAtEditingCursor(5)]')
                assert unsaved == ['first typed', False], unsaved
                page.keyboard.press('ControlOrMeta+A')
                page.keyboard.type('first')
                page.keyboard.press('Escape')
                page.wait_for_function('() => !document.querySelector(".lsg-live-editor")')
                assert neovim.text == text, neovim.text
                results['editing_calls_without_an_editor'] = True

                # A key types at the caret; the typed text is saved first and the editor opens again.
                page.locator('li[data-lsg-line="2"]').first.click(position={'x': 40, 'y': 10})
                page.wait_for_function(editing)
                page.keyboard.press('End')
                page.keyboard.type(' Ann ')
                page.keyboard.press('ControlOrMeta+Shift+KeyE')
                page.wait_for_function('() => window.__typed.length === 1')
                assert page.evaluate('window.__typed') == [True]
                assert page.evaluate(editing), 'the editor stays open'
                assert page.evaluate(value) == 'Call Ann at 10:30', page.evaluate(value)
                assert page.evaluate('() => document.activeElement.selectionStart') == len('Call Ann at 10:30')
                assert neovim.text == '- first\n- Call Ann \n- third\n', neovim.text
                results['insert_at_cursor_from_a_key'] = True

                # The text field keeps the inserted text in its own undo history.
                page.evaluate("() => document.execCommand('undo')")
                assert page.evaluate(value) == 'Call Ann ', page.evaluate(value)
                page.evaluate("() => document.execCommand('redo')")
                assert page.evaluate(value) == 'Call Ann at 10:30', page.evaluate(value)
                page.evaluate("() => document.execCommand('undo')")
                results['insert_at_cursor_undo'] = True

                # The person keeps typing, and leaving the block saves it all.
                page.keyboard.press('ControlOrMeta+Shift+KeyE')
                page.wait_for_function('() => window.__typed.length === 2')
                page.keyboard.type(' today')
                page.keyboard.press('Escape')
                page.wait_for_function('() => !document.querySelector(".lsg-live-editor")')
                neovim.wait_drawn(page)
                assert neovim.text == '- first\n- Call Ann at 10:30 today\n- third\n', neovim.text
                results['insert_at_cursor_then_typing'] = True

                # With changed text and the caret in the middle, the editor opens again at the caret.
                page.wait_for_function('() => document.querySelector("main").textContent.includes("10:30 today")')
                page.locator('li[data-lsg-line="2"]').first.click(position={'x': 40, 'y': 10})
                page.wait_for_function(editing)
                page.keyboard.press('End')
                page.keyboard.type('!')
                page.evaluate('() => document.activeElement.setSelectionRange(4, 4)')
                page.keyboard.press('ControlOrMeta+Shift+KeyE')
                page.wait_for_function('() => window.__typed.length === 3')
                assert page.evaluate(value) == 'Callat 10:30 Ann at 10:30 today!', page.evaluate(value)
                assert page.evaluate('() => document.activeElement.selectionStart') == len('Callat 10:30')
                assert neovim.text == '- first\n- Call Ann at 10:30 today!\n- third\n', neovim.text
                results['insert_at_cursor_keeps_the_caret_after_a_save'] = True
                page.keyboard.press('ControlOrMeta+A')
                page.keyboard.type('Call Ann at 10:30 today')
                page.keyboard.press('Escape')
                page.wait_for_function('() => !document.querySelector(".lsg-live-editor")')
                neovim.wait_drawn(page)

                # From the palette, the callback reads the caret and the unsaved text.
                page.wait_for_function('() => document.querySelector("main").textContent.includes("10:30 today")')
                page.locator('li[data-lsg-line="1"]').first.click(position={'x': 40, 'y': 10})
                page.wait_for_function(editing)
                page.evaluate('() => document.activeElement.setSelectionRange(2, 2)')
                page.keyboard.press('ControlOrMeta+Shift+P')
                page.wait_for_selector('.lsg-live-palette input')
                page.keyboard.type('Read the editor')
                page.keyboard.press('Enter')
                page.wait_for_function('() => window.__read')
                read = page.evaluate('window.__read')
                assert read['text'] == 'first' and read['caret']['pos'] == 2, read
                rect = read['caret']['rect']
                assert 0 < read['caret']['left'] < rect['width'] and 0 <= read['caret']['top'] < rect['height'], read
                assert read['block']['line'] == 1, read
                assert page.evaluate(editing) and page.evaluate('() => document.activeElement.selectionStart') == 2
                results['editing_position_and_text_from_the_palette'] = True

                # A selection stays after the inserted text.
                page.evaluate('() => document.activeElement.setSelectionRange(1, 3)')
                page.evaluate("() => window.__host.insertAtEditingCursor('X')")
                assert page.evaluate(value) == 'fXirst', page.evaluate(value)
                assert page.evaluate('() => document.activeElement.selectionStart') == 2
                results['insert_at_cursor_keeps_the_selection'] = True
                page.keyboard.press('Escape')
                page.wait_for_function('() => !document.querySelector(".lsg-live-editor")')
                neovim.wait_drawn(page)

                # A `/` command in the middle of changed text finds the editor open at the `/`'s place.
                typed = len(page.evaluate('window.__typed'))
                page.locator('li[data-lsg-line="3"]').first.click(position={'x': 40, 'y': 10})
                page.wait_for_function(editing)
                page.keyboard.press('End')
                page.keyboard.type(' on')
                page.evaluate('() => document.activeElement.setSelectionRange(5, 5)')
                page.keyboard.type(' /date')
                expect(page.locator('.lsg-live-menu')).to_contain_text('Insert the date')
                page.locator('.lsg-live-menu li', has_text='Insert the date').dispatch_event('mousedown')
                page.wait_for_function(f'() => window.__typed.length === {typed + 1}')
                assert page.evaluate('window.__slashRead') == 'third  on', page.evaluate('window.__slashRead')
                assert page.evaluate(editing) and page.evaluate(value) == 'third 2027-01-02 on', page.evaluate(value)
                assert page.evaluate('() => document.activeElement.selectionStart') == len('third 2027-01-02')
                assert neovim.text == '- fXirst\n- Call Ann at 10:30 today\n- third  on\n', neovim.text
                results['insert_at_cursor_from_a_slash_command'] = True
                page.keyboard.press('Escape')
                page.wait_for_function('() => !document.querySelector(".lsg-live-editor")')
                neovim.wait_drawn(page)

                # A `/` command in a block with no other change sends Neovim nothing.
                page.locator('li[data-lsg-line="1"]').first.click(position={'x': 40, 'y': 10})
                page.wait_for_function(editing)
                page.keyboard.press('ControlOrMeta+A')
                page.keyboard.type('first on ')
                page.keyboard.press('Escape')
                page.wait_for_function('() => !document.querySelector(".lsg-live-editor")')
                neovim.wait_drawn(page)
                asked = neovim.edits
                page.locator('li[data-lsg-line="1"]').first.click(position={'x': 40, 'y': 10})
                page.wait_for_function(editing)
                page.keyboard.press('End')
                page.keyboard.type('/date')
                expect(page.locator('.lsg-live-menu')).to_contain_text('Insert the date')
                page.locator('.lsg-live-menu li', has_text='Insert the date').dispatch_event('mousedown')
                page.wait_for_function(f'() => window.__typed.length === {typed + 2}')
                assert page.evaluate(editing) and page.evaluate(value) == 'first on 2027-01-02', page.evaluate(value)
                assert neovim.edits == asked, 'Neovim was asked for nothing'
                results['slash_command_without_a_save'] = True
                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()


# Stands in for sequence-header: adds items to the block menu.
MENU = '''export default { id: 'sequence-header', apiVersion: 1, setup(host) {
  window.__host = host;
  window.__calls = [];
  host.registerBlockContextMenuItem('Mark reviewed', async ({ block }) => {
    window.__calls.push(block);
    window.__reviewed = await host.upsertBlockProperty(block, 'reviewed', true);
  });
  host.registerBlockContextMenuItem('Broken item', () => { window.__calls.push('broken'); throw new Error('broken on purpose'); });
  host.registerBlockContextMenuItem('Gone', () => {})();
  host.registerBlockContextMenuItem('', () => {});
} };'''


# Stands in for page-maturity: adds an item and then fails, so the host drops the item.
HALF_DONE_MENU = '''export default { id: 'page-maturity', apiVersion: 1, setup(host) {
  host.registerBlockContextMenuItem('Half done', () => {});
  throw new Error('setup fails on purpose');
} };'''

BLOCK_MENU_LABELS = '''() => [...document.querySelectorAll('.lsg-live-block-menu [role=menuitem] .lsg-live-menu-label')]
  .map((label) => label.textContent)'''


def block_menu_item(lsg, results):
    """A plugin's block menu item follows Collapse all and runs with the right-clicked block's name."""
    text = '- first\n- second\n- third\n'
    # Under ~/.cache, not the RAM-backed temporary folder.
    cache = Path.home() / '.cache' / 'lsg-tests'
    cache.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='lsg-live-menu-item-', dir=cache) as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text(CONFIG)
        (garden / 'pages' / 'Fruit.md').write_text(text)
        # A property's key names a page; with a file for it, the view draws the change before a
        # save.
        (garden / 'pages' / 'reviewed.md').write_text('- \n')
        uri = (garden / 'pages' / 'Fruit.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, text)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch()
                page = browser.new_page()
                errors, warnings = [], []
                page.on('pageerror', lambda error: errors.append(str(error)))
                page.on('console', lambda message: message.type == 'warning' and warnings.append(message.text))
                def host_module(route):
                    body = route.fetch().text().replace('"on-demand"', '"after-load"')
                    route.fulfill(body=body, content_type='text/javascript')
                page.route('**/lsg-host-*.mjs', host_module)
                page.route('**/plugins/page-maturity/page-maturity.mjs',
                           lambda route: route.fulfill(body=HALF_DONE_MENU, content_type='text/javascript'))
                page.route('**/plugins/sequence-header/sequence-header.mjs',
                           lambda route: route.fulfill(body=MENU, content_type='text/javascript'))
                page.goto(answer['result']['url'], wait_until='load')
                page.wait_for_function('window.__host')

                def bullet(line):
                    block = f'main li[data-lsg-line="{line}"]'
                    return page.locator(f'{block} > .bullet, {block} > details > summary > .bullet').first

                def open_menu(line):
                    bullet(line).click(button='right')
                    page.wait_for_selector('.lsg-live-block-menu')
                    return page.evaluate(BLOCK_MENU_LABELS)

                # The plugin's items follow Collapse all; a removed item, one without a label and
                # one from a plugin whose setup threw stay out.
                labels = open_menu(2)
                assert labels[-3:] == ['Collapse all', 'Mark reviewed', 'Broken item'], labels
                results['menu_item_follows_collapse_all'] = True

                # Choosing it closes the menu and runs the callback with the block's name.
                page.get_by_role('menuitem', name='Mark reviewed').click()
                page.wait_for_selector('.lsg-live-block-menu', state='detached')
                page.wait_for_function('() => window.__reviewed')
                reviewed = page.evaluate('window.__reviewed')
                assert reviewed['landed'], reviewed
                assert page.evaluate('window.__calls') == [{'uuid': None, 'line': 2, 'version': 1}], page.evaluate('window.__calls')
                assert neovim.text == '- first\n- second\n  reviewed:: true\n- third\n', neovim.text
                assert (garden / 'pages' / 'Fruit.md').read_text() == text, 'the file stays unsaved'
                results['menu_item_runs'] = True

                # The selection menu has no plugin items, as in Logseq.
                page.wait_for_selector('main li[data-lsg-line="4"]')
                for line in ('1', '4'):
                    page.locator(f'main li[data-lsg-line="{line}"]').first.click(position={'x': 200, 'y': 8}, modifiers=['Shift'])
                page.locator('main li[data-lsg-line="4"]').first.click(position={'x': 200, 'y': 8}, button='right')
                page.wait_for_selector('.lsg-live-block-menu')
                labels = page.evaluate(BLOCK_MENU_LABELS)
                assert 'Rotate the TODO state' in labels and 'Mark reviewed' not in labels, labels
                page.keyboard.press('Escape')
                page.wait_for_selector('.lsg-live-block-menu', state='detached')
                results['selection_menu_has_no_plugin_items'] = True

                # A callback that throws is logged under the plugin's id, and the menu keeps working.
                open_menu(1)
                page.get_by_role('menuitem', name='Broken item').click()
                page.wait_for_function('() => window.__calls.includes("broken")')
                assert any('sequence-header' in warning and 'broken on purpose' in warning for warning in warnings), warnings
                assert 'Mark reviewed' in open_menu(1)
                page.keyboard.press('Escape')
                results['menu_item_error_contained'] = True
                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()


# Stands in for sequence-header: adds items to the page items in More.
PAGE_MENU = '''export default { id: 'sequence-header', apiVersion: 1, setup(host) {
  window.__host = host;
  window.__calls = [];
  host.registerPageMenuItem('Count words', async ({ page }) => {
    window.__calls.push(page);
    const found = await host.getPage(page);
    const [first] = await host.getPageBlocksTree(page);
    window.__counted = { title: found?.originalName, edit: await host.upsertBlockProperty(first.block, 'counted', true) };
  });
  host.registerPageMenuItem('Broken page item', () => { window.__calls.push('broken'); throw new Error('broken on purpose'); });
  host.registerPageMenuItem('Gone', () => {})();
  host.registerPageMenuItem('', () => {});
} };'''


# Stands in for page-maturity: adds a page item and then fails, so the host drops the item.
HALF_DONE_PAGE_MENU = '''export default { id: 'page-maturity', apiVersion: 1, setup(host) {
  host.registerPageMenuItem('Half done', () => {});
  throw new Error('setup fails on purpose');
} };'''

MORE_LABELS = '''() => [...document.querySelectorAll('#lsg-more-menu [role="menuitem"]')]
  .filter((item) => item.getClientRects().length).map((item) => item.textContent)'''


def page_menu_item(lsg, results):
    """A plugin's page menu item follows Make public in More and runs with the page's name."""
    text = '- first\n- second\n'
    # Under ~/.cache, not the RAM-backed temporary folder.
    cache = Path.home() / '.cache' / 'lsg-tests'
    cache.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='lsg-live-page-menu-item-', dir=cache) as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text(CONFIG)
        (garden / 'pages' / 'Fruit.md').write_text(text)
        (garden / 'pages' / 'counted.md').write_text('- \n')
        uri = (garden / 'pages' / 'Fruit.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, text)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch()
                page = browser.new_page()
                errors, warnings = [], []
                page.on('pageerror', lambda error: errors.append(str(error)))
                page.on('console', lambda message: message.type == 'warning' and warnings.append(message.text))
                def host_module(route):
                    body = route.fetch().text().replace('"on-demand"', '"after-load"')
                    route.fulfill(body=body, content_type='text/javascript')
                page.route('**/lsg-host-*.mjs', host_module)
                page.route('**/plugins/page-maturity/page-maturity.mjs',
                           lambda route: route.fulfill(body=HALF_DONE_PAGE_MENU, content_type='text/javascript'))
                page.route('**/plugins/sequence-header/sequence-header.mjs',
                           lambda route: route.fulfill(body=PAGE_MENU, content_type='text/javascript'))
                page.goto(answer['result']['url'], wait_until='load')
                page.wait_for_function('window.__host')

                def open_more():
                    page.click('[data-lsg-more]')
                    page.wait_for_selector('#lsg-more-menu:not([hidden])')

                # The plugin's items follow Make public once the page items show; a removed
                # item, one without a label and one from a plugin whose setup threw stay out.
                open_more()
                page.wait_for_function(f'() => ({MORE_LABELS})().includes("Count words")')
                labels = page.evaluate(MORE_LABELS)
                at = labels.index('Make public')
                assert labels[at:at + 3] == ['Make public', 'Count words', 'Broken page item'], labels
                assert not {'Gone', 'Half done', ''} & set(labels), labels
                results['page_menu_item_follows_make_public'] = True

                # Choosing it closes More and runs the callback with the page's name in lower case.
                page.get_by_role('menuitem', name='Count words').click()
                page.wait_for_selector('#lsg-more-menu[hidden]', state='attached')
                page.wait_for_function('() => window.__counted')
                counted = page.evaluate('window.__counted')
                assert page.evaluate('window.__calls') == ['fruit'], page.evaluate('window.__calls')
                assert counted['title'] == 'Fruit' and counted['edit']['landed'], counted
                assert neovim.text == '- first\n  counted:: true\n- second\n', neovim.text
                assert (garden / 'pages' / 'Fruit.md').read_text() == text, 'the file stays unsaved'
                results['page_menu_item_runs'] = True

                # The view draws the page again from the edited buffer.
                page.wait_for_function('() => document.querySelector(\'main li[data-lsg-line="3"]\')')

                # A callback that throws is logged under the plugin's id, and More keeps working.
                open_more()
                page.wait_for_function(f'() => ({MORE_LABELS})().includes("Broken page item")')
                page.get_by_role('menuitem', name='Broken page item').click()
                page.wait_for_function('() => window.__calls.includes("broken")')
                assert any('sequence-header' in warning and 'broken on purpose' in warning for warning in warnings), warnings
                open_more()
                page.wait_for_function(f'() => ({MORE_LABELS})().includes("Count words")')
                page.keyboard.press('Escape')
                page.wait_for_selector('#lsg-more-menu[hidden]', state='attached')
                results['page_menu_item_error_contained'] = True

                # A zoomed view shows no page items, the plugins' included.
                page.locator('main li[data-lsg-line="3"]').first.click(position={'x': 40, 'y': 10})
                page.wait_for_selector('.lsg-live-editor')
                mac = page.evaluate('() => /mac/i.test(navigator.userAgentData?.platform ?? navigator.platform ?? "")')
                page.keyboard.press('Meta+Period' if mac else 'Alt+ArrowRight')
                page.wait_for_function('() => location.hash.startsWith("#live-zoom/")')
                page.keyboard.press('Escape')
                open_more()
                page.wait_for_timeout(200)  # fixed-wait: the items relabel on the server's answer, which no event marks
                labels = page.evaluate(MORE_LABELS)
                assert 'Count words' not in labels and 'Make public' not in labels, labels
                results['page_menu_item_absent_zoomed'] = True
                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()


# Hands its host to the page, so the test can show and close messages.
MESSENGER = "export default { id: 'sequence-header', apiVersion: 1, setup(host) { window.__host = host; } };"

TOASTS = '''() => [...document.querySelectorAll('.lsg-live-notices .lsg-live-toast')]
  .map((toast) => [toast.dataset.status, toast.getAttribute('role'), toast.querySelector('p').textContent])'''


def messages(lsg, results):
    """A plugin's host.showMsg shows a notice at the top right that closes as Logseq's does,
    host.closeMsg closes it, and content is always text."""
    text = '- first\n'
    cache = Path.home() / '.cache' / 'lsg-tests'
    cache.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='lsg-live-messages-', dir=cache) as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text(CONFIG)
        (garden / 'pages' / 'Fruit.md').write_text(text)
        uri = (garden / 'pages' / 'Fruit.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, text)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch()
                page = browser.new_page()
                errors = []
                page.on('pageerror', lambda error: errors.append(str(error)))
                def host_module(route):
                    body = route.fetch().text().replace('"on-demand"', '"after-load"')
                    route.fulfill(body=body, content_type='text/javascript')
                page.route('**/lsg-host-*.mjs', host_module)
                page.route('**/plugins/page-maturity/page-maturity.mjs',
                           lambda route: route.fulfill(body="export default { id: 'page-maturity', apiVersion: 1, setup() {} };",
                                                       content_type='text/javascript'))
                page.route('**/plugins/sequence-header/sequence-header.mjs',
                           lambda route: route.fulfill(body=MESSENGER, content_type='text/javascript'))
                page.goto(answer['result']['url'], wait_until='load')
                page.wait_for_function('window.__host')

                # A success message shows at the top right, answers with a key and closes after
                # 2 seconds.
                key = page.evaluate('() => window.__host.showMsg("Copied 3 blocks")')
                assert isinstance(key, str) and key, key
                assert page.evaluate(TOASTS) == [['success', 'status', 'Copied 3 blocks']], page.evaluate(TOASTS)
                box = page.locator('.lsg-live-toast').bounding_box()
                width = page.evaluate('innerWidth')
                assert box['y'] < 40 and width - (box['x'] + box['width']) < 40, (box, width)
                page.wait_for_function('() => !document.querySelector(".lsg-live-toast")', timeout=4000)
                results['message_closes_itself'] = True

                # An error stays until the person closes it, and a timeout of 0 keeps a notice.
                page.evaluate('() => { window.__host.showMsg("No tasks found", "error"); window.__host.showMsg("Syncing", "warning", { timeout: 0 }); }')
                page.wait_for_timeout(2500)  # fixed-wait: checks that neither notice closes by itself
                assert page.evaluate(TOASTS) == [['error', 'alert', 'No tasks found'], ['warning', 'status', 'Syncing']], page.evaluate(TOASTS)
                page.locator('.lsg-live-toast', has_text='No tasks found').get_by_role('button', name='Close').click()
                assert page.evaluate(TOASTS) == [['warning', 'status', 'Syncing']], page.evaluate(TOASTS)
                results['message_error_stays'] = True

                # A key replaces its notice, and closeMsg closes it.
                keys = page.evaluate('''async () => [
                  await window.__host.showMsg("Syncing 1 of 3", "success", { key: "sync", timeout: 0 }),
                  await window.__host.showMsg("Syncing 2 of 3", "success", { key: "sync", timeout: 0 })]''')
                assert keys == ['sync', 'sync'], keys
                assert [toast[2] for toast in page.evaluate(TOASTS)] == ['Syncing', 'Syncing 2 of 3'], page.evaluate(TOASTS)
                page.get_by_role('button', name='Clear all').wait_for()
                page.evaluate('() => window.__host.closeMsg("sync")')
                assert [toast[2] for toast in page.evaluate(TOASTS)] == ['Syncing'], page.evaluate(TOASTS)
                assert page.get_by_role('button', name='Clear all').count() == 0
                results['message_key_replaces_and_closes'] = True

                # Content is text: markup and Hiccup show as written.
                page.evaluate('() => { window.__host.showMsg("<b>bold</b>", "error"); window.__host.showMsg(\'[:p "hello"]\', "error"); }')
                shown = [toast[2] for toast in page.evaluate(TOASTS)]
                assert shown[-2:] == ['<b>bold</b>', '[:p "hello"]'], shown
                assert page.locator('.lsg-live-toast-text b').count() == 0
                page.get_by_role('button', name='Clear all').click()
                assert page.evaluate(TOASTS) == [], page.evaluate(TOASTS)
                results['message_is_text'] = True
                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()

def other_pages(lsg, results):
    """A plugin reads another page and its blocks, with the other page's unsaved text, and edits
    a block of the open page by the name its tree gives."""
    text = '- first\n- second\n'
    project = 'status:: active\n\n- Tasks\n\t- TODO Write the plan\n'
    with tempfile.TemporaryDirectory(prefix='lsg-live-pages-') as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text(CONFIG)
        (garden / 'pages' / 'Fruit.md').write_text(text)
        (garden / 'pages' / 'Project Alpha.md').write_text(project)
        uri = (garden / 'pages' / 'Fruit.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open((garden / 'pages' / 'Project Alpha.md').as_uri(), project.replace('TODO Write', 'DOING Write'))
        neovim.open(uri, text)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch()
                page = browser.new_page()
                errors = []
                page.on('pageerror', lambda error: errors.append(str(error)))
                def host_module(route):
                    body = route.fetch().text().replace('"on-demand"', '"after-load"')
                    route.fulfill(body=body, content_type='text/javascript')
                page.route('**/lsg-host-*.mjs', host_module)
                page.route('**/plugins/page-maturity/page-maturity.mjs',
                           lambda route: route.fulfill(body="export default { id: 'page-maturity', apiVersion: 1, setup() {} };",
                                                       content_type='text/javascript'))
                page.route('**/plugins/sequence-header/sequence-header.mjs',
                           lambda route: route.fulfill(body=LISTENER, content_type='text/javascript'))
                page.goto(answer['result']['url'], wait_until='load')
                page.wait_for_function('window.__host')

                found = page.evaluate('() => window.__host.getPage("PROJECT ALPHA")')
                assert found['originalName'] == 'Project Alpha' and found['properties'] == {'status': 'active'}, found
                assert page.evaluate('() => window.__host.getPage("project alpha").then(Object.isFrozen)'), 'frozen'
                tree = page.evaluate('() => window.__host.getPageBlocksTree("project alpha")')
                assert tree[1]['children'][0]['content'] == 'DOING Write the plan', tree
                assert tree[1]['children'][0]['block'] == {'uuid': None, 'line': None, 'version': None}, tree
                missing = page.evaluate('() => Promise.all([window.__host.getPage("nobody"), window.__host.getPageBlocksTree(42)])')
                assert missing == [None, None], missing
                results['other_page_read'] = True

                edited = page.evaluate('''async () => {
                  const [, second] = await window.__host.getPageBlocksTree("Fruit");
                  return window.__host.edit({ block: second.block, content: second.content + '!' });
                }''')
                assert edited['landed'], edited
                assert neovim.text == '- first\n- second!\n', neovim.text
                results['open_page_tree_edits'] = True

                # The current page is the page shown, as host.getPage gives it, and nothing is
                # edited or selected yet.
                page.wait_for_function('() => document.querySelector("main").textContent.includes("second!")')
                shown = page.evaluate('() => Promise.all([window.__host.currentPage(), window.__host.currentBlock(), window.__host.selectedBlocks()])')
                assert shown[0]['name'] == 'fruit' and shown[1:] == [None, None], shown
                results['current_page_shown'] = True

                # Blocks selected with Shift and a click come back in page order, and the
                # current block is the first of them, as in Logseq.
                lines = lambda blocks: [block['line'] for block in blocks]
                for line in ('2', '1'):
                    page.locator(f'main li[data-lsg-line="{line}"]').first.click(position={'x': 200, 'y': 8}, modifiers=['Shift'])
                page.wait_for_function('() => document.querySelectorAll("main li.selected").length === 2')
                selected = page.evaluate('() => Promise.all([window.__host.selectedBlocks(), window.__host.currentBlock()])')
                assert lines(selected[0]) == [1, 2] and selected[1]['line'] == 1, selected
                page.keyboard.press('Escape')
                page.wait_for_function('() => !document.querySelector("main li.selected")')
                results['current_selected_blocks'] = True

                # The block being edited is the current block, and host.text reads it; zooming
                # into it makes it the current page.
                page.locator('main li[data-lsg-line="2"]').first.click(position={'x': 40, 'y': 10})
                page.wait_for_selector('.lsg-live-editor')
                editing = page.evaluate('() => window.__host.currentBlock()')
                assert editing['line'] == 2, editing
                assert page.evaluate('(name) => window.__host.text(name)', editing)['content'] == 'second!'
                mac = page.evaluate("() => /mac/i.test(navigator.platform)")
                page.keyboard.press('Meta+Period' if mac else 'Alt+ArrowRight')
                page.wait_for_selector('.lsg-zoom-root')
                zoomed = page.evaluate('() => window.__host.currentPage()')
                assert zoomed['line'] == 2 and 'name' not in zoomed, zoomed
                results['current_block_editing_and_zoom'] = True
                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()


def create_pages(lsg, results):
    """A plugin makes a page: an existing name answers with its page, properties give the new
    page the file Logseq writes, and with redirect the browser goes to the new page."""
    text = '- first\n'
    with tempfile.TemporaryDirectory(prefix='lsg-live-create-') as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text(CONFIG)
        (garden / 'pages' / 'Fruit.md').write_text(text)
        uri = (garden / 'pages' / 'Fruit.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, text)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch()
                page = browser.new_page()
                errors = []
                page.on('pageerror', lambda error: errors.append(str(error)))
                def host_module(route):
                    body = route.fetch().text().replace('"on-demand"', '"after-load"')
                    route.fulfill(body=body, content_type='text/javascript')
                page.route('**/lsg-host-*.mjs', host_module)
                page.route('**/plugins/page-maturity/page-maturity.mjs',
                           lambda route: route.fulfill(body="export default { id: 'page-maturity', apiVersion: 1, setup() {} };",
                                                       content_type='text/javascript'))
                page.route('**/plugins/sequence-header/sequence-header.mjs',
                           lambda route: route.fulfill(body=LISTENER, content_type='text/javascript'))
                page.goto(answer['result']['url'], wait_until='load')
                page.wait_for_function('window.__host')

                existing = page.evaluate('() => window.__host.createPage("FRUIT", { a: "b" })')
                assert existing['name'] == 'fruit' and existing['file'] == {'path': 'pages/Fruit.md'}, existing
                assert (garden / 'pages' / 'Fruit.md').read_text() == text
                results['create_page_existing'] = True

                made = page.evaluate('() => window.__host.createPage("Book", { author: "Ann" }, { redirect: false })')
                assert made['name'] == 'book' and made['properties'] == {'author': 'Ann'}, made
                assert (garden / 'pages' / 'Book.md').read_text() == 'author:: Ann\n'
                assert page.evaluate('() => location.pathname') == '/Fruit/', page.url
                results['create_page_writes_file'] = True

                before = page.url
                made = page.evaluate('() => window.__host.createPage("Meeting", { date: "today" })')
                assert made['name'] == 'meeting', made
                page.wait_for_url(lambda url: url != before)
                page.wait_for_function('() => location.pathname === "/Meeting/" && document.querySelector("main h1")?.textContent.includes("Meeting")')
                results['create_page_redirects'] = True
                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()


if __name__ == '__main__':
    main()
