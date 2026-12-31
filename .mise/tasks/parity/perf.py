#!/usr/bin/env -S uv run --quiet --script
#MISE description="Measure load time, data, script, memory and search latency for both builds"
#USAGE flag "--run <path>" help="Run directory from parity:build and parity:compare (default: the latest)"
#USAGE flag "--fixtures <path>" help="Fixture list, one page title per line"
#USAGE flag "--profiles <list>" help="Comma-separated profiles: desktop, phone (default: both)"
#USAGE flag "--loads <count>" help="Loads per page, build and profile (default: 3)"
#USAGE flag "--builds <list>" help="Comma-separated builds to measure: logseq, lsg (default: both); others keep this run's rows"
#USAGE flag "--search-site <path>" help="Measure search only, in a built site; a parity run site also measures Logseq beside it and build time"
#USAGE flag "--search-path <path>" help="Page path inside search-site (default: index.html)"
#USAGE flag "--search-output <path>" help="JSON output for standalone search measurements"
#USAGE flag "--search-queries <path>" help="Search query fixture list"
#USAGE flag "--record" help="Rewrite the lsg/Ref/Logseq-Compatibility/Performance page in logseq-gardener-docs/pages with the results (with --search-site, its search sections)"
#USAGE flag "--graph" help="Measure only the graph view and Page graph in the run's site (with --record, their sections)"
#USAGE flag "--site-size" help="Report only the run's two sites' sizes and file counts (with --record, their section)"
#USAGE flag "--slides" help="Measure only View as slides in the run's site (with --record, its section)"
#USAGE flag "--media" help="Measure only the video pages in the run's site (with --record, their section)"
#USAGE flag "--sidebar" help="Measure only the right sidebar on tmux in the run's site (with --record, its section)"
#USAGE flag "--queries" help="Measure only Parity/Queries, the queries analysis's test queries, on a copy of the run's garden (with --record, its section)"
#USAGE flag "--advanced-queries" help="Measure only Parity/AdvancedQueries and its All Pages child, added to a copy of the run's garden, in lsg and in Logseq's own export of the copy (with --record, its section)"
#USAGE flag "--flashcards" help="Measure only Parity/Flashcards, 60 cloze cards and a deck, on a copy of the run's garden (with --record, its section)"
#USAGE flag "--plugins" help="Build the run's garden with the recorder fixture plugin and measure only same-document navigation (with --record, its section)"
#USAGE flag "--first-party" help="Turn on every first-party plugin in a copy of the run's garden and measure the GitP/A fixture pages in lsg and in Logseq's export of the copy, and the phone heap each plugin adds across 20 navigations, from an episode it plays or from a Live Set page (with --record, its section)"
#USAGE flag "--memory <size>" help="With --advanced-queries or --first-party, which run Logseq's export of the whole garden in a systemd scope of their own, the scope's memory limit (default: 8G)"
#USAGE flag "--baseline-lsg <path>" help="Also time a whole-garden build with this lsg binary, such as one built before a feature"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Measure load time, data, script, memory and search latency for both builds."""
import argparse
import contextlib
import gzip
import html
import io
import json
import math
import re
import shutil
import statistics
import subprocess
import sys
import tarfile
import tempfile
import time
from datetime import datetime, timezone
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import budgets as budgets_check  # noqa: E402
import common  # noqa: E402
import logseq_db  # noqa: E402
import metrics  # noqa: E402
import serve  # noqa: E402

publish_bench = common.program('publish-bench')

QUERIES = Path(__file__).resolve().parent / 'search-queries.txt'
# The lsg/Ref/Logseq-Compatibility/Performance page, Logseq outline Markdown that --record writes:
# page properties, the title block, its summary block, then one heading block per section.
PERFORMANCE_PAGE = common.REPO / 'logseq-gardener-docs' / 'pages' / 'lsg___Ref___Logseq-Compatibility___Performance.md'
PAGE_HEAD = [
    'tags:: [[Diataxis/Reference]]',
    'see-also:: [[lsg/Ref/Logseq-Compatibility]], [[lsg/How-To/Measure-Performance]], '
    '[[lsg/Ref/Logseq-Compatibility/Search-Performance]], [[lsg/Ref/Publication-Speed]]',
    '',
    '- # Performance',
    '\t- How long the fixture pages of the encode garden take to show their titles in `lsg`\'s build and in '
    "Logseq's, what they download and how much memory they use, on a desktop profile and a throttled phone "
    'profile, with build times and the timings of features that load after the page. '
    '`mise run parity:perf --record` writes this page.',
    '\t  id:: f45eb369-6fff-46e9-a147-cd0ca9c03fc9',
]
REPO_FILE = 'https://github.com/codekiln/logseq-gardener/blob/main/'
SEARCH_DOC = common.REPO / 'docs' / 'parity' / 'search-performance.json'
# Lighthouse's mobile settings: a mid-range phone on a slow 4G network.
PROFILES = {
    'desktop': {'viewport': {'width': 1280, 'height': 800}, 'scale': 1, 'mobile': False,
                'cpu': 1, 'network': None, 'timeout_ms': 120_000},
    'phone': {'viewport': {'width': 412, 'height': 823}, 'scale': 1.75, 'mobile': True,
              'cpu': 4, 'network': {'latency': 150, 'download_kbps': 1638.4, 'upload_kbps': 750},
              'timeout_ms': 900_000},
}
# Search controls per build; None means the build has no search. `visible` is the open dialog;
# `pages` is an expression that is true once Logseq's dialog lists a Pages group.
SEARCH = {
    'logseq': {'open': '#search-button', 'input': '#search', 'results': '.cp__cmdk', 'visible': '.cp__cmdk',
               'pages': "[...document.querySelectorAll('.cp__cmdk .font-bold')]"
                        ".some(e => /^pages$/i.test(e.textContent.trim()))"},
    'lsg': {'open': '[data-lsg-search]', 'input': '#lsg-search-input', 'results': '#lsg-search-results',
            'visible': '#lsg-search-dialog[open]',
            'ready': '#lsg-search-dialog[open][data-lsg-search-state=ready]',
            'complete': 'data-lsg-search-complete', 'drawn': 'data-lsg-search-drawn'},
}
# Files that lsg's search fetches; a keystroke that requests a shard, or is typed while one loads, is cold.
SEARCH_FILES = re.compile(r'lsg-search-(manifest|titles|shard|chunk|engine|ui)-')
SHARD_FILE = re.compile(r'lsg-search-shard-')
KEY_GAP_MS = 300
# Journal titles in each build's journals feed, and the number of later batches to load.
FEED_TITLES = {'logseq': '.journal-title', 'lsg': 'a.journal-title'}
FEED_BATCHES = 10
FEED_JOURNALS = 3 + 7 * FEED_BATCHES
# Block zoom: bullets of nested blocks, and the element that shows the zoomed view, per build.
ZOOM_PAGE = 'tmux'
ZOOM = {
    'logseq': ('.block-children .bullet', '.breadcrumb.block-parents'),
    'lsg': ('ul.outline ul .bullet', 'main[data-lsg-zoomed]'),
}
# Hierarchy: the page whose long Hierarchy list is scrolled to the end.
HIERARCHY_PAGE = 'Microfreak'
HIERARCHY_ROWS = 'document.querySelectorAll(".page-hierarchy .namespaces > li").length'
# Reference sections: the page whose sections are opened, filtered and scrolled to the end.
REFERENCES_PAGE = 'mise'
REFERENCES_OPEN = '''async (kind) => {
  const section = document.querySelector(`[data-refs=${kind}]`);
  const start = performance.now();
  section.querySelector('summary').click();
  while (!section.querySelector('.references-blocks-item') && !/^0 /.test(section.querySelector('h2').textContent)) {
    if (performance.now() - start > 60000) throw new Error(`${kind} references did not load`);
    await new Promise(resolve => requestAnimationFrame(resolve));
  }
  return performance.now() - start;
}'''
REFERENCES_FILTER = '''async () => {
  const section = document.querySelector('[data-refs=linked]');
  const heading = section.querySelector('h2');
  section.querySelector('.filter').click();
  for (let i = 0; !section.querySelector('dialog[open] .chip'); i++) {
    if (i > 500) throw new Error('the filter dialog did not open');
    await new Promise(resolve => setTimeout(resolve, 20));
  }
  const before = heading.textContent;
  const start = performance.now();
  // Removing a starting filter always changes the count; a new include might not.
  section.querySelector('dialog .chip').click();
  while (heading.textContent === before) {
    if (performance.now() - start > 10000) throw new Error('the filter change did not change the count');
    await new Promise(resolve => requestAnimationFrame(resolve));
  }
  await new Promise(resolve => requestAnimationFrame(resolve));
  const elapsed = performance.now() - start;
  section.querySelector('dialog').close();
  return elapsed;
}'''
ZOOM_PROBE = '''async ([bullets, done]) => {
  const all = [...document.querySelectorAll(bullets)];
  const bullet = all[Math.floor(all.length / 2)];
  const frame = () => new Promise(resolve => requestAnimationFrame(resolve));
  bullet.scrollIntoView();
  await frame();
  const start = performance.now();
  bullet.click();
  while (!document.querySelector(done)) {
    await frame();
    if (performance.now() - start > 60000) throw new Error('zoomed view did not appear');
  }
  await frame();
  return performance.now() - start;
}'''
# Logseq scrolls #main-content-container; lsg scrolls the window.
SCROLL_TO_BOTTOM = '''() => {
  const box = document.querySelector('#main-content-container');
  if (box) box.scrollTop = box.scrollHeight;
  window.scrollTo(0, document.documentElement.scrollHeight);
}'''

PROBE = '''
(() => {
  performance.setResourceTimingBufferSize(100000);
  const state = window.__parity = {title: null, peak: 0};
  const sample = () => {
    const used = performance.memory && performance.memory.usedJSHeapSize;
    if (used > state.peak) state.peak = used;
  };
  setInterval(sample, 100);
  const check = () => {
    if (state.title !== null) return;
    const element = document.querySelector(%s);
    if (!element || !element.getClientRects().length) return;
    requestAnimationFrame(() => {
      if (state.title !== null) return;
      state.title = performance.now();
      sample();
    });
  };
  new MutationObserver(check).observe(document, {childList: true, subtree: true});
  document.addEventListener('DOMContentLoaded', check);
})();
'''

COLLECT = '''() => {
  const title = window.__parity.title;
  const entries = performance.getEntriesByType('navigation').concat(performance.getEntriesByType('resource'));
  let data = 0, script = 0;
  for (const entry of entries) {
    if (entry.startTime > title) continue;
    data += entry.encodedBodySize;
    if (entry.initiatorType === 'script' || /\\.js(\\?|$)/.test(entry.name)) script += entry.decodedBodySize;
  }
  const paint = performance.getEntriesByName('first-contentful-paint')[0];
  return {title_ms: title, fcp_ms: paint ? paint.startTime : null, data_before_title: data,
          // Inline JavaScript only: a data element such as <script type="application/json"
          // data-lsg-page> runs no code, and its size already counts in the page's data.
          script_before_title: script + [...document.scripts]
            .filter(s => !s.src && /^(|module|(text|application)\\/javascript)$/i.test(s.type.trim()))
            .reduce((total, s) => total + new Blob([s.textContent]).size, 0), peak_heap: window.__parity.peak};
}'''

SEARCH_PROBE = '''(controls) => {
  window.__search?.dispose?.();
  const state = window.__search = {keys: [], changes: [], completions: []};
  const keydown = event => state.keys.push(event.timeStamp);
  document.addEventListener('keydown', keydown, true);
  const input = () => document.querySelector(controls.input);
  let observer;
  if (controls.drawn) {
    // lsg advances the drawn attribute each time it draws the result list for the input, with a
    // placeholder line in block rows whose chunk is still loading; record what it showed.
    observer = new MutationObserver(() => state.completions.push([performance.now(), input()?.value ?? '']));
    observer.observe(document, {attributes: true, subtree: true, attributeFilter: [controls.drawn]});
  } else {
    observer = new MutationObserver(() => state.changes.push(performance.now()));
    observer.observe(document.querySelector(controls.results), {childList: true, subtree: true, characterData: true});
  }
  state.dispose = () => { document.removeEventListener('keydown', keydown, true); observer.disconnect(); };
}'''
SEARCH_COLLECT = '''() => {
  const state = window.__search;
  const first = state.keys.length ? state.keys[0] : performance.now();
  const resources = performance.getEntriesByType('resource').filter(e => e.startTime >= first)
    .map(e => [e.startTime, e.name, e.encodedBodySize, e.responseEnd]);
  return {keys: state.keys, changes: state.changes, completions: state.completions, resources};
}'''
# lsg's first page result once a query is typed. Logseq's list shows a count beside each group
# heading and no stable row element, so its first result is not read.
FIRST_RESULT = '''(controls) => {
  const row = controls.drawn && document.querySelector('[data-lsg-search-group=pages] [role=option]');
  return row ? row.innerText.split('\\n').map(line => line.trim()).find(Boolean) ?? null : null;
}'''
# From the Cmd/Ctrl+K keydown: the time the dialog shows, then the time it lists page results for
# the query typed as soon as the input appears. lsg lists them when it first draws the result list
# for the query, without waiting for block rows' record chunks; Logseq when its Pages group appears.
OPEN_WATCH = '''(controls) => {
  window.__open?.dispose?.();
  const state = window.__open = {key: null, visible: null, pages: null, query: null, completed: false};
  const keydown = event => { if (state.key === null) state.key = event.timeStamp; };
  document.addEventListener('keydown', keydown, true);
  const input = () => document.querySelector(controls.input);
  const shown = () => {
    const element = document.querySelector(controls.visible);
    return element && element.getClientRects().length;
  };
  const pages = controls.pages ? new Function('return ' + controls.pages) : () => state.completed;
  const check = () => {
    if (state.visible === null && shown()) requestAnimationFrame(() => { state.visible ??= performance.now(); });
    if (state.pages === null && state.query !== null && input()?.value === state.query && pages()) {
      state.pages = performance.now();
    }
  };
  const observer = new MutationObserver(records => {
    if (controls.drawn && state.query !== null && input()?.value === state.query
        && records.some(r => r.attributeName === controls.drawn)) state.completed = true;
    check();
  });
  observer.observe(document, {childList: true, subtree: true, attributes: true, characterData: true});
  state.dispose = () => { document.removeEventListener('keydown', keydown, true); observer.disconnect(); };
}'''


def open_page(browser, profile, selector):
    settings = PROFILES[profile]
    context = browser.new_context(viewport=settings['viewport'], device_scale_factor=settings['scale'],
                                  is_mobile=settings['mobile'], has_touch=settings['mobile'], color_scheme='light')
    context.add_init_script(PROBE % json.dumps(selector))
    page = context.new_page()
    cdp = context.new_cdp_session(page)
    cdp.send('Network.enable')
    cdp.send('Network.setCacheDisabled', {'cacheDisabled': True})
    cdp.send('Performance.enable')
    if settings['cpu'] > 1:
        cdp.send('Emulation.setCPUThrottlingRate', {'rate': settings['cpu']})
    network = settings['network']
    if network:
        cdp.send('Network.emulateNetworkConditions', {
            'offline': False, 'latency': network['latency'],
            'downloadThroughput': network['download_kbps'] * 1000 / 8,
            'uploadThroughput': network['upload_kbps'] * 1000 / 8,
        })
    return context, page, cdp


def wait_loaded(page, profile):
    page.wait_for_function('window.__parity && window.__parity.title !== null',
                           timeout=PROFILES[profile]['timeout_ms'], polling=100)
    try:
        page.wait_for_load_state('networkidle', timeout=PROFILES[profile]['timeout_ms'])
    except Exception:  # A page that keeps polling still has a title time worth recording.
        pass
    page.wait_for_timeout(2000)


def heap_now(cdp):
    found = {m['name']: m['value'] for m in cdp.send('Performance.getMetrics')['metrics']}
    return found.get('JSHeapUsedSize', 0)


def measure_load(browser, url, build, profile):
    context, page, cdp = open_page(browser, profile, serve.TITLE_SELECTORS[build])
    try:
        page.goto(url, wait_until='commit', timeout=PROFILES[profile]['timeout_ms'])
        wait_loaded(page, profile)
        result = page.evaluate(COLLECT)
        result['peak_heap'] = max(result['peak_heap'] or 0, heap_now(cdp))
        return result
    except Exception as error:  # Playwright raises its own TimeoutError type.
        return {'error': f'{type(error).__name__}: {str(error).splitlines()[0]}'}
    finally:
        context.close()


def collect_garbage(cdp):
    cdp.send('HeapProfiler.collectGarbage')
    return heap_now(cdp)


def search_resources(page, before, build):
    """Requests since resource entry `before`: lsg's search files, or every request for Logseq."""
    entries = page.evaluate('(before) => performance.getEntriesByType("resource").slice(before)'
                            '.map(e => [e.name, e.encodedBodySize, e.decodedBodySize])', before)
    if build == 'lsg':
        entries = [e for e in entries if SEARCH_FILES.search(e[0])]
    return {'requests': len(entries), 'transfer': sum(e[1] for e in entries), 'decoded': sum(e[2] for e in entries)}


def close_search(page, controls):
    """Press Escape until the dialog closes; lsg clears the input and a filter first."""
    for _ in range(4):
        if not page.is_visible(controls['visible']):
            return
        page.keyboard.press('Escape')
        page.wait_for_timeout(100)


def measure_search(browser, url, build, profile, queries):
    """Open search with Cmd/Ctrl+K, type the first query at once, then each query a key at a time.

    Records the time to the dialog and to the first query's page results, the bytes the first
    open fetched, each keystroke's latency and bytes, whether it fetched a shard, and the heap
    growth after the whole query list.
    """
    controls = SEARCH[build]
    if controls is None:
        return {'note': 'no search'}
    timeout = PROFILES[profile]['timeout_ms']
    context, page, cdp = open_page(browser, profile, serve.TITLE_SELECTORS[build])
    try:
        page.goto(url, wait_until='commit', timeout=timeout)
        wait_loaded(page, profile)
        if page.query_selector(controls['open']) is None:
            return {'note': 'no search'}
        page.wait_for_selector(controls['open'], state='visible', timeout=30_000)
        page_load = page.evaluate(COLLECT)
        eager = sum(1 for name in page.evaluate('performance.getEntriesByType("resource").map(e => e.name)')
                    if SEARCH_FILES.search(name))
        resources_before = page.evaluate('performance.getEntriesByType("resource").length')
        before_heap = collect_garbage(cdp)
        page.evaluate(OPEN_WATCH, controls)
        page.keyboard.press('ControlOrMeta+k')
        page.wait_for_function('window.__open.visible !== null', timeout=timeout, polling=50)
        page.wait_for_selector(controls['input'], state='visible', timeout=timeout)
        page.evaluate('(query) => { window.__open.query = query; }', queries[0])
        page.keyboard.type(queries[0])
        page.wait_for_function('window.__open.pages !== null', timeout=timeout, polling=50)
        opened = page.evaluate('({key: window.__open.key, visible: window.__open.visible, pages: window.__open.pages})')
        page.evaluate('window.__open.dispose()')
        fetched = search_resources(page, resources_before, build)
        result = {'dialog_ms': opened['visible'] - opened['key'], 'first_results_ms': opened['pages'] - opened['key'],
                  'first_open_requests': fetched['requests'], 'first_open_transfer': fetched['transfer'],
                  'first_open_decoded': fetched['decoded'], 'page_load': page_load,
                  'eager_search_requests': eager}
        if build == 'lsg':
            close_search(page, controls)
            before_warm = page.evaluate('performance.getEntriesByType("resource").length')
            started = page.evaluate('performance.now()')
            page.keyboard.press('ControlOrMeta+k')
            page.wait_for_selector(controls['ready'], timeout=timeout)
            result['warm_open_ms'] = page.evaluate('performance.now()') - started
            result['warm_open_requests'] = search_resources(page, before_warm, build)['requests']
        latencies, fetches, per_query = [], [], []
        for query in queries:
            page.fill(controls['input'], '')
            page.wait_for_timeout(1000)
            page.evaluate(SEARCH_PROBE, controls)
            for character in query:
                page.keyboard.type(character)
                page.wait_for_timeout(KEY_GAP_MS)
            page.wait_for_timeout(2000)
            state = page.evaluate(SEARCH_COLLECT)
            if build == 'lsg':
                values = [query[:index + 1] for index in range(len(state['keys']))]
                these = metrics.completion_latencies(state['keys'], values, state['completions'])
                files = [r for r in state['resources'] if SEARCH_FILES.search(r[1])]
            else:
                these = metrics.keystroke_latencies(state['keys'], state['changes'])
                files = state['resources']
            got = metrics.keystroke_fetches(state['keys'], files, SHARD_FILE)
            latencies += these
            fetches += got
            per_query.append({'query': query, 'first_result': page.evaluate(FIRST_RESULT, controls),
                              **query_summary(these, got)})
        result['heap_growth'] = max(0, collect_garbage(cdp) - before_heap)
        return {**result, **keystroke_summary(latencies, fetches), 'queries': per_query}
    except Exception as error:
        return {'error': f'{type(error).__name__}: {str(error).splitlines()[0]}'}
    finally:
        context.close()


