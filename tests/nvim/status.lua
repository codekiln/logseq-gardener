-- `:Lsg status` on a copy of the LSP fixture garden: the report opens in a window that stays
-- until `q` closes it, and the graph's folder has a line of its own, written with `~` for the
-- home folder, so its end is in view. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50) then
  fail("no logseq_gardener client attached")
end

local page = vim.api.nvim_get_current_win()
vim.cmd("Lsg status")
if not vim.wait(20000, function()
  return vim.api.nvim_get_current_win() ~= page
end, 50) then
  fail(":Lsg status opened no window")
end

local win = vim.api.nvim_get_current_win()
if vim.api.nvim_win_get_config(win).relative == "" then
  fail(":Lsg status opened a window that is not a floating window")
end
local lines = vim.api.nvim_buf_get_lines(vim.api.nvim_win_get_buf(win), 0, -1, false)
local root = vim.fn.fnamemodify(vim.fn.getcwd(), ":~")
if lines[1] ~= "Graph: " .. root and lines[1] ~= "Graph: " .. vim.fn.fnamemodify(vim.fn.resolve(vim.fn.getcwd()), ":~") then
  fail(("the report's first line reads %q, not the graph's folder %q"):format(lines[1], root))
end
if not (lines[2] or ""):match("^%d+ pages and %d+ journals, read in %d+ ms$") then
  fail(("the report's second line reads %q"):format(lines[2] or ""))
end
if not (lines[3] or ""):match("^lsg ") then
  fail(("the report's third line reads %q"):format(lines[3] or ""))
end
if vim.api.nvim_win_get_width(win) < vim.fn.strdisplaywidth(lines[1]) and not vim.wo[win].wrap then
  fail("the report's window cuts off the graph's folder")
end
say(":Lsg status shows the graph's whole folder on a line of its own")

-- The window stays after a moment, as a notification would not.
-- fixed-wait: checks that the window stays, and no event says it won't close.
vim.wait(200)
if not vim.api.nvim_win_is_valid(win) then
  fail("the report's window closed by itself")
end
-- A second `:Lsg status`, from the page, replaces the first window.
local function floats()
  return vim.tbl_filter(function(w)
    return vim.api.nvim_win_get_config(w).relative ~= ""
  end, vim.api.nvim_list_wins())
end
vim.api.nvim_set_current_win(page)
vim.cmd("Lsg status")
if not vim.wait(20000, function()
  return not vim.api.nvim_win_is_valid(win) and vim.api.nvim_get_current_win() ~= page
end, 50) then
  fail("a second :Lsg status did not replace the first window")
end
if #floats() ~= 1 then
  fail(("a second :Lsg status left %d floating windows"):format(#floats()))
end
win = vim.api.nvim_get_current_win()
say("a second :Lsg status replaces the first window")

vim.api.nvim_feedkeys(vim.keycode("q"), "x", false)
if vim.api.nvim_win_is_valid(win) then
  fail("q left the report's window open")
end
if vim.api.nvim_get_current_win() ~= page then
  fail("closing the report did not return to the page")
end
say("q closes the :Lsg status window and returns to the page")

vim.cmd("qall!")
