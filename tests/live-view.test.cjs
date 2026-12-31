const { readFileSync } = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');
const assert = require('node:assert/strict');
const source = readFileSync(path.join(__dirname, '../crates/logseq-gardener-lsp/src/features/live/live.js'), 'utf8');

// Just enough of a page for the live view's script: its settings, a <main> and an event stream.
function page(settings) {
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
  const document = {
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
        remove() { this.removed = true; byId.delete(this.id); const at = links.indexOf(this); if (at >= 0) links.splice(at, 1); },
      };
      return node;
    },
    addEventListener(name, callback) { listeners.set(name, callback); },
  };
  class EventSource {
    constructor(url) { this.url = url; this.readyState = 0; streams.push(this); }
  }
  EventSource.CLOSED = 2;
  const window = {};
  const assigned = [];
  const location = { assign(url) { assigned.push(url); } };
  const context = {
    window, document, location, EventSource, URLSearchParams, Object, JSON, String, Number, Math, console,
    Element: class {}, requestAnimationFrame: f => f(), setTimeout,
  };
  // An element made by the script is found by its id once it has one.
  const createElement = document.createElement;
  document.createElement = tag => {
    const node = createElement(tag);
    return new Proxy(node, { set(target, key, value) { target[key] = value; if (key === 'id') byId.set(value, target); return true; } });
  };
  context.Object = { ...Object, assign(target, ...sources) { for (const s of sources) for (const k of Object.keys(s)) target[k] = s[k]; return target; } };
  vm.runInNewContext(source, context);
  return { streams, prepended, listeners, window, links, assigned, document };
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
