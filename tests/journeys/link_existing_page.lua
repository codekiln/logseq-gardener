-- Journey: "link a page I already link to" (Issue #1004 proposal C, the workflow Issue
-- #1003 broke). For each link-only name the orchestrator sampled from the garden's journals,
-- this checks, through the real Neovim LSP keys, that:
--   1. `[[` completion offers the page,
--   2. its item says `linked, no file yet`,
--   3. accepting the item writes `[[name]]` into the buffer,
--   4. go to definition opens a buffer at the file Logseq would create, not yet on disk.
-- Each step's result is one JSON line in LSG_JOURNEY_RESULT; scripts/lsp/journeys.py tallies them.

local JOURNEY = "link a page I already link to"
local plan = vim.json.decode(table.concat(vim.fn.readfile(vim.env.LSG_JOURNEY_PLAN), "\n"))
-- The garden the orchestrator copied us into; realpath so it matches the buffer names Neovim opens.
local garden = vim.uv.fs_realpath(vim.fn.getcwd())
local results = {}

local function record(name, step, ok, detail)
  results[#results + 1] = { journey = JOURNEY, name = name, step = step, ok = ok, detail = detail or "" }
end

local function finish()
  local handle = assert(io.open(vim.env.LSG_JOURNEY_RESULT, "w"))
  for _, row in ipairs(results) do
    handle:write(vim.json.encode(row) .. "\n")
  end
  handle:close()
  vim.cmd("qall!")
end

-- The server attaches to the page the orchestrator opened.
local attached = vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50)
if not attached then
  record("", "client attached", false, "no logseq_gardener client attached to " .. vim.api.nvim_buf_get_name(0))
  finish()
  return
end
local client = vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 })[1]
local start_buf = vim.api.nvim_get_current_buf()

local function current_file()
  local name = vim.api.nvim_buf_get_name(0)
  return vim.uv.fs_realpath(name) or name
end

local function try(entry)
  local name, typed, file = entry.name, entry.typed, entry.file
  -- Type `[[` and the start of the name on a fresh line, as a person does mid-journal.
  vim.api.nvim_set_current_buf(start_buf)
  local last = vim.api.nvim_buf_line_count(start_buf)
  local line = "- [[" .. typed
  vim.api.nvim_buf_set_lines(start_buf, last, last, false, { line })
  local params = {
    textDocument = vim.lsp.util.make_text_document_params(start_buf),
    position = { line = last, character = #line },
  }
  local answer = client:request_sync("textDocument/completion", params, 20000, start_buf)
  local items = (answer and answer.result and (answer.result.items or answer.result)) or {}
  local item
  for _, candidate in ipairs(items) do
    if candidate.label == name then
      item = candidate
    end
  end
  record(name, "completion offers the page", item ~= nil,
    item and "" or ("[[" .. typed .. " offered " .. #items .. " items, none labelled " .. name))
  if not item then
    vim.api.nvim_buf_set_lines(start_buf, last, last + 1, false, {})
    vim.bo[start_buf].modified = false
    return
  end
  record(name, "the item says linked, no file yet", item.detail == "linked, no file yet",
    "the item's detail is " .. vim.inspect(item.detail))
  -- Accept the item, as a completion plugin does: apply its text edit.
  vim.lsp.util.apply_text_edits({ item.textEdit }, start_buf, client.offset_encoding)
  local written = vim.api.nvim_buf_get_lines(start_buf, last, last + 1, false)[1]
  record(name, "accepting writes the link", written == "- [[" .. name .. "]]",
    "the line reads " .. tostring(written))
  -- Go to definition on the link. It opens the file Logseq would create, not yet on disk.
  vim.api.nvim_win_set_cursor(0, { last + 1, 5 })
  vim.wait(200)
  vim.lsp.buf.definition()
  local target = garden .. "/" .. file
  local opened = vim.wait(20000, function()
    return current_file() == target
  end, 50)
  local no_file = vim.uv.fs_stat(target) == nil
  record(name, "definition opens the page's file", opened and no_file,
    opened and (no_file and ("definition opened " .. file) or (file .. " already exists on disk"))
      or ("definition opened " .. current_file() .. ", expected " .. target))
  -- Back to the start page and drop the scratch line for the next name.
  vim.api.nvim_set_current_buf(start_buf)
  vim.api.nvim_buf_set_lines(start_buf, last, last + 1, false, {})
  vim.bo[start_buf].modified = false
end

for _, entry in ipairs(plan.link_only) do
  local ok, err = pcall(try, entry)
  if not ok then
    record(entry.name, "the journey runs without error", false, tostring(err))
  end
end
finish()
