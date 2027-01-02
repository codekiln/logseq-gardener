-- The plugin with its defaults, on pages/Recipes.md of a copy of the LSP fixture garden: the keys
-- it maps in a Logseq graph buffer, the `:Lsg` completion, the warnings, the health check and the
-- display settings. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local garden_buf = vim.api.nvim_get_current_buf()
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = garden_buf }) > 0
end, 50) then
  fail("no logseq_gardener client attached")
end

-- LazyVim's `maplocalleader`.
local expected = {
  ["\\jj"] = "Today's journal",
  ["\\jt"] = "Tomorrow's journal",
  ["\\jy"] = "Yesterday's journal",
  ["\\js"] = "Scheduled and deadline",
  ["\\ja"] = "All journals, newest first",
  ["\\~"] = "Home page (default-home)",
  ["]j"] = "Next journal",
  ["[j"] = "Previous journal",
  ["\\p"] = "Open or create a page",
  ["\\P"] = "Page beside this one",
  ["\\h"] = "Pages above and under this page",
  ["\\g"] = "Pages linked to and from this page",
  ["\\G"] = "Linked pages with journals",
  ["\\F"] = "Favorites, and add or remove this page",
  ["\\D"] = "Delete this page",
  ["\\yp"] = "Copy page name",
  ["\\yf"] = "Copy file path",
  ["\\o"] = "Open file in its app",
  ["\\O"] = "Show file in its folder",
  ["\\/"] = "Search this namespace or month",
  ["\\u"] = "Unlinked references",
  ["\\yr"] = "Copy block reference",
  ["\\ye"] = "Copy block embed",
  ["\\rt"] = "Replace block reference with its text",
  ["\\re"] = "Replace block reference with an embed",
  ["\\t"] = "Next task state (TODO/LATER, DOING/NOW, DONE)",
  ["\\a"] = "Priority A",
  ["\\b"] = "Priority B",
  ["\\c"] = "Priority C",
  ["\\H"] = "Set heading (a count of 1-6 sets that level)",
  ["\\n"] = "Number list on or off",
  ["\\qt"] = "Query: table or list",
  ["\\qs"] = "Query: sort table by a column",
  ["\\qp"] = "Query: show or hide a column",
  ["\\yl"] = "Copy link reference",
  ["\\l"] = "Link actions",
  ["\\s"] = "Open link in a split beside",
  ["<S-LeftMouse>"] = "Open the Shift-clicked link in a split",
  ["\\i"] = "Paste clipboard image",
  ["\\+"] = "Grow image",
  ["\\-"] = "Shrink image",
  ["\\="] = "Image at its own size",
  ["]r"] = "Next link",
  ["[r"] = "Previous link",
  ["\\v"] = "View page in browser",
  ["\\V"] = "Live view in browser",
  ["\\m"] = "Move block to page",
  ["\\R"] = "Recent pages",
}
for lhs, desc in pairs(expected) do
  local map = vim.fn.maparg(lhs, "n", false, true)
  if map.buffer ~= 1 or map.desc ~= "Logseq " .. desc then
    fail(("%s in a Logseq graph buffer is %s, expected a buffer key %q"):format(lhs, vim.inspect(map), desc))
  end
end
for _, lhs in ipairs({ "\\t", "\\a", "\\H", "\\n", "\\yr", "\\ye", "\\m", "]r", "[r" }) do
  if vim.fn.maparg(lhs, "x") == "" then
    fail(lhs .. " has no visual-mode key")
  end
end
-- Typing `logseq` in LazyVim's keymap picker lists every keymap lsg adds, because each one's
-- description starts with the word. In this buffer, every buffer-local keymap is lsg's, except
-- those Neovim sets itself: the Markdown ftplugin's, and the `K` it maps for hover when an LSP
-- client attaches.
local word = require("lsg.keymap").word .. " "
local function from_neovim(map)
  if map.sid and map.sid > 0 then
    local script = vim.fn.getscriptinfo({ sid = map.sid })[1]
    return script ~= nil and vim.startswith(vim.fs.normalize(script.name), vim.fs.normalize(vim.env.VIMRUNTIME))
  end
  return map.lhs == "K" and (map.desc or ""):find("vim.lsp", 1, true) ~= nil
