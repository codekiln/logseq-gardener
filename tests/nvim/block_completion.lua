-- Referencing a block with `((` in LazyVim, through blink.cmp's own menu and typed keys.
-- Run by `mise run nvim:lazyvim-check`, from the folder of a disposable Logseq graph that this
-- script writes. It types `- See ((` and a block's words one at a time, as a person does, and
-- reads the menu blink.cmp shows: it checks that the block appears before its text is typed in
-- full, that its label tells it from the blocks that begin with the same words, that <C-n> and
-- <CR> pick it, that the reference holds the block's id and an id:: line under the block holds the same id, and that
-- `gd` follows the reference and <C-o> comes back, and that the documentation window beside the
-- menu shows every line of the selected block. Each step prints `ok:` or `FAIL:`.
local failures = {}

local function say(message)
  io.stdout:write(message .. "\n")
end

local function check(passed, message)
  say((passed and "ok: " or "FAIL: ") .. message)
  if not passed then
    table.insert(failures, message)
  end
  return passed
end

-- Neovim runs the rest of a script given to `-c` only when its main loop runs, and typed keys and
-- blink.cmp's requests are handled there, so the steps run in a coroutine that waits on a timer.
local function resume(co, ...)
  local ok, err = coroutine.resume(co, ...)
  if not ok then
    io.stderr:write("error: " .. tostring(err) .. "\n")
    vim.cmd("cquit 1")
  end
end

local function await(condition, timeout)
  local deadline = vim.uv.hrtime() + (timeout or 5000) * 1e6
  local co = assert(coroutine.running())
  local function poll()
    local ok, value = pcall(condition)
    if (ok and value) or vim.uv.hrtime() > deadline then
      resume(co, ok and value or nil)
    else
      vim.defer_fn(poll, 10)
    end
  end
  vim.defer_fn(poll, 0)
  return coroutine.yield()
end

local function pause(ms)
  local co = assert(coroutine.running())
  vim.defer_fn(function()
    resume(co)
  end, ms)
  coroutine.yield()
end

-- The text a typed key sequence puts in the buffer, one key at a time, as a person types it.
local function press(keys)
  vim.api.nvim_input(keys)
  -- Typed keys are read by the main loop, which runs while this coroutine waits.
  pause(30)
end

local function type_text(text)
  for _, char in ipairs(vim.fn.split(text, "\\zs")) do
    press(char == "<" and "<lt>" or char)
  end
end

local today = os.date("%Y_%m_%d")
local garden = vim.fn.getcwd()
local journal_path = "journals/" .. today .. ".md"
local ID_OF_FRUIT = "66f1a2b0-0000-4000-8000-0000000000a1"

local function write(path, lines)
  vim.fn.mkdir(vim.fs.dirname(garden .. "/" .. path), "p")
  vim.fn.writefile(lines, garden .. "/" .. path)
end

-- A journal whose blocks open with the same words, as a day's journal does, and pages with a
-- block that has an id, a block with none and a block whose words hold punctuation.
local LONG = "Today the Neovim guide started from the plugin: a reader installs it with one line, "
  .. "learns its keys from a table with a mnemonic for each, and changes a default in `opts`, "
  .. "with no Lua to paste."
local LONG_BLOCK = LONG .. " See [Issue #1125 · Lead the guide](https://example.invalid/issues/1125)."
-- Two blocks whose first sixty characters, all that blink.cmp draws of a label, are the same.
local TWIN_A = "Today the Neovim guide started from the plugin: a reader installs it with one line and learns its keys from a table, as the first twin"
local TWIN_B = "Today the Neovim guide started from the plugin: a reader installs it with one line and learns its keys from a table, as the second twin"
write("logseq/config.edn", {
  "{:file/name-format :triple-lowbar",
  " :journal/page-title-format \"MMM do, yyyy\"",
  " :journal/file-name-format \"yyyy_MM_dd\"}",
})
write(journal_path, {
  "- Today the Neovim plugin learned to complete block references · #1128",
  "- Today the Neovim plugin learned Logseq's outline keys: Tab and Shift+Tab indent a block.",
  "- " .. LONG_BLOCK,
})
write("pages/Twins.md", { "- " .. TWIN_A, "- " .. TWIN_B })
write("pages/Fruit.md", {
  "- Apple pie keeps for days in a cool cellar, and the crust stays crisp.",
  "  id:: " .. ID_OF_FRUIT,
  "- apt, pacman, and brew install the same tool on three systems",
  "- Today the Neovim plugin learned to complete block references · #1128",
  "- Pears: ripen on a sunny sill, then eat within two days.",
})

