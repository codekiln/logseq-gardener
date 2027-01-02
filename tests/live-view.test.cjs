const { readFileSync } = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');
const assert = require('node:assert/strict');
const source = readFileSync(path.join(__dirname, '../crates/logseq-gardener-lsp/src/features/live/live.js'), 'utf8');

// Just enough of a page for the live view's script: its settings, a <main> and an event stream.
function page(settings, timers = { setTimeout, clearTimeout }) {
  const streams = [];
  const prepended = [];
  const listeners = new Map();
  const main = {
    prepend(node) { prepended.push(node); },
    querySelector() { return null; },
  };
  const byId = new Map();
  // The page's stylesheet links, in order, starting with lsg's own.
  const links = [{ getAttribute: () => 'lsg-site.css', after(node) { links.splice(1, 0, node); } }];
  const body = { children: [], append(node) { node.parent = this; this.children.push(node); } };
  const document = {
    readyState: 'complete',
    body,
    querySelector(selector) {
      if (selector === 'script[data-lsg-live]') return { textContent: JSON.stringify(settings) };
      if (selector === 'main') return main;
      if (selector.includes('href^="custom.css"')) return links.find(link => link.getAttribute('href')?.startsWith('custom.css')) ?? null;
      if (selector.includes('href="lsg-site.css"')) return links[0];
      return null;
    },
    getElementById(id) { return byId.get(id) ?? null; },
    createElement(tag) {
      const node = {
        tagName: tag.toUpperCase(), attributes: {},
        setAttribute(name, value) { this.attributes[name] = value; },
        getAttribute(name) { return this.attributes[name]; },
        after(next) { links.splice(links.indexOf(this) + 1, 0, next); },
        remove() {
          this.removed = true; byId.delete(this.id); const at = links.indexOf(this); if (at >= 0) links.splice(at, 1);
          const index = this.parent?.children.indexOf(this) ?? -1;
          if (index >= 0) this.parent.children.splice(index, 1);
        },
        // Enough of an element for the notice stack.
        children: [], dataset: {}, handlers: {},
        append(...nodes) { for (const node of nodes) { node.parent = this; this.children.push(node); } },
        prepend(node) { node.parent = this; this.children.unshift(node); },
        addEventListener(name, callback) { this.handlers[name] = callback; },
        querySelector(selector) { return selector.startsWith(':scope > .') ? this.children.find(child => selector.endsWith('.' + child.className)) ?? null : null; },
        get isConnected() { return Boolean(this.parent); },
      };
      return node;
    },
    // A listener for the capture phase is kept under `name:capture`. Each event calls every
    // listener for it, in the order they were added.
    addEventListener(name, callback, capture) {
      const key = capture ? name + ':capture' : name;
      const before = listeners.get(key);
      listeners.set(key, before ? event => { before(event); callback(event); } : callback);
    },
  };
  class EventSource {
    constructor(url) { this.url = url; this.readyState = 0; streams.push(this); }
  }
  EventSource.CLOSED = 2;
  const window = { addEventListener() {} };
  const assigned = [];
  // Each request the script makes, and the answer it gets.
  const fetched = [];
  const answers = [];
  const fetch = (url, options) => {
    fetched.push({ url, ...options });
    const answer = answers.shift() ?? { result: 'landed' };
    return Promise.resolve({ ok: true, json: () => Promise.resolve(answer) });
  };
  const Element = class {};
  const location = {
    href: 'http://127.0.0.1:4000/' + settings.route, origin: 'http://127.0.0.1:4000', pathname: '/' + settings.route,
    assign(url) { assigned.push(url); },
  };
  const context = {
    window, document, location, EventSource, URLSearchParams, Object, JSON, String, Number, Math, console,
    Element, fetch, URL, requestAnimationFrame: f => f(), setTimeout: timers.setTimeout, clearTimeout: timers.clearTimeout,
  };
  // An element made by the script is found by its id once it has one.
  const createElement = document.createElement;
  document.createElement = tag => {
    const node = createElement(tag);
    return new Proxy(node, { set(target, key, value) { target[key] = value; if (key === 'id') byId.set(value, target); return true; } });
  };
  context.Object = { ...Object, assign(target, ...sources) { for (const s of sources) for (const k of Object.keys(s)) target[k] = s[k]; return target; } };
  vm.runInNewContext(source, context);
  // The texts of the notices at the top right, in order.
  const notices = () => body.children.flatMap(stack => stack.children).filter(node => node.className === 'lsg-live-toast')
    .map(node => node.children[1].textContent);
  return { streams, prepended, listeners, window, links, assigned, document, fetched, answers, Element, settings: window.logseqGardenerLive, body, notices };
}

