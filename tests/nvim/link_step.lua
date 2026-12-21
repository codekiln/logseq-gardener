-- `]r` and `[r`, which step to the next and previous Logseq link and select it, on
-- pages/Recipes.md of a copy of the LSP fixture garden. Run by `mise run lsp:nvim-check`.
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

local function links()
  local answer = client:request_sync("workspace/executeCommand", {
    command = "lsg.links",
    arguments = { vim.uri_from_bufnr(buf) },
  }, 1000, buf)
  return answer and type(answer.result) == "table" and answer.result or nil
end

-- Replace the page with `lines` and wait until the server lists `count` links in it.
local function page(lines, count)
  vim.api.nvim_buf_set_lines(buf, 0, -1, false, lines)
  -- `links` waits inside `vim.wait`, which can keep the outer wait from timing out, so the loop
  -- keeps its own deadline.
  local deadline = vim.uv.now() + 20000
  local found
  vim.wait(20000, function()
    found = links()
    return (found and #found == count) or vim.uv.now() > deadline
  end, 100)
  if not found or #found ~= count then
    fail(("the server lists %s links, expected %d"):format(vim.inspect(links()), count))
  end
end

local messages = {}
vim.notify = function(message)
  messages[#messages + 1] = message
end

local function press(keys)
  vim.api.nvim_feedkeys(vim.keycode(keys), "mtx", false)
end

-- The selected text, or nil outside visual mode.
local function selection()
  if vim.api.nvim_get_mode().mode ~= "v" then
    return nil
  end
  return table.concat(vim.fn.getregion(vim.fn.getpos("v"), vim.fn.getpos("."), { type = "v" }), "\n")
end

local function start_on(needle)
  press("<Esc>")
  for lnum, line in ipairs(vim.api.nvim_buf_get_lines(buf, 0, -1, false)) do
    local col = line:find(needle, 1, true)
    if col then
      vim.api.nvim_win_set_cursor(0, { lnum, col - 1 })
      return
    end
  end
  fail("the page has no " .. needle)
end

-- Press each key in turn and check the selection after each one.
local function expect(keys, selections)
  for i, key in ipairs(keys) do
    press(key)
    local got = selection()
    if got ~= selections[i] then
      fail(("after %s, the selection is %s, expected %s"):format(table.concat(keys, " ", 1, i), vim.inspect(got), selections[i]))
    end
  end
end

local id = "((66f1a2b0-0000-4000-8000-000000000002))"
page({
  "- Eat [[Apple]] with #sweet and " .. id,
  "- See [the pear page]([[Fruit/Pear]]) and {{embed [[Fruit]]}}",
  "- [[Fruit [[Apple]]]] then [[Malus]]",
  "- Café [[Crème brûlée]] [[Ünïcode]]",
  "- ```",
  "  [[Not a link]]",
  "  ```",
  "- Use `#nope` and [[Last]]",
}, 10)
local tick = vim.api.nvim_buf_get_changedtick(buf)

start_on("Eat")
expect({ "]r", "]r", "]r", "[r" }, { "[[Apple]]", "#sweet", id, "#sweet" })
say("]r, ]r, ]r, [r select [[Apple]], #sweet, the block reference, then #sweet")

start_on("Eat")
expect({ "2]r" }, { "#sweet" })
say("2]r steps two links")

start_on("See")
expect({ "]r", "]r" }, { "[[Fruit/Pear]]", "[[Fruit]]" })
say("]r visits a labelled link and an embed at the reference inside them")

start_on("[[Fruit [[")
press("0")
expect({ "]r", "]r" }, { "[[Fruit [[Apple]]]]", "[[Malus]]" })
say("]r visits a nested link once, at the outer link")

vim.wo.conceallevel = 2
start_on("Café")
expect({ "]r", "]r" }, { "[[Crème brûlée]]", "[[Ünïcode]]" })
say("]r selects links with multibyte names when they are concealed")

start_on("```")
expect({ "]r" }, { "[[Last]]" })
say("]r skips a link in a code block and a tag in inline code")

vim.o.wrapscan = true
messages = {}
expect({ "]r" }, { "[[Apple]]" })
if messages[#messages] ~= "Wrapped to the first Logseq link" then
  fail("]r past the last link said " .. vim.inspect(messages))
end
messages = {}
expect({ "[r" }, { "[[Last]]" })
if messages[#messages] ~= "Wrapped to the last Logseq link" then
  fail("[r before the first link said " .. vim.inspect(messages))
end
say("with 'wrapscan', ]r and [r wrap around and say so")

vim.o.wrapscan = false
messages = {}
expect({ "]r" }, { "[[Last]]" })
if messages[#messages] ~= "No next Logseq link" then
  fail("]r past the last link with 'nowrapscan' said " .. vim.inspect(messages))
end
say("with 'nowrapscan', ]r at the last link keeps the selection and says there is no next link")
vim.o.wrapscan = true

if vim.api.nvim_buf_get_changedtick(buf) ~= tick then
  fail("stepping between links changed the buffer")
end
if vim.api.nvim_get_current_buf() ~= buf then
  fail("stepping between links opened another buffer")
end
say("stepping between links leaves the buffer unchanged")

page({ "- Nothing to see here" }, 0)
press("<Esc>")
vim.api.nvim_win_set_cursor(0, { 1, 3 })
messages = {}
press("]r")
if vim.api.nvim_get_mode().mode ~= "n" or vim.api.nvim_win_get_cursor(0)[2] ~= 3 then
  fail("]r in a page with no link moved the cursor or changed the mode")
end
if messages[#messages] ~= "This buffer has no Logseq link" then
  fail("]r in a page with no link said " .. vim.inspect(messages))
end
say("]r in a page with no link stays put and says so")
vim.cmd("qall!")
