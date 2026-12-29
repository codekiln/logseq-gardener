-- Pasting a video or tweet URL writes the embed Logseq 0.10.15 writes, `{{video url}}` or
-- `{{twitter url}}`. Run by `mise run lsp:nvim-check`, on a scratch page of a copy of the LSP
-- fixture garden.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

vim.cmd.edit("pages/Embed scratch.md")
local buf = vim.api.nvim_get_current_buf()
if not vim.wait(20000, function()
  return vim.fn.maparg("p", "n", false, true).buffer == 1
end, 50) then
  fail("p is not mapped in normal mode in a Logseq graph buffer")
end

local function run(line, col, keys)
  vim.api.nvim_buf_set_lines(buf, 0, -1, false, { line })
  vim.api.nvim_win_set_cursor(0, { 1, col })
  -- Setting 'undolevels' closes the undo step, as a key typed by hand would.
  vim.o.undolevels = vim.o.undolevels
  vim.api.nvim_feedkeys(vim.keycode(keys), "mtx", false)
end

local function expect(want, what)
  local got = vim.api.nvim_buf_get_lines(buf, 0, -1, false)
  if not vim.deep_equal(got, want) then
    fail(what .. " left " .. vim.inspect(got) .. ", expected " .. vim.inspect(want))
  end
  say(what .. " wrote " .. table.concat(want, "\n"))
end

local video = "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
local tweet = "https://x.com/logseq/status/1"

-- The embed for each kind of URL that Logseq wraps, and none for the rest.
local embed = require("lsg.paste_macro")
for url, want in pairs({
  [video] = "{{video " .. video .. "}}",
  ["https://youtu.be/dQw4w9WgXcQ?t=42"] = "{{video https://youtu.be/dQw4w9WgXcQ?t=42}}",
  ["https://www.loom.com/share/abc123"] = "{{video https://www.loom.com/share/abc123}}",
  ["https://vimeo.com/123456"] = "{{video https://vimeo.com/123456}}",
  ["https://www.bilibili.com/video/BV1xx411c7mD"] = "{{video https://www.bilibili.com/video/BV1xx411c7mD}}",
  [tweet] = "{{twitter " .. tweet .. "}}",
  ["https://twitter.com/logseq/status/1"] = "{{twitter https://twitter.com/logseq/status/1}}",
  ["youtube.com/watch?v=dQw4w9WgXcQ"] = false,
  ["https://example.com/watch?v=1"] = false,
  ["https://youtube.com"] = false,
  ["http://x.com/logseq"] = false,
  [video .. "\n"] = false,
}) do
  if (embed.macro(url) or false) ~= want then
    fail(vim.inspect(url) .. " gave the embed " .. vim.inspect(embed.macro(url)) .. ", expected " .. vim.inspect(want))
  end
end
say("each video and tweet URL gave its embed, and other text none")

vim.fn.setreg("a", video, "v")
run("- Watch ", 7, '"ap')
expect({ "- Watch {{video " .. video .. "}}" }, '"ap of a YouTube URL')
if vim.api.nvim_win_get_cursor(0)[2] ~= #vim.api.nvim_get_current_line() - 1 then
  fail('"ap of a YouTube URL left the cursor at ' .. vim.inspect(vim.api.nvim_win_get_cursor(0)))
end
if vim.fn.getreg("a") ~= video then
  fail('"ap changed register a to ' .. vim.inspect(vim.fn.getreg("a")))
end

vim.api.nvim_feedkeys("u", "x", false)
expect({ "- Watch " }, "u after the put")

vim.fn.setreg("b", tweet, "v")
run("- See it", 6, '"bP')
expect({ "- See {{twitter " .. tweet .. "}}it" }, '"bP of an X URL')

-- `.` repeats the put, with the embed.
run("- a", 2, '"bp.')
local twitter = "{{twitter " .. tweet .. "}}"
expect({ "- a" .. twitter .. twitter }, '. after "bp')

-- A count puts the embed that many times.
run("- a", 2, '2"bp')
expect({ "- a" .. twitter .. twitter }, '2"bp')

