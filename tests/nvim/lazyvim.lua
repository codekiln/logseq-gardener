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
if map.buffer ~= 1 or map.desc ~= "Today's journal" then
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

-- No default key meets a LazyVim key. The check runs in the Markdown file outside the Logseq graph,
-- where the plugin sets no key and the stand-in Marksman gives LazyVim's LSP keys; the outline
-- keys replace LazyVim's keys on purpose.
-- LazyVim sets its LSP keys after the client attaches; wait for its Code Action key.
if not vim.wait(10000, function()
  return vim.fn.maparg("<leader>ca", "n") ~= ""
end, 50) then
  fail("LazyVim set no LSP keys in the Markdown file outside the Logseq graph, so the key check would test nothing")
end
local outline = { ["<Tab>"] = true, ["<S-Tab>"] = true, ["<A-j>"] = true, ["<A-k>"] = true }
for action, key in pairs(require("lsg").defaults.keys) do
  if key and not outline[key] then
    local lhs = key:gsub("^<localleader>", "\\")
    local found = vim.fn.mapcheck(lhs, "n")
    if found ~= "" then
      fail(("the default key for %s, %s, meets a LazyVim key: %s"):format(action, key, found))
    end
  end
end
say("no default key meets a LazyVim key")
vim.cmd.edit(vim.fn.fnameescape(page))

vim.cmd("normal \\jj")
local today = os.date("%Y_%m_%d")
if not vim.wait(20000, function()
  return vim.api.nvim_buf_get_name(0):find("/journals/" .. today, 1, true) ~= nil
end, 50) then
  fail("\\jj opened " .. vim.api.nvim_buf_get_name(0))
end
say("\\jj opened journals/" .. today .. ".md")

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
vim.wait(1000)
if vim.fn.foldclosed(3) ~= -1 then
  fail("- Fruit folded again when the window came back to pages/Folded.md")
end
say("coming back to pages/Folded.md in the same window keeps - Fruit open")
vim.cmd("qall!")