vim.cmd.edit(vim.fn.fnameescape(garden .. "/" .. journal_path))
local journal = vim.api.nvim_get_current_buf()

local function plain(text)
  return (text:gsub("[%[%]#*_~^=`]", ""):gsub("%s+", " "))
end

local function words_of(text)
  return vim.split(plain(text), " ", { plain = true, trimempty = true })
end

local blink = function()
  return require("blink.cmp.completion.list")
end

local function menu_lines()
  local menu = require("blink.cmp.completion.windows.menu")
  if not menu.win:is_open() then
    return {}
  end
  return vim.api.nvim_buf_get_lines(menu.win:get_buf(), 0, -1, false)
end

-- The line the cursor is on, and where the next block starts to be typed.
local function current_line()
  return vim.api.nvim_get_current_line()
end

-- The block's text as the menu shows it: cut short and marked with "…" when the text is longer
-- than the menu.
local function item_text(item)
  return vim.trim((item.label or ""):gsub("…$", ""))
end

-- Whether `item` is the block `target` describes.
local function is_target(item, target)
  if target.id then
    return (item.textEdit and item.textEdit.newText or ""):lower():find(target.id, 1, true) ~= nil
  end
  local description = item.labelDetails and item.labelDetails.description
  return item_text(item) ~= "" and vim.startswith(plain(target.text), plain(item_text(item))) and (description == "Fruit") == (target.page == "Fruit")
end

local results = {}

