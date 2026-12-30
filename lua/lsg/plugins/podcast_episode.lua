-- `podcast-episode`'s Neovim part: `<localleader>e` and `:Lsg episode` play an episode page's
-- recording from the line under the cursor. The server command `lsg.podcastEpisode` answers the
-- recording and the time, so Neovim never reads a timestamp.
--
-- The recording plays in mpv (https://mpv.io/), with no window, controlled through mpv's JSON IPC
-- socket (https://mpv.io/manual/stable/#json-ipc). LazyVim ships no audio player, and Neovim's own
-- `vim.ui.open` can't start a recording at a time. Each Neovim keeps one player, with a socket
-- named after Neovim's process id, so two Neovims never seek or close each other's player. A
-- press while that player runs the same recording seeks it; a press for another recording closes
-- it and starts a new one. Without mpv, a recording URL opens in the browser at `#t=<seconds>`.
local M = {}

-- Arguments added to every mpv command line, such as `--ao=null` in the tests.
---@type string[]
M.extra_args = {}

-- The running player: its process, its recording, and what the last notification named.
---@type { process: vim.SystemObj, recording: string, label: string, stopping: boolean? }?
M.player = nil

local KEY = "<localleader>e"

-- The socket of this Neovim's player. A socket's path must stay under about 100 characters, so a
-- long run folder, such as one under a long `TMPDIR`, is replaced by `/tmp`.
---@return string
function M.socket()
  local name = ("lsg-mpv-%d.sock"):format(vim.fn.getpid())
  local path = vim.fs.joinpath(vim.fn.stdpath("run"), name)
  if #path > 100 and vim.fn.has("win32") == 0 then
    path = "/tmp/" .. name
  end
  return path
end

-- `1097` as `18:17`, and `3623` as `1:00:23`.
---@param seconds number
---@return string
function M.clock(seconds)
  seconds = math.floor(seconds)
  local hours, minutes, rest = math.floor(seconds / 3600), math.floor(seconds % 3600 / 60), seconds % 60
  if hours > 0 then
    return ("%d:%02d:%02d"):format(hours, minutes, rest)
  end
  return ("%d:%02d"):format(minutes, rest)
end

-- Commands wait here for the ones before them, so the player gets them in the order they were
-- sent. mpv answers each socket connection on its own, so two commands sent at once could arrive
-- in either order, such as a pause pressed just after `<localleader>e` being undone by the press's
-- own resume.
-- Each command belongs to the player that ran when it was sent, and fails when that player has
-- closed, so it never reaches a player started after it.
---@type { command: any[], player: table?, done: fun(answer: table?, err: string?) }[]
local queue = {}
local busy = false

-- How long a command waits for mpv's answer, including the tries to connect, before it fails.
local ANSWER_MS = 7000

local pump

-- Sends one command to the player's socket, and passes mpv's answer, or nil and an error, to
-- `done`. The socket appears a moment after mpv starts, so a failed connection is tried again
-- for up to two seconds.
---@param command any[]
---@param player table? the player the command is for
---@param done fun(answer: table?, err: string?)
local function deliver(command, player, done)
  local id = math.random(1, 2 ^ 30)
  local tries = 0
  local finished = false
  local timer = vim.uv.new_timer()
  local pipe
  local function finish(answer, err)
    if finished then
      return
    end
    finished = true
    timer:stop()
    timer:close()
    if pipe and not pipe:is_closing() then
      pipe:close()
    end
    vim.schedule(function()
      done(answer, err)
    end)
  end
  timer:start(ANSWER_MS, 0, function()
    finish(nil, "mpv did not answer")
  end)
  local function attempt()
    if finished then
      return
    end
    pipe = vim.uv.new_pipe(false)
    pipe:connect(M.socket(), function(err)
      if finished then
        return
      end
      if err then
        if not pipe:is_closing() then
          pipe:close()
        end
        tries = tries + 1
        if tries < 20 and player and M.player == player then
          vim.defer_fn(attempt, 100)
        else
          finish(nil, err)
        end
        return
      end
      local buffered = ""
      pipe:read_start(function(read_err, chunk)
        if read_err or not chunk then
          finish(nil, read_err or "mpv closed the socket")
          return
        end
        buffered = buffered .. chunk
        for line in buffered:gmatch("([^\n]*)\n") do
          local ok, answer = pcall(vim.json.decode, line)
          if ok and type(answer) == "table" and answer.request_id == id then
            pipe:read_stop()
            finish(answer)
            return
          end
        end
        buffered = buffered:match("[^\n]*$")
      end)
      pipe:write(vim.json.encode({ command = command, request_id = id }) .. "\n")
    end)
  end
  attempt()
end

pump = function()
  if busy or #queue == 0 then
    return
  end
  busy = true
  local item = table.remove(queue, 1)
  if item.player ~= M.player then
    busy = false
    vim.schedule(pump)
    vim.schedule(function()
      item.done(nil, "the player closed")
    end)
    return
  end
  deliver(item.command, item.player, function(answer, err)
    busy = false
    pump()
    item.done(answer, err)
  end)
end

-- Sends one command to the player after every command sent before it has its answer, and passes
-- mpv's answer, or nil and an error, to `done`.
---@param command any[]
---@param done? fun(answer: table?, err: string?)
function M.send(command, done)
  queue[#queue + 1] = { command = command, player = M.player, done = done or function() end }
  pump()
end

-- A title cut at a space to at most 48 characters, ending in `…`, as the site's entry cuts a
-- chapter for its player trail, so a notification stays on one line.
---@param text string
---@return string
function M.short(text)
  if vim.fn.strchars(text) <= 48 then
    return text
  end
  local cut = vim.fn.strcharpart(text, 0, 47)
  return (cut:match("^(.*%S)%s") or cut) .. "…"
end

-- What the notification says: `Infini Pad bass and 8bitfi · Enter 8bitfi · 18:17`.
---@param answer { episode: string?, title: string?, seconds: number }
---@return string
local function label(answer)
  local parts = {}
  for _, part in ipairs({ answer.episode, answer.title }) do
    if type(part) == "string" and part ~= "" then
      parts[#parts + 1] = M.short(part)
    end
  end
  parts[#parts + 1] = M.clock(answer.seconds)
  return table.concat(parts, " · ")
end

-- Closes the player, if one runs.
---@return boolean closed whether a player was running
function M.close()
  local player = M.player
  if not player then
    return false
  end
  M.player = nil
  player.stopping = true
  player.process:kill(15)
  return true
end

-- Starts mpv on the answer's recording at its time.
---@param answer { recording: string, seconds: number, episode: string?, title: string? }
local function start(answer)
  M.close()
  local socket = M.socket()
  vim.fn.mkdir(vim.fs.dirname(socket), "p")
  -- Only this Neovim's player answers this socket, and none runs now.
  os.remove(socket)
  local text = label(answer)
  local args = {
    "mpv",
    "--no-video",
    "--no-terminal",
    "--start=" .. tostring(answer.seconds),
    "--force-media-title=" .. text,
    "--input-ipc-server=" .. socket,
  }
  vim.list_extend(args, M.extra_args)
  args[#args + 1] = "--"
  args[#args + 1] = answer.recording
  local player = { recording = answer.recording, label = text }
  local ok, process = pcall(vim.system, args, { stdout = false, stderr = false }, function(result)
    vim.schedule(function()
      if M.player == player then
        M.player = nil
      end
      if not player.stopping and result.code ~= 0 then
        vim.notify(("mpv could not load the recording %s"):format(answer.recording), vim.log.levels.WARN)
      end
    end)
  end)
  if not ok then
    vim.notify(("mpv could not start: %s"):format(process), vim.log.levels.WARN)
    return
  end
  player.process = process
  M.player = player
  vim.notify("Playing " .. text)
end

-- Plays an answer of `lsg.podcastEpisode`.
---@param answer { recording: string, seconds: number, episode: string?, title: string? }
function M.open(answer)
  if vim.fn.executable("mpv") == 0 then
    if answer.recording:match("^[Hh][Tt][Tt][Pp][Ss]?://") then
      vim.ui.open(("%s#t=%d"):format(answer.recording, answer.seconds))
      vim.notify(
        ("Opened %s in the browser. Install mpv to keep the player under Neovim's control."):format(label(answer))
      )
    else
      vim.notify(
        ("podcast-episode needs mpv to play %s from a time. Install mpv from https://mpv.io."):format(answer.recording),
        vim.log.levels.WARN
      )
    end
    return
  end
  local player = M.player
  if player and player.recording == answer.recording then
    local text = label(answer)
    M.send({ "seek", answer.seconds, "absolute" }, function(_, err)
      -- The player may have closed while mpv answered, such as after `:Lsg episode stop`.
      if M.player ~= player then
        return
      end
      if err then
        start(answer)
        return
      end
      player.label = text
      vim.notify("Playing " .. text)
    end)
    -- Sent with the seek, so a pause sent while the seek waits for its answer comes after it.
    M.send({ "set_property", "pause", false })
    return
  end
  start(answer)
end

-- Asks the server for the recording and time at the cursor, and plays them.
---@param bufnr? integer
function M.play(bufnr)
  bufnr = bufnr or vim.api.nvim_get_current_buf()
  local client = require("lsg.server").client(bufnr)
  if not client then
    vim.notify("lsg lsp is not attached to this buffer. Open a page of a Logseq graph.", vim.log.levels.WARN)
    return
  end
  local position = vim.lsp.util.make_position_params(0, client.offset_encoding).position
  client:request("workspace/executeCommand", {
    command = "lsg.podcastEpisode",
    arguments = { vim.uri_from_bufnr(bufnr), position },
  }, function(err, answer)
    if err then
      vim.notify(err.message, vim.log.levels.WARN)
    elseif type(answer) == "table" and type(answer.recording) == "string" then
      M.open(answer)
    end
  end, bufnr)
end

local NOTHING = "No episode is playing."

-- Pauses the player, or resumes it when paused.
function M.pause()
  local player = M.player
  if not player then
    vim.notify(NOTHING)
    return
  end
  M.send({ "cycle", "pause" }, function(_, err)
    if err then
      vim.notify(("mpv did not answer: %s"):format(err), vim.log.levels.WARN)
      return
    end
    M.send({ "get_property", "pause" }, function(answer)
      local paused = answer and answer.data == true
      vim.notify((paused and "Paused " or "Playing ") .. player.label)
    end)
  end)
end

-- Closes the player.
function M.stop()
  local player = M.player
  if not M.close() then
    vim.notify(NOTHING)
    return
  end
  vim.notify("Stopped " .. player.label)
end

vim.api.nvim_create_autocmd("VimLeavePre", {
  group = vim.api.nvim_create_augroup("lsg_podcast_episode", { clear = true }),
  callback = function()
    if M.close() then
      os.remove(M.socket())
    end
  end,
})

---@param buf integer
function M.attach(buf)
  require("lsg.keymap").set("n", KEY, function()
    M.play(buf)
  end, { buffer = buf, desc = "Play episode from here", silent = true })
end

---@param buf integer
function M.detach(buf)
  pcall(vim.keymap.del, "n", KEY, { buffer = buf })
end

return M
