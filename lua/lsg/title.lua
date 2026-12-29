-- A page's title read from its own buffer, with no question to `lsg lsp`. Keys that need the title
-- at once, such as `\P`, use it while the server is still reading the garden and has not answered.
local M = {}

-- The graph's pages folder and journals folder, as `:pages-directory` and `:journals-directory`
-- in `logseq/config.edn` name them, `pages` and `journals` by default. It reads the file itself, as
-- the server does, so a buffer knows its folder before the server answers.
---@param root string the folder that holds `logseq/config.edn`
---@return { pages: string, journals: string }
function M.note_folders(root)
  local folders = { pages = "pages", journals = "journals" }
  local ok, lines = pcall(vim.fn.readfile, root .. "/logseq/config.edn")
  if not ok then
    return folders
  end
  for _, line in ipairs(lines) do
    line = line:gsub(";.*$", "")
    for key, value in line:gmatch(":(%a+)%-directory%s+\"([^\"]+)\"") do
      value = value:gsub("/$", "")
      local usable = value ~= "" and not value:match("^/") and not value:match("\\")
      for segment in (value .. "/"):gmatch("([^/]*)/") do
        usable = usable and segment ~= "" and not segment:match("^%.")
      end
      if folders[key] and usable then
        folders[key] = value
      end
    end
  end
  return folders
end

-- Whether a file is a journal, without asking the server: a file directly in the journals folder
-- the graph's config names, or, outside a graph, in a folder named `journals`. A file named by a
-- date in Logseq's default journal file format, such as `2026_12_28.md`, counts in any folder,
-- since Logseq's parser reads a page titled by a date as a journal wherever its file is.
---@param path string
---@return boolean
function M.is_journal(path)
  if vim.fn.fnamemodify(path, ":t:r"):match("^%d%d%d%d_%d%d_%d%d$") then
    return true
  end
  local root = require("lsg.server").garden_root(path)
  local journals = root and (root .. "/" .. M.note_folders(root).journals) or nil
  if journals then
    return vim.fn.fnamemodify(path, ":h") == journals
  end
  return vim.fn.fnamemodify(path, ":h:t") == "journals"
end

-- The page's title: the last `title::` in the page properties before its first block, or its
-- file name read back as Logseq writes it, with `___` for `/` and `%XX` for a character a file
-- name can't hold, decoding only an ASCII character, as Logseq does. A journal gives its date,
-- such as `2026-12-28`. The server's title takes precedence once it has answered: it also knows a
-- garden whose `:file/name-format` is not `:triple-lowbar`, and a page that writes its own name in
-- another letter case.
---@param buf integer
---@param lines? string[] the buffer's lines, when the caller has them already
---@return string
function M.page_title(buf, lines)
  return M.file_title(vim.api.nvim_buf_get_name(buf), lines or vim.api.nvim_buf_get_lines(buf, 0, -1, false))
end

-- The title of the page in the file at `path` whose first lines are `lines`, as `page_title`
-- gives it for a buffer.
---@param path string
---@param lines string[]
---@return string
function M.file_title(path, lines)
  local title
  for _, line in ipairs(lines) do
    -- The page properties end at the first block, or at the first line that is not a property.
    if line:match("^%s*%-") or (line:match("%S") and not line:match("^[^%s:]+::")) then
      break
    end
    local value = line:lower():match("^title::") and line:match("^%a+::%s*(.-)%s*$")
    if value and value ~= "" then
      title = value
    end
  end
  if title then
    return title
  end
  local name = vim.fn.fnamemodify(path, ":t:r")
  if M.is_journal(path) then
    return (name:gsub("_", "-"))
  end
  return (
    name:gsub("___", "/"):gsub("%%(%x%x)", function(hex)
      local byte = tonumber(hex, 16)
      return byte < 0x80 and string.char(byte) or nil
    end)
  )
end

return M
