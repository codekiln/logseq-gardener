-- The Logseq link under the cursor, on pages/Recipes.md of a copy of the LSP fixture garden: the
-- `ir` and `ar` text objects, `\yl` that copies the link as a reference, and `\l`, the menu of
-- what can be done with the link. Run by `mise run lsp:nvim-check`.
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
-- Wait until the server answers a request on the page, so it has indexed the Logseq graph.
local client = vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf })[1]
if not vim.wait(20000, function()
  local answer = client:request_sync("textDocument/documentSymbol", {
    textDocument = vim.lsp.util.make_text_document_params(buf),
  }, 1000, buf)
  return answer and answer.result and #answer.result > 0
end, 100) then
  fail("the server answered no document symbols for pages/Recipes.md")
end

-- Put the cursor on `needle` on the line holding it, `offset` bytes in.
local function cursor_on(needle, offset)
  for lnum, line in ipairs(vim.api.nvim_buf_get_lines(buf, 0, -1, false)) do
    local col = line:find(needle, 1, true)
    if col then
      vim.api.nvim_win_set_cursor(0, { lnum, col - 1 + (offset or 0) })
      return
    end
  end
  fail("pages/Recipes.md has no " .. needle)
end

-- Give a block of the page its own `id::` and a block a planning date, and wait until the server
-- sees them.
for lnum, line in ipairs(vim.api.nvim_buf_get_lines(buf, 0, -1, false)) do
  if line == "- Ideas" then
    vim.api.nvim_buf_set_lines(buf, lnum, lnum, false, {
      "  id:: 66f1a2b0-0000-4000-8000-000000000005",
      "  due_date:: [[Fruit/Apple]]",
      "\t- TODO Plant a quince",
      "\t  SCHEDULED: <2026-01-03 Sat>",
    })
    break
  end
end
if not vim.wait(20000, function()
  local params = vim.lsp.util.make_position_params(0, client.offset_encoding)
  for lnum, line in ipairs(vim.api.nvim_buf_get_lines(buf, 0, -1, false)) do
    local col = line:find("66f1a2b0-0000-4000-8000-000000000005", 1, true)
    if col then
      params.position = { line = lnum - 1, character = col + 1 }
    end
  end
  local answer = client:request_sync("textDocument/documentHighlight", params, 1000, buf)
  return answer and type(answer.result) == "table" and #answer.result > 0
end, 100) then
  fail("the server highlighted nothing on the new id:: value")
end

local function yank(keys)
  vim.fn.setreg('"', "")
  vim.api.nvim_feedkeys(vim.keycode(keys), "mtx", false)
  return vim.fn.getreg('"')
end

local cases = {
  { "[[Malus]]", 4, "Malus", "[[Malus]]", "[[Malus]]" },
  { "#[[multi word]]", 5, "multi word", "#[[multi word]]", "[[multi word]]" },
  { "#sweet", 2, "sweet", "#sweet", "[[sweet]]" },
  {
    "((66f1a2b0-0000-4000-8000-000000000002))",
    6,
    "66f1a2b0-0000-4000-8000-000000000002",
    "((66f1a2b0-0000-4000-8000-000000000002))",
    "((66f1a2b0-0000-4000-8000-000000000002))",
  },
  -- The link of `[label]([[Page]])` is the `[[Page]]` inside the parentheses.
  { "[[Fruit/Pear]])", 3, "Fruit/Pear", "[[Fruit/Pear]]", "[[Fruit/Pear]]" },
  -- A block's own `id::` value names the block.
  {
    "66f1a2b0-0000-4000-8000-000000000005",
    4,
    "66f1a2b0-0000-4000-8000-000000000005",
    "66f1a2b0-0000-4000-8000-000000000005",
    "((66f1a2b0-0000-4000-8000-000000000005))",
  },
  -- A property key names the page Logseq makes for the key.
  { "type:: recipe", 1, "type", "type", "[[type]]" },
  -- A property key written with `_` names the page Logseq makes with `-`.
  { "due_date::", 1, "due_date", "due_date", "[[due-date]]" },
  -- A planning date names its day's journal, but has no reference to paste.
  { "<2026-01-03 Sat>", 3, "<2026-01-03 Sat>", "<2026-01-03 Sat>", "" },
}
for _, case in ipairs(cases) do
  local needle, offset, inner, around, reference = unpack(case)
  cursor_on(needle, offset)
  local got = yank("yir")
  if got ~= inner then
    fail(("yir on %s copied %q, expected %q"):format(needle, got, inner))
  end
  cursor_on(needle, offset)
  got = yank("yar")
  if got ~= around then
    fail(("yar on %s copied %q, expected %q"):format(needle, got, around))
  end
  cursor_on(needle, offset)
  vim.fn.setreg('"', "")
  vim.api.nvim_feedkeys(vim.keycode("\\yl"), "mtx", false)
  if vim.fn.getreg('"') ~= reference then
    fail(("\\yl on %s copied %q, expected %q"):format(needle, vim.fn.getreg('"'), reference))
  end
