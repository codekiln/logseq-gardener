-- `\rt` and `\re` on pages/Recipes.md of a copy of the LSP fixture garden: they replace the block
-- reference under the cursor with the block's text or with an embed of the block, as Logseq's
-- `mod+shift+r` and its menu on a reference do. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local buf = vim.api.nvim_get_current_buf()
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) > 0
end, 50) then
  fail("no logseq_gardener client attached")
end
local client = vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf })[1]

local APPLE = "66f1a2b0-0000-4000-8000-000000000001"
local reference = "((" .. APPLE .. "))"
-- A new last block that references the apple block of pages/Fruit___Apple.md.
local last = vim.api.nvim_buf_line_count(buf)
vim.api.nvim_buf_set_lines(buf, last, last, false, { "- Compare " .. reference .. " here" })
local row = last + 1

local function line()
  return vim.api.nvim_buf_get_lines(buf, row - 1, row, false)[1]
end

-- Wait until the server sees the new block: its reference gets a code action.
if not vim.wait(20000, function()
  local params = vim.lsp.util.make_range_params(0, client.offset_encoding)
  local position = { line = row - 1, character = 12 }
  params.range = { start = position, ["end"] = position }
  params.context = { diagnostics = {}, only = { "refactor.inline" } }
  local answer = client:request_sync("textDocument/codeAction", params, 1000, buf)
  return answer and type(answer.result) == "table" and #answer.result > 0
end, 100) then
  fail("the server offered no code action on the new block reference")
end

local function press(keys, want)
  vim.api.nvim_win_set_cursor(0, { row, 12 })
  vim.api.nvim_feedkeys(vim.keycode(keys), "mtx", false)
  if not vim.wait(5000, function()
    return line() == want
  end, 20) then
    fail(("%s left %q, expected %q"):format(keys, line(), want))
  end
end

press("\\rt", "- Compare An apple is red or green. here")
vim.cmd("silent undo")
press("\\re", "- Compare {{embed " .. reference .. "}} here")
vim.cmd("silent undo")
say("\\rt puts the block's text in place of a block reference, and \\re an embed of the block")

-- On plain text, the key changes nothing and says so.
local messages = {}
local notify = vim.notify
vim.notify = function(message)
  messages[#messages + 1] = message
end
vim.api.nvim_win_set_cursor(0, { row, 3 })
vim.api.nvim_feedkeys(vim.keycode("\\rt"), "mtx", false)
vim.wait(5000, function()
  return #messages > 0
end, 20)
vim.notify = notify
if messages[1] ~= "No block reference under the cursor" or line() ~= "- Compare " .. reference .. " here" then
  fail(("\\rt on plain text said %s and left %q"):format(vim.inspect(messages), line()))
end
say("\\rt on plain text changes nothing and says there is no block reference under the cursor")

if not vim.deep_equal(vim.fn.getcompletion("Lsg replace ", "cmdline"), { "text", "embed" }) then
  fail(":Lsg replace completes to " .. vim.inspect(vim.fn.getcompletion("Lsg replace ", "cmdline")))
end
say(":Lsg replace completes to text and embed")
vim.cmd("qall!")
