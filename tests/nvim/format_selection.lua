-- `\fb`, `\fi`, `\fh` and `\fs` in visual mode, and `:Lsg bold`, `:Lsg italic`, `:Lsg highlight`
-- and `:Lsg strike`, wrap the selection in `**`, `*`, `==` or `~~`, or take them off, as Logseq's
-- `mod+b`, `mod+i`, `mod+shift+h` and `mod+shift+s` do. Run by `mise run lsp:nvim-check`, on a
-- scratch page of a copy of the LSP fixture garden.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

vim.cmd.edit("pages/Format scratch.md")
local buf = vim.api.nvim_get_current_buf()
if not vim.wait(20000, function()
  return vim.fn.maparg("\\fb", "x", false, true).buffer == 1
end, 50) then
  fail("\\fb is not mapped in visual mode in a Logseq graph buffer")
end
for key, desc in pairs({
  ["\\fb"] = "Logseq Bold the selection",
  ["\\fi"] = "Logseq Italicize the selection",
  ["\\fh"] = "Logseq Highlight the selection",
  ["\\fs"] = "Logseq Strike through the selection",
}) do
  local got = vim.fn.maparg(key, "x", false, true).desc
  if got ~= desc then
    fail(key .. " in visual mode has the description " .. vim.inspect(got))
  end
end
if vim.fn.maparg("\\f", "n", false, true).desc ~= "Logseq Review flashcards" then
  fail("\\f in normal mode no longer opens the flashcards")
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

local function expect_normal(col, what)
  local mode = vim.api.nvim_get_mode().mode
  if mode ~= "n" then
    fail(what .. " left Neovim in mode " .. mode)
  end
  local cursor = vim.api.nvim_win_get_cursor(0)[2]
  if cursor ~= col then
    fail(what .. " left the cursor at byte " .. cursor .. ", expected " .. col)
  end
end

-- `guide` starts at byte 11 of `- Read the guide today`.
run("- Read the guide today", 11, "ve\\fb")
expect({ "- Read the **guide** today" }, "\\fb on 'guide'")
expect_normal(17, "\\fb on 'guide'")
vim.api.nvim_feedkeys(vim.keycode("gvy"), "mtx", false)
if vim.fn.getreg('"') ~= "guide" then
  fail("gv after \\fb selected " .. vim.inspect(vim.fn.getreg('"')) .. ", expected 'guide'")
end

run("- Read the **guide** today", 13, "ve\\fb")
expect({ "- Read the guide today" }, "\\fb on 'guide' between **")
expect_normal(15, "\\fb on 'guide' between **")

run("- Read the guide today", 11, "ve\\fi")
expect({ "- Read the *guide* today" }, "\\fi on 'guide'")
run("- Read the guide today", 11, "ve\\fh")
expect({ "- Read the ==guide== today" }, "\\fh on 'guide'")
run("- Read the guide today", 11, "ve\\fs")
expect({ "- Read the ~~guide~~ today" }, "\\fs on 'guide'")

run("- Read the guide today", 11, "vel\\fb")
expect({ "- Read the **guide** today" }, "\\fb on 'guide ' with its trailing space")

-- A no-break space stays outside too, as JavaScript's `trim` leaves it in the live view.
run("- Read the guide\194\160today", 11, "vel\\fb")
expect({ "- Read the **guide**\194\160today" }, "\\fb on 'guide' and a no-break space")

-- The markers go in beside the text, so an extmark later on the line, such as a diagnostic's,
-- moves with the text it marks.
run("- Read the guide today", 11, "")
local ns = vim.api.nvim_create_namespace("format_selection_test")
local id = vim.api.nvim_buf_set_extmark(buf, ns, 0, 18, {})
vim.api.nvim_feedkeys(vim.keycode("ve\\fb"), "mtx", false)
local at = vim.api.nvim_buf_get_extmark_by_id(buf, ns, id, {})[2]
if at ~= 22 then
  fail("\\fb moved the extmark on the o of today to byte " .. at .. ", expected 22")
end
say("\\fb kept the extmark on the o of today")

run("- Read the guide today", 11, "ve\\figv\\fb")
expect({ "- Read the ***guide*** today" }, "\\fi, then gv and \\fb,")

-- Inside `**`, the `*` on each side reads as italics, so `\fi` takes one off, as in Logseq.
run("- Read the guide today", 11, "ve\\fbgv\\fi")
expect({ "- Read the *guide* today" }, "\\fb, then gv and \\fi,")

run("- Café au lait", 2, "ve\\fb")
expect({ "- **Café** au lait" }, "\\fb on a word that ends in a multibyte letter")
expect_normal(7, "\\fb on 'Café'")

run("- tail", 2, "v$\\fs")
expect({ "- ~~tail~~" }, "\\fs on a selection made with v$")

run("- x", 2, ":Lsg bold<CR>y<Esc>")
expect({ "- x**y**" }, ":Lsg bold with no selection, then typing y,")

run("- a  b", 3, "vl\\fbz<Esc>")
expect({ "- a  **z**b" }, "\\fb on a selection of only spaces, then typing z,")

run("- Read the guide today", 11, "ve\\fbu")
expect({ "- Read the guide today" }, "\\fb and one u")

vim.api.nvim_buf_set_lines(buf, 0, -1, false, { "- one", "- two" })
vim.api.nvim_win_set_cursor(0, { 1, 2 })
vim.api.nvim_feedkeys(vim.keycode("vj\\fb"), "mtx", false)
if vim.api.nvim_get_mode().mode ~= "n" then
  fail("\\fb on a selection over two lines left Neovim in mode " .. vim.api.nvim_get_mode().mode)
end
expect({ "- one", "- two" }, "\\fb on a selection over two lines")

vim.api.nvim_feedkeys(vim.keycode("V\\fb"), "mtx", false)
expect({ "- one", "- two" }, "\\fb on a linewise selection")

vim.cmd("qall!")
