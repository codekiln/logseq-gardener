#!/usr/bin/env -S uv run --quiet --script
#MISE description="Verify in Chromium that Mod+Shift+P opens the live web view's command palette and runs its commands, as Logseq does"
#USAGE flag "--binary <path>" help="lsg binary to run (default: a debug build of this checkout)"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Check the live web view's command palette, with `lsg lsp` and Chromium.

The script plays Neovim with the stand-in from `plugin-browser-test.py`. The checks follow the
scenarios of the requirement `Find and run commands in a palette with Mod+Shift+P`: the palette
lists only the commands that act where it opened, in Logseq's order; typing finds a command by
part of its name with its key; Enter and a click run the command on the page, the edited block
or the selection; Escape returns to the editor with nothing sent; a click outside closes the palette and the editor; and `Mod+Shift+P` closes the
palette again. A second page checks the requirement `A plugin's commands in the command
palette`: a plugin's command is found and run from the editor, the selection and its key, and a
key the view or another plugin has stays unbound. Prints one JSON line of results.
"""
import argparse
import importlib.util
import json
from pathlib import Path
import tempfile

from playwright.sync_api import sync_playwright, expect

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('plugin_browser_test', HERE / 'plugin-browser-test.py')
shared = importlib.util.module_from_spec(spec)
spec.loader.exec_module(shared)
Neovim, parity = shared.Neovim, shared.parity

TEXT = '- a\n\t- b\n- buy milk\n- c\n- d\n'

NAMES = '() => [...document.querySelectorAll(".lsg-live-palette li")].map(li => li.querySelector(".lsg-live-palette-name").textContent)'
KEYS = '() => [...document.querySelectorAll(".lsg-live-palette li")].map(li => li.querySelector(".lsg-live-palette-key").textContent)'
EDITING = ('() => document.activeElement?.classList.contains("lsg-live-editor")'
           ' && !document.activeElement.readOnly && document.activeElement.closest("li").dataset.lsgLine')


def line_of(text, name):
    """The line, from 1, of the block of `text` that starts with `name`."""
    for number, line in enumerate(text.splitlines(), 1):
        if line.strip().startswith('- ' + name):
            return number
    raise AssertionError((name, text))


def wait_edits(page, neovim, edits):
    """Wait until the stand-in Neovim has applied `edits` edits."""
    neovim.wait_edits(page, edits)


def open_palette(page, query=''):
    page.keyboard.press('ControlOrMeta+Shift+P')
    page.wait_for_selector('.lsg-live-palette input')
    assert page.evaluate('() => document.activeElement?.classList.contains("lsg-live-palette-input")')
    if query:
        page.keyboard.type(query)


def open_editor(page, line):
    """Click the block at `line` and put the editor's caret at the end."""
    page.locator(f'li[data-lsg-line="{line}"]').first.click(position={'x': 40, 'y': 10})
    page.wait_for_function(f'() => document.activeElement?.closest("li")?.dataset.lsgLine === "{line}"')
    page.evaluate('() => { const e = document.activeElement; e.setSelectionRange(e.value.length, e.value.length); }')


# Stands in for sequence-header and page-maturity: each adds palette commands. page-maturity
# asks for a key sequence-header already has, and sequence-header for a key the view uses.
PLUGIN_COMMANDS = '''export default { id: 'sequence-header', apiVersion: 1, setup(host) {
  window.__host = host;
  window.__calls = [];
  host.registerCommandPalette({ key: 'stamp', label: 'Stamp the block', keybinding: { binding: 'mod+shift+e' } }, async (event) => {
    window.__calls.push(event);
    if (!event.block) return;
    const read = await host.text(event.block);
    window.__edit = await host.edit({ block: read.block, content: read.content + ' stamped' });
  });
  host.registerCommandPalette({ key: 'taken', label: 'Takes a view key', keybinding: { binding: 'mod+enter' } }, () => window.__calls.push('taken'));
  host.registerCommandPalette({ key: 'broken', label: 'Broken palette command' }, () => { throw new Error('broken on purpose'); });
  host.registerCommandPalette({ key: 'gone', label: 'Gone command' }, () => {})();
  // Keys with no palette entry, as Logseq's registerCommandShortcut binds them.
  window.__shortcuts = [];
  host.registerCommandShortcut('mod+shift+y', (event) => window.__shortcuts.push(event), { label: 'Hidden shortcut' });
  host.registerCommandShortcut({ mode: 'editing', binding: 'mod+shift+u' }, (event) => window.__shortcuts.push(event), { key: 'edit-key' });
  host.registerCommandShortcut('mod+shift+w', () => window.__shortcuts.push('window key'));
  host.registerCommandShortcut('mod+shift+k', () => window.__shortcuts.push('removed'))();
} };'''
# It registers once sequence-header has, since the two plugins load in either order.
SECOND = '''export default { id: 'page-maturity', apiVersion: 1, setup(host) {
  const register = () => window.__host
    ? host.registerCommandPalette({ key: 'edit-only', label: 'Only while editing', keybinding: { mode: 'editing', binding: 'mod+shift+e' } }, () => window.__calls.push('second'))
    : setTimeout(register, 10);
  register();
} };'''