-- On the lone `-` that Escape leaves after `o`, the embed goes after a space.
run("-", 0, '"ap')
expect({ "- {{video " .. video .. "}}" }, '"ap on a lone -')

-- A URL Logseq doesn't wrap, and a URL in a register of whole lines, put as Neovim puts them.
vim.fn.setreg("c", "https://example.com", "v")
run("- a", 2, '"cp')
expect({ "- ahttps://example.com" }, '"cp of another URL')
vim.fn.setreg("d", video .. "\n", "V")
run("- a", 2, '"dp')
expect({ "- a", video }, '"dp of a linewise register')

-- The terminal's paste, which reaches Neovim through `vim.paste`, writes the embed in Insert mode
-- and in Normal mode.
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) > 0
end, 50) then
  fail("no logseq_gardener client attached to the scratch page")
end
run("- Watch ", 0, 'A<Cmd>lua vim.paste({ "https://youtu.be/dQw4w9WgXcQ" }, -1)<CR><Esc>')
expect({ "- Watch {{video https://youtu.be/dQw4w9WgXcQ}}" }, "the terminal's paste of a video URL in Insert mode")
run("- See ", 5, "")
vim.paste({ tweet }, -1)
expect({ "- See " .. twitter }, "the terminal's paste of an X URL in Normal mode")
-- Other text, and a URL over a selected URL, paste as they are.
run("- a ", 3, "")
vim.paste({ "https://example.com" }, -1)
expect({ "- a https://example.com" }, "the terminal's paste of another URL")
run("- https://a.example", 2, "v$")
vim.paste({ video }, -1)
expect({ "- " .. video }, "the terminal's paste of a video URL over a selected URL")

-- `.` after `P` on a lone `-` puts before the cursor on the next line, and `u` takes back one put
-- at a time.
vim.api.nvim_buf_set_lines(buf, 0, -1, false, { "-", "- é" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
vim.o.undolevels = vim.o.undolevels
vim.api.nvim_feedkeys(vim.keycode('"bP'), "mtx", false)
vim.o.undolevels = vim.o.undolevels
vim.api.nvim_win_set_cursor(0, { 2, 2 })
vim.api.nvim_feedkeys(".", "x", false)
expect({ "- " .. twitter, "- " .. twitter .. "é" }, '. after "bP on a lone -')
vim.api.nvim_feedkeys("u", "x", false)
expect({ "- " .. twitter, "- é" }, "u after .")

-- `p` on a character of more than one byte puts after the whole character, and `'[` and `']` mark
-- the text put.
run("- é", 2, '"bp')
expect({ "- é" .. twitter }, '"bp on é')
local first, last = vim.api.nvim_buf_get_mark(0, "["), vim.api.nvim_buf_get_mark(0, "]")
if first[2] ~= #"- é" or last[2] ~= #("- é" .. twitter) - 1 then
  fail("'[ and '] after the put are " .. vim.inspect({ first, last }))
end

-- A URL with a no-break space at its end, as a web page may give, gets no embed, as in Logseq.
if embed.macro(video .. "\u{a0}") then
  fail("a video URL that ends in a no-break space gave an embed")
end

-- The terminal's paste into the command line stays as it is. Neovim's paste types a line into the
-- command line with `nvim_feedkeys`, so the check stands in for the command line with
-- `getcmdtype` and reads what the paste would type.
local getcmdtype, feedkeys = vim.fn.getcmdtype, vim.api.nvim_feedkeys
local typed
vim.fn.getcmdtype = function()
  return ":"
end
vim.api.nvim_feedkeys = function(keys)
  typed = keys
end
local ok, err = pcall(vim.paste, { video }, -1)
vim.fn.getcmdtype, vim.api.nvim_feedkeys = getcmdtype, feedkeys
if not ok or typed ~= video then
  fail("the terminal's paste into the command line typed " .. vim.inspect(typed) .. " " .. tostring(err))
end
say("the terminal's paste into the command line stayed as it is")

vim.cmd("qall!")
