-- The page's name on the window's top line, with the plugin's defaults, on a copy of the LSP
-- fixture garden: the full name in a wide window, the page's own name after `…` in a narrow one,
-- another plugin's top line left alone, the line cleared for a buffer outside the garden, and
-- `<leader>uB` turning it off and on. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

-- What the window's top line shows.
local function top_line(win)
  win = win or vim.api.nvim_get_current_win()
  local value = vim.wo[win].winbar
  if value == "" then
    return ""
  end
  return vim.api.nvim_eval_statusline(value, { winid = win, use_winbar = true }).str
end

-- Opens `file` and waits until the plugin knows the page's title.
local function edit(file)
  vim.cmd("edit " .. vim.fn.fnameescape(file))
  if not vim.wait(20000, function()
    return vim.b.lsg_title ~= nil
  end, 50) then
    fail("no page title for " .. file)
  end
end

edit("pages/Fruit___Apple.md")
vim.cmd("normal! G")
if vim.trim(top_line()) ~= "Fruit / Apple" then
  fail(("a wide window's top line reads %q"):format(top_line()))
end
say("a nested page shows its full name on the top line")

vim.cmd("vsplit")
vim.api.nvim_win_set_width(0, 12)
local narrow = vim.trim(top_line())
if not (vim.startswith(narrow, "…") and vim.endswith(narrow, "Apple")) then
  fail(("a narrow window's top line reads %q"):format(narrow))
end
vim.cmd("only")
say("a narrow window shows … and the page's own name")

vim.cmd("enew")
if vim.wo.winbar ~= "" then
  fail(("a buffer outside the garden kept the top line %q"):format(vim.wo.winbar))
end
say("a buffer outside the garden clears the top line")

-- A plugin that sets a window's own top line, as dropbar.nvim does, and one that sets the global
-- top line, as lualine does. Each page enters the window for the first time, since Neovim gives a
-- buffer back the window options it last had.
local function wait_title()
  vim.wait(20000, function()
    return vim.b.lsg_title ~= nil
  end, 50)
end
vim.cmd("vnew")
vim.wo.winbar = "another plugin"
vim.cmd("edit pages/Fruit___Pear.md")
wait_title()
if vim.wo.winbar ~= "another plugin" then
  fail(("another plugin's window top line became %q"):format(vim.wo.winbar))
end
vim.cmd("close")
vim.cmd("vnew")
vim.go.winbar = "global plugin"
vim.cmd("edit " .. vim.fn.fnameescape("pages/multi word.md"))
wait_title()
if vim.wo.winbar ~= "global plugin" then
  fail(("another plugin's global top line became %q"):format(vim.wo.winbar))
end
vim.cmd("close")
vim.go.winbar = ""
say("another plugin's top line stays")

vim.cmd("buffer pages/Fruit___Apple.md")
if vim.trim(top_line()) ~= "Fruit / Apple" then
  fail(("the top line did not come back: %q"):format(top_line()))
end
vim.api.nvim_feedkeys(vim.keycode("<leader>uB"), "mx", false)
if vim.wo.winbar ~= "" then
  fail("<leader>uB left the top line on")
end
vim.api.nvim_feedkeys(vim.keycode("<leader>uB"), "mx", false)
if vim.trim(top_line()) ~= "Fruit / Apple" then
  fail(("a second <leader>uB did not bring the top line back: %q"):format(top_line()))
end
say("<leader>uB turns the top line off and on")

vim.cmd("qall!")
