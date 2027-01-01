#!/usr/bin/env -S uv run --quiet --script
#MISE description="Verify in Chromium that a right-click on a bullet or the selection opens Logseq's block menu in the live web view, and that its items write to Neovim"
#USAGE flag "--binary <path>" help="lsg binary to run (default: a debug build of this checkout)"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Check the live web view's block menu, with `lsg lsp` and Chromium.

The script plays Neovim with the stand-in from `plugin-browser-test.py`. The checks follow the
scenarios of the requirements `Open Logseq's block menu with a right-click`, `Pick a block's
heading from the block menu`, `Pick a block's background color from the block menu`, `Copy blocks as text, OPML or HTML
from the block menu`, `Copy a block as a PNG image from the export dialog` and `Make a template from the block menu`: a right-click on a
bullet selects the block alone and opens the block menu, a right-click on the selection opens
the selection menu, `Escape` closes the menu, and each item writes to Neovim in one edit or
copies what Logseq copies, the heading row sets a heading, the color row colors the blocks, Copy /
Export as.. shows and copies the blocks as text, OPML, HTML or, from a bullet, PNG, and Make a Template writes a
template's name. Prints one JSON line of results.
"""
import argparse
import importlib.util
import json
from pathlib import Path
import re
import tempfile
import time

from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('plugin_browser_test', HERE / 'plugin-browser-test.py')
shared = importlib.util.module_from_spec(spec)
spec.loader.exec_module(shared)
Neovim, parity = shared.Neovim, shared.parity

ID = '6745a1b2-0000-4000-8000-000000000001'
TEXT = f'- a\n\t- b\n\t\t- c\n- d\n\t- e\n- f\n  id:: {ID}\n- g\n'

BLOCK_MENU = ['Copy block ref', 'Copy block embed', 'Copy / Export as..', 'Cut', 'Delete selected blocks',
              'Make a Template', 'Make a Flashcard',
              'Toggle number list', 'Expand all', 'Collapse all']
SELECTION_MENU = ['Cut', 'Delete selected blocks', 'Copy', 'Copy / Export as..', 'Copy block ref', 'Copy block embed', 'Make a Flashcard',
                  'Toggle number list', 'Rotate the TODO state', 'Expand all', 'Collapse all']

LABELS = '''() => [...document.querySelectorAll('.lsg-live-block-menu [role=menuitem] .lsg-live-menu-label')]
  .map(label => label.textContent)'''
SELECTED = '''() => [...document.querySelectorAll('main li.selected')].map(li => Number(li.dataset.lsgLine))'''


# The export preview has drawn a PNG.
PREVIEW_DRAWN = '() => { const image = document.querySelector(".lsg-live-export-preview"); return !!image && !image.hidden && image.complete && image.naturalWidth > 0; }'
# The preview's size, the alpha of its bottom-right pixel, and whether any pixel differs from that
# corner, which shows the block's text was drawn.
PREVIEW_CORNER = """async () => {
  const image = document.querySelector('.lsg-live-export-preview');
  await image.decode();
  const canvas = Object.assign(document.createElement('canvas'), { width: image.naturalWidth, height: image.naturalHeight });
  const context = canvas.getContext('2d');
  context.drawImage(image, 0, 0);
  const data = context.getImageData(0, 0, canvas.width, canvas.height).data;
  const last = data.length - 4;
  let inked = false;
  for (let at = 0; at < data.length && !inked; at += 4) {
    for (let channel = 0; channel < 4; channel++) if (data[at + channel] !== data[last + channel]) inked = true;
  }
  return { width: canvas.width, height: canvas.height, alpha: data[last + 3], inked };
}"""


def line_of(text, name):
    """The line, from 1, of the block of `text` that starts with `name`."""
    for number, line in enumerate(text.splitlines(), 1):
        if line.strip() == '- ' + name or line.strip().startswith('- ' + name + ' '):
            return number
    raise AssertionError((name, text))


def bullet(page, line):
    """The bullet of the block on `line`."""
    block = f'main li[data-lsg-line="{line}"]'
    return page.locator(f'{block} > .bullet, {block} > details > summary > .bullet').first


def wait_edits(page, neovim, edits):
    """Wait for `edits` edits in all, and for the page to draw the newest text."""
    deadline = time.monotonic() + 10
    while neovim.edits < edits and time.monotonic() < deadline:
        page.wait_for_timeout(50)  # fixed-wait: polls the stand-in Neovim, which the page can't see
    assert neovim.edits == edits, (neovim.edits, edits, neovim.text, page.evaluate('() => document.body.innerText'))
    page.wait_for_function(f'() => document.querySelectorAll("main li[data-lsg-line]").length === {neovim.text.count("- ")}')


def wait_clipboard(page, text):
    """Wait until the clipboard holds `text`."""
    deadline = time.monotonic() + 10
    held = None
    while time.monotonic() < deadline:
        held = page.evaluate('() => navigator.clipboard.readText()')
        if held == text:
            return
        page.wait_for_timeout(50)  # fixed-wait: the clipboard sends no event when it changes
    raise AssertionError((held, text))


def choose(page, label):
    # Playwright's selector syntax refuses an escaped space and a bare slash in a pattern.
    pattern = re.escape(label).replace('\\ ', ' ').replace('/', '\\x2f')
    page.get_by_role('menuitem', name=re.compile('^' + pattern)).first.click()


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
    with sync_playwright() as playwright, tempfile.TemporaryDirectory(prefix='lsg-live-menu-', dir=cache) as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text('{:file/name-format :triple-lowbar}\n')
        (garden / 'pages' / 'Outline.md').write_text(TEXT)
        (garden / 'pages' / 'Templates.md').write_text('- daily\n  template:: Daily\n')
        uri = (garden / 'pages' / 'Outline.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, TEXT)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            browser = playwright.chromium.launch()
            context = browser.new_context(permissions=['clipboard-read', 'clipboard-write'],
                                          viewport={'width': 1000, 'height': 900})
            page = context.new_page()
            errors = []
            page.on('pageerror', lambda error: errors.append(str(error)))
            page.goto(answer['result']['url'], wait_until='load')
            page.wait_for_selector('li[data-lsg-line="1"]')
            sidebar = page.evaluate('() => document.querySelector("[data-lsg-right-toggle]") != null')
            clipboard = lambda: page.evaluate('() => navigator.clipboard.readText()')

            # A right-click on a bullet selects that block alone and opens the block menu.
            page.locator('main li[data-lsg-line="1"]').first.click(position={'x': 200, 'y': 8}, modifiers=['Shift'])
            assert page.evaluate(SELECTED) == [1]
            bullet(page, line_of(TEXT, 'g')).click(button='right')
            page.wait_for_selector('.lsg-live-block-menu')
            labels = page.evaluate(LABELS)
            assert labels == (['Open in sidebar'] if sidebar else []) + BLOCK_MENU, labels
            assert page.evaluate(SELECTED) == [line_of(TEXT, 'g')]
            results['bullet_opens_block_menu'] = True

            # Escape closes the menu and sends nothing.
            page.keyboard.press('Escape')
            page.wait_for_selector('.lsg-live-block-menu', state='detached')
            assert neovim.edits == 0
            results['escape_closes'] = True

            # Copy / Export as.. shows the block and its children as text, then as OPML and
            # HTML, with Logseq's options, and copies the result. It sends no edit.
            output = '.lsg-live-export-output'
            bullet(page, 1).click(button='right')
            choose(page, 'Copy / Export as..')
            page.wait_for_function(f'() => document.querySelector("{output}")?.value === "- a\\n\\t- b\\n\\t\\t- c\\n"')
            dialog = page.locator('.lsg-live-export')
            dialog.get_by_role('combobox').nth(1).select_option('1')
            page.wait_for_function(f'() => document.querySelector("{output}").value === "- a\\n"')
            dialog.get_by_role('combobox').nth(1).select_option('all')
            dialog.get_by_role('button', name='OPML').click()
            page.wait_for_function(f'() => document.querySelector("{output}").value.includes(\'<outline text="c"/>\')')
            dialog.get_by_role('button', name='HTML').click()
            html = '<ul>\n  <li>a</li>\n  <ul>\n    <li>b</li>\n    <ul>\n      <li>c</li>\n    </ul>\n  </ul>\n</ul>'
            page.wait_for_function(f'() => document.querySelector("{output}").value === {json.dumps(html)}')
            dialog.get_by_role('button', name='Copy to clipboard').click()
            dialog.get_by_role('button', name='Copied to clipboard!').wait_for()
            wait_clipboard(page, html)
            results['copy_as'] = True

            # From the bullet menu, PNG draws the block and its children on the page's
            # background, or on a transparent one, and copies the image.
            dialog.get_by_role('button', name='PNG').click()
            page.wait_for_function(PREVIEW_DRAWN)
            assert not page.locator(output).is_visible()
            corner = page.evaluate(PREVIEW_CORNER)
            assert corner['alpha'] == 255 and corner['height'] > 40, corner
            assert corner['inked'], corner
            dialog.get_by_role('checkbox', name='Transparent background').check()
            page.wait_for_function(f'async () => (await ({PREVIEW_CORNER})()).alpha === 0')
            dialog.get_by_role('button', name='Copy to clipboard').click()
            dialog.get_by_role('button', name='Copied to clipboard!').wait_for()
            types = page.evaluate('async () => (await navigator.clipboard.read()).flatMap(item => item.types)')
            assert 'image/png' in types, types
            page.keyboard.press('Escape')
            page.wait_for_selector('.lsg-live-export', state='detached')
            assert neovim.edits == 0
            results['copy_as_png'] = True

            # Copy block ref writes the block's new id in one edit and copies its reference.
            bullet(page, line_of(TEXT, 'g')).click(button='right')
            choose(page, 'Copy block ref')
            wait_edits(page, neovim, 1)
            new_id = re.search(r'- g\n  id:: (\S+)\n', neovim.text).group(1)
            wait_clipboard(page, f'(({new_id}))')
            results['copy_ref_writes_id'] = True

            # Copy block embed on a block with an id sends no edit.
            bullet(page, line_of(neovim.text, 'f')).click(button='right')
            choose(page, 'Copy block embed')
            wait_clipboard(page, f'{{{{embed (({ID}))}}}}')
            assert neovim.edits == 1
            results['copy_embed_of_block_with_id'] = True

            # A right-click on the text of a selection opens the selection menu, and the selection
            # stays.
            page.keyboard.press('Escape')
            select_f_and_g = lambda: [page.locator(f'main li[data-lsg-line="{line_of(neovim.text, name)}"]').first
                                      .click(position={'x': 200, 'y': 8}, modifiers=['Shift']) for name in 'fg']
            select_f_and_g()
            assert len(page.evaluate(SELECTED)) == 2
            page.locator(f'main li[data-lsg-line="{line_of(neovim.text, "g")}"]').first.click(position={'x': 200, 'y': 8}, button='right')
            page.wait_for_selector('.lsg-live-block-menu')
            assert page.evaluate(LABELS) == SELECTION_MENU, page.evaluate(LABELS)
            assert len(page.evaluate(SELECTED)) == 2
            # The selection's Copy block ref copies an outline of references, and sends no edit
            # when every block has an id.
            choose(page, 'Copy block ref')
            wait_clipboard(page, f'- (({ID}))\n\n- (({new_id}))')
            assert neovim.edits == 1
            results['selection_menu'] = True

            # The selection menu's export dialog has no PNG, as Logseq's has none for a selection.
            page.locator(f'main li[data-lsg-line="{line_of(neovim.text, "g")}"]').first.click(position={'x': 200, 'y': 8}, button='right')
            page.wait_for_selector('.lsg-live-block-menu')
            assert page.evaluate(LABELS) == SELECTION_MENU, page.evaluate(LABELS)
            choose(page, 'Copy / Export as..')
            formats = page.evaluate('() => [...document.querySelectorAll(".lsg-live-export-formats button")].map(b => b.textContent)')
            assert formats == ['Text', 'OPML', 'HTML'], formats
            page.keyboard.press('Escape')
            page.wait_for_selector('.lsg-live-export', state='detached')
            results['no_png_for_selection'] = True

            # Toggle number list turns the list on for a block, and off again.
            page.keyboard.press('Escape')
            before = neovim.text
            bullet(page, line_of(neovim.text, 'd')).click(button='right')
            choose(page, 'Toggle number list')
            wait_edits(page, neovim, 2)
            assert '- d\n  logseq.order-list-type:: number\n' in neovim.text, neovim.text
            bullet(page, line_of(neovim.text, 'd')).click(button='right')
            choose(page, 'Toggle number list')
            wait_edits(page, neovim, 3)
            assert neovim.text == before, neovim.text
            results['toggle_number_list'] = True

            # Collapse all closes a and b in one edit, and leaves d open; Expand all opens them.
            bullet(page, 1).click(button='right')
            choose(page, 'Collapse all')
            wait_edits(page, neovim, 4)
            assert neovim.text.startswith('- a\n  collapsed:: true\n\t- b\n\t  collapsed:: true\n\t\t- c\n- d\n\t- e\n'), neovim.text
            bullet(page, 1).click(button='right')
            choose(page, 'Expand all')
            wait_edits(page, neovim, 5)
            assert neovim.text == before, neovim.text
            results['collapse_and_expand_all'] = True

            # Cut copies the block with its children and removes them.
            bullet(page, line_of(neovim.text, 'd')).click(button='right')
            choose(page, 'Cut')
            wait_edits(page, neovim, 6)
            assert '- d' not in neovim.text and '- e' not in neovim.text, neovim.text
            assert clipboard() == '- d\n\t- e', clipboard()
            results['cut'] = True

            # The heading row: the block's own heading is turned off, a button sets a level in
            # one edit, and the keys reach Auto heading past the button that is off.
            bullet(page, 1).click(button='right')
            page.wait_for_selector('.lsg-live-block-menu [data-lsg-heading="none"]:disabled')
            page.get_by_role('menuitem', name='Heading 2').click()
            wait_edits(page, neovim, 7)
            assert neovim.text.startswith('- ## a\n'), neovim.text
            bullet(page, 1).click(button='right')
            page.wait_for_selector('.lsg-live-block-menu [data-lsg-heading="2"]:disabled')
            page.keyboard.press('ArrowUp')
            for _ in range(5):
                page.keyboard.press('ArrowRight')
            assert page.evaluate('() => document.activeElement.dataset.lsgHeading') == 'auto'
            page.keyboard.press('Enter')
            wait_edits(page, neovim, 8)
            assert neovim.text.startswith('- a\n  heading:: true\n'), neovim.text
            # The view selects the block again once it draws the edit; wait for that, or the
            # reselect can land after `Escape` and the shift-clicks below extend it.
            page.wait_for_function(f'() => JSON.stringify(({SELECTED})()) === "[1]"')
            # The selection menu turns off no button, and sets the heading of each block.
            page.keyboard.press('Escape')
            page.wait_for_function(f'() => ({SELECTED})().length === 0')
            f_line, g_line = line_of(neovim.text, 'f'), line_of(neovim.text, 'g')
            select_f_and_g()
            selection_text = page.locator(f'main li[data-lsg-line="{g_line}"]').first
            selection_text.click(position={'x': 200, 'y': 8}, button='right')
            page.wait_for_selector('.lsg-live-block-menu')
            assert page.locator('.lsg-live-block-menu button:disabled').count() == 0
            page.get_by_role('menuitem', name='Heading 1').click()
            wait_edits(page, neovim, 9)
            assert '- # f\n' in neovim.text and '- # g\n' in neovim.text, neovim.text
            page.wait_for_function(f'() => JSON.stringify(({SELECTED})()) === "[{f_line},{g_line}]"')
            page.locator(f'main li[data-lsg-line="{g_line}"]').first.click(position={'x': 200, 'y': 8}, button='right')
            page.get_by_role('menuitem', name='Remove heading').click()
            wait_edits(page, neovim, 10)
            assert '- f\n' in neovim.text and '- g\n' in neovim.text, neovim.text
            results['heading_row'] = True

            # Make a Template: a block without children shows no switch, and a blank name does
            # nothing.
            page.keyboard.press('Escape')
            bullet(page, line_of(neovim.text, 'g')).click(button='right')
            choose(page, 'Make a Template')
            form = page.locator('.lsg-live-block-menu .lsg-live-menu-form')
            form.get_by_role('textbox').wait_for()
            assert form.get_by_role('switch').count() == 0
            page.keyboard.type('   ')
            form.get_by_role('button', name='Submit').click()
            page.wait_for_timeout(200)  # fixed-wait: checks that nothing is sent
            assert neovim.edits == 10 and form.is_visible()
            page.keyboard.press('Escape')
            page.wait_for_selector('.lsg-live-block-menu', state='detached')
            # A block with children shows the switch, on. A name another template has, in any
            # letter case, keeps the form open with Logseq's warning; turning the switch off
            # writes both properties in one edit.
            bullet(page, 1).click(button='right')
            choose(page, 'Make a Template')
            assert form.get_by_role('switch').is_checked()
            page.keyboard.type('DAILY')
            # `Enter` in the field does nothing, as in Logseq; `Tab` reaches Submit.
            page.keyboard.press('Enter')
            page.wait_for_timeout(200)  # fixed-wait: checks that nothing is sent
            assert form.get_by_text('Template already exists!').count() == 0
            page.keyboard.press('Tab')
            page.keyboard.press('Tab')
            page.keyboard.press('Enter')
            form.get_by_text('Template already exists!').wait_for()
            assert neovim.edits == 10
            form.get_by_role('textbox').fill('Outline')
            form.get_by_role('switch').click()
            form.get_by_role('button', name='Submit').click()
            wait_edits(page, neovim, 11)
            assert neovim.text.startswith(
                '- a\n  heading:: true\n  template:: Outline\n  template-including-parent:: false\n\t- b\n'), neovim.text
            page.wait_for_selector('.lsg-live-block-menu', state='detached')
            results['make_a_template'] = True

            # The color row: a swatch colors the selected blocks in one edit, the page draws the
            # color, and Remove background takes it away.
            page.keyboard.press('Escape')
            select_f_and_g()
            page.locator(f'main li[data-lsg-line="{line_of(neovim.text, "g")}"]').first.click(position={'x': 200, 'y': 8}, button='right')
            page.get_by_role('menuitem', name='Yellow').click()
            wait_edits(page, neovim, 12)
            assert neovim.text.count('  background-color:: yellow\n') == 2, neovim.text
            page.wait_for_selector('main .with-bg-color')
            assert 'ls-highlight-color-yellow' in page.locator('main .with-bg-color').first.get_attribute('style')
            page.locator(f'main li[data-lsg-line="{line_of(neovim.text, "g")}"]').first.click(position={'x': 200, 'y': 8}, button='right')
            page.get_by_role('menuitem', name='Remove background').click()
            wait_edits(page, neovim, 13)
            assert 'background-color::' not in neovim.text, neovim.text
            results['color_row'] = True

            # Make a Flashcard adds #card to each selected block. A page with cards shows its next
            # change after a save, so this edit comes last.
            page.keyboard.press('Escape')
            select_f_and_g()
            page.locator(f'main li[data-lsg-line="{line_of(neovim.text, "g")}"]').first.click(position={'x': 200, 'y': 8}, button='right')
            choose(page, 'Make a Flashcard')
            deadline = time.monotonic() + 10
            while neovim.edits < 14 and time.monotonic() < deadline:
                page.wait_for_timeout(50)  # fixed-wait: polls the stand-in Neovim, which the page can't see
            assert '- f #card\n' in neovim.text and '- g #card\n' in neovim.text, neovim.text
            results['selection_menu_makes_cards'] = True

            # Open in sidebar shows the block in the right sidebar.
            if sidebar:
                bullet(page, 1).click(button='right')
                choose(page, 'Open in sidebar')
                page.wait_for_selector('.lsg-right-sidebar :text("a")')
                results['open_in_sidebar'] = True

            assert not errors, errors
            assert (garden / 'pages' / 'Outline.md').read_text() == TEXT, 'the file stays unsaved'
            browser.close()
        finally:
            neovim.stop()
    print(json.dumps(results))


if __name__ == '__main__':
    main()
