-- The pages opened most recently in a garden, newest first, by title, as Logseq's Recent list in
-- the left sidebar shows the last 15 pages opened. The garden start screen and `:Lsg recent` both
-- read this list. It asks the server nothing, so the start screen can show it before `lsg lsp`
-- has started.
local title = require("lsg.title")

local M = {}

-- As many pages as Logseq's Recent list keeps.
M.limit = 15

-- Whether `file` is a page or journal of the garden at `root`: a Markdown or Org file under the
-- pages folder or the journals folder that `logseq/config.edn` names.
---@param root string
---@param folders { pages: string, journals: string }
---@param file string
---@return boolean
local function is_page(root, folders, file)
  if not (file:match("%.md$") or file:match("%.org$")) then
    return false
  end
  for _, folder in ipairs({ folders.pages, folders.journals }) do
    local prefix = root .. "/" .. folder .. "/"
    if file:sub(1, #prefix) == prefix then
      return true
    end
  end
  return false
end

-- The page's title: the one `lsg lsp` gave an open buffer of the file, or else the one its
-- `title::` or file name gives, so a namespace page shows `Fruit/Apple`, not `Fruit___Apple`.
---@param file string
---@return string
local function title_of(file)
  local buf = vim.fn.bufnr(file)
  if buf > 0 then
    local given = vim.b[buf].lsg_title
    if type(given) == "string" and given ~= "" then
      return given
    end
    if vim.api.nvim_buf_is_loaded(buf) then
      return title.page_title(buf)
    end
  end
  local ok, lines = pcall(vim.fn.readfile, file, "", 50)
  return title.file_title(file, ok and lines or {})
end

-- The files shown in a window this session, newest first, each once. Neovim's own `lastused`
-- counts whole seconds, too coarse to order pages opened one after another.
---@type string[]
M.visited = {}

-- The files opened most recently, newest first: those of this session, then the files Neovim
-- remembers from earlier sessions in `v:oldfiles`.
---@return string[]
local function recent_files()
  local files = vim.list_slice(M.visited)
  vim.list_extend(files, vim.v.oldfiles or {})
  return files
end

-- Records each file shown in a window, as Logseq adds a page to its Recent list when it opens.
function M.setup()
  vim.api.nvim_create_autocmd("BufEnter", {
    group = require("lsg").group,
    callback = function(event)
      local file = vim.api.nvim_buf_get_name(event.buf)
      if file == "" or vim.bo[event.buf].buftype ~= "" then
        return
      end
      file = vim.fs.normalize(file)
      for i, seen in ipairs(M.visited) do
        if seen == file then
          table.remove(M.visited, i)
          break
        end
      end
      table.insert(M.visited, 1, file)
    end,
  })
end

-- The pages of the garden at `root` opened most recently, newest first, each once, at most `limit`
-- of them, `M.limit` when not given. Each entry has the page's `title` and its `file`.
---@param root string
---@param limit? integer
---@return { title: string, file: string }[]
function M.pages(root, limit)
  limit = limit or M.limit
  -- Real paths, so a garden reached through a symbolic link still matches its files.
  root = vim.uv.fs_realpath(root) or vim.fs.normalize(root)
  local folders = title.note_folders(root)
  local pages, seen = {}, {}
  for _, file in ipairs(recent_files()) do
    if #pages >= limit then
      break
    end
    -- A file that no longer exists has no real path.
    file = vim.uv.fs_realpath(file)
    if file and not seen[file] and is_page(root, folders, file) then
      seen[file] = true
      local name = title_of(file)
      -- Logseq lists a page once, whatever the letter case of the name it was opened by.
      if not seen[name:lower()] then
        seen[name:lower()] = true
        pages[#pages + 1] = { title = name, file = file }
      end
    end
  end
  return pages
end

-- The garden of the current buffer, or else of Neovim's working folder.
---@return string?
local function garden()
  local server = require("lsg.server")
  local name = vim.api.nvim_buf_get_name(0)
  return (name ~= "" and server.garden_root(name)) or server.garden_root(vim.fn.getcwd())
end

-- Offers the pages opened most recently, newest first, and opens the one picked.
function M.pick()
  local root = garden()
  if not root then
    vim.notify("Lsg recent: not in a Logseq graph", vim.log.levels.WARN)
    return
  end
  local pages = M.pages(root)
  if #pages == 0 then
    vim.notify("No pages opened recently in this graph", vim.log.levels.INFO)
    return
  end
  vim.ui.select(pages, {
    prompt = "Recent pages",
    format_item = function(page)
      return page.title
    end,
  }, function(page)
    if page then
      vim.cmd.edit(vim.fn.fnameescape(page.file))
    end
  end)
end

return M