def plugin_commands(lsg, results, cache):
    """A plugin's palette commands: listed, run from the editor, the selection and a key."""
    text = '- first\n- second\n- third\n'
    with sync_playwright() as playwright, tempfile.TemporaryDirectory(prefix='lsg-live-plugin-palette-', dir=cache) as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text(shared.CONFIG)
        (garden / 'pages' / 'Fruit.md').write_text(text)
        uri = (garden / 'pages' / 'Fruit.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, text)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            browser = playwright.chromium.launch()
            page = browser.new_page(viewport={'width': 800, 'height': 900})
            errors, warnings = [], []
            page.on('pageerror', lambda error: errors.append(str(error)))
            page.on('console', lambda message: message.type == 'warning' and warnings.append(message.text))

            def host_module(route):
                body = route.fetch().text().replace('"on-demand"', '"after-load"')
                route.fulfill(body=body, content_type='text/javascript')
            page.route('**/lsg-host-*.mjs', host_module)
            page.route('**/plugins/sequence-header/sequence-header.mjs',
                       lambda route: route.fulfill(body=PLUGIN_COMMANDS, content_type='text/javascript'))
            page.route('**/plugins/page-maturity/page-maturity.mjs',
                       lambda route: route.fulfill(body=SECOND, content_type='text/javascript'))
            page.goto(answer['result']['url'], wait_until='load')
            page.wait_for_function('window.__host')
            page.wait_for_function('window.logseqGardenerLiveHost.palette().length === 6')
            mac = page.evaluate('() => /mac/i.test(navigator.userAgentData?.platform ?? navigator.platform ?? "")')
            mod = 'Cmd' if mac else 'Ctrl'

            # On the page, the plugin's commands come first, as Logseq sorts `plugin.` ids, with
            # their keys; a removed command and one for editing only stay out.
            open_palette(page)
            names, keys = page.evaluate(NAMES), page.evaluate(KEYS)
            assert names[:3] == ['Takes a view key', 'Stamp the block', 'Broken palette command'], names
            assert keys[:3] == ['', f'{mod}+Shift+E', ''], keys
            assert 'Gone command' not in names and 'Only while editing' not in names, names
            page.keyboard.type('stamp')
            assert page.evaluate(NAMES)[0] == 'Stamp the block', page.evaluate(NAMES)
            page.keyboard.press('Enter')
            page.wait_for_function('() => window.__calls.length === 1')
            assert page.evaluate('window.__calls') == [{'key': 'stamp', 'label': 'Stamp the block', 'block': None, 'blocks': []}]
            results['plugin_command_runs_on_the_page'] = True

            # A key the view uses and a key another plugin took stay unbound, with a warning.
            assert any('sequence-header' in w and 'Takes a view key' in w for w in warnings), warnings
            assert any('page-maturity' in w and 'Only while editing' in w for w in warnings), warnings
            results['taken_keys_stay_unbound'] = True

            # From the block editor, the command saves the block, opens the editor again, then runs with the
            # saved block's name, and the plugin's edit lands unsaved.
            open_editor(page, 2)
            page.keyboard.type(' now')
            open_palette(page, 'stamp')
            page.keyboard.press('Enter')
            page.wait_for_function('() => window.__edit')
            assert page.evaluate('window.__edit')['landed'], page.evaluate('window.__edit')
            assert neovim.text == '- first\n- second now stamped\n- third\n', neovim.text
            call = page.evaluate('window.__calls[1]')
            assert call['block']['line'] == 2 and call['blocks'] == [], call
            results['plugin_command_runs_from_the_editor'] = True

            # Its key runs it from the editor too; Mod+Enter still rotates the task marker.
            page.wait_for_function('() => document.querySelector("main").textContent.includes("now stamped")')
            page.evaluate('window.__edit = null')
            open_editor(page, 1)
            page.keyboard.press('ControlOrMeta+Shift+KeyE')
            page.wait_for_function('() => window.__edit')
            assert neovim.text == '- first stamped\n- second now stamped\n- third\n', neovim.text
            calls_before = len(page.evaluate('window.__calls'))
            page.wait_for_function('() => document.querySelector("main").textContent.includes("first stamped")')
            open_editor(page, 3)
            page.keyboard.press('ControlOrMeta+Enter')
            page.wait_for_function('() => /^(LATER|TODO) third/.test(document.activeElement?.value ?? "")')
            assert len(page.evaluate('window.__calls')) == calls_before, page.evaluate('window.__calls')
            # A letter without Mod or Ctrl types in the editor, though a plugin may ask for it.
            page.keyboard.type('e')
            page.wait_for_function('() => (document.activeElement?.value ?? "").endsWith("e")')
            page.keyboard.press('Escape')
            page.wait_for_function('() => !document.querySelector(".lsg-live-editor")')
            results['plugin_key_runs_and_view_keys_stay'] = True

            # On a selection, the callback gets the selected blocks' names in page order, and
            # the selection stays.
            page.wait_for_selector('li.selected')
            page.keyboard.press('Shift+ArrowUp')
            page.wait_for_function('() => document.querySelectorAll("li.selected").length === 2')
            before = len(page.evaluate('window.__calls'))
            open_palette(page, 'stamp')
            page.keyboard.press('Enter')
            page.wait_for_function(f'() => window.__calls.length === {before + 1}')
            call = page.evaluate('window.__calls.at(-1)')
            assert call['block'] is None and [b['line'] for b in call['blocks']] == [2, 3], call
            assert page.evaluate('document.querySelectorAll("li.selected").length') == 2
            results['plugin_command_runs_on_the_selection'] = True

            # A callback that throws is logged under the plugin's id, and the palette keeps working.
            open_palette(page, 'broken')
            page.keyboard.press('Enter')
            page.wait_for_function('() => !document.querySelector(".lsg-live-palette")')
            expect(page.locator('li.selected')).to_have_count(2)
            page.wait_for_timeout(200)  # fixed-wait: the thrown error is logged after the callback's microtask
            assert any('sequence-header' in w and 'broken on purpose' in w for w in warnings), warnings
            open_palette(page)
            page.keyboard.press('Escape')
            results['plugin_command_error_contained'] = True

            # A shortcut runs from its key where its mode lets it, and the palette doesn't list it.
            open_palette(page, 'hidden')
            assert 'Hidden shortcut' not in page.evaluate(NAMES), page.evaluate(NAMES)
            page.keyboard.press('Escape')
            page.wait_for_function('() => !document.querySelector(".lsg-live-palette")')
            page.keyboard.press('ControlOrMeta+Shift+KeyY')
            page.wait_for_function('() => window.__shortcuts.length === 1')
            call = page.evaluate('window.__shortcuts[0]')
            assert call['key'] == '$shortcut$mod_shift_y' and call['label'] == 'Hidden shortcut', call
            assert call['block'] is None and [b['line'] for b in call['blocks']] == [2, 3], call
            page.keyboard.press('ControlOrMeta+Shift+KeyU')
            page.keyboard.press('ControlOrMeta+Shift+KeyK')
            page.wait_for_timeout(200)  # fixed-wait: a key that runs nothing leaves no event to wait for
            assert page.evaluate('window.__shortcuts.length') == 1, page.evaluate('window.__shortcuts')
            open_editor(page, 1)
            page.keyboard.press('ControlOrMeta+Shift+KeyU')
            page.wait_for_function('() => window.__shortcuts.length === 2')
            call = page.evaluate('window.__shortcuts[1]')
            assert call['key'] == 'edit-key' and call['block']['line'] == 1, call
            assert any('sequence-header' in w and 'mod+shift+w' in w for w in warnings), warnings
            results['plugin_shortcut_runs_without_a_palette_entry'] = True

            assert not errors, errors
            assert (garden / 'pages' / 'Fruit.md').read_text() == text, 'the file stays unsaved'
            browser.close()
        finally:
            neovim.stop()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, help='lsg binary to run (default: a debug build of this checkout)')
    args = parser.parse_args()
    lsg = args.binary or parity.debug_lsg()
    parity.install_chromium()
    results = {}

    # Under ~/.cache, not the RAM-backed temporary folder.
    cache = Path.home() / '.cache' / 'lsg-tests'
    cache.mkdir(parents=True, exist_ok=True)
    with sync_playwright() as playwright, tempfile.TemporaryDirectory(prefix='lsg-live-palette-', dir=cache) as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text('{:file/name-format :triple-lowbar :feature/enable-timetracking? false}\n')
        (garden / 'pages' / 'Palette.md').write_text(TEXT)
        uri = (garden / 'pages' / 'Palette.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, TEXT)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            browser = playwright.chromium.launch()
            page = browser.new_page(viewport={'width': 800, 'height': 900})
            errors = []
            page.on('pageerror', lambda error: errors.append(str(error)))
            page.goto(answer['result']['url'], wait_until='load')
            page.wait_for_selector('li[data-lsg-line="1"]')
            mac = page.evaluate('() => /mac/i.test(navigator.userAgentData?.platform ?? navigator.platform ?? "")')
            mod = 'Cmd' if mac else 'Ctrl'

            # With nothing edited or selected, the palette lists the page's commands in the
            # reverse order of their Logseq ids.
            open_palette(page)
            names = page.evaluate(NAMES)
            assert names == ['Go to tomorrow', 'Go to previous journal', 'Go to next journal',
                             'Undo', 'Toggle open blocks (collapse or expand all blocks)', 'Select all blocks', 'Redo', 'Expand', 'Collapse'], names
            results['page_lists_its_commands'] = True

            # Mod+Shift+P closes the palette again.
            page.keyboard.press('ControlOrMeta+Shift+P')
            page.wait_for_selector('.lsg-live-palette', state='detached')
            results['mod_shift_p_toggles'] = True

            # Enter runs the command the query finds first, and a click runs one too.
            open_palette(page, 'toggle')
            assert page.evaluate(NAMES)[0].startswith('Toggle open blocks'), page.evaluate(NAMES)
            assert page.evaluate(KEYS)[0] == 't o', page.evaluate(KEYS)
            page.keyboard.press('Enter')
            page.wait_for_selector('.lsg-live-palette', state='detached')
            wait_edits(page, neovim, 1)
            assert neovim.text == '- a\n  collapsed:: true\n\t- b\n- buy milk\n- c\n- d\n', neovim.text
            open_palette(page, 'toggle')
            page.locator('.lsg-live-palette li').first.click()
            wait_edits(page, neovim, 2)
            assert neovim.text == TEXT, neovim.text
            results['enter_and_click_run_on_the_page'] = True

            # In the block editor, typing finds a command with its key, and Enter runs it on the
            # block with the typed text, and the editor opens again on the block.
            line = line_of(neovim.text, 'buy milk')
            open_editor(page, line)
            page.keyboard.type(' now')
            open_palette(page, 'rotate')
            assert page.evaluate(NAMES)[0] == 'Rotate the TODO state', page.evaluate(NAMES)
            assert page.evaluate(KEYS)[0] == f'{mod}+Enter', page.evaluate(KEYS)
            page.keyboard.press('Enter')
            wait_edits(page, neovim, 3)
            assert '\n- LATER buy milk now\n' in neovim.text, neovim.text
            page.wait_for_function(f'() => ({EDITING})() === "{line}"')
            results['editor_runs_with_its_text'] = True

            # Escape closes the palette and gives the editor its focus, text and caret back.
            page.evaluate('() => document.activeElement.setSelectionRange(2, 2)')
            before = page.evaluate('() => document.activeElement.value')
            open_palette(page, 'col')
            page.keyboard.press('Escape')
            page.wait_for_selector('.lsg-live-palette', state='detached')
            where = page.evaluate('() => [document.activeElement.className, document.activeElement.value, document.activeElement.selectionStart]')
            assert where == ['lsg-live-editor', before, 2], where
            page.wait_for_timeout(300)  # fixed-wait: checks that Escape sends nothing, which no event marks
            assert neovim.edits == 3, neovim.edits
            results['escape_returns_to_the_editor'] = True

            # A click outside the palette closes it, and the editor saves its text and closes,
            # as the click would have done without the palette.
            page.evaluate('() => { const e = document.activeElement; e.setSelectionRange(e.value.length, e.value.length); }')
            page.keyboard.type('!')
            open_palette(page)
            page.mouse.click(780, 880)
            page.wait_for_selector('.lsg-live-palette', state='detached')
            wait_edits(page, neovim, 4)
            assert '\n- LATER buy milk now!\n' in neovim.text, neovim.text
            page.wait_for_selector('.lsg-live-editor', state='detached')
            results['click_outside_saves_and_closes'] = True

            # With blocks selected, the palette lists the selection's commands, and a command
            # runs on every selected block, which stay selected.
            open_editor(page, line)
            page.keyboard.press('Escape')
            page.wait_for_selector('li.selected')
            page.keyboard.press('Shift+ArrowDown')
            page.wait_for_function('() => document.querySelectorAll("li.selected").length === 2')
            open_palette(page)
            names = page.evaluate(NAMES)
            assert 'Edit selected block' in names and 'HTML Link' not in names, names
            page.keyboard.type('indent')
            assert page.evaluate(NAMES) == ['Indent block'], page.evaluate(NAMES)
            page.keyboard.press('Enter')
            wait_edits(page, neovim, 5)
            assert neovim.text == '- a\n\t- b\n\t- LATER buy milk now!\n\t- c\n- d\n', neovim.text
            page.wait_for_function('() => document.querySelectorAll("li.selected").length === 2')
            results['selection_runs_and_stays'] = True

            assert not errors, errors
            assert (garden / 'pages' / 'Palette.md').read_text() == TEXT, 'the file stays unsaved'
            browser.close()
        finally:
            neovim.stop()
    plugin_commands(lsg, results, cache)
    print(json.dumps(results))


if __name__ == '__main__':
    main()
