-- The podcast-episode plugin's Neovim part, with the plugin's defaults, on a copy of the LSP
-- fixture garden whose `logseq/config.edn` turns on `:podcast-episode`: `<localleader>e` on a
-- chapter plays the recording in mpv from its time, a second press seeks the same mpv, `:Lsg
-- episode pause` pauses and resumes it, `:Lsg episode stop` closes it, a press in another episode
-- closes the first mpv and starts one for the other recording, and without mpv a recording URL
-- opens in the browser at its time, a file on disk plays nothing, and `:checkhealth lsg` warns.
-- mpv plays a silent recording with no audio output. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local episode = require("lsg.plugins.podcast_episode")
-- No audio output, and none of the person's mpv settings. The null output needs a common rate.
episode.extra_args = { "--no-config", "--ao=null", "--audio-samplerate=44100" }

local shown = {}
local notify = vim.notify
vim.notify = function(message, level, opts)
  shown[#shown + 1] = message
  return notify(message, level, opts)
end

-- Whether a notification since `from` holds `text`.
local function wait_shown(text, from, what)
  if not vim.wait(10000, function()
    for index = from, #shown do
      if shown[index]:find(text, 1, true) then
        return true
      end
    end
    return false
  end, 50) then
    fail(("%s: no notification holds %q; shown: %s"):format(what, text, vim.inspect(vim.list_slice(shown, from))))
  end
end

-- A silent WAV recording of `seconds` at 1000 samples a second.
local function silent(path, seconds)
  local rate = 1000
  local count = rate * seconds
  local function u32(v)
    return string.char(v % 256, math.floor(v / 256) % 256, math.floor(v / 65536) % 256, math.floor(v / 16777216) % 256)
  end
  local function u16(v)
    return string.char(v % 256, math.floor(v / 256) % 256)
  end
  vim.fn.mkdir(vim.fn.fnamemodify(path, ":h"), "p")
  local file = assert(io.open(path, "wb"))
  file:write("RIFF", u32(36 + count), "WAVEfmt ", u32(16), u16(1), u16(1), u32(rate), u32(rate), u16(1), u16(8))
  file:write("data", u32(count), string.rep("\128", count))
  file:close()
end

-- Write `text` to `path` and open it, waiting until `lsg lsp` attaches and the part's key exists.
local function edit(path, text)
  vim.fn.mkdir(vim.fn.fnamemodify(path, ":h"), "p")
  vim.fn.writefile(vim.split(text, "\n"), path)
  vim.cmd("edit " .. vim.fn.fnameescape(path))
  if not vim.wait(20000, function()
    return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
  end, 50) then
    fail("no logseq_gardener client attached to " .. path)
  end
end

local function wait_key()
  if not vim.wait(20000, function()
    return vim.fn.maparg("\\e", "n", false, true).desc == "Logseq Play episode from here"
  end, 50) then
    fail("the buffer has no \\e named Logseq Play episode from here: " .. vim.inspect(vim.fn.maparg("\\e", "n", false, true)))
  end
end

-- Put the cursor on the first line holding `needle` and press `\e`.
local function press(needle)
  local line = 0
  for index, text in ipairs(vim.api.nvim_buf_get_lines(0, 0, -1, false)) do
    if text:find(needle, 1, true) then
      line = index
      break
    end
  end
  if line == 0 then
    fail("no line holds " .. needle)
  end
  vim.api.nvim_win_set_cursor(0, { line, 0 })
  vim.api.nvim_feedkeys("\\e", "x", false)
end

-- An mpv property of the running player.
local function property(name)
  local value, done
  episode.send({ "get_property", name }, function(answer)
    value = answer and answer.data
    done = true
  end)
  vim.wait(5000, function()
    return done
  end, 20)
  return value
end

-- Wait until the player plays `file` near `seconds`.
local function wait_playing(file, seconds, what)
  local position
  if not vim.wait(15000, function()
    if not episode.player or not vim.endswith(episode.player.recording, file) then
      return false
    end
    position = property("time-pos")
    return type(position) == "number" and math.abs(position - seconds) < 5
  end, 100) then
    fail(("%s: the player plays %s at %s, not %s near %d"):format(
      what,
      episode.player and episode.player.recording or "nothing",
      tostring(position),
      file,
      seconds
    ))
  end
end

local function alive(pid)
  return vim.uv.kill(pid, 0) == 0
end

local function wait_gone(pid, what)
  if not vim.wait(10000, function()
    return not alive(pid)
  end, 50) then
    fail(what .. ": mpv " .. pid .. " still runs")
  end
end

local page = table.concat({
  "logseq-entity:: [[Logseq/Entity/Podcast/Episode]]",
  "",
  "- # Infini Pad bass and 8bitfi",
  "\t- ![Episode recording](../assets/silent.wav)",
  "\t- ## Chapters",
  "\t\t- #### 05:12 Infini Pad as bass",
  "\t\t\t- 05:15 - the bass comes in",
  "\t\t- ### 18:17 Enter Microfreak/Preset/260 8bitfi",
}, "\n")

silent("assets/silent.wav", 1300)
vim.fn.writefile(vim.fn.readfile("assets/silent.wav", "b"), "assets/other.wav", "b")

edit("pages/Episode.md", page)
wait_key()
say("an episode page of a garden that turns on :podcast-episode has \\e named Logseq Play episode from here")
local from

-- CI installs mpv. A computer without it runs only the steps without mpv.
if vim.fn.executable("mpv") == 0 and (os.getenv("CI") or "") == "" then
  say("mpv is not installed, so the steps that play in mpv are skipped; CI runs them")
else
  from = #shown + 1
  press("### 18:17")
  wait_playing("silent.wav", 1097, "\\e on the 18:17 chapter")
  wait_shown("Enter Microfreak/Preset/260 8bitfi · 18:17", from, "\\e on the 18:17 chapter")
  local pid = episode.player.process.pid
  say("\\e on ### 18:17 plays the recording in mpv from 18:17 and names the chapter")

  press("05:15 - the bass")
  wait_playing("silent.wav", 315, "\\e on the 05:15 bullet")
  if episode.player.process.pid ~= pid then
    fail("a second press started another mpv instead of seeking the first")
  end
  say("a second press seeks the same mpv to 5:15")

  vim.cmd("Lsg episode pause")
  if not vim.wait(5000, function()
    return property("pause") == true
  end, 100) then
    fail(":Lsg episode pause left the player playing")
  end
  vim.cmd("Lsg episode pause")
  if not vim.wait(5000, function()
    return property("pause") == false
  end, 100) then
    fail("a second :Lsg episode pause left the player paused")
  end
  vim.cmd("Lsg episode stop")
  wait_gone(pid, ":Lsg episode stop")
  from = #shown + 1
  vim.cmd("Lsg episode stop")
  wait_shown("No episode is playing.", from, ":Lsg episode stop with no player")
  say(":Lsg episode pause pauses and resumes, and :Lsg episode stop closes mpv")

  press("### 18:17")
  wait_playing("silent.wav", 1097, "\\e before opening another episode")
  pid = episode.player.process.pid
  edit("pages/Other.md", page:gsub("silent%.wav", "other.wav"))
  wait_key()
  press("05:15 - the bass")
  wait_playing("other.wav", 315, "\\e in another episode")
  wait_gone(pid, "\\e in another episode")
  say("\\e in another episode closes the first mpv and plays the other recording")
  local other = episode.player.process.pid
  vim.cmd("Lsg episode stop")
  wait_gone(other, ":Lsg episode stop after another episode")
end

-- Without mpv on PATH.
local path = vim.env.PATH
vim.env.PATH = ""
local opened = {}
vim.ui.open = function(target)
  opened[#opened + 1] = target
end
vim.fn.writefile({
  "[mounts.garden]",
  'path = "assets/.remote/garden"',
  'public = "https://example.com/garden"',
}, "asset-mounts.toml")
edit("pages/Remote.md", page:gsub("%.%./assets/silent%.wav", "../assets/.remote/garden/Full.mp3"))
wait_key()
press("### 18:17")
if not vim.wait(10000, function()
  return #opened > 0
end, 50) then
  fail("without mpv, \\e opened no URL")
end
if opened[1] ~= "https://example.com/garden/Full.mp3#t=1097" then
  fail("without mpv, \\e opened " .. opened[1])
end
say("without mpv, \\e opens the mount's public URL at #t=1097")

vim.cmd("buffer pages/Episode.md")
from = #shown + 1
press("### 18:17")
wait_shown("needs mpv", from, "without mpv on a file on disk")
if #opened ~= 1 or episode.player then
  fail("without mpv, \\e on a file on disk opened or played something")
end
say("without mpv, \\e on a file on disk says mpv is needed and plays nothing")

vim.cmd("checkhealth lsg")
vim.wait(10000, function()
  return vim.bo.filetype == "checkhealth"
end, 50)
local report = table.concat(vim.api.nvim_buf_get_lines(0, 0, -1, false), "\n")
if not report:find("podcast-episode needs mpv to play from a time", 1, true) then
  fail(":checkhealth lsg does not warn that podcast-episode needs mpv:\n" .. report)
end
vim.cmd("tabclose")
vim.env.PATH = path
say(":checkhealth lsg warns that podcast-episode needs mpv when mpv is missing")

vim.cmd("qall!")
