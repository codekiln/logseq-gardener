-- `<localleader>s`, `:Lsg split` and a Shift-click open the page or block of the Logseq link under
-- the cursor in a new window to the right, as Logseq's Shift-click opens it in the right sidebar,
-- on pages/Recipes.md of a copy of the LSP fixture garden. A page with no file opens as a new
-- buffer. On plain text no window opens. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

-- Neovim reads keys and mouse events from its input queue only between steps of its main loop, so
-- the check runs in a coroutine and gives way to the loop after each one.
local function pause(ms)
  local co = coroutine.running()
  vim.defer_fn(function()
    coroutine.resume(co)
  end, ms)
  coroutine.yield()
end

local function check()
  local buf = vim.api.nvim_get_current_buf()
  local recipes = vim.api.nvim_buf_get_name(buf)
  local first_win = vim.api.nvim_get_current_win()
  if
    not vim.wait(20000, function()
      return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) > 0
    end, 50)
  then
    fail("no logseq_gardener client attached")
  end
  local client = vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf })[1]
  if
    not vim.wait(20000, function()
      local answer = client:request_sync("textDocument/documentSymbol", {
        textDocument = vim.lsp.util.make_text_document_params(buf),
      }, 1000, buf)
      return answer and answer.result and #answer.result > 0
    end, 100)
  then
    fail("the server answered no document symbols for pages/Recipes.md")
  end

  vim.o.mouse = "a"
  vim.o.splitright = false

  local function find(needle)
    for lnum, line in ipairs(vim.api.nvim_buf_get_lines(buf, 0, -1, false)) do
      local col = line:find(needle, 1, true)
      if col then
        return lnum, col - 1
      end
    end
    fail("pages/Recipes.md has no " .. needle)
  end

  -- Back to one window on pages/Recipes.md.
  local function reset()
    vim.api.nvim_set_current_win(first_win)
    vim.cmd("silent! only!")
    vim.cmd("buffer " .. buf)
  end

  -- The new window opened to the right of pages/Recipes.md, shows the file ending in `tail`, and
  -- has the cursor; `Ctrl-o` in it comes back to pages/Recipes.md.
  local function expect_split(how, tail)
    local ok = vim.wait(20000, function()
      return #vim.api.nvim_tabpage_list_wins(0) == 2 and vim.api.nvim_buf_get_name(0):sub(-#tail) == tail
    end, 50)
    if not ok then
      fail(("%s left %d windows, the cursor on %s"):format(how, #vim.api.nvim_tabpage_list_wins(0), vim.api.nvim_buf_get_name(0)))
    end
    local win = vim.api.nvim_get_current_win()
    if vim.api.nvim_win_get_buf(first_win) ~= buf then
      fail(how .. " changed the first window's buffer")
    end
    if vim.fn.win_screenpos(win)[2] <= vim.fn.win_screenpos(first_win)[2] then
      fail(how .. " opened the window to the left")
    end
    vim.api.nvim_feedkeys(vim.keycode("<C-o>"), "nx", false)
    if vim.api.nvim_buf_get_name(0) ~= recipes then
      fail("Ctrl-o in the split after " .. how .. " went to " .. vim.api.nvim_buf_get_name(0))
    end
    say(("%s opened %s in a split to the right, and Ctrl-o there came back"):format(how, tail:sub(2)))
  end

  local localleader = vim.g.maplocalleader

  -- The key on a page link to an alias, and on a link to a page with no file.
  for _, case in ipairs({
    { "[[Malus]]", "/pages/Fruit___Apple.md" },
    { "[[Fruit/Quince]]", "/pages/Fruit___Quince.md" },
  }) do
    reset()
    local lnum, col = find(case[1])
    vim.api.nvim_win_set_cursor(0, { lnum, col + 3 })
    vim.api.nvim_feedkeys(localleader .. "s", "mx", false)
    expect_split(localleader .. "s on " .. case[1], case[2])
  end

  -- `:Lsg split` on a block reference opens the page that holds the block.
  reset()
  local lnum, col = find("((66f1a2b0-0000-4000-8000-000000000002))")
  vim.api.nvim_win_set_cursor(0, { lnum, col + 5 })
  vim.cmd("Lsg split")
  if #vim.api.nvim_tabpage_list_wins(0) ~= 2 or vim.api.nvim_buf_get_name(0) == recipes then
    fail(":Lsg split on a block reference opened no split")
  end
  say(":Lsg split on a block reference opened " .. vim.fn.fnamemodify(vim.api.nvim_buf_get_name(0), ":t") .. " in a split")

  -- On plain text the key opens no window.
  reset()
  lnum, col = find("from the cellar")
  vim.api.nvim_win_set_cursor(0, { lnum, col + 3 })
  vim.api.nvim_feedkeys(localleader .. "s", "mx", false)
  if #vim.api.nvim_tabpage_list_wins(0) ~= 1 then
    fail(localleader .. "s on plain text opened a window")
  end
  say(localleader .. "s on plain text opened no window")

  -- A Shift-click on a tag opens its page in a split.
  reset()
  vim.api.nvim_win_set_cursor(0, { 1, 0 })
  lnum, col = find("#[[multi word]]")
  local pos = vim.fn.screenpos(0, lnum, col + 5)
  vim.api.nvim_input_mouse("left", "press", "S", 0, pos.row - 1, pos.col - 1)
  pause(50)
  vim.api.nvim_input_mouse("left", "release", "S", 0, pos.row - 1, pos.col - 1)
  expect_split("a Shift-click on #[[multi word]]", "/pages/multi word.md")

  -- A Shift-click on plain text opens no window.
  reset()
  vim.api.nvim_win_set_cursor(0, { 1, 0 })
  lnum, col = find("from the cellar")
  pos = vim.fn.screenpos(0, lnum, col + 3)
  vim.api.nvim_input_mouse("left", "press", "S", 0, pos.row - 1, pos.col - 1)
  pause(50)
  vim.api.nvim_input_mouse("left", "release", "S", 0, pos.row - 1, pos.col - 1)
  -- fixed-wait: checks that no window opens, and no event says none will.
  pause(200)
  if #vim.api.nvim_tabpage_list_wins(0) ~= 1 or vim.api.nvim_win_get_cursor(0)[1] ~= lnum then
    fail("a Shift-click on plain text opened a window or left the cursor elsewhere")
  end
  say("a Shift-click on plain text placed the cursor and opened no window")

  vim.cmd("qall!")
end

coroutine.wrap(function()
  local ok, err = pcall(check)
  if not ok then
    fail(tostring(err))
  end
end)()
