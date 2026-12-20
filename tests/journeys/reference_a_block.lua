-- Journey: reference a block with ((, then follow the reference.
--
-- For each sampled block: open today's journal with :Lsg journal, type `- See ((` and the
-- block's first three words, then one more word at a time, until the menu shows the block.
-- Accept it, which writes `((id))`: the block's own id, or a new one that the item writes under
-- the block: with `additionalTextEdits` in the buffer when the block is in the journal being typed
-- into, and with its lsg.writeBlockId command in the block's file otherwise. Hover on the reference, then
-- go to its definition. Reads the blocks from $LSG_JOURNEY_BLOCKS and writes one result per
-- step to $LSG_JOURNEY_RESULTS.

local samples = vim.json.decode(table.concat(vim.fn.readfile(vim.env.LSG_JOURNEY_BLOCKS), "\n"), { luanil = { object = true, array = true } })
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

-- Text as a person reads it, without the marks the sample's words leave out, and with a
-- space where one bracketed group meets the next, as the sample's words have.
local function plain(text)
  return (text:gsub("%]%[", "] ["):gsub("[%[%]#*_~^=`]", ""):gsub("%s+", " ")):lower()
end

-- Text with each run of spaces collapsed to one, as the sample's text is.
local function flat(text)
  return vim.trim((text:gsub("%s+", " ")))
end

-- The lines of a garden file, from its buffer when one is loaded, since edits are unsaved.
local function file_lines(path)
  local buf = vim.fn.bufnr(path)
  if buf ~= -1 and vim.api.nvim_buf_is_loaded(buf) then
    return vim.api.nvim_buf_get_lines(buf, 0, -1, false)
  end
  return vim.uv.fs_stat(path) and vim.fn.readfile(path) or {}
end

local PREFIX = "- See (("
local FIRST_WORDS = 3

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
    local source = garden .. "/" .. sample.path
    -- The item for the sampled block: one that writes its id, or, for a block without an id, the
    -- one that offers the block's text from the sampled page. A block of the journal being typed
    -- into writes its id with `additionalTextEdits`, and a block of another file with a command.
    local function matches(item)
      local text = item.textEdit and item.textEdit.newText or item.insertText or ""
      if sample.id then
        return text:lower():find(sample.id, 1, true) ~= nil
      end
      local argument = item.command and item.command.arguments and item.command.arguments[1]
      if type(argument) == "table" then
        return argument.path == sample.path and vim.trim(argument.firstLine or ""):find(sample.text, 1, true) ~= nil
      end
      -- No command: the block is in the open buffer, and the item writes the id line itself.
      return item.additionalTextEdits ~= nil and #item.additionalTextEdits > 0
        and vim.startswith(sample.text, vim.trim((item.label or ""):gsub("…$", "")))
        and vim.api.nvim_buf_get_name(journal):find(sample.path, 1, true) ~= nil
    end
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
        if matches(items[index]) then
          return items[index]
        end
      end
    end
    local count = math.min(FIRST_WORDS, #sample.words)
    local typed = PREFIX .. table.concat(sample.words, " ", 1, count)
    local item = ask(typed)
    record(sample, "the menu shows the block after its first three words", item ~= nil, "typed " .. typed)
    while not item and count < #sample.words do
      count = count + 1
      typed = PREFIX .. table.concat(sample.words, " ", 1, count)
      item = ask(typed)
    end
    if record(sample, "the menu shows the block before its text is typed in full", item ~= nil, "typed " .. typed) then
      -- A client applies the item's own edit and its additional edits, as blink.cmp does.
      vim.lsp.util.apply_text_edits({ item.textEdit }, journal, client.offset_encoding)
      for _, edit in ipairs(item.additionalTextEdits or {}) do
        -- An id line above the typed line moves the typed line down.
        if edit.range.start.line <= line then
          local _, added = edit.newText:gsub("\n", "")
          line = line + added
        end
      end
      if item.additionalTextEdits then
        vim.lsp.util.apply_text_edits(item.additionalTextEdits, journal, client.offset_encoding)
      end
      local written = vim.api.nvim_buf_get_lines(journal, line, line + 1, false)[1]
      local id = written:match("^%- See %(%(([%x%-]+)%)%)$")
      local right_id = id ~= nil and (not sample.id or id:lower() == sample.id)
      if record(sample, "accepting it writes the reference", right_id, written) then
        if not sample.id then
          if item.command then
            client:exec_cmd(item.command, { bufnr = journal })
          end
          local wrote = vim.wait(20000, function()
            -- An earlier sample may have written an id above the block, so the block is found
            -- by its text rather than by the line it had when it was sampled.
            local lines = file_lines(source)
            local start
            for number, text in ipairs(lines) do
              if flat(text:gsub("^%s*%- ?", "", 1)) == sample.text then
                start = number
                break
              end
            end
            if not start then
              return false
            end
            for number = start + 1, math.min(#lines, start + 30) do
              if lines[number]:match("^%s*id::%s*" .. vim.pesc(id) .. "%s*$") then
                return true
              end
              if lines[number]:match("^%s*%- ") then
                return false
              end
            end
            return false
          end, 50)
          record(sample, "the block's file gets its id", wrote, sample.path)
        end
        -- Neovim sends the change to the block's file after a short debounce, so the hover is
        -- asked again until the server has it, for up to ten seconds.
        local first = plain(table.concat(sample.words, " ", 1, math.min(FIRST_WORDS, #sample.words)))
        local markdown = ""
        local shown = vim.wait(10000, function()
          local hover = client:request_sync("textDocument/hover", {
            textDocument = vim.lsp.util.make_text_document_params(journal),
            position = { line = line, character = #PREFIX + 1 },
          }, 20000, journal)
          local contents = hover and hover.result and hover.result.contents
          markdown = type(contents) == "table" and (contents.value or "") or (contents or "")
          return plain(markdown):find(first, 1, true) ~= nil
        end, 200)
        record(sample, "hover on the reference shows the block's text", shown, vim.fn.strcharpart(markdown, 0, 200))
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
        local place = places and places[1]
        local target = place and vim.uv.fs_realpath(place.filename)
        local at = place and file_lines(place.filename)[place.lnum] or ""
        record(sample, "go to definition opens the block",
          target == vim.uv.fs_realpath(source) and flat(at):find(sample.text, 1, true) ~= nil,
          place and ("%s:%d %s"):format(place.filename, place.lnum, at) or "no definition")
        vim.cmd("silent! buffer " .. journal)
      end
    end
  end
end

finish()
