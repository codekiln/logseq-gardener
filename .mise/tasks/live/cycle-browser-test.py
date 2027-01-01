#!/usr/bin/env -S uv run --quiet --script
#MISE description="Verify in Chromium that Mod+Enter in the live web view cycles the task marker of the edited block or the selected blocks, as Logseq does"
#USAGE flag "--binary <path>" help="lsg binary to run (default: a debug build of this checkout)"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Check Mod+Enter in the live web view, with `lsg lsp` and Chromium.

The script plays Neovim with the stand-in from `plugin-browser-test.py`, in a garden with the
default workflow and one that sets `:preferred-workflow :todo`. The checks follow the scenarios
of the requirement `Cycle a task's marker from the block editor`: typed text and the marker
land as one edit and the caret moves past the marker, the todo workflow steps to DOING and
DONE and back to no marker, and an empty block gets a marker. The checks of the requirement
`Cycle the task markers of the selected blocks` follow: each selected block moves from its own
marker in one edit, an empty block stays as it is, and the selection stays. Prints one JSON
line of results.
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

# The blocks' lines, from 1: buy milk 1, the empty block 2.
TEXT = '- buy milk\n- \n'
# For the selection: buy milk 1, read 2, the empty block 3, c 4.
SELECTION_TEXT = '- buy milk\n- DONE read\n- \n- c\n'

# The editor's block line, caret and text.
WHERE = '''() => {
  const editor = document.activeElement;
  if (!editor?.classList.contains('lsg-live-editor')) return null;
  return { line: Number(editor.closest('li').dataset.lsgLine), start: editor.selectionStart,
           value: editor.value };
}'''


def open_editor(page, line):
    """Click the block at `line` and put the editor's caret at the end."""
    page.locator(f'li[data-lsg-line="{line}"]').first.click(position={'x': 40, 'y': 10})
    page.wait_for_function(f'() => document.activeElement?.closest("li")?.dataset.lsgLine === "{line}"')
    page.evaluate('() => { const e = document.activeElement; e.setSelectionRange(e.value.length, e.value.length); }')


def cycle(page, neovim, edits):
    """Press Mod+Enter and wait for the edit to land and the editor to open again."""
    page.keyboard.press('ControlOrMeta+Enter')
    page.wait_for_function('() => document.activeElement?.classList.contains("lsg-live-editor")'
                           ' && !document.activeElement.readOnly')
    assert neovim.edits == edits, (neovim.edits, edits)
    return page.wait_for_function(f'() => ({WHERE})()?.value !== undefined && ({WHERE})()').json_value()


def wait_for_edits(page, neovim, edits, first):
    """Wait until Neovim has applied `edits` edits and the first block's text starts with `first`."""
    for _ in range(100):
        if neovim.edits >= edits:
            break
        page.wait_for_timeout(50)  # fixed-wait: polls the stand-in Neovim, which the page can't see
    assert neovim.edits == edits, (neovim.edits, edits)
    page.wait_for_function('first => document.querySelector(\'li[data-lsg-line="1"]\')?.textContent.trim().startsWith(first)', arg=first)


def selected(page):
    """The lines of the selected blocks, in page order."""
    return page.evaluate('() => [...document.querySelectorAll("li.selected")].map(li => Number(li.dataset.lsgLine))')


def run(lsg, playwright, garden, config, check, text=TEXT):
    (garden / 'logseq').mkdir()
    (garden / 'pages').mkdir()
    (garden / 'logseq' / 'config.edn').write_text(config)
    (garden / 'pages' / 'Tasks.md').write_text(text)
    uri = (garden / 'pages' / 'Tasks.md').as_uri()
    neovim = Neovim(lsg, garden)
    neovim.open(uri, text)
    answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
    try:
        browser = playwright.chromium.launch()
        page = browser.new_page(viewport={'width': 800, 'height': 900})
        errors = []
        page.on('pageerror', lambda error: errors.append(str(error)))
        page.goto(answer['result']['url'], wait_until='load')
        check(page, neovim)
        assert not errors, errors
        assert (garden / 'pages' / 'Tasks.md').read_text() == text, 'the file stays unsaved'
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

    def default_workflow(page, neovim):
        # Typed text and the marker land as one edit, and the caret moves past the marker.
        open_editor(page, 1)
        page.keyboard.type(' now')
        where = cycle(page, neovim, 1)
        assert neovim.text.startswith('- LATER buy milk now\n'), neovim.text
        assert where['line'] == 1 and where['value'] == 'LATER buy milk now', where
        assert where['start'] == len('LATER buy milk now'), where
        results['typed_text_and_marker_in_one_edit'] = True

        # An empty block gets the garden's first marker, and the caret goes after its space.
        # Down reaches it, since it has no text to click.
        page.keyboard.press('ArrowDown')
        page.wait_for_function('() => document.activeElement?.closest("li")?.dataset.lsgLine === "2"')
        where = cycle(page, neovim, 2)
        assert neovim.text.endswith('\n- LATER \n'), neovim.text
        assert where['line'] == 2 and where['start'] == len('LATER '), where
        results['empty_block_gets_a_marker'] = True

    def todo_workflow(page, neovim):
        open_editor(page, 1)
        markers = []
        for edits in range(1, 5):
            where = cycle(page, neovim, edits)
            markers.append(neovim.text.splitlines()[0])
            assert where['start'] == len(where['value'].split('\n')[0]), where
        assert markers == ['- TODO buy milk', '- DOING buy milk', '- DONE buy milk', '- buy milk'], markers
        assert 'CLOCK: [' in neovim.text and '] =>  ' in neovim.text, neovim.text
        results['todo_workflow_cycles_and_tracks_time'] = True

    def selection(page, neovim):
        # Escape selects the edited block, and Shift+Down adds the next two.
        open_editor(page, 1)
        page.keyboard.press('Escape')
        page.wait_for_function('() => document.querySelectorAll("li.selected").length === 1')
        page.keyboard.press('Shift+ArrowDown')
        page.keyboard.press('Shift+ArrowDown')
        assert selected(page) == [1, 2, 3], selected(page)
        page.keyboard.press('ControlOrMeta+Enter')
        wait_for_edits(page, neovim, 1, 'LATER')
        assert neovim.text == '- LATER buy milk\n- read\n- \n- c\n', neovim.text
        assert selected(page) == [1, 2, 3], selected(page)
        results['selected_blocks_cycle_in_one_edit'] = True

        # Again: each block moves on from its own marker, and the selection stays.
        page.keyboard.press('ControlOrMeta+Enter')
        wait_for_edits(page, neovim, 2, 'NOW')
        assert neovim.text == '- NOW buy milk\n- LATER read\n- \n- c\n', neovim.text
        assert selected(page) == [1, 2, 3], selected(page)
        results['selection_stays_on_its_blocks'] = True

    # Under ~/.cache, not the RAM-backed temporary folder.
    cache = Path.home() / '.cache' / 'lsg-tests'
    cache.mkdir(parents=True, exist_ok=True)
    with sync_playwright() as playwright:
        for config, check, text in [
            ('{:file/name-format :triple-lowbar}\n', default_workflow, TEXT),
            ('{:file/name-format :triple-lowbar :preferred-workflow :todo}\n', todo_workflow, TEXT),
            ('{:file/name-format :triple-lowbar :feature/enable-timetracking? false}\n', selection, SELECTION_TEXT),
        ]:
            with tempfile.TemporaryDirectory(prefix='lsg-live-cycle-', dir=cache) as temp:
                run(lsg, playwright, Path(temp), config, check, text)
    print(json.dumps(results))


if __name__ == '__main__':
    main()