end
say("yir, yar and \\yl copy the name, the whole link and the reference of [[Malus]], #[[multi word]], #sweet, a ((block ref)), [label]([[Page]]), an id:: value, a property key, a key written with _ and a planning date")

-- `var` selects the link in visual mode, and `cir` changes the page name inside the brackets.
cursor_on("[[Fruit/Apple]]", 3)
vim.api.nvim_feedkeys(vim.keycode("var<Esc>"), "mtx", false)
local first, last = vim.fn.col("'<"), vim.fn.col("'>")
local line = vim.fn.getline(".")
if line:sub(first, last) ~= "[[Fruit/Apple]]" then
  fail("var selected " .. line:sub(first, last))
end
vim.api.nvim_feedkeys(vim.keycode("cirFruit/Pear<Esc>"), "mtx", false)
if not vim.fn.getline("."):find("see [[Fruit/Pear]] and", 1, true) then
  fail("cir left " .. vim.fn.getline("."))
end
vim.cmd("silent undo")
say("var selects [[Fruit/Apple]] and cir changes its page name")

-- On plain text, the text objects change nothing and say so.
cursor_on("Peel four", 1)
local before = vim.api.nvim_buf_get_lines(buf, 0, -1, false)
vim.api.nvim_feedkeys(vim.keycode("dar"), "mtx", false)
if not vim.deep_equal(vim.api.nvim_buf_get_lines(buf, 0, -1, false), before) then
  fail("dar on plain text changed the page")
end
say("dar on plain text changes nothing")

-- `\l` lists what can be done with the link, with each entry's own key, and offers the server's
-- code action that creates the page when the page has no file. This check runs without LazyVim,
-- so the menu shows Neovim's default LSP keys.
local function menu_on(needle, offset)
  local items
  local original_select = vim.ui.select
  vim.ui.select = function(entries, opts, on_choice)
    items = {}
    for _, entry in ipairs(entries) do
      items[#items + 1] = opts.format_item(entry)
    end
    on_choice(nil)
  end
  cursor_on(needle, offset)
  vim.api.nvim_feedkeys(vim.keycode("\\l"), "mtx", false)
  vim.ui.select = original_select
  if not items then
    fail("\\l showed no menu on " .. needle)
  end
  return table.concat(items, "\n")
end

local menu = menu_on("[[Fruit/Quince]]", 3)
for _, want in ipairs({ "Open the page  CTRL-]", "List its references  grr", "Rename the page  grn", "Copy its reference  \\yl", "Create the page Fruit/Quince  gra" }) do
  if not menu:find(want, 1, true) then
    fail("\\l on [[Fruit/Quince]] lacks " .. want .. ":\n" .. menu)
  end
end
say("\\l on [[Fruit/Quince]] lists open, references, hover, rename, copy and creating the page")

-- On a block's own `id::` value, the menu acts on the block, which has no name to rename.
menu = menu_on("66f1a2b0-0000-4000-8000-000000000005", 4)
if not menu:find("Open the block", 1, true) or menu:find("Rename", 1, true) then
  fail("\\l on an id:: value did not act on the block:\n" .. menu)
end
say("\\l on an id:: value opens the block and offers no rename")

-- The menu shows the key the person set for copying the reference, and none when it is unset.
local lsg = require("lsg")
local copy_link = lsg.config.keys.copy_link
lsg.config.keys.copy_link = "gy"
menu = menu_on("[[Fruit/Quince]]", 3)
if not menu:find("Copy its reference  gy", 1, true) then
  fail("\\l with copy_link = gy shows:\n" .. menu)
end
lsg.config.keys.copy_link = false
menu = menu_on("[[Fruit/Quince]]", 3)
if not menu:find("Copy its reference  \n", 1, true) then
  fail("\\l with copy_link = false shows:\n" .. menu)
end
lsg.config.keys.copy_link = copy_link
say("\\l shows the key set for copy_link, and no key when it is unset")
vim.cmd("qall!")
