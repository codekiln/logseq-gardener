-- Putting a URL over selected text, or text over a selected URL, writes a Markdown link, as
-- Logseq's paste does, through visual `p` and `P` and through the terminal's paste (`vim.paste`).
-- Run by `mise run lsp:nvim-check`, on a scratch page of a copy of the LSP fixture garden.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

vim.cmd.edit("pages/Paste scratch.md")
local buf = vim.api.nvim_get_current_buf()
if not vim.wait(20000, function()
  return vim.fn.maparg("p", "x", false, true).buffer == 1
end, 50) then
  fail("p is not mapped in visual mode in a Logseq graph buffer")
end

local function run(line, col, keys, register)
  vim.api.nvim_buf_set_lines(buf, 0, -1, false, { line })
  -- Close the undo block, so `u` undoes the put alone.
  vim.o.undolevels = vim.o.undolevels
  vim.api.nvim_win_set_cursor(0, { 1, col })
  if register then
    vim.fn.setreg('"', register, "v")
  end
  vim.api.nvim_feedkeys(vim.keycode(keys), "mtx", false)
end

local function expect(want, what)
  local got = vim.api.nvim_buf_get_lines(buf, 0, -1, false)
  if not vim.deep_equal(got, want) then
    fail(what .. " left " .. vim.inspect(got) .. ", expected " .. vim.inspect(want))
  end
  say(what .. " wrote " .. table.concat(want, "\n"))
end

run("- Read the guide today", 7, "veep", "https://example.com")
expect({ "- Read [the guide](https://example.com) today" }, "p of a URL over 'the guide'")
if vim.api.nvim_get_mode().mode ~= "n" or vim.fn.col(".") ~= #"- Read [the guide](https://example.com)" then
  fail("after the link the cursor is at column " .. vim.fn.col(".") .. " in mode " .. vim.api.nvim_get_mode().mode)
end
if vim.fn.getreg('"') ~= "https://example.com" then
  fail("p of a link changed the register to " .. vim.inspect(vim.fn.getreg('"')))
end

run("- Read the guide today", 7, "veeP", "https://example.com")
expect({ "- Read [the guide](https://example.com) today" }, "P of a URL over 'the guide'")

run("- See https://example.com/a?b=1 now", 6, "vEp", "Example")
expect({ "- See [Example](https://example.com/a?b=1) now" }, "p of text over a selected URL")

run("- Café au lait", 2, "vep", "https://example.com")
expect({ "- [Café](https://example.com) au lait" }, "p over a word that ends in a multibyte letter")

run("- tail", 2, "v$p", "https://example.com")
expect({ "- [tail](https://example.com)" }, "p over a selection made with v$")

run("- See https://a.example now", 6, "vEp", "https://b.example")
expect({ "- See https://b.example now" }, "p of a URL over a URL")

run("- [old](https://a.example)", 3, "vep", "https://b.example")
expect({ "- [https://b.example](https://a.example)" }, "p of a URL inside a link")

run("- Read the guide today", 7, "veep", "book")
expect({ "- Read book today" }, "p of a word over text")

run("- Read the guide today", 7, "veep", "file:///tmp/x.pdf")
expect({ "- Read file:///tmp/x.pdf today" }, "p of a file URL, which Logseq pastes as text,")

run("- Read the guide today", 7, "vee2p", "https://example.com")
expect({ "- Read https://example.comhttps://example.com today" }, "2p of a URL")

vim.fn.setreg("a", "https://example.com", "v")
run("- Read the guide today", 7, 'vee"ap')
expect({ "- Read [the guide](https://example.com) today" }, '"ap of a URL')

run("- Read the guide today", 7, "veepu", "https://example.com")
expect({ "- Read the guide today" }, "p of a URL and one u")

-- The terminal's paste.
run("- Read the guide today", 7, "vee")
vim.paste({ "https://example.com" }, -1)
expect({ "- Read [the guide](https://example.com) today" }, "the terminal's paste of a URL over 'the guide'")

run("- Read the guide today", 7, "vee")
vim.paste({ "book" }, -1)
expect({ "- Read book today" }, "the terminal's paste of a word")

-- Another plugin's visual `p`, such as yanky.nvim's, still runs when no link is written.
local called = 0
vim.keymap.set("x", "p", function()
  called = called + 1
  vim.cmd('normal! "' .. vim.v.register .. "p")
end)
run("- Read the guide today", 7, "veep", "book")
expect({ "- Read book today" }, "p of a word with another plugin's p mapping")
if called ~= 1 then
  fail("the other plugin's p mapping ran " .. called .. " times")
end
run("- Read the guide today", 7, "veep", "https://example.com")
expect({ "- Read [the guide](https://example.com) today" }, "p of a URL with another plugin's p mapping")
vim.keymap.set("x", "p", "<Plug>(TestPut)", { remap = true })
vim.keymap.set("x", "<Plug>(TestPut)", function()
  called = called + 1
  vim.cmd('normal! "' .. vim.v.register .. "p")
end)
run("- Read the guide today", 7, "veep", "book")
expect({ "- Read book today" }, "p of a word with another plugin's <Plug> mapping")
if called ~= 2 then
  fail("the other plugin's <Plug> mapping ran " .. (called - 1) .. " times")
end

vim.cmd("qall!")