test('subscribes to updates for its page and the render it was drawn from', () => {
  const { streams, listeners, window } = page({ token: 't', route: 'Fruit/', serial: 7, version: 1, source: 'pages/Fruit.md', wait: null });
  assert.equal(streams.length, 1);
  assert.equal(streams[0].url, '/_lsg/live/events?route=Fruit%2F&serial=7');
  assert.equal(window.logseqGardenerLive.route, 'Fruit/', 'the live module reads the settings here');
  assert.ok(listeners.has('click'), 'a click on a block edits it');
});

test('shows why the newest text waits, and clears it when it no longer waits', () => {
  const { streams, prepended } = page({ token: 't', route: 'Fruit/', serial: 1, version: 1, source: 'pages/Fruit.md', wait: null });
  streams[0].onmessage({ data: JSON.stringify({ version: 2, wait: 'This change shows after you save the page.' }) });
  assert.equal(prepended.length, 1);
  assert.equal(prepended[0].textContent, 'This change shows after you save the page.');
  streams[0].onmessage({ data: JSON.stringify({ version: 3, wait: null }) });
  assert.equal(prepended[0].removed, true);
});

test('swaps the garden\'s custom.css when it changes, after the new file loads', () => {
  const { streams, links } = page({ token: 't', route: 'Fruit/', serial: 1, version: 1, source: 'pages/Fruit.md', wait: null });
  const hrefs = () => links.map(link => link.getAttribute('href'));
  streams[0].onmessage({ data: JSON.stringify({ styles: 'custom.css?v=1' }) });
  assert.deepEqual(hrefs(), ['lsg-site.css', 'custom.css?v=1'], 'a new link goes after lsg\'s styles');
  streams[0].onmessage({ data: JSON.stringify({ styles: 'custom.css?v=2' }) });
  assert.deepEqual(hrefs(), ['lsg-site.css', 'custom.css?v=1', 'custom.css?v=2'], 'the old link stays while the new file loads');
  streams[0].onmessage({ data: JSON.stringify({ styles: 'custom.css?v=3' }) });
  assert.deepEqual(hrefs(), ['lsg-site.css', 'custom.css?v=1', 'custom.css?v=3'], 'a newer change replaces a file still loading');
  links[2].onload();
  assert.deepEqual(hrefs(), ['lsg-site.css', 'custom.css?v=3']);
  streams[0].onmessage({ data: JSON.stringify({ styles: 'custom.css?v=4' }) });
  links[2].onerror();
  assert.deepEqual(hrefs(), ['lsg-site.css', 'custom.css?v=3'], 'a file that fails to load keeps the styles the page had');
  streams[0].onmessage({ data: JSON.stringify({ styles: null }) });
  assert.deepEqual(hrefs(), ['lsg-site.css'], 'a removed file takes its link away');
});

test('opens the page Neovim entered', () => {
  const { streams, assigned } = page({ token: 't', route: 'Fruit/', serial: 1, version: 1, source: 'pages/Fruit.md', wait: null });
  streams[0].onmessage({ data: JSON.stringify({ follow: '/Pear/' }) });
  assert.deepEqual(assigned, ['/Pear/']);
});

test('keeps the page while a block is being edited', () => {
  const { streams, assigned, document } = page({ token: 't', route: 'Fruit/', serial: 1, version: 1, source: 'pages/Fruit.md', wait: null });
  const querySelector = document.querySelector;
  document.querySelector = selector => selector === '.lsg-live-editor' ? {} : querySelector(selector);
  streams[0].onmessage({ data: JSON.stringify({ follow: '/Pear/' }) });
  assert.deepEqual(assigned, []);
});

// A link the person clicks, with the main button and no modifier key unless `event` says so.
function click(Element, href, event = {}, attributes = {}) {
  const link = Object.assign(new Element(), {
    href: new URL(href, 'http://127.0.0.1:4000/Fruit/').href,
    target: attributes.target ?? '',
    hasAttribute: name => name in attributes,
    closest: selector => selector.startsWith('a') ? link : null,
  });
  return { target: link, button: 0, defaultPrevented: false, ...event };
}

