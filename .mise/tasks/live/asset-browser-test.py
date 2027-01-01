#!/usr/bin/env -S uv run --quiet --script
#MISE description="Verify in Chromium that a file pasted or dropped in the live web view's block editor lands in assets/ with its link at the caret, as Logseq does"
#USAGE flag "--binary <path>" help="lsg binary to run (default: a debug build of this checkout)"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Check pasting and dropping files in the live web view's block editor, with `lsg lsp` and Chromium.

The script plays Neovim with the stand-in from `plugin-browser-test.py`. The checks follow the
scenarios of the requirement `Paste or drop a file in the block editor`: a pasted screenshot
lands in `assets/` with its link after the caret's text and shows as an image once Neovim has
the link, a dropped PDF and a dropped zip get Logseq's links, two dropped files get two links,
and a paste that carries text pastes the text. Prints one JSON line of results.
"""
import argparse
import base64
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

# The blocks' lines, from 1: see 1, other 2.
TEXT = '- see\n- other\n'
# A one-pixel PNG.
PNG = 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg=='

# Send `files`, each `[name, type, base64]`, to the editor as a paste or a drop, with `text` on
# the clipboard. Answers whether the event kept the browser's default.
SEND = '''([kind, files, text]) => {
  const data = new DataTransfer();
  for (const [name, type, bytes] of files) {
    const raw = Uint8Array.from(atob(bytes), c => c.charCodeAt(0));
    data.items.add(new File([raw], name, { type }));
  }
  if (text) data.setData('text/plain', text);
  const event = kind === 'paste'
    ? new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true })
    : new DragEvent('drop', { dataTransfer: data, bubbles: true, cancelable: true });
  return document.activeElement.dispatchEvent(event);
}'''


def open_editor(page, line):
    """Click the block at `line` and put the editor's caret at the end."""
    page.locator(f'li[data-lsg-line="{line}"]').first.click(position={'x': 40, 'y': 10})
    page.wait_for_function(f'() => document.activeElement?.closest("li")?.dataset.lsgLine === "{line}"')
    page.evaluate('() => { const e = document.activeElement; e.setSelectionRange(e.value.length, e.value.length); }')


def editor_value(page, count):
    """The editor's text and caret once it holds `count` asset links."""
    page.wait_for_function(f'() => (document.activeElement?.value?.match(/\\]\\(\\.\\.\\/assets\\//g) ?? []).length === {count}')
    return page.evaluate('() => ({ value: document.activeElement.value, caret: document.activeElement.selectionStart })')


def assets(garden):
    folder = garden / 'assets'
    return sorted(path.name for path in folder.iterdir()) if folder.exists() else []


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
    with sync_playwright() as playwright, tempfile.TemporaryDirectory(prefix='lsg-live-asset-', dir=cache) as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text('{:file/name-format :triple-lowbar}\n')
        (garden / 'pages' / 'Fruit.md').write_text(TEXT)
        uri = (garden / 'pages' / 'Fruit.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, TEXT)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            browser = playwright.chromium.launch()
            page = browser.new_page(viewport={'width': 800, 'height': 900})
            errors = []
            page.on('pageerror', lambda error: errors.append(str(error)))
            page.goto(answer['result']['url'], wait_until='load')

            # A pasted screenshot lands in assets/ with its bytes, and its link goes in after
            # the text before the caret, one space apart.
            open_editor(page, 1)
            assert not page.evaluate(SEND, ['paste', [['image.png', 'image/png', PNG]], '']), 'the paste is taken'
            where = editor_value(page, 1)
            [name] = assets(garden)
            assert name.startswith('image_') and name.endswith('_0.png'), name
            assert (garden / 'assets' / name).read_bytes() == base64.b64decode(PNG)
            link = f'![image.png](../assets/{name})'
            assert where == {'value': f'see {link}', 'caret': len(f'see {link}')}, where
            results['pasted_image_lands_with_link'] = True

            # Once the person leaves the block, Neovim has the link and the page shows the image.
            page.keyboard.press('Escape')
            # The site serves the image under a name of its own, so the check finds it by its alt.
            page.wait_for_function('() => [...document.images].some(i => i.alt === "image.png" && i.naturalWidth > 0)')
            assert neovim.text == f'- see {link}\n- other\n', neovim.text
            results['image_shows_once_neovim_has_the_link'] = True

            # A dropped PDF gets an embed link, and a zip a plain one, both at the caret.
            open_editor(page, 2)
            page.evaluate('() => document.activeElement.setSelectionRange(0, 0)')
            assert not page.evaluate(SEND, ['drop', [['report.pdf', 'application/pdf', 'JVBERi0='],
                                                     ['notes.zip', 'application/zip', 'UEs=']], ''])
            where = editor_value(page, 2)
            pdf = next(n for n in assets(garden) if n.startswith('report_'))
            zip_ = next(n for n in assets(garden) if n.startswith('notes_'))
            links = f'![report.pdf](../assets/{pdf}) [notes.zip](../assets/{zip_})'
            assert where == {'value': f'{links} other', 'caret': len(links)}, where
            results['dropped_files_get_logseq_links'] = True

            # A paste whose clipboard carries text keeps the text paste and adds no file.
            before = assets(garden)
            assert page.evaluate(SEND, ['paste', [['image.png', 'image/png', PNG]], 'image.png']), 'the text paste stays'
            assert assets(garden) == before
            results['paste_with_text_adds_no_file'] = True

            assert not errors, errors
            browser.close()
        finally:
            neovim.stop()
    print(json.dumps(results))


if __name__ == '__main__':
    main()
