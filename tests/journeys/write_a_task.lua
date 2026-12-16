-- Journey: write a task in today's journal, then finish it.
--
-- For each sampled task text: open today's journal with :Lsg journal, write the text and
-- `/todo`, pick `TODO` from the completion menu, then run :Lsg task twice, which writes
-- `DOING` and then `DONE`, with an open and then a closed clock line in the block's logbook
-- when the garden tracks time. Last, run :Lsg task on a block without a marker, which writes
-- the first marker of the garden's workflow. Reads the texts and the garden's settings from
-- $LSG_JOURNEY_TASKS and writes one result per step to $LSG_JOURNEY_RESULTS.

local tasks = vim.json.decode(table.concat(vim.fn.readfile(vim.env.LSG_JOURNEY_TASKS), "\n"), { luanil = { object = true, array = true } })
local results = {}

local function record(sample, step, passed, detail)
  table.insert(results, { name = sample, kind = "task", step = step, passed = passed, detail = detail })
  return passed
end

local function finish()
  vim.fn.writefile({ vim.json.encode(results) }, vim.env.LSG_JOURNEY_RESULTS)
  vim.cmd("qall!")
end

local attached = vim.wait(60000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener" }) > 0
end, 50)
if not attached then
  table.insert(results, { name = "", kind = "", step = "start the server", passed = false, detail = "no client" })
  finish()
end
local client = vim.lsp.get_clients({ name = "logseq_gardener" })[1]
client:request_sync("lsg/status", vim.NIL, 120000, 0)

-- The block's lines from `line` (0-based) to the next line that starts a block.
local function block_lines(buffer, line)
  local lines = vim.api.nvim_buf_get_lines(buffer, line, -1, false)
  local block = { lines[1] }
  for index = 2, #lines do
    if lines[index]:match("^%s*%- ") then
      break
    end
    table.insert(block, lines[index])
  end
  return block
end

-- Run :Lsg task on `line` and wait until the block's first line changes.
local function cycle(buffer, line)
  local before = vim.api.nvim_buf_get_lines(buffer, line, line + 1, false)[1]
  vim.api.nvim_win_set_cursor(0, { line + 1, 3 })
  vim.cmd("Lsg task")
  vim.wait(10000, function()
    return vim.api.nvim_buf_get_lines(buffer, line, line + 1, false)[1] ~= before
  end, 50)
  return block_lines(buffer, line)
end

local function clock(block)
  for _, text in ipairs(block) do
    local found = text:match("^%s*(CLOCK: .*)$")
    if found then
      return found
    end
  end
end

for _, text in ipairs(tasks.samples) do
  vim.cmd("silent! Lsg journal")
  local today = os.date("%Y_%m_%d")
  local opened = vim.wait(10000, function()
    return vim.api.nvim_buf_get_name(0):find("/journals/" .. today, 1, true) ~= nil
  end, 50)
  if record(text, "open today's journal", opened, vim.api.nvim_buf_get_name(0)) then
    local journal = vim.api.nvim_get_current_buf()
    local line = vim.api.nvim_buf_line_count(journal)
    local typed = "- " .. text .. " /todo"
    vim.api.nvim_buf_set_lines(journal, line, line, false, { typed })
    local response = client:request_sync("textDocument/completion", {
      textDocument = vim.lsp.util.make_text_document_params(journal),
      position = { line = line, character = #typed },
      context = { triggerKind = 1 },
    }, 20000, journal)
    local items = response and response.result and (response.result.items or response.result) or {}
    local item
    for _, candidate in ipairs(items) do
      if candidate.label == "TODO" then
        item = candidate
      end
    end
    if record(text, "the menu after /todo offers TODO", item ~= nil, typed) then
      local edits = { item.textEdit }
      for _, edit in ipairs(item.additionalTextEdits or {}) do
        table.insert(edits, edit)
      end
      vim.lsp.util.apply_text_edits(edits, journal, client.offset_encoding)
      local written = vim.api.nvim_buf_get_lines(journal, line, line + 1, false)[1]
      if record(text, "picking it writes TODO at the start of the block", vim.trim(written) == "- TODO " .. text, written) then
        local block = cycle(journal, line)
        local open = clock(block)
        local doing = vim.trim(block[1]) == "- DOING " .. text
          and (tasks.time_tracking and open ~= nil and not open:find("--", 1, true) or not tasks.time_tracking and open == nil)
        record(text, ":Lsg task writes DOING", doing, table.concat(block, " | "))
        block = cycle(journal, line)
        local closed = clock(block)
        local done = vim.trim(block[1]) == "- DONE " .. text
          and (tasks.time_tracking and closed ~= nil and closed:find("--", 1, true) ~= nil or not tasks.time_tracking and closed == nil)
        record(text, ":Lsg task writes DONE", done, table.concat(block, " | "))
      end
    end
    local plain = vim.api.nvim_buf_line_count(journal)
    vim.api.nvim_buf_set_lines(journal, plain, plain, false, { "- " .. text })
    local block = cycle(journal, plain)
    record(text, ":Lsg task on a block without a marker writes the workflow's first marker",
      vim.trim(block[1]) == "- " .. tasks.first_marker .. " " .. text, block[1])
  end
end

finish()