test('a click on a link to another page opens it in Neovim, and the browser loads it', async () => {
  const { streams, listeners, fetched, assigned, Element } = page({ token: 't', route: 'Fruit/', serial: 1, version: 1, source: 'pages/Fruit.md', wait: null });
  const event = click(Element, '../Pear/');
  listeners.get('click')(event);
  assert.equal(fetched.length, 1);
  assert.equal(fetched[0].url, '/_lsg/live/visit');
  assert.equal(fetched[0].method, 'POST');
  assert.equal(fetched[0].keepalive, true, 'the request outlives the page');
  assert.equal(fetched[0].headers['X-Lsg-Live-Token'], 't');
  assert.deepEqual(JSON.parse(fetched[0].body), { route: '/Pear/' });
  assert.equal(event.defaultPrevented, false, 'the browser follows the link itself');
  // Neovim enters the page and the view follows it; the browser is already on its way.
  streams[0].onmessage({ data: JSON.stringify({ follow: '/Pear/' }) });
  assert.deepEqual(assigned, []);
  streams[0].onmessage({ data: JSON.stringify({ follow: '/Plum/' }) });
  assert.deepEqual(assigned, ['/Plum/']);
});

test('other clicks on links open nothing in Neovim', () => {
  const { listeners, fetched, Element } = page({ token: 't', route: 'Fruit/', serial: 1, version: 1, source: 'pages/Fruit.md', wait: null });
  for (const event of [
    click(Element, '../Pear/', { metaKey: true }),
    click(Element, '../Pear/', { button: 1 }),
    click(Element, '../Pear/', { defaultPrevented: true }),
    click(Element, '../Pear/', {}, { target: '_blank' }),
    click(Element, 'https://example.com/'),
    click(Element, '/_lsg/open?file=x'),
    click(Element, '#block-1'),
  ]) listeners.get('click')(event);
  assert.deepEqual(fetched, []);
});

// Blocks that start at these lines, each at a place on screen, in an outline under <main>.
function blocks(document, window, lines, tops) {
  window.innerHeight = 800;
  window.scrolled = [];
  window.scrollBy = (x, y) => window.scrolled.push(y);
  const items = lines.map((line, index) => {
    const classes = new Set();
    return {
      dataset: { lsgLine: String(line) },
      classList: {
        add: name => classes.add(name),
        remove: name => classes.delete(name),
        contains: name => classes.has(name),
      },
      getBoundingClientRect: () => ({ top: tops[index] }),
      isConnected: true,
    };
  });
  const outline = {
    querySelectorAll(selector) {
      if (selector === 'li[data-lsg-line]') return items;
      if (selector === 'li.block-highlight') return items.filter(item => item.classList.contains('block-highlight'));
      return [];
    },
  };
  document.querySelector('main').querySelector = selector => selector === ':scope > ul.outline' ? outline : null;
  return items;
}

const marked = items => items.map(item => item.classList.contains('block-highlight'));

test('marks the block that holds the cursor line, and only that block', () => {
  const { streams, document, window } = page({ token: 't', route: 'Fruit/', serial: 1, version: 1, source: 'pages/Fruit.md', wait: null });
  const items = blocks(document, window, [1, 2, 5], [0, 30, 60]);
  streams[0].onmessage({ data: JSON.stringify({ cursor: 4 }) });
  assert.deepEqual(marked(items), [false, true, false]);
  streams[0].onmessage({ data: JSON.stringify({ cursor: 5 }) });
  assert.deepEqual(marked(items), [false, false, true]);
  assert.deepEqual(window.scrolled, [], 'a block on screen does not scroll');
});

test('drops the mark when Neovim stops following, and marks and scrolls again when it follows', () => {
  const { streams, document, window } = page({ token: 't', route: 'Fruit/', serial: 1, version: 1, source: 'pages/Fruit.md', wait: null });
  const items = blocks(document, window, [1, 40], [0, 2000]);
  streams[0].onmessage({ data: JSON.stringify({ cursor: 40 }) });
  assert.deepEqual(marked(items), [false, true]);
  streams[0].onmessage({ data: JSON.stringify({ cursor: null }) });
  assert.deepEqual(marked(items), [false, false]);
  // A redraw while following is off marks nothing.
  streams[0].onmessage({ data: JSON.stringify({ main: '<ul class="outline"></ul>', version: 2 }) });
  assert.deepEqual(marked(items), [false, false]);
  // Following comes back on the same block: the browser marks it and brings it into view.
  streams[0].onmessage({ data: JSON.stringify({ cursor: 40 }) });
  assert.deepEqual(marked(items), [false, true]);
  assert.deepEqual(window.scrolled, [1600, 1600]);
});

