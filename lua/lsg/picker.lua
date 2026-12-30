-- A garden file shown by its Logseq page name, as Logseq's Linked References list pages by name.
-- In a snacks.nvim picker, each row whose file is a page or journal of a garden that `lsg lsp`
-- serves starts with the page's name in place of the file's path, and the preview's title shows
-- the path. The quickfix list does the same through 'quickfixtextfunc'. Every other row keeps the
-- path format that snacks.nvim and the user's config give it.
local M = {}

-- By garden root: `titles`, each page title by the file's absolute path, from `lsg.pageTitles`;
-- `real`, the root with symbolic links resolved; `client`, the id of the client that serves the
-- garden; `asked`, when the last request went; and `missed`, the files a row named that the
-- answer lacked, so each asks again only once until the next save.
---@type table<string, {titles: table<string, string>, real: string, client: integer, asked: number, missed: table<string, boolean>}>
M.gardens = {}

-- Counts each change to the titles or the setting, so an item looks its title up again only then.
M.version = 0

-- A file that is missing from the titles, such as a page created after the last answer, asks
-- again at most this often, in milliseconds.
local ASK_AGAIN = 2000

-- The value `lsg` puts in 'quickfixtextfunc' when the user's config sets none.
M.quickfix_expr = "v:lua.require'lsg.picker'.quickfix_text"

local function enabled()
  return require("lsg").config.picker_names
end

-- Draws the rows of every open snacks.nvim picker again, and matches what the user typed again,
-- since a row may now match by a title it lacked. snacks.nvim skips rows that missed when the
-- typed text grows, so it forgets the typed text first.
local function redraw_pickers()
  if package.loaded["snacks.picker"] and Snacks.picker.get then
    for _, picker in ipairs(Snacks.picker.get()) do
      local matcher = picker.matcher
      if matcher and type(matcher.pattern) == "string" and matcher.pattern ~= "" then
        matcher.pattern = ""
        picker:find({ refresh = false })
      end
      if picker.list then
        picker.list:update({ force = true })
      end
    end
  end
end

-- Asks the client for every page title of its garden, and keeps the answer. `fresh` forgets the
-- files that earlier answers lacked, as after a save, which can add a page.
---@param client vim.lsp.Client
---@param fresh? boolean
local function fetch(client, fresh)
  local root = client.root_dir
  if not root or not require("lsg.server").offers(client, "lsg.pageTitles") then
    return
  end
  root = vim.fs.normalize(root)
  local garden = M.gardens[root] or { titles = {}, missed = {} }
  garden.real = vim.fs.normalize(vim.uv.fs_realpath(root) or root)
  if fresh then
    garden.missed = {}
  end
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
    M.version = M.version + 1
    -- Rows drawn before the answer get their names.
    redraw_pickers()
  end)
end

