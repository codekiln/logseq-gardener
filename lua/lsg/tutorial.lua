-- `:Lsg tutorial`: opens the LazyVim Logseq book from a copy of the plugin's documentation graph.
--
-- The plugin's own folder is a Git checkout that lazy.nvim updates, and lazy.nvim refuses to
-- update a checkout with local changes. A fold or a flashcard score writes to a page, so the book
-- opens from a copy in Neovim's data folder instead. Beside the copy, a second folder keeps each
-- file as the plugin last shipped it, so an update can merge the new release into the reader's
-- copy with `git merge-file`, keeping what the reader changed.
local M = {}

-- The book's pages, by file name: the front page, and the prefix of each lesson's file.
M.book = "lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers"

-- The plugin's documentation graph: `logseq-gardener-docs/` beside this file's `lua/` folder.
-- Found from this file's path, so it works with any plugin manager.
---@return string
function M.source()
  local file = debug.getinfo(1, "S").source:gsub("^@", "")
  local root = vim.fs.dirname(vim.fs.dirname(vim.fs.dirname(vim.fs.normalize(file))))
  return root .. "/logseq-gardener-docs"
end

-- The reader's copy of the documentation graph.
---@return string
function M.copy()
  return vim.fs.joinpath(vim.fn.stdpath("data"), "lsg", "docs")
end

-- Each file as the plugin last shipped it, to merge a new release into the copy.
---@return string
function M.release()
  return vim.fs.joinpath(vim.fn.stdpath("data"), "lsg", "docs-release")
end

---@param path string
---@return string?
local function read(path)
  local file = io.open(path, "rb")
  if not file then
    return nil
  end
  local text = file:read("*a")
  file:close()
  return text
end

---@param path string
---@param text string
local function write(path, text)
  vim.fn.mkdir(vim.fs.dirname(path), "p")
  local file = assert(io.open(path, "wb"))
  file:write(text)
  file:close()
end

-- The path of each file under `dir`, relative to it.
---@param dir string
---@return string[]
local function files(dir)
  local found = {}
  if not vim.uv.fs_stat(dir) then
    return found
  end
  for name, kind in vim.fs.dir(dir, { depth = math.huge }) do
    if kind == "file" then
      table.insert(found, name)
    end
  end
  return found
end

-- Merges the release's change into the reader's file `ours`, with `base` the last release's text
-- and `theirs` the new one's. Where both changed the same lines, the release's lines win.
-- Returns whether the merge worked.
---@param ours string
---@param base string
---@param theirs string
---@return boolean
local function merge(ours, base, theirs)
  if vim.fn.executable("git") == 0 then
    return false
  end
  local dir = vim.fn.tempname()
  vim.fn.mkdir(dir, "p")
  write(dir .. "/base", base)
  write(dir .. "/theirs", theirs)
  local result = vim.system({ "git", "merge-file", "--theirs", ours, dir .. "/base", dir .. "/theirs" }):wait()
  vim.fn.delete(dir, "rf")
  return result.code == 0
end

-- Whether a buffer holds `path` with changes not yet saved, which a write would put at risk.
---@param path string
local function unsaved(path)
  local buf = vim.fn.bufnr(path)
  return buf > 0 and vim.api.nvim_buf_is_loaded(buf) and vim.bo[buf].modified
end

