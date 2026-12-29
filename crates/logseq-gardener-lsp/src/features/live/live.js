/** The live view: redraw the page as Neovim changes it, and edit a block's text. */
(() => {
  const settingsElement = document.querySelector('script[data-lsg-live]');
  if (!settingsElement || window.logseqGardenerLive) return;
  window.logseqGardenerLive = true;
  const state = JSON.parse(settingsElement.textContent);
  const main = () => document.querySelector('main');
  const outline = () => main()?.querySelector(':scope > ul.outline');
  const names = ['Properties', 'Outline', 'References', 'Theme', 'Queries', 'Sidebar'];
  // lsg's page scripts set up new elements as they set up a new page.
  const init = element => {
    for (const name of names) {
      try { window['logseqGardenerInit' + name]?.(element); } catch (error) { console.error(error); }
    }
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
  const placeAnchors = anchors => {
    const spans = outline()?.querySelectorAll('span[data-lsg-source], span[id^="source-block-"]') ?? [];
    spans.forEach((span, index) => {
      const anchor = anchors[index];
      if (!anchor) return;
      span.removeAttribute('data-lsg-source');
      span.id = 'source-block-' + anchor[0];
      const item = span.parentElement;
      if (item?.tagName !== 'LI') return;
      if (anchor[1] == null) item.removeAttribute('data-lsg-line');
      else item.dataset.lsgLine = anchor[1];
    });
  };

  const apply = update => {
    if (update.main != null) {
      const element = main();
      if (element) {
        element.innerHTML = update.main;
        init(element);
      }
    }
    if (update.splice) {
      const list = outline();
      if (list) {
        const { start, remove, insert } = update.splice;
        const items = [...list.children];
        const before = items[start + remove] ?? null;
        items.slice(start, start + remove).forEach(item => item.remove());
        for (const html of insert) {
          const fragment = parse(html);
          const added = [...fragment.children];
          list.insertBefore(fragment, before);
          added.forEach(init);
        }
      }
    }
    if (update.anchors) placeAnchors(update.anchors);
    if ('serial' in update) state.serial = update.serial;
    if ('version' in update) state.version = update.version;
    if ('source' in update) state.source = update.source;
    if ('wait' in update) {
      state.wait = update.wait;
      notice(update.wait);
    }
  };

  const listen = () => {
    const query = new URLSearchParams({ route: state.route, serial: String(state.serial) });
    const stream = new EventSource('/_lsg/live/events?' + query);
    stream.onmessage = event => {
      try { apply(JSON.parse(event.data)); } catch (error) { console.error(error); }
    };
    stream.onopen = () => notice(state.wait);
    stream.onerror = () => {
      if (stream.readyState === EventSource.CLOSED) notice('The live view stopped. Open the page again from Neovim with \\V.');
    };
  };

  const ask = (path, options = {}) => fetch(path, {
    ...options,
    cache: 'no-store',
    headers: { 'X-Lsg-Live-Token': state.token, 'Content-Type': 'application/json' },
  });

  const reasons = {
    stale: 'The page changed in Neovim before this edit arrived, so Neovim did not apply it.',
    refused: 'Neovim refused the edit.',
    timeout: 'Neovim did not confirm the edit in time.',
    closed: 'The page is no longer open in Neovim.',
  };

  // Show the result of an edit that did not land beside its block, or above the page.
  const report = (item, result) => {
    const text = reasons[result] ?? 'The edit did not land: ' + result;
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
  const ownNodes = item => [...item.childNodes].filter(node =>
    !(node.nodeType === 1 && (node.tagName === 'UL' || (node.tagName === 'SPAN' && (node.id?.startsWith('source-block-') || node.id?.startsWith('block-') || node.hasAttribute('data-lsg-source')))) || node.classList?.contains('lsg-live-result'))));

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

  notice(state.wait);
  listen();
})();
