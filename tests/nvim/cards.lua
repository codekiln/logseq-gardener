-- `<localleader>f` and `:Lsg cards`: pick a deck, review its due cards with Logseq's keys,
-- preview and shuffle a deck, and check what each score, reset and review summary writes, on a copy of the LSP fixture garden with the flashcard pages
-- `mise run lsp:nvim-check` adds. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local buf = vim.api.nvim_get_current_buf()
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) > 0
end, 50) then
  fail("no logseq_gardener client attached")
end
local root = vim.uv.fs_realpath(vim.fn.getcwd())
local cards = require("lsg.cards")

local messages = {}
vim.notify = function(message)
  messages[#messages + 1] = message
end

local function press(keys)
  vim.api.nvim_feedkeys(vim.keycode(keys), "mtx", false)
end

local function wait_for(what, check)
  if not vim.wait(20000, check, 50) then
    fail("timed out waiting for " .. what .. "; messages: " .. vim.inspect(messages))
  end
end

local function shown()
  local review = cards.current
  return table.concat(vim.api.nvim_buf_get_lines(review.buf, 0, -1, false), "\n"),
    vim.api.nvim_win_get_config(review.win)
end

local function title_text(config)
  local parts = {}
  for _, chunk in ipairs(config.title or {}) do
    parts[#parts + 1] = chunk[1]
  end
  return table.concat(parts)
end

local function footer_text(config)
  local parts = {}
  for _, chunk in ipairs(config.footer or {}) do
    parts[#parts + 1] = chunk[1]
  end
  return table.concat(parts)
end

local function disk(path)
  return table.concat(vim.fn.readfile(root .. "/" .. path), "\n")
end

-- The picker lists each deck with its counts, then All.
local listed
vim.ui.select = function(items, opts, on_choice)
  listed = vim.tbl_map(opts.format_item, items)
  for _, item in ipairs(items) do
    if item.query == "[[vim]]" then
      on_choice(item)
    end
  end
end
press("\\f")
wait_for("the deck picker", function()
  return listed ~= nil
end)
if not vim.list_contains(listed, "[[vim]]  2/3") or listed[#listed] ~= "All  4/6" then
  fail("the picker listed " .. vim.inspect(listed))
end
say("the picker listed " .. table.concat(listed, ", "))

wait_for("the review window", function()
  return cards.current ~= nil and vim.api.nvim_win_is_valid(cards.current.win)
end)
local text, config = shown()
if not title_text(config):find("[[vim]] · 2 due", 1, true) then
  fail("the title reads " .. title_text(config))
end
if text ~= "Vim Folds\n\nWhat does zo do? [[vim]]" then
  fail("the first card shows " .. vim.inspect(text))
end
if not footer_text(config):find("s Show answers", 1, true) then
  fail("the footer reads " .. footer_text(config))
end
-- Scoring keys do nothing before the answer shows.
press("r")
if cards.current.index ~= 1 then
  fail("r scored a card whose answer was hidden")
end
press("s")
text, config = shown()
if not text:find("- Opens a fold", 1, true) or not footer_text(config):find("r Remembered", 1, true) then
  fail("s showed " .. vim.inspect(text) .. " with footer " .. footer_text(config))
end
press("r")
wait_for("the next card", function()
  return cards.current.index == 2
end)
local page = disk("pages/Vim Folds.md")
if not page:find("What does zo do%? #card %[%[vim%]%]\n  id:: [^\n]+\n  card%-last%-interval:: 4\n  card%-repeats:: 1\n  card%-ease%-factor:: 2%.6\n  card%-next%-schedule:: ") then
  fail("Remembered wrote " .. page)
end
local page_buf = vim.fn.bufnr(root .. "/pages/Vim Folds.md")
if page_buf ~= -1 and vim.api.nvim_buf_is_loaded(page_buf) then
  fail("the page the edit loaded stayed loaded")
end
if disk("logseq/srs-of-matrix.edn") ~= "{0 {2.5 4.14}}" then
  fail("the matrix reads " .. disk("logseq/srs-of-matrix.edn"))
end
text, config = shown()
if not title_text(config):find("1 due", 1, true) then
  fail("after one score the title reads " .. title_text(config))
end
say("r wrote the schedule into pages/Vim Folds.md and the matrix, and the title reads " .. title_text(config))

-- A page with unsaved changes gets the edit in its buffer, and the file waits for a save.
local review_win = cards.current.win
vim.cmd("split " .. vim.fn.fnameescape(root .. "/pages/Vim Folds.md"))
local unsaved = vim.api.nvim_get_current_buf()
vim.api.nvim_buf_set_lines(unsaved, -1, -1, false, { "- An unsaved thought" })
local before = disk("pages/Vim Folds.md")
wait_for("the server to see the buffer", function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = unsaved }) > 0
end)
vim.api.nvim_set_current_win(review_win)
press("s")
press("f")
wait_for("the last card", function()
  return cards.current.index == 3
end)
local lines = table.concat(vim.api.nvim_buf_get_lines(unsaved, 0, -1, false), "\n")
if not lines:find("card-last-score:: 1", 1, true) or not lines:find("- An unsaved thought", 1, true) then
  fail("the unsaved buffer holds " .. lines)
end
if not vim.bo[unsaved].modified or disk("pages/Vim Folds.md") ~= before then
  fail("the unsaved page was written")
end
text = shown()
if not text:find(cards.finished, 1, true) then
  fail("after the last card the window shows " .. vim.inspect(text))
end
say("f put the schedule beside the unsaved changes and left the file for the reader to save")
press("q")
if vim.api.nvim_win_is_valid(review_win) then
  fail("q left the window open")
end
vim.cmd("bwipeout! " .. unsaved)

-- A cloze shows as [...] until the second s.
cards.current = nil
vim.cmd("Lsg cards All")
wait_for("the All review", function()
  return cards.current ~= nil and vim.api.nvim_win_is_valid(cards.current.win)
end)
local found = false
for _ = 1, 6 do
  text = shown()
  if text:find("Use [...] to open a fold", 1, true) then
    found = true
    break
  end
  press("s")
  if not shown():find("Use", 1, true) then
    press("s")
  end
  press("t")
  vim.wait(2000, function()
    return not cards.current.busy
  end, 20)
end
if not found then
  fail("no card showed the hidden cloze")
end
press("s")
text = shown()
if not text:find("Use [zo] to open a fold", 1, true) then
  fail("s revealed " .. vim.inspect(text))
end
say("the cloze card showed [...] and then [zo]")
press("q")

-- A deck with nothing due says when to come back.
cards.current = nil
vim.cmd("Lsg cards [[later]]")
wait_for("the empty review", function()
  return cards.current ~= nil and vim.api.nvim_win_is_valid(cards.current.win)
end)
text = shown()
if not text:find("No cards due in [[later]].", 1, true) or not text:find("2999-01-01T00:00:00.000Z", 1, true) then
  fail("the empty deck shows " .. vim.inspect(text))
end
say("an empty deck showed: " .. text:gsub("\n+", " "))
-- P previews every card, due or not; R resets the shown card and keeps it on screen.
press("P")
wait_for("the preview", function()
  return not cards.current.busy and cards.current.preview and not cards.current.empty
end)
text, config = shown()
if text ~= "Cloze\n\nLater card [[later]]" or not title_text(config):find("[[later]] · preview 1/1", 1, true) then
  fail("the preview shows " .. vim.inspect(text) .. " titled " .. title_text(config))
end
if not footer_text(config):find("n Next", 1, true) or not footer_text(config):find("R Reset", 1, true) then
  fail("the preview footer reads " .. footer_text(config))
end
press("r")
if cards.current.index ~= 1 or cards.current.busy then
  fail("r scored a card in preview")
end
press("R")
wait_for("the reset", function()
  return not cards.current.busy and cards.current.notice ~= nil
end)
page = disk("pages/Cloze.md")
if
  not page:find(
    "- Later card #card [[later]]\n  card-repeats:: 0\n  card-next-schedule:: nil\n  card-last-interval:: -1\n  card-ease-factor:: 2.5\n  card-last-reviewed:: nil\n  card-last-score:: nil",
    1,
    true
  )
then
  fail("R wrote " .. page)
end
text = shown()
if not text:find("Later card", 1, true) or not text:find("Reset: this card is due now.", 1, true) then
  fail("after R the window shows " .. vim.inspect(text))
end
say("P previewed the card that was not due, and R reset its schedule in pages/Cloze.md")
press("P")
wait_for("the review again", function()
  return not cards.current.busy and not cards.current.preview
end)
text, config = shown()
if not text:find("Later card", 1, true) or not title_text(config):find("[[later]] · 1 due", 1, true) then
  fail("after the reset the review shows " .. vim.inspect(text) .. " titled " .. title_text(config))
end
say("P again reviewed the due cards, the reset card among them")
press("q")

-- S shuffles the cards after the shown one, and each card still comes up once.
cards.current = nil
vim.cmd("Lsg cards [[vim]]")
wait_for("the [[vim]] review", function()
  return cards.current ~= nil and vim.api.nvim_win_is_valid(cards.current.win)
end)
press("P")
wait_for("the [[vim]] preview", function()
  return not cards.current.busy and cards.current.preview and #cards.current.cards == 3
end)
local first = shown()
press("S")
text, config = shown()
if text ~= first or not title_text(config):find("shuffled", 1, true) then
  fail("S changed the shown card or the title: " .. title_text(config))
end
local fronts = {}
for _ = 1, 3 do
  fronts[#fronts + 1] = shown():match("\n\n([^\n]+)")
  press("n")
end
table.sort(fronts)
if
  not vim.deep_equal(fronts, { "What does za do? [[vim]]", "What does zc do? [[vim]]", "What does zo do? [[vim]]" })
then
  fail("the shuffled preview showed " .. vim.inspect(fronts))
end
if not shown():find(cards.finished, 1, true) then
  fail("n after the last card shows " .. vim.inspect(shown()))
end
say("S shuffled the preview, and n showed each card of [[vim]] once")
press("q")
-- A review of a deck picked or named on the command line writes no summary, as Logseq's
-- review from `g f` writes none.
if disk("pages/Decks.md"):find("Summary:", 1, true) then
  fail("a review of a named deck wrote a summary: " .. disk("pages/Decks.md"))
end
-- On a `{{cards}}` block, \f reviews that block's deck with no picker, as a click on the
-- block does in Logseq.
cards.current = nil
listed = nil
vim.cmd("edit " .. vim.fn.fnameescape(root .. "/pages/Decks.md"))
local decks_buf = vim.api.nvim_get_current_buf()
wait_for("the server on Decks.md", function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = decks_buf }) > 0
end)
vim.api.nvim_win_set_cursor(0, { 2, 4 })
press("\\f")
wait_for("the review of the deck under the cursor", function()
  return cards.current ~= nil and vim.api.nvim_win_is_valid(cards.current.win)
end)
if listed ~= nil or cards.current.deck ~= "[[later]]" then
  fail("\\f on {{cards [[later]]}} opened " .. vim.inspect(cards.current.deck) .. " after the picker " .. vim.inspect(listed))
end
say("\\f on {{cards [[later]]}} opened the review of [[later]] with no picker")
-- Scoring the deck's last card writes Logseq's summary under the block and saves the page.
press("s")
press("r")
wait_for("the review summary", function()
  return not cards.current.busy and (cards.current.notice or ""):find("review summary", 1, true) ~= nil
end)
page = disk("pages/Decks.md")
if
  not page:find(
    "- {{cards [[later]]}}\n\t- Summary: 1 items, 1 review counts [[",
    1,
    true
  ) or not page:find("]]\n\t\t- Remembered:   1 (100%)\n\t\t- Forgotten :   0 (0%)", 1, true)
then
  fail("the summary reads " .. page)
end
if vim.bo[decks_buf].modified then
  fail("the summary left Decks.md unsaved")
end
text = shown()
if not text:find(cards.finished, 1, true) or not text:find("Wrote a review summary under {{cards [[later]]}}.", 1, true) then
  fail("after the summary the window shows " .. vim.inspect(text))
end
say("the last score of the [[later]] review wrote Logseq's summary under {{cards [[later]]}}")
press("q")
-- `:Lsg cards ` completes every deck. When a pairing plugin such as LazyVim's mini.pairs has
-- closed `[[` after the cursor, the completed deck leaves its own `]]` off (#1533).
local commands = require("lsg.commands")
local all = commands.complete("", "Lsg cards ", #"Lsg cards ")
if not (vim.list_contains(all, "[[vim]]") and vim.list_contains(all, "[[later]]") and vim.list_contains(all, "All")) then
  fail(":Lsg cards completed " .. vim.inspect(all))
end
local typed = "Lsg cards [[v"
local closed = commands.complete("[[v", typed .. "]]", #typed)
if not vim.deep_equal(closed, { "[[vim" }) then
  fail(":Lsg cards [[v with ]] after the cursor completed " .. vim.inspect(closed))
end
if not vim.deep_equal(commands.complete("[[v", typed, #typed), { "[[vim]]" }) then
  fail(":Lsg cards [[v completed without the closing ]]")
end
say(":Lsg cards completes every deck, and leaves off a ]] already after the cursor")

vim.cmd("qall!")
