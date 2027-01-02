-- The graph's home page, as Logseq's `g h` opens it: the page that `:default-home {:page …}` names
-- in `logseq/config.edn`, or the Journals view when it names none. The `:sidebar` pages, which
-- Logseq opens in its right sidebar when the graph loads, open too, in a column on the right.
-- `lsg lsp` reads the setting and answers `lsg.home`; this opens what it names.
local server = require("lsg.server")

local M = {}

-- The window of the current tab that shows the file at `uri`, or nil.
---@param uri string
---@return integer?
local function window_of(uri)
  local name = vim.uri_to_fname(uri)
  for _, win in ipairs(vim.api.nvim_tabpage_list_wins(0)) do
    if vim.api.nvim_buf_get_name(vim.api.nvim_win_get_buf(win)) == name then
      return win
    end
  end
end

-- Opens `page` in the current window. A page without a file opens holding one empty bullet, as
-- `:Lsg page` opens a new page.
---@param page { uri: string, exists: boolean }
local function edit(page)
  vim.cmd.edit(vim.fn.fnameescape(vim.uri_to_fname(page.uri)))
  if page.exists == false then
    require("lsg.outline").seed_bullet(vim.api.nvim_get_current_buf())
  end
end

-- Opens what `lsg.home` answered: the home page in the left-most window, and each sidebar page that
-- no window shows yet in a column on the right. Logseq puts each sidebar page above the ones before
-- it, so the last name in `:sidebar` is on top. The cursor stays on the home page.
---@param answer { page: table|vim.NIL|nil, sidebar: table[], journals: boolean }
---@param client vim.lsp.Client
function M.show(answer, client)
  local page = answer.page ~= vim.NIL and answer.page or nil
  local sidebar = vim.iter(answer.sidebar or {}):rev():totable()
  -- Run from a sidebar window, the home page still opens on the left, and the sidebar page stays.
  local current = vim.api.nvim_get_current_win()
  for _, item in ipairs(sidebar) do
    if window_of(item.uri) == current then
      vim.cmd("wincmd t")
      break
    end
  end
  if page then
    edit(page)
  elseif answer.journals == false then
    -- With the journals turned off, Logseq's home shows nothing, so start `:Lsg page ` on the
    -- command line, where completion lists the pages.
    require("lsg.commands").page(nil, client)
  else
    require("lsg.journals").open(client)
  end
  local home = vim.api.nvim_get_current_win()
  -- A new sidebar page goes below a sidebar page a window already shows.
  local column
  for _, item in ipairs(sidebar) do
    local win = window_of(item.uri)
    if win and win ~= home then
      column = win
    end
  end
  for _, item in ipairs(sidebar) do
    if not window_of(item.uri) then
      if column then
        vim.api.nvim_set_current_win(column)
        vim.cmd("belowright split")
      else
        vim.cmd("botright vsplit")
      end
      edit(item)
      column = vim.api.nvim_get_current_win()
    end
  end
  vim.api.nvim_set_current_win(home)
end

-- Opens the graph's home page. `client` is the graph's client, for a buffer no client is attached
-- to, such as the dashboard. `done` runs once the home page shows, or once it fails to.
---@param client? vim.lsp.Client
---@param done? fun()
function M.open(client, done)
  local function finish()
    if done then
      done()
    end
  end
  client = client or server.client(0) or vim.lsp.get_clients({ name = server.name })[1]
  if not client then
    -- Before any page is open, such as at Neovim's start in a garden's folder, start the garden's
    -- server, as the start screen does.
    local dashboard = require("lsg.dashboard")
    if dashboard.root() then
      dashboard.with_client(function(started)
        M.open(started, done)
      end)
      return
    end
    vim.notify("lsg lsp is not running. Open a page of a Logseq graph first.", vim.log.levels.WARN)
    finish()
    return
  end
  if not server.offers(client, "lsg.home") then
    vim.notify("The running lsg lacks lsg.home. Update lsg to use this command.", vim.log.levels.WARN)
    finish()
    return
  end
  client:request("workspace/executeCommand", { command = "lsg.home", arguments = {} }, function(err, answer)
    if err then
      vim.notify(err.message, vim.log.levels.WARN)
      finish()
      return
    end
    vim.schedule(function()
      M.show(answer, client)
      finish()
    end)
  end, 0)
end

return M
