-- Journey: tag a block with a tag the garden already uses, then follow the tag.
--
-- For each sampled tag: open today's journal with :Lsg journal, type `- Note #` and the start
-- of the tag's name, four characters at a time and never past a space, since Logseq's `#`
-- menu closes at a space, until the menu shows the page. Accept it, which writes `#name`, or
-- `#[[name]]` for a name that cannot stand bare, and go to the tag's definition. Reads the
-- tags from $LSG_JOURNEY_TAGS and writes one result per step to $LSG_JOURNEY_RESULTS.

local samples = vim.json.decode(table.concat(vim.fn.readfile(vim.env.LSG_JOURNEY_TAGS), "\n"), { luanil = { object = true, array = true } })
local results = {}
local garden = vim.uv.fs_realpath(vim.fn.getcwd())

local function record(sample, step, passed, detail)
  table.insert(results, { name = sample.name, kind = sample.kind, step = step, passed = passed, detail = detail })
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

local function key(text)
  return vim.trim(text):lower()
end

local PREFIX = "- Note #"

for _, sample in ipairs(samples) do
  vim.cmd("silent! Lsg journal")
  local today = os.date("%Y_%m_%d")
  local opened = vim.wait(10000, function()
    return vim.api.nvim_buf_get_name(0):find("/journals/" .. today, 1, true) ~= nil
  end, 50)
  if record(sample, "open today's journal", opened, vim.api.nvim_buf_get_name(0)) then
    local journal = vim.api.nvim_get_current_buf()
    local line = vim.api.nvim_buf_line_count(journal)
    vim.api.nvim_buf_set_lines(journal, line, line, false, { "" })
    local function ask(typed)
      vim.api.nvim_buf_set_lines(journal, line, line + 1, false, { typed })
      local response = client:request_sync("textDocument/completion", {
        textDocument = vim.lsp.util.make_text_document_params(journal),
        position = { line = line, character = #typed },
        context = { triggerKind = 1 },
      }, 20000, journal)
      local items = response and response.result and (response.result.items or response.result) or {}
      table.sort(items, function(a, b)
        return (a.sortText or a.label) < (b.sortText or b.label)
      end)
      for index = 1, math.min(10, #items) do
        if key(items[index].label) == key(sample.name) then
          return items[index]
        end
      end
    end
    -- The part of the name a person can type after `#`: up to its first space.
    local typable = sample.name:match("^(%S*)")
    -- Count and cut in characters, so a cut never falls inside a character of a name outside ASCII.
    local length = vim.fn.strchars(typable)
    local count = math.min(length, 4)
    local typed = PREFIX .. vim.fn.strcharpart(typable, 0, count)
    local item = ask(typed)
    while not item and count < length do
      count = math.min(count + 4, length)
      typed = PREFIX .. vim.fn.strcharpart(typable, 0, count)
      item = ask(typed)
    end
    if record(sample, "the menu after # shows the page before a space or the end of its name", item ~= nil, "typed " .. typed) then
      if item.textEdit then
        vim.lsp.util.apply_text_edits({ item.textEdit }, journal, client.offset_encoding)
      else
        vim.api.nvim_buf_set_lines(journal, line, line + 1, false, { PREFIX .. (item.insertText or item.label) })
      end
      local written = vim.api.nvim_buf_get_lines(journal, line, line + 1, false)[1]
      local bracketed = key(written) == key(PREFIX .. "[[" .. sample.name .. "]]")
      local bare = key(written) == key(PREFIX .. sample.name) and not sample.name:find("%s")
      if record(sample, "accepting it writes the tag", bracketed or bare, written) then
        vim.api.nvim_win_set_cursor(0, { line + 1, #PREFIX + 1 })
        local places
        vim.lsp.buf.definition({
          on_list = function(list)
            places = list.items
          end,
        })
        vim.wait(10000, function()
          return places ~= nil
        end, 50)
        -- A page without a file leads to the file Logseq would create, which does not exist
        -- yet, so the folder is resolved and the file name kept.
        local target = places and places[1] and places[1].filename or nil
        if target then
          local folder = vim.uv.fs_realpath(vim.fs.dirname(target))
          target = folder and folder .. "/" .. vim.fs.basename(target) or nil
        end
        local inside = target ~= nil and target:sub(1, #garden + 1) == garden .. "/"
        local file_ok = not sample.has_file or (target ~= nil and target:find("/pages/", 1, true) ~= nil)
        record(sample, "go to definition opens the tag's page", inside and file_ok, target or "no definition")
      end
    end
  end
end

finish()