test("scrolls a block off screen so its first line is in the middle of the window", () => {
  const { streams, document, window } = page({ token: 't', route: 'Fruit/', serial: 1, version: 1, source: 'pages/Fruit.md', wait: null });
  blocks(document, window, [1, 40], [0, 2000]);
  streams[0].onmessage({ data: JSON.stringify({ cursor: 40 }) });
  assert.deepEqual(window.scrolled, [1600]);
});

test('a redraw of the same block marks it again without scrolling', () => {
  const { streams, document, window } = page({ token: 't', route: 'Fruit/', serial: 1, version: 1, source: 'pages/Fruit.md', wait: null });
  blocks(document, window, [1, 40], [0, 2000]);
  streams[0].onmessage({ data: JSON.stringify({ cursor: 40 }) });
  // The person scrolled away to read; a keystroke redraws the cursor's block off screen.
  const items = blocks(document, window, [1, 40], [0, 2000]);
  streams[0].onmessage({ data: JSON.stringify({ main: '<ul class="outline"></ul>', version: 2 }) });
  assert.deepEqual(marked(items), [false, true]);
  assert.deepEqual(window.scrolled, []);
});

test('leaves the page still while a block is being edited in the browser', () => {
  const { streams, document, window } = page({ token: 't', route: 'Fruit/', serial: 1, version: 1, source: 'pages/Fruit.md', wait: null });
  const items = blocks(document, window, [1, 40], [0, 2000]);
  const querySelector = document.querySelector;
  document.querySelector = selector => selector === '.lsg-live-editor' ? {} : querySelector(selector);
  streams[0].onmessage({ data: JSON.stringify({ cursor: 40 }) });
  assert.deepEqual(marked(items), [false, false]);
  assert.deepEqual(window.scrolled, []);
});

test('marks the cursor line again after a redraw', () => {
  const { streams, document, window } = page({ token: 't', route: 'Fruit/', serial: 1, version: 1, source: 'pages/Fruit.md', wait: null });
  // Neovim made a block at line 3 before the view drew it.
  let items = blocks(document, window, [1, 2], [0, 30]);
  streams[0].onmessage({ data: JSON.stringify({ cursor: 3 }) });
  assert.deepEqual(marked(items), [false, true]);
  // A whole <main> arrives with the new block, and the script marks it.
  items = blocks(document, window, [1, 2, 3], [0, 30, 60]);
  streams[0].onmessage({ data: JSON.stringify({ main: '<ul class="outline"></ul>', version: 2 }) });
  assert.deepEqual(marked(items), [false, false, true]);
});

test('scrolls after the page loads when the cursor arrives during the load', () => {
  const { streams, document, window } = page({ token: 't', route: 'Fruit/', serial: 1, version: 1, source: 'pages/Fruit.md', wait: null });
  const items = blocks(document, window, [1, 40], [0, 2000]);
  const loads = [];
  window.addEventListener = (name, callback) => loads.push([name, callback]);
  document.readyState = 'interactive';
  streams[0].onmessage({ data: JSON.stringify({ cursor: 40 }) });
  assert.deepEqual(marked(items), [false, true]);
  assert.deepEqual(window.scrolled, []);
  loads.forEach(([name, callback]) => name === 'load' && callback());
  assert.deepEqual(window.scrolled, [1600]);
});

