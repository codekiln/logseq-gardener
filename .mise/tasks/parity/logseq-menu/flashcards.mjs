// Open a garden in the Logseq 0.10.15 desktop app, headless, open the Flashcards review of all
// cards, and review the due cards in order with the given scores: for each card it shows the
// answers and presses the score's button, as a person would. Prints, as JSON, the due count
// Logseq showed before the review and the scores it gave:
//
//   {"due": 2, "scored": ["r", "f"]}
//
// Usage: node flashcards.mjs <Logseq executable> <empty HOME> <garden> <score>...
// where each score is f (Forgotten), t (Took a while to recall) or r (Remembered).
//
// Logseq writes the cards' properties and logseq/srs-of-matrix.edn into the folder it opens,
// so pass a copy. The app opens the folder the way menu.mjs does.
import { _electron } from 'playwright';

const [app, home, garden, ...scores] = process.argv.slice(2);
if (!app || !home || !garden) {
  console.error('usage: node flashcards.mjs <Logseq executable> <empty HOME> <garden> <score>...');
  process.exit(2);
}
const START_TIMEOUT_MS = 120_000;
const PARSE_TIMEOUT_MS = 300_000;
const POLL_MS = 1_000;
const STABLE_POLLS = 3;
const WRITE_SETTLE_MS = 4_000;
const BUTTONS = { f: '#card-forgotten', t: '#card-recall', r: '#card-remembered' };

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
  await choose.click();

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
  // Logseq loads logseq/srs-of-matrix.edn with the graph; give it a moment.
  await win.waitForTimeout(2_000);

  // `g f`, Logseq's key for the flashcards, opens the review of all cards.
  await win.keyboard.press('Escape');
  await win.locator('#main-content-container').first().click({ position: { x: 5, y: 5 } }).catch(() => {});
  await win.keyboard.press('Escape');
  await win.keyboard.press('g');
  await win.keyboard.press('f');
  const modal = win.locator('#cards-modal');
  await modal.waitFor({ timeout: 30_000 });
  await win.waitForTimeout(1_000);
  const counter = await win.locator('.cards-review .cards-title').first().innerText();
  const due = Number((counter.match(/(\d+)\s*\/\s*\d+/) || [])[1] ?? NaN);
  const scored = [];
  for (const score of scores) {
    // Show answers, and clozes when the card has them, until the score buttons appear.
    for (let shown = 0; shown < 3 && !(await win.locator(BUTTONS[score]).isVisible()); shown += 1) {
      await win.locator('#card-answers').click();
      await win.waitForTimeout(300);
    }
    await win.locator(BUTTONS[score]).click();
    scored.push(score);
    await win.waitForTimeout(1_000);
  }
  await win.waitForTimeout(WRITE_SETTLE_MS);
  console.log(JSON.stringify({ due, scored }));
} finally {
  await electron.close();
}
