-- Searches the text of every block in the graph, as Logseq's search box (`mod+k`) does. Each
-- result shows the block's text, with the typed words highlighted, and then a breadcrumb of its
-- page and the blocks above it. Logseq puts the breadcrumb on a line above the text; a picker row
-- has one line, so the text comes first, where a long page title cannot push it out of sight. Enter opens the page at the block. With snacks.nvim the search runs as
-- you type; without it, `vim.ui.input` asks for the words and `vim.ui.select` lists the blocks.
local server = require("lsg.server")

local M = {}

local COMMAND = "lsg.searchBlocks"

-- How long the picker waits after a keystroke before it asks the server, in milliseconds. snacks.nvim
-- runs the search on almost every keystroke, and `lsg lsp` answers one request at a time, so a
-- search for text already typed past would delay the one the reader wants.
M.wait = 80

-- The block's text on one line, its lines joined by spaces.
---@param text string
---@return string
local function one_line(text)
  return (text:gsub("%s*\n%s*", " "))
end

-- The separator between the parts of a breadcrumb.
M.separator = " › "

-- The most characters a parent block takes in a breadcrumb, as Logseq shortens each one.
M.parent_width = 32

-- `text` cut to `width` characters, ending in an ellipsis when cut.
---@param text string
---@param width integer
---@return string
local function shorten(text, width)
  if vim.fn.strchars(text) <= width then
    return text
  end
  return vim.fn.strcharpart(text, 0, width - 1) .. "…"
end

-- The breadcrumb of a block the server found: its page, then the first line of each block above
-- it, each shortened.
---@param block {page: string, parents: string[]}
---@return string
function M.breadcrumb(block)
  local parts = { block.page }
  for _, parent in ipairs(block.parents or {}) do
    parts[#parts + 1] = shorten(parent, M.parent_width)
  end
  return table.concat(parts, M.separator)
end

-- A block as one line of a list: its text, then its breadcrumb in parentheses.
---@param block table
---@return string
function M.entry(block)
  return ("%s  (%s)"):format(one_line(block.text), M.breadcrumb(block))
end

-- The typed words, lower case, longest first so a longer word wins where two overlap.
---@param query string
---@return string[]
local function words(query)
  local found = {}
  for word in query:lower():gmatch("[^%s%p]+") do
    found[#found + 1] = word
  end
  table.sort(found, function(a, b)
    return #a > #b
  end)
  return found
end

-- `text` cut into parts, each typed word in `hl` and the rest in `base`, as snacks.nvim's
-- format functions return them.
---@param text string
---@param query string
---@param base string
---@param hl string
---@return {[1]: string, [2]: string}[]
function M.highlighted(text, query, base, hl)
  local lower = text:lower()
  local marked = {}
  for _, word in ipairs(words(query)) do
    local from = 1
    while true do
      local s, e = lower:find(word, from, true)
      if not s then
        break
      end
      for i = s, e do
        marked[i] = true
      end
      from = e + 1
    end
  end
  local parts = {}
  local start = 1
  for i = 2, #text + 1 do
    if i > #text or marked[i] ~= marked[start] then
      parts[#parts + 1] = { text:sub(start, i - 1), marked[start] and hl or base }
      start = i
    end
  end
  return parts
end

-- Asks the buffer's client for the blocks whose text holds every word of `query`, and calls
-- `done` with them, or with nil on an error.
---@param client vim.lsp.Client
---@param bufnr integer
---@param query string
---@param done fun(blocks?: table[])
local function request(client, bufnr, query, done)
  client:request("workspace/executeCommand", {
    command = COMMAND,
    arguments = { { query = query, textDocument = { uri = vim.uri_from_bufnr(bufnr) } } },
  }, function(err, blocks)
    if err then
      vim.notify(err.message, vim.log.levels.WARN)
      done(nil)
      return
    end
    done(type(blocks) == "table" and blocks or {})
  end, bufnr)
end

-- A snacks.nvim picker item for a block the server found.
---@param block table
---@return table
function M.item(block)
  return {
    file = vim.uri_to_fname(block.uri),
    pos = { block.range.start.line + 1, block.range.start.character },
    text = M.entry(block),
    block = block,
  }
end

-- A row of the picker: the block's text with the typed words highlighted, then its breadcrumb,
-- dimmed.
---@param item table
---@param picker table
function M.format(item, picker)
  local query = picker.input and picker.input.filter.search or ""
  local row = M.highlighted(one_line(item.block.text), query, "SnacksPickerFile", "SnacksPickerMatch")
  vim.list_extend(row, { { "  " }, { "(" .. M.breadcrumb(item.block) .. ")", "SnacksPickerComment" } })
  return row
end

---@param client vim.lsp.Client
---@param bufnr integer
---@param query string
local function pick_with_snacks(client, bufnr, query)
  require("snacks").picker.pick({
    source = "lsg_blocks",
    title = "Search blocks",
    live = true,
    supports_live = true,
    search = query,
    format = M.format,
    preview = "file",
    finder = function(_, ctx)
      local typed = ctx.filter.search
      if typed:match("^%s*$") then
        return {}
      end
      ---@async
      return function(cb)
        local async = ctx.async
        async:sleep(M.wait)
        if async:aborted() then
          return
        end
        local found ---@type table[]?
        local answered = false
        vim.schedule(function()
          if async:aborted() then
            return
          end
          request(client, bufnr, typed, function(blocks)
            found, answered = blocks, true
            async:resume()
          end)
        end)
        while not answered do
          if async:aborted() then
            return
          end
          async:suspend()
        end
        for _, block in ipairs(found or {}) do
          cb(M.item(block))
        end
      end
    end,
  })
end

-- Opens the page of a block at the block's first line, with the folds around it open.
---@param block table
local function open(block)
  vim.cmd.edit(vim.fn.fnameescape(vim.uri_to_fname(block.uri)))
  vim.api.nvim_win_set_cursor(0, { block.range.start.line + 1, block.range.start.character })
  vim.cmd("normal! zvzz")
end

---@param client vim.lsp.Client
---@param bufnr integer
---@param query string
local function pick_with_select(client, bufnr, query)
  local function search(typed)
    if not typed or typed:match("^%s*$") then
      return
    end
    request(client, bufnr, typed, function(blocks)
      if not blocks then
        return
      end
      if #blocks == 0 then
        vim.notify(("No block holds %s"):format(typed), vim.log.levels.INFO)
        return
      end
      vim.ui.select(blocks, {
        prompt = "Search blocks",
        format_item = M.entry,
      }, function(block)
        if block then
          open(block)
        end
      end)
    end)
  end
  if query ~= "" then
    search(query)
  else
    vim.ui.input({ prompt = "Search blocks: " }, search)
  end
end

-- Searches the text of every block, starting with `query` when it is given.
---@param query? string
function M.search(query)
  local bufnr = vim.api.nvim_get_current_buf()
  local client = server.client(bufnr)
  if not client then
    vim.notify("lsg lsp is not attached to this buffer. Open a page of a Logseq graph.", vim.log.levels.WARN)
    return
  end
  if not server.offers(client, COMMAND) then
    vim.notify(("The running lsg lacks %s. Update lsg to use this command."):format(COMMAND), vim.log.levels.WARN)
    return
  end
  query = query or ""
  local ok, snacks = pcall(require, "snacks")
  if ok and type(snacks) == "table" and snacks.picker and snacks.picker.pick then
    pick_with_snacks(client, bufnr, query)
  else
    pick_with_select(client, bufnr, query)
  end
end

return M