test('opens the collapsed blocks around the marked block', () => {
  const { streams, document, window } = page({ token: 't', route: 'Fruit/', serial: 1, version: 1, source: 'pages/Fruit.md', wait: null });
  const items = blocks(document, window, [1, 2], [0, 30]);
  const details = { open: false };
  const classes = new Set(['folded']);
  const arrow = { attributes: {}, setAttribute(name, value) { this.attributes[name] = value; } };
  const parent = {
    classList: { remove: name => classes.delete(name), contains: name => classes.has(name) },
    dataset: {},
    querySelector: selector => selector === ':scope > details' ? details : selector === ':scope > .lsg-arrow' ? arrow : null,
    parentElement: null,
  };
  items[1].parentElement = { closest: selector => selector === 'li' ? parent : null };
  streams[0].onmessage({ data: JSON.stringify({ cursor: 2 }) });
  assert.equal(details.open, true);
  assert.equal(classes.has('folded'), false);
  assert.equal(arrow.attributes['aria-expanded'], 'true');
  assert.equal(parent.dataset.lsgRevealed, 'true', 'the fold keys still read the block as closed');
});

// A block that starts at `line`, with an arrow, inside the page's <main>.
function foldable(document, Element, line, folded) {
  const classes = new Set(folded ? ['folded'] : []);
  const item = {
    dataset: { lsgLine: String(line) },
    classList: { contains: name => classes.has(name) },
    matches: selector => selector === 'li[data-lsg-line]',
    querySelector: () => null,
    appended: [],
    append(node) { this.appended.push(node); },
    isConnected: true,
  };
  const arrow = Object.assign(new Element(), { closest: selector => selector === '.lsg-arrow' ? arrow : null, parentElement: item });
  document.querySelector('main').contains = node => node === item;
  return { item, arrow };
}

const settled = () => new Promise(resolve => setTimeout(resolve, 0));

test("a click on a block's arrow writes the fold it sets", async () => {
  const { document, listeners, fetched, Element } = page({ token: 't', route: 'Fruit/', serial: 1, version: 3, source: 'pages/Fruit.md', wait: null });
  const { arrow } = foldable(document, Element, 5, false);
  listeners.get('click:capture')({ target: arrow });
  await settled();
  assert.equal(fetched.length, 1);
  assert.equal(fetched[0].url, '/_lsg/live/fold');
  assert.equal(fetched[0].method, 'POST');
  assert.deepEqual(JSON.parse(fetched[0].body), { source: 'pages/Fruit.md', line: 5, version: 3, collapsed: true });

  const { arrow: open } = foldable(document, Element, 7, true);
  listeners.get('click:capture')({ target: open });
  assert.equal(JSON.parse(fetched[1].body).collapsed, false, 'a folded block unfolds');
});

test('a fold that does not land says why, and a page no editor has open says nothing', async () => {
  const { document, listeners, answers, Element } = page({ token: 't', route: 'Fruit/', serial: 1, version: 3, source: 'pages/Fruit.md', wait: null });
  const { item, arrow } = foldable(document, Element, 5, false);
  answers.push({ result: 'closed' }, { result: 'stale' });
  listeners.get('click:capture')({ target: arrow });
  await settled();
  assert.deepEqual(item.appended, []);
  listeners.get('click:capture')({ target: arrow });
  await settled();
  assert.equal(item.appended.length, 1);
  assert.match(item.appended[0].textContent, /changed in Neovim/);
});

test("a click away from an arrow, and the view's own unfolding, write no fold", async () => {
  const { document, window, streams, listeners, fetched, Element } = page({ token: 't', route: 'Fruit/', serial: 1, version: 1, source: 'pages/Fruit.md', wait: null });
  const text = Object.assign(new Element(), { closest: () => null });
  listeners.get('click:capture')({ target: text });
  const items = blocks(document, window, [1, 2], [0, 30]);
  const parent = { classList: { remove() {}, contains: () => false }, dataset: {}, querySelector: selector => selector === ':scope > details' ? { open: false } : null, parentElement: null };
  items[1].parentElement = { closest: selector => selector === 'li' ? parent : null };
  streams[0].onmessage({ data: JSON.stringify({ cursor: 2 }) });
  await settled();
  assert.deepEqual(fetched, []);
});

// A click on the text of `item`, one of the blocks `blocks` made. The block already has an
// editor, so the click opens no other.
function clickBlock(document, Element, item) {
  document.querySelector('main').querySelector(':scope > ul.outline').contains = () => true;
  Object.assign(item, { querySelector: () => ({}) });
  const target = Object.assign(new Element(), { closest: selector => selector === 'li[data-lsg-line]' ? item : null });
  return { target, preventDefault() {} };
}