def query_summary(latencies, fetches):
    """One query's keystrokes: how many, how many went unanswered, the 95th percentile and the last
    keystroke's latency, and what the query downloaded."""
    measured = [v for v in latencies if v is not None]
    return {'keystrokes': len(latencies), 'unchanged': len(latencies) - len(measured),
            'p95_ms': metrics.percentile(measured, 0.95), 'last_ms': latencies[-1] if latencies else None,
            'cold_keystrokes': sum(f['shard'] for f in fetches), 'bytes': sum(f['bytes'] for f in fetches)}


def keystroke_summary(latencies, fetches):
    """Percentiles of every keystroke, of those that fetched or waited for a shard (cold) and of the rest (warm)."""
    measured = [v for v in latencies if v is not None]
    cold = [v for v, f in zip(latencies, fetches) if f['shard'] and v is not None]
    warm = [v for v, f in zip(latencies, fetches) if not f['shard'] and v is not None]
    # Warm keystrokes that downloaded nothing: the ones that waited for no record chunk either.
    idle = [v for v, f in zip(latencies, fetches) if not f['bytes'] and not f['shard'] and v is not None]
    sizes = [f['bytes'] for f in fetches]
    return {'keystrokes': len(latencies), 'unchanged': len(latencies) - len(measured),
            'p50_ms': metrics.percentile(measured, 0.5), 'p95_ms': metrics.percentile(measured, 0.95),
            'cold_keystrokes': sum(f['shard'] for f in fetches), 'cold_p95_ms': metrics.percentile(cold, 0.95),
            'warm_p95_ms': metrics.percentile(warm, 0.95), 'chunk_keystrokes': sum(
                1 for f in fetches if f['bytes'] and not f['shard']), 'idle_p95_ms': metrics.percentile(idle, 0.95),
            'keystroke_bytes_max': max(sizes, default=0), 'keystroke_bytes_p95': metrics.percentile(sizes, 0.95)}


def measure_feed(browser, url, build, profile):
    """Scroll the journals feed until it shows ten later batches; record the journals shown and peak heap."""
    context, page, cdp = open_page(browser, profile, serve.TITLE_SELECTORS[build])
    selector = FEED_TITLES[build]
    try:
        page.goto(url, wait_until='commit', timeout=PROFILES[profile]['timeout_ms'])
        wait_loaded(page, profile)
        start = time.monotonic()
        shown = page.locator(selector).count()
        while shown < FEED_JOURNALS:
            page.evaluate(SCROLL_TO_BOTTOM)
            page.mouse.wheel(0, 2000)
            try:
                page.wait_for_function(f'document.querySelectorAll({json.dumps(selector)}).length > {shown}',
                                       timeout=30_000, polling=100)
            except Exception:  # The feed has no later journals.
                break
            shown = page.locator(selector).count()
        elapsed = (time.monotonic() - start) * 1000
        page.wait_for_timeout(1000)
        peak = max(page.evaluate('window.__parity.peak') or 0, heap_now(cdp))
        return {'journals': shown, 'peak_heap': peak, 'scroll_ms': elapsed}
    except Exception as error:
        return {'error': f'{type(error).__name__}: {str(error).splitlines()[0]}'}
    finally:
        context.close()


def measure_zoom(browser, url, build, profile):
    """Click the bullet of a nested block halfway down the page; time until the zoomed view is painted."""
    context, page, _ = open_page(browser, profile, serve.TITLE_SELECTORS[build])
    try:
        page.goto(url, wait_until='commit', timeout=PROFILES[profile]['timeout_ms'])
        wait_loaded(page, profile)
        return {'zoom_ms': page.evaluate(ZOOM_PROBE, list(ZOOM[build]))}
    except Exception as error:
        return {'error': f'{type(error).__name__}: {str(error).splitlines()[0]}'}
    finally:
        context.close()


def measure_references(browser, url, profile):
    """Open Linked References, change the filter, open Unlinked References and scroll both to the end."""
    context, page, cdp = open_page(browser, profile, serve.TITLE_SELECTORS['lsg'])
    try:
        page.goto(url, wait_until='commit', timeout=PROFILES[profile]['timeout_ms'])
        wait_loaded(page, profile)
        result = {'open_ms': page.evaluate(REFERENCES_OPEN, 'linked')}
        result['filter_ms'] = page.evaluate(REFERENCES_FILTER)
        page.evaluate('() => sessionStorage.clear()')
        result['unlinked_open_ms'] = page.evaluate(REFERENCES_OPEN, 'unlinked')
        # Each scroll to the end loads at most one more file per section; stop when none arrives.
        for _ in range(100):
            before = page.evaluate('document.querySelectorAll(".references-blocks-item").length')
            page.evaluate(SCROLL_TO_BOTTOM)
            try:
                page.wait_for_function(f'document.querySelectorAll(".references-blocks-item").length > {before}',
                                       timeout=5_000, polling=100)
            except Exception:  # Every file has loaded.
                break
        page.wait_for_timeout(1000)
        result['groups'] = page.evaluate('document.querySelectorAll(".references-blocks-item").length')
        result['peak_heap'] = max(page.evaluate('window.__parity.peak') or 0, heap_now(cdp))
        return result
    except Exception as error:
        return {'error': f'{type(error).__name__}: {str(error).splitlines()[0]}'}
    finally:
        context.close()


ALL_PAGES_QUERIES = ['mise', 'logseq', 'tmux', 'microfreak preset', 'cli tool', 'garden', 'python', 'rust',
                     'a', 'zz', 'keyshort', 'gitp', 'week', 'docker', 'aws', 'q', 'entity', 'readwise',
                     'claude code', 'vim']
ALL_PAGES_PROBE = '''async (queries) => {
  const box = document.querySelector('.all-pages');
  const settle = () => new Promise((resolve) => setTimeout(resolve, 0));
  const start = performance.now();
  // As in Logseq, each click flips the shared direction: Page name ascending, then Backlinks descending.
  box.querySelector('th.name .sort').click();
  box.querySelector('th.backlinks .sort').click();
  while (box.querySelector('th.backlinks')?.getAttribute('aria-sort') !== 'descending') {
    if (performance.now() - start > 120000) throw new Error('page list did not load');
    await new Promise((resolve) => setTimeout(resolve, 20));
  }
  const sortMs = performance.now() - start;
  const first = box.querySelector('tbody td.name').textContent;
  const input = box.querySelector('.search');
  const times = [];
  for (const query of queries) {
    input.value = query;
    const t = performance.now();
    input.dispatchEvent(new KeyboardEvent('keydown', {key: 'Enter', bubbles: true}));
    await settle();
    times.push(performance.now() - t);
  }
  times.sort((a, b) => a - b);
  return {sort_ms: sortMs, first, search_p95_ms: times[Math.ceil(times.length * 0.95) - 1],
          search_p50_ms: times[Math.floor(times.length / 2)]};
}'''


def measure_all_pages(browser, url, profile):
    """Sort All pages by Backlinks, descending, which loads the page list, then search on Enter for each query."""
    context, page, cdp = open_page(browser, profile, serve.TITLE_SELECTORS['lsg'])
    try:
        page.goto(url, wait_until='commit', timeout=PROFILES[profile]['timeout_ms'])
        wait_loaded(page, profile)
        before = page.evaluate("performance.getEntriesByType('resource').some(e => e.name.includes('_pages/'))")
        result = page.evaluate(ALL_PAGES_PROBE, ALL_PAGES_QUERIES)
        result['list_before_interaction'] = before
        result['peak_heap'] = max(page.evaluate('window.__parity.peak') or 0, heap_now(cdp))
        return result
    except Exception as error:
        return {'error': f'{type(error).__name__}: {str(error).splitlines()[0]}'}
    finally:
        context.close()


def measure_hierarchy(browser, url, profile):
    """Scroll the Hierarchy list to its end, loading every fragment file, and read the peak heap."""
    context, page, cdp = open_page(browser, profile, serve.TITLE_SELECTORS['lsg'])
    try:
        page.goto(url, wait_until='commit', timeout=PROFILES[profile]['timeout_ms'])
        wait_loaded(page, profile)
        result = {'inline_rows': page.evaluate(HIERARCHY_ROWS)}
        # Each scroll to the end loads at most one more file; stop when none arrives.
        for _ in range(100):
            before = page.evaluate(HIERARCHY_ROWS)
            page.evaluate(SCROLL_TO_BOTTOM)
            try:
                page.wait_for_function(f'{HIERARCHY_ROWS} > {before}', timeout=5_000, polling=100)
            except Exception:  # Every file has loaded.
                break
        page.wait_for_timeout(1000)
        result['rows'] = page.evaluate(HIERARCHY_ROWS)
        result['peak_heap'] = max(page.evaluate('window.__parity.peak') or 0, heap_now(cdp))
        return result
    except Exception as error:
        return {'error': f'{type(error).__name__}: {str(error).splitlines()[0]}'}
    finally:
        context.close()


def measure_build(settings, baseline=None):
    """Seconds to publish the whole garden with the run's lsg options, and without journals or search.

    With a baseline binary, such as an lsg built before a feature, also time it with the run's
    options so the feature's build slowdown can be checked.
    """
    lsg = common.lsg_binary()
    options = settings['lsg_options']
    variants = [options] + [[o for o in options if o != flag] for flag in ('--journals', '--search') if flag in options]
    rows = []
    with tempfile.TemporaryDirectory(prefix='lsg-build-time-') as temp:
        for number, chosen in enumerate(variants):
            rows.append({'build': 'lsg', 'journals': '--journals' in chosen, 'search': '--search' in chosen,
                         'seconds': time_publish(lsg, settings['garden'], Path(temp) / str(number), chosen)})
        if baseline:
            rows.append({'build': 'lsg', 'baseline': str(baseline), 'journals': '--journals' in options,
                         'search': '--search' in options,
                         'seconds': time_publish(baseline, settings['garden'], Path(temp) / 'baseline', options)})
    return rows


def build_variants(rows):
    """Map (journals, search) to seconds for the rows timed without a baseline binary."""
    return {(row['journals'], row.get('search', False)): row['seconds'] for row in rows if 'baseline' not in row}


def build_over_budget(variant, builds, budgets):
    """True when a build is more than its feature's slowdown budget above the build without it."""
    journals, search = variant
    checks = [((False, search), budgets.get('journals', {}).get('build_slowdown_pct'))] if journals else []
    if search:
        checks.append(((journals, False), budgets.get('search', {}).get('build_slowdown_pct')))
    return any(other in builds and limit is not None and builds[variant] > builds[other] * (1 + limit / 100)
               for other, limit in checks)


def baseline_slowdown_budget(budgets):
    """The latest feature's whole-garden build budget against a --baseline-lsg binary.

    Site size, then loading from every folder, then All pages, then Hierarchy, then reference
    sections, then code.
    """
    return next((budgets[table]['build_slowdown_pct']
                 for table in ('site', 'loading', 'all_pages', 'hierarchy', 'references', 'code')
                 if 'build_slowdown_pct' in budgets.get(table, {})), None)


def build_label(variant):
    journals, search = variant
    return f"{'with' if journals else 'without'} journals, {'with' if search else 'without'} search"


BUILD_RUNS = 3


