-- Record each time Neovim's main loop stops for a second or more while a person types in a Logseq
-- page. A timer's callback runs on the main loop, so when the loop stops the callback runs late,
-- and the lateness is the stall's length. Each stall gets a line in `lsg-stalls.log` in Neovim's
-- log folder, with the mode and memory that tell a held Press ENTER prompt apart from slow work on
-- the loop, and `:checkhealth lsg` lists them (issue #1638).
local M = {}

-- How often the timer ticks while a person types, in milliseconds.
M.interval = 200
-- A tick this much later than the one before records a stall.
M.threshold = 1000
-- The first stall this long in a session also shows a warning.
M.warn_after = 2000

---@class lsg.Stall
---@field at string local time when the loop ran again
---@field ms integer how long the loop stopped
---@field mode string the mode when the loop ran again
---@field blocking boolean whether Neovim was waiting for input
---@field rss_mb integer Neovim's resident memory
---@field file string the buffer's file name

---@type lsg.Stall[]
M.stalls = {}
M.warned = false

local timer ---@type uv.uv_timer_t?
local last ---@type integer? milliseconds, from vim.uv.now()
local watched_buf ---@type integer?

function M.log_path()
  return vim.fs.joinpath(vim.fn.stdpath("log"), "lsg-stalls.log")
end

---@param stall lsg.Stall
---@return string
function M.format(stall)
  return ("%s\t%d ms\tmode %s%s\t%d MB\t%s"):format(
    stall.at,
    stall.ms,
    stall.mode,
    stall.blocking and " (blocked)" or "",
    stall.rss_mb,
    stall.file
  )
end

---@param stall lsg.Stall
local function write(stall)
  local path = M.log_path()
  vim.fn.mkdir(vim.fs.dirname(path), "p")
  local file = io.open(path, "a")
  if file then
    file:write(M.format(stall) .. "\n")
    file:close()
  end
end

-- Compare the time since the last tick with the interval, and record a stall when the gap is the
-- threshold or more. `now` is in milliseconds; tests pass their own.
---@param now? integer
---@return lsg.Stall?
function M.check(now)
  now = now or vim.uv.now()
  local before = last
  last = now
  if not before then
    return nil
  end
  local ms = now - before - M.interval
  if ms < M.threshold then
    return nil
  end
  local mode = vim.api.nvim_get_mode()
  local buf = watched_buf and vim.api.nvim_buf_is_valid(watched_buf) and watched_buf or vim.api.nvim_get_current_buf()
  ---@type lsg.Stall
  local stall = {
    at = os.date("%Y-%m-%d %H:%M:%S") --[[@as string]],
    ms = ms,
    mode = mode.mode,
    blocking = mode.blocking,
    rss_mb = math.floor(vim.uv.resident_set_memory() / (1024 * 1024) + 0.5),
    file = vim.api.nvim_buf_get_name(buf),
  }
  table.insert(M.stalls, stall)
  write(stall)
  if ms >= M.warn_after and not M.warned then
    M.warned = true
    vim.notify(
      ("Neovim stopped for %.1f s while you typed (mode %s, %d MB). :checkhealth lsg lists each stall."):format(
        ms / 1000,
        stall.mode,
        stall.rss_mb
      ),
      vim.log.levels.WARN,
      { title = "lsg" }
    )
  end
  return stall
end

-- Start ticking for a buffer in insert mode. `vim.uv.now()` is the loop's cached time, so update
-- it first: after a stall it still holds the time from before the stall.
---@param buf integer
function M.start(buf)
  watched_buf = buf
  vim.uv.update_time()
  last = vim.uv.now()
  if timer then
    return
  end
  timer = vim.uv.new_timer()
  if not timer then
    return
  end
  timer:start(
    M.interval,
    M.interval,
    vim.schedule_wrap(function()
      vim.uv.update_time()
      M.check()
    end)
  )
end

-- Check one last time, so a stall that ends as insert mode ends still counts, and stop ticking.
function M.stop()
  if timer then
    vim.uv.update_time()
    M.check()
    timer:stop()
    timer:close()
    timer = nil
  end
  last = nil
  watched_buf = nil
end

function M.running()
  return timer ~= nil
end

-- Whether a watch that insert mode started keeps running in `mode`: insert mode, a command run
-- from it with `<C-o>` (`niI`, then `c` for a `:` command), and a Press ENTER or more prompt (`r`),
-- which can hold Neovim while a person types. Only insert mode starts the watch.
---@param mode string
---@return boolean
function M.typing(mode)
  local first = mode:sub(1, 1)
  return first == "i" or first == "r" or first == "c" or mode:sub(1, 2) == "ni"
end

-- Watch insert mode in buffers with a `logseq_gardener` client. `ModeChanged` sees `<C-o>`,
-- which `InsertEnter` and `InsertLeave` miss.
---@param group integer
---@param has_client fun(buf: integer): boolean
function M.setup(group, has_client)
  vim.api.nvim_create_autocmd("ModeChanged", {
    group = group,
    callback = function(args)
      local mode = vim.v.event.new_mode
      if not M.typing(mode) then
        M.stop()
      elseif mode:sub(1, 1) == "i" and not M.running() and has_client(args.buf) then
        M.start(args.buf)
      end
    end,
  })
end

-- `:checkhealth lsg`: the session's stalls, newest first.
function M.check_health()
  local health = vim.health
  if not require("lsg").config.stall_log then
    health.info("The stall log is off (stall_log = false)")
    return
  end
  if #M.stalls == 0 then
    health.info("Neovim's main loop has not stopped for a second or more while you typed in a Logseq page")
    return
  end
  local lines = {}
  for i = #M.stalls, math.max(1, #M.stalls - 9), -1 do
    table.insert(lines, M.format(M.stalls[i]))
  end
  health.warn(
    ("Neovim's main loop stopped for a second or more while you typed in a Logseq page (stalls this session: %d)"):format(
      #M.stalls
    ),
    vim.list_extend(lines, {
      "Every stall is in " .. M.log_path(),
      "A mode of r or memory in the hundreds of MB points to a held Press ENTER prompt; a mode of i with normal memory points to slow work on the main loop",
    })
  )
end

return M
