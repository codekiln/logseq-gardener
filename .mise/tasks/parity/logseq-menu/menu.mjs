// Open a garden in the Logseq 0.10.15 desktop app, headless, type `[[` and each query into a
// block, and print what Logseq's `[[` menu offers for each query as JSON:
//
//   {"pages": <pages Logseq knows>, "menus": {"<query>": [{"name": "Fruit/Apple"}, {"name": "fru", "new_page": true}]}}
//
// Usage: node menu.mjs <Logseq executable> <empty HOME> <garden> <query>...
//
// Logseq opens a folder through Electron's folder dialog, so the main process's
// `dialog.showOpenDialog` is replaced by one that answers with the garden. Logseq writes
// into the folder it opens (its cache and a page for the block typed into), so pass a copy.
import { _electron } from 'playwright';

const [app, home, garden, ...queries] = process.argv.slice(2);
if (!app || !home || !garden) {
  console.error('usage: node menu.mjs <Logseq executable> <empty HOME> <garden> <query>...');
  process.exit(2);
}
const START_TIMEOUT_MS = 120_000;
const PARSE_TIMEOUT_MS = 1_800_000;
const POLL_MS = 2_000;
const STABLE_POLLS = 3;
const TYPE_DELAY_MS = 50;
const MENU_SETTLE_MS = 2_500;
const SCRATCH_PAGE = 'lsg-parity-menu';

const electron = await _electron.launch({
  executablePath: app,
  args: ['--no-sandbox', '--ozone-platform=headless'],
  env: { ...process.env, HOME: home, XDG_CONFIG_HOME: `${home}/.config` },
});
try {
  await electron.evaluate(({ dialog }, folder) => {
    dialog.showOpenDialog = async () => ({ canceled: false, filePaths: [folder] });
  }, garden);
  const win = await electron.firstWindow();
  await win.waitForFunction(() => window.logseq?.api && document.body.innerText.includes('Journals'), null,
    { timeout: START_TIMEOUT_MS });
  await win.goto(win.url().split('#')[0] + '#/repo/add');
  const choose = win.getByText('Choose a folder', { exact: true });
  await choose.waitFor({ timeout: START_TIMEOUT_MS });
  // Choosing the folder starts the parse, which holds up navigation; the loop below waits for it.
  await choose.click({ noWaitAfter: true });

  // Logseq has parsed the folder when its parsing state for the graph is empty and the
  // number of pages it knows stops changing.
  const started = Date.now();
  let pages = -1;
  for (let stable = 0; stable < STABLE_POLLS;) {
    if (Date.now() - started > PARSE_TIMEOUT_MS) throw new Error('Logseq did not finish parsing the garden');
    await win.waitForTimeout(POLL_MS);
    const now = await win.evaluate((folder) => {
      const api = window.logseq.api;
      if (api.get_current_graph()?.path !== folder) return -1;
      const parsing = Object.values(api.get_state_from_store('graph/parsing-state') || {})
        .some((state) => state && Object.keys(state).length > 0);
      return parsing ? -1 : (api.get_all_pages() || []).length;
    }, garden);
    stable = now > 0 && now === pages ? stable + 1 : 0;
    pages = now;
  }
  process.stderr.write(`Logseq knows ${pages} pages\n`);

  await win.evaluate(async (name) => {
    const api = window.logseq.api;
    await api.create_page(name, null, { redirect: true, createFirstBlock: false });
    const block = await api.append_block_in_page(name, '');
    await api.edit_block(block.uuid);
  }, SCRATCH_PAGE);
  const menus = {};
  for (const query of queries) {
    const editor = win.locator('textarea').first();
    await editor.waitFor({ timeout: 10_000 });
    await editor.fill('');
    await win.keyboard.type('[[', { delay: TYPE_DELAY_MS });
    await win.keyboard.type(query, { delay: TYPE_DELAY_MS });
    await win.waitForTimeout(MENU_SETTLE_MS);
    // Each item is `a.menu-link`; its row holds a prefix (`New page:` on the item that
    // creates a page) and the page's name.
    menus[query] = await win.evaluate(() => [...document.querySelectorAll('#ui__ac-inner a.menu-link')].map((item) => {
      const parts = [...(item.querySelector('.space-x-1')?.children || [])].map((part) => part.innerText.trim());
      const [prefix, name] = parts.length >= 2 ? parts : ['', item.innerText.trim()];
      return prefix.startsWith('New page') ? { name, new_page: true } : { name };
    }));
    await win.keyboard.press('Escape');
    await win.evaluate(async (name) => {
      const api = window.logseq.api;
      const blocks = await api.get_page_blocks_tree(name);
      await api.edit_block(blocks[blocks.length - 1].uuid);
    }, SCRATCH_PAGE);
  }
  console.log(JSON.stringify({ pages, menus }, null, 2));
} finally {
  await electron.close();
}
