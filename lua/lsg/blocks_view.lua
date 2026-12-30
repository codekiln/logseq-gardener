-- A buffer of blocks from several pages, each with its children, where you edit each block and
-- `:w` saves each one you changed to its own page. The view of a query's results
-- (`lsg.query_edit`) and the view of a page's linked references (`lsg.linked`) are built on it,
-- as Logseq 0.10.15 draws both with the block component of a page, so an edit there goes to the
-- block's own page.
--
-- Each block shows under a title line with its page and the blocks above it, then its lines and
-- its children's, as its page holds them, less the block's own indentation. The view is built on
-- `lsg.pages_view`, as the Journals view is: `:w` saves nothing when a title changed, a page
-- changed after the view showed it, or a page holds unsaved edits. `<CR>` opens the page at the
-- line under the cursor.
--
-- A kind of view is a `spec`: `head(view)` gives the lines above the blocks, `fetch(view, done,
-- quiet)` asks the server and calls `done` with `{ blocks = ... }` and any fields `head` reads, or
-- with nil, and `words` names the view's parts in its messages.
local pages_view = require("lsg.pages_view")

local M = {}

local ns = vim.api.nvim_create_namespace("lsg_blocks_view")

-- Each view by its buffer: its spec, the client it asks, the results it drew, and what its kind
-- keeps, such as a query's page and line.
---@type table<integer, table>
local views = {}

