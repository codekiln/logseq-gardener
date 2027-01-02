/** The live view: redraw the page as Neovim changes it, edit a block's text, and check a task. */
(() => {
  // The site's fuzzy score, `fuzzyScore`, goes here when the server sends the script.
  // __LSG_FUZZY__
  const settingsElement = document.querySelector('script[data-lsg-live]');
  if (!settingsElement || window.logseqGardenerLive) return;
  const state = JSON.parse(settingsElement.textContent);
  // The plugin host's live module reads the token, source and version here.
  window.logseqGardenerLive = state;
  const main = () => document.querySelector('main');
  const outlineOf = root => root?.querySelector(':scope > ul.outline');
  const outline = () => outlineOf(main());
  // With site plugins, a copy of <main> that no page script or plugin has touched, kept up to
  // date with every update, so the host can give plugins written for API version 1 a new
  // <main> after each change. This script runs right after </main>, before anything else
  // changes it.
  let pristine = document.querySelector('script[data-lsg-page]') ? main()?.cloneNode(true) : null;
  const names = ['Properties', 'Outline', 'References', 'Theme', 'Queries', 'Sidebar'];
  // lsg's page scripts set up new elements as they set up a new page.
  const init = element => {
    for (const name of names) {
      try { window['logseqGardenerInit' + name]?.(element); } catch (error) { console.error(error); }
    }
  };
  // The blocks directly under a block, or under the outline: the items whose nearest item
  // above them is `parent`.
  const childItems = parent => {
    const top = parent.tagName === 'LI' ? parent : null;
    return [...parent.querySelectorAll('li')].filter(item => item.parentElement.closest('li') === top);
  };
  // The block at a path of child positions from the outline of `root`.
  const itemAt = (root, path) => {
    let node = outlineOf(root);
    for (const index of path) {
      node = node && childItems(node)[index];
    }
    return node ?? null;
  };
  const parse = html => {
    const template = document.createElement('template');
    template.innerHTML = html;
    return template.content;
  };

  // A notice above the page: why the newest text waits, or a lost connection.
  const notice = text => {
    let box = document.getElementById('lsg-live-notice');
    if (!text) { box?.remove(); return; }
    if (!box) {
      box = Object.assign(document.createElement('p'), { id: 'lsg-live-notice', className: 'lsg-live-notice' });
      box.setAttribute('role', 'status');
      main()?.prepend(box);
    }
    box.textContent = text;
  };

  // Logseq 0.10.15's notifications: a stack at the top right, each with an icon for its
  // status, its text, a close button, and Clear all above them when more than one shows.
  // `showMsg` closes a notice as `notification/show!` does: after `timeout` milliseconds,
  // never with `0`, and after 2 seconds with none unless the status is `error`. A `key` on
  // screen replaces that notice. Content is always text; Hiccup shows as written.
  // https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/sdk/ui.cljs#L17-L36
  // https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/ui.cljs#L246-L327
  const notices = new Map();
  let noticeCount = 0;
  let stack = null;
  const closeMsg = key => {
    const entry = typeof key === 'string' ? notices.get(key) : null;
    if (!entry) return;
    clearTimeout(entry.timer);
    entry.element.remove();
    notices.delete(key);
    drawClearAll();
  };
  const drawClearAll = () => {
    if (!stack) return;
    let clear = stack.querySelector(':scope > .lsg-live-notices-clear');
    if (notices.size < 2) { clear?.remove(); return; }
    if (clear) return;
    clear = Object.assign(document.createElement('button'), { type: 'button', className: 'lsg-live-notices-clear', textContent: 'Clear all' });
    clear.addEventListener('click', () => { for (const key of [...notices.keys()]) closeMsg(key); });
    stack.prepend(clear);
  };
  const showMsg = (content, status, { key, timeout } = {}) => {
    status = typeof status === 'string' && status ? status : 'success';
    key = typeof key === 'string' && key ? key : `lsg-msg-${++noticeCount}`;
    if (!stack?.isConnected) {
      stack = Object.assign(document.createElement('div'), { className: 'lsg-live-notices' });
      document.body.append(stack);
    }
    let entry = notices.get(key);
    if (!entry) {
      const element = Object.assign(document.createElement('div'), { className: 'lsg-live-toast' });
      const icon = Object.assign(document.createElement('span'), { className: 'lsg-live-toast-icon' });
      icon.setAttribute('aria-hidden', 'true');
      const text = Object.assign(document.createElement('p'), { className: 'lsg-live-toast-text' });
      const close = Object.assign(document.createElement('button'), { type: 'button', className: 'lsg-live-toast-close', textContent: '×' });
      close.setAttribute('aria-label', 'Close');
      close.addEventListener('click', () => closeMsg(key));
      element.append(icon, text, close);
      stack.append(element);
      entry = { element, icon, text, timer: null };
      notices.set(key, entry);
    }
    const kind = ['success', 'warning', 'error'].includes(status) ? status : 'info';
    entry.element.dataset.status = kind;
    entry.element.setAttribute('role', kind === 'error' ? 'alert' : 'status');
    entry.icon.textContent = { success: '✓', warning: '!', error: '×', info: 'i' }[kind];
    entry.text.textContent = String(content ?? '');
    clearTimeout(entry.timer);
    entry.timer = null;
    const time = typeof timeout === 'number' && timeout > 0 ? timeout : null;
    if (timeout !== 0 && (time || status !== 'error')) entry.timer = setTimeout(() => closeMsg(key), time ?? 2000);
    drawClearAll();
    return key;
  };
  // The plugin host's live module offers these to plugins as host.showMsg and host.closeMsg.
  Object.assign(state, { showMsg, closeMsg });

  // The anchor spans in the outline, in order, get their ids and their blocks' lines back.
  const placeAnchors = (root, anchors) => {
    const spans = outlineOf(root)?.querySelectorAll('span[data-lsg-source], span[id^="source-block-"]') ?? [];
    spans.forEach((span, index) => {
      const anchor = anchors[index];
      if (!anchor) return;
      // Only what changed is written, so the browser lays out only what moved.
      if (span.hasAttribute('data-lsg-source')) span.removeAttribute('data-lsg-source');
      const id = 'source-block-' + anchor[0];
      if (span.id !== id) span.id = id;
      const item = span.parentElement;
      if (item?.tagName !== 'LI') return;
      const line = anchor[1] == null ? undefined : String(anchor[1]);
      if (item.dataset.lsgLine === line) return;
      if (line === undefined) item.removeAttribute('data-lsg-line');
      else item.dataset.lsgLine = line;
    });
  };

  // The blocks of the page's own outline in an item: the item and the items under it that
  // carry a line. Embedded blocks carry none.
  const own = item => item ? [item, ...item.querySelectorAll('li[data-lsg-line]')] : [];

  // Apply an update's change to the <main> element `root`. `init` sets up new elements. Returns
  // the items removed and added, each pair for a replaced block, or `null` when the whole
  // <main> was replaced.
  const patch = (root, update, init) => {
    const pairs = [];
    if (update.main != null) {
      root.innerHTML = update.main;
      init?.(root);
      return null;
    }
    if (update.replace) {
      const item = itemAt(root, update.replace.path);
      if (item) {
        const fragment = parse(update.replace.html);
        const added = fragment.firstElementChild;
        item.replaceWith(fragment);
        if (added) init?.(added);
        pairs.push([item, added]);
      }
    }
    if (update.splice) {
      const { path, start, remove, insert } = update.splice;
      const parent = path.length ? itemAt(root, path) : outlineOf(root);
      if (parent) {
        const items = childItems(parent);
        const fragment = document.createDocumentFragment();
        const added = [];
        for (const html of insert) {
          const parsed = parse(html);
          added.push(...parsed.children);
          fragment.append(parsed);
        }
        const removed = items.slice(start, start + remove);
        const after = items[start + remove];
        if (removed.length) removed[0].before(fragment);
        else if (after) after.before(fragment);
        else items[start - 1]?.after(fragment);
        removed.forEach(item => item.remove());
        if (init) added.forEach(init);
        removed.forEach(item => pairs.push([item, null]));
        added.forEach(item => pairs.push([null, item]));
      }
    }
    return pairs;
  };

  // Each block that changed, as the plugin host reports it: a replaced block and the blocks
  // under it pair up in order as `changed`, and the rest are `removed` or `added`.
  const blockChanges = pairs => pairs.flatMap(([from, to]) => {
    const old = own(from), now = own(to), changes = [];
    for (let index = 0; index < Math.max(old.length, now.length); index++) {
      const before = old[index] ?? null, after = now[index] ?? null;
      changes.push({ change: before && after ? 'changed' : after ? 'added' : 'removed', from: before, to: after });
    }
    return changes;
  });

  // Open a collapsed block in the browser only; the page's `collapsed::` properties stay as
  // they are, and the fold keys still read such a block as closed, as the file has it.
  const openShown = item => {
    const details = item.querySelector(':scope > details');
    if ((details && !details.open) || item.classList.contains('folded')) item.dataset.lsgRevealed = 'true';
    if (details && !details.open) details.open = true;
    item.classList.remove('folded');
    item.querySelector(':scope > .lsg-arrow')?.setAttribute('aria-expanded', 'true');
  };

  // Mark the block under Neovim's cursor with Logseq's `block-highlight`, open the collapsed
  // blocks around it, and scroll its first line to the middle of the window when it is off
  // screen. The block is the one of the page's own outline that starts last at or before the
  // cursor's line: blocks come in source order, so it is the deepest block that holds the line.
  // A redraw that only rebuilds the same block marks it again without scrolling, so a person
  // who scrolled away to read stays where they are.
  let revealed = null;
  const markCursor = () => {
    if (state.cursor == null || document.querySelector('.lsg-live-editor')) return;
    let found = null;
    for (const item of outline()?.querySelectorAll('li[data-lsg-line]') ?? []) {
      if (Number(item.dataset.lsgLine) <= state.cursor) found = item;
    }
    for (const item of outline()?.querySelectorAll('li.block-highlight') ?? []) {
      if (item !== found) item.classList.remove('block-highlight');
    }
    if (!found || found.classList.contains('block-highlight')) return;
    found.classList.add('block-highlight');
    if (found.dataset.lsgLine === revealed) return;
    revealed = found.dataset.lsgLine;
    // Open the collapsed blocks around it, as the block Logseq edits always shows. Only the
    // browser changes; the page's `collapsed::` properties stay as they are.
    for (let item = found.parentElement?.closest('li'); item; item = item.parentElement?.closest('li')) openShown(item);
    const reveal = () => {
      if (!found.isConnected) return;
      const top = found.getBoundingClientRect().top;
      const height = window.innerHeight;
      if (top < 0 || top > height - 32) window.scrollBy(0, top - height / 2);
    };
    // A page that just opened hears the cursor while it loads, and the browser puts the scroll
    // back at the top when the load ends, so scroll after it.
    if (document.readyState === 'complete') reveal();
    else window.addEventListener('load', reveal, { once: true });
  };

  // Zoom into a block, as Logseq 0.10.15 shows a block's route: only the block and its
  // children, below a breadcrumb of the page and the block's parents. Unlike the site's zoom,
  // nothing moves: classes and CSS hide the rest, so patches, the editor and the selection
  // still find every block in the page's one outline. The view keeps its own `#live-zoom/`
  // address, which the site's outline script leaves alone, and takes over the `#zoom/` address
  // a bullet click sets before that script sees it.
  // A zoom names its block as the site does, by its `id::` or else by its path of positions,
  // and follows the block through each redraw; Logseq writes no `id::` when it zooms.
  const ZOOM = '#live-zoom/', SITE_ZOOM = '#zoom/';
  // The page's own address with the zoom of `id`, or none. A bare `#live-zoom/` address would
  // resolve against the page's `<base>`, which can name another folder.
  const zoomUrl = id => location.pathname + location.search + (id ? ZOOM + id : '');
  let zoomed = null;
  let zoomAddress = null;
  const zoomKids = node => [...node.querySelectorAll(':scope > ul > li, :scope > details > ul > li')];
  const zoomIdOf = item => {
    const anchor = item.querySelector(':scope > span[id^="block-"]');
    if (anchor) return anchor.id.slice('block-'.length);
    const ids = [];
    for (let node = item; node; ) {
      const up = node.parentElement?.closest('li') ?? null;
      const siblings = up ? zoomKids(up) : [...outline()?.children ?? []];
      ids.unshift(siblings.indexOf(node) + 1);
      node = up;
    }
    return ids.join('.');
  };
  const zoomFind = id => {
    if (!id) return null;
    if (!/^\d+(\.\d+)*$/.test(id)) {
      const item = document.getElementById('block-' + id.toLowerCase())?.closest('li');
      return item && outline()?.contains(item) ? item : null;
    }
    let items = [...outline()?.children ?? []], item = null;
    for (const n of id.split('.')) {
      item = items[Number(n) - 1];
      if (!item) return null;
      items = zoomKids(item);
    }
    return item;
  };
  // The text of a block's own row.
  const rowText = item => {
    const row = item.querySelector(':scope > details > summary') ?? item;
    const copy = row.cloneNode(true);
    copy.querySelectorAll('ul,details,.bullet,.lsg-arrow,.task-checkbox,.lsg-live-editor,[hidden]').forEach(node => node.remove());
    return copy.textContent.replace(/\s+/g, ' ').trim();
  };
  // A block's row, as the breadcrumb names it.
  const zoomLabel = item => {
    const text = rowText(item);
    return text.length > 80 ? text.slice(0, 79) + '…' : text;
  };
  // A block's row and its parents' rows, which find the block again after a redraw that
  // removed it and added it back, such as one that also adds a block above its parent.
  const rowsOf = item => {
    const rows = [];
    for (let node = item; node; node = node.parentElement?.closest('li')) rows.push(rowText(node));
    return rows.join('\n');
  };
  // The blocks a zoom opened, each with how the page had folded it, so leaving the zoom folds
  // them again, as Logseq shows a folded block folded once the zoom leaves it.
  let zoomOpened = [];
  const openForZoom = item => {
    const details = item.querySelector(':scope > details');
    const fold = details && !details.open ? 'details' : item.classList.contains('folded') ? 'class' : null;
    if (fold && !item.dataset.lsgRevealed) zoomOpened.push([item, fold]);
    openShown(item);
  };
  // Draw the zoom on `item`, or the whole page for `null`.
  const showZoom = item => {
    const root = main();
    const keep = new Set();
    for (let node = item; node; node = node.parentElement?.closest('li')) keep.add(node);
    zoomOpened = zoomOpened.filter(([node, fold]) => {
      if (keep.has(node)) return true;
      if (!node.isConnected || node.dataset.lsgRevealed !== 'true') return false;
      delete node.dataset.lsgRevealed;
      if (fold === 'details') node.querySelector(':scope > details').open = false;
      else node.classList.add('folded');
      node.querySelector(':scope > .lsg-arrow')?.setAttribute('aria-expanded', 'false');
      return false;
    });
    for (const node of root?.querySelectorAll('.lsg-zoom-root, .lsg-zoom-above') ?? []) {
      node.classList.remove('lsg-zoom-root', 'lsg-zoom-above');
    }
    root?.querySelector(':scope > .lsg-live-crumb')?.remove();
    zoomed = item?.isConnected && outline()?.contains(item) ? item : null;
    zoomAddress = zoomed && zoomIdOf(zoomed);
    if (!zoomed) { root?.removeAttribute('data-lsg-live-zoom'); return; }
    // The zoomed block shows its children even when it is folded, as in Logseq.
    zoomed.classList.add('lsg-zoom-root');
    openForZoom(zoomed);
    const ancestors = [];
    for (let up = zoomed.parentElement.closest('li'); up; up = up.parentElement.closest('li')) {
      up.classList.add('lsg-zoom-above');
      openForZoom(up);
      ancestors.push(up);
    }
    const crumb = Object.assign(document.createElement('nav'), { className: 'lsg-breadcrumb lsg-live-crumb' });
    crumb.setAttribute('aria-label', 'Block parents');
    const page = Object.assign(document.createElement('a'), { href: location.pathname + location.search });
    page.textContent = root.querySelector(':scope > h1')?.textContent || 'Page';
    // The page's link leaves the zoom without loading the page again.
    page.addEventListener('click', event => {
      if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      zoomTo(null);
    });
    crumb.append(page);
    const sep = text => crumb.append(Object.assign(document.createElement('span'), { textContent: text }));
    if (ancestors.length > 3) { sep('›'); crumb.append('⋯'); }
    for (const up of ancestors.slice(0, 3).reverse()) {
      sep('›');
      crumb.append(Object.assign(document.createElement('a'), { href: zoomUrl(zoomIdOf(up)), textContent: zoomLabel(up) }));
    }
    outline().before(crumb);
    root.setAttribute('data-lsg-live-zoom', '');
  };
  // A zoom Neovim sent while the block editor was open, which waits for the editor to close.
  let neovimZoom;
  // Tell Neovim the person zoomed here, so the window that shows the page zooms the same way,
  // while Neovim's following switch is on: a visit with `zoom` and the zoomed block's line, or
  // no line for the whole page. A zoom on a block with no line, such as on a page no editor has
  // open, tells nothing.
  const tellZoom = () => {
    // A zoom Neovim sent while the editor was open is older than this one.
    neovimZoom = undefined;
    const line = zoomed ? Number(zoomed.dataset.lsgLine) : null;
    if (zoomed && !line) return;
    const body = { route: location.pathname, zoom: true, version: state.version };
    if (line) body.line = line;
    ask('/_lsg/live/visit', { method: 'POST', body: JSON.stringify(body) }).catch(() => {});
  };
  // Zoom with a history entry, as Logseq's route change adds one. A zoom from a key tells
  // Neovim; one Neovim asked for doesn't.
  const zoomTo = (item, fromNeovim = false) => {
    const id = item ? zoomIdOf(item) : null;
    if (id === zoomAddress) return;
    history.pushState(history.state, '', zoomUrl(id));
    showZoom(item);
    window.scrollTo(0, 0);
    if (!fromNeovim) tellZoom();
  };
  // Neovim's window zoomed into the block that starts on this line, or shows the whole page
  // for `null`: zoom the same way, once the block editor closes.
  const zoomAsNeovim = () => {
    if (neovimZoom === undefined || document.querySelector('.lsg-live-editor')) return;
    const line = neovimZoom;
    neovimZoom = undefined;
    const item = line == null ? null : outline()?.querySelector(`li[data-lsg-line="${Number(line)}"]`);
    if (line != null && !item) return;
    zoomTo(item, true);
  };
  // Zoom to the block the address names. An id this view wrote itself is already drawn.
  const routeZoom = () => {
    let id = null;
    try {
      if (location.hash.startsWith(SITE_ZOOM)) {
        id = decodeURIComponent(location.hash.slice(SITE_ZOOM.length));
        history.replaceState(history.state, '', zoomUrl(encodeURIComponent(id)));
      } else if (location.hash.startsWith(ZOOM)) id = decodeURIComponent(location.hash.slice(ZOOM.length));
    } catch { id = null; }
    if (id != null && id === zoomAddress) return;
    showZoom(id == null ? null : zoomFind(id));
    if (zoomed) window.scrollTo(0, 0);
  };
  // A capture listener on the window runs before the outline script's, which would otherwise
  // move the block out of the outline.
  window.addEventListener('hashchange', event => {
    if (!location.hash.startsWith(SITE_ZOOM) && !location.hash.startsWith(ZOOM) && !zoomed) return;
    event.stopImmediatePropagation();
    const before = zoomAddress;
    routeZoom();
    if (zoomAddress !== before) tellZoom();
  }, true);
  // A page opened at a zoom's address, such as a link from the published site, opens zoomed,
  // and keeps that zoom over the one Neovim's window last had.
  const openedZoomed = /^#(live-)?zoom\//.test(location.hash ?? '');
  if (location.hash) routeZoom();
  // After a redraw, keep the zoom on the same block: the element itself, the element that
  // replaced it, or the block found again by its rows. The address names the
  // block's new path without a new history entry.
  const followZoom = (pairs, path, rows, line) => {
    let item = zoomed?.isConnected ? zoomed : null;
    for (const [from, to] of item ? [] : pairs ?? []) {
      const old = own(from), now = own(to);
      const at = old.indexOf(zoomed);
      if (at >= 0) item = old.length === now.length ? now[at] : from === zoomed ? to : null;
    }
    // Otherwise the block whose row and parents' rows are the same, nearest its old line, or
    // the block at its old path.
    if (!item) {
      const same = [...outline()?.querySelectorAll('li[data-lsg-line]') ?? []].filter(node => rowsOf(node) === rows);
      const away = node => Math.abs(Number(node.dataset.lsgLine) - line);
      item = same.sort((a, b) => away(a) - away(b))[0] ?? itemAt(main(), path);
    }
    const before = zoomAddress;
    showZoom(item);
    if (zoomAddress !== before) {
      history.replaceState(history.state, '', zoomUrl(zoomAddress));
    }
  };
  // `'in'` for Mod+. and `'out'` for Mod+, on macOS, and Alt+Right and Alt+Left elsewhere, as
  // Logseq 0.10.15 binds `:editor/zoom-in` and `:editor/zoom-out`, or `null`.
  const zoomKey = event => {
    if (event.shiftKey) return null;
    if (mac) {
      if (!event.metaKey || event.ctrlKey || event.altKey) return null;
      return event.key === '.' || event.code === 'Period' ? 'in' : event.key === ',' || event.code === 'Comma' ? 'out' : null;
    }
    if (!event.altKey || event.ctrlKey || event.metaKey) return null;
    return event.key === 'ArrowRight' ? 'in' : event.key === 'ArrowLeft' ? 'out' : null;
  };

  // The selected blocks of the page's own outline, in page order, and the way the selection
  // last grew, `'up'` or `'down'`, as Logseq keeps its block selection. Only the browser draws
  // the selection; a selected block carries Logseq's class `selected`.
  // The command palette, once `Mod+Shift+P` opens it. `open` is true while it has the focus.
  const palette = { open: false };
  // Each open block editor's save for a plugin's palette command: it saves the text as leaving
  // the block does, opens the editor again with the same selection, then calls the function
  // it's given with the saved block's element.
  const savers = new WeakMap();
  let selection = [];
  let grew = null;
  const drawSelection = () => {
    for (const item of outline()?.querySelectorAll('li.selected') ?? []) {
      if (!selection.includes(item)) item.classList.remove('selected');
    }
    for (const item of selection) item.classList.add('selected');
  };
  const select = (items, way = null) => {
    selection = items.filter(Boolean);
    grew = way;
    drawSelection();
  };
  // The blocks a plugin asks about with `host.currentBlock`, `host.currentPage` and
  // `host.selectedBlocks`: the block whose editor is open, the zoomed block and the selected
  // blocks in page order, each only while it is still in the page's outline.
  const onPage = item => (item?.isConnected && outline()?.contains(item) ? item : null);
  state.focus = () => ({
    editing: onPage(outline()?.querySelector('.lsg-live-editor')?.closest('li')),
    zoomed: onPage(zoomed),
    selected: selection.filter(onPage)
      .sort((a, b) => (a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1)),
  });
  // Whether a block hides its children, as the site's outline script tells.
  const closed = item => item.classList.contains('folded') || item.querySelector(':scope > details')?.open === false;
  // The blocks a person can see, in page order: those inside no collapsed block.
  const shownBlocks = () => [...outline()?.querySelectorAll('li[data-lsg-line]') ?? []].filter(item => {
    // A zoom shows only its block and the blocks inside it.
    if (zoomed && !zoomed.contains(item)) return false;
    for (let above = item.parentElement?.closest('li'); above; above = above.parentElement?.closest('li')) {
      if (closed(above)) return false;
    }
    return true;
  });
  // Shift+Up and Shift+Down add the shown block above or below the selection, or drop the
  // block added last when the selection grew the other way, as Logseq's
  // `select-block-up-down` does.
  const extend = up => {
    if (selection.length > 1 && grew === (up ? 'down' : 'up')) {
      select(up ? selection.slice(0, -1) : selection.slice(1), grew);
      return;
    }
    const shown = shownBlocks();
    const at = shown.indexOf(up ? selection[0] : selection[selection.length - 1]);
    const next = at < 0 ? null : shown[at + (up ? -1 : 1)];
    if (!next) return;
    select(up ? [next, ...selection] : [...selection, next], up ? 'up' : 'down');
    next.scrollIntoView?.({ block: 'nearest' });
  };
  // Every shown block, so a collapsed block is selected and the blocks it hides are not, as
  // Logseq's `select-all-blocks!` leaves out a collapsed block's children.
  const selectAll = () => select(shownBlocks());

  // Put the garden's custom.css at `href` in place of the page's link, or remove the link when
  // `href` is null. The old link stays until the new file loads, so the page never shows
  // without the garden's styles.
  let loading = null;
  const restyle = href => {
    // A newer change replaces a file still loading.
    loading?.remove();
    loading = null;
    const old = document.querySelector('link[rel="stylesheet"][href^="custom.css"]');
    if (old?.getAttribute('href') === href) return;
    if (href == null) { old?.remove(); return; }
    const link = document.createElement('link');
    link.rel = 'stylesheet';
    link.setAttribute('href', href);
    if (old) {
      loading = link;
      // A file that fails to load leaves the page with the styles it had.
      link.onload = () => {
        old.remove();
        if (loading === link) loading = null;
      };
      link.onerror = () => {
        link.remove();
        if (loading === link) loading = null;
      };
      old.after(link);
    } else {
      const site = document.querySelector('link[rel="stylesheet"][href="lsg-site.css"]');
      if (site) site.after(link); else document.head.append(link);
    }
  };

  // What waits for the page to be drawn at a version: the version and the function to call.
  const waiting = [];
  const release = () => {
    for (let index = waiting.length - 1; index >= 0; index--) {
      if (state.version >= waiting[index][0]) waiting.splice(index, 1)[0][1]();
    }
  };
  // Resolves once the page is drawn at `version`, or after a few seconds when no update
  // arrives, so a lost update never keeps the person from editing.
  const drawn = version => new Promise(resolve => {
    if (state.version != null && state.version >= version) { resolve(); return; }
    waiting.push([version, resolve]);
    setTimeout(resolve, 3000);
  });

  const apply = update => {
    // Neovim entered another page's buffer. A block being edited here keeps the page, and so
    // does a page the browser is already leaving for, such as the one a click opened in Neovim.
    if (update.follow != null) {
      if (leaving && new URL(update.follow, location.href).pathname === leaving) return;
      if (!document.querySelector('.lsg-live-editor')) location.assign(update.follow);
      return;
    }
    // Neovim's window zoomed, or zoomed out to the whole page.
    if ('zoom' in update) {
      if (update.remembered && openedZoomed) return;
      neovimZoom = update.zoom;
      zoomAsNeovim();
      return;
    }
    // Neovim's cursor moved to another block of this page. A block being edited here keeps the
    // page still. A null cursor says Neovim stopped following: the mark goes, and the block
    // Neovim marks next scrolls into view, even when it is the block marked before.
    if ('cursor' in update) {
      state.cursor = update.cursor;
      if (update.cursor == null) {
        for (const item of outline()?.querySelectorAll('li.block-highlight') ?? []) item.classList.remove('block-highlight');
        revealed = null;
      } else markCursor();
      return;
    }
    const host = window.logseqGardenerLiveHost;
    const structural = update.main != null || update.replace || update.splice;
    const old = state.version;
    // A whole redraw keeps no element, so the selection finds its blocks again by path.
    const selectedPaths = structural ? selection.map(pathOf) : [];
    const zoomedPath = structural && zoomed ? pathOf(zoomed) : null;
    const zoomedRows = zoomedPath && rowsOf(zoomed);
    const zoomedLine = zoomedPath && Number(zoomed.dataset.lsgLine);
    let pairs = [];
    if (structural && pristine) {
      patch(pristine, update);
      if (update.anchors) placeAnchors(pristine, update.anchors);
    }
    // A plugin that only listens for adoption gets a new <main> after each change.
    const whole = structural && pristine && host?.whole();
    if (whole) {
      main()?.replaceWith(pristine.cloneNode(true));
      pairs = null;
    } else if (structural) {
      const element = main();
      if (element) pairs = patch(element, update, init);
    }
    if (update.anchors && !whole) placeAnchors(main(), update.anchors);
    if ('serial' in update) state.serial = update.serial;
    if ('version' in update) state.version = update.version;
    if ('source' in update) state.source = update.source;
    if ('wait' in update) state.wait = update.wait;
    if ('wait' in update || whole) notice(state.wait);
    if ('styles' in update) restyle(update.styles);
    // New page metadata reaches the host before plugins hear of the change.
    if (update.page && host) host.page(update.page);
    if (structural && host) {
      const changes = pairs ? blockChanges(pairs)
        : [...outline()?.querySelectorAll('li[data-lsg-line]') ?? []].map(to => ({ change: 'changed', from: null, to }));
      host.changed({ old, version: state.version, all: !pairs, replaced: Boolean(whole), changes });
    }
    if (structural && zoomed) followZoom(pairs, zoomedPath, zoomedRows, zoomedLine);
    // A redrawn block loses its mark, and a block Neovim just made may now be there to mark.
    if (structural) markCursor();
    if (structural && selection.length) {
      if (pairs) {
        // A replaced block's blocks pair up in order only when the change kept their number;
        // otherwise only the replaced block itself is sure to be the same block.
        for (const [from, to] of pairs) {
          const old = own(from), now = own(to);
          const matched = old.length === now.length ? old.map((item, index) => [item, now[index]]) : [[from, to]];
          for (const [before, after] of matched) {
            const at = before ? selection.indexOf(before) : -1;
            if (at >= 0) selection[at] = after;
          }
        }
      } else selection = selectedPaths.map(path => itemAt(main(), path));
      selection = selection.filter(item => item?.isConnected && outline()?.contains(item));
      drawSelection();
    }
    if (structural || 'version' in update || 'source' in update) enableChecks();
    release();
  };

  const listen = () => {
    const query = new URLSearchParams({ route: state.route, serial: String(state.serial) });
    const stream = new EventSource('/_lsg/live/events?' + query);
    stream.onmessage = event => {
      try { apply(JSON.parse(event.data)); } catch (error) { console.error(error); }
    };
    stream.onopen = () => notice(state.wait);
    stream.onerror = () => {
      // The browser retries a dropped stream on its own, so say so at once, and keep the
      // notice until the stream opens again.
      notice('Lost the connection to Neovim. When Neovim has stopped, open the page again from Neovim with \\V.');
    };
  };

  const ask = (path, options = {}) => fetch(path, {
    ...options,
    cache: 'no-store',
    headers: { 'X-Lsg-Live-Token': state.token, 'Content-Type': 'application/json' },
  });

  const reasons = {
    stale: 'The page changed in Neovim before this change arrived, so Neovim did not apply it.',
    refused: 'Neovim refused the change.',
    timeout: 'Neovim did not confirm the change in time.',
    clipboard: 'The browser refused to write the clipboard, so nothing was copied or cut.',
    closed: 'The page is no longer open in Neovim.',
    unsupported: "Undo in the live view needs lsg's Neovim plugin in the editor that has the page open.",
    asset: 'lsg could not add the file to assets/, so no link was written.',
    'no-link': 'The site has no page to open for this link.',
    exists: 'Template already exists!',
    image: 'The browser could not draw the block as an image.',
  };

  // Show the result of an edit that did not land beside its block, or in a notice.
  const report = (item, result) => {
    const text = reasons[result] ?? 'The change did not land: ' + result;
    if (item?.isConnected) {
      const line = Object.assign(document.createElement('p'), { className: 'lsg-live-result', textContent: text });
      line.setAttribute('role', 'status');
      const children = item.querySelector(':scope > ul');
      if (children) children.before(line); else item.append(line);
      setTimeout(() => line.remove(), 6000);
    } else {
      showMsg(text, 'warning', { timeout: 6000 });
    }
  };

  // A block's own nodes: everything but its anchors and its children's list.
  const kept = node => node.nodeType === 1 && (
    node.tagName === 'UL'
    || node.classList.contains('lsg-live-result')
    || (node.tagName === 'SPAN' && (node.id.startsWith('source-block-') || node.id.startsWith('block-') || node.hasAttribute('data-lsg-source'))));
  const ownNodes = item => [...item.childNodes].filter(node => !kept(node));

  // The edit on its way to Neovim, if any. A new editor waits for it, so the new editor names
  // the page version that holds it.
  let busy = Promise.resolve();

  // Whether the cursor at `at` is inside a code fence of `text`.
  // Whether the modifiers with an arrow key move the block, as Logseq 0.10.15 binds
  // `:editor/move-block-up` and `-down`: Mod+Shift on macOS, where Mod is Command, and
  // Alt+Shift elsewhere.
  const mac = typeof navigator !== 'undefined'
    && /mac/i.test(navigator.userAgentData?.platform ?? navigator.platform ?? '');
  const moveKey = event => event.shiftKey && !event.ctrlKey
    && (mac ? event.metaKey && !event.altKey : event.altKey && !event.metaKey);
  // Mod+Enter, Logseq 0.10.15's `:editor/cycle-todo`: Command+Enter on macOS, Control+Enter
  // elsewhere.
  const cycleKey = event => event.key === 'Enter' && !event.shiftKey && !event.altKey
    && (mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey);
  // Mod+Shift+A, which selects every shown block, as Logseq's `select-all-blocks!` does.
  const selectAllKey = event => event.key.toLowerCase() === 'a' && event.shiftKey && !event.altKey
    && (mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey);
  // `'collapse'` for Mod+Up and `'expand'` for Mod+Down, as Logseq 0.10.15 binds
  // `:editor/collapse-block-children` and `:editor/expand-block-children`, or `null`.
  const foldKey = event => {
    if (event.shiftKey || event.altKey || !(mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey)) return null;
    return event.key === 'ArrowUp' ? 'collapse' : event.key === 'ArrowDown' ? 'expand' : null;
  };
  // `'follow'` for Mod+O and `'sidebar'` for Mod+Shift+O, as Logseq 0.10.15 binds
  // `:editor/follow-link` and `:editor/open-link-in-sidebar`, or `null`.
  const linkKey = event => {
    if (event.altKey || event.repeat || event.key.toLowerCase() !== 'o' || !(mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey)) return null;
    return event.shiftKey ? 'sidebar' : 'follow';
  };
  // The link of `text` nearest the caret at `at`, as Logseq's `extract-nearest-link-from-text`
  // finds it: page links, block references, tags, and with `urls` web addresses, in that order
  // on a tie. A link scores 0 with the caret inside it or at either end, and otherwise minus its
  // distance from the caret. A tag starts the text or follows a space, its name starts with
  // neither `#` nor `+`, so a heading's `##` is no tag, and it ends before trailing punctuation;
  // `#[[multi word]]` is one tag. Logseq's bare `#\S+` also matches inside a web address and
  // in a heading. Gives the link, as `{ kind, name, start }`, and the text's page links and tags
  // in order, or `null` when the text has no link.
  const nearestLink = (text, at, urls) => {
    const patterns = [
      ['page', /\[\[([^\]]+)\]\]/g],
      ['block', /\(\(([a-fA-F0-9]{8}-[a-fA-F0-9]{4}-[a-fA-F0-9]{4}-[a-fA-F0-9]{4}-[a-fA-F0-9]{12})\)\)/g],
      ['tag', /(?<!\S)#(?:\[\[([^\]]+)\]\]|([^\s#+]\S*))/g],
      ...(urls ? [['url', /[^\s([]+:\/\/[^\s)\]]+/g]] : []),
    ];
    const links = patterns.flatMap(([kind, pattern]) => [...text.matchAll(pattern)].map(match => ({
      kind, start: match.index, end: match.index + match[0].length, name: kind === 'url' ? match[0] : match[1] ?? match[2].replace(/[,.;:!?)]+$/, ''),
    })));
    const score = link => (at < link.start ? at - link.start : at > link.end ? link.end - at : 0);
    const link = links.reduce((best, next) => (best && score(best) >= score(next) ? best : next), null);
    if (!link) return null;
    // The `[[multi word]]` of a tag `#[[multi word]]` draws no link of its own.
    const tags = new Set(links.filter(one => one.kind === 'tag').map(one => one.start + 1));
    const pages = links.filter(one => one.kind === 'tag' || (one.kind === 'page' && !tags.has(one.start)))
      .sort((a, b) => a.start - b.start);
    return { link, pages };
  };
  // The drawn element of the link `nearestLink` found in `item`'s text, or `null`. A block
  // reference is the link to its block. A page link or tag is the block's own link at the same
  // place among the block's page links and tags, when the block draws as many as its text holds,
  // as for `[label]([[Page]])`, or else the one whose text, without a leading `#`, is the name in
  // any letter case. A page embed's header counts as the link its `[[Page]]` draws.
  const linkElement = (item, { link, pages }) => {
    const nodes = ownNodes(item).filter(node => node.nodeType === 1);
    const within = selector => nodes.flatMap(node => [...(node.matches(selector) ? [node] : []), ...node.querySelectorAll(selector)])
      .filter(node => node.closest('.embed-header') || !node.parentElement?.closest('.embed-block,.embed-page,.block-ref'));
    if (link.kind === 'block') {
      const selector = `a.block-ref-link[href$="#block-${link.name.toLowerCase()}"]`;
      return within(selector)[0] ?? main()?.querySelector(selector) ?? null;
    }
    const drawn = within('.page-reference a,a.page-ref,a.tag');
    if (drawn.length === pages.length) return drawn[pages.indexOf(link)] ?? null;
    const name = link.name.trim().toLowerCase();
    return drawn.find(node => node.textContent.trim().replace(/^#/, '').toLowerCase() === name) ?? null;
  };
  // Mod+;, Logseq 0.10.15's `:editor/toggle-block-children`. `;` is read from the key's place
  // too, for a layout that types another character there.
  const toggleKey = event => (event.key === ';' || event.code === 'Semicolon') && !event.shiftKey && !event.altKey
    && (mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey);
  // `true` for Alt+Up and `false` for Alt+Down, Logseq's `:editor/select-block-up` and
  // `:editor/select-block-down`, Option on macOS, or `null`.
  const selectBlockKey = event => !event.altKey || event.shiftKey || event.ctrlKey || event.metaKey ? null
    : event.key === 'ArrowUp' ? true : event.key === 'ArrowDown' ? false : null;
  // Whether a block of the page's own outline has children, which Logseq's `collapsable?`
  // asks before it closes a block.
  const hasChildren = item => item.querySelector('li[data-lsg-line]') != null;
  // The task marker at the start of a block's text, after a heading's `#` marks, or ''.
  const markerOf = text => /^(?:#{1,6}[ \t]+)?(NOW|LATER|TODO|DOING|DONE|WAITING|WAIT|CANCELED|CANCELLED|IN-PROGRESS)(?=[ \t\n]|$)/
    .exec(text)?.[1] ?? '';
  // The caret after the marker changed from `before`'s to `after`'s, as Logseq's
  // `compute-pos-delta-when-change-marker` moves it: by the change in the marker's length,
  // with the space after it.
  const cycledCaret = (before, after, caret) => {
    const [from, to] = [markerOf(before), markerOf(after)];
    const delta = to.length - from.length + (from ? 0 : 1) - (to ? 0 : 1);
    return Math.max(caret + delta, 0);
  };
  // Whether the key undoes (`'undo'`) or redoes (`'redo'`), as Logseq 0.10.15 binds
  // `:editor/undo` to Mod+Z and `:editor/redo` to Mod+Shift+Z and Mod+Y, or `null`.
  const undoKey = event => {
    if (event.altKey || (mac ? !event.metaKey || event.ctrlKey : !event.ctrlKey || event.metaKey)) return null;
    const key = event.key.toLowerCase();
    if (key === 'z') return event.shiftKey ? 'redo' : 'undo';
    if (key === 'y' && !event.shiftKey) return 'redo';
    return null;
  };
  // The Markdown marker a formatting key writes, `'link'` for Mod+L, or `null`, as Logseq
  // 0.10.15 binds `:editor/bold`, `:editor/italics`, `:editor/highlight`,
  // `:editor/strike-through` and `:editor/insert-link`, with the markers of its `config.cljs`.
  const formatKey = event => {
    if (event.altKey || (mac ? !event.metaKey || event.ctrlKey : !event.ctrlKey || event.metaKey)) return null;
    const keys = event.shiftKey ? { h: '==', s: '~~' } : { b: '**', i: '*', l: 'link' };
    return keys[event.key.toLowerCase()] ?? null;
  };
  // A selection Logseq's `mldoc-link?` reads as one link: a URL, a page or a block reference,
  // or a Markdown link.
  const linkLike = text => /^([a-z][a-z0-9+.-]*:\/\/|mailto:)\S+$|^\[\[[^\]]*\]\]$|^\(\([^)]*\)\)$|^\[[^\]]*\]\([^)\s]+\)$/i
    .test(text);
  // The editor's text and selection after a formatting key, as Logseq's `format-text!` and
  // `html-link-format!` change them: the selection loses the whitespace at its ends, a marker on
  // both sides comes off, and otherwise the marker or the link goes around it.
  const formatted = (value, from, to, marker) => {
    const picked = value.slice(from, to);
    from += picked.length - picked.trimStart().length;
    to -= picked.length - picked.trimEnd().length;
    if (to < from) to = from;
    const text = value.slice(from, to);
    const before = value.slice(0, from);
    const after = value.slice(to);
    if (marker === 'link') {
      const [link, caret] = from === to ? ['[]()', 1]
        : linkLike(text) ? [`[](${text})`, 1] : [`[${text}]()`, text.length + 3];
      return { value: before + link + after, from: from + caret, to: from + caret };
    }
    const n = marker.length;
    if (before.endsWith(marker) && after.startsWith(marker)) {
      return { value: before.slice(0, -n) + text + after.slice(n), from: from - n, to: to - n };
    }
    return { value: before + marker + text + marker + after, from: to + n, to: to + n };
  };
  // Ask Neovim to undo the last change to the page, or redo it, once the edit on its way has
  // settled, and only when `saved`, the block editor's text, landed: an undo after a lost save
  // would take back an older change. Neovim's change redraws the page; with nothing to undo,
  // nothing happens, as in Logseq.
  const undo = (which, saved = Promise.resolve(true)) => {
    busy = busy.then(async () => {
      if (!(await saved) || state.version == null || !state.source) return;
      const body = JSON.stringify({ source: state.source, version: state.version, redo: which === 'redo' });
      const result = await ask('/_lsg/live/undo', { method: 'POST', body })
        .then(response => response.json())
        .catch(() => ({ result: 'refused' }));
      if (result.result === 'landed') { if (result.version != null) await drawn(result.version); }
      else if (result.result !== 'nothing') report(null, result.result);
    }).catch(error => console.error(error));
  };
  // The text after an asset's link goes in at `at`, as Logseq's `commands/insert!` writes it
  // with `concat-without-spaces`: one space between the link and the text before it, unless
  // that text is blank or ends a line, one space before the text after it, and the caret after
  // the link.
  const withLink = (value, at, link) => {
    const before = value.slice(0, at).replace(/[ \t]+$/, '');
    const prefix = before + (!before.trim() || before.endsWith('\n') ? '' : ' ') + link;
    const after = value.slice(at);
    return { value: after.trim() ? prefix + ' ' + after.replace(/^[ \t]+/, '') : prefix, caret: prefix.length };
  };
  const inFence = (text, at) => (text.slice(0, at).match(/^\s*(```|~~~)/gm) ?? []).length % 2 === 1;

  // The Markdown for pasted HTML, as Logseq 0.10.15's `html-parser/convert` writes it, or null
  // when it is blank or holds a tag Logseq's converter refuses. The port keeps Logseq's output,
  // whitespace between most tags included, so a paste gives Logseq's blocks. It differs where
  // Logseq's output isn't what the page showed: whitespace between list items and table rows is
  // left out, as the browser leaves it out when it draws them, where Logseq's copy of it can
  // nest a list's later items under its first; a table keeps only its cells, with a separator
  // cell for each header cell; a link around an image is a Markdown link, where Logseq writes an
  // export block; and HTML comments are left out, where Logseq keeps all but the clipboard's
  // fragment markers.
  const htmlMarkdown = html => {
    const denied = new Set(['script', 'base', 'head', 'link', 'meta', 'style', 'title', 'xml',
      'svg', 'frame', 'frameset', 'embed', 'object', 'canvas', 'applet']);
    const refused = new Set(['aside', 'center', 'figure', 'figcaption', 'fieldset', 'footer', 'header']);
    const spaced = new Set(['p', 'hr', 'ul', 'ol', 'dl', 'table', 'pre', 'blockquote', 'div']);
    let inPre = false;
    const join = (node, opts, list = false) => {
      const inner = list ? { ...opts, level: (opts.level ?? 0) + 1 } : opts;
      // Whitespace between list items or table rows draws nothing, so it is left out.
      const rows = ['table', 'thead', 'tbody', 'tfoot'].includes(node.localName);
      return [...node.childNodes]
        .filter(child => !(list || rows) || child.nodeType !== 3 || child.data.trim())
        .map(child => walk(child, inner)).join('');
    };
    const emphasis = (tag, node, opts) => {
      const style = node.getAttribute('style');
      const has = (pattern) => style != null && pattern.test(style);
      const bold = has(/font-weight:\s*(([6789]\d\d)|1000|(semi)?bold)\b/);
      const italic = has(/font-style:\s*italic\b/);
      const strike = has(/text-decoration:\s*line-through\b/);
      const mark = has(/background-color:\s*yellow\b/);
      const unless = text => style != null && style.includes(text);
      let pattern = '';
      if (tag === 'b' || tag === 'strong') pattern = unless('font-weight: normal') ? '' : '**';
      else if (tag === 'i' || tag === 'em') pattern = unless('font-style: normal') ? '' : bold ? '**' : '*';
      else if (tag === 'u' || tag === 'ins') pattern = '';
      else if (tag === 'del' || tag === 's' || tag === 'strike') pattern = unless('text-decoration: normal') ? '' : '~~';
      else if (tag === 'mark' || mark) pattern = unless('background-color: transparent') ? '' : '==';
      else if (tag === 'span' && [...node.childNodes].some(child => child.nodeType !== 3 || child.data.trim())) {
        pattern = (bold ? '**' : '') + (italic ? '*' : '') + (strike ? '~~' : '');
      }
      const inner = join(node, opts);
      if (!inner) return null;
      if (!pattern || inner.startsWith(pattern)) return inner;
      return pattern + inner + [...pattern].reverse().join('');
    };
    const walk = (node, opts) => {
      if (node.nodeType === 3) return node.data;
      if (node.nodeType !== 1) return '';
      const tag = node.localName;
      if (refused.has(tag)) throw new Error(`HTML->Markdown: ${tag} not supported`);
      if (denied.has(tag)) return '';
      const heading = /^h([1-6])$/.exec(tag);
      let out;
      if (heading) {
        out = '#'.repeat(Number(heading[1])) + ' '
          + [...node.childNodes].map(child => walk(child, opts)).join(' ') + '\n';
      } else if (tag === 'a') {
        const href = node.getAttribute('href') ?? '';
        out = href.trim() ? `[${join(node, opts).trim()}](${href})` : null;
      } else if (tag === 'img') {
        // Logseq's converter throws on an image with no `src`.
        const src = node.getAttribute('src');
        if (src == null) throw new Error('HTML->Markdown: img without src');
        const unsafe = src.startsWith('data:') && !/^data:.*?;base64,/.test(src);
        out = unsafe ? null : `![${node.getAttribute('alt') ?? ''}](${src})`;
      } else if (tag === 'hr') out = '---';
      else if (['b', 'strong', 'i', 'em', 'ins', 'u', 'del', 's', 'strike', 'mark', 'span'].includes(tag)) {
        out = emphasis(tag, node, opts);
      } else if (tag === 'code') {
        out = !inPre && node.firstChild?.nodeType === 3 ? '`' + join(node, opts) + '`' : join(node, opts);
      } else if (tag === 'pre') {
        inPre = true;
        const inner = join(node, opts).trim();
        inPre = false;
        out = inner.startsWith('```') ? inner : '```\n' + inner + '\n```';
      } else if (tag === 'blockquote') out = '> ' + join(node, opts);
      else if (tag === 'li') out = '\t'.repeat(Math.max(0, (opts.level ?? 1) - 1)) + '- ' + join(node, opts);
      else if (tag === 'br') out = '\n';
      else if (tag === 'dt') out = join(node, opts) + '\n';
      else if (tag === 'dd') out = ': ' + join(node, opts) + '\n';
      else if (tag === 'thead') {
        const cells = node.querySelector('tr')?.querySelectorAll(':scope > th, :scope > td').length ?? 0;
        out = join(node, opts) + '| ' + Array(cells).fill('----').join(' | ') + ' |';
      } else if (tag === 'tr') {
        out = '| ' + [...node.children].map(cell => walk(cell, { ...opts, inTable: true })).join(' | ') + ' |';
      } else if (tag === 'ul' || tag === 'ol' || tag === 'dl') out = join(node, opts, true);
      else out = join(node, opts);
      if (tag === 'p' && opts.inTable) return out;
      if (spaced.has(tag)) return `\n\n${out ?? ''}\n\n`;
      if (tag === 'thead' || tag === 'tr' || tag === 'li') return `${out ?? ''}\n`;
      return out ?? '';
    };
    try {
      const body = new DOMParser().parseFromString(html, 'text/html').body;
      const text = walk(body, {}).trim().replace(/\n\n+/g, '\n\n').replace(/(\n*-\s*\n*)*$/, '');
      return text.trim() ? text : null;
    } catch (error) {
      console.error(error);
      return null;
    }
  };

  // Where the caret of a textarea is drawn, from the textarea's top-left corner to the top of
  // the caret's line, and the line's height: a copy of the textarea's text up to the caret,
  // laid out with the same styles, puts a marker there.
  const caretInside = editor => {
    const style = getComputedStyle(editor);
    const copy = document.createElement('div');
    for (const name of ['font', 'letterSpacing', 'lineHeight', 'padding', 'border', 'boxSizing', 'tabSize', 'textTransform']) {
      copy.style[name] = style[name];
    }
    Object.assign(copy.style, {
      position: 'absolute', visibility: 'hidden', whiteSpace: 'pre-wrap', overflowWrap: 'break-word',
      width: editor.offsetWidth + 'px', top: '0', left: '0',
    });
    copy.textContent = editor.value.slice(0, editor.selectionStart);
    const marker = document.createElement('span');
    marker.textContent = '\u200b';
    copy.append(marker);
    document.body.append(copy);
    // Offsets start inside the border, and the copy has the editor's border.
    const inside = {
      left: marker.offsetLeft - editor.scrollLeft + (parseFloat(style.borderLeftWidth) || 0),
      top: marker.offsetTop - editor.scrollTop + (parseFloat(style.borderTopWidth) || 0),
      height: marker.offsetHeight,
    };
    copy.remove();
    return inside;
  };
  // Where the caret's line ends below the caret, relative to the page.
  const caretPoint = editor => {
    const box = editor.getBoundingClientRect();
    const inside = caretInside(editor);
    return { left: box.left + window.scrollX + inside.left, top: box.top + window.scrollY + inside.top + inside.height };
  };
  // The block editor open in the page's outline, for a plugin's `host.insertAtEditingCursor`,
  // `host.getEditingCursorPosition` and `host.getEditingBlockContent`, as Logseq's
  // `insert_at_editing_cursor`, `get_editing_cursor_position` and `get_editing_block_content`
  // act on its editing input. The text goes in as a paste of plain text does, at the
  // selection's start with the selected text kept after it, as Logseq's `simple-insert!` does,
  // so the text field's undo takes it back and the text is saved with the block's.
  // https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L505-L526
  const openEditor = () => outline()?.querySelector('.lsg-live-editor') ?? null;
  state.editor = {
    insert(text) {
      const editor = openEditor();
      if (!editor || editor.readOnly || typeof text !== 'string') return false;
      editor.focus();
      const at = editor.selectionStart;
      editor.setSelectionRange(at, at);
      if (!text || !document.execCommand('insertText', false, text)) {
        editor.setRangeText(text, at, at, 'end');
        editor.dispatchEvent(new Event('input'));
      }
      return true;
    },
    caret() {
      const editor = openEditor();
      if (!editor) return null;
      const { left, top } = caretInside(editor);
      return { pos: editor.selectionStart, left, top, rect: editor.getBoundingClientRect().toJSON() };
    },
    text: () => openEditor()?.value ?? null,
  };

  // The block editor's completion menu: the page names, tags, properties and blocks `lsg lsp`
  // offers at the caret, as Logseq's `[[`, `#`, `::` and `((` menus do, and its `/` and `<`
  // commands, followed by the plugins' `/` commands. `where` names the block and the page
  // version. A chosen item changes only the editor's text, except a command that changes
  // other blocks, which `run` sends to the buffer, and a plugin's command, which `run` hands
  // to the plugin. A chosen block without an id leaves a write, which goes with the editor's text
  // when it is saved.
  const completionMenu = (editor, where, run) => {
    let box = null, doc = null, items = [], selected = 0, asked = 0;
    const writes = [];
    // A chosen command's caret stops still ahead, which `Tab` visits in order, as Neovim's
    // snippet session does, and the change the browser is about to make to the text.
    let stops = [], typing = null;
    const close = () => {
      asked++;
      box?.remove();
      doc?.remove();
      box = null;
      doc = null;
      items = [];
      editor.removeAttribute('aria-expanded');
    };
    const choose = index => {
      const item = items[index];
      close();
      if (!item) return;
      if (item.buffer || item.plugin != null) { run(item); return; }
      if (item.content != null) {
        editor.value = item.content;
        const [first = item.content.length, ...rest] = item.stops ?? [];
        editor.setSelectionRange(first, first);
        stops = rest;
      } else {
        // A link or tag written while stops remain moves the stops after it.
        let text = item.text;
        if (item.write) {
          // A block chosen again keeps the id of its first choice, so both references name
          // the id its page gains.
          const earlier = writes.find(write => write.path === item.write.path && write.blockStart === item.write.blockStart);
          if (earlier) text = text.replace(item.write.id, earlier.id);
          else writes.push(item.write);
        }
        const change = text.length - (item.to - item.from);
        stops = stops.map(stop => (stop >= item.to ? stop + change : stop));
        editor.setRangeText(text, item.from, item.to, 'end');
      }
      editor.rows = Math.max(1, editor.value.split('\n').length);
    };
    const draw = () => {
      if (!box) {
        box = Object.assign(document.createElement('ul'), { className: 'lsg-live-menu' });
        box.setAttribute('role', 'listbox');
        // A press on an item keeps the focus in the editor, so the editor stays open.
        box.addEventListener('mousedown', event => {
          event.preventDefault();
          const option = event.target instanceof Element ? event.target.closest('li[data-index]') : null;
          if (option) choose(Number(option.dataset.index));
        });
        document.body.append(box);
      }
      box.replaceChildren(...items.map((item, index) => {
        const option = document.createElement('li');
        option.dataset.index = String(index);
        option.setAttribute('role', 'option');
        option.setAttribute('aria-selected', String(index === selected));
        option.append(Object.assign(document.createElement('span'), { className: 'lsg-live-menu-label', textContent: item.label }));
        if (item.detail) {
          option.append(Object.assign(document.createElement('span'), { className: 'lsg-live-menu-detail', textContent: item.detail }));
        }
        return option;
      }));
      const point = caretPoint(editor);
      Object.assign(box.style, { left: point.left + 'px', top: point.top + 'px' });
      editor.setAttribute('aria-expanded', 'true');
      box.children[selected]?.scrollIntoView?.({ block: 'nearest' });
      // The selected item's documentation, such as a block's whole text, beside the menu as
      // blink.cmp shows it, or under the menu when the page is too narrow.
      const text = items[selected]?.documentation;
      if (!text) { doc?.remove(); doc = null; return; }
      if (!doc) {
        doc = Object.assign(document.createElement('div'), { className: 'lsg-live-menu-doc' });
        document.body.append(doc);
      }
      doc.textContent = text;
      const right = box.offsetLeft + box.offsetWidth + 4;
      const beside = right + doc.offsetWidth <= window.scrollX + document.documentElement.clientWidth;
      Object.assign(doc.style, beside
        ? { left: right + 'px', top: box.offsetTop + 'px' }
        : { left: box.offsetLeft + 'px', top: box.offsetTop + box.offsetHeight + 4 + 'px' });
    };
    // Text typed or removed before a stop moves the stop with it.
    editor.addEventListener('beforeinput', () => {
      typing = { at: editor.selectionStart, length: editor.value.length };
    });
    const shift = () => {
      if (!typing) return;
      // Backspace removes the text before the caret, so the change starts where the caret ends.
      const at = Math.min(typing.at, editor.selectionStart);
      const change = editor.value.length - typing.length;
      stops = stops.map(stop => (stop > at ? Math.max(at, stop + change) : stop));
      typing = null;
    };
    // Ask after a change when the caret's line, before the caret, holds `[[`, `#`, `::`, `((`
    // or `/`, or starts with `<`.
    const update = async () => {
      shift();
      const { selectionStart: at, selectionEnd: end, value } = editor;
      const before = value.slice(value.lastIndexOf('\n', at - 1) + 1, at);
      if (at !== end || !/\[\[|#|::|\(\(|\/|^</.test(before)) { close(); return; }
      const mine = ++asked;
      // Ask about the page Neovim has now, so an edit while the dialog is open changes the
      // result instead of refusing it.
      if (items.every(item => item.isConnected) && state.version != null) {
        Object.assign(at, { version: state.version, lines: items.map(item => Number(item.dataset.lsgLine)) });
      }
      const plugins = window.logseqGardenerLiveHost?.commands() ?? [];
      const body = JSON.stringify({ ...where(), content: value, caret: at, plugins });
      const answer = await ask('/_lsg/live/complete', { method: 'POST', body })
        .then(response => (response.ok ? response.json() : { items: [] }))
        .catch(() => ({ items: [] }));
      // A newer change asked again, or the editor closed.
      if (mine !== asked || !editor.isConnected) return;
      items = answer.items ?? [];
      selected = 0;
      if (items.length) draw(); else close();
    };
    // The menu's keys, and `Tab` to the next stop, before the editor's own. Returns whether
    // the menu took the key.
    const key = event => {
      // Moving the caret away ends the stops, so a later `Tab` indents the block again.
      if (!box && ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End'].includes(event.key)) stops = [];
      if (!box && stops.length && event.key === 'Tab' && !event.shiftKey
        && !event.ctrlKey && !event.altKey && !event.metaKey) {
        event.preventDefault();
        const [next, ...rest] = stops;
        stops = rest;
        editor.setSelectionRange(next, next);
        return true;
      }
      if (!box || event.ctrlKey || event.altKey || event.metaKey) return false;
      if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
        if (event.shiftKey) return false;
        const step = event.key === 'ArrowDown' ? 1 : -1;
        selected = (selected + step + items.length) % items.length;
        draw();
      } else if (event.key === 'Enter' && !event.shiftKey) choose(selected);
      else if (event.key === 'Escape') close();
      else return false;
      event.preventDefault();
      return true;
    };
    editor.addEventListener('mousedown', () => { stops = []; });
    editor.setAttribute('aria-autocomplete', 'list');
    return { update, key, close, writes: () => writes };
  };

  // Open the editor on a block. `caret` places the cursor in its text.
  // The positions of a block and the blocks above it among their parents' children.
  const pathOf = item => {
    const path = [];
    for (let node = item; node?.tagName === 'LI'; node = node.parentElement?.closest('li')) {
      const parent = node.parentElement?.closest('li') ?? outline();
      path.unshift(parent ? childItems(parent).indexOf(node) : -1);
    }
    return path;
  };

  // The block above (`up`) or below the block `item` among the blocks of the page's own outline
  // that the browser draws, so a block inside a closed fold is skipped, as Logseq 0.10.15's
  // `get-prev-block-non-collapsed` skips it. Chrome lays out the inside of a closed <details>,
  // so that fold is checked by name. Blocks of an embed carry no line.
  const beside = (item, up) => {
    const items = [...outline()?.querySelectorAll('li[data-lsg-line]') ?? []]
      .filter(node => node === item || ((!zoomed || zoomed.contains(node)) && !node.parentElement.closest('details:not([open])')
        && (node.checkVisibility?.() ?? node.getClientRects().length > 0)));
    const at = items.indexOf(item);
    return at < 0 ? null : items[at + (up ? -1 : 1)] ?? null;
  };

  // A block's text without the `id::` and `collapsed::` lines at its end, which Logseq's
  // editor doesn't show.
  const shownText = text => text.replace(/(\n(id|collapsed)::[^\n]*)+\n*$/, '');

  // Whether the textarea draws the positions `at` and `edge` of its text on the same row. As
  // Logseq measures it, a hidden copy of the text with the textarea's font, width and
  // wrapping holds the character after a position in a span, and the span's top is the row's.
  const copied = ['paddingTop', 'paddingRight', 'paddingBottom', 'paddingLeft',
    'fontFamily', 'fontSize', 'fontWeight', 'fontStyle', 'fontStretch', 'letterSpacing',
    'wordSpacing', 'lineHeight', 'textTransform', 'textIndent', 'tabSize', 'overflowWrap', 'wordBreak'];
  const sameRow = (editor, at, edge) => {
    const style = getComputedStyle(editor);
    const copy = document.createElement('div');
    for (const name of copied) copy.style[name] = style[name];
    Object.assign(copy.style, {
      position: 'absolute', visibility: 'hidden', top: '0', left: '-9999px', height: 'auto',
      // The width inside the borders and without a scrollbar, where the textarea wraps.
      whiteSpace: 'pre-wrap', boxSizing: 'border-box', border: '0', width: editor.clientWidth + 'px',
    });
    const marker = document.createElement('span');
    const value = editor.value;
    const top = at => {
      const next = value[at];
      const shown = next != null && next !== '\n';
      marker.textContent = shown ? next : '\u200b';
      copy.replaceChildren(value.slice(0, at), marker, value.slice(shown ? at + 1 : at));
      return marker.offsetTop;
    };
    document.body.append(copy);
    try { return top(at) === top(edge); } finally { copy.remove(); }
  };

  // Move Neovim's cursor to a block the browser edits next, while Neovim's following switch is
  // on. The block counts as the one the browser last scrolled to, so Neovim's report of its
  // cursor there scrolls nothing.
  function visit(item) {
    const line = item.dataset.lsgLine;
    revealed = line;
    // When Neovim doesn't report its cursor on the block, such as with following off, a later
    // move of Neovim's cursor to the block scrolls to it as usual.
    setTimeout(() => { if (revealed === line && String(state.cursor) !== line) revealed = null; }, 2000);
    const body = { route: location.pathname, line: Number(line), version: state.version };
    ask('/_lsg/live/visit', { method: 'POST', body: JSON.stringify(body) }).catch(() => {});
  }

  // The newest request to open an editor. Only the newest opens one, so a click while a
  // plugin's command saves, which opens the editor again, never leaves two editors open.
  let opening = 0;
  const edit = async (item, caret) => {
    const mine = ++opening;
    // A text edit on its way keeps every block in its place, so a block the redraw replaced
    // is found again at the same position.
    const path = pathOf(item);
    await busy;
    if (!item.isConnected) item = itemAt(main(), path);
    if (!item?.dataset.lsgLine || item.querySelector(':scope > .lsg-live-editor')) return;
    // A block outside the zoom, such as one Enter made beside a block inside it, zooms out to
    // the nearest block that holds both, so the editor is never hidden.
    if (zoomed && !zoomed.contains(item)) {
      let up = zoomed.parentElement?.closest('li') ?? null;
      while (up && !up.contains(item)) up = up.parentElement?.closest('li') ?? null;
      showZoom(up);
      history.replaceState(history.state, '', zoomUrl(zoomAddress));
      tellZoom();
    }
    const line = Number(item.dataset.lsgLine);
    const version = state.version;
    const query = new URLSearchParams({ source: state.source, line: String(line), version: String(version) });
    const response = await ask('/_lsg/live/block?' + query);
    const answer = await response.json().catch(() => ({ result: 'refused' }));
    if (!response.ok) { report(item, answer.result); return; }
    if (mine !== opening || !item.isConnected || item.querySelector(':scope > .lsg-live-editor')) return;
    const own = ownNodes(item);
    // Where each node was, so closing puts it back there. A block with an arrow has its anchor
    // between the arrow and the <details> of a fold, and the anchors' order gives the blocks
    // their lines.
    const places = own.map(node => [node, node.nextSibling]);
    const hidden = Object.assign(document.createElement('span'), { hidden: true });
    own[0]?.before(hidden);
    hidden.append(...own);
    const editor = Object.assign(document.createElement('textarea'), {
      className: 'lsg-live-editor',
      value: answer.text,
      rows: Math.max(1, answer.text.split('\n').length),
    });
    editor.setAttribute('aria-label', 'Block text');
    hidden.after(editor);
    editor.focus();
    // An open editor ends any selection, as editing a block does in Logseq.
    select([]);
    // `caret` is a position in the text, or a function of the text that gives one.
    if (caret != null) {
      const at = Math.min(typeof caret === 'function' ? caret(editor.value) : caret, editor.value.length);
      editor.setSelectionRange(at, at);
    }
    // A command that changes other blocks goes to the buffer with the caret and its label. A
    // plugin's command removes the typed `/` text, as Logseq's `editor/clear-current-slash`
    // does, saves the block as leaving it does, and then runs with the saved block's name.
    const menu = completionMenu(editor, () => ({ source: state.source, line, version }), item => {
      if (item.plugin == null) {
        send('command', editor.value, undefined, null, { caret: editor.selectionStart, label: item.label });
        return;
      }
      const content = editor.value.slice(0, item.from) + editor.value.slice(item.to);
      keep(content, [item.from, item.from], found => window.logseqGardenerLiveHost?.runCommand(item.plugin, item.label, found));
    });
    // Save `content` for a plugin's command and keep editing, as Logseq runs the command while
    // the person edits: once the page shows the saved text, the editor opens again on the
    // block with `range`, a selection's start, end and direction, and then `after` receives
    // the block's element. Text that needs no save leaves the editor open.
    const keep = (content, range, after) => {
      if (content === answer.text) {
        if (editor.value !== content) {
          editor.value = content;
          editor.rows = Math.max(1, content.split('\n').length);
          editor.setSelectionRange(...range);
        }
        after(item);
        return;
      }
      send('text', content, undefined, null, {}, saved => {
        if (!saved) { after(null); return; }
        const path = pathOf(saved);
        edit(saved, range[0]).finally(() => {
          const found = saved.isConnected ? saved : itemAt(main(), path) ?? saved;
          const reopened = found.querySelector(':scope > .lsg-live-editor');
          if (reopened && range[1] <= reopened.value.length) reopened.setSelectionRange(...range);
          after(found);
        });
      });
    };
    savers.set(editor, after => keep(editor.value, [editor.selectionStart, editor.selectionEnd, editor.selectionDirection], after));
    // Closing marks Neovim's cursor again, which a cursor update left alone while editing.
    const close = () => {
      menu.close();
      editor.remove();
      for (const [node, next] of [...places].reverse()) {
        if (next?.parentNode === item) next.before(node);
        else if (next == null) item.append(node);
        else hidden.before(node);
      }
      hidden.remove();
      markCursor();
      zoomAsNeovim();
    };
    let sent = false;
    // Send the text, and with `action` the key that changes the outline: `split` with the
    // text after the cursor as `rest` and, in `more`, `child` on the zoomed block, `indent`, `outdent`, `move-up`, `move-down`,
    // `backspace`, `delete`, `cycle` for the next task state, `collapse` and `expand` for the
    // block's fold, `paste` with the pasted text as `rest`, or `command` with the menu's
    // `caret` and `label` in `more`. After an outline
    // change, the editor opens on the block the answer names, once the page shows it, at the
    // answer's `caret` after a join or a command, or at the end of the last block after a
    // paste. With `then`, a block and a caret, the editor opens on that block instead, found
    // again at its position.
    // With `after`, once the page shows the saved text, `after` receives the block's element.
    // Resolves to whether the text landed, or needed no edit.
    const send = (action = 'text', content = editor.value, rest = undefined, then = null, more = {}, after = null) => {
      if (sent) return Promise.resolve(false);
      sent = true;
      if (action === 'text' && content === answer.text) {
        close();
        if (then) { visit(then.item); edit(then.item, then.caret); }
        after?.(item);
        return Promise.resolve(true);
      }
      const thenPath = then && pathOf(then.item);
      const wasZoomed = zoomed === item;
      const moves = ['indent', 'outdent', 'move-up', 'move-down'];
      editor.readOnly = true;
      // A paste opens the last pasted block at its end, as Logseq does.
      const caretAt = action === 'split' ? 0 : action === 'paste' ? Infinity : editor.selectionStart;
      const body = JSON.stringify({ source: state.source, line, version, content, action, rest, ids: menu.writes(), ...more });
      let next = null;
      let caret = caretAt;
      busy = (async () => {
        const result = await ask('/_lsg/live/edit', { method: 'POST', body })
          .then(response => response.json())
          .catch(() => ({ result: 'refused' }));
        // A landed edit redraws the block from Neovim's change.
        if (editor.isConnected) close();
        if (result.result !== 'landed') { report(item, result.result); return false; }
        // The next editor names the page version that holds this edit.
        await drawn(result.version);
        // A zoomed block that moved or changed level stays zoomed, as Logseq follows it.
        if (wasZoomed && moves.includes(action) && result.line != null) {
          const moved = outline()?.querySelector(`li[data-lsg-line="${result.line}"]`);
          if (moved && moved !== zoomed) {
            showZoom(moved);
            history.replaceState(history.state, '', zoomUrl(zoomAddress));
          }
        }
        if (after) {
          const saved = outline()?.querySelector(`li[data-lsg-line="${result.line ?? line}"]`);
          after(saved ?? null);
        }
        if (then) {
          next = itemAt(main(), thenPath);
          caret = then.caret;
          if (next) visit(next);
          return true;
        }
        if (action === 'text' || result.line == null) return true;
        next = outline()?.querySelector(`li[data-lsg-line="${result.line}"]`) ?? null;
        caret = action === 'cycle' ? text => cycledCaret(content, text, caretAt) : result.caret ?? caretAt;
        return true;
      })();
      busy.then(() => { if (next) edit(next, caret); });
      return busy;
    };
    // Set by Mod+Shift+V for the paste it starts.
    let rawPaste = false;
    editor.addEventListener('keydown', event => {
      if (event.isComposing || menu.key(event)) return;
      if (event.key.toLowerCase() === 'v' && event.shiftKey && !event.altKey
          && (mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey)) {
        rawPaste = true;
        setTimeout(() => { rawPaste = false; });
        return;
      }
      const which = undoKey(event);
      const marker = formatKey(event);
      // Escape, and Shift+Up on the text's first row or Shift+Down on its last, leave the
      // block selected, as Logseq's `escape-editing` and `shortcut-select-up-down` do. The
      // moving end of a text selection is the caret Logseq measures. Alt+Up and Alt+Down leave
      // the block selected from any row, as Logseq's `select-block-up-down` does. Mod+Shift+A
      // leaves every shown block selected instead.
      const arrow = event.key === 'ArrowUp' || event.key === 'ArrowDown';
      const edge = arrow && event.shiftKey && !event.ctrlKey && !event.altKey && !event.metaKey && (() => {
        const caretAt = editor.selectionDirection === 'backward' ? editor.selectionStart : editor.selectionEnd;
        if (event.key === 'ArrowUp') return sameRow(editor, caretAt, 0);
        const end = shownText(editor.value).length;
        return caretAt > end || sameRow(editor, caretAt, end);
      })();
      const all = selectAllKey(event);
      if (event.key === 'Escape' || edge || all || selectBlockKey(event) != null) {
        event.preventDefault();
        const path = pathOf(item);
        send().then(() => {
          if (all) { selectAll(); return; }
          const found = item.isConnected ? item : itemAt(main(), path);
          if (found) select([found]);
        });
      }
      // Undo first keeps the block's text, as Logseq saves the block before it undoes, and
      // closes the editor.
      else if (which) { event.preventDefault(); undo(which, send()); }
      // A formatting key changes only the editor's text, which reaches Neovim when the
      // person leaves the block.
      else if (marker) {
        event.preventDefault();
        if (editor.readOnly) return;
        const next = formatted(editor.value, editor.selectionStart, editor.selectionEnd, marker);
        editor.value = next.value;
        editor.setSelectionRange(next.from, next.to);
        editor.rows = Math.max(1, editor.value.split('\n').length);
        // The completion menu asks again about the changed text, as after typing.
        menu.update();
      }
      else if (event.key === 'Tab') { event.preventDefault(); send(event.shiftKey ? 'outdent' : 'indent'); }
      // Mod+Enter moves the block to its next task state, with the text typed so far.
      else if (cycleKey(event)) { event.preventDefault(); send('cycle'); }
      // Mod+Up closes the block and Mod+Down opens it, with the text typed so far, as Logseq's
      // `collapse!` and `expand!` do while editing. The editor's text holds the block's
      // `collapsed::` line, so it tells the fold even where the view opened the block itself.
      // Mod+. zooms into the block and keeps editing it where the caret is, as Logseq's
      // `zoom-in!` does. Mod+, zooms out to the zoomed block's parent, or the page, and edits
      // the block that was zoomed at its end, as `zoom-out!` does. Nothing moves, so the text
      // is sent only when the editor moves to another block.
      else if (zoomKey(event)) {
        event.preventDefault();
        if (zoomKey(event) === 'in') zoomTo(item);
        else if (zoomed) {
          const was = zoomed;
          zoomTo(was.parentElement.closest('li'));
          if (was === item) {
            const end = shownText(editor.value).length;
            editor.setSelectionRange(end, end);
          } else send('text', editor.value, undefined, { item: was, caret: text => shownText(text).length });
        }
      }
      else if (foldKey(event) || toggleKey(event)) {
        event.preventDefault();
        // Mod+; opens a folded block and folds an open one, as Logseq's `toggle-collapse!` does.
        const which = foldKey(event) ?? (/^collapsed::[ \t]*true[ \t]*$/m.test(editor.value) ? 'expand' : 'collapse');
        const changes = which === 'collapse'
          ? hasChildren(item) && !/^collapsed::[ \t]*true[ \t]*$/m.test(editor.value)
          : /^collapsed::/m.test(editor.value);
        if (changes && !editor.readOnly) send(which);
      }
      // Mod+O follows the link nearest the caret and Mod+Shift+O opens it in the right
      // sidebar, as Logseq's `follow-link-under-cursor!` and `open-link-in-sidebar!` do. A web
      // address opens in a new tab at once. A page or block saves the block first, and then
      // the key clicks, or Shift-clicks, the link the redrawn block draws, so it opens as the
      // mouse opens it. The sidebar keeps the person editing, as in Logseq.
      else if (linkKey(event)) {
        event.preventDefault();
        const sidebar = linkKey(event) === 'sidebar';
        if (editor.readOnly || (sidebar && !hasSidebar())) return;
        const found = nearestLink(editor.value, editor.selectionStart, !sidebar);
        if (!found) return;
        if (found.link.kind === 'url') { window.open(found.link.name, '_blank', 'noopener'); return; }
        const caret = editor.selectionStart;
        send('text', editor.value, undefined, null, {}, saved => {
          if (!saved?.isConnected) return;
          const target = linkElement(saved, found);
          if (target) target.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, shiftKey: sidebar, view: window }));
          if (sidebar || !target) edit(saved, caret);
          if (!target) report(saved, 'no-link');
        });
      }
      else if ((event.key === 'ArrowUp' || event.key === 'ArrowDown') && moveKey(event)) {
        event.preventDefault();
        send(event.key === 'ArrowUp' ? 'move-up' : 'move-down');
      }
      // Up on the first row and Down on the last open the block above or below, at the same
      // column, as Logseq's `keydown-up-down-handler` does. A selection collapses first.
      else if ((event.key === 'ArrowUp' || event.key === 'ArrowDown')
        && !event.shiftKey && !event.ctrlKey && !event.altKey && !event.metaKey) {
        const up = event.key === 'ArrowUp';
        const { selectionStart: from, selectionEnd: to, value } = editor;
        if (from !== to) {
          event.preventDefault();
          editor.setSelectionRange(up ? from : to, up ? from : to);
          return;
        }
        // The last row is the last that Logseq shows, before the `id::` and `collapsed::` lines.
        const end = shownText(value).length;
        if (!(up ? sameRow(editor, from, 0) : from > end || sameRow(editor, from, end))) return;
        event.preventDefault();
        const target = beside(item, up);
        if (!target) {
          // The end is the end of the text Logseq shows, unless the caret is already past it.
          const at = up ? 0 : Math.max(from, end);
          editor.setSelectionRange(at, at);
          return;
        }
        const column = from - (from && value.lastIndexOf('\n', from - 1) + 1);
        // Logseq puts the caret on the last line of the block above, before the `id::` and
        // `collapsed::` lines its editor hides, or the first line of the block below.
        const caret = up
          ? text => {
            const body = shownText(text);
            const start = body.lastIndexOf('\n') + 1;
            return start + Math.min(column, body.length - start);
          }
          : text => Math.min(column, (text + '\n').indexOf('\n'));
        send('text', value, undefined, { item: target, caret });
      }
      // Backspace at the start and Delete at the end join blocks, as in Logseq. The end is
      // also before the `id::` and `collapsed::` lines Logseq's editor doesn't show.
      else if ((event.key === 'Backspace' || event.key === 'Delete') && !event.ctrlKey && !event.altKey
        && !event.metaKey && !event.shiftKey && editor.selectionStart === editor.selectionEnd
        && (event.key === 'Backspace' ? editor.selectionStart === 0
          : [editor.value.length, editor.value.replace(/(\n(id|collapsed)::[^\n]*)+\n*$/, '').length]
            .includes(editor.selectionStart))) {
        event.preventDefault();
        send(event.key === 'Backspace' ? 'backspace' : 'delete');
      }
      else if (event.key === 'Enter' && !event.shiftKey) {
        const { selectionStart: from, selectionEnd: to, value } = editor;
        // In a code fence, Enter adds a line, as in Logseq.
        if (inFence(value, from)) return;
        event.preventDefault();
        // On the zoomed block the new block is its first child, so it stays inside the zoom,
        // as Logseq's `block-self-alone-when-insert?` makes it.
        send('split', value.slice(0, from), value.slice(to), null, zoomed === item ? { child: true } : {});
      }
    });
    // Pasted Markdown blocks, or paragraphs split by blank lines, become blocks, as Logseq's
    // `paste-copied-text` makes them, and the block keeps its text, a selection included. Other
    // text, and a paste in a code fence, goes in at the caret. The tests match `list_item` and
    // `heading` in `blocks.rs`. HTML on the clipboard, such as a list copied from a web page,
    // is converted to Markdown and takes the plain text's place, as in Logseq; Markdown that
    // makes no blocks goes in at the caret.
    editor.addEventListener('paste', event => {
      if (inFence(editor.value, editor.selectionStart)) return;
      const plain = (event.clipboardData?.getData('text/plain') ?? '').replace(/\r\n/g, '\n');
      // Mod+Shift+V pastes the plain text at the caret, as Logseq's raw paste does. HTML copied
      // from this view, whose links lead back to it, is pasted as plain text too: its bullets
      // and links are the view's drawing, not the page's Markdown.
      const raw = rawPaste;
      rawPaste = false;
      if (raw) return;
      const html = event.clipboardData?.getData('text/html') ?? '';
      const own = html.includes(location.origin);
      const markdown = html.trim() && !own ? htmlMarkdown(html) : null;
      const text = markdown ?? plain;
      if (!text.trim()) return;
      if (/^[ \t]*(?:[-+*]|#+)(?:[ \t]|$)/m.test(text) || /\n{2,}/.test(text)) {
        event.preventDefault();
        send('paste', editor.value, text);
      } else if (markdown != null && markdown !== plain) {
        // `insertText` keeps the text field's own undo.
        event.preventDefault();
        if (!document.execCommand('insertText', false, markdown)) {
          editor.setRangeText(markdown, editor.selectionStart, editor.selectionEnd, 'end');
          editor.dispatchEvent(new Event('input'));
        }
      }
    });
    editor.addEventListener('input', () => {
      editor.rows = Math.max(1, editor.value.split('\n').length);
      menu.update();
    });
    // Leaving the block keeps its text, as Logseq saves a block when you leave it.
    // A blur because the window lost focus, such as to start dragging a file from the file
    // manager, keeps the box open, so the file can be dropped on it. The text waits for files
    // still on their way to `assets/`, so their links go in with it.
    // The command palette takes the focus without closing the block, so its command runs here.
    editor.addEventListener('blur', () => {
      if (!document.hasFocus()) return;
      menu.close();
      if (palette.open) return;
      adding.then(() => send());
    });
    // A pasted or dropped file goes into `assets/` and its link in at the caret, one file after
    // another, as Logseq's `upload-asset` writes them. The link reaches Neovim with the block's
    // text when the person leaves the block.
    let adding = Promise.resolve();
    const addFiles = files => {
      adding = adding.then(async () => {
        for (const file of files) {
          const query = `source=${encodeURIComponent(state.source)}&name=${encodeURIComponent(file.name)}`;
          const answer = await fetch('/_lsg/live/asset?' + query, {
            method: 'POST',
            cache: 'no-store',
            headers: { 'X-Lsg-Live-Token': state.token },
            body: file,
          }).then(response => (response.ok ? response.json() : null)).catch(() => null);
          if (!answer?.link) { report(item, 'asset'); return; }
          if (!editor.isConnected || editor.readOnly) { report(item, 'asset'); return; }
          const next = withLink(editor.value, editor.selectionStart, answer.link);
          editor.value = next.value;
          editor.setSelectionRange(next.caret, next.caret);
          editor.rows = Math.max(1, editor.value.split('\n').length);
        }
      });
    };
    // A paste takes the clipboard's files only when it holds no text and no HTML, as Logseq's
    // `editor-on-paste!` does; a screenshot has neither, and a file copied in a file manager
    // carries its name as text, which is pasted instead.
    editor.addEventListener('paste', event => {
      const data = event.clipboardData;
      if (!data?.files.length || data.getData('text/plain').trim() || data.getData('text/html').trim()) return;
      event.preventDefault();
      addFiles([...data.files]);
    });
    editor.addEventListener('dragover', event => {
      if (event.dataTransfer?.types.includes('Files')) event.preventDefault();
    });
    editor.addEventListener('drop', event => {
      if (!event.dataTransfer?.files.length) return;
      event.preventDefault();
      addFiles([...event.dataTransfer.files]);
    });
  };

  // Remove the selected blocks with their children in one edit, so Neovim records one undo
  // step, as Logseq's `delete-selection` does, and then edit the shown block above them at its
  // end, as Logseq's `delete-blocks!` does. The block above keeps its line.
  // Remove the selection now, inside a step of `busy`, and resolve to the block to edit next.
  const removeSelected = async () => {
    const items = selection.filter(item => item.isConnected && item.dataset.lsgLine);
    if (!items.length || state.version == null || !state.source) return null;
    const shown = shownBlocks();
    const aboveLine = shown[shown.indexOf(items[0]) - 1]?.dataset.lsgLine;
    const lines = items.map(item => Number(item.dataset.lsgLine));
    const body = JSON.stringify({
      source: state.source, line: lines[0], lines: lines.slice(1), version: state.version, content: '', action: 'remove',
    });
    const result = await ask('/_lsg/live/edit', { method: 'POST', body })
      .then(response => response.json())
      .catch(() => ({ result: 'refused' }));
    if (result.result !== 'landed') { report(items[0], result.result); return null; }
    select([]);
    await drawn(result.version);
    return aboveLine == null ? null : outline()?.querySelector(`li[data-lsg-line="${aboveLine}"]`) ?? null;
  };
  const removeSelection = () => {
    let next = null;
    busy = busy.then(async () => { next = await removeSelected(); }).catch(error => console.error(error));
    busy.then(() => { if (next) edit(next, Infinity); });
  };

  // The selected blocks still on the page and their lines, or null when nothing can be sent.
  const selectedLines = () => {
    const items = selection.filter(item => item.isConnected && item.dataset.lsgLine);
    if (!items.length || state.version == null || !state.source) return null;
    return { items, lines: items.map(item => Number(item.dataset.lsgLine)) };
  };

  // Tab, Shift+Tab and the move keys move the selected blocks in one edit, so Neovim records
  // one undo step, as Logseq's `on-tab` and `move-up-down` move the selection. The request
  // names the first and the last selected block; the server moves the first and each block
  // after it at its level, with their children, and stops at a shallower block. The moved
  // lines keep their order and distances, so the answer's new first line places the moved
  // blocks again, and a selected block outside the run leaves the selection.
  const shiftSelection = action => {
    busy = busy.then(async () => {
      const found = selectedLines();
      if (!found) return;
      const { items, lines } = found;
      const depth = item => { let count = 0; for (let up = item.parentElement?.closest('li'); up; up = up.parentElement?.closest('li')) count++; return count; };
      const top = depth(items[0]);
      const run = items.findIndex(item => depth(item) < top);
      const moving = run < 0 ? lines : lines.slice(0, run);
      const body = JSON.stringify({
        source: state.source, line: lines[0], last: lines[lines.length - 1], version: state.version, content: '', action,
      });
      const result = await ask('/_lsg/live/edit', { method: 'POST', body })
        .then(response => response.json())
        .catch(() => ({ result: 'refused' }));
      if (result.result !== 'landed') { report(items[0], result.result); return; }
      await drawn(result.version);
      const shift = (result.line ?? lines[0]) - lines[0];
      const moved = moving.map(line => outline()?.querySelector(`li[data-lsg-line="${line + shift}"]`));
      select(moved, grew);
      selection[0]?.scrollIntoView?.({ block: 'nearest' });
    }).catch(error => console.error(error));
  };

  // An edit of the selected blocks in one request, so Neovim records one undo step: `cycle`
  // for Mod+Enter, as Logseq's `cycle-todos!` does, where the server leaves a blank block as it
  // is, and the block menu's `card` and `number-list`. None of them moves a block, so the
  // selection finds its blocks again by path.
  // `more` adds fields to the request, such as the heading the heading row sets.
  const editSelected = (action, more = {}) => {
    busy = busy.then(async () => {
      const found = selectedLines();
      if (!found) return;
      const { items, lines } = found;
      const paths = items.map(pathOf);
      const body = JSON.stringify({
        source: state.source, line: lines[0], lines: lines.slice(1), version: state.version, content: '', action, ...more,
      });
      const result = await ask('/_lsg/live/edit', { method: 'POST', body })
        .then(response => response.json())
        .catch(() => ({ result: 'refused' }));
      if (result.result !== 'landed') { report(items[0], result.result); return; }
      await drawn(result.version);
      select(paths.map(path => itemAt(main(), path)), grew);
    }).catch(error => console.error(error));
  };
  const cycleSelection = () => editSelected('cycle');

  // A clipboard write started now, during the key press or click, with a promise of the text,
  // as Safari allows a write only then. `settle` gives the text or refuses it, and `written`
  // resolves once the clipboard holds it.
  const clipboardLater = () => {
    let settle;
    const text = new Promise((resolve, reject) => { settle = { resolve, reject }; });
    text.catch(() => {});
    const written = typeof ClipboardItem === 'function' && navigator.clipboard?.write
      ? navigator.clipboard.write([new ClipboardItem({ 'text/plain': text.then(value => new Blob([value], { type: 'text/plain' })) })])
      : text.then(value => navigator.clipboard.writeText(value));
    written.catch(() => {});
    return { settle, written };
  };

  // Mod+C copies the selected blocks with their children as a Markdown outline, as Logseq's
  // `copy-selection-blocks` does, and Mod+X then removes them as Backspace does, in the same
  // step of `busy`. The server writes the outline from the shown version. The clipboard write
  // starts during the key press with a promise of the text, as Safari allows only then, and a
  // refused write removes nothing.
  const copySelection = cut => {
    let next = null;
    const { settle, written } = clipboardLater();
    busy = busy.then(async () => {
      const found = selectedLines();
      if (!found) { settle.reject(new Error('nothing selected')); return; }
      const { items, lines } = found;
      const query = new URLSearchParams({
        source: state.source, line: String(lines[0]), version: String(state.version), lines: lines.slice(1).join(','),
      });
      const response = await ask('/_lsg/live/block?' + query);
      const answer = await response.json().catch(() => ({ result: 'refused' }));
      if (!response.ok) { settle.reject(new Error(answer.result)); report(items[0], answer.result); return; }
      settle.resolve(answer.text);
      try { await written; } catch { report(items[0], 'clipboard'); return; }
      if (cut) next = await removeSelected();
    }).catch(error => console.error(error));
    busy.then(() => { if (next) edit(next, Infinity); });
  };

  // Shift+click selects the shown blocks from where the selection started to the clicked block,
  // as Logseq's `highlight-selection-area!` does. With the editor open, the range starts at the
  // edited block once its text is sent.
  const selectTo = async target => {
    const editor = document.querySelector('.lsg-live-editor');
    let from = selection.length ? (grew === 'up' ? selection[selection.length - 1] : selection[0]) : target;
    if (editor) {
      const paths = [pathOf(editor.closest('li')), pathOf(target)];
      editor.blur();
      await busy;
      [from, target] = paths.map(path => itemAt(main(), path));
      if (!target) return;
      from ??= target;
    }
    const shown = shownBlocks();
    const [a, b] = [shown.indexOf(from), shown.indexOf(target)];
    if (a < 0 || b < 0) { select([target]); return; }
    select(shown.slice(Math.min(a, b), Math.max(a, b) + 1), b < a ? 'up' : 'down');
  };

  // A Shift+click on a block selects instead of selecting text, and keeps the editor's focus
  // until the click sends its text.
  document.addEventListener('mousedown', event => {
    const target = event.target;
    if (!event.shiftKey || event.button !== 0 || !(target instanceof Element) || state.version == null) return;
    if (target.closest('a,button,input,textarea,select,summary,.lsg-arrow,.lsg-renderer')) return;
    const item = target.closest('li[data-lsg-line]');
    if (item && outline()?.contains(item)) event.preventDefault();
  }, true);
  // Any other click clears the selection, as in Logseq, except a click in the block menu or
  // the command palette, whose items act on the selection.
  document.addEventListener('click', event => {
    if (event.target instanceof Element && event.target.closest('.lsg-live-block-menu,.lsg-live-palette,.lsg-live-export,.lsg-live-settings')) return;
    if (!event.shiftKey && selection.length) select([]);
  }, true);

  // Whether the key is Mod with `letter`, where Mod is Command on macOS and Ctrl elsewhere.
  const modLetter = (event, letter) => !event.altKey && !event.shiftKey
    && (mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey)
    && event.key.toLowerCase() === letter;

  // Mod+Shift+A outside every text field selects every shown block, with or without a
  // selection, as Logseq binds it in every state.
  document.addEventListener('keydown', event => {
    if (event.defaultPrevented || event.isComposing || !selectAllKey(event) || state.version == null || !state.source) return;
    const target = event.target;
    if (target instanceof Element && target.closest('input,textarea,select,[contenteditable]:not([contenteditable="false"])')) return;
    event.preventDefault();
    selectAll();
  });

  // The selection's keys, while the focus is outside every text field.
  document.addEventListener('keydown', event => {
    if (event.defaultPrevented || event.isComposing || !selection.length) return;
    const target = event.target;
    if (target instanceof Element && target.closest('input,textarea,select,[contenteditable]:not([contenteditable="false"])')) return;
    const arrow = event.key === 'ArrowUp' || event.key === 'ArrowDown';
    if (arrow && moveKey(event)) shiftSelection(event.key === 'ArrowUp' ? 'move-up' : 'move-down');
    else if (modLetter(event, 'c')) copySelection(false);
    else if (modLetter(event, 'x')) copySelection(true);
    else if (cycleKey(event)) cycleSelection();
    else if (selectBlockKey(event) != null) extend(selectBlockKey(event));
    else if (event.ctrlKey || event.altKey || event.metaKey) return;
    else if (event.key === 'Tab') shiftSelection(event.shiftKey ? 'outdent' : 'indent');
    else if (event.shiftKey && arrow) extend(event.key === 'ArrowUp');
    else if (event.shiftKey) return;
    else if (event.key === 'Escape') select([]);
    // Enter edits the last selected block at its end, as Logseq's `open-selected-block!` does.
    else if (event.key === 'Enter') {
      const last = selection[selection.length - 1];
      select([]);
      edit(last, Infinity);
    }
    else if (event.key === 'Backspace' || event.key === 'Delete') removeSelection();
    else return;
    event.preventDefault();
  });

  // Fold or unfold the blocks `choose` gives, once the edit on its way has landed, in one
  // request, so Neovim records one undo step, as Logseq's `set-blocks-collapsed!` saves the
  // folds in one transaction.
  const foldBlocks = (choose, collapsed) => {
    busy = busy.then(async () => {
      const items = choose().filter(item => item.isConnected && item.dataset.lsgLine);
      if (!items.length || state.version == null || !state.source) return;
      const lines = items.map(item => Number(item.dataset.lsgLine));
      const body = JSON.stringify({ source: state.source, line: lines[0], lines: lines.slice(1), version: state.version, collapsed });
      const result = await ask('/_lsg/live/fold', { method: 'POST', body })
        .then(response => response.json())
        .catch(() => ({ result: 'refused' }));
      // A page no editor has open changes nothing, as for a click on an arrow.
      if (result.result === 'closed') return;
      if (result.result !== 'landed') { report(items[0], result.result); return; }
      await drawn(result.version);
    }).catch(error => console.error(error));
  };
  // Whether the file closes a block: a block the view opened around Neovim's cursor is still
  // closed there. The fold keys read the page as the file has it, as Logseq reads its database.
  const closedInFile = item => closed(item) || item.dataset.lsgRevealed === 'true';
  // The blocks inside no block the file closes, in page order.
  const shownInFile = () => ownBlocks().filter(item => {
    for (let above = item.parentElement?.closest('li'); above; above = above.parentElement?.closest('li')) {
      if (closedInFile(above)) return false;
    }
    return true;
  });
  const depthOf = item => {
    let count = 0;
    for (let up = item.parentElement?.closest('li'); up; up = up.parentElement?.closest('li')) count++;
    return count;
  };
  // The blocks at the deepest (`deepest`) or the shallowest level among `items`.
  const atLevel = (items, deepest) => {
    const depths = items.map(depthOf);
    const level = deepest ? Math.max(...depths) : Math.min(...depths);
    return items.filter((_, index) => depths[index] === level);
  };
  const ownBlocks = () => [...outline()?.querySelectorAll('li[data-lsg-line]') ?? []];
  // Mod+Up and Mod+Down on the selected blocks, or with nothing selected one level of the
  // page, as Logseq's `collapse!` and `expand!` do. Mod+Up closes the deepest open blocks
  // with children that a person can see, so each press closes one more level; Logseq picks
  // closed blocks too, and then stops closing.
  const foldLevel = which => foldBlocks(() => {
    if (which === 'collapse') {
      const open = (selection.length ? selection : shownInFile()).filter(item => hasChildren(item) && !closedInFile(item));
      return selection.length || !open.length ? open : atLevel(open, true);
    }
    const shut = (selection.length ? selection : ownBlocks()).filter(closedInFile);
    return selection.length || !shut.length ? shut : atLevel(shut, false);
  }, which === 'collapse');
  // Mod+; on the selected blocks: the first one's fold in the file decides, so a folded first
  // block opens them all and an open one folds each that has children, as Logseq's
  // `toggle-collapse!` does. With nothing selected it does nothing, as in Logseq.
  const toggleSelection = () => {
    if (!selection.length) return;
    if (closedInFile(selection[0])) foldBlocks(() => selection.filter(closedInFile), false);
    else foldBlocks(() => selection.filter(item => hasChildren(item) && !closedInFile(item)), true);
  };
  // `t o` opens every closed block of the page when any is closed, and otherwise closes
  // every block with children, as Logseq's `toggle-open!` does.
  const toggleOpen = () => {
    const shut = ownBlocks().filter(closedInFile);
    if (shut.length) foldBlocks(() => ownBlocks().filter(closedInFile), false);
    else foldBlocks(() => ownBlocks().filter(hasChildren), true);
  };
  // The fold keys, while the focus is outside every text field. `t` then `o` within a second
  // is Logseq's `t o`, read as the site's own `t` keys are read.
  let pressedT = 0;
  document.addEventListener('keydown', event => {
    // A key another script took ends the sequence too.
    if (event.defaultPrevented || event.isComposing || state.version == null || !state.source) { pressedT = 0; return; }
    const target = event.target;
    if (target instanceof Element && target.closest('input,textarea,select,[contenteditable]:not([contenteditable="false"])')) {
      pressedT = 0;
      return;
    }
    const which = foldKey(event);
    if (which) {
      event.preventDefault();
      foldLevel(which);
      return;
    }
    if (toggleKey(event)) {
      event.preventDefault();
      toggleSelection();
      return;
    }
    if (event.ctrlKey || event.altKey || event.metaKey || event.shiftKey) { pressedT = 0; return; }
    const key = event.key.toLowerCase();
    if (key === 'o' && pressedT && Date.now() - pressedT <= 1000) {
      pressedT = 0;
      event.preventDefault();
      toggleOpen();
      return;
    }
    // A `t` right after a `t` is the site's `t t`, not the start of `t o`.
    pressedT = key === 't' && !(pressedT && Date.now() - pressedT <= 1000) ? Date.now() : 0;
  });

  // Copy block ref and Copy block embed: `lsg lsp` writes an `id::` line on each selected block
  // that has none, in one edit, and answers with the text Logseq copies: for `reference`, the
  // block menu's `((id))`, as `copy-block-ref!` copies it; for `references`, the selection
  // menu's outline of references, as `copy-block-refs` copies it; for `embeds`, one embed per
  // block. The ids are written before the copy, as Logseq writes them, so a refused clipboard
  // leaves them written.
  const copyReferences = action => {
    const { settle, written } = clipboardLater();
    busy = busy.then(async () => {
      const found = selectedLines();
      if (!found) { settle.reject(new Error('nothing selected')); return; }
      const { items, lines } = found;
      const paths = items.map(pathOf);
      const body = JSON.stringify({
        source: state.source, line: lines[0], lines: lines.slice(1), version: state.version, content: '', action,
      });
      const result = await ask('/_lsg/live/edit', { method: 'POST', body })
        .then(response => response.json())
        .catch(() => ({ result: 'refused' }));
      if (result.result !== 'landed' || typeof result.text !== 'string') {
        settle.reject(new Error(result.result));
        report(items[0], result.result);
        return;
      }
      settle.resolve(result.text);
      try { await written; } catch { report(items[0], 'clipboard'); }
      await drawn(result.version);
      select(paths.map(path => itemAt(main(), path)), grew);
    }).catch(error => console.error(error));
  };

  // A file at `address` as a `data:` address, for an SVG image, which loads nothing itself.
  const dataAddress = async address => {
    const response = await fetch(address);
    if (!response.ok) throw new Error(String(response.status));
    const blob = await response.blob();
    return new Promise((resolve, reject) => {
      const reader = new FileReader();
      reader.onload = () => resolve(reader.result);
      reader.onerror = reject;
      reader.readAsDataURL(blob);
    });
  };
  // The page's `@font-face` rules for the font families in `families`, with each font file
  // written in, so the image draws the page's fonts, such as a garden theme's web font. A
  // style sheet from another site hides its rules from the page's script, so its text is
  // fetched and read instead. A font that can't be read is left for the next font in the list.
  const fontFaces = async families => {
    const found = [];
    const visit = async (sheet, depth = 0) => {
      if (depth > 4) return;
      let rules = null;
      try { rules = sheet.cssRules; } catch { /* from another site */ }
      if (rules) {
        for (const rule of rules) {
          if (rule instanceof CSSImportRule && rule.styleSheet) await visit(rule.styleSheet, depth + 1);
          else if (rule instanceof CSSFontFaceRule) found.push([rule.cssText, sheet.href || location.href]);
        }
        return;
      }
      if (!sheet.href) return;
      const text = await fetch(sheet.href).then(response => (response.ok ? response.text() : '')).catch(() => '');
      for (const [rule] of text.matchAll(/@font-face\s*{[^}]*}/g)) found.push([rule, sheet.href]);
      for (const [, address] of text.matchAll(/@import\s+(?:url\()?["']?([^"')\s;]+)/g)) {
        const css = await fetch(new URL(address, sheet.href)).then(response => (response.ok ? response.text() : '')).catch(() => '');
        for (const [rule] of css.matchAll(/@font-face\s*{[^}]*}/g)) found.push([rule, new URL(address, sheet.href).href]);
      }
    };
    for (const sheet of document.styleSheets) await visit(sheet);
    const wanted = found.filter(([rule]) => {
      const family = /font-family\s*:\s*["']?([^"';]+?)["']?\s*(;|})/.exec(rule)?.[1]?.toLowerCase();
      return family && families.has(family);
    });
    return Promise.all(wanted.map(async ([rule, base]) => {
      let written = rule;
      for (const [whole, address] of rule.matchAll(/url\(\s*["']?([^"')]+)["']?\s*\)/g)) {
        if (address.startsWith('data:')) continue;
        const inlined = await dataAddress(new URL(address, base)).catch(() => null);
        written = written.replace(whole, inlined ? `url("${inlined}")` : 'url("")');
      }
      return written;
    }));
  };

  // A picture of a block and its children as the page draws them, for the export dialog's
  // PNG, as Logseq's `get-image-blob` draws one with `html2canvas` at scale 1. The browser
  // draws it: a copy of the block, with each element's computed style written onto it, goes
  // inside an SVG `foreignObject`, which a canvas draws and saves as PNG. An SVG image loads
  // nothing, so each picture and font the block uses is written in as a `data:` address, and a
  // picture the browser can't read, such as one from a site that doesn't allow it, is left out. The live view's highlights are left out of the copy.
  const blockImage = async (block, transparent) => {
    // The live view's marks, the selection and the block under Neovim's cursor, come off the
    // page while its styles are read, and go back before anything waits.
    const marked = [block, ...block.querySelectorAll('*')]
      .flatMap(node => ['selected', 'block-highlight'].filter(name => node.classList.contains(name)).map(name => [node, name]));
    for (const [node, name] of marked) node.classList.remove(name);
    const rect = block.getBoundingClientRect();
    const width = Math.max(1, Math.ceil(rect.width));
    const height = Math.max(1, Math.ceil(rect.height));
    const copy = block.cloneNode(true);
    const rules = [];
    const declarations = style => Array.from(style, name => `${name}:${style.getPropertyValue(name)}`).join(';');
    const families = new Set();
    try {
      const from = [block, ...block.querySelectorAll('*')];
      const to = [copy, ...copy.querySelectorAll('*')];
      from.forEach((node, index) => {
        const target = to[index];
        target.removeAttribute('class');
        target.removeAttribute('id');
        const style = getComputedStyle(node);
        target.style.cssText = declarations(style);
        for (const family of style.fontFamily.split(',')) families.add(family.trim().replace(/^["']|["']$/g, '').toLowerCase());
        if (node instanceof HTMLInputElement) target.toggleAttribute('checked', node.checked);
        for (const pseudo of ['::before', '::after']) {
          const style = getComputedStyle(node, pseudo);
          if (['none', 'normal', ''].includes(style.getPropertyValue('content'))) continue;
          target.classList.add(`lsg-png-${index}`);
          rules.push(`.lsg-png-${index}${pseudo}{${declarations(style)}}`);
        }
      });
    } finally {
      for (const [node, name] of marked) node.classList.add(name);
    }
    copy.style.margin = '0';
    await Promise.all(Array.from(copy.querySelectorAll('img'), async image => {
      try {
        if (!image.getAttribute('src')) throw new Error('no picture');
        image.src = await dataAddress(image.src);
        image.removeAttribute('srcset');
      } catch { image.remove(); }
    }));
    const faces = await fontFaces(families);
    rules.unshift(...faces);
    const holder = document.createElement('div');
    holder.setAttribute('xmlns', 'http://www.w3.org/1999/xhtml');
    holder.append(Object.assign(document.createElement('style'), { textContent: rules.join('') }), copy);
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><foreignObject x="0" y="0" width="100%" height="100%">${new XMLSerializer().serializeToString(holder)}</foreignObject></svg>`;
    const picture = new Image(width, height);
    picture.src = 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg);
    await picture.decode();
    const canvas = Object.assign(document.createElement('canvas'), { width, height });
    const context = canvas.getContext('2d');
    const background = getComputedStyle(document.documentElement).getPropertyValue('--lsg-background').trim() || '#fff';
    const draw = () => {
      context.clearRect(0, 0, width, height);
      if (!transparent) {
        context.fillStyle = background;
        context.fillRect(0, 0, width, height);
      }
      context.drawImage(picture, 0, 0, width, height);
      return canvas.toDataURL();
    };
    // The browser loads an SVG image's fonts after the image itself, and draws its text blank
    // until they load, so the canvas draws the image again until three drawings in a row match,
    // and for at least half a second when the image carries fonts.
    let last = draw();
    for (let same = 0, tries = 0; (same < 2 || (faces.length && tries < 5)) && tries < 30; tries++) {
      await new Promise(resolve => setTimeout(resolve, 100));
      const now = draw();
      same = now === last ? same + 1 : 0;
      last = now;
    }
    return new Promise((resolve, reject) => {
      canvas.toBlob(blob => (blob ? resolve(blob) : reject(new Error('no image'))), 'image/png');
    });
  };

  // Copy / Export as..: Logseq 0.10.15's export dialog, `export-blocks`, for the selected
  // blocks. `lsg lsp` writes each result, as Logseq's exporters write it, from the version the
  // dialog opened on. The indentation style and the remove options are kept for next time, as
  // Logseq keeps them in its storage; the newline and level options last as long as the page.
  // From a block's bullet menu, the dialog also draws the block as a PNG image, which Logseq
  // offers for one block and not for a selection.
  const exportChoices = { format: 'text', newline: false, level: 'all' };
  const stored = (key, fallback) => { try { return localStorage.getItem(key) ?? fallback; } catch { return fallback; } };
  const store = (key, value) => { try { localStorage.setItem(key, value); } catch { /* kept for this page only */ } };
  let exportDialog = null;
  let exportReturn = null;
  // Close the dialog and give the focus back to where it was when the dialog opened.
  const closeExport = () => {
    if (!exportDialog) return;
    const preview = exportDialog.querySelector('.lsg-live-export-preview');
    if (preview?.src) URL.revokeObjectURL(preview.src);
    exportDialog.remove();
    exportDialog = null;
    if (exportReturn?.isConnected) exportReturn.focus?.();
    exportReturn = null;
  };
  const openExport = kind => {
    const found = selectedLines();
    if (!found) return;
    closeExport();
    exportReturn = document.activeElement instanceof HTMLElement && document.activeElement !== document.body ? document.activeElement : null;
    const { items, lines } = found;
    const at = { source: state.source, version: state.version, lines };
    // The dialog opens on Text, as Logseq's `export-blocks` does.
    exportChoices.format = 'text';
    let indent = stored('lsg-live-export-indent', 'dashes');
    const removed = new Set(stored('lsg-live-export-remove', '').split(',').filter(Boolean));
    const box = Object.assign(document.createElement('div'), { className: 'lsg-live-export' });
    box.setAttribute('role', 'dialog');
    box.setAttribute('aria-label', 'Copy / Export as..');
    const element = (tag, props = {}, ...children) => {
      const node = Object.assign(document.createElement(tag), props);
      node.append(...children);
      return node;
    };
    const close = element('button', { type: 'button', className: 'lsg-live-export-close', textContent: '×', title: 'Close' });
    close.setAttribute('aria-label', 'Close');
    close.addEventListener('click', closeExport);
    const formats = element('div', { className: 'lsg-live-export-formats' });
    const output = element('textarea', { className: 'lsg-live-export-output', readOnly: true });
    output.setAttribute('aria-label', 'Result');
    const preview = element('img', { className: 'lsg-live-export-preview', alt: 'export preview', hidden: true });
    // Transparent background starts unchecked each time, as Logseq's does.
    const clear = element('input', { type: 'checkbox' });
    const png = element('label', { className: 'lsg-live-export-option', hidden: true }, 'Transparent background ', clear);
    clear.addEventListener('change', () => update());
    const status = element('p', { className: 'lsg-live-result' });
    status.setAttribute('role', 'status');
    // An option, shown only for the formats Logseq shows it for.
    const shown = [];
    const only = (node, formatsShown) => { shown.push([node, formatsShown]); return node; };
    const checkbox = (label, checked, change, formatsShown) => {
      const input = element('input', { type: 'checkbox', checked });
      input.addEventListener('change', () => { change(input.checked); update(); });
      return only(element('label', { className: 'lsg-live-export-option' }, input, ' ' + label), formatsShown);
    };
    const removeBox = (key, label, formatsShown) => checkbox(label, removed.has(key), checked => {
      if (checked) removed.add(key); else removed.delete(key);
      store('lsg-live-export-remove', [...removed].join(','));
    }, formatsShown);
    const select = (values, value, change) => {
      const input = element('select');
      for (const option of values) input.append(element('option', { value: option, textContent: option, selected: option === value }));
      input.addEventListener('change', () => { change(input.value); update(); });
      return input;
    };
    const all = ['text', 'opml', 'html'];
    const options = element('div', { className: 'lsg-live-export-options' },
      only(element('label', { className: 'lsg-live-export-option' }, 'Indentation style: ',
        select(['dashes', 'spaces', 'no-indent'], indent, value => { indent = value; store('lsg-live-export-indent', value); })), ['text']),
      element('div', {},
        removeBox('page-ref', '[[text]] -> text', all),
        removeBox('emphasis', 'remove emphasis', all),
        removeBox('tag', 'remove #tags', all)),
      element('div', {},
        checkbox('newline after block', exportChoices.newline, checked => { exportChoices.newline = checked; }, ['text']),
        removeBox('property', 'remove properties', ['text'])),
      only(element('label', { className: 'lsg-live-export-option' }, 'level <= ',
        select(['all', ...Array.from({ length: 9 }, (_, n) => String(n + 1))], exportChoices.level, value => { exportChoices.level = value; })), all));
    const copy = element('button', { type: 'button', textContent: 'Copy to clipboard' });
    const save = element('button', { type: 'button', textContent: 'Save to file' });
    const actions = element('div', { className: 'lsg-live-export-actions' }, copy, save);
    let result = null;
    let asked = 0;
    // Ask for the result of the chosen format and options; a later answer replaces an earlier one.
    const update = async () => {
      const format = exportChoices.format;
      for (const button of formats.children) button.setAttribute('aria-pressed', String(button.dataset.format === format));
      for (const [node, formatsShown] of shown) node.style.visibility = formatsShown.includes(format) ? 'visible' : 'hidden';
      const mine = ++asked;
      const image = format === 'png';
      output.hidden = image;
      options.hidden = image;
      preview.hidden = !image;
      png.hidden = !image;
      if (image) {
        result = null;
        actions.hidden = true;
        // Logseq hides the preview and shows that it is drawing until the image is ready.
        preview.style.visibility = 'hidden';
        status.textContent = 'Drawing…';
        const gone = !items[0].isConnected || state.version !== at.version;
        const blob = gone ? null : await blockImage(items[0], clear.checked).catch(() => null);
        if (mine !== asked || !box.isConnected) return;
        copy.textContent = 'Copy to clipboard';
        if (preview.src) URL.revokeObjectURL(preview.src);
        preview.removeAttribute('src');
        if (!blob) { status.textContent = gone ? 'The blocks changed in Neovim. Open Copy / Export as.. again.' : reasons.image; return; }
        result = { blob, format };
        preview.src = URL.createObjectURL(blob);
        preview.style.visibility = '';
        status.textContent = '';
        actions.hidden = false;
        return;
      }
      const remove = [...removed].filter(key => key !== 'property' || format === 'text');
      const query = new URLSearchParams({
        source: at.source, line: String(at.lines[0]), version: String(at.version), lines: at.lines.slice(1).join(','),
        format, indent: format === 'text' ? indent : 'dashes', remove: remove.join(','),
        newline: String(format === 'text' && exportChoices.newline), level: exportChoices.level,
      });
      const response = await ask('/_lsg/live/export?' + query).catch(() => null);
      const answer = await response?.json().catch(() => null);
      if (mine !== asked || !box.isConnected) return;
      copy.textContent = 'Copy to clipboard';
      if (response?.ok && typeof answer?.text === 'string') {
        result = { text: answer.text, format };
        output.value = answer.text;
        status.textContent = '';
        actions.hidden = false;
      } else {
        result = null;
        output.value = '';
        status.textContent = answer?.result === 'stale'
          ? 'The blocks changed in Neovim. Open Copy / Export as.. again.'
          : reasons[answer?.result] ?? 'lsg could not write the blocks: ' + (answer?.result ?? 'no answer');
        actions.hidden = true;
      }
    };
    const kinds = [['text', 'Text'], ['opml', 'OPML'], ['html', 'HTML']];
    if (kind === 'block') kinds.push(['png', 'PNG']);
    for (const [format, label] of kinds) {
      const button = element('button', { type: 'button', textContent: label });
      button.dataset.format = format;
      // PNG starts on the page's background each time it is chosen, as Logseq's does.
      button.addEventListener('click', () => { if (format === 'png') clear.checked = false; exportChoices.format = format; update(); });
      formats.append(button);
    }
    // Logseq's `copy-to-clipboard!` puts HTML on the clipboard as HTML as well as text.
    copy.addEventListener('click', async () => {
      if (!result) return;
      const { text, format } = result;
      try {
        if (format === 'png') await navigator.clipboard.write([new ClipboardItem({ 'image/png': result.blob })]);
        else if (format === 'html' && typeof ClipboardItem === 'function' && navigator.clipboard?.write) {
          await navigator.clipboard.write([new ClipboardItem({
            'text/plain': new Blob([text], { type: 'text/plain' }),
            'text/html': new Blob([text], { type: 'text/html' }),
          })]);
        } else await navigator.clipboard.writeText(text);
        copy.textContent = 'Copied to clipboard!';
      } catch { status.textContent = reasons.clipboard; }
    });
    save.addEventListener('click', () => {
      if (!result) return;
      const extension = result.format === 'text' ? 'txt' : result.format;
      const link = element('a', { href: URL.createObjectURL(result.blob ?? new Blob([result.text])), download: `logseq_${new Date().toISOString().replace(/[-:]|\.\d+/g, '')}.${extension}` });
      link.click();
      setTimeout(() => URL.revokeObjectURL(link.href), 1000);
    });
    box.append(close, formats, output, preview, options, png, status, actions);
    box.addEventListener('keydown', event => {
      // The page's own keys, such as the selection's, wait while the dialog is open.
      event.stopPropagation();
      if (event.key === 'Escape') { event.preventDefault(); closeExport(); }
      // Tab stays inside the dialog, so the page's keys can't act on the selection behind it.
      else if (event.key === 'Tab') {
        const stops = [...box.querySelectorAll('button,select,input,textarea')].filter(node => !node.closest('[hidden]') && getComputedStyle(node).visibility !== 'hidden');
        const at = stops.indexOf(document.activeElement);
        const next = event.shiftKey ? (at <= 0 ? stops.length - 1 : at - 1) : (at + 1) % stops.length;
        event.preventDefault();
        stops[next]?.focus();
      }
    });
    box.addEventListener('focusout', event => {
      if (event.relatedTarget instanceof Node && !box.contains(event.relatedTarget)) closeExport();
    });
    document.body.append(box);
    exportDialog = box;
    formats.firstElementChild.focus();
    update();
  };
  document.addEventListener('mousedown', event => {
    if (exportDialog && !(event.target instanceof Element && exportDialog.contains(event.target))) closeExport();
  });

  // A plugin's settings form, as Logseq 0.10.15's plugin settings panel draws it: a row for
  // each item of the plugin's schema, with its key and title. `string` and `number` items get a
  // text box, or the input `inputAs` names, `boolean` a switch, `enum` a list, radio buttons or
  // checkboxes as `enumPicker` says, `object` its value as JSON and where its file is, and
  // `heading` a heading. Each change saves the key at once, a text box's after a second without
  // typing, as Logseq's does, and the form follows changes from other tabs and programs.
  // https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/plugins_settings.cljs
  let settingsDialog = null;
  const closeSettings = () => {
    if (!settingsDialog) return;
    const { box, stop, flush, returnTo } = settingsDialog;
    settingsDialog = null;
    flush();
    stop();
    box.remove();
    if (returnTo?.isConnected) returnTo.focus?.();
  };
  const openSettings = id => {
    const form = window.logseqGardenerLiveHost?.settingsForm?.(id);
    if (!form) return;
    const returnTo = document.activeElement instanceof HTMLElement && document.activeElement !== document.body ? document.activeElement : null;
    closeSettings();
    const element = (tag, props = {}, ...children) => {
      const node = Object.assign(document.createElement(tag), props);
      node.append(...children);
      return node;
    };
    const file = `~/.logseq/settings/${id}.json`;
    const box = element('div', { className: 'lsg-live-settings' });
    box.setAttribute('role', 'dialog');
    box.setAttribute('aria-label', 'Settings: ' + id);
    box.dataset.lsgPlugin = id;
    const close = element('button', { type: 'button', className: 'lsg-live-export-close', textContent: '×', title: 'Close' });
    close.setAttribute('aria-label', 'Close');
    close.addEventListener('click', closeSettings);
    box.append(close, element('h1', { textContent: id }));
    // A failed save shows as an error notice that names the key.
    const reasons = { unreadable: 'the settings file holds no JSON object', refused: 'lsg lsp refused the change' };
    const save = (key, value) => form.save(key, value).then(result => {
      if (!result?.saved) showMsg(`${id}: couldn't save ${key}, because ${reasons[result?.reason] ?? reasons.refused}. Its settings file is ${file}.`, 'error');
    });
    // Each text box's waiting save, by key, sent when the form closes.
    const waiting = new Map();
    const later = (key, value) => {
      clearTimeout(waiting.get(key)?.timer);
      waiting.set(key, { value, timer: setTimeout(() => { waiting.delete(key); save(key, value); }, 1000) });
    };
    const flush = () => {
      for (const [key, { value, timer }] of waiting) { clearTimeout(timer); save(key, value); }
      waiting.clear();
    };
    // Each row's way of showing a new value, by key, for a change made elsewhere.
    const shows = new Map();
    const head = item => element('h2', {}, element('code', { textContent: String(item.key ?? '') }), ' › ', element('strong', { textContent: String(item.title ?? '') }));
    // Each description is Markdown, drawn as cleaned HTML, as Logseq's panel draws it.
    const describe = item => element('div', { className: 'lsg-live-settings-description' }, form.describe(item.description));
    const schema = form.schema.filter(item => item && typeof item === 'object');
    const settings = form.settings();
    if (!schema.length) box.append(element('p', { className: 'lsg-live-settings-none', textContent: 'No Settings Schema!' }));
    else box.append(element('p', { className: 'lsg-live-settings-file', textContent: 'Settings file: ' }, element('code', { textContent: file })));
    for (const item of schema) {
      const key = String(item.key ?? '');
      const value = settings[key];
      const row = element('div', { className: 'lsg-live-settings-item' });
      row.dataset.key = key;
      row.dataset.type = String(item.type ?? '');
      if (item.type === 'string' || item.type === 'number') {
        // Logseq saves what the box holds, as text, whatever the item's type.
        const kind = String(item.inputAs ?? item.type).toLowerCase();
        const input = kind === 'textarea' ? element('textarea') : element('input', { type: kind === 'string' ? 'text' : kind });
        input.value = value ?? item.default ?? '';
        input.addEventListener('input', () => later(key, input.value));
        row.append(head(item), element('label', {}, describe(item), input));
        shows.set(key, now => { if (document.activeElement !== input && !waiting.has(key)) input.value = now ?? item.default ?? ''; });
      } else if (item.type === 'boolean') {
        const input = element('input', { type: 'checkbox', checked: typeof value === 'boolean' ? value : Boolean(item.default) });
        input.setAttribute('role', 'switch');
        input.addEventListener('change', () => save(key, input.checked));
        row.append(head(item), element('label', {}, input, describe(item)));
        shows.set(key, now => { input.checked = typeof now === 'boolean' ? now : Boolean(item.default); });
      } else if (item.type === 'enum') {
        const choices = (Array.isArray(item.enumChoices) ? item.enumChoices : []).map(String);
        const chosen = now => new Set([now ?? item.default].flat().map(String));
        const picker = item.enumPicker === 'radio' || item.enumPicker === 'checkbox' ? item.enumPicker : 'select';
        let controls;
        if (picker === 'select') {
          const select = element('select', {}, ...choices.map(choice => element('option', { value: choice, textContent: choice })));
          select.addEventListener('change', () => save(key, select.value));
          controls = [select];
          shows.set(key, now => { const set = chosen(now); for (const option of select.options) option.selected = set.has(option.value); });
          row.append(head(item), element('label', {}, describe(item), select));
        } else {
          const name = `lsg-settings-${id}-${key}`;
          controls = choices.map(choice => element('input', { type: picker, name, value: choice }));
          // Checkboxes save the list of checked choices, radio buttons the one chosen.
          for (const input of controls) input.addEventListener('change', () => save(key, picker === 'radio' ? input.value : controls.filter(box => box.checked).map(box => box.value)));
          shows.set(key, now => { const set = chosen(now); for (const input of controls) input.checked = set.has(input.value); });
          row.append(head(item), element('div', {}, describe(item), ...controls.map(input => element('label', {}, input, ' ' + input.value))));
        }
        shows.get(key)(value);
      } else if (item.type === 'object') {
        // The browser can't open the file, so the form shows the value and where the file is.
        const json = element('pre', { className: 'lsg-live-settings-json' });
        shows.set(key, now => { json.textContent = JSON.stringify(now ?? item.default ?? null, null, 2); });
        shows.get(key)(value);
        row.append(head(item), describe(item), json, element('p', { textContent: 'Edit it in ' }, element('code', { textContent: file })));
      } else if (item.type === 'heading') {
        row.append(element('h2', { textContent: String(item.title ?? '') }), describe(item));
      } else {
        row.append(element('p', { textContent: '#Not Handled#' + key }));
      }
      box.append(row);
    }
    const stop = form.listen(now => { for (const [key, show] of shows) show(now[key]); });
    box.addEventListener('keydown', event => {
      // The page's own keys wait while the form is open, as Logseq's inputs stop them.
      event.stopPropagation();
      if (event.key === 'Escape') { event.preventDefault(); closeSettings(); }
      else if (event.key === 'Tab') {
        const stops = [...box.querySelectorAll('button,select,input,textarea')];
        const at = stops.indexOf(document.activeElement);
        const next = event.shiftKey ? (at <= 0 ? stops.length - 1 : at - 1) : (at + 1) % stops.length;
        event.preventDefault();
        stops[next]?.focus();
      }
    });
    document.body.append(box);
    settingsDialog = { id, box, stop, flush, returnTo };
    (box.querySelector('input,select,textarea') ?? close).focus();
  };
  document.addEventListener('mousedown', event => {
    if (settingsDialog && !(event.target instanceof Element && (settingsDialog.box.contains(event.target) || event.target.closest('.lsg-live-notices')))) closeSettings();
  });
  // The plugin host offers these to plugins as host.showSettingsUI and host.hideSettingsUI.
  Object.assign(state, {
    showSettings: openSettings,
    hideSettings: id => { if (settingsDialog?.id === id) closeSettings(); },
  });

  // Expand all and Collapse all: each selected block and the blocks of the page's own outline
  // under it, in one fold request, as Logseq's `expand-all!` and `collapse-all!` do. Collapse
  // all closes the open ones with children, and Expand all opens the closed ones, reading a
  // block the view opened around Neovim's cursor as closed, as the fold keys do.
  const foldAll = collapsed => foldBlocks(() => {
    const under = new Set(selection.flatMap(item => (item.isConnected ? own(item) : [])));
    return [...under].filter(item => (collapsed ? hasChildren(item) && !closedInFile(item) : closedInFile(item)));
  }, collapsed);

  // A key as the menu shows it: Mod is ⌘ on macOS and Ctrl elsewhere.
  const keyLabel = key => key.replace('Mod+', mac ? '⌘' : 'Ctrl+');
  // A block's own bullet, which the site's outline script puts inside the fold's summary when
  // the block has children.
  const bulletOf = item => item.querySelector(':scope > .bullet, :scope > details > summary > .bullet');
  // Whether the page has the site's right sidebar, which opens on a wide window only.
  const hasSidebar = () => document.querySelector('[data-lsg-right-toggle]') != null
    && (window.matchMedia?.('(min-width: 640px)').matches ?? true);

  // The items of Logseq 0.10.15's block menu, `block-context-menu-content`, for a right-click
  // on a bullet, or of its selection menu, `custom-context-menu-content`, in Logseq's order and
  // with its labels. `null` draws a line between groups. Each item acts on the selection. A
  // plugin's items go at the end of the block menu, where Logseq draws them.
  const menuItems = kind => {
    const copyRefs = { label: 'Copy block ref', run: () => copyReferences(kind === 'selection' ? 'references' : 'reference') };
    const copyEmbeds = { label: 'Copy block embed', run: () => copyReferences('embeds') };
    const copyAs = { label: 'Copy / Export as..', run: () => openExport(kind) };
    const cut = { label: 'Cut', key: 'Mod+X', run: () => copySelection(true) };
    const remove = { label: 'Delete selected blocks', key: 'Backspace', run: removeSelection };
    const card = { label: 'Make a Flashcard', run: () => editSelected('card') };
    // Logseq's `block-template`: the item turns into its form, and the menu stays open.
    const template = { label: 'Make a Template', form: templateForm };
    const numbers = { label: 'Toggle number list', run: () => editSelected('number-list') };
    const expand = { label: 'Expand all', run: () => foldAll(false) };
    const collapse = { label: 'Collapse all', run: () => foldAll(true) };
    if (kind === 'selection') {
      return [cut, remove, { label: 'Copy', key: 'Mod+C', run: () => copySelection(false) }, copyAs, copyRefs, copyEmbeds, null,
        card, numbers, { label: 'Rotate the TODO state', key: 'Mod+Enter', run: cycleSelection }, null,
        expand, collapse];
    }
    const sidebar = hasSidebar() ? [{
      label: 'Open in sidebar',
      key: 'Shift+click',
      // The site's shell shows a block in the right sidebar on a Shift-click of its bullet.
      run: () => {
        const bullet = selection[0] && bulletOf(selection[0]);
        bullet?.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, shiftKey: true, view: window }));
      },
    }, null] : [];
    const host = window.logseqGardenerLiveHost;
    const block = selection[0];
    const plugins = (host?.menuItems?.() ?? []).map((label, index) => ({
      label, run: () => block?.isConnected && host.runMenuItem(index, label, block),
    }));
    return [...sidebar, copyRefs, copyEmbeds, copyAs, cut, remove, null, template, card, numbers, null, expand, collapse, ...plugins];
  };

  // Logseq 0.10.15's color row, `ui/menu-background-color`, above the heading row in both
  // menus: one swatch for each built-in color, in Tailwind's 500 shade as Logseq draws it,
  // and Remove background. Each button writes or removes `background-color::` on the
  // selected blocks.
  const swatchColors = {
    yellow: '#eab308', red: '#ef4444', pink: '#ec4899', green: '#22c55e', blue: '#3b82f6', purple: '#a855f7', gray: '#6b7280',
  };
  const colorRow = () => {
    const row = Object.assign(document.createElement('li'), { className: 'lsg-live-menu-row lsg-live-color-row' });
    row.setAttribute('role', 'group');
    row.setAttribute('aria-label', 'Background color');
    const choices = [
      ...Object.entries(swatchColors).map(([color, shade]) => ({ color, shade, title: color[0].toUpperCase() + color.slice(1) })),
      { color: 'none', title: 'Remove background' },
    ];
    for (const choice of choices) {
      const button = Object.assign(document.createElement('button'), { type: 'button', tabIndex: -1, title: choice.title });
      button.setAttribute('role', 'menuitem');
      button.setAttribute('aria-label', choice.title);
      button.dataset.lsgColor = choice.color;
      const swatch = Object.assign(document.createElement('span'), { className: 'lsg-live-swatch' });
      if (choice.shade) swatch.style.background = choice.shade;
      else swatch.textContent = '-';
      button.append(swatch);
      button.addEventListener('click', event => {
        event.preventDefault();
        closeBlockMenu();
        editSelected('background-color', { color: choice.color });
      });
      button.addEventListener('mouseenter', () => button.focus());
      row.append(button);
    }
    return row;
  };

  // Logseq 0.10.15's heading row, `ui/menu-heading`, at the top of both menus: each button's
  // word for the edit request, its text and Logseq's title for it.
  const headingButtons = [
    ...[1, 2, 3, 4, 5, 6].map(level => ({ word: String(level), text: 'H' + level, title: 'Heading ' + level })),
    { word: 'auto', text: 'Auto', title: 'Auto heading' },
    { word: 'none', text: 'H', title: 'Remove heading', struck: true },
  ];
  // The heading a block's text names, as the heading row's word: `heading::` first, then the
  // `#` marks before the first line's text, as `lsg lsp` reads them, and `none` without either.
  const headingOf = text => {
    const lines = text.split('\n');
    for (const line of lines.slice(1)) {
      const value = /^\s*heading::\s*(\S+)\s*$/i.exec(line)?.[1]?.toLowerCase();
      if (value === 'true' || value === 'auto') return 'auto';
      if (/^[1-6]$/.test(value ?? '')) return value;
    }
    const marks = /^\s*(?:-[ \t]*)?(#+)[ \t]/.exec(lines[0] ?? '')?.[1];
    return marks ? String(marks.length) : 'none';
  };
  // The row for a menu, as one entry of the menu's list: `Left` and `Right` move between its
  // buttons. In the block menu, the button for the block's heading is turned off once
  // `lsg lsp` answers with the block's text, as Logseq turns it off.
  const headingRow = kind => {
    const row = Object.assign(document.createElement('li'), { className: 'lsg-live-menu-row' });
    row.setAttribute('role', 'group');
    row.setAttribute('aria-label', 'Heading');
    for (const heading of headingButtons) {
      const button = Object.assign(document.createElement('button'), { type: 'button', tabIndex: -1, title: heading.title });
      button.setAttribute('role', 'menuitem');
      button.setAttribute('aria-label', heading.title);
      button.dataset.lsgHeading = heading.word;
      button.append(heading.struck ? Object.assign(document.createElement('s'), { textContent: heading.text }) : heading.text);
      button.addEventListener('click', event => {
        event.preventDefault();
        if (button.disabled) return;
        closeBlockMenu();
        editSelected('heading', { heading: heading.word });
      });
      button.addEventListener('mouseenter', () => { if (!button.disabled) button.focus(); });
      row.append(button);
    }
    const item = selection[0];
    if (kind === 'block' && item?.dataset.lsgLine) {
      const query = new URLSearchParams({ source: state.source, line: item.dataset.lsgLine, version: String(state.version) });
      ask('/_lsg/live/block?' + query)
        .then(response => (response.ok ? response.json() : null))
        .then(answer => {
          if (typeof answer?.text !== 'string' || !row.isConnected) return;
          const current = row.querySelector(`[data-lsg-heading="${headingOf(answer.text)}"]`);
          if (!current) return;
          const focused = document.activeElement === current;
          current.disabled = true;
          if (focused) row.querySelector('button:not(:disabled)')?.focus();
        })
        .catch(() => {});
    }
    return row;
  };

  // Make a Template's request for `block`, in the order of the other edits: the answer's
  // result word, such as `landed`, or `exists` for a name another template has.
  const makeTemplate = (block, name, includingParent) => {
    const next = busy.then(async () => {
      if (!block.isConnected || !block.dataset.lsgLine || state.version == null) return 'stale';
      const body = JSON.stringify({
        source: state.source, line: Number(block.dataset.lsgLine), version: state.version, content: '',
        action: 'template', template: name, including_parent: includingParent,
      });
      const result = await ask('/_lsg/live/edit', { method: 'POST', body })
        .then(response => response.json())
        .catch(() => ({ result: 'refused' }));
      if (result.result === 'landed') await drawn(result.version);
      return result.result;
    });
    busy = next.catch(error => console.error(error));
    return next;
  };
  // Logseq 0.10.15's `block-template` form, in place of the menu's Make a Template item: the
  // name, the switch for a block with children, on by default, and Submit. As in Logseq,
  // `Enter` in the field does nothing, a blank name does nothing, and a name another template
  // has keeps the form and shows Logseq's warning as an error notice, which stays until closed.
  function templateForm(entry) {
    const block = selection[0];
    if (!block?.isConnected) { closeBlockMenu(); return; }
    entry.replaceChildren();
    entry.className = 'lsg-live-menu-form';
    entry.setAttribute('role', 'group');
    entry.setAttribute('aria-label', 'Make a Template');
    entry.removeAttribute('tabindex');
    const form = document.createElement('div');
    const question = "What's the template's name?";
    const input = Object.assign(document.createElement('input'), { type: 'text', autocomplete: 'off' });
    input.setAttribute('aria-label', question);
    form.append(Object.assign(document.createElement('p'), { textContent: question }), input);
    let parent = null;
    if (hasChildren(block)) {
      parent = Object.assign(document.createElement('input'), { type: 'checkbox', checked: true });
      parent.setAttribute('role', 'switch');
      const label = Object.assign(document.createElement('label'), { className: 'lsg-live-menu-switch' });
      label.append('Including the parent block in the template?', parent);
      form.append(label);
    }
    const submit = Object.assign(document.createElement('button'), { type: 'button', textContent: 'Submit' });
    form.append(submit);
    submit.addEventListener('click', async () => {
      const name = input.value.trim();
      if (!name || submit.disabled) return;
      // One request at a time, so a second click can't answer into a closed form.
      submit.disabled = true;
      const result = await makeTemplate(block, name, parent ? parent.checked : true);
      submit.disabled = false;
      if (result === 'exists') {
        showMsg(reasons.exists, 'error');
        input.focus();
        return;
      }
      closeBlockMenu();
      if (result !== 'landed') report(block, result);
    });
    entry.append(form);
    input.focus();
  }

  // The open block menu, if any.
  let blockMenu = null;
  const closeBlockMenu = () => {
    blockMenu?.remove();
    blockMenu = null;
  };
  // Draw the menu at the page position `x`, `y`, kept inside the window, with the focus on its
  // first item. `Up` and `Down` move, `Enter` or a click chooses, and `Escape`, `Tab` or a
  // click elsewhere closes it. The `page` menu, which a right-click on the page's title opens,
  // has no color or heading rows and brings its own items.
  const openBlockMenu = (kind, x, y, items = menuItems(kind)) => {
    closeBlockMenu();
    const menu = Object.assign(document.createElement('ul'), { className: 'lsg-live-menu lsg-live-block-menu' });
    menu.setAttribute('role', 'menu');
    menu.setAttribute('aria-label', { selection: 'Selected blocks', page: 'Page' }[kind] ?? 'Block');
    const rows = kind === 'page' ? [] : [colorRow(), headingRow(kind)];
    if (rows.length) {
      const separator = Object.assign(document.createElement('li'), { className: 'lsg-live-menu-separator' });
      separator.setAttribute('role', 'separator');
      menu.append(...rows, separator);
    }
    // Each row is one stop for `Up` and `Down`.
    const choices = [...rows];
    for (const item of items) {
      const entry = document.createElement('li');
      if (!item) {
        entry.setAttribute('role', 'separator');
        entry.className = 'lsg-live-menu-separator';
        menu.append(entry);
        continue;
      }
      entry.setAttribute('role', 'menuitem');
      entry.tabIndex = -1;
      entry.append(Object.assign(document.createElement('span'), { className: 'lsg-live-menu-label', textContent: item.label }));
      if (item.key) {
        entry.append(Object.assign(document.createElement('span'), { className: 'lsg-live-menu-detail', textContent: keyLabel(item.key) }));
      }
      entry.addEventListener('click', event => {
        // A click inside an item's form, such as on its switch, is the form's own.
        if (entry.classList.contains('lsg-live-menu-form')) return;
        event.preventDefault();
        if (item.form) { item.form(entry); return; }
        closeBlockMenu();
        item.run();
      });
      // The pointer moves the focus between items, but never out of a form being filled in.
      entry.addEventListener('mouseenter', () => {
        if (!menu.querySelector('.lsg-live-menu-form')?.contains(document.activeElement)) entry.focus();
      });
      choices.push(entry);
      menu.append(entry);
    }
    // Focus a stop: a row's first button that works, an item, or the field of an item's form.
    const focusChoice = choice => (rows.includes(choice) ? choice.querySelector('button:not(:disabled)')
      : choice?.classList.contains('lsg-live-menu-form') ? choice.querySelector('input') : choice)?.focus();
    menu.addEventListener('keydown', event => {
      // The page's own keys, such as the selection's, wait while the menu is open.
      event.stopPropagation();
      const active = document.activeElement;
      // In an item's form, the keys are the form's own but `Escape`, which closes the menu.
      // `Tab` moves through the form, and the menu closes when it moves out of the menu.
      if (active?.closest?.('.lsg-live-menu-form')) {
        if (event.key === 'Escape') { event.preventDefault(); closeBlockMenu(); }
        return;
      }
      const at = choices.findIndex(choice => choice === active || choice.contains(active));
      if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
        const step = event.key === 'ArrowDown' ? 1 : -1;
        focusChoice(choices[(at + step + choices.length) % choices.length]);
      } else if ((event.key === 'ArrowLeft' || event.key === 'ArrowRight') && rows.includes(choices[at])) {
        const buttons = [...choices[at].querySelectorAll('button:not(:disabled)')];
        const step = event.key === 'ArrowRight' ? 1 : -1;
        buttons[(buttons.indexOf(active) + step + buttons.length) % buttons.length]?.focus();
      } else if (event.key === 'Enter' || event.key === ' ') (rows.includes(choices[at]) ? active : choices[at])?.click();
      else if (event.key === 'Escape' || event.key === 'Tab') closeBlockMenu();
      else return;
      event.preventDefault();
    });
    menu.addEventListener('focusout', event => {
      if (event.relatedTarget instanceof Node && !menu.contains(event.relatedTarget)) closeBlockMenu();
    });
    document.body.append(menu);
    const right = window.scrollX + document.documentElement.clientWidth;
    const bottom = window.scrollY + document.documentElement.clientHeight;
    Object.assign(menu.style, {
      left: Math.max(window.scrollX, Math.min(x, right - menu.offsetWidth)) + 'px',
      top: Math.max(window.scrollY, Math.min(y, bottom - menu.offsetHeight)) + 'px',
    });
    blockMenu = menu;
    // The first item, as before the rows, so `Enter` at once never changes a color or heading.
    focusChoice(choices[rows.length] ?? rows[0]);
  };
  document.addEventListener('mousedown', event => {
    if (blockMenu && !(event.target instanceof Element && blockMenu.contains(event.target))) closeBlockMenu();
  }, true);
  window.addEventListener('blur', closeBlockMenu);
  window.addEventListener('resize', closeBlockMenu);

  // A right-click on the bullet of a block of the page's own outline selects the block alone
  // and opens the block menu, as Logseq's `block-content-on-context-menu` does. Any other
  // right-click in the window while blocks are selected opens the selection menu, as in Logseq. Other right-clicks, such as
  // on a block of an embed, keep the browser's menu.
  document.addEventListener('contextmenu', event => {
    const target = event.target;
    if (!(target instanceof Element) || state.version == null || !state.source) return;
    if (blockMenu?.contains(target)) { event.preventDefault(); return; }
    const bullet = target.closest('.bullet');
    const item = bullet?.closest('li');
    const x = event.pageX, y = event.pageY;
    if (item?.dataset.lsgLine && outline()?.contains(item)) {
      event.preventDefault();
      const editor = document.querySelector('.lsg-live-editor');
      if (!editor) { select([item]); openBlockMenu('block', x, y); return; }
      // The editor's text is sent first, as Logseq saves a block before the menu acts on it.
      // The editor's blur handler starts the send after files still on their way, a step
      // later, so the wait for `busy` starts after it.
      const path = pathOf(item);
      editor.blur();
      (async () => {
        await new Promise(resolve => setTimeout(resolve));
        await busy;
        const found = item.isConnected ? item : itemAt(main(), path);
        if (!found) return;
        select([found]);
        openBlockMenu('block', x, y);
      })().catch(error => console.error(error));
      return;
    }
    if (selection.length && !bullet) {
      event.preventDefault();
      openBlockMenu('selection', x, y);
    }
  });

  // Drag a block of the page's own outline by its bullet and drop it on another shown block,
  // as Logseq 0.10.15's `block-drag-over` and `block-drop` do. Dragging a selected block drags
  // the selection. While dragging, a line shows where the blocks will land: `top`, before the
  // first block of a list, when the pointer is within 16 pixels of its top; `nested`, as the
  // first child, when the pointer is more than 50 pixels right of the block's left edge; and
  // `sibling`, after the block and its children, otherwise. The drop sends one `drop` edit, so
  // Neovim records one undo step.
  let dragging = null;
  // The page version shown when the drag started: a drop after Neovim changed the page is
  // refused as stale, as an edit of an older version is.
  let dragVersion = null;
  let dropAt = null;
  let dropLine = null;
  const hideDrop = () => {
    dropAt = null;
    dropLine?.remove();
    dropLine = null;
  };
  const endDrag = () => {
    dragging = null;
    hideDrop();
  };
  // A bullet without a link, which the browser doesn't drag by itself, becomes draggable once
  // pressed.
  document.addEventListener('mousedown', event => {
    const bullet = event.target instanceof Element ? event.target.closest('.bullet') : null;
    if (bullet && bullet.tagName !== 'A' && bullet.closest('li')?.dataset.lsgLine && outline()?.contains(bullet)) bullet.draggable = true;
  }, true);
  document.addEventListener('dragstart', event => {
    const target = event.target;
    if (!(target instanceof Element) || state.version == null || !state.source) return;
    const item = target.closest('.bullet')?.closest('li');
    if (!item?.dataset.lsgLine || !outline()?.contains(item)) return;
    const selected = selection.includes(item);
    if (!selected) select([]);
    dragging = selected ? selection.filter(one => one.isConnected && one.dataset.lsgLine) : [item];
    dragVersion = state.version;
    event.dataTransfer.effectAllowed = 'move';
    event.dataTransfer.setData('application/x-lsg-block', item.dataset.lsgLine);
  });
  document.addEventListener('dragover', event => {
    if (!dragging) return;
    const item = event.target instanceof Element ? event.target.closest('li[data-lsg-line]') : null;
    // An embed, a block reference or a query inside a block shows another page's blocks, which
    // take no drop.
    const foreign = event.target.closest('.block-ref,.embed-block,.embed-page,.custom-query,.query-fragment');
    if (!item || !outline()?.contains(item) || (foreign && item.contains(foreign))
        || dragging.some(one => one.contains(item))) {
      hideDrop();
      return;
    }
    event.preventDefault();
    event.dataTransfer.dropEffect = 'move';
    const rect = item.getBoundingClientRect();
    // The zoomed block shows alone in its list, as Logseq draws it.
    const first = item === zoomed || childItems(item.parentElement?.closest('li') ?? outline())[0] === item;
    const to = first && Math.abs(event.clientY - rect.top) <= 16 ? 'top'
      : event.clientX - rect.left > 50 ? 'nested' : 'sibling';
    dropAt = { item, to };
    // The line goes above the block, below its children, or below its own text for a first
    // child when its children show.
    const children = item.querySelector(':scope > ul, :scope > details > ul');
    const shown = children?.getBoundingClientRect();
    const y = to === 'top' ? rect.top
      : to === 'nested' && shown?.height ? shown.top : rect.bottom;
    const left = rect.left + (to === 'nested' ? 42 : 19);
    if (!dropLine) {
      dropLine = Object.assign(document.createElement('div'), { className: 'lsg-live-drop' });
      document.body.append(dropLine);
    }
    dropLine.dataset.to = to;
    Object.assign(dropLine.style, {
      top: `${y + window.scrollY - 1}px`,
      left: `${left + window.scrollX}px`,
      width: `${Math.max(rect.right - left, 24)}px`,
    });
  });
  // Safari names no element a drag moves to, so only leaving the window hides the line.
  document.addEventListener('dragleave', event => {
    if (dragging && (event.clientX <= 0 || event.clientY <= 0
        || event.clientX >= window.innerWidth || event.clientY >= window.innerHeight)) hideDrop();
  });
  document.addEventListener('dragend', endDrag);
  document.addEventListener('drop', event => {
    if (!dragging) return;
    event.preventDefault();
    const items = dragging;
    const at = dropAt;
    const shown = dragVersion;
    endDrag();
    if (!at) return;
    if (state.version !== shown) { report(items[0], 'stale'); return; }
    // An open editor saves its text first, as Logseq saves the block before it moves blocks.
    // The save can change lines, so the blocks are found again by their paths.
    const paths = items.map(pathOf);
    const targetPath = pathOf(at.item);
    const editor = document.querySelector('.lsg-live-editor');
    (async () => {
      if (editor) {
        editor.blur();
        await new Promise(resolve => setTimeout(resolve));
      }
      await busy;
      busy = (async () => {
        const found = paths.map(path => itemAt(main(), path)).filter(item => item?.dataset.lsgLine);
        const over = itemAt(main(), targetPath);
        if (!found.length || !over?.dataset.lsgLine || state.version == null) return;
        const lines = found.map(item => Number(item.dataset.lsgLine)).sort((a, b) => a - b);
        const body = JSON.stringify({
          source: state.source, line: lines[0], lines: lines.slice(1), version: state.version, content: '',
          action: 'drop', target: Number(over.dataset.lsgLine), to: at.to,
        });
        const result = await ask('/_lsg/live/edit', { method: 'POST', body })
          .then(response => response.json())
          .catch(() => ({ result: 'refused' }));
        if (result.result !== 'landed') { report(found[0], result.result); return; }
        select([]);
        await drawn(result.version);
      })();
      await busy;
    })().catch(error => console.error(error));
  });

  // A click on a block's text, away from its links and controls, edits the block, and moves
  // Neovim's cursor to it while Neovim's following switch is on. The block counts as the one
  // the browser last scrolled to, so Neovim's report of its cursor there scrolls nothing.
  document.addEventListener('click', event => {
    const target = event.target;
    if (!(target instanceof Element) || state.version == null || !state.source) return;
    // A plugin's view in a {{renderer}} slot takes its own clicks, as Logseq keeps a slot's
    // mousedown from its block.
    if (target.closest('a,button,input,textarea,select,summary,audio,video,iframe,label,.lsg-live-editor,.lsg-renderer')) return;
    const item = target.closest('li[data-lsg-line]');
    if (!item || !outline()?.contains(item)) return;
    if (event.shiftKey) { event.preventDefault(); selectTo(item); return; }
    if (String(window.getSelection?.() ?? '')) return;
    event.preventDefault();
    visit(item);
    edit(item);
  });

  // Mod+Z and Mod+Shift+Z or Mod+Y outside the block editor undo and redo in Neovim. Other
  // text fields, such as a plugin's input, keep the browser's own undo.
  document.addEventListener('keydown', event => {
    if (event.defaultPrevented || event.isComposing || state.version == null || !state.source) return;
    const which = undoKey(event);
    if (!which) return;
    const target = event.target;
    if (target instanceof Element && target.closest('input,textarea,select,[contenteditable]:not([contenteditable="false"])')) return;
    event.preventDefault();
    undo(which);
  });

  // The checkbox of a task in the page's own outline checks or unchecks it in Neovim. The
  // renderer draws every checkbox disabled, as the published site keeps it; a task in an
  // embedded block, a block reference or a query result belongs to another block, so it stays
  // disabled.
  const ownBox = box => {
    const item = box.closest('li');
    return item != null && item === box.closest('li[data-lsg-line]') && outline()?.contains(item)
      && !box.closest('a,.block-ref,.embed-block,.embed-page,.custom-query,.query-fragment');
  };
  // A page drawn from its file, not from a Neovim buffer, has nothing to send a click to.
  function enableChecks() {
    const open = state.version != null && Boolean(state.source);
    for (const box of outline()?.querySelectorAll('input.task-checkbox') ?? []) {
      if (ownBox(box) && !box.dataset.lsgChecking) box.disabled = !open;
    }
  }
  const check = async box => {
    const item = box.closest('li[data-lsg-line]');
    const body = JSON.stringify({ source: state.source, line: Number(item.dataset.lsgLine), version: state.version });
    // The box shows the click, and takes no other, until Neovim answers.
    box.dataset.lsgChecking = 'true';
    box.disabled = true;
    const result = await ask('/_lsg/live/check', { method: 'POST', body })
      .then(response => response.json())
      .catch(() => ({ result: 'refused' }));
    delete box.dataset.lsgChecking;
    box.disabled = false;
    // A landed click redraws the block from Neovim's change.
    if (result.result === 'landed') return;
    box.checked = !box.checked;
    // A redraw may have replaced the block while the click waited.
    const shown = item.isConnected ? item : outline()?.querySelector(`li[data-lsg-line="${item.dataset.lsgLine}"]`);
    report(shown ?? item, result.result);
  };
  document.addEventListener('change', event => {
    const box = event.target;
    if (!(box instanceof HTMLInputElement) || !box.classList.contains('task-checkbox')) return;
    if (!ownBox(box)) return;
    if (state.version == null || !state.source) { box.checked = !box.checked; box.disabled = true; return; }
    check(box);
  });
  // A click on a block's arrow also writes the block's fold to the buffer, as Logseq writes
  // `collapsed::`. Listening in the capture phase reads the fold before the site's outline
  // script toggles it. A page no editor has open keeps the fold in the browser only, and the
  // view's own unfolding around Neovim's cursor writes nothing.
  document.addEventListener('click', event => {
    const target = event.target;
    if (!(target instanceof Element) || state.version == null || !state.source) return;
    const item = target.closest('.lsg-arrow')?.parentElement;
    if (!item?.matches('li[data-lsg-line]') || !main()?.contains(item)) return;
    const folded = item.classList.contains('folded') || item.querySelector(':scope > details')?.open === false;
    const body = JSON.stringify({ source: state.source, line: Number(item.dataset.lsgLine), version: state.version, collapsed: !folded });
    ask('/_lsg/live/fold', { method: 'POST', body })
      .then(response => response.json())
      .catch(() => ({ result: 'refused' }))
      .then(result => {
        if (result.result !== 'landed' && result.result !== 'closed') report(item, result.result);
      });
  }, true);

  // The page a click on a link is loading, which Neovim then opens too.
  let leaving = null;
  // A page the browser's Back button restores from its cache is no longer leaving.
  window.addEventListener('pageshow', () => { leaving = null; });

  // A click on a link to another page of the view opens that page in Neovim, while Neovim's
  // following switch is on, and the browser loads the page itself, so Back still works.
  document.addEventListener('click', event => {
    if (event.defaultPrevented || event.button !== 0) return;
    if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    const link = event.target instanceof Element ? event.target.closest('a[href]') : null;
    if (!link || link.target || link.hasAttribute('download')) return;
    const url = new URL(link.href, location.href);
    if (url.origin !== location.origin || url.pathname.startsWith('/_lsg/')) return;
    if (url.pathname === location.pathname) return;
    leave(url.pathname);
  });

  // The browser is leaving for `route`: tell the server, which opens the page in Neovim while
  // following is on, and keep Neovim's echo from sending the browser elsewhere.
  const leave = route => {
    leaving = route;
    // A load the person stops, such as with Escape, leaves the browser on this page.
    setTimeout(() => { leaving = null; }, 5000);
    fetch('/_lsg/live/visit', {
      method: 'POST',
      keepalive: true,
      headers: { 'X-Lsg-Live-Token': state.token, 'Content-Type': 'application/json' },
      body: JSON.stringify({ route }),
    }).catch(() => {});
  };

  // A page a plugin's host.createPage made: the browser goes to it, and the view is leaving
  // for it, so Neovim opening the page sends the browser nowhere else.
  state.go = route => {
    leaving = route;
    setTimeout(() => { leaving = null; }, 5000);
    location.assign(route);
  };

  // A page a plugin's host.openPage goes to, at `route` with the fragment `hash`: the browser
  // goes as a click on a link to the page goes, so Neovim opens the page while following is
  // on. With `replace`, the page takes the current history entry's place. On the page shown,
  // the browser only goes to the fragment.
  state.open = (route, { replace = false, hash = '' } = {}) => {
    if (route === location.pathname) {
      if (hash && hash !== location.hash) location.hash = hash;
      return;
    }
    leave(route);
    location[replace ? 'replace' : 'assign'](route + hash);
  };

  // `g n`, `g p` and `g t`, which the site's shell reads as it reads `g j`, while the garden's
  // journals are on. `lsg lsp` picks the journal, as Logseq's `go-to-next-journal!`,
  // `go-to-prev-journal!` and `go-to-tomorrow!` do, and opens it in Neovim while following is
  // on; the browser loads the journal's route itself, as a click on a link loads a page.
  if (state.journals) {
    document.documentElement.setAttribute('data-lsg-live-journals', '');
    window.logseqGardenerLiveJournal = step => {
      ask('/_lsg/live/journal', { method: 'POST', body: JSON.stringify({ route: location.pathname, step }) })
        .then(response => response.json())
        .then(({ route }) => {
          if (!route || route === location.pathname) return;
          leaving = route;
          setTimeout(() => { leaving = null; }, 5000);
          location.assign(route);
        })
        .catch(error => console.warn('lsg: could not open the journal', error));
    };
  }


  // The live view's commands, as Logseq 0.10.15's command palette lists them: each with
  // Logseq's id, its English name from `en.edn`, its keys, and where it acts: in the block
  // editor, on the selected blocks, or on the page with neither. Logseq's palette lists the
  // shortcuts of its `editor-global`, `global-prevent-default` and `global-non-editing-only`
  // groups, so bold and the other keys of `block-editing-only` stay out. A command runs by
  // sending its first key to where the palette opened, so it does what the key does.
  const EDITOR = 'editor', SELECTION = 'selection', PAGE = 'page';
  const commands = [
    { id: 'editor/cycle-todo', name: 'Rotate the TODO state', keys: ['mod+enter'], where: [EDITOR, SELECTION] },
    { id: 'editor/move-block-up', name: 'Move block up', keys: [mac ? 'mod+shift+up' : 'alt+shift+up'], where: [EDITOR, SELECTION] },
    { id: 'editor/move-block-down', name: 'Move block down', keys: [mac ? 'mod+shift+down' : 'alt+shift+down'], where: [EDITOR, SELECTION] },
    { id: 'editor/indent', name: 'Indent block', keys: ['tab'], where: [EDITOR, SELECTION] },
    { id: 'editor/outdent', name: 'Outdent block', keys: ['shift+tab'], where: [EDITOR, SELECTION] },
    { id: 'editor/collapse-block-children', name: 'Collapse', keys: ['mod+up'], where: [EDITOR, SELECTION, PAGE] },
    { id: 'editor/expand-block-children', name: 'Expand', keys: ['mod+down'], where: [EDITOR, SELECTION, PAGE] },
    { id: 'editor/toggle-block-children', name: 'Toggle expand/collapse', keys: ['mod+;'], where: [EDITOR, SELECTION] },
    { id: 'editor/toggle-open-blocks', name: 'Toggle open blocks (collapse or expand all blocks)', keys: ['t o'], where: [SELECTION, PAGE] },
    { id: 'editor/open-edit', name: 'Edit selected block', keys: ['enter'], where: [SELECTION] },
    { id: 'editor/delete-selection', name: 'Delete selected blocks', keys: ['backspace', 'delete'], where: [SELECTION] },
    { id: 'editor/copy', name: 'Copy (copies either selection, or block reference)', keys: ['mod+c'], where: [SELECTION] },
    { id: 'editor/cut', name: 'Cut', keys: ['mod+x'], where: [SELECTION] },
    { id: 'editor/select-up', name: 'Select content above', keys: ['shift+up'], where: [SELECTION] },
    { id: 'editor/select-down', name: 'Select content below', keys: ['shift+down'], where: [SELECTION] },
    { id: 'editor/select-block-up', name: 'Select block above', keys: ['alt+up'], where: [EDITOR, SELECTION] },
    { id: 'editor/select-block-down', name: 'Select block below', keys: ['alt+down'], where: [EDITOR, SELECTION] },
    { id: 'editor/select-all-blocks', name: 'Select all blocks', keys: ['mod+shift+a'], where: [EDITOR, SELECTION, PAGE] },
    { id: 'editor/insert-link', name: 'HTML Link', keys: ['mod+l'], where: [EDITOR] },
    { id: 'editor/undo', name: 'Undo', keys: ['mod+z'], where: [EDITOR, SELECTION, PAGE] },
    { id: 'editor/redo', name: 'Redo', keys: ['mod+shift+z', 'mod+y'], where: [EDITOR, SELECTION, PAGE] },
  ];
  // Logseq's journal keys, which the site's shell runs, while the garden's journals are on.
  if (state.journals) {
    commands.push(
      { id: 'go/next-journal', name: 'Go to next journal', keys: ['g n'], where: [SELECTION, PAGE] },
      { id: 'go/prev-journal', name: 'Go to previous journal', keys: ['g p'], where: [SELECTION, PAGE] },
      { id: 'go/tomorrow', name: 'Go to tomorrow', keys: ['g t'], where: [SELECTION, PAGE] },
    );
  }
  // Logseq lists the commands no one has run in the reverse order of their ids.
  const byId = (a, b) => (a.id < b.id ? 1 : a.id > b.id ? -1 : 0);
  commands.sort(byId);
  // The keys a plugin's palette command can't take: the commands' keys, the block editor's
  // formatting, paste, link and text keys, the palette's and the site's search, the text field's own
  // Control keys on macOS, and the browser's window, tab, find, print and save keys.
  state.ownKeys = [...new Set([...commands.flatMap(command => command.keys),
    ...(mac ? ['mod+.', 'mod+,'] : ['alt+right', 'alt+left']),
    'mod+b', 'mod+i', 'mod+shift+h', 'mod+shift+s', 'mod+a', 'mod+v', 'mod+shift+v', 'mod+shift+o', 'mod+shift+p', 'mod+k', mac ? 'ctrl+k' : 'meta+k',
    ...(mac ? [...'abdefhknoptv'].map(letter => 'ctrl+' + letter) : []),
    ...['r', 'w', 't', 'n', 'f', 'g', 'p', 's', 'q', 'h', 'm', 'o', 'd', 'j', 'u', 'shift+r', 'shift+t', 'shift+n', 'shift+w', 'shift+j', 'shift+delete'].map(key => 'mod+' + key)])];
  // The character of each punctuation key without Shift, which changes `event.key`.
  const punctuation = { Minus: '-', Equal: '=', BracketLeft: '[', BracketRight: ']', Backslash: '\\', Semicolon: ';', Quote: "'", Backquote: '`', Comma: ',', Period: '.', Slash: '/' };
  // A key event in the form the plugin host writes a plugin's keys, such as `mod+shift+e`. A
  // letter or digit follows the layout, and comes from the key's place only when Option or
  // Shift changed the character.
  const eventKey = event => {
    const code = /^Key([A-Z])$|^Digit(\d)$/.exec(event.code ?? '');
    const key = /^[a-z0-9]$/i.test(event.key) ? event.key.toLowerCase()
      : code ? (code[1] ?? code[2]).toLowerCase()
      : punctuation[event.code] ?? { ArrowUp: 'up', ArrowDown: 'down', ArrowLeft: 'left', ArrowRight: 'right', ' ': 'space' }[event.key] ?? event.key.toLowerCase();
    const mod = mac ? event.metaKey : event.ctrlKey;
    return [mod && 'mod', mac && event.ctrlKey && 'ctrl', !mac && event.metaKey && 'meta', event.altKey && 'alt', event.shiftKey && 'shift', key]
      .filter(Boolean).join('+');
  };
  // The plugins' palette commands and key-only shortcuts, each acting where its mode lets its
  // key work in Logseq. The palette lists only the commands whose `listed` isn't false.
  // Each plugin with a settings schema also gets a command that opens its settings form.
  const pluginCommands = () => [...(window.logseqGardenerLiveHost?.palette?.() ?? []).map(command => ({
    id: command.id, name: command.label, keys: command.keys, plugin: command,
    where: command.mode === 'editing' ? [EDITOR] : command.mode === 'non-editing' ? [SELECTION, PAGE] : [EDITOR, SELECTION, PAGE],
  })), ...(window.logseqGardenerLiveHost?.settingsPlugins?.() ?? []).map(id => ({
    id: `plugin.${id}/settings`, name: 'Settings: ' + id, keys: [], settings: id, where: [EDITOR, SELECTION, PAGE],
  }))];
  const keyNames = { up: 'ArrowUp', down: 'ArrowDown', enter: 'Enter', tab: 'Tab', backspace: 'Backspace', delete: 'Delete' };
  const shownNames = { up: 'Up', down: 'Down', enter: 'Enter', tab: 'Tab', backspace: 'Backspace', delete: 'Delete' };
  // A key as the How To writes it, such as `Cmd+Shift+Up`, and a sequence such as `t o` as typed.
  const shownKey = binding => {
    if (binding.includes(' ')) return binding;
    return binding.split('+').map(part => ({ mod: mac ? 'Cmd' : 'Ctrl', ctrl: 'Ctrl', meta: 'Meta', shift: 'Shift', alt: mac ? 'Opt' : 'Alt' })[part]
      ?? shownNames[part] ?? part.toUpperCase()).join('+');
  };
  // The key events of a binding, one for each key of a sequence.
  const keyEvents = binding => binding.split(' ').map(combo => {
    const parts = combo.split('+');
    const last = parts[parts.length - 1];
    const has = name => parts.includes(name);
    const shift = has('shift');
    return {
      key: keyNames[last] ?? (shift ? last.toUpperCase() : last),
      shiftKey: shift, altKey: has('alt'),
      metaKey: has('mod') && mac, ctrlKey: has('mod') && !mac,
      bubbles: true, cancelable: true,
    };
  });
  // The commands that act where the palette opened, filtered by Logseq's fuzzy score on the
  // lowercased query and name, at most twenty, best first, as Logseq's `fuzzy-search` keeps them.
  const paletteItems = (where, query) => {
    const here = [...commands, ...pluginCommands().filter(command => command.plugin?.listed !== false)].sort(byId).filter(command => command.where.includes(where));
    const text = query.trim().toLowerCase();
    if (!text) return here;
    return here.map(command => ({ command, score: fuzzyScore(text, command.name.toLowerCase()) }))
      .filter(entry => entry.score > 0)
      .sort((a, b) => b.score - a.score)
      .slice(0, 20)
      .map(entry => entry.command);
  };
  // Close the palette. With `restore`, the block editor it opened from gets the focus back;
  // without, the editor saves its text and closes, as when it loses the focus.
  const closePalette = (restore = true) => {
    if (!palette.box) return null;
    const { box, editor } = palette;
    Object.assign(palette, { open: false, box: null });
    box.remove();
    if (!editor?.isConnected) return null;
    if (restore) editor.focus(); else editor.dispatchEvent(new FocusEvent('blur'));
    return editor;
  };
  // Run a plugin's command in the block editor, which saves and opens again first, on the
  // selection, or on the page.
  const runPlugin = (command, editor) => {
    if (editor) {
      savers.get(editor)?.(saved => (saved ? command.run({ element: saved })
        : console.warn(`lsg: no block to run "${command.label}" on`)));
    }
    else command.run({ elements: selection });
  };
  const runCommand = command => {
    const opened = palette.editor;
    // The settings form takes the focus, so the block editor saves and closes first.
    if (command.settings) { closePalette(false); openSettings(command.settings); return; }
    const editor = closePalette();
    if (command.plugin) { if (!opened || editor) runPlugin(command.plugin, editor); return; }
    // A redraw that replaced the block editor leaves its command nothing to act on.
    if (opened && !editor) return;
    const target = editor ?? document.body;
    for (const init of keyEvents(command.keys[0])) target.dispatchEvent(new KeyboardEvent('keydown', init));
  };
  const openPalette = () => {
    const active = document.activeElement;
    const editor = active?.classList?.contains('lsg-live-editor') && !active.readOnly ? active : null;
    const where = editor ? EDITOR : selection.length ? SELECTION : PAGE;
    const box = Object.assign(document.createElement('div'), { className: 'lsg-live-palette' });
    box.setAttribute('role', 'dialog');
    box.setAttribute('aria-label', 'Commands');
    const input = Object.assign(document.createElement('input'), { className: 'lsg-live-palette-input', type: 'text', placeholder: 'Search commands' });
    const list = Object.assign(document.createElement('ul'), { id: 'lsg-live-palette-list', className: 'lsg-live-palette-list' });
    list.setAttribute('role', 'listbox');
    input.setAttribute('role', 'combobox');
    input.setAttribute('aria-controls', list.id);
    input.setAttribute('aria-expanded', 'true');
    input.setAttribute('aria-autocomplete', 'list');
    box.append(input, list);
    let items = [];
    let chosen = 0;
    const draw = () => {
      list.replaceChildren(...items.map((command, index) => {
        const option = Object.assign(document.createElement('li'), { id: 'lsg-live-palette-' + index });
        option.setAttribute('role', 'option');
        option.setAttribute('aria-selected', String(index === chosen));
        option.dataset.lsgCommand = command.id;
        option.append(
          Object.assign(document.createElement('span'), { className: 'lsg-live-palette-name', textContent: command.name }),
          Object.assign(document.createElement('kbd'), { className: 'lsg-live-palette-key', textContent: command.keys.map(shownKey).join(' | ') }),
        );
        // The input keeps the focus, so the block editor stays open behind the palette.
        option.addEventListener('mousedown', event => event.preventDefault());
        option.addEventListener('click', () => runCommand(command));
        return option;
      }));
      if (items.length) input.setAttribute('aria-activedescendant', 'lsg-live-palette-' + chosen);
      else input.removeAttribute('aria-activedescendant');
      list.children[chosen]?.scrollIntoView?.({ block: 'nearest' });
    };
    const filter = () => { items = paletteItems(where, input.value); chosen = 0; draw(); };
    input.addEventListener('input', filter);
    input.addEventListener('keydown', event => {
      if (event.isComposing) return;
      if ((event.key === 'ArrowDown' || event.key === 'ArrowUp') && items.length) {
        chosen = (chosen + (event.key === 'ArrowDown' ? 1 : -1) + items.length) % items.length;
        draw();
      } else if (event.key === 'Enter') { if (items[chosen]) runCommand(items[chosen]); }
      else if (event.key === 'Escape') closePalette();
      else return;
      event.preventDefault();
    });
    // A click elsewhere closes the palette, and the click then acts as it would have.
    input.addEventListener('blur', () => { if (document.hasFocus()) closePalette(false); });
    Object.assign(palette, { open: true, box, editor });
    document.body.append(box);
    input.focus();
    filter();
  };
  // `Mod+Shift+P` opens the command palette, and closes it again, as Logseq's
  // `:command-palette/toggle` does.
  document.addEventListener('keydown', event => {
    if (event.isComposing || event.altKey || !event.shiftKey || event.key.toLowerCase() !== 'p') return;
    if (!(mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey)) return;
    if (!palette.box && (state.version == null || !state.source)) return;
    event.preventDefault();
    event.stopPropagation();
    if (palette.box) closePalette(); else openPalette();
  }, true);
  // A plugin's palette command runs from its key where the palette would list it. The host
  // gives plugins only keys the view doesn't use, so this listener can run before the editor's
  // own key handling. A held key runs it once, and AltGr, which types, runs nothing.
  document.addEventListener('keydown', event => {
    if (!event.isTrusted || event.repeat || event.isComposing || event.defaultPrevented || state.version == null || !state.source) return;
    if (!(event.ctrlKey || event.metaKey) || event.getModifierState?.('AltGraph')) return;
    const active = document.activeElement;
    const editor = active?.classList?.contains('lsg-live-editor') ? active : null;
    if (editor?.readOnly) return;
    if (!editor && active instanceof Element && active.closest('input,textarea,select,[contenteditable]:not([contenteditable="false"]),.lsg-live-block-menu,.lsg-live-export,.lsg-live-settings')) return;
    const where = editor ? EDITOR : selection.length ? SELECTION : PAGE;
    const key = eventKey(event);
    const command = pluginCommands().find(entry => entry.keys.includes(key) && entry.where.includes(where));
    if (!command) return;
    event.preventDefault();
    event.stopPropagation();
    runPlugin(command.plugin, editor);
  }, true);

  // Logseq 0.10.15's page items in More, from its `page-menu`, in its order around the site's
  // View as slides: Add to favorites or Unfavorite, Copy page URL and Delete page before it, then Open in
  // directory, Open with default app and Make public or Make private, and after them the items
  // plugins add with host.registerPageMenuItem, as Logseq lists `:page-menu-item` commands after
  // its own. Each opening of More
  // asks `lsg lsp` for the page's state that labels them, and the items wait for the first
  // answer. Logseq shows no page menu for a block's page, so they are absent while zoomed.
  // https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page_menu.cljs#L60-L175
  reasons['no-open'] = "The editor that has the page open can't open files.";
  // Logseq 0.10.15's confirm dialog, as `delete-page-dialog` and the page title's rename draw
  // it: the question, then Cancel and Yes, with the focus on Yes. Answers true for Yes, and
  // false for Cancel, `Escape` or a click outside.
  // https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page_menu.cljs#L31-L53
  const confirmDialog = text => new Promise(resolve => {
    const back = document.activeElement instanceof HTMLElement && document.activeElement !== document.body ? document.activeElement : null;
    const box = Object.assign(document.createElement('div'), { className: 'lsg-live-export lsg-live-confirm' });
    box.setAttribute('role', 'alertdialog');
    box.setAttribute('aria-modal', 'true');
    const question = Object.assign(document.createElement('h3'), { id: 'lsg-live-confirm-question', textContent: text });
    box.setAttribute('aria-labelledby', question.id);
    const cancel = Object.assign(document.createElement('button'), { type: 'button', textContent: 'Cancel' });
    const yes = Object.assign(document.createElement('button'), { type: 'button', textContent: 'Yes' });
    const actions = Object.assign(document.createElement('div'), { className: 'lsg-live-export-actions' });
    actions.append(cancel, yes);
    box.append(question, actions);
    const outside = event => { if (!box.contains(event.target)) done(false); };
    // The dialog takes every key while it is open, before the page's own listeners, so the
    // page's keys wait. Enter or Space answers for the focused button, and changes nothing when
    // neither has the focus.
    const keys = event => {
      event.preventDefault();
      event.stopImmediatePropagation();
      // A held key, such as the `Enter` that asked the question, answers nothing.
      if (event.type !== 'keydown' || event.repeat) return;
      if (event.key === 'Escape') {
        // The `Escape` that closes the dialog ends there, so its key up reaches no input.
        const swallow = up => {
          if (up.key !== 'Escape') return;
          up.preventDefault();
          up.stopImmediatePropagation();
          window.removeEventListener('keyup', swallow, true);
        };
        window.addEventListener('keyup', swallow, true);
        done(false);
      }
      else if (event.key === 'Tab') (document.activeElement === yes ? cancel : yes).focus();
      else if (event.key === 'Enter' || event.key === ' ') done(document.activeElement === yes);
    };
    const done = answer => {
      document.removeEventListener('mousedown', outside, true);
      for (const type of ['keydown', 'keyup', 'keypress']) window.removeEventListener(type, keys, true);
      box.remove();
      if (back?.isConnected) back.focus?.();
      resolve(answer);
    };
    cancel.addEventListener('click', () => done(false));
    yes.addEventListener('click', () => done(true));
    document.addEventListener('mousedown', outside, true);
    for (const type of ['keydown', 'keyup', 'keypress']) window.addEventListener(type, keys, true);
    document.body.append(box);
    yes.focus();
  });
  const pageMenu = () => {
    const more = document.getElementById('lsg-more-menu');
    const button = document.querySelector('[data-lsg-more]');
    if (!more || !button || !state.source) return;
    let page = null;
    const pageItem = (item, label) => {
      const entry = Object.assign(document.createElement('button'), { type: 'button', textContent: label, hidden: true });
      entry.setAttribute('role', 'menuitem');
      entry.dataset.lsgLivePage = item;
      return entry;
    };
    const favorite = pageItem('favorite', 'Add to favorites');
    const copyUrl = pageItem('copy-url', 'Copy page URL');
    const remove = pageItem('delete', 'Delete page');
    const publish = pageItem('public', 'Make public');
    const items = [favorite, copyUrl, remove, pageItem('open-folder', 'Open in directory'), pageItem('open-file', 'Open with default app'), publish];
    more.prepend(favorite, copyUrl, remove);
    (more.querySelector('[data-lsg-slides]') ?? remove).after(...items.slice(3));
    // The plugins' items, drawn again at each opening so a removed one never shows.
    let plugins = [];
    const drawPlugins = () => {
      for (const entry of plugins) entry.remove();
      plugins = (window.logseqGardenerLiveHost?.pageMenuItems?.() ?? []).map((text, index) => {
        const entry = pageItem('plugin', text);
        entry.dataset.lsgLivePluginPage = String(index);
        return entry;
      });
      publish.after(...plugins);
    };
    const label = () => {
      const shown = page != null && zoomed == null;
      for (const item of [...items, ...plugins]) item.hidden = !shown;
      // Make public edits the buffer, which the view does only while it draws the page from it.
      publish.hidden ||= state.version == null;
      // Logseq's page menu has no Delete page on Contents.
      remove.hidden ||= page?.name?.toLowerCase() === 'contents';
      if (!page) return;
      favorite.textContent = page.favorite ? 'Unfavorite' : 'Add to favorites';
      publish.textContent = page.public ? 'Make private' : 'Make public';
    };
    const refresh = async () => {
      try {
        const answer = await (await ask('/_lsg/live/page-menu?' + new URLSearchParams({ source: state.source }))).json();
        page = answer.result === 'landed' ? answer : null;
      } catch (error) {
        console.error(error);
        page = null;
      }
      // The title shows a pointer where a click renames the page.
      document.documentElement.toggleAttribute('data-lsg-live-title', page != null && !page.journal);
      label();
    };
    // Before the shell's own click handler opens the menu.
    button.addEventListener('click', () => {
      if (!more.hidden) return;
      drawPlugins();
      label();
      refresh();
    }, true);
    const run = async item => {
      if (item === 'copy-url') {
        // Logseq's `copy-page-url`: the graph is the name of its folder, the page its title.
        const url = 'logseq://graph/' + encodeURI(page.graph ?? '') + '?page=' + encodeURIComponent(page.name);
        try { await navigator.clipboard.writeText(url); } catch { report(null, 'clipboard'); }
        return;
      }
      if (item === 'delete' && !await confirmDialog('Are you sure you want to delete this page and its file?')) return;
      let answer;
      if (item === 'public') {
        // Logseq saves the block being edited before a menu acts, so the editor's text goes
        // first, as for the block menu.
        const editor = document.querySelector('.lsg-live-editor');
        if (editor) {
          editor.blur();
          await new Promise(resolve => setTimeout(resolve));
          await busy;
        }
        const line = Number(outline()?.querySelector('li[data-lsg-line]')?.dataset.lsgLine ?? 1);
        const body = { source: state.source, line, version: state.version, content: '', action: 'public', public: !page.public };
        answer = await (await ask('/_lsg/live/edit', { method: 'POST', body: JSON.stringify(body) })).json();
      } else {
        answer = await (await ask('/_lsg/live/page-menu', { method: 'POST', body: JSON.stringify({ source: state.source, item }) })).json();
      }
      if (answer.result !== 'landed') report(null, answer.result);
    };
    document.addEventListener('click', event => {
      const entry = event.target instanceof Element ? event.target.closest('[data-lsg-live-page]') : null;
      if (!entry || !more.contains(entry) || !page) return;
      more.hidden = true;
      button.setAttribute('aria-expanded', 'false');
      if (entry.dataset.lsgLivePluginPage != null) {
        // Logseq passes the page's name in lower case.
        window.logseqGardenerLiveHost?.runPageMenuItem(Number(entry.dataset.lsgLivePluginPage), entry.textContent, page.name.toLowerCase());
        return;
      }
      run(entry.dataset.lsgLivePage).catch(error => {
        console.error(error);
        report(null, 'refused');
      });
    });
    // A right-click on the page's title opens the same items at the pointer, as Logseq's
    // `page-title-custom-context-menu-content` lists `page-menu` there, before it looks at the
    // selection. Each entry clicks More's own, so both menus run one handler. The browser's
    // menu stays while zoomed or with no page state, when More has no page items.
    // https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L328-L359
    document.addEventListener('contextmenu', event => {
      const target = event.target;
      const title = main()?.querySelector(':scope > h1');
      if (!(target instanceof Element) || !title?.contains(target) || page == null || zoomed != null) return;
      event.preventDefault();
      event.stopPropagation();
      const x = event.pageX, y = event.pageY;
      (async () => {
        drawPlugins();
        await refresh();
        if (page == null || zoomed != null) return;
        // More's page items and the site's View as slides, in More's order, as More would show them.
        const entries = [...more.querySelectorAll('[data-lsg-live-page],[data-lsg-slides]')]
          .filter(entry => !entry.hidden && getComputedStyle(entry).display !== 'none');
        openBlockMenu('page', x, y, entries.map(entry => ({ label: entry.textContent, run: () => entry.click() })));
      })().catch(error => console.error(error));
    }, true);
    // A click on the page's title turns it into an input, as Logseq's `page-title` does, except
    // with Shift, on a journal, while zoomed, or on a page no Neovim buffer holds. `Enter` or
    // leaving the input acts on the name as Logseq's `blur-fn` does: the same name closes the
    // input, an empty one warns, and any other asks Logseq's question before `lsg lsp` sends the
    // rename to Neovim. Cancel, an empty name and a refused one put the old name back in the
    // input; `Escape` puts it back and closes the input.
    // https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L242-L356
    const renameTitle = title => {
      const old = page.name;
      const shown = [...title.childNodes];
      const input = Object.assign(document.createElement('input'), { type: 'text', value: old, className: 'lsg-live-title-input', autocomplete: 'off' });
      input.setAttribute('aria-label', 'Page name');
      title.replaceChildren(input);
      input.focus();
      input.setSelectionRange(old.length, old.length);
      let acting = false;
      let closed = false;
      const close = () => {
        if (closed) return;
        closed = true;
        if (title.isConnected) title.replaceChildren(...shown);
      };
      // A redraw of the page can replace the title, and the input with it.
      const putBack = () => {
        if (!input.isConnected) { closed = true; return; }
        input.value = old;
        input.focus();
      };
      const send = async (name, run) => (await ask('/_lsg/live/rename', {
        method: 'POST',
        body: JSON.stringify({ source: state.source, name, run }),
      })).json();
      const act = async () => {
        if (acting || closed) return;
        acting = true;
        try {
          let name = input.value.trim();
          // Logseq takes off double quotes around the name.
          if (name.length > 1 && name.startsWith('"') && name.endsWith('"')) name = name.slice(1, -1);
          if (name === old) { close(); return; }
          if (name === '') {
            showMsg('Illegal page name!', 'warning', { timeout: 6000 });
            putBack();
            return;
          }
          const check = await send(name, false);
          if (check.result === 'refused') {
            showMsg(check.message ?? reasons.refused, 'warning', { timeout: 6000 });
            putBack();
            return;
          }
          if (check.result !== 'landed') { close(); report(null, check.result); return; }
          if (check.kind === 'same') { close(); return; }
          const question = check.kind === 'merge'
            ? `Page “${name}” already exists, merge to it?`
            : `Do you really want to change the page name to “${name}”?`;
          if (!await confirmDialog(question)) { putBack(); return; }
          const answer = await send(name, true);
          if (answer.result === 'landed') {
            closed = true;
            if (title.isConnected) title.textContent = name;
            if (answer.route) state.go(answer.route);
            else showMsg('Neovim renamed the page. Open it again from Neovim with \\V to see it here.', 'warning', { timeout: 6000 });
            return;
          }
          close();
          // The index changed between the question and the answer.
          if (answer.result === 'same') return;
          if (answer.result === 'refused' && answer.message) showMsg(answer.message, 'warning', { timeout: 6000 });
          else if (answer.result !== 'landed') report(null, answer.result);
        } catch (error) {
          console.error(error);
          close();
          report(null, 'refused');
        } finally {
          acting = false;
        }
      };
      input.addEventListener('keydown', event => {
        if (event.isComposing) return;
        if (event.key === 'Enter') { event.preventDefault(); act(); }
      });
      input.addEventListener('keyup', event => {
        if (event.key === 'Escape' && !acting) close();
      });
      input.addEventListener('blur', () => {
        // The question's dialog takes the focus while `act` waits for the answer.
        if (!acting) act();
      });
    };
    // The page's state is asked again at each click, so the input holds the title Neovim has now.
    document.addEventListener('click', event => {
      const target = event.target;
      if (event.button !== 0 || event.shiftKey || !(target instanceof Element) || target.closest('input')) return;
      const title = main()?.querySelector(':scope > h1');
      if (!title?.contains(target) || zoomed != null) return;
      event.preventDefault();
      event.stopPropagation();
      (async () => {
        await refresh();
        if (page == null || page.journal || zoomed != null || !title.isConnected || title.querySelector('input')) return;
        renameTitle(title);
      })().catch(error => console.error(error));
    }, true);
    refresh();
  };

  notice(state.wait);
  enableChecks();
  pageMenu();
  listen();
})();
