-- A garden file shown by its Logseq page name, as Logseq's Linked References list pages by name.
-- In a snacks.nvim picker, each row whose file is a page or journal of a garden that `lsg lsp`
-- serves starts with the page's name in place of the file's path, and the preview's title shows
-- the path. The quickfix list does the same through 'quickfixtextfunc'. Every other row keeps the
-- path format that snacks.nvim and the user's config give it.
local M = {}

-- By garden root: `titles`, each page title by the file's absolute path, from `lsg.pageTitles`;
-- `client`, the id of the client that serves the garden; and `asked`, when the last request went.
---@type table<string, {titles: table<string, string>, client: integer, asked: number}>
M.gardens = {}

-- A file that is missing from the titles, such as a page created after the last answer, asks
-- again at most this often, in milliseconds.
local ASK_AGAIN = 2000

-- The value `lsg` puts in 'quickfixtextfunc' when the user's config sets none.
M.quickfix_expr = "v:lua.require'lsg.picker'.quickfix_text"

local function enabled()
  return require("lsg").config.picker_names
end

-- Asks the client for every page title of its garden, and keeps the answer.
---@param client vim.lsp.Client
local function fetch(client)
  local root = client.root_dir
  if not root or not require("lsg.server").offers(client, "lsg.pageTitles") then
    return
  end
  root = vim.fs.normalize(root)
  local garden = M.gardens[root] or { titles = {} }
  garden.client = client.id
  garden.asked = vim.uv.now()
  M.gardens[root] = garden
  client:request("workspace/executeCommand", { command = "lsg.pageTitles", arguments = {} }, function(err, answer)
    if err or type(answer) ~= "table" or type(answer.titles) ~= "table" then
      return
    end
    local titles = {}
    for uri, title in pairs(answer.titles) do
      titles[vim.fs.normalize(vim.uri_to_fname(uri))] = title
    end
    garden.titles = titles
    -- Draw the rows of open pickers again, so a row drawn before the answer gets its name.
    if package.loaded["snacks.picker"] and Snacks.picker.get then
      for _, picker in ipairs(Snacks.picker.get()) do
        if picker.list then
          picker.list:update({ force = true })
        end
      end
    end
  end)
end