end
for _, mode in ipairs({ "n", "i", "x", "s", "o" }) do
  for _, map in ipairs(vim.api.nvim_buf_get_keymap(garden_buf, mode)) do
    if not from_neovim(map) and not vim.startswith(map.desc or "", word) then
      fail(("%s in mode %s is described as %s, which does not start with %q"):format(map.lhs, mode, vim.inspect(map.desc), word))
    end
  end
end
-- A keymap set anywhere but lua/lsg/keymap.lua would skip the word, so only that file sets one.
local plugin_root = vim.fn.fnamemodify(debug.getinfo(1, "S").source:sub(2), ":h:h:h")
for _, file in ipairs(vim.fn.globpath(plugin_root, "{lua,plugin}/**/*.lua", false, true)) do
  if not vim.endswith(file, "/lua/lsg/keymap.lua") then
    local source = table.concat(vim.fn.readfile(file), "\n")
    for _, call in ipairs({ "vim.keymap.set", "nvim_set_keymap", "nvim_buf_set_keymap", "Snacks.keymap" }) do
      if source:find(call, 1, true) then
        fail(file .. " calls " .. call .. "; set the keymap with require(\"lsg.keymap\").set, so its description starts with " .. vim.inspect(word))
      end
    end
    -- A `Snacks.toggle` sets its own keymap, so each `:map(` passes a description from lsg.keymap.
    for line in source:gmatch("[^\n]+") do
      if line:find(":map(", 1, true) and not line:find('require("lsg.keymap").desc(', 1, true) then
        fail(file .. " maps a key with " .. vim.trim(line) .. "; pass desc = require(\"lsg.keymap\").desc(...)")
      end
    end
  end
end
say("every keymap lsg sets in a Logseq graph buffer has a description that starts with " .. vim.inspect(word))
say("a Logseq graph buffer maps \\jj, \\jt, \\jy, \\js, \\ja, \\~, ]j, [j, \\p, \\P, \\h, \\g, \\G, \\F, \\D, \\yp, \\yf, \\o, \\O, \\/, \\u, \\yr, \\ye, \\rt, \\re, \\yl, \\l, \\s, Shift-click, \\t, \\a, \\b, \\c, \\H, \\n, \\qt, \\qs, \\qp, \\i, \\v, \\V, \\m, \\R, ]r and [r, with their descriptions")

local names = vim.fn.getcompletion("Lsg ", "cmdline")
local want = { "journal", "journals", "home", "page", "recent", "hierarchy", "graph", "favorites", "delete", "search", "blocks", "linked", "unlinked", "scheduled", "now", "status", "ref", "embed", "replace", "task", "done", "switch", "priority", "heading", "number", "query", "split", "link", "bold", "italic", "highlight", "strike", "image", "resize", "asset", "cards", "preview", "live", "zoom", "name", "path", "open", "move", "episode", "tutorial" }
if not vim.deep_equal(names, want) then
  fail(":Lsg completes to " .. vim.inspect(names))
end
if not vim.deep_equal(vim.fn.getcompletion("Lsg journal to", "cmdline"), { "today", "tomorrow" }) then
  fail(":Lsg journal to completes to " .. vim.inspect(vim.fn.getcompletion("Lsg journal to", "cmdline")))
end
say(":Lsg completes to " .. table.concat(names, ", "))

-- Display settings.
if vim.wo.foldexpr ~= "v:lua.vim.lsp.foldexpr()" then
  fail("foldexpr is " .. vim.wo.foldexpr)
end
if not vim.lsp.inlay_hint.is_enabled({ bufnr = garden_buf }) then
  fail("inlay hints are off in a Logseq graph buffer")
end
if not vim.lsp.codelens.is_enabled({ bufnr = garden_buf }) then
  fail("code lenses are off in a Logseq graph buffer")
end
if vim.b[garden_buf].autoformat ~= false then
  fail("vim.b.autoformat is " .. vim.inspect(vim.b[garden_buf].autoformat))
end
local hl = vim.api.nvim_get_hl(0, { name = "LsgHighlight" })
if hl.bg ~= 0xfef3ac or hl.fg ~= 0x262626 then
  fail("LsgHighlight is " .. vim.inspect(hl))