test("a click on a block's text moves Neovim's cursor to it", () => {
  const { listeners, document, window, fetched, Element } = page({ token: 't', route: 'Fruit/', serial: 1, version: 3, source: 'pages/Fruit.md', wait: null });
  const items = blocks(document, window, [1, 2, 5], [0, 30, 60]);
  listeners.get('click')(clickBlock(document, Element, items[2]));
  assert.equal(fetched.length, 1);
  assert.equal(fetched[0].url, '/_lsg/live/visit');
  assert.equal(fetched[0].method, 'POST');
  assert.equal(fetched[0].headers['X-Lsg-Live-Token'], 't');
  assert.deepEqual(JSON.parse(fetched[0].body), { route: '/Fruit/', line: 5, version: 3 });
});

test("Neovim's cursor on the clicked block marks it without scrolling", () => {
  const { streams, listeners, document, window, Element } = page({ token: 't', route: 'Fruit/', serial: 1, version: 1, source: 'pages/Fruit.md', wait: null });
  const items = blocks(document, window, [1, 40], [0, 2000]);
  listeners.get('click')(clickBlock(document, Element, items[1]));
  streams[0].onmessage({ data: JSON.stringify({ cursor: 40 }) });
  assert.deepEqual(marked(items), [false, true]);
  assert.deepEqual(window.scrolled, []);
  // Neovim's cursor moving on to another block off screen still scrolls to it.
  items[0].getBoundingClientRect = () => ({ top: -500 });
  streams[0].onmessage({ data: JSON.stringify({ cursor: 1 }) });
  assert.deepEqual(marked(items), [true, false]);
  assert.deepEqual(window.scrolled, [-900]);
});

// A key pressed on the page, away from every text field, with Ctrl as Mod off macOS.
const keyOnPage = (Element, key, options = {}) => ({
  key, ctrlKey: true, metaKey: false, altKey: false, shiftKey: false, isComposing: false,
  target: Object.assign(new Element(), { closest: () => null }),
  preventDefault() { this.prevented = true; },
  ...options,
});

test('Mod+Z undoes and Mod+Shift+Z and Mod+Y redo in Neovim', async () => {
  const { listeners, fetched, answers, Element } = page({ token: 't', route: 'Fruit/', serial: 1, version: 3, source: 'pages/Fruit.md', wait: null });
  answers.push({ result: 'nothing' }, { result: 'nothing' }, { result: 'nothing' });
  const undo = keyOnPage(Element, 'z');
  listeners.get('keydown')(undo);
  listeners.get('keydown')(keyOnPage(Element, 'Z', { shiftKey: true }));
  listeners.get('keydown')(keyOnPage(Element, 'y'));
  await settled(); await settled(); await settled();
  assert.ok(undo.prevented);
  assert.deepEqual(fetched.map(request => request.url), ['/_lsg/live/undo', '/_lsg/live/undo', '/_lsg/live/undo']);
  assert.deepEqual(fetched.map(request => JSON.parse(request.body)), [
    { source: 'pages/Fruit.md', version: 3, redo: false },
    { source: 'pages/Fruit.md', version: 3, redo: true },
    { source: 'pages/Fruit.md', version: 3, redo: true },
  ]);
});

test("Mod+Z in another text field, or without Mod, is the browser's", async () => {
  const { listeners, fetched, Element } = page({ token: 't', route: 'Fruit/', serial: 1, version: 3, source: 'pages/Fruit.md', wait: null });
  const field = Object.assign(new Element(), { closest: selector => (selector.includes('input') ? {} : null) });
  listeners.get('keydown')(keyOnPage(Element, 'z', { target: field }));
  listeners.get('keydown')(keyOnPage(Element, 'z', { ctrlKey: false }));
  listeners.get('keydown')(keyOnPage(Element, 'z', { altKey: true }));
  await settled();
  assert.equal(fetched.length, 0);
});

