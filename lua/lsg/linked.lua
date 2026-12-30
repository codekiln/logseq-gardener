-- `:Lsg linked`: the page's linked references in a split below it, where you edit them and `:w`
-- saves each block you changed to its own page. Logseq 0.10.15 lists them below the page, grouped
-- by page, each block under its parents and with its children, and edits each one in place
-- (https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/reference.cljs#L189-L245).
-- LazyVim's `gr` still lists each place in its references picker. The view is built on
-- `lsg.blocks_view`, which says how it shows and saves the blocks.
local blocks_view = require("lsg.blocks_view")
local server = require("lsg.server")

local M = {}

-- Ask `lsg lsp` for the linked references of the page `uri`, and pass the answer, or nil after a
-- warning, to `done`. `quiet` leaves out the warning.
local function request(client, uri, done, quiet)
  client:request("workspace/executeCommand", {
    command = "lsg.linkedReferences",
    arguments = { uri },
  }, function(err, result)
    if err or type(result) ~= "table" then
      if not quiet then
        vim.notify(err and err.message or "lsg lsp sent no linked references", vim.log.levels.WARN)
      end
      return done(nil)
    end
    done(result)
  end)
end

local spec = {
  words = { head = "the view's title", part = "block", parts = "blocks" },
  -- "Apple · 3 Linked References", as Logseq titles the list below the page.
  head = function(view)
    local count = view.count or #view.results
    return { ("# %s · %d Linked Reference%s"):format(view.title, count, count == 1 and "" or "s"), "" }
  end,
  fetch = function(view, done, quiet)
    request(vim.lsp.get_client_by_id(view.client_id), view.uri, done, quiet)
  end,
}

-- Save each block whose lines changed to its page.
---@param bufnr integer
function M.write(bufnr)
  blocks_view.write(bufnr)
end

-- Open the page of the line under the cursor at that line.
M.follow = blocks_view.follow

-- Open the linked references of the current page in a split below it, or go to the window that
-- already shows them.
function M.open()
  local source = vim.api.nvim_get_current_buf()
  local client = server.client(source)
  if not client then
    vim.notify("lsg lsp is not attached to this buffer. Open a page of a Logseq graph.", vim.log.levels.WARN)
    return
  end
  if not server.offers(client, "lsg.linkedReferences") then
    vim.notify("The running lsg lacks lsg.linkedReferences. Update lsg to use this command.", vim.log.levels.WARN)
    return
  end
  local uri = vim.uri_from_bufnr(source)
  local win = vim.api.nvim_get_current_win()
  request(client, uri, function(result)
    if not result then
      return
    end
    if #result.blocks == 0 then
      vim.notify(("No linked references to %s"):format(result.title ~= "" and result.title or "this page"), vim.log.levels.INFO)
      return
    end
    -- The name is the view's URI for `lsg lsp`, so the page's path keeps its percent-encoding, as
    -- a space in a URI must.
    local name = "lsg://linked" .. uri:gsub("^file://", "")
    local bufnr = blocks_view.create(client, name, spec, { uri = uri, title = result.title })
    blocks_view.show(bufnr, result)
    local shown = vim.fn.win_findbuf(bufnr)[1]
    if shown then
      vim.api.nvim_set_current_win(shown)
      return
    end
    if vim.api.nvim_win_is_valid(win) then
      vim.api.nvim_set_current_win(win)
    end
    -- Below the page, as Logseq lists the references below it.
    vim.cmd("belowright split")
    vim.cmd.buffer(bufnr)
  end)
end

return M
