-- Journey: link a page I already link to, then follow the link.
--
-- For each sampled name: open today's journal with :Lsg journal, type `- [[` and the start of
-- the name, find the page among the first completion items, accept it as a completion plugin
-- does, check the written link, then go to definition and check where it leads. Reads the
-- names from $LSG_JOURNEY_SAMPLES and writes one result per step to $LSG_JOURNEY_RESULTS.

local samples = vim.json.decode(table.concat(vim.fn.readfile(vim.env.LSG_JOURNEY_SAMPLES), "\n"), { luanil = { object = true, array = true } })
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
-- Wait until the server has read the garden.
client:request_sync("lsg/status", vim.NIL, 120000, 0)

local function key(text)
  return vim.trim(text):lower()
end

for _, sample in ipairs(samples) do
  vim.cmd("silent! Lsg journal")
  local journal = vim.api.nvim_get_current_buf()
  -- Today's journal, in the file name format Logseq uses unless a garden changes it.
  local today = os.date("%Y_%m_%d")
  local opened = vim.wait(10000, function()
    return vim.api.nvim_buf_get_name(0):find("/journals/" .. today, 1, true) ~= nil
  end, 50)
  if record(sample, "open today's journal", opened, vim.api.nvim_buf_get_name(0)) then
    journal = vim.api.nvim_get_current_buf()
    local line = vim.api.nvim_buf_line_count(journal)
    -- Type the start of the name, then keep typing until the menu shows the page, as a
    -- person does, up to the whole name.
    local function ask(typed)
      vim.api.nvim_buf_set_lines(journal, line, line + 1, false, { typed })
      local params = {
        textDocument = vim.lsp.util.make_text_document_params(journal),
        position = { line = line, character = #typed },
        context = { triggerKind = 1 },
      }
      local response = client:request_sync("textDocument/completion", params, 20000, journal)
      local items = response and response.result and (response.result.items or response.result) or {}
      table.sort(items, function(a, b)
        return (a.sortText or a.label) < (b.sortText or b.label)
      end)
      for index = 1, math.min(10, #items) do
        if key(items[index].label) == key(sample.name) then
          return items[index], items
        end
      end
      return nil, items
    end
    vim.api.nvim_buf_set_lines(journal, line, line, false, { "" })
    local typed = "- [[" .. sample.typed
    local item, items = ask(typed)
    local first = {}
    for index = 1, math.min(5, #items) do
      table.insert(first, items[index].label)
    end
    record(sample, "the menu shows the page after its first characters", item ~= nil,
      "typed " .. typed .. "; first items: " .. table.concat(first, ", "))
    -- Count and cut in characters, so a cut never falls inside a character of a name outside ASCII.
    local length = vim.fn.strchars(sample.name)
    local count = vim.fn.strchars(sample.typed)
    while not item and count < length do
      count = math.min(count + 4, length)
      typed = "- [[" .. vim.fn.strcharpart(sample.name, 0, count)
      item, items = ask(typed)
    end
    if record(sample, "the menu shows the page before the name is typed in full", item ~= nil, "typed " .. typed) then
      if item.textEdit then
        vim.lsp.util.apply_text_edits({ item.textEdit }, journal, client.offset_encoding)
      else
        vim.api.nvim_buf_set_lines(journal, line, line + 1, false, { "- [[" .. (item.insertText or item.label) })
      end
      local written = vim.api.nvim_buf_get_lines(journal, line, line + 1, false)[1]
      local linked = key(written) == key("- [[" .. sample.name .. "]]")
      if record(sample, "accepting it writes the link", linked, written) then
        vim.api.nvim_win_set_cursor(0, { line + 1, 5 })
        -- Neovim asks which place to open when the server answers with several, and a headless
        -- Neovim cannot answer, so the journey takes the list and opens the first place.
        local places
        vim.lsp.buf.definition({
          on_list = function(list)
            places = list.items
          end,
        })
        vim.wait(10000, function()
          return places ~= nil
        end, 50)
        if places and places[1] then
          vim.cmd("silent! edit " .. vim.fn.fnameescape(places[1].filename))
        end
        local moved = vim.api.nvim_get_current_buf() ~= journal
        local target = vim.api.nvim_buf_get_name(0)
        local inside = target:sub(1, #garden + 1) == garden .. "/"
          and (target:find("/pages/", 1, true) or target:find("/journals/", 1, true)) ~= nil
        local exists = vim.uv.fs_stat(target) ~= nil
        local good = moved and inside and (exists or not sample.has_file)
        local count = places and #places or 0
        record(sample, "go to definition opens the page", good,
          target .. (exists and "" or " (no file yet)") .. (count > 1 and (" (first of " .. count .. " places)") or ""))
        if moved then
          vim.cmd("silent! buffer " .. journal)
        end
      end
    end
    vim.api.nvim_buf_set_lines(journal, line, -1, false, {})
    vim.bo[journal].modified = false
  end
end
finish()
