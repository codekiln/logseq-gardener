-- `gx` in a Logseq graph buffer: Neovim's own `gx`, except that a link to a PDF at a page, such
-- as the server's link from a PDF highlight block, opens the PDF at that page, as a click on a
-- highlight does in Logseq 0.10.15.
--
-- A desktop PDF reader takes a page only from its own command-line flag, so the plugin runs the
-- reader the system uses for PDFs with that flag, when it knows the reader. The approach follows
-- VimTeX by Karl Yngve Lervåg, MIT licensed, which keeps a short list of known viewers, each
-- with its own command, and a general fallback:
-- https://github.com/lervag/vimtex/tree/master/autoload/vimtex/view
local M = {}

-- The readers the plugin can tell a page, by a word in the name of the desktop file that
-- `xdg-mime` reports. `{file}` becomes the PDF's path, `{page}` the page and `{uri}` the
-- `file:` URI with `#page=`, which browsers follow.
M.readers = {
  { "papers", { "papers", "--page-index={page}", "{file}" } },
  { "evince", { "evince", "--page-index={page}", "{file}" } },
  { "zathura", { "zathura", "--page={page}", "{file}" } },
  { "okular", { "okular", "--page", "{page}", "{file}" } },
  { "sioyek", { "sioyek", "--page", "{page}", "{file}" } },
  { "firefox", { "firefox", "{uri}" } },
  { "chromium", { "chromium", "{uri}" } },
  { "google-chrome", { "google-chrome", "{uri}" } },
}

-- The PDF's path and page of a `file:` URI such as `file:///g/assets/paper.pdf#page=3`, or nil.
---@param url string
---@return string?, integer?
function M.page_link(url)
  local uri, page = url:match("^(file:[^#]+%.[Pp][Dd][Ff])#page=(%d+)$")
  if not uri then
    return nil
  end
  return vim.uri_to_fname(uri), tonumber(page)
end

-- The name of the desktop file of the system's PDF reader, or nil off Linux or when unknown.
---@return string?
function M.default_reader()
  if vim.fn.has("linux") == 0 or vim.fn.executable("xdg-mime") == 0 then
    return nil
  end
  local ok, result = pcall(function()
    return vim.system({ "xdg-mime", "query", "default", "application/pdf" }, { text = true }):wait(2000)
  end)
  if not ok or result.code ~= 0 then
    return nil
  end
  local name = vim.trim(result.stdout or "")
  return name ~= "" and name or nil
end

-- The command that opens `file` at `page`: the `pdf_reader` option, or a known reader that the
-- system uses for PDFs and that is installed. Nil when there is none.
---@param file string
---@param page integer
---@param uri string
---@return string[]?
function M.command(file, page, uri)
  local template = require("lsg").config.pdf_reader
  if not template then
    local desktop = (M.default_reader() or ""):lower()
    for _, reader in ipairs(M.readers) do
      if desktop:find(reader[1], 1, true) and vim.fn.executable(reader[2][1]) == 1 then
        template = reader[2]
        break
      end
    end
  end
  if not template then
    return nil
  end
  local fill = { file = file, page = tostring(page), uri = uri }
  return vim.tbl_map(function(arg)
    return (arg:gsub("{(%a+)}", function(key)
      return fill[key]
    end))
  end, template)
end

local function report(err)
  if err then
    vim.notify(err, vim.log.levels.ERROR)
  end
end

-- Opens `url` as Neovim's `gx` does, and a PDF at a page in a reader told the page.
---@param url string
function M.open(url)
  local file, page = M.page_link(url)
  if not file then
    local _, err = vim.ui.open(url)
    return report(err)
  end
  local argv = M.command(file, page, url)
  if argv then
    local ok, err = pcall(vim.system, argv, { detach = true })
    return report(not ok and ("Could not run %s: %s"):format(argv[1], err) or nil)
  end
  local _, err = vim.ui.open(file)
  if err then
    return report(err)
  end
  vim.notify(
    ("Opened %s; the highlight is on page %d"):format(vim.fs.basename(file), page),
    vim.log.levels.INFO
  )
end

-- Whether the LSP position `pos` falls inside `range`, which holds its start and not its end.
local function contains(range, pos)
  local function at_or_after(a, b)
    return a.line > b.line or (a.line == b.line and a.character >= b.character)
  end
  return at_or_after(pos, range.start) and not at_or_after(pos, range["end"])
end

-- The targets of the server's links under the cursor. A link in a highlight's text, such as a link
-- to a file, wins over the highlight's own link to its PDF at a page, which covers the whole line.
-- Neovim's own `gx` turns a `file:` target into a path and drops its `#page=`, so the plugin asks
-- the server itself.
---@return string[]
function M.links_under_cursor()
  local bufnr = vim.api.nvim_get_current_buf()
  local pages, others = {}, {}
  for _, client in ipairs(vim.lsp.get_clients({ bufnr = bufnr, name = "logseq_gardener" })) do
    local params = { textDocument = vim.lsp.util.make_text_document_params(bufnr) }
    local response = client:request_sync("textDocument/documentLink", params, 2000, bufnr)
    local position = vim.lsp.util.make_position_params(0, client.offset_encoding).position
    for _, link in ipairs(response and response.result or {}) do
      if link.target and contains(link.range, position) then
        local list = M.page_link(link.target) and pages or others
        list[#list + 1] = link.target
      end
    end
  end
  return #others > 0 and others or pages
end

-- Opens each link under the cursor, as Neovim's `gx` does, and a PDF highlight at its page.
function M.gx()
  local urls = M.links_under_cursor()
  if #urls == 0 then
    local ok, got = pcall(function()
      return require("vim.ui")._get_urls()
    end)
    urls = ok and type(got) == "table" and got or { vim.fn.expand("<cfile>") }
  end
  for _, url in ipairs(urls) do
    -- As Neovim's own `gx`, which opens a `file:` link by its path.
    if vim.startswith(url, "file://") and not M.page_link(url) then
      url = vim.uri_to_fname(url)
    end
    M.open(url)
  end
end

return M
