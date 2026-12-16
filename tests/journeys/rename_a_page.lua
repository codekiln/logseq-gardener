-- Journey: rename a page from a link in today's journal, and see its links follow.
--
-- For each sampled page: open today's journal with :Lsg journal, write a link to the page, go
-- to its definition to learn its file, rename it at the link with vim.lsp.buf.rename, as
-- `<leader>cr` does, and write every buffer with :wall. Then the old file must be gone, the
-- new link must lead to a file, no file may still link the old name, and the files must link
-- the new name at least as often as they linked the old one. Reads the pages from
-- $LSG_JOURNEY_RENAMES and writes one result per step to $LSG_JOURNEY_RESULTS.

local samples = vim.json.decode(table.concat(vim.fn.readfile(vim.env.LSG_JOURNEY_RENAMES), "\n"), { luanil = { object = true, array = true } })
local results = {}
local garden = vim.uv.fs_realpath(vim.fn.getcwd())

local function record(sample, step, passed, detail)
  table.insert(results, { name = sample.name, kind = "page with a file", step = step, passed = passed, detail = detail })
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

-- How many times the garden's pages and journals write `[[name]]` or `[[name/`, in any letter
-- case, counting open buffers by their text.
local function links(name)
  local wanted = { "[[" .. name:lower() .. "]]", "[[" .. name:lower() .. "/" }
  local count = 0
  for _, folder in ipairs({ "pages", "journals" }) do
    for file, type in vim.fs.dir(garden .. "/" .. folder, { depth = 10 }) do
      if type == "file" and file:match("%.md$") then
        local path = garden .. "/" .. folder .. "/" .. file
        local buffer = vim.fn.bufnr(path)
        local lines = buffer > 0 and vim.api.nvim_buf_get_lines(buffer, 0, -1, false) or vim.fn.readfile(path)
        local text = table.concat(lines, "\n"):lower()
        for _, needle in ipairs(wanted) do
          local at = 1
          while true do
            local found = text:find(needle, at, true)
            if not found then
              break
            end
            count = count + 1
            at = found + #needle
          end
        end
      end
    end
  end
  return count
end

-- The file go to definition opens from the link on `line`.
local function definition(line)
  vim.api.nvim_win_set_cursor(0, { line + 1, 5 })
  local places
  vim.lsp.buf.definition({
    on_list = function(list)
      places = list.items
    end,
  })
  vim.wait(10000, function()
    return places ~= nil
  end, 50)
  return places and places[1] and vim.uv.fs_realpath(places[1].filename) or nil
end

for _, sample in ipairs(samples) do
  vim.cmd("silent! Lsg journal")
  local today = os.date("%Y_%m_%d")
  local opened = vim.wait(10000, function()
    return vim.api.nvim_buf_get_name(0):find("/journals/" .. today, 1, true) ~= nil
  end, 50)
  if record(sample, "open today's journal", opened, vim.api.nvim_buf_get_name(0)) then
    local journal = vim.api.nvim_get_current_buf()
    local line = vim.api.nvim_buf_line_count(journal)
    vim.api.nvim_buf_set_lines(journal, line, line, false, { "- [[" .. sample.name .. "]]" })
    local before = links(sample.name)
    local old_file = definition(line)
    if record(sample, "the link leads to the page's file", old_file ~= nil, old_file or "no definition") then
      vim.api.nvim_win_set_cursor(0, { line + 1, 5 })
      vim.lsp.buf.rename(sample.new_name)
      local renamed = vim.wait(60000, function()
        return vim.uv.fs_stat(old_file) == nil
      end, 100)
      vim.cmd("silent! wall")
      record(sample, "renaming it at the link removes the old file", renamed, old_file)
      vim.cmd("silent! Lsg journal")
      local written = vim.api.nvim_buf_get_lines(0, line, line + 1, false)[1]
      if record(sample, "the journal's link holds the new name", written == "- [[" .. sample.new_name .. "]]", written) then
        local new_file = definition(line)
        record(sample, "the new link leads to a file", new_file ~= nil and new_file ~= old_file, new_file or "no definition")
      end
      local left = links(sample.name)
      record(sample, "no file links the old name", left == 0, ("%d links left"):format(left))
      local after = links(sample.new_name)
      record(sample, "the files link the new name as often", after >= before,
        ("%d links to the old name before, %d to the new name after"):format(before, after))
    end
  end
end

finish()
