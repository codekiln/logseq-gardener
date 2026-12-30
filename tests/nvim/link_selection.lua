-- `\l` in visual mode and `:Lsg link` write a Markdown link as Logseq's `mod+l` does: selected
-- text becomes the label, and a selected URL or reference the target. Run by
-- `mise run lsp:nvim-check`, on a scratch page of a copy of the LSP fixture garden.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

vim.cmd.edit("pages/Link scratch.md")
local buf = vim.api.nvim_get_current_buf()
if not vim.wait(20000, function()
  return vim.fn.maparg("\\l", "x", false, true).buffer == 1
end, 50) then
  fail("\\l is not mapped in visual mode in a Logseq graph buffer")
end
if vim.fn.maparg("\\l", "x", false, true).desc ~= "Logseq Link the selection" then
  fail("\\l in visual mode has the description " .. vim.inspect(vim.fn.maparg("\\l", "x", false, true).desc))
end
if vim.fn.maparg("\\l", "n", false, true).desc ~= "Logseq Link actions" then
  fail("\\l in normal mode is no longer the link menu")
end

local function run(line, col, keys)
  vim.api.nvim_buf_set_lines(buf, 0, -1, false, { line })
  vim.api.nvim_win_set_cursor(0, { 1, col })
  vim.api.nvim_feedkeys(vim.keycode(keys), "mtx", false)
end

local function expect(want, what)
  local got = vim.api.nvim_buf_get_lines(buf, 0, -1, false)
  if not vim.deep_equal(got, want) then
    fail(what .. " left " .. vim.inspect(got) .. ", expected " .. vim.inspect(want))
  end
  say(what .. " wrote " .. table.concat(want, "\n"))
end

run("- Read the guide today", 7, "vee\\lhttps://example.com<Esc>")
expect({ "- Read [the guide](https://example.com) today" }, "\\l on the selection 'the guide', then typing the URL,")

run("- See https://example.com/a?b=1 now", 6, "vE\\lExample<Esc>")
expect({ "- See [Example](https://example.com/a?b=1) now" }, "\\l on a selected URL, then typing a label,")

run("- [[Fruit/Apple]]", 2, "vE\\lApple<Esc>")
expect({ "- [Apple]([[Fruit/Apple]])" }, "\\l on a selected page reference, then typing a label,")

run("- ((66f1a2b0-0000-4000-8000-000000000001))", 2, "vE\\lsee<Esc>")
expect({ "- [see](((66f1a2b0-0000-4000-8000-000000000001)))" }, "\\l on a selected block reference")

run("- Café au lait", 2, "ve\\lu<Esc>")
expect({ "- [Café](u) au lait" }, "\\l on a label that ends in a multibyte letter")

run("- tail", 2, "v$\\lu<Esc>")
expect({ "- [tail](u)" }, "\\l on a selection made with v$")

run("- x", 2, ":Lsg link<CR>y<Esc>")
expect({ "- x[y]()" }, ":Lsg link with no selection, then typing y,")

run("- Read the guide today", 7, "vee\\l<Esc>u")
expect({ "- Read the guide today" }, "\\l, Esc and one u")

vim.api.nvim_buf_set_lines(buf, 0, -1, false, { "- one", "- two" })
vim.api.nvim_win_set_cursor(0, { 1, 2 })
vim.api.nvim_feedkeys(vim.keycode("vj\\l"), "mtx", false)
if vim.api.nvim_get_mode().mode ~= "n" then
  fail("\\l on a selection over two lines left Neovim in mode " .. vim.api.nvim_get_mode().mode)
end
expect({ "- one", "- two" }, "\\l on a selection over two lines")

vim.api.nvim_feedkeys(vim.keycode("Vj\\l"), "mtx", false)
expect({ "- one", "- two" }, "\\l on a linewise selection")

vim.cmd("qall!")
