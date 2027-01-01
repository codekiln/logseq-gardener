#!/usr/bin/env -S uv run --quiet --script
#MISE description="Verify in Chromium that Up and Down move the live web view's block editor between blocks, and a pasted outline becomes blocks, as Logseq does"
#USAGE flag "--binary <path>" help="lsg binary to run (default: a debug build of this checkout)"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Check Up and Down in the live web view's block editor, with `lsg lsp` and Chromium.

The script plays Neovim with the stand-in from `plugin-browser-test.py`: it starts `lsg lsp`,
opens a page, starts the live view and applies each edit the browser sends. The checks follow
the scenarios of the requirement `Move to the block above or below from the block editor`:
Up keeps the caret's column on the last line of the block above, Down sends typed text and
opens the block below, Neovim's cursor follows, a folded block's children are skipped, Down leaves a block before its
collapsed:: line, a row inside a wrapped line
moves the caret, the first and last blocks keep the editor, and a selection collapses. It also
checks the requirement `Paste blocks in the block editor`: a pasted outline lands as nested
blocks in one edit, and a pasted line sends nothing. Prints one JSON line of results.
"""
import argparse
import importlib.util
import json
from pathlib import Path
import sys
import tempfile

from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('plugin_browser_test', HERE / 'plugin-browser-test.py')
shared = importlib.util.module_from_spec(spec)
spec.loader.exec_module(shared)
Neovim, parity = shared.Neovim, shared.parity
from browser_waits import wait_until  # noqa: E402  (on the path that plugin-browser-test.py sets)

LONG = ' '.join(['word'] * 80)
# The blocks' lines, from 1: first line 1, second 3, a 4, a1 6, b 7, b1 8, the long block 9, last 10.
TEXT = ('- first line\n  more\n- second\n- a\n  collapsed:: true\n\t- a1\n- b\n\t- b1\n'
        f'- {LONG}\n- last\n  id:: 6512a0f4-0000-4000-8000-0000000000bb\n')

# Where the editor is: the line of its block, its caret and its selection's end.
WHERE = '''() => {
  const editor = document.activeElement;
  if (!editor?.classList.contains('lsg-live-editor')) return null;
  return { line: Number(editor.closest('li').dataset.lsgLine), start: editor.selectionStart,
           end: editor.selectionEnd, value: editor.value };
}'''


def open_editor(page, line, caret):
    """Click the block at `line` and put the editor's caret at `caret`, or at the end."""
    page.locator(f'li[data-lsg-line="{line}"]').first.click(position={'x': 40, 'y': 10})
    page.wait_for_function(f'() => document.activeElement?.closest("li")?.dataset.lsgLine === "{line}"')
    page.evaluate('''(caret) => {
      const editor = document.activeElement;
      const at = caret ?? editor.value.length;
      editor.setSelectionRange(at, at);
    }''', caret)