-- The garden whose root holds the path, and the path spelled from that root, or nil. The path may
-- reach the garden through its root as the client names it or with symbolic links resolved. In a
-- garden inside another garden, the inner one holds the path.
---@param path string
---@return table?, string?
local function garden_of(path)
  local found, spelled, length
  for root, garden in pairs(M.gardens) do
    for _, prefix in ipairs({ root, garden.real }) do
      if path:sub(1, #prefix + 1) == prefix .. "/" and (not length or #prefix > length) then
        found, spelled, length = garden, root .. path:sub(#prefix + 1), #prefix
      end
    end
  end
  return found, spelled
end

-- The page title of a file, or nil when the setting is off or the file is no page of a garden
-- that `lsg lsp` serves. A Markdown file in a garden that the titles miss asks for them again.
---@param path? string an absolute path
---@return string?
function M.title(path)
  if not path or not enabled() then
    return nil
  end
  local garden, spelled = garden_of(vim.fs.normalize(path))
  if not garden or not spelled then
    return nil
  end
  local title = garden.titles[spelled]
  if not title and spelled:match("%.md$") and not garden.missed[spelled] and vim.uv.now() - garden.asked > ASK_AGAIN then
    garden.missed[spelled] = true
    garden.asked = vim.uv.now()
    -- snacks.nvim's matcher asks for titles in a fast event, where no request may start.
    vim.schedule(function()
      local client = vim.lsp.get_client_by_id(garden.client)
      if client then
        fetch(client)
      end
    end)
  end
  return title
end

-- The highlights of a page name that fits `width` columns: the namespace in the colour snacks.nvim
-- gives a directory and the page's own name in the colour of a file name. A name too wide loses
-- parts from the front, as the top line does, so the end that tells pages apart stays.
-- `name_hl` is the colour snacks.nvim gave the file's name, such as the one for an ignored file.
---@param title string
---@param width integer
---@param name_hl? string
function M.name_highlights(title, width, name_hl)
  name_hl = name_hl or "SnacksPickerFile"
  local text = require("lsg.winbar").fit(title, width, "/")
  local namespace, name = text:match("^(.*/)(.+)$")
  if namespace then
    return {
      { namespace, "SnacksPickerDir", field = "file" },
      { name, name_hl, field = "file" },
    }
  end
  return { { text, name_hl, field = "file" } }
end

-- The colour of the last part snacks.nvim marks as the file, or nil.
local function file_hl(parts)
  local hl
  for _, part in ipairs(parts or {}) do
    if part.field == "file" and type(part[2]) == "string" then
      hl = part[2]
    end
  end
  return hl
end

-- The file's absolute path for a snacks.nvim item, or nil.
local function item_path(item)
  if not item or not item.file then
    return nil
  end
  local ok, path = pcall(Snacks.picker.util.path, item)
  return ok and path or nil
end

-- The page title of a snacks.nvim item's file, kept on the item until the titles or the setting
-- change, so a large picker looks each title up once and not at each key the user types.
---@param item table
---@return string?
function M.item_title(item)
  if not item or not item.file then
    return nil
  end
  if item.lsg_version ~= M.version then
    item.lsg_version = M.version
    item.lsg_title = M.title(item_path(item))
  end
  return item.lsg_title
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
    -- A tree, such as LazyVim's explorer on `<leader>e`, shows each file by its own name.
    local opts = picker and picker.opts.formatters and picker.opts.formatters.file or {}
    if item.parent or opts.filename_only then
      return parts
    end
    local title = M.title(item_path(item))
    if not title then
      return parts
    end
    -- Replace the path, the part that snacks.nvim marks as the file, and keep the icon, the
    -- line and column after it, and any other part.
    for i, part in ipairs(parts) do
      if part.resolve or part.field == "file" then
        local min_width = opts.min_width or 20
        local original = part
        parts[i] = {
          "",
          resolve = function(max_width)
            local name_hl = original.resolve and file_hl(original.resolve(max_width)) or original[2]
            return M.name_highlights(title, math.max(max_width, min_width), name_hl)
          end,
        }
        break
      end
    end
    return parts
  end

  -- What you type filters the rows by the text each source gives an item, such as the file's
  -- path. While the matcher scores a row, add the page's name to that text, so typing the name a
  -- row shows finds the row, and the path still does. The source's text comes back at once, so
  -- copying a row, sorting and the quickfix list see only the source's text.
  local ok_matcher, matcher = pcall(require, "snacks.picker.core.matcher")
  if ok_matcher and type(matcher.update) == "function" then
    local update = matcher.update
    matcher.update = function(self, picker, item, ...)
      local title = M.item_title(item)
      local own = item and item.text
      if not title or type(own) ~= "string" then
        return update(self, picker, item, ...)
      end
      item.text = own .. " " .. title
      local ok, matched = pcall(update, self, picker, item, ...)
      item.text = own
      if not ok then
        error(matched, 0)
      end
      return matched
    end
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
      -- The line, column and type as Neovim's own format writes them.
      local place = entry.lnum > 0 and tostring(entry.lnum) or ""
      if entry.end_lnum > 0 and entry.end_lnum ~= entry.lnum then
        place = place .. "-" .. entry.end_lnum
      end
      if entry.col > 0 then
        place = place .. " col " .. entry.col
        if entry.end_col > 0 and entry.end_col ~= entry.col then
          place = place .. "-" .. entry.end_col
        end
      end
      local kind = ({ E = "error", W = "warning", I = "info", N = "note" })[entry.type:upper()]
      if kind then
        place = place .. " " .. kind
      end
      local text = vim.trim((entry.text:gsub("\n%s*", " ")))
      lines[#lines + 1] = ("%s|%s| %s"):format(title, place, text)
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
    fetch(client, true)
  end
  -- A group of its own, so the top line's autocommands, which clear `lsg`'s group for the buffer,
  -- leave this one, and an attach again replaces it.
  local group = vim.api.nvim_create_augroup("lsg_picker_" .. buf, { clear = true })
  vim.api.nvim_create_autocmd("BufWritePost", {
    group = group,
    buffer = buf,
    callback = function()
      fetch(client, true)
    end,
  })
end

-- Forgets the titles of a garden whose client stops, so its rows show paths again.
---@param client_id integer
function M.detach(client_id)
  if vim.lsp.get_client_by_id(client_id) and not vim.lsp.get_client_by_id(client_id):is_stopped() then
    return
  end
  for root, garden in pairs(M.gardens) do
    if garden.client == client_id then
      M.gardens[root] = nil
      M.version = M.version + 1
    end
  end
end

-- Sets 'quickfixtextfunc' when the user's config has left it empty, and wraps snacks.nvim's
-- formats when snacks.nvim has loaded.
function M.setup()
  if vim.o.quickfixtextfunc == "" then
    vim.o.quickfixtextfunc = M.quickfix_expr
  end
  M.install()
  vim.api.nvim_create_autocmd("LspDetach", {
    group = require("lsg").group,
    callback = function(args)
      -- The client stops after the event, so look once it has.
      vim.schedule(function()
        M.detach(args.data.client_id)
      end)
    end,
  })
end

-- Turns page names on or off in pickers and the quickfix list.
---@param on boolean
function M.set(on)
  require("lsg").config.picker_names = on
  M.version = M.version + 1
  -- A quickfix window keeps the text it drew. Putting the same entries back draws it again.
  if vim.o.quickfixtextfunc == M.quickfix_expr and vim.fn.getqflist({ winid = 0 }).winid ~= 0 then
    vim.fn.setqflist({}, "r", { items = vim.fn.getqflist() })
  end
  redraw_pickers()
end

return M