-- The leading white space every line of `lines` that has text starts with, taken from the first.
local function common_indent(lines)
  local indent = (lines[1] or ""):match("^%s*")
  for _, line in ipairs(lines) do
    if line:match("%S") and line:sub(1, #indent) ~= indent then
      return ""
    end
  end
  return indent
end

-- What the view draws for one block.
local function render(result, last)
  local indent = common_indent(result.lines)
  local body = {}
  for _, line in ipairs(result.lines) do
    -- A line with no text shows as the page holds it, so saving puts it back unchanged.
    table.insert(body, line:match("%S") and line:sub(#indent + 1) or line)
  end
  local title = table.concat(vim.list_extend({ result.page }, result.breadcrumb or {}), " › ")
  return {
    result = result,
    indent = indent,
    title = "## " .. title,
    body = body,
    -- The lines the page held when the view drew them, so `:w` can tell they are still there.
    shown = result.lines,
    tail = last and {} or { "" },
  }
end

local function draw(bufnr)
  local view = views[bufnr]
  view.head = view.spec.head(view)
  view.blocks = {}
  for index, result in ipairs(view.results) do
    table.insert(view.blocks, render(result, index == #view.results))
  end
  pages_view.keep_cursors(bufnr, function()
    pages_view.draw(bufnr, ns, view)
  end)
end

-- The view of `bufnr`, or nil when it is none.
function M.view(bufnr)
  return views[bufnr]
end

-- Show the server's answer in the view, unless it holds edits you have not saved.
function M.show(bufnr, answer)
  local view = views[bufnr]
  if not view or not vim.api.nvim_buf_is_valid(bufnr) or vim.bo[bufnr].modified then
    return
  end
  for key, value in pairs(answer) do
    if key ~= "blocks" then
      view[key] = value
    end
  end
  view.results = answer.blocks
  draw(bufnr)
end

-- Ask the server again and show its answer, unless the view holds edits you have not saved.
function M.refresh(bufnr)
  local view = views[bufnr]
  if not view or vim.bo[bufnr].modified or not vim.lsp.get_client_by_id(view.client_id) then
    return
  end
  view.spec.fetch(view, function(answer)
    if answer and views[bufnr] == view then
      M.show(bufnr, answer)
    end
  end, true)
end

-- Save each block whose lines changed to its page, all of one page's blocks in one save.
---@param bufnr integer
function M.write(bufnr)
  local view = views[bufnr]
  if not view then
    return
  end
  local words = view.spec.words
  local bodies, row = pages_view.read(bufnr, ns, view)
  if not bodies then
    vim.notify(
      ("Line %d is %s, a %s's title or the line between two %s, and it changed. Move your text into a %s's lines, or undo the change, and save again. Nothing was saved."):format(
        row,
        words.head,
        words.part,
        words.parts,
        words.part
      ),
      vim.log.levels.WARN
    )
    return
  end
  local writes, by_path = {}, {}
  for index, block in ipairs(view.blocks) do
    if not vim.deep_equal(bodies[index], block.body) then
      local body = {}
      for _, line in ipairs(bodies[index]) do
        -- A line with no text keeps what you typed, as the view showed it.
        table.insert(body, line:match("%S") and block.indent .. line or line)
      end
      local path = vim.uri_to_fname(block.result.uri)
      local write = by_path[path]
      if not write then
        write = { path = path, name = block.result.page, edits = {} }
        by_path[path] = write
        table.insert(writes, write)
      end
      local first = block.result.start
      table.insert(
        write.edits,
        { first = first, last = first + #block.shown, shown = block.shown, body = body, index = index }
      )
    end
  end
  if #writes == 0 then
    vim.bo[bufnr].modified = false
    return
  end
  local problem = pages_view.save(writes)
  -- Keep what each saved page now holds, so the next `:w` compares with it: each saved block
  -- holds its lines as saved, after any format-on-save, and the blocks below it in its page move
  -- with them.
  for _, write in ipairs(writes) do
    if write.lines then
      local edits = vim.list_extend({}, write.edits)
      table.sort(edits, function(a, b)
        return a.first < b.first
      end)
      for _, block in ipairs(view.blocks) do
        local result = block.result
        if vim.uri_to_fname(result.uri) == write.path then
          local shift = 0
          for _, edit in ipairs(edits) do
            if edit.first < result.start then
              shift = shift + #edit.body - #edit.shown
            elseif edit.first == result.start then
              local start = result.start + shift
              result.lines = vim.list_slice(write.lines, start + 1, start + #edit.body)
              block.shown = result.lines
              block.body = bodies[edit.index]
            end
          end
          result.start = result.start + shift
        end
      end
    end
  end
  if problem and problem.changed then
    vim.notify(
      ("%s changed after this view showed it. Open it with <CR> to merge your edit, or undo it here and open the view again to see the new text. Nothing was saved."):format(
        table.concat(problem.changed, ", ")
      ),
      vim.log.levels.WARN
    )
    return
  end
  if problem and problem.unsaved then
    vim.notify(
      ("%s has unsaved edits, which saving here would write too. Save or undo them in that page, then save here again. Nothing was saved."):format(
        table.concat(problem.unsaved, ", ")
      ),
      vim.log.levels.WARN
    )
    return
  end
  if problem and problem.overlap then
    vim.notify(
      ("Two %s of %s share lines. Edit one of them, and save again. Nothing was saved."):format(
        words.parts,
        problem.overlap
      ),
      vim.log.levels.WARN
    )
    return
  end
  if problem then
    vim.notify(
      ("Could not save %s: %s. The pages before it were saved; your edit is still in the view."):format(
        problem.failed,
        problem.err
      ),
      vim.log.levels.ERROR
    )
    return
  end
  draw(bufnr)
  -- Ask again: a saved block may now name the page or match the query, or no longer.
  vim.defer_fn(function()
    if views[bufnr] == view and vim.api.nvim_buf_is_valid(bufnr) then
      M.refresh(bufnr)
    end
  end, 300)
end

-- The page and 0-based line that the 1-based `line` of the view opens, or nil on the head.
local function place_at(bufnr, line)
  local block, at, in_body = pages_view.block_at(bufnr, ns, views[bufnr], line)
  if not block then
    return
  end
  local offset = in_body and math.max(line - 1 - at.title - 1, 0) or 0
  return block.result.uri, block.result.start + math.min(offset, math.max(#block.shown - 1, 0))
end

-- Open the page of the line under the cursor at that line.
function M.follow()
  local bufnr = vim.api.nvim_get_current_buf()
  local view = views[bufnr]
  if not view then
    return
  end
  local uri, line = place_at(bufnr, vim.api.nvim_win_get_cursor(0)[1])
  if uri then
    pages_view.open(uri, line, nil, vim.lsp.get_client_by_id(view.client_id))
  end
end

-- The view named `name`, made with `fields` when there is none yet: a buffer whose `:w` saves
-- each block to its page, with `lsg lsp` attached for completion, hover, go to definition and
-- find references, as in a page.
---@param client vim.lsp.Client
---@param name string
---@param spec table
---@param fields table what the kind of view keeps
---@return integer bufnr
function M.create(client, name, spec, fields)
  local existing = vim.fn.bufnr(name)
  if existing ~= -1 and views[existing] then
    -- After `lsg lsp` restarts, the view asks the new client.
    views[existing].client_id = client.id
    vim.lsp.buf_attach_client(existing, client.id)
    return existing
  end
  local bufnr = vim.api.nvim_create_buf(true, true)
  pages_view.setup_buffer(bufnr, name)
  local view = vim.tbl_extend("force", fields, { spec = spec, client_id = client.id, results = {}, blocks = {} })
  views[bufnr] = view
  require("lsg.keymap").set("n", "<CR>", M.follow, { buffer = bufnr, desc = "Open this line's page", silent = true })
  local group = vim.api.nvim_create_augroup("lsg_blocks_view_" .. bufnr, { clear = true })
  vim.api.nvim_create_autocmd("BufWriteCmd", {
    group = group,
    buffer = bufnr,
    callback = function()
      M.write(bufnr)
    end,
  })
  -- Coming back from a page you edited shows its new text.
  vim.api.nvim_create_autocmd("BufEnter", {
    group = group,
    buffer = bufnr,
    callback = function()
      M.refresh(bufnr)
    end,
  })
  vim.api.nvim_create_autocmd("BufWipeout", {
    group = group,
    buffer = bufnr,
    callback = function()
      views[bufnr] = nil
      pcall(vim.api.nvim_del_augroup_by_id, group)
    end,
  })
  if require("lsg").config.editing then
    require("lsg.outline").attach(bufnr)
  end
  vim.lsp.buf_attach_client(bufnr, client.id)
  return bufnr
end

return M