def time_publish(lsg, garden, output, options, runs=BUILD_RUNS):
    """The fastest of `runs` publishes, so other work on the machine skews the comparison less."""
    command = [str(lsg), 'publish', '--graph', garden, '--output', str(output), *options]
    times = []
    for _ in range(runs):
        shutil.rmtree(output, ignore_errors=True)
        start = time.monotonic()
        subprocess.run(command, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        times.append(time.monotonic() - start)
    return min(times)


def merge(kept, measured, builds, key):
    """Keep earlier rows for builds not measured now, in the order of the new rows."""
    rows = {tuple(r[k] for k in key): r for r in kept if r['build'] not in builds}
    rows.update({tuple(r[k] for k in key): r for r in measured})
    order = {name: index for index, name in enumerate(('logseq', 'lsg'))}
    return sorted(rows.values(), key=lambda r: (*[_position(kept + measured, r, key[:-1])], order[r['build']]))


def _position(rows, row, key):
    for index, other in enumerate(rows):
        if all(other[k] == row[k] for k in key):
            return [index]
    return [len(rows)]


def fmt(field, value):
    if value is None:
        return '–'
    _, divisor, _ = metrics.MEASURES[field]
    scaled = value / divisor
    return f'{scaled:,.0f}' if scaled >= 100 else f'{scaled:,.1f}'


HEADING = re.compile(r'(#+) ')
# A block at the depth of a section heading: the next section, or the end of the one before.
SECTION_SIBLING = re.compile(r'\t?- ')


def outline(lines):
    """Logseq outline blocks for report Markdown: a heading of level n is a block at depth n - 1 that
    holds what follows it, and each paragraph, list item and table is one block."""
    blocks, depth, in_table = [], 0, False
    for line in lines:
        heading = HEADING.match(line)
        if heading:
            depth = len(heading.group(1))
            blocks.append('\t' * (depth - 1) + '- ' + line)
        elif line.startswith('|'):
            blocks.append('\t' * depth + ('  ' if in_table else '- ') + line)
        elif line.strip():
            blocks.append('\t' * depth + '- ' + line.removeprefix('- '))
        in_table = line.startswith('|')
    return blocks


def page_text(lines):
    """The Performance page for a whole report: its properties, title and summary, then the report."""
    blocks = outline(lines)
    if blocks and blocks[0].startswith('- # '):
        blocks = blocks[1:]
    return '\n'.join(PAGE_HEAD + blocks) + '\n'


def read_page():
    """The Performance page's lines, or its head alone when the page does not exist yet."""
    if not PERFORMANCE_PAGE.exists():
        return list(PAGE_HEAD)
    return PERFORMANCE_PAGE.read_text(encoding='utf-8').splitlines()


def section_span(lines, name):
    """The line range of the page's `## name` heading block and its children, or None."""
    heading = f'\t- ## {name}'
    if heading not in lines:
        return None
    start = lines.index(heading)
    end = start + 1
    while end < len(lines) and not SECTION_SIBLING.match(lines[end]):
        end += 1
    return start, end


def replace_sections(lines, names, section_lines, before=()):
    """Page lines with the `names` heading blocks replaced by section_lines, report Markdown for
    those sections. The new blocks take the place of the first old one; when the page has none of
    them, they go before the first section in `before` that the page has, or at the end."""
    spans = sorted(span for span in (section_span(lines, name) for name in names) if span)
    for start, end in reversed(spans):
        del lines[start:end]
    if spans:
        position = spans[0][0]
    else:
        following = [span[0] for span in (section_span(lines, name) for name in before) if span]
        position = min(following) if following else len(lines)
        while position == len(lines) and lines and not lines[-1].strip():
            lines.pop()
            position = len(lines)
    return lines[:position] + outline(section_lines) + lines[position:]


def section_names(lines):
    return [line.removeprefix('\t- ## ') for line in lines if line.startswith('\t- ## ')]


def whole_report(lines, report_lines):
    """Page lines for a whole report: its head and sections, and the page's other sections, such as
    those a feature flag records, where they were. A section new to the page follows the report
    section before it."""
    new = page_text(report_lines).splitlines()
    names = section_names(new)
    head = new[:section_span(new, names[0])[0]] if names else new
    sections = {name: new[slice(*section_span(new, name))] for name in names}
    order = section_names(lines)
    for index, name in enumerate(names):
        if name not in order:
            order.insert(order.index(names[index - 1]) + 1 if index else 0, name)
    result = list(head)
    for name in order:
        result += sections[name] if name in sections else lines[slice(*section_span(lines, name))]
    return result


def record_sections(names, section_lines, before=()):
    """Replace the named sections of the Performance page with section_lines."""
    lines = replace_sections(read_page(), names, section_lines, before)
    PERFORMANCE_PAGE.write_text('\n'.join(lines) + '\n', encoding='utf-8')


SITE_SIZE_SECTION = 'Site size'


def site_sizes(run):
    """The file count and size in MB of the run's Logseq build and of each part of its lsg build."""
    logseq = run / 'logseq'
    sizes = {'lsg': {'files': 0, 'mb': 0.0, 'parts': publish_bench.site_parts(run / 'site')}}
    settings = run / 'settings.json'
    if settings.exists():
        settings = json.loads(settings.read_text(encoding='utf-8'))
        sizes['measured'] = (f"{datetime.now(timezone.utc):%Y-%m-%d}, `lsg` {settings['lsg_version']} "
                             f"({settings['lsg_commit'][:7]}) on garden commit {settings['garden_commit'][:7]}")
    sizes['lsg']['files'], size = publish_bench.output_size(run / 'site')
    sizes['lsg']['mb'] = round(size / 1_000_000, 1)
    if logseq.exists():
        files, size = publish_bench.output_size(logseq)
        sizes['logseq'] = {'files': files, 'mb': round(size / 1_000_000, 1)}
    return sizes


PART_LABELS = {'page_html': 'Page HTML at the site root', '_refs': '`_refs/`', 'assets': '`assets/`',
               'search': 'Search files', '_graph': '`_graph/`', 'other': 'Everything else'}


def site_size_markdown(sizes, budgets):
    """The Site size section: both builds' files and sizes, and the lsg build's parts against the
    [site] budgets."""
    limits = budgets.get('site', {})
    lsg = sizes['lsg']
    lines = ['## Site size', '',
             'Files and sizes as written, before any server compresses them. GitHub Pages serves at most 1 GB. '
             '**Bold** marks a size over its `[site]` budget.'
             + (f" Measured {sizes['measured']}." if 'measured' in sizes else ''), '',
             '| Build | Part | Files | Size (MB) |', '| --- | --- | ---: | ---: |']
    if 'logseq' in sizes:
        lines.append(f"| logseq | Whole site | {sizes['logseq']['files']:,} | {sizes['logseq']['mb']:,.1f} |")
    lines.append(f"| lsg | Whole site | {lsg['files']:,} | {_marked(f'{lsg['mb']:,.1f}', lsg['mb'], limits.get('site_mb'))} |")
    part_limits = {'page_html': limits.get('page_html_mb'), '_refs': limits.get('refs_mb')}
    for name, part in lsg['parts'].items():
        size = _marked(f"{part['mb']:,.1f}", part['mb'], part_limits.get(name))
        lines.append(f"| lsg | {PART_LABELS[name]} | {part['files']:,} | {size} |")
    return lines


def record_site_size(run, budgets):
    """Measure the run's two sites and replace the Site size section of the Performance page."""
    lines = site_size_markdown(site_sizes(run), budgets)
    print('\n'.join(lines))
    record_sections([SITE_SIZE_SECTION], lines, before=[f'Journals feed after {FEED_BATCHES} later batches'])


def markdown(results, budgets):
    lines = ['# Performance', '']
    lines += [f'- {key}: {value}' for key, value in results['summary'].items()]
    loads = {}
    for row in results['pages']:
        if 'loads' in row:
            loads.setdefault(row['build'], set()).add(row['loads'])
    lines += [f"- loads per page, {build}: {', '.join(map(str, sorted(counts)))}" for build, counts in sorted(loads.items())]
    lines += ['', 'Medians of the page loads. **Bold** marks an `lsg` value over its budget in '
              f'[`docs/parity/budgets.toml`]({REPO_FILE}docs/parity/budgets.toml).', '',
              '## Page loads', '',
              '| Page | Profile | Build | ' + ' | '.join(m[2] for m in metrics.MEASURES.values()) + ' |',
              '| --- | --- | --- | ' + ' | '.join('---:' for _ in metrics.MEASURES) + ' |']
    for row in results['pages']:
        if 'missing' in row or 'error' in row:
            note = 'missing from this build' if 'missing' in row else row['error']
            lines.append(f"| {row['page']} | {row['profile']} | {row['build']} | {note} |" + ' |' * (len(metrics.MEASURES) - 1))
            continue
        cells = []
        for field in metrics.MEASURES:
            text = fmt(field, row[field])
            if metrics.over_budget(row['build'], row['profile'], field, row[field], budgets):
                text = f'**{text}**'
            cells.append(text)
        lines.append(f"| {row['page']} | {row['profile']} | {row['build']} | " + ' | '.join(cells) + ' |')
    feed_limit = budgets.get('journals', {}).get('scroll_heap_mb')
    if results.get('site_size'):
        lines += [''] + site_size_markdown(results['site_size'], budgets)
    lines += ['', f'## Journals feed after {FEED_BATCHES} later batches', '',
              f'The home page scrolled until it shows {FEED_JOURNALS} journals or runs out. '
              'The phone heap budget applies to `lsg`.', '',
              '| Profile | Build | Journals shown | Peak JS heap (MB) | Time to load the batches (ms) |',
              '| --- | --- | ---: | ---: | ---: |']
    for row in results.get('feed', []):
        if 'error' in row:
            lines.append(f"| {row['profile']} | {row['build']} | {row['error']} | | |")
            continue
        heap = f"{row['peak_heap'] / 1_000_000:,.1f}"
        if (row['build'] == 'lsg' and row['profile'] == 'phone' and feed_limit is not None
                and row['peak_heap'] > feed_limit * 1_000_000):
            heap = f'**{heap}**'
        lines.append(f"| {row['profile']} | {row['build']} | {row['journals']} | {heap} | {row['scroll_ms']:,.0f} |")
    builds = build_variants(results.get('build', []))
    if builds:
        lines += ['', '## Whole-garden build time', '',
                  '`lsg publish` with the run\'s options, then without `--journals` and without `--search`, '
                  f'each the fastest of {BUILD_RUNS} runs. '
                  '**Bold** marks a build more than the `[journals]` or `[search]` `build_slowdown_pct` above '
                  'the build without that feature.', '',
                  '| Build | Seconds |', '| --- | ---: |']
        for variant, seconds in sorted(builds.items(), key=lambda item: (-item[0][0], -item[0][1])):
            text = f'{seconds:,.1f}'
            if build_over_budget(variant, builds, budgets):
                text = f'**{text}**'
            lines.append(f'| {build_label(variant)} | {text} |')
    for row in results.get('build', []):
        variant = (row['journals'], row.get('search', False))
        if 'baseline' not in row or variant not in builds:
            continue
        slowdown = baseline_slowdown_budget(budgets)
        current = builds[variant]
        text = f'{current:,.1f}'
        if slowdown is not None and current > row['seconds'] * (1 + slowdown / 100):
            text = f'**{text}**'
        lines += ['', f"Against the baseline `{Path(row['baseline']).name}` with the same options: "
                  f"{row['seconds']:,.1f} seconds, this build {text} seconds "
                  f"({(current / row['seconds'] - 1) * 100:+.0f}%)."]
    zoom_rows = results.get('zoom', [])
    if zoom_rows:
        lines += ['', f'## Block zoom on {ZOOM_PAGE}', '',
                  'Time from clicking the bullet of a nested block halfway down the page to the zoomed view.', '',
                  '| Profile | Build | Zoom (ms) |', '| --- | --- | ---: |']
        for row in zoom_rows:
            if 'error' in row:
                lines.append(f"| {row['profile']} | {row['build']} | {row['error']} |")
                continue
            text = f"{row['zoom_ms']:,.0f}"
            limit = budgets.get('outline', {}).get(f"zoom_ms_{row['profile']}")
            if row['build'] == 'lsg' and limit is not None and row['zoom_ms'] > limit:
                text = f'**{text}**'
            lines.append(f"| {row['profile']} | {row['build']} | {text} |")
    limits = budgets.get('references', {})
    reference_rows = results.get('references', [])
    if reference_rows:
        lines += ['', f'## Reference sections on {REFERENCES_PAGE}', '',
                  'Time from clicking a section header to its first group, time from clicking a filter chip '
                  'to the new count, and the peak JS heap after opening Linked and Unlinked References and '
                  'scrolling both to the end.', '',
                  '| Profile | Open linked (ms) | Filter change (ms) | Open unlinked (ms) | Groups loaded | Peak JS heap (MB) |',
                  '| --- | ---: | ---: | ---: | ---: | ---: |']
        for row in reference_rows:
            if 'error' in row:
                lines.append(f"| {row['profile']} | {row['error']} | | | | |")
                continue
            def mark(text, value, limit):
                return f'**{text}**' if limit is not None and value > limit else text
            open_limit = limits.get(f"open_ms_{row['profile']}")
            cells = [
                mark(f"{row['open_ms']:,.0f}", row['open_ms'], open_limit),
                mark(f"{row['filter_ms']:,.0f}", row['filter_ms'],
                     limits.get('filter_ms') if row['profile'] == 'desktop' else None),
                mark(f"{row['unlinked_open_ms']:,.0f}", row['unlinked_open_ms'], open_limit),
                f"{row['groups']:,}",
                mark(f"{row['peak_heap'] / 1_000_000:,.1f}", row['peak_heap'] / 1_000_000,
                     limits.get('open_heap_mb') if row['profile'] == 'phone' else None),
            ]
            lines.append(f"| {row['profile']} | " + ' | '.join(cells) + ' |')
    all_pages_rows = results.get('all_pages', [])
    if all_pages_rows:
        limits = budgets.get('all_pages', {})
        lines += ['', '## All pages', '',
                  'Time from clicking `Page name` and then `Backlinks` to the table sorted by Backlinks, descending, which loads the page list; the first row; '
                  'search on Enter for each query once the list has loaded, and the peak JS heap. '
                  f"The page list is {all_pages_rows[0].get('list_gzip', 0) / 1000:,.1f} KB gzip.", '',
                  '| Profile | Sort by Backlinks (ms) | First row | Search median (ms) | Search 95th percentile (ms) | Peak JS heap (MB) |',
                  '| --- | ---: | --- | ---: | ---: | ---: |']
        for row in all_pages_rows:
            if 'error' in row:
                lines.append(f"| {row['profile']} | {row['error']} | | | | |")
                continue
            p95 = f"{row['search_p95_ms']:,.0f}"
            if row['search_p95_ms'] > limits.get(f"search_ms_{row['profile']}", math.inf):
                p95 = f'**{p95}**'
            heap = f"{row['peak_heap'] / 1_000_000:,.1f}"
            if row['profile'] == 'phone' and row['peak_heap'] / 1_000_000 > limits.get('sort_heap_mb', math.inf):
                heap = f'**{heap}**'
            lines.append(f"| {row['profile']} | {row['sort_ms']:,.0f} | {row['first']} | "
                         f"{row['search_p50_ms']:,.0f} | {p95} | {heap} |")
    hierarchy_rows = results.get('hierarchy', [])
    if hierarchy_rows:
        heap_limit = budgets.get('hierarchy', {}).get('scroll_heap_mb')
        lines += ['', f'## Hierarchy on {HIERARCHY_PAGE}', '',
                  'Rows in the page before scrolling, rows after scrolling the list to its end, and the peak '
                  'JS heap.', '',
                  '| Profile | Rows in the page | Rows after scrolling | Peak JS heap (MB) |',
                  '| --- | ---: | ---: | ---: |']
        for row in hierarchy_rows:
            if 'error' in row:
                lines.append(f"| {row['profile']} | {row['error']} | | |")
                continue
            heap = f"{row['peak_heap'] / 1_000_000:,.1f}"
            if row['profile'] == 'phone' and heap_limit is not None and row['peak_heap'] > heap_limit * 1_000_000:
                heap = f'**{heap}**'
            lines.append(f"| {row['profile']} | {row['inline_rows']:,} | {row['rows']:,} | {heap} |")
    lines += search_markdown(results, budgets)
    return '\n'.join(lines) + '\n'


def index_summary(site):
    """The search file sizes recorded beside the browser measurements."""
    sizes = budgets_check.search_index_sizes(site)
    site = Path(site)
    largest_shard, largest_chunk = sizes['shards'][0], sizes['chunks'][0]
    return {'pages': sizes['pages'], 'blocks': sizes['blocks'], 'titles': sizes['titles'],
            'titles_decoded': sizes['titles_decoded'], 'titles_gzip': sizes['titles_gzip'],
            'shard_count': len(sizes['shards']), 'chunk_count': len(sizes['chunks']),
            'largest_shard': {'file': largest_shard[0], 'key': sizes['shard_keys'][largest_shard[0]],
                              'gzip': largest_shard[1]},
            'largest_chunk': {'file': largest_chunk[0], 'gzip': largest_chunk[1]},
            'bootstrap_bytes': next(site.glob('lsg-search-start-*.mjs')).stat().st_size,
            'controller_bytes': next(site.glob('lsg-search-ui-*.mjs')).stat().st_size}


def index_checks(index, budgets):
    """(label, value, limit) for each search file size with a budget."""
    limits = budgets.get('search', {})
    return [('Title index (KB, gzip)', index['titles_gzip'] / 1000, limits.get('titles_gzip_kb')),
            ('Title index (MB, decoded)', index['titles_decoded'] / 1_000_000, limits.get('titles_decoded_mb')),
            (f"Largest shard, words starting `{index['largest_shard']['key']}` (KB, gzip)",
             index['largest_shard']['gzip'] / 1000, limits.get('shard_gzip_kb')),
            ('Largest record chunk (KB, gzip)', index['largest_chunk']['gzip'] / 1000, limits.get('chunk_gzip_kb')),
            ('Search starter (KB)', index['bootstrap_bytes'] / 1000, limits.get('bootstrap_kb'))]


def search_checks(row, budgets):
    """(field, value, limit) for each search measure of one lsg row that has a budget."""
    limits, profile = budgets.get('search', {}), row['profile']
    checks = [('dialog_ms', row.get('dialog_ms'), limits.get(f'dialog_ms_{profile}')),
              ('first_results_ms', row.get('first_results_ms'), limits.get(f'first_results_ms_{profile}')),
              ('cold_p95_ms', row.get('cold_p95_ms'), limits.get(f'cold_keystroke_ms_{profile}')),
              ('warm_p95_ms', row.get('warm_p95_ms'), budgets.get(profile, {}).get('search_p95_ms')),
              ('keystroke_bytes_max', row.get('keystroke_bytes_max'),
               limits['keystroke_gzip_kb'] * 1000 if 'keystroke_gzip_kb' in limits else None),
              ('warm_open_ms', row.get('warm_open_ms'), limits.get(f'warm_open_{profile}_ms'))]
    if profile == 'phone' and 'heap_growth_mb' in limits:
        checks.append(('heap_growth', row.get('heap_growth'), limits['heap_growth_mb'] * 1_000_000))
    return checks


def search_markdown(results, budgets):
    """The search sections of the performance report: file sizes, then both builds in the browser."""
    lines = []
    index = results.get('search_index')
    if index:
        lines += ['', '## Search index', '',
                  f"`lsg`'s search files for {index['pages']:,} pages and {index['blocks']:,} blocks: one title index, "
                  f"{index['shard_count']:,} word shards and {index['chunk_count']:,} record chunks. "
                  '**Bold** marks a value over its `[search]` budget.', '',
                  '| File | Size | Budget |', '| --- | ---: | ---: |']
        for label, value, limit in index_checks(index, budgets):
            text = f'{value:,.1f}' if value < 100 else f'{value:,.0f}'
            if limit is not None and value > limit:
                text = f'**{text}**'
            lines.append(f"| {label} | {text} | {'–' if limit is None else f'{limit:,}'} |")
    rows = [row for row in results.get('search', [])]
    lines += ['', '## Search', '',
              'Cmd/Ctrl+K on the home page, then the first query typed at once: the time from the key to the '
              'dialog and to its page results, and what that first open downloaded. Then each query in '
              f'[`search-queries.txt`]({REPO_FILE}.mise/tasks/parity/search-queries.txt) typed a key every '
              f'{KEY_GAP_MS} ms. A cold keystroke fetches a word shard or is typed while one is still loading; a warm '
              'one does neither. The heap growth is '
              'measured after the whole query list, after garbage collection. **Bold** marks an `lsg` value '
              'over its budget.', '',
              '| Profile | Build | Dialog shown (ms) | First page results (ms) | First open (KB, gzip) '
              '| Cold keystrokes | Cold 95th percentile (ms) | Warm 95th percentile (ms) '
              '| Largest keystroke download (KB, gzip) | Heap growth (MB) |',
              '| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |']
    scale = {'keystroke_bytes_max': 1000, 'heap_growth': 1_000_000}
    for row in rows:
        if 'dialog_ms' not in row:
            lines.append(f"| {row['profile']} | {row['build']} | {row.get('note') or row.get('error')} |" + ' |' * 7)
            continue
        over = {field for field, value, limit in search_checks(row, budgets)
                if row['build'] == 'lsg' and limit is not None and value is not None and value > limit}

        def cell(field, digits=0):
            value = row.get(field)
            if value is None:
                return '–'
            value /= scale.get(field, 1)
            text = f'{value:,.{digits}f}'
            return f'**{text}**' if field in over else text
        lines.append(f"| {row['profile']} | {row['build']} | {cell('dialog_ms')} | {cell('first_results_ms')} | "
                     f"{row['first_open_transfer'] / 1000:,.1f} | {row['cold_keystrokes']} | {cell('cold_p95_ms')} | "
                     f"{cell('warm_p95_ms')} | {cell('keystroke_bytes_max', 1)} | {cell('heap_growth', 1)} |")
    lines += ['', '## Search latency per keystroke', '',
              'Every keystroke of the query list. An unanswered keystroke is one whose results never showed. '
              'An `lsg` keystroke ends when its result list is drawn; block rows whose record chunk is still '
              'loading show a placeholder line until it arrives. The keystrokes that fetched nothing show '
              'the cost of the query alone. '
              '`lsg` reopens the dialog from memory after the first open.', '',
              '| Profile | Build | Keystrokes | Unanswered | Median (ms) | 95th percentile (ms) '
              '| Warm keystrokes that fetched a chunk | 95th percentile of keystrokes that fetched nothing (ms) '
              '| Reopen (ms) | Reopen requests |',
              '| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |']
    for row in rows:
        if 'p95_ms' not in row:
            continue
        reopen = f"{row['warm_open_ms']:,.0f}" if 'warm_open_ms' in row else '–'
        p50, p95, idle = ('–' if row.get(k) is None else f'{row[k]:,.0f}' for k in ('p50_ms', 'p95_ms', 'idle_p95_ms'))
        lines.append(f"| {row['profile']} | {row['build']} | {row['keystrokes']} | {row['unchanged']} | "
                     f"{p50} | {p95} | {row.get('chunk_keystrokes', '–')} | {idle} | {reopen} | "
                     f"{row.get('warm_open_requests', '–')} |")
    query_rows = [(row, query) for row in rows for query in row.get('queries', [])]
    if query_rows:
        lines += ['', '## Search per query', '',
                  'Each query of the list, typed a key every '
                  f'{KEY_GAP_MS} ms: its keystrokes, the 95th percentile and the last keystroke\'s time to the '
                  'drawn results, what the query downloaded, and the first page result `lsg` showed. **Bold** marks '
                  'an `lsg` 95th percentile over the profile\'s cold keystroke budget in `[search]`.', '',
                  '| Query | Profile | Build | Keystrokes | Unanswered | 95th percentile (ms) | Last keystroke (ms) '
                  '| Cold keystrokes | Downloaded (KB, gzip) | First result |',
                  '| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |']
        for row, query in sorted(query_rows, key=lambda pair: (pair[1]['query'], pair[0]['profile'], pair[0]['build'])):
            limit = budgets.get('search', {}).get(f"cold_keystroke_ms_{row['profile']}")
            p95, last = ('–' if query.get(k) is None else f'{query[k]:,.0f}' for k in ('p95_ms', 'last_ms'))
            if row['build'] == 'lsg' and limit is not None and query.get('p95_ms') is not None and query['p95_ms'] > limit:
                p95 = f'**{p95}**'
            first = f"`{query['first_result']}`" if row['build'] == 'lsg' and query.get('first_result') else '–'
            lines.append(f"| `{query['query']}` | {row['profile']} | {row['build']} | {query['keystrokes']} | "
                         f"{query['unchanged']} | {p95} | {last} | {query['cold_keystrokes']} | "
                         f"{query['bytes'] / 1000:,.1f} | {first} |")
    builds = build_variants(results.get('search_build', []))
    if (True, True) in builds and (True, False) in builds:
        with_search, without = builds[(True, True)], builds[(True, False)]
        text = f'{with_search:,.1f}'
        if build_over_budget((True, True), builds, budgets):
            text = f'**{text}**'
        lines += ['', f'Whole-garden build with journals, the fastest of {BUILD_RUNS} runs: {text} seconds with '
                  f'`--search`, {without:,.1f} seconds without ({(with_search / without - 1) * 100:+.0f}%; budget '
                  f"+{budgets.get('search', {}).get('build_slowdown_pct')}%)."]
    return lines


def search_failures(report, budgets):
    """Failure messages for standalone search measurements over a budget or missing."""
    failures = []
    index = report.get('search_index')
    if index:
        failures += [f'{label}: {value:,.1f} exceeds {limit}' for label, value, limit in index_checks(index, budgets)
                     if limit is not None and value > limit]
    for row in report['search']:
        if row.get('build', 'lsg') != 'lsg':
            continue
        profile = row['profile']
        if 'error' in row or 'dialog_ms' not in row:
            failures.append(f"{profile}: search did not open: {row.get('error') or row.get('note')}")
            continue
        if row['unchanged']:
            failures.append(f"{profile}: {row['unchanged']} keystrokes had no drawn results")
        for field, value, limit in search_checks(row, budgets) + [('eager_search_requests', row['eager_search_requests'], 0),
                                                                  ('warm_open_requests', row.get('warm_open_requests'), 0)]:
            if limit is None:
                continue
            if value is None or not math.isfinite(value) or value > limit:
                failures.append(f'{profile}: {field}={value} exceeds {limit} or is unavailable')
    builds = build_variants(report.get('search_build', []))
    if (True, True) in builds and build_over_budget((True, True), builds, budgets):
        failures.append('whole-garden build with --search exceeds its slowdown budget')
    return failures


def search_run(args):
    """The parity run that holds --search-site, if any: its settings and Logseq build sit beside it."""
    if args.run:
        return Path(args.run)
    parent = args.search_site.resolve().parent
    return parent if (parent / 'settings.json').exists() else None


def measure_search_site(args, sync_playwright):
    """Measure search in a built site and, when it is a parity run's site, Logseq's build and build time.

    Writes --search-output (JSON and Markdown); with --record, also docs/parity/search-performance.json
    and the search sections of the Performance page. Fails when an lsg value is over budget.
    """
    budgets = metrics.load_budgets()
    profiles = [p.strip() for p in args.profiles.split(',') if p.strip()]
    builds = [b.strip() for b in args.builds.split(',') if b.strip()]
    queries = serve.fixtures(args.search_queries)
    run = search_run(args)
    logseq_dir = run / 'logseq' if run else None
    if 'logseq' in builds and not (logseq_dir and logseq_dir.exists()):
        print('No Logseq build beside the site; measuring lsg only. Run `mise run parity:compare` for one.')
        builds = [b for b in builds if b != 'logseq']
    site = args.search_site / Path(args.search_path).parent
    rows = []
    with serve.Server(args.search_site) as lsg, sync_playwright() as playwright:
        browser = playwright.chromium.launch(args=['--enable-precise-memory-info'])
        servers = {'lsg': (lsg, args.search_path)}
        with contextlib.ExitStack() as stack:
            if 'logseq' in builds:
                servers['logseq'] = (stack.enter_context(serve.Server(logseq_dir)), serve.LOGSEQ_ROUTES['Home'])
            for profile in profiles:
                for build in ('logseq', 'lsg'):
                    if build not in builds:
                        continue
                    server, path = servers[build]
                    row = {'profile': profile, 'build': build,
                           **measure_search(browser, server.url + path, build, profile, queries)}
                    rows.append(row)
                    print(json.dumps(row), flush=True)
        browser.close()
    summary = {'measured': datetime.now(timezone.utc).strftime('%Y-%m-%d'), 'profiles': ', '.join(profiles)}
    build_rows = []
    if run and 'lsg' in builds:
        settings = json.loads((run / 'settings.json').read_text(encoding='utf-8'))
        garden = Path(settings['garden'])
        summary.update({'garden commit': settings['garden_commit'][:7],
                        'gh-pages commit': common.logseq_build_commit(run, garden)[:7],
                        'lsg': f"{settings['lsg_version']} ({settings['lsg_commit'][:7]})"})
        if '--search' in settings['lsg_options']:
            build_rows = measure_build(settings)
            for row in build_rows:
                print(json.dumps(row), flush=True)
    report = {'summary': summary, 'search_index': index_summary(site), 'pages': [], 'search': rows,
              'search_build': build_rows}
    text = '\n'.join(['# Search performance', ''] + [f'- {k}: {v}' for k, v in summary.items()]
                     + search_markdown(report, budgets)) + '\n'
    if args.search_output:
        args.search_output.write_text(json.dumps(report, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')
        args.search_output.with_suffix('.md').write_text(text, encoding='utf-8')
    if args.record:
        SEARCH_DOC.write_text(json.dumps(report, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')
        record_search_sections(report, budgets)
    print(text)
    failures = search_failures(report, budgets)
    if failures:
        raise SystemExit('\n'.join(failures))


GRAPH_PAGES = ['Foam', 'tmux', 'Person']
GRAPH_MARK = "performance.getEntriesByName('lsg-graph-first-frame').length > 0"
# Samples frame times while the reader pans; FRAME_COLLECT returns the intervals in ms.
FRAME_RECORDER = '''() => {
  const state = window.__frames = {times: [], on: true};
  const step = time => { state.times.push(time); if (state.on) requestAnimationFrame(step); };
  requestAnimationFrame(step);
}'''
FRAME_COLLECT = '''() => {
  const state = window.__frames; state.on = false;
  return state.times.slice(1).map((time, i) => time - state.times[i]);
}'''


def measure_graph(browser, url, profile):
    """Open graph.html: the first frame, a pan and a zoom with frame times, the peak heap, and
    whether the worker loaded although no force changed."""
    context, page, cdp = open_page(browser, profile, 'canvas')
    timeout = PROFILES[profile]['timeout_ms']
    try:
        page.goto(url, wait_until='commit', timeout=timeout)
        page.wait_for_function(GRAPH_MARK, timeout=timeout, polling=50)
        result = {'first_frame_ms': page.evaluate("performance.getEntriesByName('lsg-graph-first-frame')[0].startTime")}
        page.wait_for_timeout(500)
        box = page.locator('.lsg-graph-canvas').bounding_box()
        # Start in the bottom-left corner, outside the fitted graph, so the drag pans instead of moving a node.
        x, y = box['x'] + 8, box['y'] + box['height'] - 8
        page.evaluate(FRAME_RECORDER)
        page.mouse.move(x, y)
        page.mouse.down()
        for step in range(40):
            page.mouse.move(x + step * 4, y - step * 2)
        page.mouse.up()
        frames = page.evaluate(FRAME_COLLECT)
        page.mouse.move(box['x'] + box['width'] / 2, box['y'] + box['height'] / 2)
        for _ in range(5):
            page.mouse.wheel(0, -200)
            page.wait_for_timeout(50)
        page.wait_for_timeout(500)
        result['pan_p95_ms'] = metrics.percentile(frames, 0.95)
        result['frames'] = len(frames)
        result['peak_heap'] = max(page.evaluate('window.__parity.peak') or 0, heap_now(cdp))
        result['worker_loaded'] = page.evaluate(
            "performance.getEntriesByType('resource').some(e => e.name.includes('worker'))")
        result['renderer'] = page.evaluate(
            "(() => { const gl = document.createElement('canvas').getContext('webgl2'); "
            "const i = gl && gl.getExtension('WEBGL_debug_renderer_info'); "
            "return i ? gl.getParameter(i.UNMASKED_RENDERER_WEBGL) : 'none'; })()")
        result['data_transfer'] = page.evaluate(
            "performance.getEntriesByType('resource').filter(e => e.name.includes('_graph/'))"
            ".reduce((t, e) => t + e.encodedBodySize, 0)")
        return result
    except Exception as error:  # Playwright raises its own TimeoutError type.
        return {'error': f'{type(error).__name__}: {str(error).splitlines()[0]}'}
    finally:
        context.close()


def measure_page_graph(browser, url, profile):
    """Open the right sidebar on a page and time a click on Page graph to the card's first frame."""
    context, page, _ = open_page(browser, profile, 'h1')
    timeout = PROFILES[profile]['timeout_ms']
    try:
        page.goto(url, wait_until='load', timeout=timeout)
        page.click('[data-lsg-right-toggle]')
        page.wait_for_selector('[data-add=graph]', timeout=timeout)
        page.evaluate('window.__start = performance.now()')
        page.click('[data-add=graph]')
        page.wait_for_function(GRAPH_MARK, timeout=timeout, polling=20)
        return {
            'open_ms': page.evaluate("performance.getEntriesByName('lsg-graph-first-frame')[0].startTime - window.__start"),
            'file': page.evaluate("performance.getEntriesByType('resource').filter(e => e.name.includes('_graph/'))"
                                  ".map(e => e.name.split('/').slice(-2).join('/'))[0] || null"),
        }
    except Exception as error:
        return {'error': f'{type(error).__name__}: {str(error).splitlines()[0]}'}
    finally:
        context.close()


SLIDES_PAGE = 'AI/ES/25/ws/What I Learned at the AI Engineer Summit Workshops 2025'
SLIDES_OPENS = 5
# Step from keydown to the next frame, which draws the new slide; report a step per slide.
SLIDES_STEPS = '''async () => {
  const deck = document.querySelector('.reveal');
  const frame = () => new Promise(done => requestAnimationFrame(() => done()));
  const times = [];
  for (let moved = true; moved;) {
    const before = deck.querySelector('.slides>section.present');
    const start = performance.now();
    deck.dispatchEvent(new KeyboardEvent('keydown', {key: 'n', bubbles: true, cancelable: true}));
    await frame();
    moved = deck.querySelector('.slides>section.present') !== before;
    if (moved) times.push(performance.now() - start);
  }
  return times;
}'''


def measure_slides(browser, url, profile):
    """Choose View as slides on a page: the time to the first slide drawn, over SLIDES_OPENS fresh
    windows; then the time of every step through the deck, and the JS heap growth after the walk."""
    timeout = PROFILES[profile]['timeout_ms']
    opens, result = [], {}
    try:
        for attempt in range(SLIDES_OPENS):
            context, page, cdp = open_page(browser, profile, 'h1')
            try:
                page.goto(url, wait_until='load', timeout=timeout)
                page.wait_for_timeout(300)
                before = collect_garbage(cdp)
                page.click('[data-lsg-more]')
                page.evaluate('window.__start = performance.now()')
                page.click('[data-lsg-slides]')
                page.wait_for_function("document.querySelector('.reveal .slides>section.present')",
                                       timeout=timeout, polling='raf')
                opens.append(page.evaluate('new Promise(done => requestAnimationFrame(() => '
                                           'done(performance.now() - window.__start)))'))
                if attempt:
                    continue
                result['script_transfer'] = page.evaluate(
                    "performance.getEntriesByType('resource').filter(e => e.name.includes('lsg-slides'))"
                    ".reduce((t, e) => t + e.encodedBodySize, 0)")
                steps = page.evaluate(SLIDES_STEPS)
                result['slides'] = len(steps) + 1
                result['step_p95_ms'] = metrics.percentile(steps, 0.95)
                result['heap_growth'] = collect_garbage(cdp) - before
                result['in_document'] = page.evaluate("document.querySelectorAll('.reveal .slides>section').length")
            finally:
                context.close()
        result['open_p95_ms'] = metrics.percentile(opens, 0.95)
        return result
    except Exception as error:  # Playwright raises its own TimeoutError type.
        return {'error': f'{type(error).__name__}: {str(error).splitlines()[0]}'}


def slides_markdown(rows, budgets):
    """The View as slides section of the Performance page."""
    limits = budgets.get('slides', {})
    lines = ['', '## View as slides', '',
             f'On `{SLIDES_PAGE}` at 1280 by 800: the time from choosing View as slides to the first slide drawn, '
             f'95th percentile of {SLIDES_OPENS} fresh windows; the 95th-percentile time from a key to the next '
             'slide drawn while stepping through every slide; and the JS heap after that walk, less the heap before '
             'opening the deck, both after garbage collection. Phones have no right sidebar and so no Slides card. '
             '**Bold** marks a value over its `[slides]` budget.', '',
             '| Profile | Slides | Open (ms) | Step, 95th percentile (ms) | Heap growth (MB) '
             '| Slides in the document | `lsg-slides.js` (KB, transfer) |',
             '| --- | ---: | ---: | ---: | ---: | ---: | ---: |']
    for row in rows:
        if 'error' in row:
            lines.append(f"| {row['profile']} | {row['error']} | | | | | |")
            continue
        open_ = _marked(f"{row['open_p95_ms']:,.0f}", row['open_p95_ms'], limits.get('open_ms_desktop'))
        step = _marked(f"{row['step_p95_ms']:,.1f}", row['step_p95_ms'], limits.get('step_ms_desktop'))
        heap = row['heap_growth'] / 1e6
        heap = _marked(f'{heap:,.1f}', heap, limits.get('deck_heap_mb'))
        lines.append(f"| {row['profile']} | {row['slides']} | {open_} | {step} | {heap} | {row['in_document']} "
                     f"| {row['script_transfer'] / 1000:,.1f} |")
    return lines


PAGE_TITLE = re.compile(r'<title>([^<]*)</title>')
SIDEBAR_CLICK = '''document.addEventListener('click', event => {
  if (event.shiftKey) window.__parityClick = performance.now();
}, true);'''
SIDEBAR_CARDS = "document.querySelectorAll('.lsg-right-cards .lsg-card-page').length"


def measure_sidebar(browser, url, site, ref_href):
    """On SIDEBAR_PAGE at 1280 by 800, Shift-click a page link, a bullet, a block reference and then
    SIDEBAR_PAGE_CARDS more page links: the time from each click to the card's outline, the page files
    each card fetched (gzip size on disk), and the JS heap after the last card, after garbage collection."""
    timeout = PROFILES['desktop']['timeout_ms']
    context, page, cdp = open_page(browser, 'desktop', 'h1')
    context.add_init_script(SIDEBAR_CLICK)
    try:
        page.goto(url, wait_until='load', timeout=timeout)
        page.wait_for_timeout(300)
        found = page.evaluate(common.SIDEBAR_TARGETS, [ref_href, common.SIDEBAR_PAGE_CARDS + 1])
        order = ['page-0', *(['block'] if found['block'] else []), *(['refs'] if found['refs'] else []),
                 *(f'page-{n}' for n in range(1, len(found['pages'])))]
        cards = []
        for count, mark in enumerate(order, 1):
            before = page.evaluate("performance.getEntriesByType('resource').length")
            page.click(f'[data-parity-sidebar="{mark}"]', modifiers=['Shift'])
            page.wait_for_function(f'{SIDEBAR_CARDS} >= {count}', timeout=timeout, polling='raf')
            ms = page.evaluate('new Promise(done => requestAnimationFrame(() => '
                               'done(performance.now() - window.__parityClick)))')
            fetched = page.evaluate(f"performance.getEntriesByType('resource').slice({before})"
                                    ".map(e => new URL(e.name).pathname.split('/').pop())"
                                    ".filter(name => /^p-[0-9a-f]+\\.html$/.test(name))")
            title = page.evaluate("document.querySelector('.lsg-right-cards .lsg-card .lsg-card-title')"
                                  "?.textContent.trim() ?? ''")
            transfer = sum(metrics.gzip_size((site / name).read_bytes()) for name in set(fetched)
                           if (site / name).exists())
            cards.append({'type': 'page' if mark.startswith('page') else mark, 'title': title,
                          'ms': ms, 'transfer': transfer})
        return {'profile': 'desktop', 'cards': cards,
                'p95_ms': metrics.percentile([card['ms'] for card in cards], 0.95),
                'heap': collect_garbage(cdp)}
    except Exception as error:  # Playwright raises its own TimeoutError type.
        return {'profile': 'desktop', 'error': f'{type(error).__name__}: {str(error).splitlines()[0]}'}
    finally:
        context.close()


def oversized_cards(site, limit_kb):
    """Published pages whose gzip size, the transfer of a card for them, exceeds limit_kb."""
    found = []
    for path in sorted(Path(site).glob('p-*.html')):
        data = path.read_bytes()
        size = metrics.gzip_size(data)
        if size > limit_kb * 1000:
            title = PAGE_TITLE.search(data.decode('utf-8'))
            found.append((size, html.unescape(title.group(1)) if title else path.name))
    return sorted(found, reverse=True)


def sidebar_markdown(row, sizes, budgets):
    """The right sidebar section of the Performance page."""
    limits = budgets.get('sidebar', {})
    lines = ['', f'## Right sidebar on {common.SIDEBAR_PAGE}', '',
             f'On `{common.SIDEBAR_PAGE}` at 1280 by 800, with a cleared sidebar: Shift-click a page link, the first '
             'bullet, a block reference and then the next '
             f'{common.SIDEBAR_PAGE_CARDS} distinct page links, one after another, each timed from the click to the '
             "card's outline drawn; the first click includes loading `lsg-sidebar.js`. `tmux` has no block reference, "
             'so `parity:perf` adds a link to the first one it finds in the build. Transfer is the gzip size of the '
             'page files a card fetched; the heap is measured after the last card and garbage collection. Below '
             '640px there is no sidebar, so there is no phone row. **Bold** marks a value over its `[sidebar]` budget.',
             '']
    if 'error' in row:
        return lines + [f"Not measured: {row['error']}"]
    cards = row['cards']
    largest = max(card['transfer'] for card in cards) / 1000
    p95 = _marked(f"{row['p95_ms']:,.0f}", row['p95_ms'], limits.get('card_ms_desktop'))
    heap = row['heap'] / 1e6
    lines += ['| Profile | Cards | Shift-click to card, p95 (ms) | JS heap after the cards (MB) '
              '| `lsg-sidebar.js` (KB, gzip) | Largest card transfer (KB, gzip) |',
              '| --- | ---: | ---: | ---: | ---: | ---: |',
              f"| {row['profile']} | {len(cards)} | {p95} | {_marked(f'{heap:,.1f}', heap, limits.get('ten_cards_heap_mb'))} "
              f"| {sizes['script'] / 1000:,.1f} "
              f"| {_marked(f'{largest:,.1f}', largest, limits.get('card_fetch_gzip_kb'))} |",
              '', '| Card | Type | Shift-click to card (ms) | Transfer (KB, gzip) |', '| --- | --- | ---: | ---: |']
    for card in cards:
        ms = _marked(f"{card['ms']:,.0f}", card['ms'], limits.get('card_ms_desktop'))
        kb = card['transfer'] / 1000
        transfer = _marked(f'{kb:,.1f}', kb, limits.get('card_fetch_gzip_kb'))
        title = card['title'].replace('|', r'\|')
        lines.append(f"| {title} | {card['type']} | {ms} | {transfer} |")
    over = sizes['oversized']
    if over:
        names = ', '.join(f'`{title}` ({size / 1000:,.1f} KB gzip)' for size, title in over)
        lines += ['', f"{len(over)} published page{'s' if len(over) > 1 else ''} exceed the "
                  f"{limits.get('card_fetch_gzip_kb')} KB card transfer budget as cards and as pages: {names}. "
                  'Their content, not the shell, makes up the size.']
    return lines


def measure_sidebar_run(args, sync_playwright):
    """Measure the right sidebar in a parity run's site; with --record, replace its section of
    the Performance page."""
    budgets = metrics.load_budgets()
    site = common.latest_run(args.run) / 'site'
    route = common.lsg_route(common.SIDEBAR_PAGE)
    script = site / budgets_check.SIDEBAR_SCRIPT
    sizes = {'script': metrics.gzip_size(script.read_bytes()) if script.exists() else 0,
             'oversized': oversized_cards(site, budgets.get('sidebar', {}).get('card_fetch_gzip_kb', 60))}
    with serve.Server(site) as lsg, sync_playwright() as playwright:
        browser = playwright.chromium.launch(args=['--enable-precise-memory-info'])
        row = measure_sidebar(browser, lsg.url + route, site, common.block_ref_href(site, [route]))
        print(json.dumps(row, ensure_ascii=False), flush=True)
        browser.close()
    section = sidebar_markdown(row, sizes, budgets)
    print('\n'.join(section))
    if args.record:
        record_sections([f'Right sidebar on {common.SIDEBAR_PAGE}'], section, before=['View as slides'])


MEDIA_PAGES = ['Person/Omer Hamerman/YouTube/26/07/The Holy Grail of Code Review TUIs',
               'AI/ES/25/ws/What I Learned at the AI Engineer Summit Workshops 2025']
MEDIA_WAIT_MS = 40_000
# Hosts that serve the players and their tracking; a page's own remote images are counted apart.
PLAYER_HOSTS = ('youtube.com', 'youtube-nocookie.com', 'ytimg.com', 'googlevideo.com', 'google.com',
                'gstatic.com', 'googleapis.com', 'doubleclick.net', 'vimeo.com', 'vimeocdn.com', 'loom.com',
                'bilibili.com', 'hdslb.com')


def is_player_host(host):
    return any(host == name or host.endswith('.' + name) for name in PLAYER_HOSTS)


def measure_media(browser, url, profile, wait_ms=MEDIA_WAIT_MS):
    """Load a page with videos, wait, and count requests to other hosts; then click the first
    timestamp and report whether a player loaded at its time."""
    from urllib.parse import urlsplit
    origin = urlsplit(url).netloc
    context, page, _ = open_page(browser, profile, 'h1')
    requests = []
    page.on('request', lambda request: requests.append(urlsplit(request.url).netloc))
    try:
        page.goto(url, wait_until='load', timeout=PROFILES[profile]['timeout_ms'])
        page.wait_for_timeout(wait_ms)
        other = [host for host in requests if host and host != origin]
        result = {
            'videos': page.locator('.lsg-video').count(),
            'timestamps': page.locator('a.youtube-timestamp[data-lsg-video]').count(),
            'player_requests_before_click': len([host for host in other if is_player_host(host)]),
            'other_hosts': sorted({host for host in other if not is_player_host(host)}),
            'player_box': page.evaluate("(() => { const r = document.querySelector('.lsg-video')"
                                        "?.getBoundingClientRect(); return r ? [r.width, r.height] : null })()"),
        }
        stamp = page.locator('a.youtube-timestamp[data-lsg-video]').first
        if result['timestamps']:
            stamp.click()
            result['loaded_src'] = page.evaluate(
                "document.querySelector('.lsg-video iframe')?.src || null")
        return result
    except Exception as error:  # Playwright raises its own TimeoutError type.
        return {'error': f'{type(error).__name__}: {str(error).splitlines()[0]}'}
    finally:
        context.close()


def media_markdown(rows, budgets):
    """The Video embeds section of the Performance page."""
    limit = budgets.get('media', {}).get('third_party_requests_before_click')
    if not rows:
        return []
    lines = ['', '## Video embeds', '',
             f'Each page loaded in a fresh window and left for {MEDIA_WAIT_MS // 1000} seconds, then its first '
             'bound timestamp clicked. Player requests count every request to a video provider or Google host '
             'before that click, where Logseq makes about 1.2 MB of them per page; other hosts are the page\'s own '
             'remote images. **Bold** marks a value over its `[media]` budget.', '',
             '| Page | Profile | Videos | Timestamps | Player area (px) | Player requests before a click '
             '| Other hosts | Player after the click |',
             '| --- | --- | ---: | ---: | --- | ---: | --- | --- |']
    for row in rows:
        if 'error' in row:
            lines.append(f"| {row['page']} | {row['profile']} | {row['error']} | | | | | |")
            continue
        box = 'x'.join(f'{v:.0f}' for v in row['player_box']) if row['player_box'] else ''
        third = _marked(str(row['player_requests_before_click']), row['player_requests_before_click'], limit)
        hosts = ', '.join(f'`{host}`' for host in row['other_hosts']) or 'none'
        src = row.get('loaded_src') or ''
        loaded = f"`{src.split('?')[0]}` with `{'start=' + src.split('start=')[1].split('&')[0] if 'start=' in src else 'no start'}`" if src else 'none'
        lines.append(f"| {row['page']} | {row['profile']} | {row['videos']} | {row['timestamps']} | {box} "
                     f"| {third} | {hosts} | {loaded} |")
    return lines


def measure_media_run(args, sync_playwright):
    """Measure video pages in a parity run's site; with --record, replace their section of
    the Performance page."""
    budgets = metrics.load_budgets()
    site = common.latest_run(args.run) / 'site'
    profiles = [p.strip() for p in args.profiles.split(',') if p.strip()]
    rows = []
    with serve.Server(site) as lsg, sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        for name in MEDIA_PAGES:
            for profile in profiles:
                row = {'page': name, 'profile': profile,
                       **measure_media(browser, lsg.url + common.lsg_route(name), profile)}
                rows.append(row)
                print(json.dumps(row, ensure_ascii=False), flush=True)
        browser.close()
    section = media_markdown(rows, budgets)
    print('\n'.join(section))
    if args.record:
        record_sections(['Video embeds'], section)


QUERIES_PAGE = 'Parity/Queries'
QUERIES_PAGE_SOURCE = Path(__file__).resolve().parent / 'testdata' / 'queries-page.md'
QUERIES_OPEN = '''() => new Promise((resolve) => {
  const box = [...document.querySelectorAll('.lsg-query-collapsed')]
    .find((q) => q.textContent.includes('Blocks that mention tmux'));
  const start = performance.now();
  box.open = true;
  const done = () => box.querySelector('.custom-query-page-result')
    ? requestAnimationFrame(() => resolve(performance.now() - start)) : setTimeout(done, 5);
  done();
})'''


def queries_garden(garden, temp):
    """A copy of the garden with QUERIES_PAGE, the analysis's test queries, added."""
    copy = Path(temp) / 'garden'
    shutil.copytree(garden, copy, ignore=shutil.ignore_patterns('.git'))
    (copy / 'pages' / 'Parity___Queries.md').write_text(QUERIES_PAGE_SOURCE.read_text(encoding='utf-8'),
                                                        encoding='utf-8')
    return copy


def measure_queries(browser, url, profile):
    """Load QUERIES_PAGE, open the collapsed tmux query to its first group, then scroll until every
    query fragment has loaded and read the JS heap after garbage collection."""
    context, page, cdp = open_page(browser, profile, serve.TITLE_SELECTORS['lsg'])
    try:
        page.goto(url, wait_until='commit', timeout=PROFILES[profile]['timeout_ms'])
        wait_loaded(page, profile)
        result = page.evaluate(COLLECT)
        result['open_ms'] = page.evaluate(QUERIES_OPEN)
        for _ in range(200):
            before = page.evaluate('document.querySelectorAll(".lsg-query-more").length')
            if not before:
                break
            page.evaluate("document.querySelector('.lsg-query-more').scrollIntoView()")
            page.wait_for_timeout(200)
        result['groups'] = page.evaluate('document.querySelectorAll(".custom-query-page-result").length')
        result['heap'] = collect_garbage(cdp)
        return result
    except Exception as error:  # Playwright raises its own TimeoutError type.
        return {'error': f'{type(error).__name__}: {str(error).splitlines()[0]}'}
    finally:
        context.close()


def queries_markdown(rows, builds, budgets):
    """The Queries section of the Performance page."""
    limits = budgets.get('queries', {})
    lines = ['', '## Queries', '',
             f'`{QUERIES_PAGE}` holds the queries analysis\'s test queries, added to a copy of the whole garden. '
             'Open is the time from opening the collapsed `Blocks that mention tmux` query (603 results in '
             'Logseq) to its first group drawn; the heap is read after every query fragment on the page has '
             'loaded, after garbage collection. **Bold** marks a value over its `[queries]` budget.', '',
             '| Profile | Title (ms) | Data before title | Script before title | Open (ms) '
             '| Groups after scrolling | Heap after all fragments (MB) |',
             '| --- | ---: | ---: | ---: | ---: | ---: | ---: |']
    for row in rows:
        if 'error' in row:
            lines.append(f"| {row['profile']} | {row['error']} | | | | | |")
            continue
        heap_mb = row['heap'] / 1e6
        opened = _marked(f"{row['open_ms']:.0f}", row['open_ms'], limits.get(f"open_ms_{row['profile']}"))
        heap = _marked(f'{heap_mb:.1f}', heap_mb, limits.get('open_heap_mb') if row['profile'] == 'phone' else None)
        lines.append(f"| {row['profile']} | {row['title_ms']:.0f} | {row['data_before_title']:,} "
                     f"| {row['script_before_title']:,} | {opened} | {row['groups']} | {heap} |")
    for row in builds:
        lines += ['', f"Whole-garden build with `{QUERIES_PAGE}`: {row['seconds']:.2f} s against "
                      f"{row['baseline_seconds']:.2f} s for the baseline binary "
                      f"({row['slowdown_pct']:+.1f}%, budget {limits.get('build_slowdown_pct')}%)."]
    return lines


def measure_queries_run(args, sync_playwright):
    """Measure QUERIES_PAGE on a copy of the run's garden; with --record, replace the Queries
    section of the Performance page."""
    budgets = metrics.load_budgets()
    run = common.latest_run(args.run)
    settings = json.loads((run / 'settings.json').read_text(encoding='utf-8'))
    profiles = [p.strip() for p in args.profiles.split(',') if p.strip()]
    rows, builds = [], []
    with tempfile.TemporaryDirectory(prefix='lsg-queries-') as temp:
        garden = queries_garden(settings['garden'], temp)
        site = Path(temp) / 'site'
        options = [*settings['lsg_options'], '--include', QUERIES_PAGE.split('/')[0]]
        seconds = time_publish(common.lsg_binary(), str(garden), site, options)
        if args.baseline_lsg:
            baseline = time_publish(args.baseline_lsg, str(garden), Path(temp) / 'baseline', options)
            builds.append({'seconds': seconds, 'baseline_seconds': baseline,
                           'slowdown_pct': (seconds / baseline - 1) * 100})
        with serve.Server(site) as lsg, sync_playwright() as playwright:
            browser = playwright.chromium.launch(args=['--enable-precise-memory-info'])
            for profile in profiles:
                row = {'profile': profile,
                       **measure_queries(browser, lsg.url + common.lsg_route(QUERIES_PAGE), profile)}
                rows.append(row)
                print(json.dumps(row), flush=True)
            browser.close()
    section = queries_markdown(rows, builds, budgets)
    print('\n'.join(section))
    if args.record:
        record_sections(['Queries'], section)


ADVANCED_PAGE = 'Parity/AdvancedQueries'
ADVANCED_ALL_PAGE = 'Parity/AdvancedQueries/All Pages'
ADVANCED_RUNAWAY_PAGE = 'Parity/AdvancedQueries/Runaway'
TESTDATA = Path(__file__).resolve().parent / 'testdata'
ADVANCED_SOURCES = {ADVANCED_PAGE: TESTDATA / 'advanced-queries-page.md',
                    ADVANCED_ALL_PAGE: TESTDATA / 'advanced-queries-all-pages.md',
                    ADVANCED_RUNAWAY_PAGE: TESTDATA / 'advanced-queries-runaway.md'}
# The links a query's view drew, in either build's result box.
ADVANCED_ROWS = '.custom-query .custom-query-results ul li a'
# Records when the first view row appears; Logseq draws it only after it has loaded the graph.
ADVANCED_PROBE = '''(() => {
  window.__rows = null;
  const check = () => {
    if (window.__rows === null && document.querySelector(%s)) window.__rows = performance.now();
  };
  new MutationObserver(check).observe(document, {childList: true, subtree: true});
})();'''


# How many times the cost measurement repeats the all-pages query and the runaway query on one page.
ADVANCED_REPEAT = 10


def page_file(title):
    return title.replace('/', '___') + '.md'


def repeated_queries(title):
    """A page with the description block of `title`'s source and its query block ADVANCED_REPEAT times."""
    text = ADVANCED_SOURCES[title].read_text(encoding='utf-8')
    start = text.index('- #+BEGIN_QUERY')
    return text[:start] + text[start:] * ADVANCED_REPEAT


def advanced_garden(garden, destination, titles):
    """A copy of the garden without its git history, with the pages `titles` names added. A git
    checkout is copied from its HEAD commit, so files git ignores, such as other tools' notes, stay out."""
    if (Path(garden) / '.git').exists():
        archive = subprocess.run(['git', '-C', str(garden), 'archive', 'HEAD'], capture_output=True, check=True).stdout
        Path(destination).mkdir(parents=True)
        with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
            tar.extractall(destination, filter='data')
    else:
        shutil.copytree(garden, destination, ignore=shutil.ignore_patterns('.git'))
    for title in titles:
        (Path(destination) / 'pages' / page_file(title)).write_text(
            ADVANCED_SOURCES[title].read_text(encoding='utf-8'), encoding='utf-8')
    return Path(destination)


def measure_advanced_load(browser, url, build, profile):
    """measure_load, plus the time to the first row of the query's view and the rows shown."""
    context, page, cdp = open_page(browser, profile, serve.TITLE_SELECTORS[build])
    context.add_init_script(ADVANCED_PROBE % json.dumps(ADVANCED_ROWS))
    timeout = PROFILES[profile]['timeout_ms']
    try:
        page.goto(url, wait_until='commit', timeout=timeout)
        wait_loaded(page, profile)
        page.wait_for_function('window.__rows !== null', timeout=timeout, polling=100)
        page.wait_for_timeout(1000)
        result = page.evaluate(COLLECT)
        result['peak_heap'] = max(result['peak_heap'] or 0, heap_now(cdp))
        result['rows_ms'] = page.evaluate('window.__rows')
        result['rows'] = page.evaluate('(s) => document.querySelectorAll(s).length', ADVANCED_ROWS)
        result['heap'] = collect_garbage(cdp)
        return result
    except Exception as error:  # Playwright raises its own TimeoutError type.
        return {'error': f'{type(error).__name__}: {str(error).splitlines()[0]}'}
    finally:
        context.close()


def publish_timings(lsg, garden, output, options):
    """The fastest of BUILD_RUNS publishes in seconds, and the fastest render phase among them in ms.

    The render phase, where queries run, varies far less between builds than the whole build does."""
    command = [str(lsg), '--format', 'json', 'publish', '--graph', str(garden), '--output', str(output),
               *options, '--timings']
    seconds, render = [], []
    for _ in range(BUILD_RUNS):
        shutil.rmtree(output, ignore_errors=True)
        start = time.monotonic()
        result = subprocess.run(command, check=True, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        seconds.append(time.monotonic() - start)
        render += [t['ms'] for t in json.loads(result.stdout)['timings'] if t['phase'] == 'render']
    return min(seconds), min(render)


def logseq_build(garden, output):
    """Logseq 0.10.15's own export of `garden` into `output`, as parity:logseq-export builds it."""
    logseq_export = common.program('logseq-export')
    print(f"Building Logseq {logseq_export.SOURCE['tag']}'s export of {garden}", flush=True)
    started = time.monotonic()
    logseq_export.build_logseq(logseq_export.logseq_source(), logseq_export.frontend_folder(), garden, output,
                               output.parent / 'logseq-export.log',
                               advice='Raise its scope\'s memory limit with --memory, such as --memory 12G.')
    return time.monotonic() - started


def advanced_costs(build):
    """The render time in ms that one all-pages query and one runaway query each add."""
    return ((build['repeat_render_ms'] - build['proxy_render_ms']) / build['repeat'],
            (build['runaway_render_ms'] - build['proxy_render_ms']) / build['repeat'])


def advanced_queries_markdown(report, budgets):
    """The Advanced queries section of the Performance page."""
    limits = budgets.get('advanced_queries', {})
    lines = ['', '## Advanced queries', '',
             f"`{ADVANCED_PAGE}` holds a query in the form of gitpa's homepage query (a `:result-transform` that "
             f"sorts and a `:view` that draws links) over the encode garden's proxy pages, and `{ADVANCED_ALL_PAGE}` "
             'the worst case: every page, sorted by a property, with a view of the first 1,000. Both pages are '
             "added to a copy of the whole garden, which `lsg` and Logseq's own export "
             f"(`parity:logseq-export`) each build. Rows is the time to the first row of the view; Logseq "
             'runs the query in the browser after it loads the graph, which its export writes into a script '
             "element of `index.html`, so Logseq's script before the title is mostly the graph. Values are medians of "
             f"{report['loads']} loads; heap is read after garbage collection once the rows show. "
             '**Bold** marks an `lsg` value over its `[desktop]` or `[phone]` budget.', '',
             '| Page | Profile | Build | Title (ms) | Rows (ms) | Rows shown | Data before title (KB) '
             '| Script before title (KB) | Peak heap (MB) | Heap with rows (MB) |',
             '| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |']
    for row in report['pages']:
        head = f"| `{row['page']}` | {row['profile']} | {row['build']} "
        if 'error' in row:
            lines.append(head + f"| {row['error']} | | | | | | |")
            continue
        page_limits = budgets.get(row['profile'], {})
        lsg = row['build'] == 'lsg'

        def cell(value, key, divisor=1, digits=0):
            text = f'{value / divisor:,.{digits}f}'
            limit = page_limits.get(key) if lsg else None
            return _marked(text, value / divisor, limit)
        lines.append(head + f"| {cell(row['title_ms'], 'title_ms')} | {row['rows_ms']:,.0f} | {row['rows']:,} "
                     f"| {cell(row['data_before_title'], 'data_before_title_kb', 1000, 1)} "
                     f"| {cell(row['script_before_title'], 'script_before_title_kb', 1000, 1)} "
                     f"| {cell(row['peak_heap'], 'peak_heap_mb', 1e6, 1)} | {row['heap'] / 1e6:,.1f} |")
    lines += ['', 'Search on the copy, from the home page, typing each query in '
              '`.mise/tasks/parity/search-queries.txt` a key at a time. A cold keystroke fetched a search shard or was '
              'typed while one was still loading; '
              '**bold** marks an `lsg` value over `cold_keystroke_ms` in `[search]` or, for warm keystrokes, '
              'over `search_p95_ms` in `[desktop]` or `[phone]`:', '',
              '| Profile | Build | Keystrokes | p50 (ms) | p95 (ms) | Cold p95 (ms) | Warm p95 (ms) |',
              '| --- | --- | ---: | ---: | ---: | ---: | ---: |']
    for row in report['search']:
        if 'error' in row or 'note' in row:
            lines.append(f"| {row['profile']} | {row['build']} | {row.get('error') or row.get('note')} | | | | |")
            continue
        lsg = row['build'] == 'lsg'
        warm_limit = budgets.get(row['profile'], {}).get('search_p95_ms') if lsg else None
        cold_limit = budgets.get('search', {}).get(f"cold_keystroke_ms_{row['profile']}") if lsg else None

        def ms(value, limit=None):
            return '' if value is None else _marked(f'{value:,.0f}', value, limit)
        lines.append(f"| {row['profile']} | {row['build']} | {row['keystrokes']} | {ms(row['p50_ms'])} "
                     f"| {ms(row['p95_ms'])} | {ms(row['cold_p95_ms'], cold_limit)} "
                     f"| {ms(row['warm_p95_ms'], warm_limit)} |")
    build = report['build']
    query_ms, runaway_ms = advanced_costs(build)
    lines += ['', "Builds of the copy with the run's options and `--include Parity`, fastest of three. A query's "
              "cost is how much it grows the fastest render phase, where queries run, measured with the query "
              f"{build['repeat']} times on one page and divided by {build['repeat']}, so that the cost stands out "
              'from the variation between builds:', '',
              f"- With `{ADVANCED_PAGE}` only: {build['proxy_s']:.2f} s, render {build['proxy_render_ms']:,.0f} ms. "
              f"With `{ADVANCED_ALL_PAGE}` as well: {build['all_pages_s']:.2f} s, render "
              f"{build['all_pages_render_ms']:,.0f} ms.",
              f"- The all-pages query, {build['repeat']} times: render {build['repeat_render_ms']:,.0f} ms, so one "
              f"costs {_marked(f'{query_ms:,.0f}', query_ms, limits.get('eval_ms'))} ms "
              f"(budget {limits.get('eval_ms')} ms).",
              f"- `{ADVANCED_RUNAWAY_PAGE}`, a transform that stops at the step limit, {build['repeat']} times: "
              f"render {build['runaway_render_ms']:,.0f} ms, so stopping one costs "
              f"{_marked(f'{runaway_ms / 1000:.2f}', runaway_ms / 1000, limits.get('limit_hit_s'))} s "
              f"(budget {limits.get('limit_hit_s')} s). Logseq does not build this page.",
              f"- Logseq's export of the copy with both pages: {build['logseq_s']:.0f} s."]
    if 'baseline_s' in build:
        slowdown = (build['all_pages_s'] / build['baseline_s'] - 1) * 100
        lines.append(f"- The `--baseline-lsg` binary built the copy with both pages in {build['baseline_s']:.2f} s; "
                     f"this build is {_marked(f'{slowdown:+.1f}', slowdown, limits.get('build_slowdown_pct'))}% "
                     f"against it (budget {limits.get('build_slowdown_pct')}%).")
    return lines


def advanced_queries_failures(report, budgets):
    """Messages for lsg values over the [desktop], [phone], [search] or [advanced_queries] budgets."""
    failures = []
    for row in report['pages']:
        if row['build'] != 'lsg':
            continue
        if 'error' in row:
            failures.append(f"{row['page']} ({row['profile']}): {row['error']}")
            continue
        for field in ('title_ms', 'data_before_title', 'script_before_title', 'peak_heap'):
            over = metrics.over_budget('lsg', row['profile'], field, row[field], budgets)
            if over:
                failures.append(f"{row['page']} ({row['profile']}): {field} over {over}")
    for row in report['search']:
        limit = budgets.get(row['profile'], {}).get('search_p95_ms')
        if row['build'] == 'lsg' and row.get('warm_p95_ms') is not None and row['warm_p95_ms'] > limit:
            failures.append(f"search ({row['profile']}): warm p95 {row['warm_p95_ms']:.0f} ms over {limit} ms")
        cold = budgets.get('search', {}).get(f"cold_keystroke_ms_{row['profile']}")
        if row['build'] == 'lsg' and cold is not None and (row.get('cold_p95_ms') or 0) > cold:
            failures.append(f"search ({row['profile']}): cold p95 {row['cold_p95_ms']:.0f} ms over {cold} ms")
    limits = budgets['advanced_queries']
    build = report['build']
    query_ms, runaway_ms = advanced_costs(build)
    if query_ms > limits['eval_ms']:
        failures.append(f'the all-pages query costs {query_ms:,.0f} ms, over eval_ms')
    if runaway_ms > limits['limit_hit_s'] * 1000:
        failures.append('the runaway query takes more than limit_hit_s to stop')
    if 'baseline_s' in build and build['all_pages_s'] > build['baseline_s'] * (1 + limits['build_slowdown_pct'] / 100):
        failures.append('the build is more than build_slowdown_pct slower than the --baseline-lsg binary')
    return failures


def measure_advanced_queries_run(args, sync_playwright):
    """Measure ADVANCED_PAGE and ADVANCED_ALL_PAGE on a copy of the run's garden in lsg and in
    Logseq's own export of the copy; with --record, replace the Advanced queries section of the
    Performance page. The copies and both builds stay in the run directory under advanced-queries/,
    and a later run reuses Logseq's export when the copy has not changed."""
    budgets = metrics.load_budgets()
    run = common.latest_run(args.run)
    settings = json.loads((run / 'settings.json').read_text(encoding='utf-8'))
    profiles = [p.strip() for p in args.profiles.split(',') if p.strip()]
    queries = serve.fixtures(args.search_queries)
    work = run / 'advanced-queries'
    for name in ('garden', 'garden-repeat', 'garden-runaway'):
        shutil.rmtree(work / name, ignore_errors=True)
    work.mkdir(exist_ok=True)
    lsg = common.lsg_binary()
    options = [*settings['lsg_options'], '--include', 'Parity']
    # The render phase without the all-pages page, then with each measured query ADVANCED_REPEAT
    # times, so a query's cost stands out from the render phase's variation between builds.
    garden = advanced_garden(settings['garden'], work / 'garden', [ADVANCED_PAGE])
    proxy_s, proxy_render = publish_timings(lsg, garden, work / 'lsg', options)
    repeat = advanced_garden(garden, work / 'garden-repeat', [])
    runaway = advanced_garden(garden, work / 'garden-runaway', [])
    for copy, title in ((repeat, ADVANCED_ALL_PAGE), (runaway, ADVANCED_RUNAWAY_PAGE)):
        (copy / 'pages' / page_file(title)).write_text(repeated_queries(title), encoding='utf-8')
    _, repeat_render = publish_timings(lsg, repeat, work / 'lsg-repeat', options)
    _, runaway_render = publish_timings(lsg, runaway, work / 'lsg-repeat', options)
    shutil.rmtree(work / 'lsg-repeat')
    shutil.rmtree(repeat)
    shutil.rmtree(runaway)
    (garden / 'pages' / page_file(ADVANCED_ALL_PAGE)).write_text(
        ADVANCED_SOURCES[ADVANCED_ALL_PAGE].read_text(encoding='utf-8'), encoding='utf-8')
    all_s, all_render = publish_timings(lsg, garden, work / 'lsg', options)
    build = {'proxy_s': proxy_s, 'all_pages_s': all_s, 'repeat': ADVANCED_REPEAT, 'proxy_render_ms': proxy_render,
             'all_pages_render_ms': all_render, 'repeat_render_ms': repeat_render,
             'runaway_render_ms': runaway_render}
    if args.baseline_lsg:
        build['baseline_s'] = time_publish(args.baseline_lsg, str(garden), work / 'baseline', options)
        shutil.rmtree(work / 'baseline')
    stamp = json.dumps({'garden_commit': settings['garden_commit'],
                        'pages': {t: ADVANCED_SOURCES[t].read_text(encoding='utf-8')
                                  for t in (ADVANCED_PAGE, ADVANCED_ALL_PAGE)}}, sort_keys=True)
    stamp_file = work / 'logseq-stamp.json'
    if (work / 'logseq' / 'index.html').exists() and stamp_file.exists() \
            and stamp_file.read_text(encoding='utf-8') == stamp:
        build['logseq_s'] = json.loads((work / 'logseq-seconds.json').read_text(encoding='utf-8'))
        print('Reusing the Logseq export of the same copy', flush=True)
    else:
        shutil.rmtree(work / 'logseq', ignore_errors=True)
        build['logseq_s'] = logseq_build(garden, work / 'logseq')
        stamp_file.write_text(stamp, encoding='utf-8')
        (work / 'logseq-seconds.json').write_text(json.dumps(build['logseq_s']), encoding='utf-8')
    print(json.dumps(build), flush=True)
    logseq_export = common.program('logseq-export')
    index_html = (work / 'logseq' / 'index.html').read_text(encoding='utf-8')
    names = {common.normalize(p.name) for p in logseq_export.logseq_pages(index_html)}
    lsg_index = common.lsg_index(work / 'lsg')
    pages, search = [], []
    with serve.Server(work / 'logseq') as logseq, serve.Server(work / 'lsg') as site, \
            sync_playwright() as playwright:
        browser = playwright.chromium.launch(args=['--enable-precise-memory-info'])
        servers = {'logseq': logseq, 'lsg': site}
        for title in (ADVANCED_PAGE, ADVANCED_ALL_PAGE):
            target = serve.targets(title, names, lsg_index, work / 'lsg')
            for profile in profiles:
                for build_name, server in servers.items():
                    row = {'page': title, 'profile': profile, 'build': build_name}
                    if target[build_name] is None:
                        pages.append({**row, 'error': 'page missing from the build'})
                        continue
                    loads = [measure_advanced_load(browser, server.url + target[build_name], build_name, profile)
                             for _ in range(args.loads)]
                    good = [load for load in loads if 'error' not in load]
                    if good:
                        row.update({field: metrics.median([load[field] for load in good])
                                    for field in ('title_ms', 'rows_ms', 'rows', 'data_before_title',
                                                  'script_before_title', 'peak_heap', 'heap')})
                    else:
                        row['error'] = loads[0]['error']
                    pages.append(row)
                    print(json.dumps(row, ensure_ascii=False), flush=True)
        for profile in profiles:
            for build_name, server in servers.items():
                home = server.url + (serve.LOGSEQ_ROUTES['Home'] if build_name == 'logseq' else 'index.html')
                row = {'profile': profile, 'build': build_name,
                       **measure_search(browser, home, build_name, profile, queries)}
                search.append(row)
                print(json.dumps(row), flush=True)
        browser.close()
    report = {'measured': datetime.now(timezone.utc).strftime('%Y-%m-%d'),
              'garden_commit': settings['garden_commit'][:7], 'lsg': common.git_commit(common.REPO)[:7],
              'loads': args.loads, 'pages': pages, 'search': search, 'build': build}
    (work / 'perf.json').write_text(json.dumps(report, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')
    section = advanced_queries_markdown(report, budgets)
    section[3:3] = [f"Measured {report['measured']} on encode garden commit `{report['garden_commit']}` with "
                    f"`lsg` `{report['lsg']}`.", '']
    print('\n'.join(section))
    if args.record:
        record_sections(['Advanced queries'], section, before=['Flashcards', 'Plugins'])
    failures = advanced_queries_failures(report, budgets)
    if failures:
        raise SystemExit('\n'.join(failures))


FLASHCARDS_PAGE = 'Parity/Flashcards'
FLASHCARDS_DECK = 'Parity/Flashcards Deck'
FLASHCARDS_CARDS = 60
FLASHCARDS_SCORED = 50
FLASHCARDS_OPEN = '''() => new Promise((resolve) => {
  const open = document.querySelector('.cards-review[data-lsg-deck] .cards-review-open');
  open.scrollIntoView();
  const start = performance.now();
  open.click();
  const done = () => document.querySelector('.lsg-review-card article')
    ? requestAnimationFrame(() => resolve(performance.now() - start)) : setTimeout(done, 5);
  done();
})'''


def flashcards_garden(garden, temp):
    """A copy of the garden with FLASHCARDS_PAGE: FLASHCARDS_CARDS cloze cards that name the deck
    page and a {{cards}} widget for that deck."""
    copy = Path(temp) / 'garden'
    shutil.copytree(garden, copy, ignore=shutil.ignore_patterns('.git'))
    lines = ['- # Flashcards', f'- {{{{cards [[{FLASHCARDS_DECK}]]}}}}']
    for number in range(FLASHCARDS_CARDS):
        lines += [f'- Question {number}: the answer is {{{{cloze answer {number}}}}} [[{FLASHCARDS_DECK}]] #card',
                  f'\t- Explanation {number}']
    (copy / 'pages' / 'Parity___Flashcards.md').write_text('\n'.join(lines) + '\n', encoding='utf-8')
    return copy


def measure_flashcards(browser, url, profile):
    """Load FLASHCARDS_PAGE, open the review from its deck widget to the first card, then score
    FLASHCARDS_SCORED cards (s until the scoring buttons show, then r to mark it remembered) and read the JS heap
    after garbage collection. A site without flashcards returns {'skipped': ...}."""
    context, page, cdp = open_page(browser, profile, serve.TITLE_SELECTORS['lsg'])
    try:
        page.goto(url, wait_until='commit', timeout=PROFILES[profile]['timeout_ms'])
        wait_loaded(page, profile)
        if page.query_selector('[data-lsg-flashcards]') is None or page.query_selector('.cards-review[data-lsg-deck]') is None:
            return {'skipped': 'no flashcards in this site'}
        result = page.evaluate(COLLECT)
        result['open_ms'] = page.evaluate(FLASHCARDS_OPEN)
        scored = 0
        for _ in range(FLASHCARDS_SCORED):
            # A cloze card shows its answers, then its clozes, before the scoring buttons.
            for _ in range(3):
                page.wait_for_selector('.lsg-review-actions button', timeout=5000)
                if page.query_selector('.lsg-review-actions [data-key="r"]'):
                    break
                page.keyboard.press('s')
                page.wait_for_timeout(20)
            page.keyboard.press('r')
            scored += 1
            page.wait_for_selector('.lsg-review-card article', timeout=5000)
        result['scored'] = scored
        result['heap'] = collect_garbage(cdp)
        return result
    except Exception as error:  # Playwright raises its own TimeoutError type.
        return {'error': f'{type(error).__name__}: {str(error).splitlines()[0]}'}
    finally:
        context.close()


def flashcards_markdown(rows, builds, budgets):
    """The Flashcards section of the Performance page."""
    limits = budgets.get('flashcards', {})
    lines = ['', '## Flashcards', '',
             f'`{FLASHCARDS_PAGE}` holds {FLASHCARDS_CARDS} cloze cards and a `{{{{cards}}}}` deck, added to a copy of '
             'the whole garden. Open is the time from clicking the deck\'s Review cards button to the first card '
             f'drawn; the heap is read after scoring {FLASHCARDS_SCORED} cards (`s` until the buttons show, then `r`), after garbage '
             'collection. **Bold** marks a value over its `[flashcards]` budget.', '',
             '| Profile | Title (ms) | Data before title | Script before title | Open (ms) | Cards scored '
             '| Heap after scoring (MB) |',
             '| --- | ---: | ---: | ---: | ---: | ---: | ---: |']
    for row in rows:
        if 'error' in row or 'skipped' in row:
            lines.append(f"| {row['profile']} | {row.get('error') or row['skipped']} | | | | | |")
            continue
        heap_mb = row['heap'] / 1e6
        opened = _marked(f"{row['open_ms']:.0f}", row['open_ms'], limits.get(f"open_ms_{row['profile']}"))
        heap = _marked(f'{heap_mb:.1f}', heap_mb, limits.get('review_heap_mb') if row['profile'] == 'phone' else None)
        lines.append(f"| {row['profile']} | {row['title_ms']:.0f} | {row['data_before_title']:,} "
                     f"| {row['script_before_title']:,} | {opened} | {row['scored']} | {heap} |")
    for row in builds:
        lines += ['', f"Whole-garden build with `{FLASHCARDS_PAGE}`: {row['seconds']:.2f} s against "
                      f"{row['baseline_seconds']:.2f} s for the baseline binary "
                      f"({row['slowdown_pct']:+.1f}%, budget {limits.get('build_slowdown_pct')}%)."]
    return lines


def measure_flashcards_run(args, sync_playwright):
    """Measure FLASHCARDS_PAGE on a copy of the run's garden; with --record, replace the Flashcards
    section of the Performance page."""
    budgets = metrics.load_budgets()
    run = common.latest_run(args.run)
    settings = json.loads((run / 'settings.json').read_text(encoding='utf-8'))
    profiles = [p.strip() for p in args.profiles.split(',') if p.strip()]
    rows, builds = [], []
    with tempfile.TemporaryDirectory(prefix='lsg-flashcards-') as temp:
        garden = flashcards_garden(settings['garden'], temp)
        site = Path(temp) / 'site'
        options = [*settings['lsg_options'], '--include', FLASHCARDS_PAGE.split('/')[0]]
        seconds = time_publish(common.lsg_binary(), str(garden), site, options)
        if args.baseline_lsg:
            baseline = time_publish(args.baseline_lsg, str(garden), Path(temp) / 'baseline', options)
            builds.append({'seconds': seconds, 'baseline_seconds': baseline,
                           'slowdown_pct': (seconds / baseline - 1) * 100})
        with serve.Server(site) as lsg, sync_playwright() as playwright:
            browser = playwright.chromium.launch(args=['--enable-precise-memory-info'])
            for profile in profiles:
                row = {'profile': profile,
                       **measure_flashcards(browser, lsg.url + common.lsg_route(FLASHCARDS_PAGE), profile)}
                rows.append(row)
                print(json.dumps(row), flush=True)
            browser.close()
    section = flashcards_markdown(rows, builds, budgets)
    print('\n'.join(section))
    if args.record and not any('skipped' in row for row in rows):
        record_sections(['Flashcards'], section)


def measure_slides_run(args, sync_playwright):
    """Measure View as slides in a parity run's site; with --record, replace its section of
    the Performance page."""
    budgets = metrics.load_budgets()
    site = common.latest_run(args.run) / 'site'
    rows = []
    with serve.Server(site) as lsg, sync_playwright() as playwright:
        browser = playwright.chromium.launch(args=['--enable-precise-memory-info'])
        row = {'profile': 'desktop', **measure_slides(browser, lsg.url + common.lsg_route(SLIDES_PAGE), 'desktop')}
        rows.append(row)
        print(json.dumps(row), flush=True)
        browser.close()
    section = slides_markdown(rows, budgets)
    print('\n'.join(section))
    if args.record:
        record_sections(['View as slides'], section, before=['Graph view'])


def _marked(text, value, limit):
    return f'**{text}**' if limit is not None and value is not None and value > limit else text


def graph_markdown(report, budgets):
    """The graph view and Page graph sections of the Performance page."""
    limits = budgets.get('graph', {})
    lines = ['', '## Graph view', '',
             'From navigating to `graph.html` (Logseq: `#/graph`) to the first frame with every node of the default '
             'view drawn; the 95th-percentile frame time while dragging the background; and the peak JS heap after '
             'the first frame, the drag and five wheel zooms. Logseq\'s desktop row comes from the '
             '[[lsg/Ref/Logseq-Compatibility/Graph-View]], which measured 38 minutes to its first frame; `parity:perf` '
             'does not wait that long. **Bold** marks an `lsg` value over its `[graph]` budget.', '',
             '| Profile | Build | First frame (ms) | Pan frame time, 95th percentile (ms) | Peak JS heap (MB) '
             '| Graph data (KB, gzip) | Worker loaded |',
             '| --- | --- | ---: | ---: | ---: | ---: | --- |']
    lines.append('| desktop | logseq | 2,291,000 | – | 2,340 | 19,800 (`db.gz`) | – |')
    for row in report['graph']:
        profile = row['profile']
        if 'error' in row:
            lines.append(f"| {profile} | {row['build']} | {row['error']} | | | | |")
        else:
            first = _marked(f"{row['first_frame_ms']:,.0f}", row['first_frame_ms'], limits.get(f'first_frame_ms_{profile}'))
            phone = profile == 'phone'
            pan = _marked(f"{row['pan_p95_ms']:,.0f}", row['pan_p95_ms'], limits.get('frame_ms_phone') if phone else None)
            heap = _marked(f"{row['peak_heap'] / 1e6:,.1f}", row['peak_heap'] / 1e6, limits.get('heap_mb') if phone else None)
            worker = 'yes' if row['worker_loaded'] else 'no'
            lines.append(f"| {profile} | lsg | {first} | {pan} | {heap} | {row['data_transfer'] / 1000:,.0f} | {worker} |")
    renderers = sorted({row['renderer'] for row in report['graph'] if row.get('renderer')})
    if renderers:
        lines += ['', 'WebGL renderer: ' + '; '.join(f'`{r}`' for r in renderers) + '.']
    sizes = report['sizes']
    size, _ = sizes['largest_neighbourhood']
    lines += ['', f"`lsg`'s graph files: `_graph/default.bin` {sizes['data'] / 1000:,.0f} KB as stored (gzip), "
              f"`lsg-graph.js` with its styles {sizes['script'] / 1000:,.1f} KB gzip, the worker "
              f"{sizes['worker'] / 1000:,.1f} KB gzip, {sizes['neighbourhoods']:,} neighbourhood files, the largest "
              f"{size / 1000:,.1f} KB gzip.",
              '', '## Page graph', '',
              "Time from clicking `Page graph` in the right sidebar to the card's first frame, and the file it fetched. "
              'Below 640px there is no right sidebar, so the phone rows use a 1280px window with the phone '
              "profile's CPU and network throttling.", '',
              '| Page | Profile | Open (ms) | File |', '| --- | --- | ---: | --- |']
    for row in report['page_graph']:
        if 'error' in row:
            lines.append(f"| {row['page']} | {row['profile']} | {row['error']} | |")
            continue
        limit = limits.get(f"page_graph_open_ms_{row['profile']}")
        lines.append(f"| {row['page']} | {row['profile']} | {_marked(f'{row['open_ms']:,.0f}', row['open_ms'], limit)} "
                     f"| `{row['file']}` |")
    build = report.get('build')
    if build:
        slow = (build['seconds'] / build['baseline_seconds'] - 1) * 100
        text = _marked(f"{build['seconds']:,.1f}", slow, limits.get('build_slowdown_pct'))
        lines += ['', f"Whole-garden build with the run's options, the fastest of {BUILD_RUNS} runs: {text} seconds "
                  f"with the graph, {build['baseline_seconds']:,.1f} seconds with the baseline "
                  f"`{Path(build['baseline']).name}` ({slow:+.0f}%; budget +{limits.get('build_slowdown_pct')}%)."]
    return lines


def measure_graph_run(args, sync_playwright):
    """Measure the graph view and Page graph in a parity run's site; with --record, replace their
    sections of the Performance page."""
    budgets = metrics.load_budgets()
    run = common.latest_run(args.run)
    site = run / 'site'
    profiles = [p.strip() for p in args.profiles.split(',') if p.strip()]
    report = {'graph': [], 'page_graph': [], 'sizes': budgets_check.graph_sizes(site)}
    with serve.Server(site) as lsg, sync_playwright() as playwright:
        # Headless Chromium draws WebGL on the CPU (SwiftShader) unless it is given the GPU; a phone has one.
        gpu = ['--enable-gpu'] + (['--use-angle=metal'] if sys.platform == 'darwin' else [])
        browser = playwright.chromium.launch(args=['--enable-precise-memory-info', *gpu])
        for profile in profiles:
            row = {'profile': profile, 'build': 'lsg', **measure_graph(browser, lsg.url + 'graph.html', profile)}
            report['graph'].append(row)
            print(json.dumps(row), flush=True)
            # The right sidebar needs 640px; the phone rows keep the phone's CPU and network throttling.
            PROFILES['wide-' + profile] = {**PROFILES[profile], 'viewport': {'width': 1280, 'height': 800},
                                           'mobile': False, 'scale': 1}
            for name in GRAPH_PAGES:
                route = common.lsg_route(name)
                if not (site / route).exists():
                    continue
                row = {'page': name, 'profile': profile,
                       **measure_page_graph(browser, lsg.url + route, 'wide-' + profile)}
                report['page_graph'].append(row)
                print(json.dumps(row, ensure_ascii=False), flush=True)
        browser.close()
    if args.baseline_lsg:
        settings = json.loads((run / 'settings.json').read_text(encoding='utf-8'))
        with tempfile.TemporaryDirectory(prefix='lsg-graph-build-') as temp:
            options = settings['lsg_options']
            report['build'] = {
                'seconds': time_publish(common.lsg_binary(), settings['garden'], Path(temp) / 'new', options),
                'baseline_seconds': time_publish(args.baseline_lsg, settings['garden'], Path(temp) / 'old', options),
                'baseline': str(args.baseline_lsg),
            }
    (run / 'graph-perf.json').write_text(json.dumps(report, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')
    print('\n'.join(graph_markdown(report, budgets)))
    if args.record:
        record_graph_sections(report, budgets)


GRAPH_SECTIONS = ['Graph view', 'Page graph']
SEARCH_SECTIONS = ['Search index', 'Search', 'Search latency per keystroke', 'Search per query']


def record_graph_sections(report, budgets):
    """Replace the graph sections of the Performance page; they sit before the search sections."""
    record_sections(GRAPH_SECTIONS, graph_markdown(report, budgets), before=SEARCH_SECTIONS)


def record_search_sections(report, budgets):
    """Replace the search sections of the Performance page with this measurement."""
    record_sections(SEARCH_SECTIONS, search_markdown(report, budgets))


PLUGIN_FIXTURE = common.REPO / 'tests' / 'fixtures' / 'plugins' / 'recorder' / 'lsg-plugin.json'
PLUGIN_NAVIGATIONS = 20
# Follow a same-site link to `href` and wait until the plugin host has adopted the page.
PLUGIN_NAVIGATE = '''(href) => new Promise((resolve) => {
  const before = performance.getEntriesByName('lsg-host-adopted').length;
  const link = Object.assign(document.createElement('a'), { href });
  document.querySelector('main').append(link);
  link.click();
  const done = () => performance.getEntriesByName('lsg-host-adopted').length > before ? resolve() : setTimeout(done, 5);
  done();
})'''
# Per navigation: from the fetched page's response end to the host's adopted mark.
PLUGIN_TIMES = '''() => performance.getEntriesByName('lsg-host-adopted').map((mark) => {
  const fetched = performance.getEntriesByType('resource')
    .filter((r) => r.initiatorType === 'fetch' && new URL(r.name).pathname === mark.detail && r.responseEnd <= mark.startTime)
    .at(-1);
  return fetched ? [mark.detail.split('/').pop(), mark.startTime - fetched.responseEnd] : null;
}).filter((t) => t !== null)'''


def event_listeners(cdp):
    """Event listeners on the document and the window."""
    total = 0
    for name in ('document', 'window'):
        handle = cdp.send('Runtime.evaluate', {'expression': name})['result']['objectId']
        total += len(cdp.send('DOMDebugger.getEventListeners', {'objectId': handle})['listeners'])
    return total


def measure_plugins(browser, base, routes, profile):
    """Visit every route once, then navigate PLUGIN_NAVIGATIONS more times, in place, with the
    fixture plugin."""
    context, page, cdp = open_page(browser, profile, 'main h1')
    try:
        page.goto(base + routes[0], wait_until='load', timeout=PROFILES[profile]['timeout_ms'])
        # Count listeners only once the page's own scripts, which load after the load event, are in.
        wait_loaded(page, profile)
        page.wait_for_function("document.querySelector('[data-lsg-plugin=\\'fixture-recorder\\']')",
                               timeout=PROFILES[profile]['timeout_ms'])
        # One visit to every page loads the scripts that only some pages need, such as media.js;
        # each installs its document listeners once. Listeners must then stay flat.
        for route in routes[1:] + routes[:1]:
            page.evaluate(PLUGIN_NAVIGATE, route)
        first = event_listeners(cdp)
        for index in range(PLUGIN_NAVIGATIONS):
            page.evaluate(PLUGIN_NAVIGATE, routes[(index + 1) % len(routes)])
        timed = page.evaluate(PLUGIN_TIMES)
        times = [ms for _, ms in timed]
        slowest = max(timed, key=lambda item: item[1])[0]
        return {'navigations': len(times), 'nav_median_ms': metrics.median(times), 'nav_max_ms': max(times),
                'slowest_route': slowest, 'listeners_first': first, 'listeners_last': event_listeners(cdp)}
    finally:
        context.close()


def plugins_markdown(rows, sizes, budgets, titles=None):
    """The Plugins section of the Performance page."""
    limits = budgets.get('plugins', {})
    titles = titles or {}
    lines = ['', '## Plugins', '',
             f'The whole encode garden built with the recorder fixture plugin (`tests/fixtures/plugins/recorder`), '
             f'same-document navigations: one to every fixture page, then {PLUGIN_NAVIGATIONS} more. Navigation is the '
             'time from the fetched page\'s response end to the adopted page: `<main>` swapped, lsg\'s page initializers '
             'run, plugins notified and the fragment revealed. Listeners are the document\'s and window\'s event '
             'listeners after every page has been visited once, when scripts that only some pages load are in, and after '
             f'the {PLUGIN_NAVIGATIONS} more navigations. **Bold** marks a value over its `[plugins]` budget.', '',
             '| Profile | Navigations | Median (ms) | Slowest (ms) | Slowest page | Listeners after one visit each | '
             f'Listeners {PLUGIN_NAVIGATIONS} navigations later |',
             '| --- | --- | --- | --- | --- | --- | --- |']
    for row in rows:
        limit = limits.get('navigation_ms_phone') if row['profile'] == 'phone' else None
        growth = row['listeners_last'] - row['listeners_first']
        median = _marked(f"{row['nav_median_ms']:.1f}", row['nav_median_ms'], limit)
        slowest = _marked(f"{row['nav_max_ms']:.1f}", row['nav_max_ms'], limit)
        last = _marked(str(row['listeners_last']), growth, limits.get('listener_growth'))
        page = titles.get(row['slowest_route'], row['slowest_route'])
        lines.append(f"| {row['profile']} | {row['navigations']} | {median} | {slowest} | {page} "
                     f"| {row['listeners_first']} | {last} |")
    lines += ['', f"Host module `{sizes['host']}`: {sizes['host_bytes']:,} bytes, {sizes['host_gzip']:,} gzip "
                  f"(budget {limits.get('host_gzip_kb', 0) * 1000:,.0f}). Largest fixture page first paint with the plugin: "
                  f"{sizes['first_paint_gzip']:,} gzip ({titles.get(sizes['first_paint_page'], sizes['first_paint_page'])}, "
                  f"{sizes['first_paint_html']:,} bytes of HTML)."]
    return lines


def measure_plugins_run(args, sync_playwright):
    """Build the run's garden with the fixture plugin and measure navigation; with --record,
    replace the Plugins section of the Performance page."""
    budgets = metrics.load_budgets()
    run = common.latest_run(args.run)
    settings = json.loads((run / 'settings.json').read_text(encoding='utf-8'))
    profiles = [p.strip() for p in args.profiles.split(',') if p.strip()]
    rows = []
    with tempfile.TemporaryDirectory(prefix='lsg-plugins-') as temp:
        site = Path(temp) / 'site'
        time_publish(common.lsg_binary(), settings['garden'], site,
                     [*settings['lsg_options'], '--plugin', str(PLUGIN_FIXTURE)], runs=1)
        titles = {common.lsg_route(title): title for title in serve.fixtures(args.fixtures)}
        routes = [route for route in titles if (site / route).exists()]
        host = next(site.glob('lsg-host-*.mjs'))
        paints = {route: budgets_check.page_sizes(site, route)[1] for route in routes}
        largest = max(paints, key=paints.get)
        sizes = {'host': host.name, 'host_bytes': host.stat().st_size, 'host_gzip': metrics.gzip_size(host.read_bytes()),
                 'first_paint_gzip': paints[largest], 'first_paint_page': largest,
                 'first_paint_html': (site / largest).stat().st_size}
        with serve.Server(site) as lsg, sync_playwright() as playwright:
            browser = playwright.chromium.launch(args=['--enable-precise-memory-info'])
            for profile in profiles:
                row = {'profile': profile, **measure_plugins(browser, lsg.url, routes, profile)}
                rows.append(row)
                print(json.dumps(row), flush=True)
            browser.close()
    section = plugins_markdown(rows, sizes, budgets, titles)
    print('\n'.join(section))
    if args.record:
        record_sections(['Plugins'], section)


# First-party plugins (first-party-plugins): the fixture pages the design names, measured in a
# build of a copy of the run's garden with every shipped plugin turned on and in Logseq's own
# export of the same copy, the phone heap after playing an episode across navigations, and the phone
# heap after returning to a Live Set page across navigations.
FIRST_PARTY_PAGES = ['GitP/A/Session/26/11/06-Fri/Set', 'GitP/A/Session/26/11/01-Sun', 'GitP/A/Session/26/10/29-Thu', 'GitP/A/Session/26/10/24-Sat',
                     'GitP/A/Session/26/10/20-Tue', 'GitP/A/Session/26/10/18-Sun', 'GitP/A/Session/26/09/24-Thu',
                     'GitP/A', 'GitP/A/Session',
                     'GitP/A/Session/26/10/24-Sat/Asset/Audio/Full/mp3', 'Home']
FIRST_PARTY_EPISODE = 'GitP/A/Session/26/10/24-Sat'
# The Set page whose track view ableton-set draws; its heap visit returns to it every other navigation.
FIRST_PARTY_SET = 'GitP/A/Session/26/11/06-Fri/Set'
FIRST_PARTY_NAVIGATIONS = 20
# Heap visits per variant; the median is kept, because one visit's heap after garbage collection can
# differ from the next by a few hundred KB, which is the size of the sequence-header budget.
FIRST_PARTY_HEAP_VISITS = 3
FIRST_PARTY_PLAYER = "document.querySelector('.lsg-episode-player audio')"
FIRST_PARTY_SET_VIEW = "document.querySelector('main .lsg-ableton-set')"


def tone_wav(seconds=60, rate=8000, frequency=330):
    """A sine tone as 8-bit mono WAV bytes, served in place of every recording so the
    measurement makes no request outside the local server."""
    samples = bytes(128 + round(40 * math.sin(2 * math.pi * frequency * i / rate)) for i in range(rate * seconds))
    header = (b'RIFF' + (36 + len(samples)).to_bytes(4, 'little') + b'WAVEfmt '
              + (16).to_bytes(4, 'little') + (1).to_bytes(2, 'little') + (1).to_bytes(2, 'little')
              + rate.to_bytes(4, 'little') + rate.to_bytes(4, 'little') + (1).to_bytes(2, 'little')
              + (8).to_bytes(2, 'little'))
    return header + b'data' + len(samples).to_bytes(4, 'little') + samples


def first_party_garden(garden, destination, plugins):
    """A copy of the garden, as advanced_garden makes it, whose config.edn turns on `plugins`."""
    copy = advanced_garden(garden, destination, [])
    budgets_check.with_plugins_key(copy, plugins)
    return copy


def measure_first_party_heap(browser, base, start, routes, profile, blocked=(), play=True):
    """The JS heap after garbage collection once the reader has opened `start`, started its recording
    when `play` is true, and followed FIRST_PARTY_NAVIGATIONS links in place. Each plugin in `blocked`
    has its files refused; with podcast-episode blocked nothing plays, so blocking every plugin gives
    the same visit with only the host. `view` says whether ableton-set's track view is on the page
    at the end."""
    context, page, cdp = open_page(browser, profile, serve.TITLE_SELECTORS['lsg'])
    wav = tone_wav()
    page.route('**/*.mp3', lambda request: request.fulfill(status=200, body=wav, content_type='audio/wav'))
    for plugin_id in blocked:
        page.route(f'**/plugins/{plugin_id}/**', lambda request: request.abort())
    plugin = play and 'podcast-episode' not in blocked
    timeout = PROFILES[profile]['timeout_ms']
    try:
        page.goto(base + start, wait_until='load', timeout=timeout)
        wait_loaded(page, profile)
        page.wait_for_function("performance.getEntriesByType('resource').some((r) => r.name.includes('lsg-host-'))",
                               timeout=timeout)
        if plugin:
            page.wait_for_function(FIRST_PARTY_PLAYER, timeout=timeout)
            page.evaluate(f'{FIRST_PARTY_PLAYER}.play()')
            page.wait_for_function(f'!{FIRST_PARTY_PLAYER}.paused && {FIRST_PARTY_PLAYER}.currentTime > 0.2',
                                   timeout=timeout)
        if not play and 'ableton-set' not in blocked:
            page.wait_for_function(FIRST_PARTY_SET_VIEW, timeout=timeout)
        for index in range(FIRST_PARTY_NAVIGATIONS):
            page.evaluate(PLUGIN_NAVIGATE, routes[index % len(routes)])
        playing = page.evaluate(f'!!{FIRST_PARTY_PLAYER} && !{FIRST_PARTY_PLAYER}.paused')
        view = page.evaluate(f'!!{FIRST_PARTY_SET_VIEW}')
        return {'heap': collect_garbage(cdp), 'playing': playing, 'view': view}
    except Exception as error:  # Playwright raises its own TimeoutError type.
        return {'error': f'{type(error).__name__}: {str(error).splitlines()[0]}'}
    finally:
        context.close()


def first_party_markdown(report, budgets):
    """The First-party plugins section of the Performance page."""
    limits = budgets.get('plugins', {})
    lines = ['', '## First-party plugins', '',
             f"Measured {report['measured']} on a copy of encode garden commit `{report['garden_commit']}` whose "
             f"`logseq/config.edn` holds `:lsg/plugins [{' '.join(':' + p for p in report['plugins'])}]`, built by "
             f"`lsg` `{report['lsg']}` and by Logseq's own export of the same copy, which ignores the key. Each value "
             f"is the median of {report['loads']} loads. **Bold** marks an `lsg` value over its `[desktop]` or "
             '`[phone]` budget.', '',
             '| Page | Profile | Build | Title (ms) | Data before title (KB) | Script before title (KB) | Peak heap (MB) |',
             '| --- | --- | --- | --- | --- | --- | --- |']
    for row in report['pages']:
        if 'error' in row or row.get('missing'):
            lines.append(f"| {row['page']} | {row['profile']} | {row['build']} | {row.get('error', 'missing')} | | | |")
            continue
        profile = budgets.get(row['profile'], {})
        own = row['build'] == 'lsg'
        cells = [_marked(f"{row['title_ms']:.0f}", row['title_ms'], profile.get('title_ms') if own else None),
                 _marked(f"{row['data_before_title'] / 1000:,.1f}", row['data_before_title'] / 1000,
                         profile.get('data_before_title_kb') if own else None),
                 _marked(f"{row['script_before_title'] / 1000:,.1f}", row['script_before_title'] / 1000,
                         profile.get('script_before_title_kb') if own else None),
                 _marked(f"{row['peak_heap'] / 1_000_000:,.1f}", row['peak_heap'] / 1_000_000,
                         profile.get('peak_heap_mb') if own else None)]
        lines.append(f"| {row['page']} | {row['profile']} | {row['build']} | " + ' | '.join(cells) + ' |')
    heap = report['heap']
    sizes = report['sizes']
    lines += ['', f"Phone heap after starting `{FIRST_PARTY_EPISODE}` and following {FIRST_PARTY_NAVIGATIONS} links in "
                  f"place, the median of {FIRST_PARTY_HEAP_VISITS} visits each. A plugin's growth is the heap with its "
                  'module against the heap with its module blocked. Recordings were served as a local tone. **Bold** '
                  'marks a value over its budget.', '',
              f"`ableton-set` draws only on Live Set pages, so its visit opens `{FIRST_PARTY_SET}` instead and "
              f"returns to it every other navigation, ending on it with the track view drawn; its growth is that "
              'visit against the same visit with `ableton-set` blocked.', '']
    if 'growth_mb' in heap:
        lines += [f"Heap: {heap['all_mb']:.2f} MB with every plugin on and the recording playing, "
                  f"{heap['without_episode_mb']:.2f} MB with `podcast-episode` blocked and nothing playing, "
                  f"{heap['host_mb']:.2f} MB with every plugin blocked. On the Set visit, {heap['set_mb']:.2f} MB "
                  f"with every plugin on and {heap['without_set_mb']:.2f} MB with `ableton-set` blocked.", '',
                  '| Plugin | Phone heap growth (MB) | Budget (MB) | Module and stylesheet (gzip bytes) | Budget (bytes) |',
                  '| --- | --- | --- | --- | --- |']
    else:
        lines += [f"Heap: {heap.get('error', 'not measured')}.", '',
                  '| Plugin | Phone heap growth (MB) | Budget (MB) | Module and stylesheet (gzip bytes) | Budget (bytes) |',
                  '| --- | --- | --- | --- | --- |']
    for plugin in report['plugins']:
        table = limits.get(plugin, {})
        growth = heap.get('growth_mb', {}).get(plugin)
        size = sizes['script_styles_gzip'].get(plugin)
        size_limit = table.get('script_styles_gzip_kb', 0) * 1000
        lines.append(f"| `{plugin}` | "
                     + (_marked(f'{growth:.2f}', growth, table.get('phone_heap_growth_mb')) if growth is not None else '')
                     + f" | {table.get('phone_heap_growth_mb')} | "
                     + (_marked(f'{size:,}', size, size_limit) if size is not None else '')
                     + f' | {size_limit:,.0f} |')
    lines += ['', f"Pages that load plugin code before the title: {sizes['plugin_script_before_title']}."]
    return lines


def first_party_failures(report, budgets):
    """Budget overruns among the lsg rows, the heap growth and the plugin's size."""
    failures = []
    for row in report['pages']:
        if row['build'] != 'lsg' or 'error' in row or row.get('missing'):
            if row['build'] == 'lsg':
                failures.append(f"{row['page']} ({row['profile']}): {row.get('error', 'missing from the lsg build')}")
            continue
        profile = budgets[row['profile']]
        for field, key, scale in (('title_ms', 'title_ms', 1), ('data_before_title', 'data_before_title_kb', 1000),
                                  ('script_before_title', 'script_before_title_kb', 1000),
                                  ('peak_heap', 'peak_heap_mb', 1_000_000)):
            if row[field] / scale > profile[key]:
                failures.append(f"{row['page']} ({row['profile']}): {field} {row[field] / scale:,.1f} over {profile[key]}")
    heap = report['heap']
    if 'error' in heap:
        failures.append(f"phone heap after playing: {heap['error']}")
    else:
        if not heap['playing']:
            failures.append('podcast-episode: the recording stopped during the navigations')
        if not heap['set_view']:
            failures.append(f'ableton-set: no track view on {FIRST_PARTY_SET} after the navigations')
        for plugin, growth in heap['growth_mb'].items():
            limit = budgets['plugins'][plugin]['phone_heap_growth_mb']
            if growth > limit:
                failures.append(f"{plugin}: phone heap grows {growth:.2f} MB, over {limit}")
    for plugin, size in report['sizes']['script_styles_gzip'].items():
        if size > budgets['plugins'][plugin]['script_styles_gzip_kb'] * 1000:
            failures.append(f"{plugin}: script and styles {size:,} gzip over budget")
    if report['sizes']['plugin_script_before_title']:
        failures.append(f"plugin code before the title on {report['sizes']['plugin_script_before_title']} pages")
    return failures


def measure_first_party_run(args, sync_playwright):
    """Measure FIRST_PARTY_PAGES in lsg with every shipped first-party plugin on and in Logseq's
    export of the same garden copy, and the phone heap after playing across navigations and after
    returning to a Set page across navigations; with
    --record, replace the First-party plugins section of the Performance page. The copy and both
    builds stay in the run directory under first-party/, and a later run reuses Logseq's export when
    the garden commit has not changed."""
    logseq_export = common.program('logseq-export')
    budgets = metrics.load_budgets()
    run = common.latest_run(args.run)
    settings = json.loads((run / 'settings.json').read_text(encoding='utf-8'))
    profiles = [p.strip() for p in args.profiles.split(',') if p.strip()]
    plugins = budgets_check.shipped_first_party()
    work = run / 'first-party'
    shutil.rmtree(work / 'garden', ignore_errors=True)
    shutil.rmtree(work / 'lsg', ignore_errors=True)
    work.mkdir(exist_ok=True)
    garden = first_party_garden(settings['garden'], work / 'garden', plugins)
    time_publish(common.lsg_binary(), garden, work / 'lsg', settings['lsg_options'], runs=1)
    stamp = json.dumps({'garden_commit': settings['garden_commit']})
    stamp_file = work / 'logseq-stamp.json'
    if not ((work / 'logseq' / 'index.html').exists() and stamp_file.exists()
            and stamp_file.read_text(encoding='utf-8') == stamp):
        shutil.rmtree(work / 'logseq', ignore_errors=True)
        logseq_build(garden, work / 'logseq')
        stamp_file.write_text(stamp, encoding='utf-8')
    names = {common.normalize(p.name)
             for p in logseq_export.logseq_pages((work / 'logseq' / 'index.html').read_text(encoding='utf-8'))}
    lsg_index = common.lsg_index(work / 'lsg')
    listed = {p['id']: p for p in json.loads((work / 'lsg' / 'lsg-site.json').read_text(encoding='utf-8'))['plugins']}
    targets = {title: serve.targets(title, names, lsg_index, work / 'lsg') for title in FIRST_PARTY_PAGES}
    before_title = sum(1 for target in targets.values() if target['lsg']
                       and 'plugins/' in ' '.join(re.findall(r'(?:src|href)="([^"]*)"',
                                                             (work / 'lsg' / target['lsg']).read_text(encoding='utf-8'))))
    sizes = {'script_styles_gzip': {plugin: metrics.gzip_size(b''.join(
                 (work / 'lsg' / f).read_bytes() for f in [listed[plugin]['module'], *listed[plugin]['styles']]))
                 for plugin in plugins if listed.get(plugin, {}).get('module')},
             'plugin_script_before_title': before_title}
    pages = []
    with serve.Server(work / 'logseq') as logseq, serve.Server(work / 'lsg') as site, \
            sync_playwright() as playwright:
        browser = playwright.chromium.launch(args=['--enable-precise-memory-info', '--autoplay-policy=no-user-gesture-required'])
        servers = {'logseq': logseq, 'lsg': site}
        for title in FIRST_PARTY_PAGES:
            for profile in profiles:
                for build_name, server in servers.items():
                    row = {'page': title, 'profile': profile, 'build': build_name}
                    if targets[title][build_name] is None:
                        pages.append({**row, 'missing': True})
                        continue
                    loads = [measure_load(browser, server.url + targets[title][build_name], build_name, profile)
                             for _ in range(args.loads)]
                    good = [load for load in loads if 'error' not in load]
                    row.update(metrics.summarize_loads(good) if good else {'error': loads[0]['error']})
                    pages.append(row)
                    print(json.dumps(row, ensure_ascii=False), flush=True)
        start = targets[FIRST_PARTY_EPISODE]['lsg']
        set_page = targets[FIRST_PARTY_SET]['lsg']
        routes = [targets[t]['lsg'] for t in FIRST_PARTY_PAGES
                  if targets[t]['lsg'] and t not in (FIRST_PARTY_EPISODE, FIRST_PARTY_SET)]
        # The Set visit alternates another page and the Set, so the view is drawn ten times and is on
        # the page after the last navigation.
        set_routes = [route for other in [start, *routes] for route in (other, set_page)]
        missing = [t for t, target in ((FIRST_PARTY_EPISODE, start), (FIRST_PARTY_SET, set_page)) if not target]
        heap = {'error': f'{", ".join(missing)} missing from the lsg build'}
        if not missing:
            # Every plugin on and playing; podcast-episode blocked, so nothing plays; every plugin
            # blocked, leaving the host. Each plugin's growth is the step its own module adds. The Set
            # visit, with every plugin on and with ableton-set blocked, gives ableton-set's growth.
            variants = {'all': (start, routes, (), True), 'without_episode': (start, routes, ('podcast-episode',), True),
                        'host': (start, routes, tuple(plugins), True),
                        'set': (set_page, set_routes, (), False),
                        'without_set': (set_page, set_routes, ('ableton-set',), False)}
            visits = {name: [measure_first_party_heap(browser, site.url, first, visit_routes, 'phone', blocked, play)
                             for _ in range(FIRST_PARTY_HEAP_VISITS)]
                      for name, (first, visit_routes, blocked, play) in variants.items()}
            errors = [visit['error'] for runs in visits.values() for visit in runs if 'error' in visit]
            if errors:
                heap = {'error': errors[0]}
            else:
                mb = {name: statistics.median(visit['heap'] for visit in runs) / 1_000_000
                      for name, runs in visits.items()}
                heap = {'all_mb': mb['all'], 'without_episode_mb': mb['without_episode'], 'host_mb': mb['host'],
                        'set_mb': mb['set'], 'without_set_mb': mb['without_set'],
                        'growth_mb': {'ableton-set': mb['set'] - mb['without_set'],
                                      'podcast-episode': mb['all'] - mb['without_episode'],
                                      'sequence-header': mb['without_episode'] - mb['host']},
                        'visits': {name: [visit['heap'] for visit in runs] for name, runs in visits.items()},
                        'playing': all(visit['playing'] for visit in visits['all']),
                        'set_view': all(visit['view'] for visit in visits['set'])}
        print(json.dumps(heap), flush=True)
        browser.close()
    report = {'measured': datetime.now(timezone.utc).strftime('%Y-%m-%d'),
              'garden_commit': settings['garden_commit'][:7], 'lsg': common.git_commit(common.REPO)[:7],
              'plugins': plugins, 'loads': args.loads, 'pages': pages, 'heap': heap, 'sizes': sizes}
    (work / 'perf.json').write_text(json.dumps(report, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')
    section = first_party_markdown(report, budgets)
    print('\n'.join(section))
    if args.record:
        record_sections(['First-party plugins'], section)
    failures = first_party_failures(report, budgets)
    if failures:
        raise SystemExit('\n'.join(failures))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--run', help='run directory from parity:build and parity:compare (default: the latest)')
    parser.add_argument('--fixtures', default=str(serve.FIXTURES), help='fixture list, one title per line')
    parser.add_argument('--profiles', default='desktop,phone', help='comma-separated profiles')
    parser.add_argument('--loads', type=int, default=3, help='loads per page, build and profile')
    parser.add_argument('--builds', default='logseq,lsg',
                        help='comma-separated builds to measure; other builds keep their rows from this run')
    parser.add_argument('--search-site', type=Path,
                        help='Measure search only, in a built site; a parity run\'s site also measures Logseq beside it')
    parser.add_argument('--search-path', default='index.html', help='Page path inside --search-site (for a host prefix)')
    parser.add_argument('--search-output', type=Path, help='JSON destination for standalone search measurements')
    parser.add_argument('--search-queries', type=Path, default=QUERIES, help='Query fixture list for search measurements')
    parser.add_argument('--record', action='store_true',
                        help='rewrite the lsg/Ref/Logseq-Compatibility/Performance page, '
                             'logseq-gardener-docs/pages/lsg___Ref___Logseq-Compatibility___Performance.md; with --search-site, '
                             'its search sections and docs/parity/search-performance.json')
    parser.add_argument('--graph', action='store_true',
                        help="measure only the graph view and Page graph in the run's site; with --record, "
                             'replace their sections of the Performance page')
    parser.add_argument('--site-size', action='store_true',
                        help="report only the run's two sites' sizes and file counts (with --record, their section)")
    parser.add_argument('--slides', action='store_true',
                        help="measure only View as slides in the run's site; with --record, replace its section "
                             'of the Performance page')
    parser.add_argument('--media', action='store_true',
                        help="measure only the video pages in the run's site; with --record, replace their "
                             'section of the Performance page')
    parser.add_argument('--sidebar', action='store_true',
                        help=f"measure only the right sidebar on {common.SIDEBAR_PAGE} in the run's site; with --record, "
                             'replace its section of the Performance page')
    parser.add_argument('--queries', action='store_true',
                        help=f"measure only {QUERIES_PAGE}, the queries analysis's test queries, on a copy of the "
                             "run's garden; with --record, replace its section of the Performance page")
    parser.add_argument('--advanced-queries', action='store_true',
                        help=f'measure only {ADVANCED_PAGE} and {ADVANCED_ALL_PAGE}, advanced queries added to a copy '
                             "of the run's garden, in lsg and in Logseq's own export of the copy; with --record, "
                             'replace its section of the Performance page')
    parser.add_argument('--flashcards', action='store_true',
                        help=f"measure only {FLASHCARDS_PAGE}, {FLASHCARDS_CARDS} cloze cards and a deck, on a copy of "
                             "the run's garden; with --record, replace its section of the Performance page")
    parser.add_argument('--plugins', action='store_true',
                        help="build the run's garden with the recorder fixture plugin and measure same-document "
                             'navigation; with --record, replace its section of the Performance page')
    parser.add_argument('--first-party', action='store_true',
                        help='Measure the first-party plugins on the GitP/A fixture pages, a Live Set page among them, of a '
                             'copy of the run\'s garden, in lsg and in Logseq\'s own export of the copy (with --record, '
                             'their section)')
    parser.add_argument('--memory', default=common.FULL_MEMORY,
                        help="with --advanced-queries or --first-party, which run Logseq's export of the whole "
                             f'garden in a systemd scope of their own, its memory limit (default: {common.FULL_MEMORY})')
    parser.add_argument('--baseline-lsg', type=Path,
                        help='also time a whole-garden build with this lsg binary, such as one built before a feature')
    args = parser.parse_args()
    if args.advanced_queries or args.first_party:
        # Both build Logseq's export of the whole garden, which needs more than an agent's budget.
        common.run_in_own_scope(args.memory)
    common.install_chromium()
    from playwright.sync_api import sync_playwright

    if args.search_site:
        measure_search_site(args, sync_playwright)
        return
    if args.graph:
        measure_graph_run(args, sync_playwright)
        return
    if args.slides:
        measure_slides_run(args, sync_playwright)
        return
    if args.site_size:
        run = common.latest_run(args.run)
        if args.record:
            record_site_size(run, metrics.load_budgets())
        else:
            print('\n'.join(site_size_markdown(site_sizes(run), metrics.load_budgets())))
        return
    if args.media:
        measure_media_run(args, sync_playwright)
        return
    if args.sidebar:
        measure_sidebar_run(args, sync_playwright)
        return
    if args.queries:
        measure_queries_run(args, sync_playwright)
        return
    if args.advanced_queries:
        measure_advanced_queries_run(args, sync_playwright)
        return
    if args.flashcards:
        measure_flashcards_run(args, sync_playwright)
        return
    if args.plugins:
        measure_plugins_run(args, sync_playwright)
        return
    if args.first_party:
        measure_first_party_run(args, sync_playwright)
        return

    run = common.latest_run(args.run)
    settings = json.loads((run / 'settings.json').read_text(encoding='utf-8'))
    logseq_dir = run / 'logseq'
    if not logseq_dir.exists():
        raise SystemExit('Logseq build missing; run `mise run parity:compare` first')
    names = {common.normalize(p.name) for p in logseq_db.read_pages(logseq_dir / 'static/js/db.gz')}
    lsg_index = common.lsg_index(run / 'site')
    budgets = metrics.load_budgets()
    profiles = [p.strip() for p in args.profiles.split(',') if p.strip()]
    queries = serve.fixtures(QUERIES)
    builds = [b.strip() for b in args.builds.split(',') if b.strip()]
    previous = run / 'perf.json'
    kept = json.loads(previous.read_text(encoding='utf-8')) if previous.exists() else {'pages': [], 'search': []}
    pages, search = [], []
    with serve.Server(logseq_dir) as logseq, serve.Server(run / 'site') as lsg, sync_playwright() as playwright:
        browser = playwright.chromium.launch(args=['--enable-precise-memory-info'])
        servers = {name: server for name, server in (('logseq', logseq), ('lsg', lsg)) if name in builds}
        for name in serve.fixtures(args.fixtures):
            target = serve.targets(name, names, lsg_index, run / 'site')
            for profile in profiles:
                for build, server in servers.items():
                    row = {'page': name, 'profile': profile, 'build': build}
                    if target[build] is None:
                        pages.append({**row, 'missing': True})
                        continue
                    loads = [measure_load(browser, server.url + target[build], build, profile)
                             for _ in range(args.loads)]
                    good = [load for load in loads if 'error' not in load]
                    row.update(metrics.summarize_loads(good) if good else {'error': loads[0]['error']})
                    row['loads'] = len(good)
                    pages.append(row)
                    print(json.dumps(row, ensure_ascii=False), flush=True)
        feed, zoom, references, all_pages, hierarchy = [], [], [], [], []
        all_pages_target = serve.targets('All pages', names, lsg_index, run / 'site')
        list_file = run / 'site' / '_pages' / 'list.json'
        list_gzip = metrics.gzip_size(list_file.read_bytes()) if list_file.exists() else 0
        hierarchy_target = serve.targets(HIERARCHY_PAGE, names, lsg_index, run / 'site')
        zoom_target = serve.targets(ZOOM_PAGE, names, lsg_index, run / 'site')
        references_target = serve.targets(REFERENCES_PAGE, names, lsg_index, run / 'site')
        for profile in profiles:
            for build, server in servers.items():
                home = server.url + serve.LOGSEQ_ROUTES['Home'] if build == 'logseq' else server.url + 'index.html'
                row = {'profile': profile, 'build': build, **measure_search(browser, home, build, profile, queries)}
                search.append(row)
                print(json.dumps(row), flush=True)
                row = {'profile': profile, 'build': build, **measure_feed(browser, home, build, profile)}
                feed.append(row)
                print(json.dumps(row), flush=True)
                if build == 'lsg' and references_target['lsg'] is not None:
                    row = {'profile': profile, 'build': build,
                           **measure_references(browser, server.url + references_target['lsg'], profile)}
                    references.append(row)
                    print(json.dumps(row), flush=True)
                if build == 'lsg' and all_pages_target['lsg'] is not None:
                    row = {'profile': profile, 'build': build, 'list_gzip': list_gzip,
                           **measure_all_pages(browser, server.url + all_pages_target['lsg'], profile)}
                    all_pages.append(row)
                    print(json.dumps(row, ensure_ascii=False), flush=True)
                if build == 'lsg' and hierarchy_target['lsg'] is not None:
                    row = {'profile': profile, 'build': build,
                           **measure_hierarchy(browser, server.url + hierarchy_target['lsg'], profile)}
                    hierarchy.append(row)
                    print(json.dumps(row), flush=True)
                if zoom_target[build] is not None:
                    row = {'profile': profile, 'build': build,
                           **measure_zoom(browser, server.url + zoom_target[build], build, profile)}
                    zoom.append(row)
                    print(json.dumps(row), flush=True)
        browser.close()
    pages = merge(kept['pages'], pages, builds, ('page', 'profile', 'build'))
    search = merge(kept['search'], search, builds, ('profile', 'build'))
    feed = merge(kept.get('feed', []), feed, builds, ('profile', 'build'))
    zoom = merge(kept.get('zoom', []), zoom, builds, ('profile', 'build'))
    references = merge(kept.get('references', []), references, builds, ('profile', 'build'))
    all_pages = merge(kept.get('all_pages', []), all_pages, builds, ('profile', 'build'))
    hierarchy = merge(kept.get('hierarchy', []), hierarchy, builds, ('profile', 'build'))
    build_rows = measure_build(settings, args.baseline_lsg) if 'lsg' in builds else kept.get('build', [])
    for row in build_rows:
        print(json.dumps(row), flush=True)
    garden = Path(settings['garden'])
    results = {
        'summary': {
            'measured': datetime.now(timezone.utc).strftime('%Y-%m-%d'),
            'garden commit': settings['garden_commit'][:7],
            'gh-pages commit': common.logseq_build_commit(run, garden)[:7],
            'lsg': f"{settings['lsg_version']} ({settings['lsg_commit'][:7]})",
            'profiles': ', '.join(profiles),
        },
        'search_index': index_summary(run / 'site') if (run / 'site' / 'lsg-search-manifest.json').is_file() else None,
        'pages': pages,
        'search': search,
        'feed': feed,
        'zoom': zoom,
        'references': references,
        'all_pages': all_pages,
        'hierarchy': hierarchy,
        'build': build_rows,
        'site_size': site_sizes(run),
    }
    (run / 'perf.json').write_text(json.dumps(results, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')
    text = markdown(results, budgets)
    (run / 'perf.md').write_text(text, encoding='utf-8')
    if args.record:
        PERFORMANCE_PAGE.write_text('\n'.join(whole_report(read_page(), text.splitlines())) + '\n',
                                    encoding='utf-8')
    print(f"Results: {run / 'perf.md'}")


if __name__ == '__main__':
    main()