-- Brings the copy up to the plugin's documentation graph `source`. Returns how many files the
-- reader changed that the release could not merge, which then took the release's text.
--
-- A file with unsaved changes in a buffer is left for the next run. A file the reader made before
-- the release shipped one with the same name, such as a journal, keeps the reader's text. A file
-- missing from the copy comes back from the release.
---@param source string
---@param copy string
---@param release string
---@return integer
function M.sync(source, copy, release)
  local lost = 0
  local shipped = {}
  for _, name in ipairs(files(source)) do
    shipped[name] = true
    local path = copy .. "/" .. name
    if not unsaved(path) then
      local theirs = read(source .. "/" .. name)
      local base = read(release .. "/" .. name)
      local ours = read(path)
      if ours == nil then
        write(path, theirs)
      elseif theirs ~= base and ours ~= base and ours ~= theirs then
        if base ~= nil and not merge(path, base, theirs) then
          write(path, theirs)
          lost = lost + 1
        end
      elseif theirs ~= base then
        write(path, theirs)
      end
      if theirs ~= base then
        write(release .. "/" .. name, theirs)
      end
    end
  end
  for _, name in ipairs(files(release)) do
    if not shipped[name] then
      local path = copy .. "/" .. name
      if read(path) == read(release .. "/" .. name) and not unsaved(path) then
        os.remove(path)
      end
      os.remove(release .. "/" .. name)
    end
  end
  -- Buffers that show a file the sync rewrote load the new text.
  vim.cmd("silent! checktime")
  return lost
end

-- The number of each lesson the plugin ships, such as `05`, in order.
---@return string[]
function M.lessons()
  local numbers = {}
  local prefix = M.book .. "___"
  local pages = M.source() .. "/pages"
  if not vim.uv.fs_stat(pages) then
    return numbers
  end
  for name in vim.fs.dir(pages) do
    if vim.startswith(name, prefix) then
      local number = name:sub(#prefix + 1):match("^(%d+)%-")
      if number then
        table.insert(numbers, number)
      end
    end
  end
  table.sort(numbers)
  return numbers
end

-- The copy's page for `lesson`, or the front page with none.
---@param lesson? string
---@return string?
local function page(lesson)
  local pages = M.copy() .. "/pages/"
  if not lesson or lesson == "" then
    return pages .. M.book .. ".md"
  end
  local prefix = M.book .. "___" .. lesson .. "-"
  for name in vim.fs.dir(pages) do
    if vim.startswith(name, prefix) then
      return pages .. name
    end
  end
end

-- Opens the book's front page, or `lesson`, from the reader's copy. `mods`, such as `vertical`,
-- open it in a new window, as `:split` with those modifiers does; without them, the page replaces
-- the current buffer.
---@param lesson? string a lesson's number, such as `05`
---@param mods? string the command's modifiers, as `opts.mods` gives them
---@param smods? table the same modifiers, as `opts.smods` gives them
function M.open(lesson, mods, smods)
  local source = M.source()
  if not vim.uv.fs_stat(source .. "/logseq/config.edn") then
    vim.notify("The plugin has no logseq-gardener-docs folder at " .. source, vim.log.levels.ERROR)
    return
  end
  -- A reader who deleted the copy gets a fresh one.
  if not vim.uv.fs_stat(M.copy()) then
    vim.fn.delete(M.release(), "rf")
  end
  local lost = M.sync(source, M.copy(), M.release())
  if lost > 0 then
    vim.notify(
      ("%d %s you changed in the book now hold the new release's text, because your changes could not be merged."):format(
        lost,
        lost == 1 and "file" or "files"
      ),
      vim.log.levels.WARN
    )
  end
  local path = page(lesson)
  if not path then
    vim.notify(("The book has no lesson %s. Give one of %s"):format(lesson, table.concat(M.lessons(), ", ")), vim.log.levels.WARN)
    return
  end
  -- A modifier that places a window, such as `:vertical` or `:tab`, opens a new one; any other,
  -- such as `:silent`, applies to `:edit`.
  smods = smods or {}
  local split = smods.vertical or smods.horizontal or (smods.tab or -1) ~= -1 or (smods.split or "") ~= ""
  local done = function() end
  if not split then
    done = select(2, require("lsg.window").for_buffer(vim.fn.bufadd(path)))
  end
  local command = (split and "split " or "edit ") .. vim.fn.fnameescape(path)
  local ok, problem = pcall(vim.cmd, ((mods and mods ~= "") and (mods .. " ") or "") .. command)
  done()
  if not ok then
    error(problem, 0)
  end
end

return M
