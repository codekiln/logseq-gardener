// Scratch: read Logseq 0.10.15's property value menu headless.
import { _electron } from 'playwright';
const [app, home, garden] = process.argv.slice(2);
const cases = [
  ['tags', ''], ['tags', 'a'], ['tags', 'ze'], ['tags', 'del'],
  ['alias', ''], ['alias', 'z'], ['color', ''], ['tags', '[[ze'], ['tags', '#zu'],
];
const electron = await _electron.launch({ executablePath: app, args: ['--no-sandbox', '--ozone-platform=headless'],
  env: { ...process.env, HOME: home, XDG_CONFIG_HOME: `${home}/.config` } });
const read = (win) => win.evaluate(() => {
  const ac = document.querySelector('#ui__ac') || document.querySelector('#ui__ac-inner');
  const box = document.querySelector('.absolute-modal, .ui__modal, #ui__ac');
  return {
    items: [...document.querySelectorAll('#ui__ac-inner a.menu-link')].map((i) => i.innerText.trim().replace(/\s+/g, ' ')),
    text: (document.querySelector('.absolute-modal') || ac)?.innerText?.trim().replace(/\s+/g, ' ') || null,
    value: document.querySelector('textarea')?.value,
  };
});
try {
  await electron.evaluate(({ dialog }, folder) => { dialog.showOpenDialog = async () => ({ canceled: false, filePaths: [folder] }); }, garden);
  const win = await electron.firstWindow();
  await win.waitForFunction(() => window.logseq?.api && document.body.innerText.includes('Journals'), null, { timeout: 120000 });
  await win.goto(win.url().split('#')[0] + '#/repo/add');
  const choose = win.getByText('Choose a folder', { exact: true });
  await choose.waitFor({ timeout: 120000 }); await choose.click();
  await win.waitForTimeout(15000);
  process.stderr.write(`pages: ${(await win.evaluate(() => window.logseq.api.get_all_pages().map((p) => p['original-name'])) ).join(' | ')}\n`);
  const out = [];
  for (const [key, q] of cases) {
    await win.evaluate(async () => {
      const api = window.logseq.api;
      await api.create_page('scratch-' + Math.random().toString(36).slice(2), null, { redirect: true, createFirstBlock: false });
      const page = api.get_current_page();
      const b = await api.append_block_in_page(page.originalName || page['original-name'], '');
      await api.edit_block(b.uuid);
    });
    await win.locator('textarea').first().waitFor({ timeout: 10000 });
    await win.keyboard.type('::', { delay: 80 });
    await win.waitForTimeout(800);
    await win.keyboard.type(key, { delay: 80 });
    await win.waitForTimeout(1500);
    const propMenu = await read(win);
    await win.keyboard.press('Enter');
    await win.waitForTimeout(1500);
    await win.keyboard.type(q, { delay: 80 });
    await win.waitForTimeout(2500);
    out.push({ key, q, propMenu, valueMenu: await read(win) });
    await win.keyboard.press('Escape'); await win.keyboard.press('Escape');
  }
  console.log(JSON.stringify(out, null, 2));
} finally { await electron.close(); }