end
say("a Logseq graph buffer folds with the server, shows inlay hints and code lenses, skips autoformat, and LsgHighlight is defined")
local root = vim.fn.fnamemodify(debug.getinfo(1, "S").source:sub(2), ":h")
if not dofile(root .. "/done_line.lua")(garden_buf, fail) then
  fail("with the defaults, a DONE block's first line has no line through it")
end
say("a DONE block's first line has a line through it, as in Logseq")
-- Without snacks.nvim, <leader>uX still switches the line, with a plain message.
local messages = {}
local notify = vim.notify
vim.notify = function(message)
  table.insert(messages, message)
end
vim.api.nvim_feedkeys(vim.keycode("<leader>uX"), "mx", false)
vim.notify = notify
if require("lsg").config.strikethrough or messages[1] ~= "Disabled Line Through Finished Tasks" then
  fail("without snacks.nvim, <leader>uX left strikethrough on or said " .. vim.inspect(messages))
end
if dofile(root .. "/done_line.lua")(garden_buf, fail) then
  fail("after <leader>uX, a DONE block's first line still has a line through it")
end
vim.api.nvim_feedkeys(vim.keycode("<leader>uX"), "mx", false)
if not dofile(root .. "/done_line.lua")(garden_buf, fail) then
  fail("a second <leader>uX did not bring the line back")
end
say("without snacks.nvim, <leader>uX takes the line off finished tasks and puts it back")

-- The health check, run from the Logseq graph buffer.
vim.cmd("checkhealth lsg")
-- Neovim 0.13 writes the report while the checks run, and sets the buffer's filetype once they end.
vim.wait(10000, function()
  return vim.bo.filetype == "checkhealth"
end, 50)
local report = table.concat(vim.api.nvim_buf_get_lines(0, 0, -1, false), "\n")
for _, text in ipairs({ "OK Neovim", "OK lsg ", "OK This buffer is in the Logseq graph", "OK lsg lsp is attached" }) do
  if not report:find(text, 1, true) then
    fail(":checkhealth lsg lacks " .. text .. ":\n" .. report)
  end
end
vim.cmd("tabclose")
say(":checkhealth lsg reports Neovim, lsg's version, the Logseq graph and the attached client")

-- A Markdown file outside the Logseq graph: no client, no keys, and a warning from :Lsg.
local outside = vim.fn.tempname() .. ".md"
vim.fn.writefile({ "- A note" }, outside)
vim.cmd.edit(outside)
-- fixed-wait: checks that no client attaches, which no event can signal.
vim.wait(500)
if #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0 then
  fail("a client attached to a Markdown file outside the Logseq graph")
end
if vim.fn.maparg("\\jj", "n") ~= "" then
  fail("\\jj is mapped outside the Logseq graph")
end
local warnings = {}
local notify = vim.notify
vim.notify = function(message, level)
  table.insert(warnings, { message = message, level = level })
end
vim.cmd("Lsg task")
vim.notify = notify
if #warnings ~= 1 or warnings[1].level ~= vim.log.levels.WARN or not warnings[1].message:find("not attached", 1, true) then
  fail(":Lsg task outside the Logseq graph notified " .. vim.inspect(warnings))
end
if table.concat(vim.api.nvim_buf_get_lines(0, 0, -1, false), "\n") ~= "- A note" then
  fail(":Lsg task outside the Logseq graph changed the buffer")
end
say("a Markdown file outside the Logseq graph has no client and no keys, and :Lsg task warns: " .. warnings[1].message)

-- An lsg without a command: the subcommand names the missing command.
vim.cmd.buffer(garden_buf)
local client = vim.lsp.get_clients({ name = "logseq_gardener", bufnr = garden_buf })[1]
local provider = client.server_capabilities.executeCommandProvider
local commands = provider.commands
provider.commands = vim.tbl_filter(function(name)
  return name ~= "lsg.unlinkedReferences"
end, commands)
warnings = {}
vim.notify = function(message, level)
  table.insert(warnings, { message = message, level = level })
end
vim.cmd("Lsg unlinked")
vim.notify = notify
provider.commands = commands
if #warnings ~= 1 or not warnings[1].message:find("lsg.unlinkedReferences", 1, true) then
  fail(":Lsg unlinked with an older lsg notified " .. vim.inspect(warnings))