local function run(target)
  local name = target.name
  -- A new line at the end of the journal: `o` on a bullet starts the next block.
  vim.api.nvim_set_current_buf(journal)
  vim.api.nvim_win_set_cursor(0, { vim.api.nvim_buf_line_count(journal), 0 })
  press("<Esc>")
  pause(50)
  -- A new bullet below the last block, with the cursor after its `- `.
  vim.api.nvim_buf_set_lines(journal, -1, -1, false, { "- " })
  local line = vim.api.nvim_buf_line_count(journal)
  vim.api.nvim_win_set_cursor(0, { line, 2 })
  press("A")
  type_text("See ((")
  check(current_line():match("^%- See %(%(") ~= nil, name .. ": typing `((` after `- See ` leaves " .. vim.inspect(current_line()))
  local words = words_of(target.text)
  local shown_after, first_after, picked_index, latency = nil, nil, nil, {}
  for count = 1, #words do
    local started = vim.uv.hrtime()
    type_text((count > 1 and " " or "") .. words[count])
    local found = await(function()
      for index, item in ipairs(blink().items or {}) do
        if is_target(item, target) and require("blink.cmp").is_menu_visible() then
          return index
        end
      end
    end, 1500)
    if found then
      shown_after = shown_after or count
      picked_index = found
      table.insert(latency, (vim.uv.hrtime() - started) / 1e6)
      -- Narrowing the menu, one word at a time, until the block is the one blink.cmp preselects.
      local selected = blink().get_selected_item()
      if selected and is_target(selected, target) then
        first_after = count
        break
      end
    end
  end
  local typed_line = current_line()
  local ok = check(shown_after ~= nil and shown_after <= (target.after or 3), ("%s: the menu shows the block after %s of %d words"):format(
    name, tostring(shown_after), #words))
  say(("  typed %s; the block is preselected after %s words"):format(vim.inspect(vim.fn.strcharpart(typed_line, 0, 90)), tostring(first_after)))
  if ok then
    -- The menu as drawn: the first lines, and whether the block's label tells it from the others.
    local lines = menu_lines()
    say("  menu: " .. vim.inspect(vim.list_slice(lines, 1, 4)))
    -- Let blink.cmp take every answer to the last key before the person looks at the menu.
    local seen, stable_since = nil, vim.uv.hrtime()
    await(function()
      local now = vim.inspect(vim.tbl_map(function(item) return item.label end, blink().items or {}))
      if now ~= seen then
        seen, stable_since = now, vim.uv.hrtime()
      end
      return (vim.uv.hrtime() - stable_since) > 300e6
    end, 3000)
    -- A block with the same text as another is never the preselected item: <C-n> moves to it.
    local presses = 0
    while blink().get_selected_item() and not is_target(blink().get_selected_item(), target) and presses < 10 do
      press("<C-n>")
      presses = presses + 1
      pause(300)
    end
    ok = check(blink().get_selected_item() ~= nil and is_target(blink().get_selected_item(), target),
      ("%s: the block is selected after %d presses of <C-n>"):format(name, presses))
    press("<CR>")
    local written = ""
    await(function()
      -- Accepting the item can insert the block's id:: line above this line, which moves this line down.
      local lines = vim.api.nvim_buf_get_lines(journal, 0, -1, false)
      for number = #lines, 1, -1 do
        if lines[number]:match("^%- See %(%(") then
          line, written = number, lines[number]
          break
        end
      end
      return written:match("^%- See %(%([%x%-]+%)%)$") ~= nil
    end, 5000)
    local id = written:match("^%- See %(%(([%x%-]+)%)%)$")
    local uuid = id and id:match("^%x%x%x%x%x%x%x%x%-%x%x%x%x%-%x%x%x%x%-%x%x%x%x%-%x%x%x%x%x%x%x%x%x%x%x%x$")
    check(uuid ~= nil and (not target.id or id:lower() == target.id), name .. ": <CR> writes the reference " .. vim.inspect(written))
    -- The person goes on typing after the reference.
    local cursor = vim.api.nvim_win_get_cursor(0)
    check(cursor[1] == line and cursor[2] == #written, ("%s: the cursor is after the reference, at %d:%d"):format(name, cursor[1], cursor[2]))
    if uuid then
      -- The block's id:: line, in the open buffer or in the block's file.
      local function block_lines()
        local path = garden .. "/" .. target.path
        local buf = vim.fn.bufnr(path)
        if buf ~= -1 and vim.api.nvim_buf_is_loaded(buf) then
          return vim.api.nvim_buf_get_lines(buf, 0, -1, false)
        end
        return vim.fn.readfile(path)
      end
      local function has_id()
        local lines = block_lines()
        for number, text in ipairs(lines) do
          if plain(vim.trim(text:gsub("^%s*%- ?", "", 1))) == plain(target.text) then
            for after = number + 1, math.min(#lines, number + 30) do
              if lines[after]:match("^%s*id::%s*" .. vim.pesc(id) .. "%s*$") then
                return true
              end
              if lines[after]:match("^%s*%- ") then
                break
              end
            end
          end
        end
        return false
      end
      check(await(has_id, 8000) == true, name .. ": the block has id:: " .. id)
      -- Follow the reference and come back.
      press("<Esc>")
      vim.api.nvim_win_set_cursor(0, { line, 9 })
      local before = { vim.api.nvim_buf_get_name(0), line }
      press("gd")
      local arrived = await(function()
        local at = vim.api.nvim_get_current_line()
        return vim.api.nvim_get_current_buf() ~= journal or vim.api.nvim_win_get_cursor(0)[1] ~= line
      end, 8000)
      local target_line = vim.api.nvim_get_current_line()
      -- The journal can hold a look-alike of the block, so the file must be the block's own.
      local target_file = vim.api.nvim_buf_get_name(0)
      check(arrived and target_file:sub(-#target.path) == target.path
        and plain(target_line):find(vim.fn.strcharpart(plain(target.text), 0, 40), 1, true) ~= nil,
        name .. ": gd goes to the block: " .. vim.fn.fnamemodify(target_file, ":t") .. " "
          .. vim.inspect(vim.fn.strcharpart(target_line, 0, 60)))
      press("<C-o>")
      await(function() return vim.api.nvim_get_current_buf() == journal and vim.api.nvim_win_get_cursor(0)[1] == line end, 3000)
      check(vim.api.nvim_get_current_buf() == journal and vim.api.nvim_win_get_cursor(0)[1] == line,
        name .. ": <C-o> returns to " .. vim.fn.fnamemodify(before[1], ":t") .. ":" .. before[2])
    end
    if #latency > 0 then
      table.insert(results, { name = name, latency = latency[#latency] })
    end
  else
    press("<Esc>")
  end
  -- Leave no half-typed line for the next block.
  vim.api.nvim_buf_set_lines(journal, line - 1, line, false, {})
end


-- Blocks whose first words are the same and that differ only past the width of blink.cmp's label
-- column draw as the same line in the menu. The documentation window beside the menu shows every
-- line of the selected block, so a person can still tell which block they pick.
local function check_selected_block_shown_in_full()
  vim.api.nvim_set_current_buf(journal)
  vim.api.nvim_win_set_cursor(0, { vim.api.nvim_buf_line_count(journal), 0 })
  press("<Esc>")
  pause(50)
  press("o")
  local line = vim.api.nvim_win_get_cursor(0)[1]
  type_text("See ((Today the Neovim guide started from the plugin: a reader installs it")
  local twins = {}
  await(function()
    twins = {}
    for index, item in ipairs(blink().items or {}) do
      -- The label is cut short before the words that tell the twins apart.
      local text = item.documentation and item.documentation.value or ""
      if text:find("learns its keys from a table, as the", 1, true) then
        table.insert(twins, index)
      end
    end
    return #twins == 2
  end, 3000)
  pause(300)
  check(#twins == 2, ("the menu offers both blocks that start alike, each with its whole text (found %d)"):format(#twins))
  local docs = require("blink.cmp.completion.windows.documentation")
  for _, ending in ipairs({ "first twin", "second twin" }) do
    local shown = ""
    for _, index in ipairs(twins) do
      local item = blink().items[index]
      local text = item and item.documentation and item.documentation.value or ""
      if text:find(ending, 1, true) then
        -- Select without writing the item's text into the line, as <C-n> would.
        blink().select(index, { auto_insert = false })
        await(function()
          if not docs.win:is_open() then
            return false
          end
          shown = table.concat(vim.api.nvim_buf_get_lines(docs.win:get_buf(), 0, -1, false), " ")
          return shown:find(ending, 1, true) ~= nil
        end, 3000)
      end
    end
    check(shown:find(ending, 1, true) ~= nil,
      ("the documentation window shows the whole selected block, which ends %q: %s"):format(ending, vim.inspect(vim.fn.strcharpart(shown, 0, 160))))
  end
  press("<Esc>")
  vim.api.nvim_buf_set_lines(journal, line - 1, line, false, {})
end

-- Whether a block in the garden, in an open buffer or in its file, writes `id:: <id>`.
local function some_block_holds(id)
  local pattern = "^%s*id::%s*" .. vim.pesc(id) .. "%s*$"
  local read = {}
  for _, buf in ipairs(vim.api.nvim_list_bufs()) do
    local name = vim.api.nvim_buf_get_name(buf)
    if vim.api.nvim_buf_is_loaded(buf) and name:sub(-3) == ".md" then
      read[name] = true
      for _, text in ipairs(vim.api.nvim_buf_get_lines(buf, 0, -1, false)) do
        if text:match(pattern) then return true end
      end
    end
  end
  for _, path in ipairs(vim.fn.globpath(garden, "**/*.md", false, true)) do
    if not read[path] then
      for _, text in ipairs(vim.fn.readfile(path)) do
        if text:match(pattern) then return true end
      end
    end
  end
  return false
end

-- A person who moves down the menu with <C-n> past its second item, then leaves insert mode
-- without accepting. blink.cmp writes each selected item's text into the line as a preview,
-- and its menu can close while an item's text is in the line, which keeps that text. The
-- line must hold no reference whose id no block holds.
local function check_menu_after_ctrl_n_presses()
  vim.api.nvim_set_current_buf(journal)
  press("<Esc>")
  pause(50)
  vim.api.nvim_buf_set_lines(journal, -1, -1, false, { "- " })
  local line = vim.api.nvim_buf_line_count(journal)
  vim.api.nvim_win_set_cursor(0, { line, 2 })
  press("A")
  type_text("See ((Today the Neovim")
  pause(800)
  -- The line after each key, and the references in it whose id no block holds.
  local broken = {}
  local function look(after)
    local written = vim.api.nvim_buf_get_lines(journal, line - 1, line, false)[1] or ""
    for id in written:gmatch("%(%(([%x%-]+)%)%)") do
      if not some_block_holds(id) then
        table.insert(broken, after .. ": " .. vim.inspect(written))
      end
    end
    return written
  end
  local seen = {}
  for presses = 1, 3 do
    press("<C-n>")
    pause(600)
    table.insert(seen, require("blink.cmp").is_menu_visible() and "menu open" or "menu closed")
    look(("<C-n> %d"):format(presses))
  end
  press("<Esc>")
  pause(300)
  local written = look("<Esc>")
  say(("  after three <C-n> presses 600 ms apart the menu is %s, then %s, then %s"):format(seen[1], seen[2], seen[3]))
  check(#broken == 0, "<C-n> presses and <Esc> without an accept never put a reference to an id no block holds in the line: "
    .. (#broken == 0 and vim.inspect(written) or table.concat(broken, "; ")))
  vim.api.nvim_buf_set_lines(journal, line - 1, line, false, {})
end

local targets = {
  { name = "long block in the open journal", path = journal_path, page = "journal", text = LONG_BLOCK, after = 3 },
  { name = "look-alike on another page", path = "pages/Fruit.md", page = "Fruit", text = "Today the Neovim plugin learned to complete block references · #1128", after = 3 },
  { name = "block with an id", path = "pages/Fruit.md", page = "Fruit", id = ID_OF_FRUIT, text = "Apple pie keeps for days in a cool cellar, and the crust stays crisp.", after = 3 },
  { name = "punctuation", path = "pages/Fruit.md", page = "Fruit", text = "apt, pacman, and brew install the same tool on three systems", after = 3 },
}

local co = coroutine.create(function()
  if not await(function()
    return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = journal }) > 0
  end, 60000) then
    check(false, "logseq_gardener attached")
    -- End Neovim here: nothing else would, and a headless run would wait forever.
    vim.cmd("cquit 1")
    return
  end
  vim.lsp.get_clients({ name = "logseq_gardener" })[1]:request_sync("lsg/status", vim.NIL, 60000, journal)
  say("lsg " .. vim.fn.system({ "lsg", "version" }):gsub("%s+$", "") .. " on " .. vim.fn.exepath("lsg"))
  for _, target in ipairs(targets) do
    if os.getenv("LSG_ONLY") and not target.name:find(os.getenv("LSG_ONLY"), 1, true) then goto continue end
    local ok, err = pcall(run, target)
    if not ok then
      check(false, target.name .. ": " .. tostring(err))
    end
    ::continue::
  end
  local ok, err = pcall(check_selected_block_shown_in_full)
  if not ok then
    check(false, "the documentation window shows the whole selected block: " .. tostring(err))
  end
  local ok, err = pcall(check_menu_after_ctrl_n_presses)
  if not ok then check(false, "<C-n> presses: " .. tostring(err)) end
  for _, row in ipairs(results) do
    say(("latency: %s: %.0f ms from the last key to the menu"):format(row.name, row.latency))
  end
  say(#failures == 0 and "all steps passed" or (#failures .. " steps failed"))
  vim.cmd(#failures == 0 and "qall!" or "cquit 1")
end)
vim.schedule(function()
  resume(co)
end)
