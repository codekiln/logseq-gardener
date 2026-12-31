/** The live view: redraw the page as Neovim changes it, edit a block's text, and check a task. */
(() => {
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
    for (let item = found.parentElement?.closest('li'); item; item = item.parentElement?.closest('li')) {
      const details = item.querySelector(':scope > details');
      if (details && !details.open) details.open = true;
      item.classList.remove('folded');
      item.querySelector(':scope > .lsg-arrow')?.setAttribute('aria-expanded', 'true');
    }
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

  const apply = update => {
    // Neovim entered another page's buffer. A block being edited here keeps the page.
    if (update.follow != null) {
      if (!document.querySelector('.lsg-live-editor')) location.assign(update.follow);
      return;
    }
    // Neovim's cursor moved to another block of this page. A block being edited here keeps the
    // page still.
    if (update.cursor != null) {
      state.cursor = update.cursor;
      markCursor();
      return;
    }
    const host = window.logseqGardenerLiveHost;
    const structural = update.main != null || update.replace || update.splice;
    const old = state.version;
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
    // A redrawn block loses its mark, and a block Neovim just made may now be there to mark.
    if (structural) markCursor();
    if (structural || 'version' in update || 'source' in update) enableChecks();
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
    closed: 'The page is no longer open in Neovim.',
  };

  // Show the result of an edit that did not land beside its block, or above the page.
  const report = (item, result) => {
    const text = reasons[result] ?? 'The change did not land: ' + result;
    if (item?.isConnected) {
      const line = Object.assign(document.createElement('p'), { className: 'lsg-live-result', textContent: text });
      line.setAttribute('role', 'status');
      const children = item.querySelector(':scope > ul');
      if (children) children.before(line); else item.append(line);
      setTimeout(() => line.remove(), 6000);
    } else {
      notice(text);
      setTimeout(() => notice(state.wait), 6000);
    }
  };

  // A block's own nodes: everything but its anchors and its children's list.
  const kept = node => node.nodeType === 1 && (
    node.tagName === 'UL'
    || node.classList.contains('lsg-live-result')
    || (node.tagName === 'SPAN' && (node.id.startsWith('source-block-') || node.id.startsWith('block-') || node.hasAttribute('data-lsg-source'))));
  const ownNodes = item => [...item.childNodes].filter(node => !kept(node));

  const edit = async item => {
    if (item.querySelector(':scope > .lsg-live-editor')) return;
    const line = Number(item.dataset.lsgLine);
    const version = state.version;
    const query = new URLSearchParams({ source: state.source, line: String(line), version: String(version) });
    const response = await ask('/_lsg/live/block?' + query);
    const answer = await response.json().catch(() => ({ result: 'refused' }));
    if (!response.ok) { report(item, answer.result); return; }
    const own = ownNodes(item);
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
    const close = () => {
      editor.remove();
      hidden.replaceWith(...hidden.childNodes);
    };
    let sent = false;
    const send = async () => {
      if (sent) return;
      sent = true;
      if (editor.value === answer.text) { close(); return; }
      editor.readOnly = true;
      const body = JSON.stringify({ source: state.source, line, version, content: editor.value });
      const result = await ask('/_lsg/live/edit', { method: 'POST', body })
        .then(response => response.json())
        .catch(() => ({ result: 'refused' }));
      // A landed edit redraws the block from Neovim's change.
      if (result.result === 'landed') {
        if (editor.isConnected) close();
        return;
      }
      if (editor.isConnected) close();
      report(item, result.result);
    };
    editor.addEventListener('keydown', event => {
      if (event.key === 'Escape') { event.preventDefault(); sent = true; close(); }
      else if (event.key === 'Enter' && !event.shiftKey && !event.isComposing) { event.preventDefault(); send(); }
    });
    editor.addEventListener('input', () => { editor.rows = Math.max(1, editor.value.split('\n').length); });
    editor.addEventListener('blur', () => { if (!sent) { sent = true; close(); } });
  };

  // A click on a block's text, away from its links and controls, edits the block.
  document.addEventListener('click', event => {
    const target = event.target;
    if (!(target instanceof Element) || state.version == null || !state.source) return;
    if (target.closest('a,button,input,textarea,select,summary,audio,video,iframe,label,.lsg-live-editor')) return;
    if (String(window.getSelection?.() ?? '')) return;
    const item = target.closest('li[data-lsg-line]');
    if (!item || !outline()?.contains(item)) return;
    event.preventDefault();
    edit(item);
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

  notice(state.wait);
  enableChecks();
  listen();
})();
