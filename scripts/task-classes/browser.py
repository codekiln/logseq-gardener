#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Publish a page of tasks with and without Logseq's rule for finished tasks in --stylesheet, and check in Chromium that DONE, CANCELED and CANCELLED tasks are struck through only without the rule."""
import argparse
from pathlib import Path
import subprocess
import tempfile

from playwright.sync_api import sync_playwright

PAGE = "- TODO open\n- DONE finished\n- CANCELED stopped\n- CANCELLED stopped too\n"
# The rule a person writes in logseq/custom.css to turn the line off in Logseq.
LOGSEQ_RULE = ".done, .canceled, .cancelled { text-decoration: none; }\n"


def publish(binary, graph, output, stylesheet=None):
    command = [str(binary), "publish", "--graph", str(graph), "--output", str(output),
               "--filename-format", "triple-lowbar", "--include", "Notes"]
    if stylesheet:
        command += ["--stylesheet", str(stylesheet)]
    subprocess.run(command, check=True, capture_output=True)
    for path in output.glob("*.html"):
        if "<title>Notes</title>" in path.read_text():
            return path
    raise AssertionError("no Notes page in " + str(output))


def decorations(browser, page_path):
    page = browser.new_page()
    page.goto(page_path.as_uri())
    found = page.evaluate("""() => Object.fromEntries(
        ['todo', 'done', 'canceled', 'cancelled'].map(name => {
            const node = document.querySelector('.outline .' + name);
            return [name, node ? getComputedStyle(node).textDecorationLine : null];
        }))""")
    page.close()
    return found


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="lsg-tasks-") as temporary:
        root = Path(temporary)
        graph = root / "graph"
        (graph / "pages").mkdir(parents=True)
        (graph / "logseq").mkdir()
        (graph / "logseq/config.edn").write_text("{:publishing/all-pages-public? true}")
        (graph / "pages/Notes.md").write_text(PAGE)
        css = root / "custom.css"
        css.write_text(LOGSEQ_RULE)
        plain = publish(args.binary.resolve(), graph, root / "plain")
        styled = publish(args.binary.resolve(), graph, root / "styled", css)
        with sync_playwright() as playwright:
            browser = playwright.chromium.launch()
            before = decorations(browser, plain)
            after = decorations(browser, styled)
            browser.close()
    expected_before = {"todo": "none", "done": "line-through", "canceled": "line-through", "cancelled": "line-through"}
    assert before == expected_before, before
    assert after == dict.fromkeys(before, "none"), after
    print("a finished task is struck through by default, and Logseq's rule in --stylesheet removes the line:", after)


if __name__ == "__main__":
    main()