end
say("with an lsg that lacks lsg.unlinkedReferences, :Lsg unlinked warns: " .. warnings[1].message)

-- :Lsg preview starts `lsg preview` and opens the page's address, which leads to the page.
local opened = {}
local ui_open = vim.ui.open
vim.ui.open = function(url)
  table.insert(opened, url)
  return nil, nil
end
vim.cmd.buffer(garden_buf)
vim.cmd("Lsg preview")
if not vim.wait(20000, function()
  return #opened > 0
end, 50) then
  fail(":Lsg preview opened no address; the server said " .. vim.inspect(require("lsg.preview").servers))
end
vim.ui.open = ui_open
local url = opened[1]
if not url:find("^http://127%.0%.0%.1:%d+/_lsg/open%?file=") or not url:find("Recipes.md", 1, true) then
  fail(":Lsg preview opened " .. url)
end
local page = vim.system({ "curl", "-sS", "-L", "-w", "\n%{url_effective}", url }, { text = true }):wait()
if page.code ~= 0 or not page.stdout:find("<h1>Recipes</h1>", 1, true) or not page.stdout:find("/Recipes/\n?$") then
  fail("the preview address answered " .. vim.inspect(page))
end
-- Writing a page of the graph sends its full path to the server's standard input.
local garden_file = vim.fs.normalize(vim.api.nvim_buf_get_name(garden_buf))
local sent = {}
for _, server in pairs(require("lsg.preview").servers) do
  local process = server.process
  server.process = setmetatable({
    write = function(_, data)
      table.insert(sent, data)
    end,
  }, { __index = process })
  vim.api.nvim_exec_autocmds("BufWritePost", { buffer = garden_buf })
  -- A file outside the graph is not sent.
  require("lsg.preview").saved("/nowhere/else/page.md")
  server.process = process
end
if not vim.deep_equal(sent, { garden_file .. "\n" }) then
  fail("writing the page sent " .. vim.inspect(sent) .. " to lsg preview")
end
require("lsg.preview").stop()
say(":Lsg preview opened " .. url .. ", which leads to the page Recipes/ rendered as lsg publish renders it, and writing the page sends its path to the server")

-- :Lsg live asks the buffer's lsg lsp to start the live view and opens the page's address, which
-- leads to the page drawn from the unsaved buffer.
opened = {}
vim.ui.open = function(address)
  table.insert(opened, address)
  return nil, nil
end
vim.cmd.buffer(garden_buf)
vim.api.nvim_buf_set_lines(garden_buf, -1, -1, false, { "- Unsaved plum tart" })
vim.cmd("Lsg live")
if not vim.wait(20000, function()
  return #opened > 0
end, 50) then
  fail(":Lsg live opened no address")
end
vim.ui.open = ui_open
local live_url = opened[1]
if not live_url:find("^http://127%.0%.0%.1:%d+/_lsg/open%?file=") or not live_url:find("Recipes.md", 1, true) then
  fail(":Lsg live opened " .. live_url)
end
local live_page = {}
if not vim.wait(20000, function()
  live_page = vim.system({ "curl", "-sS", "-L", live_url }, { text = true }):wait()
  return live_page.code == 0 and live_page.stdout:find("Unsaved plum tart", 1, true) ~= nil
end, 200) then
  fail("the live view answered " .. vim.inspect(live_page))
end
say(":Lsg live opened " .. live_url .. ", which leads to the page drawn from the unsaved buffer")

-- Without lsg lsp, :Lsg live says so and opens nothing.
local scratch = vim.api.nvim_create_buf(true, false)
vim.api.nvim_set_current_buf(scratch)
warnings = {}
opened = {}
vim.notify = function(message, level)
  table.insert(warnings, { message = message, level = level })
end
vim.ui.open = function(address)
  table.insert(opened, address)
  return nil, nil
end
vim.cmd("Lsg live")
vim.notify = notify
vim.ui.open = ui_open
if #opened ~= 0 or #warnings ~= 1 or not warnings[1].message:find("needs lsg lsp", 1, true) then
  fail(":Lsg live without lsg lsp notified " .. vim.inspect(warnings) .. " and opened " .. vim.inspect(opened))
end
say("without lsg lsp, :Lsg live warns: " .. warnings[1].message)
vim.cmd("qall!")
