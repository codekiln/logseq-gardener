-- Drive the prototype from a headless Neovim: open a page, start the proxy as its language
-- server, type into the page, then wait for an edit from the browser.
--
--   LSG_LIVE_DIR=<folder for the address, the log and the stop file>
--   LSG_LIVE_PAGE=<page to open>  LSG_LIVE_PROXY=<proxy binary>  LSG_LIVE_LSG=<lsg binary>
--   nvim --headless --clean -i NONE -n -c "luafile experiments/live-web-view/edit.lua"
--
-- Writes one JSON object per line to $LSG_LIVE_DIR/nvim.jsonl: each keystroke with the
-- buffer's version, and each change to the buffer that this script did not make.
local dir = assert(os.getenv("LSG_LIVE_DIR"))
local page = assert(os.getenv("LSG_LIVE_PAGE"))
local edits = tonumber(os.getenv("LSG_LIVE_EDITS") or "30")
local interval = tonumber(os.getenv("LSG_LIVE_INTERVAL") or "250")
local out = assert(io.open(dir .. "/nvim.jsonl", "a"))

local function now()
  local s, us = vim.uv.gettimeofday()
  return s * 1000 + us / 1000
end
local function log(t)
  out:write(vim.json.encode(t) .. "\n")
  out:flush()
end

vim.cmd.edit(vim.fn.fnameescape(page))
local buf = vim.api.nvim_get_current_buf()
local typing = false
vim.api.nvim_buf_attach(buf, false, {
  on_lines = function(_, _, tick, first, last_old, last_new)
    if not typing then
      local line = vim.api.nvim_buf_get_lines(buf, first, first + 1, false)[1]
      log({ event = "outside_change", ms = now(), version = tick, line = first, text = line })
    end
  end,
})
vim.lsp.start({
  name = "lsg-live",
  cmd = { os.getenv("LSG_LIVE_PROXY"), "lsp" },
  cmd_env = { LSG_LIVE_LSG = os.getenv("LSG_LIVE_LSG"), LSG_LIVE_LOG = dir .. "/proxy.jsonl",
    LSG_LIVE_ADDR_FILE = dir .. "/address", LSG_LIVE_PORT = os.getenv("LSG_LIVE_PORT") },
  root_dir = vim.fs.root(page, "logseq"),
})

-- Type at the end of the page's first block line, one letter per keystroke, once the browser
-- has connected (the go file appears), then wait for the stop file.
local function exists(name)
  return vim.uv.fs_stat(dir .. "/" .. name) ~= nil
end
local target
for i, line in ipairs(vim.api.nvim_buf_get_lines(buf, 0, -1, false)) do
  if line:match("^%- ") then
    target = i - 1
    break
  end
end
local typed = 0
local timer = vim.uv.new_timer()
timer:start(500, interval, vim.schedule_wrap(function()
  if exists("stop") then
    timer:stop()
    out:close()
    vim.cmd("qa!")
    return
  end
  if not exists("go") or typed >= edits then
    return
  end
  typed = typed + 1
  local line = vim.api.nvim_buf_get_lines(buf, target, target + 1, false)[1]
  typing = true
  local before = now()
  if typed % 2 == 1 then
    vim.api.nvim_buf_set_text(buf, target, #line, target, #line, { "x" })
  else
    vim.api.nvim_buf_set_text(buf, target, #line - 1, target, #line, { "" })
  end
  typing = false
  log({ event = "typed", ms = before, version = vim.b[buf].changedtick })
end))
