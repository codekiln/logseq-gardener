#!/usr/bin/env -S uv run --quiet --script
#MISE description="Verify in Chromium that Logseq's Mod keys bold, italicize, highlight, strike and link text in the live web view's block editor"
#USAGE flag "--binary <path>" help="lsg binary to run (default: a debug build of this checkout)"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Check the formatting keys in the live web view's block editor, with `lsg lsp` and Chromium.

The script plays Neovim with the stand-in from `plugin-browser-test.py`: it starts `lsg lsp`,
opens a page, starts the live view and applies each edit the browser sends. The checks follow
the scenarios of the requirement `Format text with Logseq's keys in the block editor`: each
marker wraps a selection, spaces stay outside the markers, a second press removes them, empty
markers go around the caret, Mod+L writes each kind of link, and the text reaches Neovim when
the person leaves the block. Prints one JSON line of results.
"""
import argparse
import importlib.util
import json
from pathlib import Path
import tempfile

from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('plugin_browser_test', HERE / 'plugin-browser-test.py')
shared = importlib.util.module_from_spec(spec)
spec.loader.exec_module(shared)
Neovim, parity = shared.Neovim, shared.parity
from browser_waits import wait_until  # noqa: E402  (on the path that plugin-browser-test.py sets)

TEXT = '- make this bold\n- second\n'

STATE = '''() => {
  const editor = document.activeElement;
  if (!editor?.classList.contains('lsg-live-editor')) return null;
  return { value: editor.value, start: editor.selectionStart, end: editor.selectionEnd };
}'''


def open_editor(page, line):
    page.locator(f'li[data-lsg-line="{line}"]').first.click(position={'x': 40, 'y': 10})
    page.wait_for_function(f'() => document.activeElement?.closest("li")?.dataset.lsgLine === "{line}"')


def put(page, value, start, end):
    """Give the editor `value` with the selection from `start` to `end`."""
    page.evaluate('''([value, start, end]) => {
      const editor = document.activeElement;
      editor.value = value;
      editor.setSelectionRange(start, end);
    }''', [value, start, end])


def press(page, value, start, end, key):
    put(page, value, start, end)
    page.keyboard.press(key)
    return page.evaluate(STATE)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, help='lsg binary to run (default: a debug build of this checkout)')
    args = parser.parse_args()
    lsg = args.binary or parity.debug_lsg()
    parity.install_chromium()
    results = {}
    with tempfile.TemporaryDirectory(prefix='lsg-live-format-') as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text('{:file/name-format :triple-lowbar}\n')
        (garden / 'pages' / 'Format.md').write_text(TEXT)
        uri = (garden / 'pages' / 'Format.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, TEXT)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch()
                page = browser.new_page()
                errors = []
                page.on('pageerror', lambda error: errors.append(str(error)))
                page.goto(answer['result']['url'], wait_until='load')
                # Chromium in Playwright reports its platform, so ControlOrMeta is the page's Mod.
                mod = 'ControlOrMeta'

                open_editor(page, 1)
                # Bold a selection: the caret lands after the text, before the closing marker.
                state = press(page, 'make this bold', 5, 9, f'{mod}+b')
                assert state == {'value': 'make **this** bold', 'start': 11, 'end': 11}, state
                results['bold_selection'] = True

                # A second press on the same text removes the markers and selects the text.
                state = press(page, 'make **this** bold', 7, 11, f'{mod}+b')
                assert state == {'value': 'make this bold', 'start': 5, 'end': 9}, state
                results['second_press_unwraps'] = True

                # Each marker.
                for key, marker in [(f'{mod}+i', '*'), (f'{mod}+Shift+h', '=='), (f'{mod}+Shift+s', '~~')]:
                    state = press(page, 'make this bold', 5, 9, key)
                    assert state['value'] == f'make {marker}this{marker} bold', (key, state)
                results['each_marker'] = True

                # Spaces at the selection's ends stay outside the markers.
                state = press(page, 'a word here', 2, 7, f'{mod}+b')
                assert state['value'] == 'a **word** here', state
                results['spaces_outside'] = True

                # Empty markers go around the caret, and a second press removes them.
                state = press(page, 'ab', 1, 1, f'{mod}+b')
                assert state == {'value': 'a****b', 'start': 3, 'end': 3}, state
                page.keyboard.press(f'{mod}+b')
                state = page.evaluate(STATE)
                assert state == {'value': 'ab', 'start': 1, 'end': 1}, state
                results['empty_markers'] = True

                # Mod+L: selected text, a selected URL, and no selection.
                state = press(page, 'see docs', 4, 8, f'{mod}+l')
                assert state == {'value': 'see [docs]()', 'start': 11, 'end': 11}, state
                state = press(page, 'https://logseq.com', 0, 18, f'{mod}+l')
                assert state == {'value': '[](https://logseq.com)', 'start': 1, 'end': 1}, state
                state = press(page, '[[a]] and [[b]]', 0, 15, f'{mod}+l')
                assert state == {'value': '[[[a]] and [[b]]]()', 'start': 18, 'end': 18}, state
                state = press(page, 'x ', 2, 2, f'{mod}+l')
                assert state == {'value': 'x []()', 'start': 3, 'end': 3}, state
                results['links'] = True

                # Nothing reaches Neovim until the person leaves the block; then the text does.
                assert neovim.edits == 0, neovim.edits
                state = press(page, 'make this bold', 5, 9, f'{mod}+b')
                page.keyboard.press('Escape')
                wait_until(page, lambda: neovim.edits == 1, f'one edit: {neovim.edits}')
                assert neovim.text == '- make **this** bold\n- second\n', neovim.text
                assert (garden / 'pages' / 'Format.md').read_text() == TEXT, 'the file stays unsaved'
                results['reaches_neovim_on_leave'] = True

                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()
    print(json.dumps(results))


if __name__ == '__main__':
    main()
