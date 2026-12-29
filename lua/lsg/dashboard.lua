-- The garden start screen: when Neovim starts with no file inside a Logseq garden, snacks.nvim's
-- dashboard, which LazyVim opens, gains a section of the garden's entry points, as Logseq opens a
-- graph on today's journal. `lazy.lua` inserts `M.section` into the dashboard's sections.
local server = require("lsg.server")

local M = {}

-- The garden at or above Neovim's working folder, or nil.
---@return string?
function M.root()
  return server.garden_root(vim.fn.getcwd())
end

-- The `start_screen` option, read when the dashboard draws, after `setup()` has run.
local function start_screen()
  return require("lsg").config.start_screen
end

-- The running `lsg lsp` client for the garden at `root`, started when none runs. The client
-- attaches to no buffer, and Neovim reuses it when the garden's first page opens, because its name
-- and root match the ones `vim.lsp.enable` gives that page.
---@param root string
---@return vim.lsp.Client?
function M.client(root)
  for _, client in ipairs(vim.lsp.get_clients({ name = server.name })) do
    if client.root_dir == root then
      return client
    end
  end
  local config = vim.deepcopy(vim.lsp.config[server.name] or {})
  if not config.cmd then
    -- `setup()` gives `vim.lsp.config` the command once it has found the release's `lsg`.
    return nil
  end
  config.name = server.name
  config.root_dir = root
  local id = vim.lsp.start(config, { attach = false })
  return id and vim.lsp.get_client_by_id(id) or nil
end

-- Runs `fn` with the garden's `lsg lsp` client once it has answered `initialize`, starting it
-- first when needed.
---@param fn fun(client: vim.lsp.Client)
function M.with_client(fn)
  local root = M.root()
  if not root then
    return
  end
  local client
  local waited = 0
  local function try()
    client = client or M.client(root)
    if client and client.initialized then
      fn(client)
    elseif (client and client:is_stopped()) or waited > 30000 then
      vim.notify("lsg lsp did not start for " .. root, vim.log.levels.WARN)
    else
      waited = waited + 50
      vim.defer_fn(try, 50)
    end
  end
  try()
end

function M.journal()
  M.with_client(function(client)
    require("lsg.commands").journal("today", client)
  end)
end

function M.home()
  M.with_client(function(client)
    require("lsg.home").open(client)
  end)
end

function M.page()
  M.with_client(function(client)
    require("lsg.commands").page(nil, client)
  end)
end

function M.cards()
  M.with_client(function(client)
    require("lsg.cards").open(nil, client)
  end)
end

function M.book()
  require("lsg.tutorial").open()
end

-- A short name for a file of the garden: a page's name, with `___` written as the `/` of its
-- namespace, or a journal's file name, such as `journals/2026_01_02`.
---@param root string
---@param file string
---@return string
function M.name(root, file)
  local relative = file:sub(#root + 2):gsub("%.md$", "")
  local page = relative:match("^pages/(.+)$")
  return page and (page:gsub("___", "/")) or relative
end

-- The dashboard's section for the garden, or nil outside a garden or with `start_screen = false`.
-- With "journal" or "home" it shows only that today's journal or the home page is opening. snacks.nvim calls it each time it draws the dashboard.
---@return snacks.dashboard.Section?
function M.section()
  local root = M.root()
  local screen = start_screen()
  if not root or not screen then
    return nil
  end
  local title = "Logseq graph " .. vim.fn.fnamemodify(root, ":t")
  if screen == "journal" then
    -- Today's journal replaces the dashboard once the garden's server is ready.
    return { title = title, padding = 1, { icon = "\u{f073} ", key = "t", desc = "Opening today's journal…", action = M.journal } }
  end
  if screen == "home" then
    return { title = title, padding = 1, { icon = "\u{f015} ", key = "h", desc = "Opening the home page…", action = M.home } }
  end
  local recent = { title = "Recent pages", indent = 2, padding = 1 }
  local dashboard = package.loaded["snacks.dashboard"] or (Snacks and Snacks.dashboard)
  if dashboard then
    for file in dashboard.oldfiles({ filter = { [root] = true } }) do
      local relative = file:sub(#root + 2)
      if relative:match("^pages/.+%.md$") or relative:match("^journals/.+%.md$") then
        table.insert(recent, { desc = M.name(root, file), icon = "\u{f15c} ", action = ":e " .. vim.fn.fnameescape(file), autokey = true })
        if #recent >= 5 then
          break
        end
      end
    end
  end
  -- stylua: ignore
  return {
    {
      title = title,
      padding = 1,
      { icon = "\u{f073} ", key = "t", desc = "Today's journal", action = M.journal },
      { icon = "\u{f015} ", key = "h", desc = "Home page", action = M.home },
      { icon = "\u{f002} ", key = "a", desc = "All pages", action = M.page },
      { icon = "\u{f24d} ", key = "F", desc = "Review flashcards", action = M.cards },
      { icon = "\u{f02d} ", key = "b", desc = "The LazyVim Logseq book", action = M.book },
    },
    #recent > 0 and recent or nil,
  }
end

-- Inserts `M.section` after the header of snacks.nvim's dashboard sections. `opts` is the table
-- lazy.nvim passes to snacks.nvim's `opts` function.
---@param opts table
function M.extend(opts)
  opts.dashboard = opts.dashboard or {}
  local sections = opts.dashboard.sections
  if sections == nil then
    -- snacks.nvim's default sections, which LazyVim keeps.
    sections = { { section = "header" }, { section = "keys", gap = 1, padding = 1 }, { section = "startup" } }
  end
  if type(sections) ~= "table" then
    return
  end
  local at = 1
  for i, item in ipairs(sections) do
    if type(item) == "table" and item.section == "header" then
      at = i + 1
      break
    end
  end
  table.insert(sections, at, M.section)
  opts.dashboard.sections = sections
end

-- With `start_screen = "journal"`, opens today's journal when Neovim starts with no file inside a
-- garden, and with `"home"` the garden's home page, as Logseq opens a graph on its home page.
function M.setup()
  vim.api.nvim_create_autocmd("VimEnter", {
    group = require("lsg").group,
    once = true,
    callback = function()
      local screen = start_screen()
      if (screen ~= "journal" and screen ~= "home") or vim.fn.argc(-1) > 0 or vim.api.nvim_buf_get_name(0) ~= "" then
        return
      end
      if vim.api.nvim_buf_line_count(0) > 1 or vim.api.nvim_buf_get_lines(0, 0, 1, false)[1] ~= "" then
        return
      end
      if M.root() then
        if screen == "home" then
          M.home()
        else
          M.journal()
        end
      end
    end,
  })
end

return M
