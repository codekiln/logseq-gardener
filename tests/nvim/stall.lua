-- The stall log on pages/Recipes.md of a copy of the LSP fixture garden: a busy main loop in insert
-- mode records one stall with the mode and memory, a short pause and normal mode record none, a long
-- stall warns once, a command run with `<C-o>` keeps the watch, and `:checkhealth lsg` lists the stalls (issue #1638). Run by
-- `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

-- Neovim reads typed keys only when its main loop runs, so the steps run in a coroutine that
-- waits on a timer, as tests/nvim/block_completion.lua does.
local function pause(ms)
  local co = assert(coroutine.running())
  vim.defer_fn(function()
    local ok, err = coroutine.resume(co)
    if not ok then
      fail(tostring(err))
    end
  end, ms)
  coroutine.yield()
end

local stall = require("lsg.stall")
local buf = vim.api.nvim_get_current_buf()

-- Keep the test's stalls out of the log of the person who runs it.
local log = vim.fn.tempname()
stall.log_path = function()
  return log
end
local warnings = {}
local notify = vim.notify
vim.notify = function(message, level, opts)
  if level == vim.log.levels.WARN and message:find("Neovim stopped") then
    table.insert(warnings, message)
  end
  return notify(message, level, opts)
end

local function log_lines()
  if vim.fn.filereadable(log) == 0 then
    return {}
  end
  return vim.fn.readfile(log)
end

-- Let the timer tick a few times, then hold the main loop for `ms`, then let it tick again.
local function hold(ms)
  pause(500)
  vim.uv.sleep(ms)
  pause(500)
end

-- Wait up to 20 seconds for `check` to hold. The caller checks again and says what failed.
local function await(check)
  for _ = 1, 400 do
    if check() then
      return
    end
    pause(50)
  end
end

local function steps()
  for _ = 1, 400 do
    if #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) > 0 then
      break
    end
    pause(50)
  end
  if #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) == 0 then
    fail("no logseq_gardener client attached")
  end

  if stall.running() then
    fail("the stall timer runs in normal mode")
  end
  hold(1300)
  if #log_lines() ~= 0 then
    fail("a stall in normal mode was recorded: " .. table.concat(log_lines(), " | "))
  end

  vim.api.nvim_input("i")
  await(function()
    return vim.api.nvim_get_mode().mode == "i"
  end)
  if vim.api.nvim_get_mode().mode ~= "i" then
    fail("expected insert mode, got " .. vim.api.nvim_get_mode().mode)
  end
  if not stall.running() then
    fail("the stall timer doesn't run in insert mode in a Logseq page")
  end

  hold(300)
  if #log_lines() ~= 0 then
    fail("a 300 ms pause was recorded as a stall: " .. table.concat(log_lines(), " | "))
  end

  hold(1300)
  local lines = log_lines()
  if #lines ~= 1 then
    fail(("a 1.3 s stall in insert mode left %d lines in the log"):format(#lines))
  end
  local ms = tonumber(lines[1]:match("\t(%d+) ms\t"))
  if not ms or ms < 1000 or ms > 2500 then
    fail("the stall's length is wrong: " .. lines[1])
  end
  if
    not lines[1]:find("\tmode i\t", 1, true)
    or not lines[1]:find("%d+ MB\t")
    or not lines[1]:find("Recipes.md", 1, true)
  then
    fail("the line lacks the mode, memory or file: " .. lines[1])
  end
  if #warnings ~= 0 then
    fail("a stall under two seconds warned: " .. warnings[1])
  end

  hold(2300)
  hold(2300)
  if #log_lines() ~= 3 then
    fail(("expected 3 lines after two long stalls, got %d"):format(#log_lines()))
  end
  if #warnings ~= 1 or not warnings[1]:find(":checkhealth lsg", 1, true) then
    fail(("expected one warning naming :checkhealth lsg, got %d: %s"):format(#warnings, warnings[1] or ""))
  end

  -- A command run with `<C-o>` keeps the watch, and its stall counts.
  vim.api.nvim_input("<C-o>:lua vim.uv.sleep(1300)<CR>")
  await(function()
    return vim.api.nvim_get_mode().mode == "i" and stall.running() and #log_lines() == 4
  end)
  if vim.api.nvim_get_mode().mode ~= "i" or not stall.running() then
    fail(("after <C-o>, the mode is %s and the timer runs: %s"):format(vim.api.nvim_get_mode().mode, tostring(stall.running())))
  end
  if #log_lines() ~= 4 then
    fail(("a 1.3 s command run with <C-o> left %d lines in the log, expected 4"):format(#log_lines()))
  end

  vim.api.nvim_input("<Esc>")
  await(function()
    return not stall.running()
  end)
  if stall.running() then
    fail("the stall timer still runs after insert mode ended")
  end

  -- The health check lists the stalls, newest first, with the log's path.
  vim.cmd("checkhealth lsg")
  local report = ""
  await(function()
    report = table.concat(vim.api.nvim_buf_get_lines(0, 0, -1, false), "\n")
    return report:find("(stalls this session: 4)", 1, true) and report:find(log, 1, true)
  end)
  if not report:find("(stalls this session: 4)", 1, true) or not report:find(log, 1, true) then
    fail("the health check doesn't list the stalls:\n" .. report)
  end

  io.stdout:write(("stall: recorded %s\n"):format(lines[1]))
  vim.cmd("qall!")
end

local co = coroutine.create(steps)
local ok, err = coroutine.resume(co)
if not ok then
  fail(tostring(err))
end