def wait_editor(page, line):
    page.wait_for_function(
        f'() => document.activeElement?.classList.contains("lsg-live-editor")'
        f' && document.activeElement.closest("li").dataset.lsgLine === "{line}"')
    return page.evaluate(WHERE)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, help='lsg binary to run (default: a debug build of this checkout)')
    args = parser.parse_args()
    lsg = args.binary or parity.debug_lsg()
    parity.install_chromium()
    results = {}
    with tempfile.TemporaryDirectory(prefix='lsg-live-editor-') as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text('{:file/name-format :triple-lowbar}\n')
        (garden / 'pages' / 'Keys.md').write_text(TEXT)
        uri = (garden / 'pages' / 'Keys.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, TEXT)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch()
                page = browser.new_page(viewport={'width': 800, 'height': 900})
                errors, visits = [], []
                page.on('pageerror', lambda error: errors.append(str(error)))
                page.on('request', lambda request: '/_lsg/live/visit' in request.url
                        and visits.append(json.loads(request.post_data).get('line')))
                page.goto(answer['result']['url'], wait_until='load')

                # Up keeps the column, on the last line of the block above, and sends nothing
                # when the text is unchanged.
                open_editor(page, 3, 2)
                page.keyboard.press('ArrowUp')
                where = wait_editor(page, 1)
                assert where['value'] == 'first line\nmore', where
                assert where['start'] == where['end'] == len('first line\n') + 2, where
                assert neovim.edits == 0, neovim.edits
                wait_until(page, lambda: visits[-1:] == [1], f"Neovim's cursor follows: {visits}")
                results['up_keeps_column'] = True

                # The first block has nowhere to go: Up on its first row puts the caret at the
                # start.
                page.evaluate('() => document.activeElement.setSelectionRange(3, 3)')
                page.keyboard.press('ArrowUp')
                where = page.evaluate(WHERE)
                assert where['line'] == 1 and where['start'] == 0, where
                assert neovim.edits == 0, neovim.edits
                results['first_block_goes_to_start'] = True
                page.keyboard.press('Escape')

                # Down sends the typed text, then opens the block below, here a sibling, and
                # Neovim's cursor follows.
                open_editor(page, 3, None)
                page.keyboard.type(', typed')
                page.keyboard.press('ArrowDown')
                wait_editor(page, 4)
                assert '- second, typed\n- a\n' in neovim.text, neovim.text
                assert neovim.edits == 1, neovim.edits
                wait_until(page, lambda: visits[-1:] == [4], f"Neovim's cursor follows: {visits}")
                results['down_sends_text_and_opens_sibling'] = True
                page.keyboard.press('Escape')

                # Down sends the typed text, then opens the block below, here a child.
                open_editor(page, 7, None)
                page.keyboard.type(', typed')
                page.keyboard.press('ArrowDown')
                where = wait_editor(page, 8)
                assert where['value'] == 'b1', where
                assert '- b, typed\n\t- b1\n' in neovim.text, neovim.text
                assert neovim.edits == 2, neovim.edits
                assert (garden / 'pages' / 'Keys.md').read_text() == TEXT, 'the file stays unsaved'
                results['down_sends_text_and_opens_child'] = True

                # A folded block's children are skipped: Up from b opens a, and its caret is
                # on its own line, before the collapsed:: line.
                page.keyboard.press('ArrowUp')
                wait_editor(page, 7)
                assert not page.locator('li[data-lsg-line="6"]').is_visible()
                page.keyboard.press('ArrowUp')
                where = wait_editor(page, 4)
                assert where['value'].startswith('a\n'), where
                assert where['start'] <= 1, where
                results['folded_block_skipped'] = True

                # Down on a's own text leaves it, past the collapsed:: line Logseq hides.
                page.keyboard.press('ArrowDown')
                wait_editor(page, 7)
                results['down_leaves_before_hidden_lines'] = True
                page.keyboard.press('Escape')

                # A row inside a wrapped line moves the caret, and the editor stays.
                open_editor(page, 9, None)
                rows = page.evaluate('() => document.activeElement.scrollHeight / parseFloat(getComputedStyle(document.activeElement).lineHeight)')
                assert rows >= 2, f'the long block wraps: {rows} rows'
                page.keyboard.press('ArrowUp')
                where = page.evaluate(WHERE)
                assert where['line'] == 9 and 0 < where['start'] < len(LONG), where
                results['wrapped_row_moves_caret'] = True

                # A selection collapses to its end on Down, and the editor stays.
                page.evaluate('() => document.activeElement.setSelectionRange(0, 4)')
                page.keyboard.press('ArrowDown')
                where = page.evaluate(WHERE)
                assert where['line'] == 9 and where['start'] == where['end'] == 4, where
                results['selection_collapses'] = True
                page.keyboard.press('Escape')

                # The last block has nowhere to go: Down puts the caret at the end of the text
                # Logseq shows, before the id:: line.
                open_editor(page, 10, 1)
                page.keyboard.press('ArrowDown')
                where = page.evaluate(WHERE)
                assert where['line'] == 10 and where['start'] == len('last'), where
                results['last_block_goes_to_end'] = True

                page.keyboard.press('Escape')

                # A pasted outline goes in after the block, with its nesting, in one edit, and
                # the editor opens at the end of the last pasted block. A pasted line sends
                # nothing.
                def paste(text):
                    # Whether the browser keeps its own paste, which sends nothing.
                    return page.evaluate('''(text) => {
                      const data = new DataTransfer();
                      data.setData('text/plain', text);
                      return document.activeElement.dispatchEvent(new ClipboardEvent('paste',
                        { clipboardData: data, bubbles: true, cancelable: true }));
                    }''', text)
                edits = neovim.edits
                open_editor(page, 10, 0)
                assert paste('plain'), 'a pasted line keeps the browser paste'
                assert not paste('- p\n  - q'), 'a pasted outline is sent'
                where = wait_editor(page, 13)
                assert where['value'] == 'q' and where['start'] == 1, where
                assert neovim.text.endswith('-0000000000bb\n- p\n\t- q\n'), neovim.text
                assert neovim.edits == edits + 1, neovim.edits
                results['paste_outline_as_blocks'] = True
                page.keyboard.press('Escape')

                # Enter at the end of the page's last block adds a block after it and opens the
                # editor there, though Neovim reports the added line at the end of the line before.
                open_editor(page, 13, None)
                page.keyboard.press('Enter')
                wait_editor(page, 14)
                page.keyboard.type('r')
                page.keyboard.press('Escape')
                wait_until(page, lambda: neovim.text.endswith('\t- q\n\t- r\n'),
                           f'the typed block after the last one, in {neovim.text!r}')
                results['enter_on_last_block'] = True

                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()
    print(json.dumps(results))


if __name__ == '__main__':
    main()