test('an editor without the plugin says undo needs it, and nothing to undo says nothing', async () => {
  const { listeners, answers, notices, Element } = page({ token: 't', route: 'Fruit/', serial: 1, version: 3, source: 'pages/Fruit.md', wait: null });
  const shown = notices;
  answers.push({ result: 'nothing' });
  listeners.get('keydown')(keyOnPage(Element, 'z'));
  await settled(); await settled();
  assert.deepEqual(shown(), []);
  answers.push({ result: 'unsupported' });
  listeners.get('keydown')(keyOnPage(Element, 'z'));
  await settled(); await settled(); await settled();
  assert.match(shown().join('\n'), /needs lsg's Neovim plugin/);
});

// Blocks the person can select: blocks that start at these lines, with no children.
function selectable(document, window, lines) {
  const items = blocks(document, window, lines, lines.map(() => 0));
  for (const item of items) Object.assign(item, { querySelector: () => null, parentElement: null });
  const outline = document.querySelector('main').querySelector(':scope > ul.outline');
  const all = outline.querySelectorAll;
  outline.querySelectorAll = selector => selector === 'li.selected'
    ? items.filter(item => item.classList.contains('selected')) : all(selector);
  outline.querySelector = selector => items.find(item => selector === `li[data-lsg-line="${item.dataset.lsgLine}"]`) ?? null;
  return items;
}
const selected = items => items.map(item => item.classList.contains('selected'));
const shiftClick = (document, Element, item) => {
  const event = { ...clickBlock(document, Element, item), shiftKey: true };
  item.querySelector = () => null;
  return event;
};

test('Shift+click selects a block, and Shift+Down and Shift+Up grow and shrink the selection', async () => {
  const { listeners, document, window, fetched, Element } = page({ token: 't', route: 'Fruit/', serial: 1, version: 3, source: 'pages/Fruit.md', wait: null });
  const items = selectable(document, window, [1, 2, 5, 7]);
  listeners.get('click')(shiftClick(document, Element, items[1]));
  await settled();
  assert.deepEqual(selected(items), [false, true, false, false]);
  assert.equal(fetched.length, 0, 'a Shift+click opens no editor and moves no cursor');
  const down = keyOnPage(Element, 'ArrowDown', { ctrlKey: false, shiftKey: true });
  listeners.get('keydown')(down);
  listeners.get('keydown')(keyOnPage(Element, 'ArrowDown', { ctrlKey: false, shiftKey: true }));
  assert.ok(down.prevented);
  assert.deepEqual(selected(items), [false, true, true, true]);
  listeners.get('keydown')(keyOnPage(Element, 'ArrowUp', { ctrlKey: false, shiftKey: true }));
  assert.deepEqual(selected(items), [false, true, true, false], 'the other way drops the block added last');
  // A Shift+click above selects the range from where the selection started.
  listeners.get('click')(shiftClick(document, Element, items[0]));
  await settled();
  assert.deepEqual(selected(items), [true, true, false, false]);
  listeners.get('keydown')(keyOnPage(Element, 'Escape', { ctrlKey: false }));
  assert.deepEqual(selected(items), [false, false, false, false]);
});

test('Backspace removes the selected blocks in one edit, then edits the block above at its end', async () => {
  const { streams, listeners, document, window, fetched, answers, Element } = page({ token: 't', route: 'Fruit/', serial: 1, version: 3, source: 'pages/Fruit.md', wait: null });
  const items = selectable(document, window, [1, 2, 5, 7]);
  listeners.get('click')(shiftClick(document, Element, items[1]));
  await settled();
  listeners.get('click')(shiftClick(document, Element, items[2]));
  await settled();
  answers.push({ result: 'landed', version: 4 }, { text: 'first' });
  // The editor stops once it has asked for the block's text.
  let asked = 0;
  items[0].querySelector = () => (asked++ ? {} : null);
  listeners.get('keydown')(keyOnPage(Element, 'Backspace', { ctrlKey: false }));
  await settled(); await settled();
  assert.equal(fetched[0].url, '/_lsg/live/edit');
  assert.deepEqual(JSON.parse(fetched[0].body), {
    source: 'pages/Fruit.md', line: 2, lines: [5], version: 3, content: '', action: 'remove',
  });
  assert.deepEqual(selected(items), [false, false, false, false]);
  streams[0].onmessage({ data: JSON.stringify({ version: 4 }) });
  await settled(); await settled(); await settled();
  assert.equal(fetched[1].url, '/_lsg/live/block?source=pages%2FFruit.md&line=1&version=4');
});

test('a removal that does not land keeps the selection', async () => {
  const { listeners, document, window, fetched, answers, Element } = page({ token: 't', route: 'Fruit/', serial: 1, version: 3, source: 'pages/Fruit.md', wait: null });
  const items = selectable(document, window, [1, 2]);
  for (const item of items) item.append = () => {};
  listeners.get('click')(shiftClick(document, Element, items[0]));
  await settled();
  answers.push({ result: 'stale' });
  listeners.get('keydown')(keyOnPage(Element, 'Delete', { ctrlKey: false }));
  await settled(); await settled(); await settled();
  assert.equal(fetched.length, 1);
  assert.deepEqual(selected(items), [true, false]);
});

// Timers that run only when the test moves the clock.
function clock() {
  let now = 0;
  const pending = new Map();
  let next = 0;
  return {
    setTimeout(callback, delay) { pending.set(++next, { at: now + delay, callback }); return next; },
    clearTimeout(id) { pending.delete(id); },
    tick(ms) {
      now += ms;
      for (const [id, timer] of [...pending].sort((a, b) => a[1].at - b[1].at)) {
        if (timer.at <= now && pending.delete(id)) timer.callback();
      }
    },
  };
}
const SETTINGS = { token: 't', route: 'Fruit/', serial: 1, version: 3, source: 'pages/Fruit.md', wait: null };

test('a notice closes as Logseq closes a notification', () => {
  const time = clock();
  const { settings, notices } = page(SETTINGS, time);
  assert.equal(settings.showMsg('Copied 3 blocks'), 'lsg-msg-1');
  settings.showMsg('No tasks found', 'error');
  settings.showMsg('Slow', 'warning', { timeout: 5000 });
  settings.showMsg('Kept', 'success', { timeout: 0 });
  assert.deepEqual(notices(), ['Copied 3 blocks', 'No tasks found', 'Slow', 'Kept']);
  time.tick(2000);
  assert.deepEqual(notices(), ['No tasks found', 'Slow', 'Kept']);
  time.tick(3000);
  assert.deepEqual(notices(), ['No tasks found', 'Kept']);
  time.tick(60000);
  assert.deepEqual(notices(), ['No tasks found', 'Kept']);
});

test('a notice has its status, role and text, never HTML', () => {
  const { settings, body } = page(SETTINGS, clock());
  settings.showMsg('<b>bold</b>', 'error');
  settings.showMsg('[:p "hello"]', 'nonsense');
  settings.showMsg(42, 'warning');
  const toasts = body.children[0].children.filter(node => node.className === 'lsg-live-toast');
  assert.deepEqual(toasts.map(node => [node.dataset.status, node.attributes.role, node.children[1].textContent]), [
    ['error', 'alert', '<b>bold</b>'],
    ['info', 'status', '[:p "hello"]'],
    ['warning', 'status', '42'],
  ]);
  assert.ok(toasts.every(node => node.innerHTML === undefined && node.children[1].innerHTML === undefined));
});

test('a key replaces its notice in place and closeMsg closes it', () => {
  const time = clock();
  const { settings, notices } = page(SETTINGS, time);
  settings.showMsg('first');
  assert.equal(settings.showMsg('Syncing 1 of 3', 'success', { key: 'sync' }), 'sync');
  time.tick(1500);
  assert.equal(settings.showMsg('Syncing 2 of 3', 'success', { key: 'sync' }), 'sync');
  assert.deepEqual(notices(), ['first', 'Syncing 2 of 3']);
  // The replacement gets its own 2 seconds.
  time.tick(1000);
  assert.deepEqual(notices(), ['Syncing 2 of 3']);
  settings.closeMsg('sync');
  settings.closeMsg('missing');
  settings.closeMsg(7);
  assert.deepEqual(notices(), []);
});

test('Clear all shows with more than one notice and closes them all', () => {
  const { settings, body, notices } = page(SETTINGS, clock());
  settings.showMsg('one', 'error');
  const stack = body.children[0];
  assert.equal(stack.children.some(node => node.className === 'lsg-live-notices-clear'), false);
  settings.showMsg('two', 'error');
  const clear = stack.children[0];
  assert.equal(clear.textContent, 'Clear all');
  clear.handlers.click();
  assert.deepEqual(notices(), []);
  assert.equal(stack.children.length, 0);
});

test('the close button closes its notice', () => {
  const { settings, body, notices } = page(SETTINGS, clock());
  settings.showMsg('No tasks found', 'error');
  const close = body.children[0].children[0].children[2];
  assert.equal(close.attributes['aria-label'], 'Close');
  close.handlers.click();
  assert.deepEqual(notices(), []);
});
