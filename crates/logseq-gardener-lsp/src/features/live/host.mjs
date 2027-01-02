// The live web view's part of the plugin host. The host imports this module before it sets up
// plugins on a page whose metadata names it. The module returns the calls the host hands to each
// plugin's host object, and `extend`, which adds the calls that need the plugin's id or state.
// live.js, the view's own script, applies each change from Neovim and calls `changed` with the
// blocks it replaced, removed and added; this module turns them into `onPageChanged` events.
// lsg/Ref/Plugin-Host-API, in logseq-gardener-docs/pages/lsg___Ref___Plugin-Host-API.md,
// documents each call.
//
// To add a call, add one line for it in its alphabetical place in the list this module returns,
// in `extend`'s properties, or in the host object in crates/logseq-gardener-sdk/src/site/host.mjs,
// and put its tests in a test file of its own, such as tests/live-host-<call>.test.cjs. Then two
// pull requests that each add a call change different lines, unless their names sort next to
// each other. Prefer `extend` for a call that needs nothing from the site's host: every
// published site with a plugin loads that host, and `mise run parity:budgets` caps its size.
const freeze = Object.freeze;

// A block's property lines, as Logseq 0.10.15's `simplified-property?` and `insert-property`
// read them: the lines of the form `key:: value` right after the block's first line when that
// line is a title, such as a paragraph or a heading, and from the first line otherwise, such as
// when it is itself a property or opens a code fence, a quote or a table.
const isProperty = (line) => /^\s?[^ ]+::/.test(line);
const isTitle = (line) => !isProperty(line) && !/^\s*(```|~~~|>|\|)/.test(line);
// Logseq's parser reads `due_date` and `Due-Date` as the key `due-date`.
const sameKey = (key) => key.toLowerCase().replaceAll('_', '-');
const keyOf = (line) => sameKey(line.trim().split('::')[0]);
const propertyLines = (lines) => {
  const start = isTitle(lines[0]) ? 1 : 0;
  let end = start;
  while (end < lines.length && isProperty(lines[end])) end++;
  return [start, end];
};
// A key a property line can hold, in lower case, or null.
export const propertyKey = (key) => (typeof key === 'string' && /^[^\s:]+$/.test(key) ? key.toLowerCase() : null);
// The value of the property `key` in a block's own text, trimmed, or null.
export const readProperty = (content, key) => {
  const lines = content.split('\n');
  const [start, end] = propertyLines(lines);
  for (let at = start; at < end; at++) {
    if (keyOf(lines[at]) === sameKey(key)) return lines[at].slice(lines[at].indexOf('::') + 2).trim();
  }
  return null;
};
// A block's own text with the property `key` set to `value`, or removed when `value` is null
// or undefined, as Logseq's upsertBlockProperty treats nil. An existing line takes the new
// value in place; a new one goes after the other properties and before `collapsed::`, which
// Logseq's file writer keeps last.
export const writeProperty = (content, key, value) => {
  const lines = content.split('\n');
  const [start, end] = propertyLines(lines);
  const at = lines.slice(start, end).findIndex((line) => keyOf(line) === sameKey(key));
  const line = value == null ? null : `${key}:: ${String(value).trim()}`;
  if (at >= 0) lines.splice(start + at, 1, ...(line === null ? [] : [line]));
  // An empty block has no first line to keep, so the property becomes it, as in Logseq.
  else if (line !== null && content === '') return line;
  else if (line !== null) lines.splice(end > start && keyOf(lines[end - 1]) === 'collapsed' ? end - 1 : end, 0, line);
  return lines.join('\n');
};

// A Logseq `insertBatchBlock` tree, one block or a list of `{ content, properties, children }`,
// as the blocks of the live view's `batch` edit: each block's depth below the tree's top and
// its text, with its `properties` written as property lines, as Logseq 0.10.15's
// `insert-properties` writes them: a key in lower case, and a list value as page references
// joined by `, `. A key's spaces become `-`, where Logseq would write a key with
// spaces that no parser reads as a property. Without `keepUUID` no block keeps an `id`, as
// Logseq's `paste-block-cleanup` drops it. Null when the tree holds no block, a block's
// `content` is not a string, a value would take more than one line, or a kept `id` is not a
// UUID.
// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2080-L2096
const UUID_FORM = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
export const batchBlocks = (batch, keepUUID = false) => {
  const out = [];
  const reference = (item) => `[[${String(item).trim().replace(/^\[\[(.*)\]\]$/, '$1')}]]`;
  const walk = (block, depth) => {
    if (!block || typeof block !== 'object' || typeof block.content !== 'string') return false;
    let content = block.content.replace(/\r\n?/g, '\n').replace(/\n+$/, '');
    // Logseq's `remove-property` drops the first `id::` line wherever it is.
    if (!keepUUID) content = content.split('\n').filter((line, at, lines) => at !== lines.findIndex((l) => /^\s*id::/i.test(l))).join('\n');
    const properties = block.properties && typeof block.properties === 'object' ? block.properties : {};
    for (const [key, value] of Object.entries(properties)) {
      const name = propertyKey(String(key).toLowerCase().replaceAll(' ', '-'));
      if (!name || value == null || (name === 'id' && !keepUUID)) continue;
      const text = Array.isArray(value) ? [...new Set(value.map(String))].map(reference).join(', ') : String(value);
      if (/[\r\n]/.test(text)) return false;
      content = writeProperty(content, name, text);
    }
    // Logseq refuses an id that is not a UUID.
    const id = keepUUID ? readProperty(content, 'id') : null;
    if (id !== null && !UUID_FORM.test(id)) return false;
    out.push({ depth, content });
    const children = Array.isArray(block.children) ? block.children : [];
    return children.every((child) => walk(child, depth + 1));
  };
  const top = Array.isArray(batch) ? batch : [batch];
  return top.length && top.every((block) => walk(block, 0)) ? out : null;
};

// Whether the browser runs on macOS, where Logseq's `mod` is Command.
const onMac = () => typeof navigator !== 'undefined' && /mac/i.test(navigator.userAgentData?.platform ?? navigator.platform ?? '');
// A key as Logseq writes it, such as `mod+shift+e`, in the one form live.js reads from key
// events: modifiers in the order mod, ctrl, meta, alt, shift, then the key in lower case, where
// `mod` is Command on macOS and Control elsewhere. A sequence such as `g n` keeps its space.
export const keyForm = (text, mac = onMac()) => {
  if (typeof text !== 'string' || !text.trim()) return null;
  return text.trim().toLowerCase().split(/\s+/).map((combo) => {
    // A last `+`, as in `mod++`, is the key itself.
    const parts = combo.split(/\+(?!$)/).filter(Boolean);
    const key = parts.pop();
    const has = new Set(parts.map((part) => ({ command: 'meta', cmd: 'meta', option: 'alt', opt: 'alt', control: 'ctrl' })[part] ?? part)
      .map((part) => (part === 'meta' && mac) || (part === 'ctrl' && !mac) ? 'mod' : part));
    return [...['mod', 'ctrl', 'meta', 'alt', 'shift'].filter((part) => has.has(part)), { arrowup: 'up', arrowdown: 'down', arrowleft: 'left', arrowright: 'right', esc: 'escape', return: 'enter' }[key] ?? key].join('+');
  }).join(' ');
};
// Text in snake case as the `snake-case` package that Logseq's `safeSnakeCase` uses writes it:
// split at each lower-to-upper case change and at each run of other characters, lower-cased,
// and joined with `_`, so `mod+shift+w` becomes `mod_shift_w`.
export const snakeCase = (text) => String(text)
  .replace(/([a-z0-9])([A-Z])/g, '$1\0$2').replace(/([A-Z])([A-Z][a-z])/g, '$1\0$2')
  .replace(/[^A-Za-z0-9]+/g, '\0').split('\0').filter(Boolean).map((part) => part.toLowerCase()).join('_');
// The keys that move the caret or delete text in the block editor with any modifier.
const EDITING_KEYS = new Set(['up', 'down', 'left', 'right', 'home', 'end', 'pageup', 'pagedown', 'backspace', 'delete']);
// Why a plugin can't have `key`, or null when it can. The editor types a key without Mod or
// Ctrl, Option and AltGr included, and the site reads `t` and `g` as the start of its own
// sequences; `own` holds the live view's and the browser's keys, and `taken` the keys
// earlier palette commands have.
export const keyRefusal = (key, own, taken) => {
  if (key.includes(' ')) return 'a key sequence';
  if (!/^(mod|ctrl)\+/.test(key)) return 'a key without Mod or Ctrl';
  if (EDITING_KEYS.has(key.split('+').pop())) return 'a key that moves the caret or deletes text';
  if (own.has(key)) return 'a key the live view or the browser uses';
  if (taken.has(key)) return 'a key an earlier command has';
  return null;
};

// A plugin's settings, as Logseq 0.10.15 keeps them. `mergeSettings` merges as Logseq's
// deepMerge does: a plain object merges key by key, and an array or any other value replaces
// what was there. It changes neither argument.
const plain = (value) => value !== null && typeof value === 'object' && !Array.isArray(value);
export const mergeSettings = (target, source) => {
  const merged = { ...target };
  for (const [key, value] of Object.entries(source)) {
    merged[key] = plain(value) && plain(merged[key]) ? mergeSettings(merged[key], value) : value;
  }
  return merged;
};
// The settings a plugin reads: each schema item's `default` under its `key` where the file
// lacks the key, as Logseq's mergeSettingsWithSchema does.
export const withDefaults = (schema, settings) => {
  const defaults = {};
  for (const item of Array.isArray(schema) ? schema : []) {
    if (plain(item) && typeof item.key === 'string' && 'default' in item) defaults[item.key] = item.default;
  }
  return Object.assign(defaults, settings);
};
// A settings file's text as an object, or null when it holds no JSON object. A missing file
// reads as {}, as Logseq creates it.
export const parseSettings = (text) => {
  if (text == null) return {};
  try {
    const value = JSON.parse(text);
    return plain(value) ? value : null;
  } catch {
    return null;
  }
};

// A settings item's `description` as HTML, as Logseq 0.10.15's `markdown-to-html` makes it with
// `marked`, for the Markdown descriptions use: paragraphs, ATX headings, lists, quotes, fenced
// and indented code, rules and inline HTML; and inline code, bold, italics, strikethrough,
// links, images, autolinks and hard line breaks. Other Markdown shows as its text. The result
// still holds the description's own HTML: draw it only through `cleanHtml`.
// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/plugin.cljs#L42-L48
const escapeHtml = (text) => text.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
const escapeAttr = (text) => escapeHtml(text).replaceAll("'", '&#39;');
const fence = /^ {0,3}(`{3,}|~{3,})\s*([^\s`]*)/;
const heading = /^ {0,3}(#{1,6})(?:[ \t]+(.*?))?(?:[ \t]+#+)?[ \t]*$/;
const rule = /^ {0,3}([-*_])(?:[ \t]*\1){2,}[ \t]*$/;
const quote = /^ {0,3}> ?/;
const item = /^( {0,3})([-*+]|\d{1,9}[.)])([ \t]+|$)/;
const htmlBlock = /^ {0,3}<\/?(?:address|article|aside|blockquote|details|div|dl|figure|h[1-6]|hr|ol|p|pre|section|summary|table|ul)(?:[\s/>]|$)/i;
const blank = (line) => !line.trim();
const opensBlock = (line) => fence.test(line) || heading.test(line) || rule.test(line) || quote.test(line) || item.test(line) || htmlBlock.test(line);

const inline = (src) => {
  let out = '';
  let i = 0;
  while (i < src.length) {
    const rest = src.slice(i);
    let m;
    if ((m = /^\\([!-/:-@[-`{-~])/.exec(rest))) out += escapeHtml(m[1]);
    else if ((m = /^(?: {2,}|\\)\n/.exec(rest))) out += '<br>\n';
    else if ((m = /^(`+)(?!`)([\s\S]*?[^`])\1(?!`)/.exec(rest))) {
      const code = m[2].replace(/\n/g, ' ');
      out += `<code>${escapeHtml(/^ .* $/.test(code) && code.trim() ? code.slice(1, -1) : code)}</code>`;
    } else if ((m = /^<((?:https?|mailto):[^\s<>]*)>/i.exec(rest))) out += `<a href="${escapeAttr(m[1])}">${escapeHtml(m[1])}</a>`;
    else if ((m = /^<([\w.+-]+@[\w-]+(?:\.[\w-]+)+)>/.exec(rest))) out += `<a href="mailto:${escapeAttr(m[1])}">${escapeHtml(m[1])}</a>`;
    else if ((m = /^(?:<!--[\s\S]*?-->|<\/?[A-Za-z][\w-]*(?:\s+[^\s"'<>/=]+(?:\s*=\s*(?:"[^"]*"|'[^']*'|[^\s"'=<>`]+))?)*\s*\/?>)/.exec(rest))) out += m[0];
    else if ((m = /^(!?)\[((?:[^[\]\\]|\\.|\[[^[\]]*\])*)\]\(\s*(?:<([^<>\n]*)>|([^\s()]*(?:\([^\s()]*\)[^\s()]*)*))(?:\s+(?:"([^"]*)"|'([^']*)'))?\s*\)/.exec(rest))) {
      const [, bang, text, angled, bare, t1, t2] = m;
      const href = escapeAttr((angled ?? bare ?? '').replace(/\\([!-/:-@[-`{-~])/g, '$1'));
      const title = t1 ?? t2;
      const titled = title != null ? ` title="${escapeAttr(title)}"` : '';
      out += bang ? `<img src="${href}" alt="${escapeAttr(text)}"${titled}>` : `<a href="${href}"${titled}>${inline(text)}</a>`;
    } else if ((m = /^(\*\*|__)(?=\S)([\s\S]*?\S)\1(?![*_])/.exec(rest)) && (m[1] === '**' || !/\w/.test(src[i + m[0].length] ?? ''))) out += `<strong>${inline(m[2])}</strong>`;
    else if ((m = /^(\*|_)(?=[^\s*_])([\s\S]*?[^\s\\])\1(?!\1)/.exec(rest)) && (m[1] === '*' || (!/\w/.test(src[i - 1] ?? '') && !/\w/.test(src[i + m[0].length] ?? '')))) out += `<em>${inline(m[2])}</em>`;
    else if ((m = /^~~(?=\S)([\s\S]*?\S)~~/.exec(rest))) out += `<del>${inline(m[1])}</del>`;
    else if (!/\w/.test(src[i - 1] ?? '') && (m = /^(?:https?:\/\/|www\.)[^\s<]*[^\s<.,:;"')\]!?*_~]/i.exec(rest))) {
      out += `<a href="${escapeAttr(/^www\./i.test(m[0]) ? 'http://' + m[0] : m[0])}">${escapeHtml(m[0])}</a>`;
    } else {
      m = /^[\s\S][^\\`<![*_~hHwW\n ]*/.exec(rest);
      out += escapeHtml(m[0]);
    }
    i += m[0].length;
  }
  return out;
};

const blocks = (lines) => {
  let out = '';
  let i = 0;
  while (i < lines.length) {
    const line = lines[i];
    let m;
    if (blank(line)) { i++; continue; }
    if ((m = fence.exec(line))) {
      const close = new RegExp(`^ {0,3}${m[1][0]}{${m[1].length},}\\s*$`);
      const body = [];
      for (i++; i < lines.length && !close.test(lines[i]); i++) body.push(lines[i]);
      i++;
      const language = m[2] ? ` class="language-${escapeAttr(m[2])}"` : '';
      out += `<pre><code${language}>${escapeHtml(body.join('\n'))}${body.length ? '\n' : ''}</code></pre>\n`;
    } else if ((m = heading.exec(line))) {
      out += `<h${m[1].length}>${inline(m[2] ?? '')}</h${m[1].length}>\n`;
      i++;
    } else if (rule.test(line)) {
      out += '<hr>\n';
      i++;
    } else if (/^(?: {4}|\t)/.test(line)) {
      const body = [];
      while (i < lines.length && (/^(?: {4}|\t)/.test(lines[i]) || (blank(lines[i]) && lines.slice(i).some((l) => !blank(l)) && /^(?: {4}|\t)/.test(lines.slice(i).find((l) => !blank(l)))))) body.push(lines[i++].replace(/^(?: {4}|\t)/, ''));
      out += `<pre><code>${escapeHtml(body.join('\n'))}\n</code></pre>\n`;
    } else if (quote.test(line)) {
      const body = [];
      while (i < lines.length && !blank(lines[i]) && (quote.test(lines[i]) || !opensBlock(lines[i]))) body.push(lines[i++].replace(quote, ''));
      out += `<blockquote>\n${blocks(body)}</blockquote>\n`;
    } else if ((m = item.exec(line))) {
      const ordered = /\d/.test(m[2]);
      const marker = m[2].slice(-1);
      const start = ordered && parseInt(m[2], 10) !== 1 ? ` start="${parseInt(m[2], 10)}"` : '';
      const items = [];
      let loose = false;
      let gap = false;
      while (i < lines.length) {
        const im = item.exec(lines[i]);
        if (!im || /\d/.test(im[2]) !== ordered || im[2].slice(-1) !== marker) break;
        if (gap) loose = true;
        const indent = im[0].length;
        const body = [lines[i].slice(indent)];
        gap = false;
        for (i++; i < lines.length; i++) {
          const next = lines[i];
          if (blank(next)) { body.push(''); gap = true; continue; }
          const lead = next.match(/^ */)[0].length;
          if (lead >= indent) { if (gap) loose = true; body.push(next.slice(indent)); gap = false; continue; }
          if (!gap && !opensBlock(next)) { body.push(next.trim()); continue; }
          break;
        }
        while (body.length && blank(body[body.length - 1])) body.pop();
        items.push(body);
      }
      const tag = ordered ? 'ol' : 'ul';
      const drawn = items.map((body) => {
        const html = blocks(body);
        return loose ? `<li>\n${html}</li>\n` : `<li>${html.replace(/^<p>([\s\S]*?)<\/p>\n/, '$1').replace(/\n<p>([\s\S]*?)<\/p>\n/g, '\n$1')}</li>\n`;
      });
      out += `<${tag}${start}>\n${drawn.join('')}</${tag}>\n`;
    } else if (htmlBlock.test(line)) {
      const body = [];
      while (i < lines.length && !blank(lines[i])) body.push(lines[i++]);
      out += body.join('\n') + '\n';
    } else {
      const body = [line.trim()];
      for (i++; i < lines.length && !blank(lines[i]) && !opensBlock(lines[i]); i++) body.push(lines[i].replace(/^\s+/, ''));
      out += `<p>${inline(body.join('\n').replace(/\s+$/, ''))}</p>\n`;
    }
  }
  return out;
};

export const markdownHtml = (markdown) => (typeof markdown === 'string' ? blocks(markdown.replace(/\r\n?/g, '\n').split('\n')) : '');

// The elements and attributes a description's HTML may keep, as DOMPurify's defaults keep them in
// Logseq's panel, less what could run code, change the page or leave the view. An element not on
// the list gives way to its content, except the ones whose content is code or markup, which go
// with their content. An address must be http, https, mailto or relative.
// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/plugins_settings.cljs#L9-L19
const keptElements = new Set(['a', 'abbr', 'b', 'blockquote', 'br', 'code', 'dd', 'del', 'details', 'div', 'dl', 'dt', 'em', 'h1', 'h2', 'h3', 'h4', 'h5', 'h6', 'hr', 'i', 'img', 'ins', 'kbd', 'li', 'mark', 'ol', 'p', 'pre', 's', 'samp', 'small', 'span', 'strong', 'sub', 'summary', 'sup', 'table', 'tbody', 'td', 'tfoot', 'th', 'thead', 'tr', 'u', 'ul']);
const droppedElements = new Set(['script', 'style', 'template', 'iframe', 'frame', 'frameset', 'object', 'embed', 'noscript', 'noembed', 'noframes', 'svg', 'math', 'textarea', 'select', 'title', 'xmp', 'head']);
const keptAttributes = { a: ['href', 'title'], img: ['src', 'alt', 'title', 'width', 'height'], abbr: ['title'], ol: ['start'], td: ['colspan', 'rowspan'], th: ['colspan', 'rowspan'] };
export const safeAddress = (address) => {
  const bare = String(address).replace(/[\u0000-\u0020\u007f-\u009f]/g, '');
  const scheme = /^([a-z][a-z0-9+.-]*):/i.exec(bare);
  return !scheme || ['http', 'https', 'mailto'].includes(scheme[1].toLowerCase());
};
// `html` as a fragment of `doc` that holds only the kept elements and attributes. Links open in a
// new tab, since following one in the view's own tab would leave the page.
export const cleanHtml = (html, doc = document) => {
  const parsed = new DOMParser().parseFromString(`<!DOCTYPE html><body>${html}`, 'text/html');
  const copy = (from, to) => {
    for (const node of from.childNodes) {
      if (node.nodeType === 3) { to.append(doc.createTextNode(node.data)); continue; }
      if (node.nodeType !== 1) continue;
      const tag = node.localName;
      if (droppedElements.has(tag)) continue;
      if (!keptElements.has(tag)) { copy(node, to); continue; }
      const element = doc.createElement(tag);
      for (const name of keptAttributes[tag] ?? []) {
        const value = node.getAttribute(name);
        if (value == null || ((name === 'href' || name === 'src') && !safeAddress(value))) continue;
        element.setAttribute(name, value);
      }
      if ((tag === 'code' || tag === 'pre') && /^language-[\w+#.-]+$/.test(node.getAttribute('class') ?? '')) element.className = node.getAttribute('class');
      if (tag === 'a' && element.hasAttribute('href')) { element.target = '_blank'; element.rel = 'noopener noreferrer'; }
      copy(node, element);
      to.append(element);
    }
  };
  const fragment = doc.createDocumentFragment();
  copy(parsed.body, fragment);
  return fragment;
};

export default (host) => {
  const view = window.logseqGardenerLive;
  // The signal of each block a change event named, by the block's element.
  const signals = new Map();
  const end = (element) => {
    signals.get(element)?.abort();
    signals.delete(element);
  };
  const signalFor = (element) => {
    const controller = new AbortController();
    signals.set(element, controller);
    return controller.signal;
  };
  // A {{renderer}} slot's signal: its block's, which ends when the block changes again or goes,
  // or for a slot outside every block, one that ends when the whole <main> is replaced.
  let outside = new AbortController();
  const slotSignal = (slot) => {
    const item = slot.closest('li[data-lsg-line]');
    if (!item) return outside.signal;
    return signals.get(item)?.signal ?? signalFor(item);
  };
  // The `/` commands plugins added to the block editor's menu, in the order they were added.
  const commands = [];
  // The commands plugins added to the command palette, in the order they were added.
  const paletteCommands = [];
  // The items plugins added to the block menu, in the order they were added.
  const menuItems = [];
  // The items plugins added to the page items in More, in the order they were added.
  const pageMenuItems = [];
  addEventListener('pagehide', (event) => {
    if (event.persisted) return;
    for (const controller of signals.values()) controller.abort();
    signals.clear();
    outside.abort();
    commands.length = 0;
    paletteCommands.length = 0;
    menuItems.length = 0;
    pageMenuItems.length = 0;
  });
  // A plugin that listens for adoption and not for changes needs a new <main> after a change.
  const adoptsOnly = (state) => state.listeners.size > 0 && state.changes.size === 0;

  window.logseqGardenerLiveHost = {
    whole: () => host.active.some(adoptsOnly),
    // The labels of the plugins' `/` commands, which the block editor's menu asks about.
    commands: () => commands.map((command) => command.label),
    // Run the `/` command at `index`, if it still has `label`, with the name of the block that
    // holds `element`, once the page shows the block's saved text.
    runCommand(index, label, element) {
      const command = commands[index];
      if (command?.label !== label) return;
      const block = host.block(element);
      if (!block) return console.warn(`lsg plugin ${command.state.plugin.id}: no block to run "${label}" on`);
      host.call(command.state, command.run, freeze({ block }));
    },
    // The plugins' palette commands, for live.js's palette and keys. `run` takes the block
    // editor's saved block as `element`, or the selected blocks as `elements`.
    palette: () => paletteCommands.map(({ id, label, keys, mode, listed, run }) => freeze({ id, label, keys, mode, listed, run })),
    // The ids of the plugins with a settings schema, for the palette's Settings commands.
    settingsPlugins: () => [...records.values()].filter((record) => record.schema.length).map((record) => record.id),
    // A plugin's settings for live.js's settings form: its schema, the settings it reads now,
    // a save of one key, as Logseq's form sets one key, and a listener for later changes.
    settingsForm(id) {
      const record = records.get(id);
      if (!record) return null;
      return freeze({
        id,
        schema: deepCopy(record.schema),
        // An item's `description`, drawn as Logseq's panel draws it: Markdown, cleaned.
        describe: (description) => cleanHtml(markdownHtml(String(description ?? ''))),
        settings: () => record.view,
        save: (key, value) => updateSettings(id, { [key]: value }),
        listen: (listener) => onSettingsChanged(id, listener),
      });
    },
    // The labels of the plugins' block menu items, which live.js reads when the menu opens.
    menuItems: () => menuItems.map((item) => item.label),
    // Run the block menu item at `index`, if it still has `label`, with the name of the block
    // that holds `element`.
    runMenuItem(index, label, element) {
      const item = menuItems[index];
      if (item?.label !== label) return;
      const block = host.block(element);
      if (!block) return console.warn(`lsg plugin ${item.state.plugin.id}: no block to run "${label}" on`);
      host.call(item.state, item.run, freeze({ block }));
    },
    // The labels of the plugins' page menu items, which live.js reads when More opens.
    pageMenuItems: () => pageMenuItems.map((item) => item.label),
    // Run the page menu item at `index`, if it still has `label`, with `page`, the shown
    // page's name in lower case, as Logseq's page menu passes it.
    runPageMenuItem(index, label, page) {
      const item = pageMenuItems[index];
      if (item?.label !== label || typeof page !== 'string' || !page) return;
      host.call(item.state, item.run, freeze({ page }));
    },
    // The page metadata a change altered, which plugins read from their next adoption on.
    page: (meta) => host.page(meta),
    changed({ old, version, all, replaced, changes }) {
      // A whole redraw drops the buttons beside the title, which go back by the new title.
      if (uiItems.length) drawUIItems();
      if (all) {
        for (const controller of signals.values()) controller.abort();
        signals.clear();
        outside.abort();
        outside = new AbortController();
      }
      if (replaced) {
        host.redraw();
        // The slots are filled below, once, from the change.
        for (const state of host.active) if (adoptsOnly(state)) host.adopt(state, false);
      }
      const blocks = [];
      for (const { change, from, to } of changes) {
        if (from) end(from);
        let block = host.block(to ?? from);
        if (!block) continue;
        if (!to) block = freeze({ ...block, version: block.line ? old : null });
        blocks.push(freeze({ block, change, element: to, signal: to ? signalFor(to) : AbortSignal.abort() }));
      }
      // Fill the {{renderer}} slots of each changed or added block, or every slot when the
      // whole <main> was replaced, before change listeners run. A slot in a child block
      // belongs to the child, which the change names itself.
      const slots = all ? [...host.main()?.querySelectorAll('span.lsg-renderer') ?? []]
        : changes.filter(({ to }) => to).flatMap(({ to }) => [...to.querySelectorAll('span.lsg-renderer')].filter((slot) => slot.closest('li[data-lsg-line]') === to));
      if (slots.length) host.fill(slots);
      const event = freeze({ page: host.current(), main: host.main(), version, blocks: freeze(blocks) });
      for (const state of host.active) for (const listener of state.changes) host.call(state, listener, event);
    },
  };

  // A name's current line and version: a `uuid` follows the block to its line in the page
  // the browser shows. The live view's server follows a name without one from its own
  // version through the page's later changes, until a change touches the block.
  const resolve = (block) => {
    let { uuid = null, line = null, version = null } = block ?? {};
    if (uuid) {
      const item = document.querySelector(`li[data-lsg-line] > [id="block-${CSS.escape(uuid)}"]`)?.parentElement;
      line = item?.dataset.lsgLine ? Number(item.dataset.lsgLine) : null;
      version = view.version;
    }
    return { uuid, line, version };
  };
  // Read a block's own text from the Neovim buffer, unsaved changes included: the text `edit`
  // replaces. The name that comes back has no `uuid` and names the version read, so an edit
  // with it after anyone changed the block settles as stale instead of overwriting their
  // typing.
  const text = async (block) => {
    const { line, version } = resolve(block);
    const missing = (reason) => freeze({ found: false, reason });
    if (!line || version == null) return missing('stale');
    const query = new URLSearchParams({ source: view.source, line: String(line), version: String(version), follow: '1' });
    const answer = await fetch('/_lsg/live/block?' + query, { cache: 'no-store', headers: { 'X-Lsg-Live-Token': view.token } })
      .then((response) => (response.ok || response.status === 409 ? response.json() : { result: 'refused' }))
      .catch(() => ({ result: 'refused' }));
    if (typeof answer.text !== 'string') return missing(answer.result === 'refused' ? 'refused' : 'stale');
    return freeze({ found: true, content: answer.text, block: freeze({ uuid: null, line: answer.line, version: answer.version }) });
  };

  const settle = (result) => freeze({ landed: false, reason: result === 'refused' || result === 'timeout' ? result : 'stale' });
  // Send an edit of the named block to the live view's server, which follows the name to the
  // page's latest version, asks Neovim and answers once Neovim's next change shows whether it
  // landed, or after its time limit. The server knows the latest version, which can be newer
  // than the one the browser shows, such as after a landed edit whose page update hasn't
  // arrived.
  const send = async (block, fields, follow = true) => {
    const { uuid, line, version } = resolve(block);
    if (!line || version == null) return { uuid, result: 'stale' };
    const answer = await fetch('/_lsg/live/edit', {
      method: 'POST',
      cache: 'no-store',
      headers: { 'X-Lsg-Live-Token': view.token, 'Content-Type': 'application/json' },
      body: JSON.stringify({ source: view.source, line, version, follow, ...fields }),
    }).then((response) => response.json()).catch(() => ({ result: 'refused' }));
    return { uuid, ...answer };
  };
  // Replace a block's own text.
  const edit = async ({ block, content } = {}) => {
    if (typeof content !== 'string') return settle('stale');
    const answer = await send(block, { content });
    if (answer.result !== 'landed') return settle(answer.result);
    return freeze({ landed: true, block: freeze({ uuid: answer.uuid, line: answer.line, version: answer.version }) });
  };
  // Add a block holding `content` where Logseq's insertBlock puts it: the last child, the
  // first child with `before`, the next sibling with `sibling`, and the previous one with both.
  const insert = async ({ block, content, sibling = false, before = false } = {}) => {
    if (typeof content !== 'string') return settle('stale');
    const answer = await send(block, { content, action: 'insert', sibling: Boolean(sibling), before: Boolean(before) });
    if (answer.result !== 'landed') return settle(answer.result);
    const uuid = /^id:: *(\S+) *$/m.exec(content)?.[1] ?? null;
    return freeze({ landed: true, block: freeze({ uuid, line: answer.line, version: answer.version }) });
  };
  // Remove a block with its children, as Logseq's removeBlock does. A name from an older
  // version settles as stale: following it would keep only the block's own lines from being
  // changed since, and the removal also takes children someone may have typed.
  const remove = async ({ block } = {}) => {
    const answer = await send(block, { content: '', action: 'remove' }, false);
    return answer.result === 'landed' ? freeze({ landed: true }) : settle(answer.result);
  };

  // Move a block with its children, as Logseq 0.10.15's moveBlock does: right before `target`
  // with `before`, first among its children with `children`, and otherwise just after it and
  // its children. The server sends the live view's `drop` edit, so the move is one edit and one
  // undo step, and it moves nothing when the target is the block or inside it. Both names
  // follow their blocks through later changes. A block the shown page doesn't hold, such as
  // one on another page, moves nothing and logs a warning under the plugin's id.
  const moveBlock = async (id, src, target, options) => {
    const from = resolve(nameOf(src));
    const to = resolve(nameOf(target));
    const { before, children } = options && typeof options === 'object' ? options : {};
    if ((from.uuid && !from.line) || (to.uuid && !to.line)) {
      console.warn(`lsg plugin ${id}: moveBlock moves only blocks on the page the live view shows`);
      return settle('refused');
    }
    if (!to.line || to.version == null) return settle('stale');
    const place = before ? 'top' : children ? 'nested' : 'sibling';
    const answer = await send(nameOf(src), { content: '', action: 'drop', target: to.line, target_version: to.version, to: place });
    if (answer.result !== 'landed') return settle(answer.result);
    return freeze({ landed: true, block: freeze({ uuid: answer.uuid, line: answer.line, version: answer.version }) });
  };

  // Add a tree of blocks in one edit, as Logseq 0.10.15's insertBatchBlock does. `sibling`
  // puts it after the block, and with `before` after the block before it; `sibling: false`
  // makes it the block's first children; with `sibling` left out, Logseq makes it the first
  // children of a block that has children and the next siblings of one that has none, and the
  // server decides which from the buffer. `before` alone changes nothing, as in Logseq.
  // https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L649-L665
  const insertBatch = async (block, batch, options) => {
    const { sibling = null, before = false, keepUUID = false } = options && typeof options === 'object' ? options : {};
    const tree = batchBlocks(batch, Boolean(keepUUID));
    if (!tree) return settle('refused');
    const to = sibling == null ? 'auto' : sibling ? (before ? 'after-left' : 'after') : 'first-children';
    const answer = await send(nameOf(block), { content: '', action: 'batch', to, tree, keep_ids: Boolean(keepUUID) });
    if (answer.result !== 'landed') return settle(answer.result);
    // Each line of a block's text is one line of the page, so the top-level blocks' lines
    // follow from the first one.
    const blocks = [];
    let line = answer.line;
    for (const { depth, content } of tree) {
      if (depth === 0) blocks.push(freeze({ uuid: keepUUID ? readProperty(content, 'id') : null, line, version: answer.version }));
      line += content.split('\n').length;
    }
    return freeze({ landed: true, blocks: freeze(blocks) });
  };

  // Fold or open a block, as Logseq 0.10.15's setBlockCollapsed does: `flag` is `true`,
  // `false`, `'toggle'` or `{ flag }` holding one of them, and any other truthy value folds.
  // The block is read with `text`, which follows its name to the page's latest version and
  // gives its `collapsed::` line for `'toggle'`, and the fold goes out as the request a click on
  // the arrow sends, under the name `text` returned, so `lsg lsp` writes the line and a change
  // since the read settles as stale. `lsg lsp` leaves a block without children open, as
  // Logseq's `collapse-block!` does.
  const setBlockCollapsed = async (block, opts) => {
    const flag = opts && typeof opts === 'object' ? opts.flag : opts;
    const read = await text(nameOf(block));
    if (!read.found) return settle(read.reason);
    const collapsed = flag === 'toggle' ? readProperty(read.content, 'collapsed') !== 'true' : Boolean(flag);
    const answer = await fetch('/_lsg/live/fold', {
      method: 'POST',
      cache: 'no-store',
      headers: { 'X-Lsg-Live-Token': view.token, 'Content-Type': 'application/json' },
      body: JSON.stringify({ source: view.source, line: read.block.line, version: read.block.version, collapsed }),
    }).then((response) => response.json()).catch(() => ({ result: 'refused' }));
    if (answer.result !== 'landed') return settle(answer.result);
    const uuid = nameOf(block)?.uuid ?? null;
    return freeze({ landed: true, block: freeze({ uuid, line: answer.line ?? read.block.line, version: answer.version }) });
  };

  // Read, set and remove one property of a block, as Logseq's getBlockProperty,
  // upsertBlockProperty and removeBlockProperty do. Each reads the block with `text`, and a
  // change writes the new text with `edit` under the name `text` returned, so it settles as
  // `edit` does and never overwrites a change made after the read.
  const nameOf = (block) => (typeof block === 'string' ? { uuid: block } : block);
  const getBlockProperty = async (block, key) => {
    const name = propertyKey(key);
    if (!name) return null;
    const read = await text(nameOf(block));
    return read.found ? readProperty(read.content, name) : null;
  };
  const changeProperty = async (block, key, value) => {
    const name = propertyKey(key);
    if (!name || (value != null && /[\r\n]/.test(String(value)))) return settle('refused');
    const read = await text(nameOf(block));
    if (!read.found) return settle(read.reason);
    const content = writeProperty(read.content, name, value);
    const uuid = nameOf(block)?.uuid ?? null;
    if (content === read.content) return freeze({ landed: true, block: freeze({ ...read.block, uuid }) });
    const result = await edit({ block: read.block, content });
    return result.landed ? freeze({ landed: true, block: freeze({ ...result.block, uuid }) }) : result;
  };
  const upsertBlockProperty = (block, key, value) => changeProperty(block, key, value);
  const removeBlockProperty = (block, key) => changeProperty(block, key, null);

  // Read another page of the garden, or its blocks as a tree, as Logseq's getPage and
  // getPageBlocksTree do. The server finds the page by its name in lower case, as Logseq does,
  // and reads each page's unsaved Neovim text. Each answer is frozen through, so a plugin can't
  // change what another plugin reads. A name that is not a string, a refusal or no answer
  // gives null.
  const deepFreeze = (value) => {
    if (value && typeof value === 'object') {
      for (const item of Object.values(value)) deepFreeze(item);
      freeze(value);
    }
    return value;
  };
  const askPage = async (name, blocks) => {
    if (typeof name !== 'string' || !name.trim()) return null;
    const query = `name=${encodeURIComponent(name)}&source=${encodeURIComponent(view.source)}${blocks ? '&blocks=1' : ''}`;
    const answer = await fetch('/_lsg/live/page?' + query, { cache: 'no-store', headers: { 'X-Lsg-Live-Token': view.token } })
      .then((response) => (response.ok ? response.json() : null))
      .catch(() => null);
    return deepFreeze((blocks ? answer?.blocks : answer?.page) ?? null);
  };
  const getPage = (name) => askPage(name, false);
  const getPageBlocksTree = (name) => askPage(name, true);

  // Read a block anywhere in the garden by its uuid, and the blocks beside it, as Logseq
  // 0.10.15's getBlock, getBlockProperties, getPreviousSiblingBlock and getNextSiblingBlock
  // do. `block` is a uuid as a string or a block name; a name without a uuid names its line
  // on the page the view shows. The server answers the block with its children and its page,
  // and the blocks before and after it. Without `includeChildren`, Logseq lists each child as
  // `["uuid", uuid]`, and the siblings come the same way. Each settles with null when no
  // block is found or the server gives no answer.
  // https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api/block.cljs#L11-L28
  const askBlock = async (block) => {
    const name = nameOf(block);
    if (!name || typeof name !== 'object') return null;
    const { uuid = null, line = null, version = null } = name;
    const query = typeof uuid === 'string' && uuid.trim()
      ? new URLSearchParams({ uuid: uuid.trim(), source: view.source })
      : Number.isInteger(line) && Number.isInteger(version)
        ? new URLSearchParams({ line: String(line), version: String(version), source: view.source })
        : null;
    if (!query) return null;
    return fetch('/_lsg/live/block-tree?' + query, { cache: 'no-store', headers: { 'X-Lsg-Live-Token': view.token } })
      .then((response) => (response.ok ? response.json() : null))
      .catch(() => null);
  };
  const shallow = (block) => (block ? { ...block, children: block.children.map((child) => ['uuid', child.uuid]) } : null);
  const getBlock = async (block, opts) => {
    const found = (await askBlock(block))?.block ?? null;
    return deepFreeze(opts?.includeChildren ? found : shallow(found));
  };
  const getBlockProperties = async (block) => deepFreeze((await askBlock(block))?.block?.properties ?? null);
  const getPreviousSiblingBlock = async (block) => deepFreeze(shallow((await askBlock(block))?.previous ?? null));
  const getNextSiblingBlock = async (block) => deepFreeze(shallow((await askBlock(block))?.next ?? null));

  // The garden's settings and its graph, as Logseq 0.10.15's getUserConfigs and getCurrentGraph
  // answer them. The server reads logseq/config.edn on each call, so a changed setting shows
  // in the next one; the browser adds the theme the view draws and its own language, since lsg
  // keeps neither setting. Each settles with null when the server gives no answer.
  const askConfigs = () => fetch('/_lsg/live/configs', { cache: 'no-store', headers: { 'X-Lsg-Live-Token': view.token } })
    .then((response) => (response.ok ? response.json() : null))
    .catch(() => null);
  const themeMode = () => {
    const drawn = window.logseqGardenerTheme?.appearance?.();
    if (drawn === 'dark' || drawn === 'light') return drawn;
    return window.matchMedia?.('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
  };
  const getUserConfigs = async () => {
    const answer = await askConfigs();
    if (!answer?.configs) return null;
    const language = typeof navigator === 'undefined' ? null : navigator.language ?? null;
    return deepFreeze({ preferredLanguage: language, preferredThemeMode: themeMode(), ...answer.configs });
  };
  const getCurrentGraph = async () => deepFreeze((await askConfigs())?.graph ?? null);

  // List the pages below a namespace, at every level, or as a tree, as Logseq 0.10.15's
  // getPagesFromNamespace and getPagesTreeFromNamespace do. The server lists the pages the
  // `{{namespace}}` hover in Neovim lists, each as getPage returns it, with `namespace`
  // naming the page above it. A name that is not a string, a refusal or no answer gives null.
  const askNamespace = async (name, tree) => {
    if (typeof name !== 'string') return null;
    const query = `name=${encodeURIComponent(name)}${tree ? '&tree=1' : ''}`;
    const answer = await fetch('/_lsg/live/namespace?' + query, { cache: 'no-store', headers: { 'X-Lsg-Live-Token': view.token } })
      .then((response) => (response.ok ? response.json() : null))
      .catch(() => null);
    return deepFreeze(answer?.pages ?? null);
  };
  const getPagesFromNamespace = (name) => askNamespace(name, false);
  const getPagesTreeFromNamespace = (name) => askNamespace(name, true);

  // Make a page, as Logseq 0.10.15's createPage does: the server answers with the page the
  // name finds, or writes the new page's file when `properties` give it one, and with
  // `redirect` opens it in Neovim and names its route, which the browser then goes to. The
  // promise settles with the page, in getPage's shape, or null.
  const createPage = async (name, properties, options) => {
    if (typeof name !== 'string' || !name.trim()) return null;
    // Logseq adds no empty block after the properties it writes, so createFirstBlock changes
    // nothing a file holds, and journal changes nothing either.
    const { redirect, format } = options && typeof options === 'object' ? options : {};
    const body = {
      name,
      properties: properties && typeof properties === 'object' && !Array.isArray(properties) ? properties : {},
      ...typeof redirect === 'boolean' && { redirect },
      ...format != null && { format: String(format) },
    };
    const answer = await fetch('/_lsg/live/create-page', {
      method: 'POST',
      cache: 'no-store',
      headers: { 'X-Lsg-Live-Token': view.token, 'Content-Type': 'application/json' },
      body: JSON.stringify(body),
    }).then((response) => (response.ok ? response.json() : null)).catch(() => null);
    // The plugin reads the answer before the browser leaves for the new page.
    if (answer?.route && answer.route !== location.pathname) setTimeout(() => view.go?.(answer.route), 0);
    return deepFreeze(answer?.page ?? null);
  };

  // Rename a page, as Logseq 0.10.15's renamePage runs `rename!` with no question: the server
  // finds the page as getPage does and sends the rename that `<leader>cr` plans to Neovim, which
  // renames the file, its namespace children and every link, or merges the page into one that
  // already has the name. The browser goes to the renamed page only when it is the page shown,
  // whose address the rename takes away. An empty name shows Logseq's error and changes
  // nothing; a rename the server refuses logs a warning under the plugin's id.
  const renamePage = async (id, oldName, newName) => {
    if (typeof oldName !== 'string' || !oldName.trim()) return settle('refused');
    if (typeof newName !== 'string' || !newName.trim()) {
      showMsg('Please use a valid name, empty name is not allowed!', 'error');
      return settle('refused');
    }
    const answer = await fetch('/_lsg/live/rename', {
      method: 'POST',
      cache: 'no-store',
      headers: { 'X-Lsg-Live-Token': view.token, 'Content-Type': 'application/json' },
      body: JSON.stringify({ source: view.source, page: oldName.trim(), name: newName.trim(), run: true }),
    }).then((response) => (response.ok ? response.json() : null)).catch(() => null);
    const result = answer?.result;
    if (result === 'landed' || result === 'same') {
      if (answer.route && answer.route !== location.pathname) setTimeout(() => view.go?.(answer.route), 0);
      return freeze({ landed: true });
    }
    if (result === 'timeout') return settle('timeout');
    console.warn(`lsg plugin ${id}: renamePage ${answer?.message ?? (result === 'closed' ? 'needs a Neovim connected to the live view' : 'got no answer')}`);
    return settle('refused');
  };

  // Go to a page, as Logseq 0.10.15's pushState and replaceState run `redirect-to-page!`: the
  // server finds the page as getPage does and names its address, and the browser goes there as
  // a click on a link to it goes. Logseq scrolls to the element an anchor names, such as
  // `ls-block-<uuid>`; the site marks a block with an id:: as `block-<uuid>`. The promise
  // settles with whether the browser goes, or stays on the page it shows.
  const askAddress = (query) => fetch('/_lsg/live/address?' + new URLSearchParams(query), { cache: 'no-store', headers: { 'X-Lsg-Live-Token': view.token } })
    .then((response) => (response.ok ? response.json() : null))
    .then((answer) => answer?.route ?? null)
    .catch(() => null);
  const openPage = async (id, name, options) => {
    const { anchor, replace } = options && typeof options === 'object' ? options : {};
    if (typeof name !== 'string' || !name.trim()) {
      console.warn(`lsg plugin ${id}: openPage needs a page name`);
      return false;
    }
    const route = await askAddress({ name });
    if (!route) {
      console.warn(`lsg plugin ${id}: openPage found no page the live view can show for "${name}"`);
      return false;
    }
    const fragment = typeof anchor === 'string' && anchor ? '#' + anchor.replace(/^ls-block-/, 'block-') : '';
    view.open?.(route, { replace: replace === true, hash: fragment });
    return true;
  };
  // Logseq's own arguments: a route, its parameters and its query. Only the page route goes.
  const routeTo = (id, replace, route, params, query) => {
    if (route !== 'page' || typeof params?.name !== 'string') {
      console.warn(`lsg plugin ${id}: ${replace ? 'replaceState' : 'pushState'} goes only to a page, as { name }, not to ${JSON.stringify(route)}`);
      return Promise.resolve(false);
    }
    return openPage(id, params.name, { anchor: query?.anchor, replace });
  };

  // Open a page or a block in the right sidebar, as Logseq's openInRightSidebar does, as a
  // Shift-click on a link to it opens it. Logseq names a page by its uuid, and lsg gives pages
  // none, so a page is named by its name. A uuid, or a block name with one, names the block
  // with that id:: on any page; a block name with only a line names a block of the page
  // shown, whose bullet gets the Shift-click, as the block menu's Open in sidebar does.
  const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
  const openInSidebar = async (id, target) => {
    const shell = window.logseqGardenerShell;
    const uuid = typeof target === 'string' ? (UUID.test(target.trim()) ? target.trim() : null) : target?.uuid ?? null;
    if (target && typeof target === 'object' && !uuid) {
      const { line, version } = target;
      const item = line && version === view.version ? document.querySelector(`li[data-lsg-line="${Number(line)}"]`) : null;
      const bullet = item?.querySelector(':scope > .bullet, :scope > details > summary > .bullet');
      if (!bullet) {
        console.warn(`lsg plugin ${id}: openInSidebar found no block on this page for the name it was given`);
        return false;
      }
      if (!shell?.sidebar || !window.matchMedia?.('(min-width: 640px)').matches) return false;
      bullet.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, shiftKey: true, view: window }));
      return true;
    }
    const name = uuid ?? target;
    if (typeof name !== 'string' || !name.trim()) {
      console.warn(`lsg plugin ${id}: openInSidebar needs a page name, a block's uuid or a block name`);
      return false;
    }
    const route = await askAddress(uuid ? { uuid } : { name });
    if (!route) {
      console.warn(`lsg plugin ${id}: openInSidebar found no ${uuid ? 'block' : 'page'} for "${name}"`);
      return false;
    }
    // The shell answers nothing on a window too narrow for the sidebar.
    const shown = shell?.sidebar?.(uuid ? { type: 'block', route, block: uuid.toLowerCase() } : { type: 'page', route });
    if (!shown) return false;
    await shown;
    return true;
  };

  // The page shown, the block being edited and the selected blocks, as Logseq's
  // getCurrentPage, getCurrentBlock and getSelectedBlocks answer. live.js tells which blocks
  // these are; each comes back as the name host.block gives. A zoomed view's current page is
  // the zoomed block, as Logseq routes a zoom to the block's uuid.
  const focus = () => view.focus?.() ?? { editing: null, zoomed: null, selected: [] };
  const currentPage = async () => {
    const { zoomed } = focus();
    if (zoomed) return host.block(zoomed);
    const id = host.current?.()?.id;
    return id ? getPage(id) : null;
  };
  const currentBlock = async () => {
    const { editing, selected } = focus();
    const item = editing ?? selected[0];
    return item ? host.block(item) : null;
  };
  const selectedBlocks = async () => {
    const blocks = focus().selected.map((item) => host.block(item)).filter(Boolean);
    return blocks.length ? freeze(blocks) : null;
  };

  // Type at the caret of the open block editor, and read the caret and the editor's unsaved
  // text, as Logseq's insertAtEditingCursor, getEditingCursorPosition and
  // getEditingBlockContent do. live.js holds the editor; with none open, the calls change
  // nothing and settle with false, null and null.
  const insertAtEditingCursor = async (text) => Boolean(view.editor?.insert(text));
  const getEditingCursorPosition = async () => {
    const caret = view.editor?.caret() ?? null;
    return caret && freeze({ ...caret, rect: freeze({ ...caret.rect }) });
  };
  const getEditingBlockContent = async () => view.editor?.text() ?? null;

  // Each plugin's settings file, by plugin id: its text's object, the tag the server gave
  // the text, the schema and the listeners. A plugin the server refused has no tag, keeps {}
  // and isn't watched.
  const records = new Map();
  const deepCopy = (value) => deepFreeze(structuredClone(value));
  const viewOf = (record) => deepCopy(withDefaults(record.schema, record.value ?? {}));
  const askSettings = (query, signal) => fetch('/_lsg/live/settings?' + query, { cache: 'no-store', signal, headers: { 'X-Lsg-Live-Token': view.token } })
    .then((response) => (response.ok ? response.json() : null));
  // Take a file's new text and tag, and call the listeners when the settings a plugin reads
  // changed.
  const apply = (record, text, tag) => {
    if (record.tag === tag) return;
    const before = record.view;
    Object.assign(record, { tag, value: parseSettings(text) });
    record.view = viewOf(record);
    if (JSON.stringify(before) === JSON.stringify(record.view)) return;
    for (const listener of [...record.listeners]) {
      try {
        listener(record.view, before);
      } catch (error) {
        console.warn(`lsg plugin ${record.id}:`, error);
      }
    }
  };
  // One waiting request for the plugins that listen for changes: the server answers when a
  // file's tag differs from the one sent, or after a while with none changed. A plugin that
  // doesn't listen holds no connection open.
  let watching = null;
  const watch = () => {
    watching?.abort();
    const controller = watching = new AbortController();
    const loop = async () => {
      while (!controller.signal.aborted) {
        const watched = [...records.values()].filter((record) => record.tag && record.listeners.size);
        if (!watched.length) return;
        const query = `ids=${watched.map((record) => record.id).join(',')}&tags=${watched.map((record) => encodeURIComponent(record.tag)).join(',')}`;
        const answer = await askSettings(query, controller.signal).catch(() => null);
        if (controller.signal.aborted) return;
        // A refused or failed request waits a moment, so a stopped server isn't asked in a loop.
        if (!answer) await new Promise((done) => setTimeout(done, 2000));
        for (const [id, file] of Object.entries(answer?.settings ?? {})) {
          const record = records.get(id);
          if (record) apply(record, file.text, file.tag);
        }
      }
    };
    loop();
  };
  addEventListener('pagehide', (event) => {
    if (!event.persisted) watching?.abort();
  });
  // Read a plugin's settings file before its setup runs, then watch it.
  const read = async (record) => {
    const answer = await askSettings(`ids=${encodeURIComponent(record.id)}`).catch(() => null);
    const file = answer?.settings?.[record.id];
    if (file) apply(record, file.text, file.tag);
    return Boolean(file);
  };
  const loadSettings = async (id) => {
    const record = { id, tag: null, value: {}, schema: [], listeners: new Set(), view: null };
    record.view = viewOf(record);
    records.set(id, record);
    await read(record);
  };
  const settings = (id) => records.get(id)?.view ?? freeze({});
  // Logseq writes the defaults the file lacks into the file, so a person sees every setting
  // there; the write settles in the background.
  const useSettingsSchema = (id, schema) => {
    const record = records.get(id);
    if (!record) return;
    record.schema = Array.isArray(schema) ? structuredClone(schema) : [];
    record.view = viewOf(record);
    const missing = Object.fromEntries(Object.entries(withDefaults(record.schema, {})).filter(([key]) => !(key in (record.value ?? {}))));
    if (record.tag && record.value && Object.keys(missing).length) updateSettings(id, missing);
  };
  // Merge `attrs` into the file's settings and write them as Logseq does. When another
  // change reached the file first, merge into that change and try again.
  const updateSettings = async (id, attrs) => {
    const record = records.get(id);
    if (!plain(attrs) || !record) return freeze({ saved: false, reason: 'refused' });
    // A first read that failed is tried again before the write.
    if (!record.tag && !(await read(record))) return freeze({ saved: false, reason: 'refused' });
    for (let tries = 0; tries < 3; tries++) {
      if (!record.value) return freeze({ saved: false, reason: 'unreadable' });
      const text = JSON.stringify(mergeSettings(record.value, attrs), null, 2);
      const sent = record.tag;
      const answer = await fetch('/_lsg/live/settings', {
        method: 'POST',
        cache: 'no-store',
        headers: { 'X-Lsg-Live-Token': view.token, 'Content-Type': 'application/json' },
        body: JSON.stringify({ id, tag: sent, text }),
      }).then((response) => (response.ok ? response.json() : null)).catch(() => null);
      if (answer?.result === 'saved') {
        // A newer change the waiting request already brought stays.
        if (record.tag === sent) apply(record, text, answer.tag);
        return freeze({ saved: true });
      }
      if (answer?.result !== 'changed') return freeze({ saved: false, reason: answer?.result === 'unreadable' ? 'unreadable' : 'refused' });
      apply(record, answer.text, answer.tag);
    }
    return freeze({ saved: false, reason: 'refused' });
  };
  const onSettingsChanged = (id, listener) => {
    const record = records.get(id);
    if (!record || typeof listener !== 'function') return () => {};
    const entry = (...values) => listener(...values);
    record.listeners.add(entry);
    if (record.tag && record.listeners.size === 1) watch();
    return () => record.listeners.delete(entry);
  };

  // Show and close a notice in the live view's stack, as Logseq's logseq.UI.showMsg and
  // closeMsg do. live.js draws the notices; showMsg answers with a promise of the key, as
  // Logseq's call across its plugin frame does.
  const showMsg = (content, status, options) => Promise.resolve(view.showMsg?.(content, status, options && typeof options === 'object' ? options : {}) ?? null);
  const closeMsg = (key) => void view.closeMsg?.(key);

  // Add a plugin's CSS to the page, as Logseq 0.10.15's provideStyle does: `style` is a CSS
  // string or `{ key, style }`, and a later call with the same key from the same plugin replaces
  // that style's text. Each style goes just before the garden's custom.css, after the styles
  // already provided, so the person's custom.css wins a tie, as when Logseq starts: it appends
  // custom.css after plugins load. The host removes the styles when it removes the plugin.
  const provideStyle = (state, style) => {
    const key = typeof style === 'object' && style?.key ? String(style.key) : null;
    const css = typeof style === 'object' && style ? style.style : style;
    if (typeof css !== 'string' || !css.trim()) return;
    if (!state.styles) {
      const styles = state.styles = new Map();
      state.commands.add(() => {
        for (const element of styles.values()) element.remove();
        styles.clear();
      });
    }
    const have = key && state.styles.get(key);
    if (have) {
      have.textContent = css;
      return;
    }
    const element = document.createElement('style');
    element.dataset.lsgPluginStyle = state.plugin.id;
    if (key) element.dataset.lsgStyleKey = key;
    element.textContent = css;
    const customPath = new URL('custom.css', document.baseURI).pathname;
    const custom = [...document.head.querySelectorAll('link[rel="stylesheet"]')].find((link) => link.href && new URL(link.href).pathname === customPath);
    if (custom) custom.before(element);
    else document.head.append(element);
    state.styles.set(key ?? Symbol('style'), element);
  };

  // A plugin's buttons, as Logseq 0.10.15's registerUIItem draws them: `toolbar` items in the
  // header just before More, `pagebar` items beside the page title, each type ordered by key.
  // Each item has Logseq's wrappers, an outer div with the id `injected-ui-item-<key>-<plugin>`
  // and an inner div with the id `<plugin>--<key>` that holds the template, so a plugin's CSS for
  // Logseq finds them. An element's `data-on-<type>` names the function of the plugin's model,
  // from provideModel, that the event calls.
  // https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/plugins.cljs#L1006-L1025
  // https://github.com/logseq/logseq/blob/0.10.15/libs/src/helpers.ts#L296-L470
  const uiItems = [];
  const UI_EVENTS = ['click', 'focus', 'focusin', 'focusout', 'blur', 'dblclick', 'keyup', 'keypress', 'keydown', 'change', 'input', 'contextmenu'];
  addEventListener('pagehide', (event) => {
    if (!event.persisted) uiItems.length = 0;
  });
  // The container of a type's items, made and put in its place when missing: before More, or
  // just before the title, outside it, so a right-click on a button opens no page menu. live.css
  // floats it right, so it shows at the title's right.
  const uiContainer = (type) => {
    const title = type === 'pagebar' ? document.querySelector('main > h1') : null;
    const anchor = type === 'toolbar' ? document.querySelector('.lsg-header > .lsg-more') : title;
    if (!anchor) return null;
    let box = document.querySelector(`.lsg-live-ui-items[data-type="${type}"]`);
    if (!box) {
      box = Object.assign(document.createElement('div'), { className: 'lsg-live-ui-items ui-items-container' });
      box.dataset.type = type;
    }
    if (type === 'toolbar' && box.nextElementSibling !== anchor) anchor.before(box);
    if (type === 'pagebar' && title.previousElementSibling !== box) title.before(box);
    return box;
  };
  // Draw every item in key order; an item drawn before keeps its element and its listeners.
  const drawUIItems = () => {
    for (const type of ['toolbar', 'pagebar']) {
      // Items with one key, from different plugins, follow their plugin ids, so plugins that
      // load in a different order draw the same header.
      const order = (a, b) => (a < b ? -1 : a > b ? 1 : 0);
      const items = uiItems.filter((item) => item.type === type).sort((a, b) => order(a.key, b.key) || order(a.state.plugin.id, b.state.plugin.id));
      const box = uiContainer(type);
      const wanted = items.map((item) => item.outer);
      // Drawing the same items again would take the focus from a button the person is on.
      if (!box) document.querySelector(`.lsg-live-ui-items[data-type="${type}"]`)?.remove();
      else if (box.children.length !== wanted.length || wanted.some((element, at) => box.children[at] !== element)) box.replaceChildren(...wanted);
    }
  };
  // Logseq cleans a template with DOMPurify. A plugin already runs in the page, so this keeps
  // out only what page text a plugin didn't escape could carry: scripts, `on…` attributes and
  // `javascript:` links.
  const cleanTemplate = (html) => {
    const template = document.createElement('template');
    template.innerHTML = html;
    for (const script of template.content.querySelectorAll('script')) script.remove();
    for (const element of template.content.querySelectorAll('*')) {
      for (const { name, value } of [...element.attributes]) {
        if (/^on/i.test(name) || (/^(href|src|action|formaction|xlink:href)$/i.test(name) && /^\s*javascript:/i.test(value))) element.removeAttribute(name);
      }
    }
    return template.content;
  };
  // Logseq's `transformableEvent`: what a model function hears of the element and the event.
  const uiEvent = (trigger, event) => {
    const value = { type: event.type };
    for (const key of ['value', 'id', 'className']) value[key] = trigger[key];
    value.dataset = { ...trigger.dataset };
    if ('rect' in trigger.dataset) value.rect = trigger.getBoundingClientRect().toJSON();
    return value;
  };
  const registerUIItem = (state, type, options) => {
    const id = state.plugin.id;
    const { key, template } = options && typeof options === 'object' ? options : {};
    if (!['toolbar', 'pagebar'].includes(type) || typeof key !== 'string' || !key || typeof template !== 'string') return () => {};
    const have = uiItems.find((item) => item.state === state && item.key === key);
    if (!template) {
      if (have) uiItems.splice(uiItems.indexOf(have), 1);
      drawUIItems();
      return () => {};
    }
    let item = have;
    if (!item) {
      const outer = document.createElement('div');
      outer.id = `injected-ui-item-${key}-${id}`;
      outer.title = key;
      outer.dataset.lsgUiItem = key;
      outer.dataset.lsgPlugin = id;
      const inner = document.createElement('div');
      inner.id = `${id}--${key}`;
      inner.dataset.injectedUi = inner.id;
      outer.append(inner);
      for (const kind of UI_EVENTS) {
        const attribute = `on${kind[0].toUpperCase()}${kind.slice(1)}`;
        inner.addEventListener(kind, (event) => {
          const trigger = event.target instanceof Element ? event.target.closest(`[data-on-${kind}]`) : null;
          if (!trigger || !inner.contains(trigger)) return;
          if (trigger.dataset.preventDefault?.toLowerCase() === 'true') event.preventDefault();
          const name = trigger.dataset[attribute];
          const run = state.model?.[name];
          if (typeof run !== 'function') return console.warn(`lsg plugin ${id}: its model has no function "${name}" for ${kind}`);
          host.call(state, (value) => Promise.resolve(run(value)).catch((error) => console.warn(`lsg plugin ${id}:`, error)), uiEvent(trigger, event));
        });
      }
      item = { state, key, outer, inner };
      uiItems.push(item);
      if (!state.uiItems) {
        state.uiItems = true;
        state.commands.add(() => {
          for (let at = uiItems.length - 1; at >= 0; at--) if (uiItems[at].state === state) uiItems.splice(at, 1);
          drawUIItems();
        });
      }
    }
    item.type = type;
    item.outer.className = `injected-ui-item-${type}`;
    item.inner.replaceChildren(cleanTemplate(template));
    drawUIItems();
    return () => {
      const at = uiItems.indexOf(item);
      if (at < 0) return;
      uiItems.splice(at, 1);
      drawUIItems();
    };
  };
  // Logseq's provideModel merges `model` into the plugin's model.
  const provideModel = (state, model) => {
    if (model && typeof model === 'object') Object.assign(state.model ??= {}, model);
  };

  // Give a plugin's host object the calls that need its id or state, before the host freezes
  // it. `useSettingsSchema`, `provideStyle` and `provideModel` return the host, as Logseq's
  // return `this`. Keep the properties in alphabetical order, one to a line.
  const extend = (target, id, state) => Object.defineProperties(target, {
    closeMsg: { enumerable: true, value: closeMsg },
    createPage: { enumerable: true, value: createPage },
    getBlock: { enumerable: true, value: getBlock },
    getBlockProperties: { enumerable: true, value: getBlockProperties },
    getCurrentGraph: { enumerable: true, value: getCurrentGraph },
    getEditingBlockContent: { enumerable: true, value: getEditingBlockContent },
    getEditingCursorPosition: { enumerable: true, value: getEditingCursorPosition },
    getNextSiblingBlock: { enumerable: true, value: getNextSiblingBlock },
    getPagesFromNamespace: { enumerable: true, value: getPagesFromNamespace },
    getPagesTreeFromNamespace: { enumerable: true, value: getPagesTreeFromNamespace },
    getPreviousSiblingBlock: { enumerable: true, value: getPreviousSiblingBlock },
    getUserConfigs: { enumerable: true, value: getUserConfigs },
    // Close the plugin's settings form, as Logseq's hideSettingsUI closes its settings panel.
    hideSettingsUI: { enumerable: true, value: () => void view.hideSettings?.(id) },
    insertAtEditingCursor: { enumerable: true, value: insertAtEditingCursor },
    insertBatch: { enumerable: true, value: insertBatch },
    moveBlock: { enumerable: true, value: (src, target, options) => moveBlock(id, src, target, options) },
    onSettingsChanged: { enumerable: true, value: (listener) => {
      const remove = onSettingsChanged(id, listener);
      state.commands.add(remove);
      return remove;
    } },
    openInSidebar: { enumerable: true, value: (target) => openInSidebar(id, target) },
    openPage: { enumerable: true, value: (name, options) => openPage(id, name, options) },
    provideModel: { enumerable: true, value: (model) => (provideModel(state, model), target) },
    provideStyle: { enumerable: true, value: (style) => (provideStyle(state, style), target) },
    pushState: { enumerable: true, value: (route, params, query) => routeTo(id, false, route, params, query) },
    registerUIItem: { enumerable: true, value: (type, options) => registerUIItem(state, type, options) },
    renamePage: { enumerable: true, value: (oldName, newName) => renamePage(id, oldName, newName) },
    replaceState: { enumerable: true, value: (route, params, query) => routeTo(id, true, route, params, query) },
    setBlockCollapsed: { enumerable: true, value: setBlockCollapsed },
    settings: { enumerable: true, get: () => settings(id) },
    showMsg: { enumerable: true, value: showMsg },
    // Open the plugin's settings form, as Logseq's showSettingsUI opens its settings panel.
    // live.js draws the form.
    showSettingsUI: { enumerable: true, value: () => void view.showSettings?.(id) },
    updateSettings: { enumerable: true, value: (attrs) => updateSettings(id, attrs) },
    useSettingsSchema: { enumerable: true, value: (schema) => (useSettingsSchema(id, schema), target) },
  });

  // Add `callback` under `label` to `list`, and return a function that removes it. A label that
  // is empty or not a string, or a callback that is not a function, adds nothing.
  const register = (list, state, label, callback) => {
    if (typeof label !== 'string' || !label || typeof callback !== 'function') return () => {};
    // A rejected promise from an async callback is logged as a thrown error is.
    const run = (value) => Promise.resolve(callback(value)).catch((error) => console.warn(`lsg plugin ${state.plugin.id}:`, error));
    const entry = { label, run, state };
    list.push(entry);
    return () => {
      const at = list.indexOf(entry);
      if (at >= 0) list.splice(at, 1);
    };
  };
  // Add a command to the block editor's `/` menu, as Logseq's registerSlashCommand does with a
  // callback. Logseq's other form, a list of editor steps, registers nothing.
  const command = (state, label, callback) => register(commands, state, label, callback);
  // Add an item to the block menu, as Logseq's registerBlockContextMenuItem does.
  const menuItem = (state, label, callback) => register(menuItems, state, label, callback);
  // Add an item to the page items in More, as Logseq's registerPageMenuItem does.
  const pageMenuItem = (state, label, callback) => register(pageMenuItems, state, label, callback);

  // Add a command to the command palette, as Logseq's registerCommandPalette does, with its
  // `keybinding` as its keys, less any key `keyRefusal` refuses.
  // `listed` false leaves the command out of the palette, as Logseq's `palette: false` does,
  // and registers nothing when no key is left, since the command could never run.
  const palette = (state, { key, label, keybinding } = {}, callback, listed = true) => {
    const id = state.plugin.id;
    if (typeof key !== 'string' || !key || typeof label !== 'string' || (listed && !label) || typeof callback !== 'function') return () => {};
    const warn = (...message) => console.warn(`lsg plugin ${id}:`, ...message);
    const mac = onMac();
    const asked = (mac && keybinding?.mac) || keybinding?.binding;
    const own = new Set(view.ownKeys ?? []);
    const taken = new Set(paletteCommands.flatMap((command) => command.keys));
    const keys = [];
    for (const text of [asked].flat().filter((text) => typeof text === 'string' && text.trim())) {
      const form = keyForm(text, mac);
      const refusal = keyRefusal(form, own, taken);
      if (refusal) warn(`"${label || key}" can't have ${refusal}, ${text}; ${listed ? 'registered without it' : 'left unbound'}`);
      else if (!keys.includes(form)) keys.push(form);
    }
    const mode = ['editing', 'non-editing'].includes(keybinding?.mode) ? keybinding.mode : 'global';
    if (!listed && !keys.length) return () => {};
    const entry = { id: `plugin.${id}/${key}`, label, keys, mode, listed };
    if (paletteCommands.some((command) => command.id === entry.id)) {
      warn(`a palette command with the key "${key}" exists; "${label || key}" not registered`);
      return () => {};
    }
    entry.run = ({ element = null, elements = [] } = {}) => {
      if (!paletteCommands.includes(entry)) return;
      const block = element ? host.block(element) : null;
      if (element && !block) return warn(`no block to run "${label}" on`);
      const blocks = freeze(elements.map((item) => host.block(item)).filter(Boolean));
      host.call(state, (value) => Promise.resolve(callback(value)).catch((error) => warn(error)), freeze({ key, label, block, blocks }));
    };
    paletteCommands.push(entry);
    return () => {
      const at = paletteCommands.indexOf(entry);
      if (at >= 0) paletteCommands.splice(at, 1);
    };
  };

  // Bind a key with no palette entry, as Logseq's registerCommandShortcut does: a string is a
  // `global` key, and the command's key is `opts.key` or `$shortcut$` plus the binding in snake case.
  const shortcut = (state, keybinding, callback, opts = {}) => {
    const binding = typeof keybinding === 'string' ? { mode: 'global', binding: keybinding } : keybinding;
    if (!binding?.binding || typeof callback !== 'function') return () => {};
    const key = typeof opts?.key === 'string' && opts.key ? opts.key : '$shortcut$' + snakeCase(String(binding.binding));
    const label = typeof opts?.label === 'string' ? opts.label : '';
    return palette(state, { key, label, keybinding: binding }, callback, false);
  };

  // Keep these in alphabetical order, one to a line.
  return {
    closeMsg,
    command,
    currentBlock,
    currentPage,
    edit,
    extend,
    getBlockProperty,
    getPage,
    getPageBlocksTree,
    getPagesFromNamespace,
    getPagesTreeFromNamespace,
    insert,
    loadSettings,
    menuItem,
    onSettingsChanged,
    pageMenuItem,
    palette,
    remove,
    removeBlockProperty,
    selectedBlocks,
    settings,
    shortcut,
    showMsg,
    // The signal of a {{renderer}} slot, for `host.onMacroRendererSlotted`.
    slotSignal,
    text,
    updateSettings,
    upsertBlockProperty,
    useSettingsSchema,
    // The page version that block names carry.
    version: () => view.version,
  };
};
