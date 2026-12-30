-- lsg's Neovim plugin inside LazyVim, on pages/Recipes.md of a copy of the LSP fixture garden.
-- Run by `mise run nvim:lazyvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

if not vim.g.lsg_check_other_init then
  fail("the second nvim-lspconfig init did not run, so the check does not test the clash it is for")
end

local buf = vim.api.nvim_get_current_buf()
if not vim.wait(60000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) > 0
end, 50) then
  fail("no logseq_gardener client attached in LazyVim")
end
say("in LazyVim with a second nvim-lspconfig init, logseq_gardener attached to pages/Recipes.md")

if vim.g.maplocalleader ~= "\\" then
  fail("LazyVim's maplocalleader is " .. vim.inspect(vim.g.maplocalleader))
end
-- The plugin sets its keys when the client attaches, which can end after the client is listed.
local map
vim.wait(10000, function()
  map = vim.fn.maparg("\\jj", "n", false, true)
  return map.buffer == 1
end, 50)
if map.buffer ~= 1 or map.desc ~= "Logseq Today's journal" then
  fail("\\jj is " .. vim.inspect(map))
end

if not vim.wait(20000, function()
  return vim.wo.foldexpr == "v:lua.vim.lsp.foldexpr()"
end, 50) then
  fail("the window's foldexpr is " .. vim.wo.foldexpr)
end
say("the window folds with vim.lsp.foldexpr()")

if LazyVim.format.enabled(buf) then
  fail("LazyVim would format pages/Recipes.md on save")
end
say("LazyVim will not format pages/Recipes.md on save")

-- `<leader>cf` formats with LazyVim.format({ force = true }), which ignores vim.b.autoformat. In the
-- Logseq graph conform runs no Markdown formatter and asks the lsg client alone, which aligns a
-- table and keeps the tabs.
local conform_formatters, conform_lsp = require("conform").list_formatters_to_run(buf)
if #conform_formatters ~= 0 or not conform_lsp then
  fail("conform would run " .. vim.inspect(conform_formatters) .. " in pages/Recipes.md, lsp: " .. tostring(conform_lsp))
end
local before = vim.api.nvim_buf_get_lines(buf, 0, -1, false)
local count = #before
vim.api.nvim_buf_set_lines(buf, count, count, false, { "- Table", "\t- | a | bb |", "\t  | ccc | d |" })
LazyVim.format({ force = true })
local formatted = vim.api.nvim_buf_get_lines(buf, count, count + 3, false)
if not vim.deep_equal(formatted, { "- Table", "\t- | a   | bb  |", "\t  | ccc | d   |" }) then
  fail("<leader>cf gave " .. vim.inspect(formatted))
end
if not vim.deep_equal(vim.api.nvim_buf_get_lines(buf, 0, count, false), before) then
  fail("<leader>cf changed lines outside the table")
end
vim.api.nvim_buf_set_lines(buf, count, -1, false, {})
vim.bo[buf].modified = false
say("<leader>cf in the Logseq graph runs only lsg lsp, which aligned a table and kept its tabs")

-- blink.cmp's Path source is off where the server completes asset links.
local path = require("blink.cmp.config").sources.providers.path
if type(path.enabled) ~= "function" or path.enabled() ~= false then
  fail("blink.cmp's Path source is on in a Logseq graph buffer")
end
say("blink.cmp's Path source is off in a Logseq graph buffer")

-- Tab in insert mode indents a block with its children, through blink.cmp's own Tab.
local scratch = vim.fn.getcwd() .. "/pages/Outline scratch.md"
vim.cmd.edit(scratch)
vim.api.nvim_buf_set_lines(0, 0, -1, false, { "- Apple", "- Pear", "\t- Asian" })
vim.api.nvim_win_set_cursor(0, { 2, 3 })
vim.api.nvim_feedkeys(vim.keycode("i<Tab><Esc>"), "mtx", false)
local after = vim.api.nvim_buf_get_lines(0, 0, -1, false)
if not vim.deep_equal(after, { "- Apple", "\t- Pear", "\t\t- Asian" }) then
  fail("<Tab> in LazyVim left\n" .. table.concat(after, "\n"))
end
say("<Tab> in insert mode indents - Pear with its child, with tabs")
-- Shift+Tab in normal mode outdents it again.
vim.api.nvim_feedkeys(vim.keycode("<S-Tab>"), "mtx", false)
after = vim.api.nvim_buf_get_lines(0, 0, -1, false)
if not vim.deep_equal(after, { "- Apple", "- Pear", "\t- Asian" }) then
  fail("normal-mode <S-Tab> in LazyVim left\n" .. table.concat(after, "\n"))
end
say("<S-Tab> in normal mode outdents - Pear with its child")
-- Enter at the end of a block's first line opens the new block after its properties, through
-- blink.cmp's own Enter.
vim.api.nvim_buf_set_lines(0, 0, -1, false, { "- Apple", "  id:: 1234", "- Pear" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
vim.api.nvim_feedkeys(vim.keycode("A<CR>Quince<Esc>"), "mtx", false)
after = vim.api.nvim_buf_get_lines(0, 0, -1, false)
if not vim.deep_equal(after, { "- Apple", "  id:: 1234", "- Quince", "- Pear" }) then
  fail("Enter in LazyVim left\n" .. table.concat(after, "\n"))
end
say("Enter at the end of - Apple opens the new block after its id:: line")
-- Shift+Enter adds a line to the block, with blink.cmp's Enter mapping in place.
vim.api.nvim_buf_set_lines(0, 0, -1, false, { "- Apple", "- Pear" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
vim.api.nvim_feedkeys(vim.keycode("A<S-CR>more<Esc>"), "mtx", false)
after = vim.api.nvim_buf_get_lines(0, 0, -1, false)
if not vim.deep_equal(after, { "- Apple", "  more", "- Pear" }) then
  fail("Shift+Enter in LazyVim left\n" .. table.concat(after, "\n"))
end
say("Shift+Enter at the end of - Apple adds a line to the block")
-- `.` after `o` opens the new block after the properties of the block it runs on.
vim.api.nvim_buf_set_lines(0, 0, -1, false, { "- Apple", "  id:: 1", "- Plum", "  id:: 2" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
vim.api.nvim_feedkeys(vim.keycode("oQuince<Esc>4G."), "mtx", false)
after = vim.api.nvim_buf_get_lines(0, 0, -1, false)
if not vim.deep_equal(after, { "- Apple", "  id:: 1", "- Quince", "- Plum", "  id:: 2", "- Quince" }) then
  fail(". after o in LazyVim left\n" .. table.concat(after, "\n"))
end
say(". after o on - Apple opens the new block after the id:: line of - Plum")
-- lsg's `aO` block object works beside mini.ai, whose own `o` is a code block.
if (require("mini.ai").config.custom_textobjects or {}).O then
  fail("mini.ai defines an O text object, which lsg's iO and aO would hide")
end
vim.api.nvim_buf_set_lines(0, 0, -1, false, { "- Apple", "\t- Pear", "- Plum" })
-- Let the work that `.` after `o` scheduled finish first, as the `ir` check below does.
vim.wait(1000)
vim.api.nvim_win_set_cursor(0, { 1, 2 })
vim.api.nvim_feedkeys(vim.keycode("daO"), "mtx", false)
after = vim.api.nvim_buf_get_lines(0, 0, -1, false)
if not vim.deep_equal(after, { "- Plum" }) then
  fail("daO in LazyVim left\n" .. table.concat(after, "\n"))
end
say("daO on - Apple deletes it with its child beside mini.ai")
-- lsg's `ir` text object works beside mini.ai, whose `i` reads the next key as its own object,
-- and mini.ai's `i(` still works after lsg's `ir`.
if (require("mini.ai").config.custom_textobjects or {}).r then
  fail("mini.ai defines an r text object, which lsg's ir and ar would hide")
end
vim.api.nvim_buf_set_lines(0, 0, -1, false, { "- See [[Fruit/Apple]] (soon)" })
vim.wait(1000)
vim.api.nvim_win_set_cursor(0, { 1, 9 })
vim.fn.setreg('"', "")
vim.api.nvim_feedkeys(vim.keycode("yir"), "mtx", false)
if vim.fn.getreg('"') ~= "Fruit/Apple" then
  fail("yir in LazyVim copied " .. vim.inspect(vim.fn.getreg('"')))
end
vim.api.nvim_win_set_cursor(0, { 1, 24 })
vim.api.nvim_feedkeys(vim.keycode("yi("), "mtx", false)
if vim.fn.getreg('"') ~= "soon" then
  fail("yi( in LazyVim copied " .. vim.inspect(vim.fn.getreg('"')))
end
say("yir copies Fruit/Apple from [[Fruit/Apple]] beside mini.ai, and mini.ai's yi( still copies soon")
-- In LazyVim, `\l` shows LazyVim's LSP keys, not Neovim's defaults.
local items
local original_select = vim.ui.select
vim.ui.select = function(entries, opts, on_choice)
  items = {}
  for _, entry in ipairs(entries) do
    items[#items + 1] = opts.format_item(entry)
  end
  on_choice(nil)
end
vim.api.nvim_win_set_cursor(0, { 1, 9 })
vim.api.nvim_feedkeys(vim.keycode("\\l"), "mtx", false)
vim.ui.select = original_select
local menu = table.concat(items or {}, "\n")
for _, want in ipairs({ "Open the page  gd", "List its references  gr", "Rename the page  <leader>cr" }) do
  if not menu:find(want, 1, true) then
    fail("\\l in LazyVim lacks " .. want .. ":\n" .. menu)
  end
end
say("\\l in LazyVim shows gd, gr and <leader>cr")
vim.cmd("bwipeout!")

-- Marksman and markdownlint stay out of the Logseq graph. Marksman is a stand-in that answers
-- `initialize` in this process; markdownlint's condition is read from nvim-lint's settings.
vim.lsp.config("marksman", {
  cmd = function()
    return {
      request = function(method, _, callback)
        -- Capabilities that make LazyVim set its LSP keys, such as <leader>ca, in the buffer.
        local capabilities = {
          codeActionProvider = true,
          codeLensProvider = {},
          definitionProvider = true,
          documentHighlightProvider = true,
          documentSymbolProvider = true,
          hoverProvider = true,
          referencesProvider = true,
          renameProvider = true,
          signatureHelpProvider = {},
          workspaceSymbolProvider = true,
        }
        callback(nil, method == "initialize" and { capabilities = capabilities } or nil)
        return true, 1
      end,
      notify = function()
        return true
      end,
      is_closing = function()
        return false
      end,
      terminate = function() end,
    }
  end,
})
vim.lsp.enable("marksman")
local page = vim.fn.getcwd() .. "/pages/Recipes.md"
vim.cmd.edit(vim.fn.fnameescape(page))
local garden = vim.api.nvim_get_current_buf()
-- fixed-wait: checks that Marksman never attaches, and no event says it won't.
vim.wait(1000)
if #vim.lsp.get_clients({ name = "marksman", bufnr = garden }) > 0 then
  fail("Marksman attached to the Logseq graph's page in LazyVim")
end
local outside = vim.fs.dirname(vim.fn.getcwd()) .. "/outside-notes.md"
vim.fn.writefile({ "# Notes" }, outside)
vim.cmd.edit(vim.fn.fnameescape(outside))
local other = vim.api.nvim_get_current_buf()
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "marksman", bufnr = other }) > 0
end, 50) then
  fail("Marksman did not attach to a Markdown file outside the Logseq graph in LazyVim")
end
say("Marksman attaches to a Markdown file outside the Logseq graph and not to the Logseq graph's page")

local markdownlint = require("lint").linters["markdownlint-cli2"]
local condition = type(markdownlint) == "table" and markdownlint.condition
if type(condition) ~= "function" then
  fail("nvim-lint's markdownlint-cli2 has no condition")
end
if condition({ filename = page }) ~= false or condition({ filename = outside }) ~= true then
  fail("markdownlint's condition is not false in the Logseq graph and true outside it")
end
say("LazyVim runs markdownlint outside the Logseq graph and not in it")

local outside_formatters = require("conform").list_formatters_for_buffer(vim.fn.bufnr(outside))
if not vim.tbl_contains(outside_formatters, "markdownlint-cli2") then
  fail("conform lists " .. vim.inspect(outside_formatters) .. " for the Markdown file outside the Logseq graph")
end
say("conform keeps LazyVim's Markdown formatters for the Markdown file outside the Logseq graph")

-- No default key meets a LazyVim key. The check runs in the Markdown file outside the Logseq graph,
-- where the plugin sets no key and the stand-in Marksman gives LazyVim's LSP keys; the outline
-- keys replace LazyVim's keys on purpose, and `gx` extends Neovim's own `gx` on purpose.
-- LazyVim sets its LSP keys after the client attaches; wait for its Code Action key.
if not vim.wait(10000, function()
  return vim.fn.maparg("<leader>ca", "n") ~= ""
end, 50) then
  fail("LazyVim set no LSP keys in the Markdown file outside the Logseq graph, so the key check would test nothing")
end
local outline = { ["<Tab>"] = true, ["<S-Tab>"] = true, ["<A-j>"] = true, ["<A-k>"] = true, gx = true }
for action, key in pairs(require("lsg").defaults.keys) do
  if key and not outline[key] then
    local lhs = key:gsub("^<localleader>", "\\")
    local found = vim.fn.mapcheck(lhs, "n")
    if found ~= "" then
      fail(("the default key for %s, %s, meets a LazyVim key: %s"):format(action, key, found))
    end
    -- The `<localleader>` keys that also act on a visual selection, such as `\t`, `\yr`, `\H` and `\l`.
    local spec = require("lsg.keys").actions[action]
    local modes = spec and spec[1]
    modes = type(modes) == "table" and modes or { modes }
    if vim.list_contains(modes, "x") and vim.startswith(key, "<localleader>") then
      found = vim.fn.mapcheck(lhs, "x")
      if found ~= "" then
        fail(("the default visual key for %s, %s, meets a LazyVim key: %s"):format(action, key, found))
      end
    end
  end
end
say("no default key meets a LazyVim key, in normal mode or, for the keys that take a selection, in visual mode")
vim.cmd.edit(vim.fn.fnameescape(page))

vim.cmd("normal \\jj")
local today = os.date("%Y_%m_%d")
if not vim.wait(20000, function()
  return vim.api.nvim_buf_get_name(0):find("/journals/" .. today, 1, true) ~= nil
end, 50) then
  fail("\\jj opened " .. vim.api.nvim_buf_get_name(0))
end
say("\\jj opened journals/" .. today .. ".md")

-- From a window with 'winfixbuf' on the page, as a reader keeps a lesson beside the page they
-- edit, `\jj` opens the journal in a new split, and the fixed window keeps the page.
vim.cmd.edit(vim.fn.fnameescape(page))
local fixed = vim.api.nvim_get_current_win()
local fixed_buf = vim.api.nvim_get_current_buf()
vim.wo[fixed].winfixbuf = true
vim.cmd("normal \\jj")
if not vim.wait(20000, function()
  return vim.api.nvim_buf_get_name(0):find("/journals/" .. today, 1, true) ~= nil
end, 50) then
  fail("\\jj from a window with winfixbuf left the cursor on " .. vim.api.nvim_buf_get_name(0))
end
if vim.api.nvim_get_current_win() == fixed or vim.api.nvim_win_get_buf(fixed) ~= fixed_buf then
  fail("\\jj from a window with winfixbuf changed that window")
end
vim.api.nvim_set_current_win(fixed)
vim.wo[fixed].winfixbuf = false
vim.cmd("only")
say("\\jj from a window with winfixbuf opened the journal in a new split")

-- The plugin folds the block that has a `collapsed:: true` line when the page opens, as Logseq
-- shows it, and folds it again after another program saves the page and Neovim reads it again,
-- which also runs LazyVim's FileType autocommand that sets Tree-sitter's `foldexpr`.
local folded = vim.fn.getcwd() .. "/pages/Folded.md"
local function write_page(lines)
  local file = assert(io.open(folded, "w"))
  file:write(table.concat(lines, "\n") .. "\n")
  file:close()
end
local folded_page = { "- Fruit", "  collapsed:: true", "\t- Apple", "\t- Pear", "- Open", "\t- Quince" }
write_page(folded_page)
vim.cmd.edit(folded)
local function closed_after(what)
  if not vim.wait(20000, function()
    return vim.fn.foldclosed(3) == 1 and vim.fn.foldclosedend(3) == 4
  end, 50) then
    fail(
      ("- Fruit is not folded %s: foldclosed(3) is %d, foldexpr is %s"):format(
        what,
        vim.fn.foldclosed(3),
        vim.wo.foldexpr
      )
    )
  end
  if vim.fn.foldclosed(6) ~= -1 then
    fail("- Open, which has no collapsed:: line, is folded " .. what)
  end
end
closed_after("when the page opens")
say("pages/Folded.md opens with - Fruit, which has a collapsed:: true line, folded")
folded_page[#folded_page + 1] = "- Saved by another program"
write_page(folded_page)
-- Another program saves the page, and `:checktime` reads it again, as 'autoread' does when
-- Neovim notices the change. The test sets the file's modification time ahead, because the write
-- can fall in the same second as the read, and `:checktime` would then see no change.
local later = os.time() + 5
vim.uv.fs_utime(folded, later, later)
vim.cmd.checktime()
if vim.api.nvim_buf_get_lines(0, -2, -1, false)[1] ~= "- Saved by another program" then
  fail(":checktime did not read pages/Folded.md again")
end
if vim.wo.foldexpr ~= "v:lua.vim.lsp.foldexpr()" then
  fail("after the page is read again the window's foldexpr is " .. vim.wo.foldexpr)
end
closed_after("after the page is read again")
say("after the page is read again, it still folds by block and - Fruit is folded")

-- An agent saves the page again and reloads it as `mise run nvim:reload` does in codekiln's
-- dotfiles: 'autoread' on for the check, and `:checktime` for that buffer.
folded_page[#folded_page + 1] = "- Saved and reloaded by an agent"
write_page(folded_page)
later = later + 5
vim.uv.fs_utime(folded, later, later)
local folded_buf = vim.api.nvim_get_current_buf()
local autoread = vim.bo[folded_buf].autoread
vim.bo[folded_buf].autoread = true
vim.cmd.checktime(folded_buf)
vim.bo[folded_buf].autoread = autoread
if vim.api.nvim_buf_get_lines(0, -2, -1, false)[1] ~= "- Saved and reloaded by an agent" then
  fail(":checktime for the buffer did not read pages/Folded.md again")
end
closed_after("after an agent reloads the page")
say("after an agent saves and reloads the page with :checktime for its buffer, - Fruit is folded")

-- Coming back to the page in the same window keeps the fold the reader opened. Neovim's own `zo`
-- opens it without removing the line, so only the window remembers it.
vim.cmd("normal! zo")
if vim.fn.foldclosed(3) ~= -1 then
  fail("zo left - Fruit folded")
end
vim.cmd.edit(vim.fn.fnameescape(page))
vim.cmd.edit(folded)
-- fixed-wait: checks that the fold stays open, and no event says it won't close.
vim.wait(1000)
if vim.fn.foldclosed(3) ~= -1 then
  fail("- Fruit folded again when the window came back to pages/Folded.md")
end
say("coming back to pages/Folded.md in the same window keeps - Fruit open")

-- With a Markdown file of plain words open beside the journal, as a reader keeps a lesson open, blink.cmp
-- lists no word from either window in a Logseq graph buffer. Logseq completes only pages, tags and
-- properties, so Enter after a word starts a new block, and `[[` lists only the server's names.
local beside = vim.fn.tempname() .. ".md"
vim.fn.writefile({ "- Capture a thought, then nest your thoughts under it.", "- Capture-and-Nest-a-Thought" }, beside)
vim.cmd("normal \\jj")
if not vim.wait(20000, function()
  return vim.api.nvim_buf_get_name(0):find("/journals/" .. today, 1, true) ~= nil
end, 50) then
  fail("\\jj from pages/Folded.md opened " .. vim.api.nvim_buf_get_name(0))
end
local journal = vim.api.nvim_get_current_win()
vim.cmd.vsplit(vim.fn.fnameescape(beside))
local beside_win = vim.api.nvim_get_current_win()
vim.api.nvim_set_current_win(journal)
vim.api.nvim_buf_set_lines(0, 0, -1, false, { "- " })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
local blink = require("blink.cmp")
-- Appends `text` to the journal's current line one key every 200 milliseconds, as a reader types,
-- then waits for blink.cmp's menu and types `finish`, which ends insert mode. Returns the menu's
-- items as they stood before `finish`. With no `ready`, it waits up to 3 seconds for the menu to
-- show. With `ready`, a function given the menu's items, it waits up to 20 seconds for `ready` to
-- return true: the server's answer can reach blink.cmp after the menu first shows, and later still
-- on a busy computer.
local function type_and_wait(text, finish, ready)
  local keys, typed, waited, items = vim.split(text, ""), 0, 0, {}
  local limit = ready and 20000 or 3000
  local function done()
    if not blink.is_menu_visible() then
      return false
    end
    return not ready or ready(blink.get_items())
  end
  local timer = assert(vim.uv.new_timer())
  timer:start(200, 200, vim.schedule_wrap(function()
    if typed < #keys then
      typed = typed + 1
      vim.api.nvim_feedkeys(keys[typed], "t", false)
      return
    end
    waited = waited + 200
    if timer:is_active() and (done() or waited >= limit) then
      timer:stop()
      items = blink.is_menu_visible() and blink.get_items() or {}
      vim.api.nvim_input(finish)
    end
  end))
  vim.api.nvim_feedkeys("A", "ntx!", false)
  timer:close()
  return items
end
local words = {}
for _, item in ipairs(type_and_wait("Capture a thought", "<CR>Nest it<Esc>")) do
  words[#words + 1] = ("%s from %s"):format(item.label, item.source_id)
end
if #words > 0 then
  fail("after `thought` in the journal, blink.cmp's menu lists " .. table.concat(words, ", "))
end
after = vim.api.nvim_buf_get_lines(0, 0, -1, false)
if not vim.deep_equal(after, { "- Capture a thought", "- Nest it" }) then
  fail("Enter after `thought`, with a Markdown file of words beside the journal, left\n" .. table.concat(after, "\n"))
end
say("with a Markdown file of words beside the journal, Enter after `thought` starts a new block")
local labels, from_lsp = {}, true
-- Wait for the menu the check below expects: Recipes among the items, and every item from the server.
local function lists_recipes(items)
  return vim.iter(items):any(function(item)
    return item.label == "Recipes"
  end) and vim.iter(items):all(function(item)
    return item.source_id == "lsp"
  end)
end
for _, item in ipairs(type_and_wait(" and read [[Rec", "<C-e><Esc>", lists_recipes)) do
  labels[#labels + 1] = item.label
  from_lsp = from_lsp and item.source_id == "lsp"
end
if not vim.list_contains(labels, "Recipes") or not from_lsp then
  fail("after `[[Rec` in the journal, blink.cmp's menu lists " .. vim.inspect(labels))
end
say("after `[[Rec` in the journal, the menu lists only the server's page names, Recipes among them")
-- Another program saves the journal and Neovim reads it again, which runs FileType again. Enter
-- and Tab stay blink.cmp's keys, so they still pick from the menu: issue #1472.
vim.cmd("silent write")
vim.cmd("edit!")
for _, key in ipairs({ "<CR>", "<Tab>" }) do
  local desc = vim.fn.maparg(key, "i", false, true).desc or ""
  if not vim.startswith(desc, "blink.cmp") then
    fail(key .. " in insert mode after :edit! of the journal is " .. vim.inspect(desc) .. ", not blink.cmp's")
  end
end
after = vim.api.nvim_buf_get_lines(0, 0, -1, false)
vim.api.nvim_win_set_cursor(0, { #after, 0 })
type_and_wait("", "<CR>Again<Esc>")
local last = vim.api.nvim_buf_get_lines(0, -2, -1, false)[1]
if last ~= "- Again" then
  fail("Enter at the end of the journal after :edit! left the last line " .. vim.inspect(last))
end
say("after :edit! reads the journal again, Enter and Tab are still blink.cmp's keys and Enter still starts a new block")
-- The Markdown file beside the journal is outside the graph, so it keeps blink.cmp's Buffer source.
vim.api.nvim_set_current_win(beside_win)
if require("blink.cmp.config").sources.providers.buffer.enabled() ~= true then
  fail("blink.cmp's Buffer source is off in a Markdown file outside a Logseq graph")
end
say("blink.cmp's Buffer source is on in a Markdown file outside a Logseq graph")
vim.cmd("qall!")