-- The garden whose root holds the path, or nil.
---@param path string
local function garden_of(path)
  for root, garden in pairs(M.gardens) do
    if path:sub(1, #root + 1) == root .. "/" then
      return garden
    end
  end
end

-- The page title of a file, or nil when the setting is off or the file is no page of a garden
-- that `lsg lsp` serves. A Markdown file in a garden that the titles miss asks for them again.
---@param path? string an absolute path
---@return string?
function M.title(path)
  if not path or not enabled() then
    return nil
  end
  path = vim.fs.normalize(path)
  local garden = garden_of(path)
  if not garden then
    return nil
  end
  local title = garden.titles[path]
  if not title and path:match("%.md$") and vim.uv.now() - garden.asked > ASK_AGAIN then
    local client = vim.lsp.get_client_by_id(garden.client)
    if client then
      fetch(client)
    end
  end
  return title
end

-- The highlights of a page name that fits `width` columns: the namespace in the colour snacks.nvim
-- gives a directory and the page's own name in the colour of a file name. A name too wide loses
-- parts from the front, as the top line does, so the end that tells pages apart stays.
---@param title string
---@param width integer
function M.name_highlights(title, width)
  local text = require("lsg.winbar").fit(title, width, "/")
  local namespace, name = text:match("^(.*/)(.+)$")
  if namespace then
    return {
      { namespace, "SnacksPickerDir", field = "file" },
      { name, "SnacksPickerFile", field = "file" },
    }
  end
  return { { text, "SnacksPickerFile", field = "file" } }
end

-- The file's absolute path for a snacks.nvim item, or nil.
local function item_path(item)
  if not item or not item.file then
    return nil
  end
  local ok, path = pcall(Snacks.picker.util.path, item)
  return ok and path or nil
end

-- Wraps snacks.nvim's file name format, which every picker that lists files uses, such as LSP
-- references, diagnostics, grep and the quickfix picker, and its file preview. Does nothing
-- without snacks.nvim, and only once.
function M.install()
  if M.installed then
    return
  end
  local ok_format, format = pcall(require, "snacks.picker.format")
  local ok_preview, preview = pcall(require, "snacks.picker.preview")
  if not ok_format or not ok_preview or type(format.filename) ~= "function" then
    return
  end
  M.installed = true

  local filename = format.filename
  format.filename = function(item, picker)
    local parts = filename(item, picker)
    local title = M.title(item_path(item))
    if not title then
      return parts
    end
    -- Replace the path, the part that snacks.nvim marks as the file, and keep the icon, the
    -- line and column after it, and any other part.
    for i, part in ipairs(parts) do
      if part.resolve or part.field == "file" then
        local min_width = picker and picker.opts.formatters.file.min_width or 20
        parts[i] = {
          "",
          resolve = function(max_width)
            return M.name_highlights(title, math.max(max_width, min_width))
          end,
        }
        break
      end
    end
    return parts
  end

  local file = preview.file
  preview.file = function(ctx, ...)
    local item = ctx.item
    if item and not item.preview_title then
      local path = item_path(item)
      if M.title(path) then
        item.preview_title = vim.fn.fnamemodify(path, ":~:.")
      end
    end
    return file(ctx, ...)
  end
end

-- The quickfix or location list window's text for the entries `info` names: a garden page's
-- name in place of its file, with the line, column and text as Neovim shows them. An empty string
-- leaves an entry, such as a file outside any garden, to Neovim's own format.
---@param info {quickfix: integer, winid: integer, id: integer, start_idx: integer, end_idx: integer}
---@return string[]
function M.quickfix_text(info)
  local what = { id = info.id, items = 1 }
  local list = info.quickfix == 1 and vim.fn.getqflist(what) or vim.fn.getloclist(info.winid, what)
  local lines = {}
  for i = info.start_idx, info.end_idx do
    local entry = list.items[i]
    local title = entry and entry.bufnr > 0 and M.title(vim.api.nvim_buf_get_name(entry.bufnr))
    if title then
      local place = entry.lnum > 0 and tostring(entry.lnum) or ""
      if entry.col > 0 then
        place = place .. " col " .. entry.col
      end
      lines[#lines + 1] = ("%s|%s| %s"):format(title, place, vim.trim(entry.text))
    else
      lines[#lines + 1] = ""
    end
  end
  return lines
end

-- Fetches the titles when the client starts serving a garden and after each save of one of its
-- buffers, since a save can change a page's `title::`.
---@param client vim.lsp.Client
---@param buf integer
function M.attach(client, buf)
  M.install()
  local root = client.root_dir and vim.fs.normalize(client.root_dir)
  local garden = root and M.gardens[root]
  -- A new client, or a buffer whose file the titles miss, such as a page created since.
  local name = vim.fs.normalize(vim.api.nvim_buf_get_name(buf))
  if not garden or garden.client ~= client.id or not garden.titles[name] then
    fetch(client)
  end
  -- A group of its own, so the top line's autocommands, which clear `lsg`'s group for the buffer,
  -- leave this one, and an attach again replaces it.
  local group = vim.api.nvim_create_augroup("lsg_picker_" .. buf, { clear = true })
  vim.api.nvim_create_autocmd("BufWritePost", {
    group = group,
    buffer = buf,
    callback = function()
      fetch(client)
    end,
  })
end

-- Sets 'quickfixtextfunc' when the user's config has left it empty, and wraps snacks.nvim's
-- formats when snacks.nvim has loaded.
function M.setup()
  if vim.o.quickfixtextfunc == "" then
    vim.o.quickfixtextfunc = M.quickfix_expr
  end
  M.install()
end

-- Turns page names on or off in pickers and the quickfix list.
---@param on boolean
function M.set(on)
  require("lsg").config.picker_names = on
  -- A quickfix window keeps the text it drew. Putting the same entries back draws it again.
  if vim.o.quickfixtextfunc == M.quickfix_expr and vim.fn.getqflist({ winid = 0 }).winid ~= 0 then
    vim.fn.setqflist({}, "r", { items = vim.fn.getqflist() })
  end
end

return M
