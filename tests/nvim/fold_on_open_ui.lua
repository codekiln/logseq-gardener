-- A page opens in LazyVim with its `collapsed:: true` block folded, in a Neovim that draws a screen.
-- Run by `mise run nvim:lazyvim-check` as `nvim --clean -l fold_on_open_ui.lua` in a copy of the
-- LSP fixture garden, with XDG_* set to the check's LazyVim profile.
--
-- The page opens in a second Neovim that runs in a pseudo-terminal, as a person's Neovim runs in
-- their terminal, and this script asks it for its folds over its socket. The other LazyVim checks
-- run inside a headless Neovim and call `foldclosed()` while the page loads. That call makes
-- Neovim build its folds early, so a plugin that closes folds before Neovim has built them, as
-- before PR #1365, still passes there. Here only the screen's own redraw builds the folds until
-- the server has answered, as it does for a person.
local page = { "- Fruit", "  collapsed:: true", "\t- Apple", "\t- Pear", "- Open", "\t- Quince" }
vim.fn.writefile(page, "pages/Folded.md")

-- Count the server's folding answers, so the script can wait for the first one without asking
-- for folds.
local count_answers = [[lua vim.api.nvim_create_autocmd("LspRequest", { callback = function(event)
  local request = event.data.request
  if request.method == "textDocument/foldingRange" and request.type == "complete" then
    vim.g.lsg_check_fold_answers = (vim.g.lsg_check_fold_answers or 0) + 1
  end
end })]]
local socket = vim.fn.tempname() .. ".sock"
-- The end of what the second Neovim drew, and its exit code once it quits, for the error message.
local screen, exit_code = "", nil
local job = vim.fn.jobstart({ "nvim", "-n", "--cmd", count_answers, "--listen", socket, "pages/Folded.md" }, {
  pty = true,
  width = 100,
  height = 30,
  on_stdout = function(_, data)
    screen = (screen .. table.concat(data, "\n")):sub(-4000)
  end,
  on_exit = function(_, code)
    exit_code = code
  end,
})

-- The screen's text without terminal control sequences and runs of blanks.
local function screen_text()
  return (
    screen
      :gsub("\27%][^\7\27]*\7", "")
      :gsub("\27[P_^][^\27]*\27\\", "")
      :gsub("\27%[[%d;?<=>$]*[%a~]", "")
      :gsub("\27.", "")
      :gsub("%c", " ")
      :gsub("%s%s+", "  ")
  )
end
local channel
local function fail(message)
  -- When Neovim quit by itself, say how, and show what it drew last. Its socket can close a moment
  -- before Neovim reports its exit code.
  vim.wait(3000, function()
    return exit_code ~= nil
  end, 20)
  if exit_code then
    message = ("%s\nNeovim in the pseudo-terminal quit with code %d. The end of its screen:\n%s"):format(
      message,
      exit_code,
      screen_text()
    )
  end
  io.stderr:write("error: " .. message .. "\n")
  os.exit(1)
end
local function stop(message)
  if message then
    fail(message)
  end
  if channel then
    pcall(vim.rpcrequest, channel, "nvim_command", "qa!")
  end
  if job > 0 and vim.fn.jobwait({ job }, 5000)[1] == -1 then
    vim.fn.jobstop(job)
  end
end
if job <= 0 then
  fail("could not start Neovim in a pseudo-terminal")
end

-- Wait for `done`, and stop early when the second Neovim has quit.
local function wait(ms, done, interval)
  return vim.wait(ms, function()
    return exit_code ~= nil or done()
  end, interval) and exit_code == nil
end
local function eval(code)
  local ok, result = pcall(vim.rpcrequest, channel, "nvim_exec_lua", code, {})
  if not ok then
    stop("asking Neovim in the pseudo-terminal failed: " .. tostring(result))
  end
  return result
end

if not wait(20000, function()
  local ok, id = pcall(vim.fn.sockconnect, "pipe", socket, { rpc = true })
  channel = ok and id > 0 and id or nil
  return channel ~= nil
end, 50) then
  stop("Neovim in the pseudo-terminal never listened on " .. socket)
end
if not wait(30000, function()
  return eval("return vim.g.lsg_check_fold_answers or 0") > 0
end, 50) then
  stop("lsg lsp never answered a folding request for pages/Folded.md")
end
-- The plugin closes the block a moment after the answer, so give it a few seconds.
if not wait(5000, function()
  return eval("return vim.fn.foldclosed(3)") == 1
end, 250) then
  stop(
    ("- Fruit, which has a collapsed:: true line, is open when the page opens on a screen: foldclosed(3) is %d, foldexpr is %s"):format(
      eval("return vim.fn.foldclosed(3)"),
      eval("return vim.wo.foldexpr")
    )
  )
end
if eval("return vim.fn.foldclosed(6)") ~= -1 then
  stop("- Open, which has no collapsed:: line, is folded when the page opens on a screen")
end
io.stdout:write("pages/Folded.md opens on a screen with - Fruit, which has a collapsed:: true line, folded\n")
stop()
