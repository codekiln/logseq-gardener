-- A click on a Logseq link opens its page or block, as go to definition does, on
-- pages/Recipes.md of a copy of the LSP fixture garden, in another window when the clicked window
-- has 'winfixbuf'. A click elsewhere and a drag only place the cursor or select. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

-- Neovim reads the mouse events from its input queue only between steps of its main loop, so the
-- check runs in a coroutine and gives way to the loop after each click.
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

  -- The screen position, 0-based for `nvim_input_mouse`, of `needle` on pages/Recipes.md, `offset`
  -- bytes in. The test lines hold no wide or concealed text before the needle.
  local function where(needle, offset)
    for lnum, line in ipairs(vim.api.nvim_buf_get_lines(buf, 0, -1, false)) do
      local col = line:find(needle, 1, true)
      if col then
        local pos = vim.fn.screenpos(0, lnum, col + (offset or 0))
        return pos.row - 1, pos.col - 1, lnum
      end
    end
    fail("pages/Recipes.md has no " .. needle)
  end

  -- Click, or press, drag and release, then let the mapping and any jump run.
  local function click(row, col, drag_to)
    vim.api.nvim_input_mouse("left", "press", "", 0, row, col)
    if drag_to then
      pause(50)
      vim.api.nvim_input_mouse("left", "drag", "", 0, row, drag_to)
    end
    pause(50)
    vim.api.nvim_input_mouse("left", "release", "", 0, row, drag_to or col)
    pause(200)
  end

  -- Wait for the window to show the file ending in `tail`.
  local function shows(tail)
    return vim.wait(5000, function()
      return vim.api.nvim_buf_get_name(0):sub(-#tail) == tail
    end, 50)
  end

  local function back()
    vim.cmd("stopinsert")
    vim.api.nvim_feedkeys(vim.keycode("<Esc>"), "nx", false)
    vim.cmd("buffer " .. buf)
    vim.api.nvim_win_set_cursor(0, { 1, 0 })
  end

  -- A click on a page link to an alias, a tag and a page link inside a label opens the page; `Ctrl-o` comes back.
  for _, case in ipairs({
    { "[[Malus]]", 4, "/pages/Fruit___Apple.md" },
    { "#[[multi word]]", 5, "/pages/multi word.md" },
    { "([[Fruit/Pear]])", 5, "/pages/Fruit___Pear.md" },
  }) do
    back()
    local row, col, lnum = where(case[1], case[2])
    click(row, col)
    if not shows(case[3]) then
      fail(("a click on %s left the window on %s"):format(case[1], vim.api.nvim_buf_get_name(0)))
    end
    vim.api.nvim_feedkeys(vim.keycode("<C-o>"), "nx", false)
    if vim.api.nvim_buf_get_name(0) ~= recipes or vim.api.nvim_win_get_cursor(0)[1] ~= lnum then
      fail(
        ("Ctrl-o after the click on %s went to %s line %d"):format(
          case[1],
          vim.api.nvim_buf_get_name(0),
          vim.api.nvim_win_get_cursor(0)[1]
        )
      )
    end
    say(("a click on %s opened %s, and Ctrl-o came back"):format(case[1], case[3]:sub(2)))
  end

  -- A click on a block reference opens the page that holds the block.
  back()
  local row, col = where("((66f1a2b0-0000-4000-8000-000000000002))", 6)
  click(row, col)
  if not vim.wait(5000, function()
    return vim.api.nvim_buf_get_name(0) ~= recipes
  end, 50) then
    fail("a click on a block reference left the window on pages/Recipes.md")
  end
  say("a click on a block reference opened " .. vim.fn.fnamemodify(vim.api.nvim_buf_get_name(0), ":t"))

  -- A click on plain text only places the cursor.
  back()
  row, col = where("from the cellar", 5)
  click(row, col)
  if vim.api.nvim_buf_get_name(0) ~= recipes then
    fail("a click on plain text opened " .. vim.api.nvim_buf_get_name(0))
  end
  local _, cursor_col = unpack(vim.api.nvim_win_get_cursor(0))
  local line = vim.api.nvim_get_current_line()
  local first = line:find("from the cellar", 1, true)
  if not first or cursor_col < first - 1 or cursor_col >= first - 1 + #"from the cellar" then
    fail("a click on plain text put the cursor on " .. line:sub(cursor_col + 1))
  end
  say("a click on plain text placed the cursor and opened nothing")

  -- A click past the end of a line that ends in a link only places the cursor, though Neovim puts
  -- the cursor on the link's last character.
  back()
  vim.api.nvim_buf_set_lines(buf, -1, -1, false, { "- See also [[Malus]]" })
  local last = vim.api.nvim_buf_line_count(buf)
  if
    not vim.wait(20000, function()
      vim.api.nvim_win_set_cursor(0, { last, #"- See also [[Ma" })
      return require("lsg.link").at_cursor() ~= nil
    end, 100)
  then
    fail("the server found no link on the new last line")
  end
  local pos = vim.fn.screenpos(0, last, #"- See also [[Malus]]")
  click(pos.row - 1, pos.col + 3)
  if vim.api.nvim_buf_get_name(0) ~= recipes then
    fail("a click past the end of a line opened " .. vim.api.nvim_buf_get_name(0))
  end
  say("a click past the end of a line opened nothing")

  -- A drag that starts on a link selects text and opens nothing.
  back()
  row, col = where("[[Malus]]", 3)
  click(row, col, col + 10)
  local mode = vim.api.nvim_get_mode().mode
  if vim.api.nvim_buf_get_name(0) ~= recipes or not mode:match("^[vV\22]") then
    fail(("a drag from a link left mode %s on %s"):format(mode, vim.api.nvim_buf_get_name(0)))
  end
  say("a drag from a link selected text and opened nothing")

  -- In a window with 'winfixbuf', where `gd` would stop with E1513, a click opens the page in
  -- another window, and the fixed window keeps its buffer.
  back()
  local fixed = vim.api.nvim_get_current_win()
  vim.wo[fixed].winfixbuf = true
  row, col = where("[[Malus]]", 4)
  click(row, col)
  if not shows("/pages/Fruit___Apple.md") or vim.api.nvim_get_current_win() == fixed then
    fail("a click in a window with winfixbuf left the cursor on " .. vim.api.nvim_buf_get_name(0))
  end
  if vim.api.nvim_win_get_buf(fixed) ~= buf then
    fail("a click in a window with winfixbuf changed that window's buffer")
  end
  vim.api.nvim_set_current_win(fixed)
  vim.wo[fixed].winfixbuf = false
  vim.cmd("only")
  say("a click in a window with winfixbuf opened pages/Fruit___Apple.md in a new split")

  vim.cmd("qall!")
end

coroutine.wrap(function()
  local ok, err = pcall(check)
  if not ok then
    fail(tostring(err))
  end
end)()
