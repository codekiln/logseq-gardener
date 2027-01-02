-- The `:Lsg` command and its subcommands. Each runs a command of the buffer's `lsg lsp` client.
local server = require("lsg.server")

local M = {}

-- The buffer's client when it offers `command`, or nil after a warning.
---@param bufnr? integer nil for any running client, for a command that takes no document
---@param command? string
---@return vim.lsp.Client?
local function client_for(bufnr, command)
  local client
  if bufnr then
    client = server.client(bufnr)
  else
    client = vim.lsp.get_clients({ name = server.name })[1]
  end
  if not client then
    vim.notify("lsg lsp is not attached to this buffer. Open a page of a Logseq graph.", vim.log.levels.WARN)
    return nil
  end
  if command and not server.offers(client, command) then
    vim.notify(("The running lsg lacks %s. Update lsg to use this command."):format(command), vim.log.levels.WARN)
    return nil
  end
  return client
end

-- The argument the server takes for the cursor's block, or for every block with a line in the
-- range from line `line1` to line `line2`.
local function block_argument(client, range, line1, line2)
  local argument = vim.lsp.util.make_position_params(0, client.offset_encoding)
  if range and range > 0 then
    -- From the start of the first line to the start of the line after the last one.
    argument.range = {
      start = { line = line1 - 1, character = 0 },
      ["end"] = { line = line2, character = 0 },
    }
    argument.position = nil
  end
  return argument
end

-- Any running `lsg lsp` client, preferring one for the reader's graph over one for the book's
-- copy, which `:Lsg tutorial` opens.
---@return vim.lsp.Client?
local function any_client()
  local clients = vim.lsp.get_clients({ name = server.name })
  local book = vim.fs.normalize(require("lsg.tutorial").copy())
  for _, client in ipairs(clients) do
    if client.root_dir and vim.fs.normalize(client.root_dir) ~= book then
      return client
    end
  end
  return clients[1]
end

---@param day? string today, tomorrow, yesterday, next, previous or a date
---@param client? vim.lsp.Client the graph's client, for a buffer no client is attached to
function M.journal(day, client)
  require("lsg.window").leave_lesson()
  local bufnr = vim.api.nvim_get_current_buf()
  -- A journal of the book's copy is never the one a reader wants.
  client = client or (not require("lsg.window").in_book(bufnr) and server.client(bufnr)) or any_client()
  if not client then
    vim.notify("lsg lsp is not running. Open a page of a Logseq graph first.", vim.log.levels.WARN)
    return
  end
  if not server.offers(client, "lsg.openJournal") then
    vim.notify("The running lsg lacks lsg.openJournal. Update lsg to use this command.", vim.log.levels.WARN)
    return
  end
  client:request("workspace/executeCommand", {
    command = "lsg.openJournal",
    arguments = { day or "today", vim.uri_from_bufnr(bufnr) },
  }, function(err, journal)
    if err then
      vim.notify(err.message, vim.log.levels.WARN)
      return
    end
    -- A journal with no file and no template opens holding one empty bullet, as a new page does.
    if journal and journal.exists == false and (journal.template == nil or journal.template == vim.NIL) then
      vim.schedule(function()
        local buf = vim.uri_to_bufnr(journal.uri)
        vim.fn.bufload(buf)
        require("lsg.outline").seed_bullet(buf)
      end)
    end
  end, bufnr)
end

-- Opens the page `name` names. A page without a file opens as a new buffer at the file Logseq
-- would create, holding one empty bullet, as Logseq saves an empty block.
--
-- In a Logseq graph that sets `:lsg/url-safe-page-names true`, the server opens nothing for a new
-- name that is not URL-safe and answers with a suggested name; this asks which name to use.
---@param client vim.lsp.Client
---@param name string
---@param keep_name? boolean open the typed name even when it is not URL-safe
local function open_page(client, name, keep_name)
  local arguments = { name }
  if keep_name then
    arguments[2] = { keepName = true }
  end
  client:request("workspace/executeCommand", { command = "lsg.openPage", arguments = arguments }, function(err, page)
    if err then
      vim.notify(err.message, vim.log.levels.WARN)
      return
    end
    if page and page.unsafe then
      local choices = {}
      if page.suggestion ~= vim.NIL and page.suggestion then
        table.insert(choices, page.suggestion)
      end
      table.insert(choices, name)
      vim.ui.select(choices, {
        prompt = ("%s is not URL-safe in this Logseq graph. Open which page?"):format(name),
        format_item = function(choice)
          return choice == name and choice .. " (keep the name)" or choice
        end,
      }, function(choice)
        if choice then
          open_page(client, choice, true)
        end
      end)
      return
    end
    if page and not page.exists then
      local buf = vim.uri_to_bufnr(page.uri)
      vim.fn.bufload(buf)
      if vim.api.nvim_buf_line_count(buf) == 1 and vim.api.nvim_buf_get_lines(buf, 0, 1, false)[1] == "" then
        vim.api.nvim_buf_set_lines(buf, 0, -1, false, { "-" })
      end
    end
  end)
end

---@param name? string
---@param garden_client? vim.lsp.Client the client to ask, such as the start screen's garden client
function M.page(name, garden_client)
  require("lsg.window").leave_lesson()
  local bufnr = vim.api.nvim_get_current_buf()
  -- A page name needs no document, so a buffer outside a graph, such as the start screen, uses
  -- a running client.
  local client = garden_client or client_for(server.client(bufnr) and bufnr or nil, "lsg.openPage")
  if not client then
    return
  end
  if name and vim.trim(name) ~= "" then
    open_page(client, name)
  else
    -- With no name, start `:Lsg page ` on the command line, as the `page` key does, where the
    -- command line's completion lists the page names.
    vim.api.nvim_feedkeys(":Lsg page ", "n", false)
  end
end

-- The clients still reading the garden, by id. The server answers nothing until it has read every
-- page, so while a client is listed here `page_names` answers at once with no names.
local reading = {}

-- The server's answer to `lsg.pageNames`: `names` that complete `typed`, and with `bufnr` the
-- `namespace` of that buffer's page, such as `Fruit/` for `Fruit/Apple`. Neovim waits for the
-- answer, since command-line completion asks for its list and waits. When the server takes longer
-- than half a second, as it does while it reads a large garden, the answer is empty, and one
-- notice says why until the server answers again.
---@param typed string
---@param bufnr? integer
---@return { names: string[]?, namespace: string? }
function M.page_names(typed, bufnr)
  local client = server.client(bufnr) or any_client()
  if not client or not server.offers(client, "lsg.pageNames") or reading[client.id] then
    return {}
  end
  local argument = { typed = typed }
  if bufnr then
    argument.textDocument = { uri = vim.uri_from_bufnr(bufnr) }
  end
  local params = { command = "lsg.pageNames", arguments = { argument } }
  local response, err = client:request_sync("workspace/executeCommand", params, 500, bufnr or 0)
  if err == "timeout" then
    reading[client.id] = true
    vim.notify("lsg is still reading the garden. Page names come once it has read every page.", vim.log.levels.INFO)
    -- The server answers in the order it was asked, so this answer comes once it has read the garden.
    client:request("workspace/executeCommand", params, function()
      reading[client.id] = nil
    end, bufnr or 0)
    return {}
  end
  -- Ctrl-C while Neovim waits needs no message.
  if err == "interrupted" then
    return {}
  end
  if not response or response.err then
    vim.notify(response and response.err.message or tostring(err), vim.log.levels.WARN)
    return {}
  end
  return response.result or {}
end

-- Completes the last word of a page name. Neovim replaces only that word, while the server
-- matches the whole name, so each item drops the words before it.
---@param word string
---@param typed string the whole name typed so far
---@return string[]
local function complete_name(word, typed)
  local before = typed:sub(1, #typed - #word)
  local items = {}
  for _, name in ipairs(M.page_names(typed).names or {}) do
    if name:sub(1, #before):lower() == before:lower() then
      table.insert(items, name:sub(#before + 1))
    end
  end
  return items
end

-- The namespace of the buffer's page, such as `Fruit/` for `Fruit/Apple`, or an empty string for
-- a page outside any namespace or a journal. It asks the server nothing: it takes the title that
-- `lsg lsp` gave the top line of the window, and until the server has answered, the title that
-- the page's `title::` or file name gives.
---@param bufnr integer
---@return string
function M.page_namespace(bufnr)
  local title = vim.b[bufnr].lsg_title
  if type(title) ~= "string" then
    if require("lsg.title").is_journal(vim.api.nvim_buf_get_name(bufnr)) then
      return ""
    end
    title = require("lsg.title").page_title(bufnr)
  end
  return title:match("^(.*/)") or ""
end

-- Starts `:Lsg page ` on the command line with the current page's namespace typed.
function M.page_beside()
  require("lsg.window").leave_lesson()
  vim.api.nvim_feedkeys(":Lsg page " .. M.page_namespace(vim.api.nvim_get_current_buf()), "n", false)
end

-- Asks the server for a page's name, parent and children with `lsg.namespace`, and calls
-- `callback` with the answer, or nil for a journal or a name the garden does not know.
---@param client vim.lsp.Client
---@param bufnr integer
---@param argument table `{ textDocument = ... }` or `{ name = ... }`
---@param callback fun(answer: table?)
local function namespace(client, bufnr, argument, callback)
  client:request("workspace/executeCommand", {
    command = "lsg.namespace",
    arguments = { argument },
  }, function(err, answer)
    if err then
      vim.notify(err.message, vim.log.levels.WARN)
      return
    end
    callback(answer ~= vim.NIL and answer or nil)
  end, bufnr)
end

-- Offers the parent and the children of the page `answer` describes, and opens the page picked.
-- A page with no file that has pages under it offers its own parent and children instead, so the
-- reader can walk a namespace with no file without creating one.
---@param client vim.lsp.Client
---@param bufnr integer
---@param answer table?
local function walk(client, bufnr, answer)
  local entries = {}
  if answer and answer.parent and answer.parent ~= vim.NIL then
    entries[#entries + 1] = { page = answer.parent, up = true }
  end
  for _, child in ipairs(answer and answer.children or {}) do
    entries[#entries + 1] = { page = child }
  end
  if #entries == 0 then
    vim.notify("No pages above or under this page", vim.log.levels.INFO)
    return
  end
  vim.ui.select(entries, {
    prompt = answer.name,
    format_item = function(entry)
      local page = entry.page
      local text = entry.up and ("↑ " .. page.name) or page.name
      if not entry.up and (page.under or 0) > 0 then
        text = ("%s (%d under)"):format(text, page.under)
      end
      return page.exists and text or text .. " (no file)"
    end,
  }, function(entry)
    if not entry then
      return
    end
    local page = entry.page
    if page.exists then
      local _, done = require("lsg.window").for_buffer(vim.uri_to_bufnr(page.uri))
      local ok, problem = pcall(vim.cmd.edit, vim.fn.fnameescape(vim.uri_to_fname(page.uri)))
      done()
      if not ok then
        error(problem, 0)
      end
      return
    end
    namespace(client, bufnr, { name = page.name }, function(next_answer)
      local children = next_answer and next_answer.children or {}
      if #children > 0 then
        vim.schedule(function()
          walk(client, bufnr, next_answer)
        end)
      else
        vim.schedule(function()
          M.page(page.name)
        end)
      end
    end)
  end)
end

-- Offers the page's parent and the pages directly under it, as Logseq's Hierarchy shows them.
---@param bufnr? integer
function M.hierarchy(bufnr)
  bufnr = bufnr or vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.namespace")
  if not client then
    return
  end
  namespace(client, bufnr, { textDocument = { uri = vim.uri_from_bufnr(bufnr) } }, function(answer)
    walk(client, bufnr, answer)
  end)
end

-- The mark before a page in `:Lsg graph`: the direction of its link to the current page.
---@param page table
---@return string
function M.graph_entry(page)
  local to = page.to or page.tag
  local arrow = (to and page.from) and "↔" or (to and "→" or "←")
  local text = arrow .. " " .. page.name
  if page.tag then
    text = text .. " (tag)"
  end
  return page.exists and text or text .. " (no file)"
end

-- Offers the pages linked to and from the page, as Logseq's Page graph draws them, and opens the
-- page picked. `journals` adds the journals that link to the page, as Logseq's Show Journals
-- switch does.
---@param journals? boolean
---@param bufnr? integer
function M.graph(journals, bufnr)
  bufnr = bufnr or vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.pageGraph")
  if not client then
    return
  end
  client:request("workspace/executeCommand", {
    command = "lsg.pageGraph",
    arguments = { { textDocument = { uri = vim.uri_from_bufnr(bufnr) }, journals = journals or false } },
  }, function(err, answer)
    if err then
      vim.notify(err.message, vim.log.levels.WARN)
      return
    end
    local pages = answer ~= vim.NIL and answer and answer.pages or {}
    if #pages == 0 then
      vim.notify("No pages link to or from this page", vim.log.levels.INFO)
      return
    end
    vim.ui.select(pages, {
      prompt = answer.name,
      format_item = M.graph_entry,
    }, function(page)
      if not page then
        return
      end
      if page.exists then
        vim.cmd.edit(vim.fn.fnameescape(vim.uri_to_fname(page.uri)))
      else
        M.page(page.name)
      end
    end)
  end, bufnr)
end

-- The buffer that holds the garden's `logseq/config.edn`, when Neovim has it loaded.
---@param client vim.lsp.Client
---@return integer?
local function config_buffer(client)
  local root = client.root_dir or client.config.root_dir
  if not root then
    return nil
  end
  local path = vim.fs.normalize(vim.fs.joinpath(root, "logseq", "config.edn"))
  for _, buf in ipairs(vim.api.nvim_list_bufs()) do
    if vim.api.nvim_buf_is_loaded(buf) and vim.fs.normalize(vim.api.nvim_buf_get_name(buf)) == path then
      return buf
    end
  end
  return nil
end

-- Adds the page to `:favorites` in `logseq/config.edn`, or takes it out, as Logseq's
-- `mod+shift+f` does, and saves the file, as Logseq does. The server plans the edit from the
-- file, so this refuses while `config.edn` has unsaved changes, and first reads the file again
-- into a loaded buffer that another program changed.
---@param bufnr? integer
function M.toggle_favorite(bufnr)
  bufnr = bufnr or vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.toggleFavorite")
  if not client then
    return
  end
  local before = config_buffer(client)
  if before and vim.bo[before].modified then
    vim.notify("Save logseq/config.edn first: it has unsaved changes", vim.log.levels.WARN)
    return
  end
  if before then
    vim.api.nvim_buf_call(before, function()
      vim.cmd("silent edit")
    end)
  end
  client:request("workspace/executeCommand", {
    command = "lsg.toggleFavorite",
    arguments = { { textDocument = { uri = vim.uri_from_bufnr(bufnr) } } },
  }, function(err, answer)
    if err then
      vim.notify(err.message, vim.log.levels.WARN)
      return
    end
    -- The server's edit arrives before its answer, so the buffer holds the edit now.
    local config = config_buffer(client)
    if not (config and vim.bo[config].modified) then
      vim.notify("lsg lsp's edit of logseq/config.edn did not apply; the favorites are unchanged", vim.log.levels.WARN)
      return
    end
    vim.api.nvim_buf_call(config, function()
      vim.cmd("silent update")
    end)
    local message = answer.favorite and "Added %s to favorites" or "Removed %s from favorites"
    vim.notify(message:format(answer.name), vim.log.levels.INFO)
  end, bufnr)
end

-- Logseq 0.10.15's question before it deletes a page, from its `delete-page-dialog`.
M.delete_question = "Are you sure you want to delete this page and its file?"

-- Deletes the page in the buffer, as Logseq's Delete page does: asks Logseq's question, then
-- `lsg lsp` moves the file to `logseq/.recycle/` and takes the page out of the favorites, and
-- this saves `logseq/config.edn`, opens the home page where the buffer showed, as Logseq goes
-- home, and deletes the buffer. Links to the page stay. Refuses a buffer with unsaved changes,
-- as `:bdelete` does. `confirmed` skips the question, for the live view, which asked already.
---@param bufnr? integer
---@param confirmed? boolean
function M.delete_page(bufnr, confirmed)
  bufnr = bufnr or vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.deletePage")
  if not client then
    return
  end
  local file = vim.api.nvim_buf_get_name(bufnr)
  if vim.bo[bufnr].modified then
    vim.notify(("Save or undo the changes to %s first: it has unsaved changes"):format(vim.fn.fnamemodify(file, ":t")), vim.log.levels.WARN)
    return
  end
  local config = config_buffer(client)
  if config and vim.bo[config].modified then
    vim.notify("Save logseq/config.edn first: it has unsaved changes", vim.log.levels.WARN)
    return
  end
  local function delete()
    if config then
      vim.api.nvim_buf_call(config, function()
        vim.cmd("silent edit")
      end)
    end
    client:request("workspace/executeCommand", {
      command = "lsg.deletePage",
      arguments = { { textDocument = { uri = vim.uri_from_bufnr(bufnr) } } },
    }, function(err, answer)
      if err then
        vim.notify(err.message, vim.log.levels.WARN)
        return
      end
      -- The server's edit of the favorites arrives before its answer.
      local after = config_buffer(client)
      if answer.unfavorited and after and vim.bo[after].modified then
        vim.api.nvim_buf_call(after, function()
          vim.cmd("silent update")
        end)
      end
      local function close()
        local home = vim.api.nvim_get_current_buf()
        for _, win in ipairs(vim.fn.win_findbuf(bufnr)) do
          if home ~= bufnr then
            vim.api.nvim_win_set_buf(win, home)
          end
        end
        if vim.api.nvim_buf_is_valid(bufnr) then
          vim.api.nvim_buf_delete(bufnr, { force = true })
        end
        vim.notify(("Deleted %s"):format(answer.name), vim.log.levels.INFO)
      end
      local shown = vim.fn.win_findbuf(bufnr)[1]
      if shown then
        vim.api.nvim_set_current_win(shown)
        require("lsg.home").open(client, close)
      else
        close()
      end
    end, bufnr)
  end
  if confirmed then
    delete()
    return
  end
  vim.ui.select({ "Yes", "Cancel" }, { prompt = M.delete_question }, function(choice)
    if choice == "Yes" then
      delete()
    end
  end)
end

-- A row of `:Lsg favorites`: a favorite page, or the row that adds or removes this page.
---@param item table
---@return string
function M.favorite_entry(item)
  if item.toggle then
    local text = item.favorite and "★ Remove %s from favorites" or "☆ Add %s to favorites"
    return text:format(item.name)
  end
  return item.exists and item.name or item.name .. " (no file)"
end

-- Offers the favorites, as Logseq's left sidebar lists them, and opens the page picked. The first
-- row adds this page to the favorites, or removes it, so `\F` and Enter do what Logseq's
-- `mod+shift+f` does.
---@param bufnr? integer
function M.favorites(bufnr)
  bufnr = bufnr or vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.favorites")
  if not client then
    return
  end
  client:request("workspace/executeCommand", {
    command = "lsg.favorites",
    arguments = { { textDocument = { uri = vim.uri_from_bufnr(bufnr) } } },
  }, function(err, answer)
    if err then
      vim.notify(err.message, vim.log.levels.WARN)
      return
    end
    local items = {}
    if answer.page ~= vim.NIL and answer.page then
      items[1] = { toggle = true, name = answer.page.name, favorite = answer.page.favorite }
    end
    vim.list_extend(items, answer.pages)
    if #items == 0 then
      vim.notify("No favorites: :favorites in logseq/config.edn names no page", vim.log.levels.INFO)
      return
    end
    vim.ui.select(items, { prompt = "Favorites", format_item = M.favorite_entry }, function(item)
      if not item then
        return
      end
      if item.toggle then
        M.toggle_favorite(bufnr)
      elseif item.exists then
        vim.cmd.edit(vim.fn.fnameescape(vim.uri_to_fname(item.uri)))
      else
        M.page(item.name)
      end
    end)
  end, bufnr)
end

-- Copies the page's full title, as `title::` or the file name gives it, to the unnamed register
-- and the system clipboard.
---@param bufnr? integer
function M.name(bufnr)
  bufnr = bufnr or vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.namespace")
  if not client then
    return
  end
  namespace(client, bufnr, { textDocument = { uri = vim.uri_from_bufnr(bufnr) } }, function(answer)
    if not answer or not answer.name then
      vim.notify("This buffer is not a page", vim.log.levels.INFO)
      return
    end
    vim.fn.setreg('"', answer.name, "c")
    pcall(vim.fn.setreg, "+", answer.name, "c")
    vim.notify(("Copied %s"):format(answer.name), vim.log.levels.INFO)
  end)
end

-- Windows runs a command line of at most 32,767 characters, and snacks.nvim's grep picker puts
-- every file on `rg`'s command line. On Windows, `grep_files` searches a longer list of files
-- with `vimgrep` instead. The limit below leaves room for `rg`'s own arguments.
local WINDOWS_COMMAND_LINE = 32000

-- Whether `rg` with `files` on its command line fits what the operating system runs.
---@param files string[]
local function fits_command_line(files)
  if vim.fn.has("win32") == 0 then
    return true
  end
  local length = 0
  for _, file in ipairs(files) do
    length = length + #file + 3
  end
  return length < WINDOWS_COMMAND_LINE
end

-- Searches the files of one namespace for text the reader types: with snacks.nvim, in its grep
-- picker; without it, or when the files would not fit on `rg`'s command line, with `vimgrep`
-- into the quickfix list.
---@param title string
---@param files string[]
local function grep_files(title, files)
  local ok, snacks = pcall(require, "snacks")
  if ok and type(snacks) == "table" and snacks.picker and snacks.picker.grep and fits_command_line(files) then
    snacks.picker.grep({ title = title, dirs = files })
    return
  end
  vim.ui.input({ prompt = title .. ": " }, function(text)
    if not text or text == "" then
      return
    end
    local pattern = "/\\V" .. vim.fn.escape(text, "/\\") .. "/j"
    local escaped = vim.tbl_map(vim.fn.fnameescape, files)
    vim.fn.setqflist({}, " ", { title = title })
    local done = pcall(vim.cmd, "silent noautocmd vimgrep " .. pattern .. " " .. table.concat(escaped, " "))
    if not done then
      vim.notify(("No match for %s"):format(text), vim.log.levels.INFO)
      return
    end
    vim.cmd("copen")
  end)
end

-- Whether `text` is a range of journal dates as `lsg.journalFiles` reads one: a year, a month
-- or a day, written `2026`, `2026-12` or `2026-12-28`, or two of these joined by `..`.
---@param text string
local function is_journal_range(text)
  local function period(part)
    part = vim.trim(part)
    return part:match("^%d%d%d%d$") or part:match("^%d%d%d%d%-%d%d$") or part:match("^%d%d%d%d%-%d%d%-%d%d$")
  end
  local first, last = text:match("^(.-)%.%.(.*)$")
  if first then
    return period(first) ~= nil and period(last) ~= nil
  end
  return period(text) ~= nil
end

-- Searches the files of an answer of `lsg.namespaceFiles` or `lsg.journalFiles`, or says why
-- there is nothing to search.
---@param found table
---@param empty string
local function search_found(found, empty)
  if #found.files == 0 then
    vim.notify(empty:format(found.name), vim.log.levels.INFO)
    return
  end
  grep_files("Search " .. found.name, vim.tbl_map(vim.uri_to_fname, found.files))
end

-- Searches the text of the namespace `name`, or of the current page and every page under it.
-- With `up`, searches the namespace that many levels above the current page instead. A `name`
-- that is a range of journal dates, such as `2026-12`, searches the journals of the range, and
-- on a journal the search covers the journal's month, its year with `up` 1 and every journal
-- with more.
---@param name? string
---@param up? integer
function M.search(name, up)
  local bufnr = vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.namespaceFiles")
  if not client then
    return
  end
  -- `on_error`, when given, answers an error in place of a warning.
  local function request(command, argument, on_found, on_error)
    client:request("workspace/executeCommand", { command = command, arguments = { argument } }, function(err, found)
      if err then
        if on_error then
          on_error()
        else
          vim.notify(err.message, vim.log.levels.WARN)
        end
        return
      end
      on_found(found ~= vim.NIL and found or nil)
    end, bufnr)
  end
  if name and name ~= "" and is_journal_range(name) then
    request("lsg.journalFiles", { range = name }, function(found)
      if not found then
        vim.notify(("%s is not a range of journal dates"):format(name), vim.log.levels.INFO)
        return
      end
      search_found(found, "No journal falls in %s")
    end)
    return
  end
  local argument = { up = up or 0 }
  if name and name ~= "" then
    argument.name = name
  else
    argument.textDocument = { uri = vim.uri_from_bufnr(bufnr) }
  end
  request("lsg.namespaceFiles", argument, function(found)
    if found then
      search_found(found, "No page in %s has a file")
      return
    end
    local function nothing()
      vim.notify("This page has no namespace to search", vim.log.levels.INFO)
    end
    if not argument.textDocument then
      nothing()
      return
    end
    request("lsg.journalFiles", argument, function(journals)
      if not journals then
        nothing()
        return
      end
      search_found(journals, "No journal falls in %s")
    end, nothing)
  end)
end

function M.unlinked()
  local bufnr = vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.unlinkedReferences")
  if not client then
    return
  end
  client:request("workspace/executeCommand", {
    command = "lsg.unlinkedReferences",
    arguments = { vim.uri_from_bufnr(bufnr) },
  }, function(err, result)
    if err or not result then
      return
    end
    if #result == 0 then
      vim.notify("No unlinked references", vim.log.levels.INFO)
      return
    end
    local items = vim.lsp.util.locations_to_items(result, client.offset_encoding)
    vim.fn.setqflist({}, " ", { title = "Unlinked references", items = items })
    vim.cmd("copen")
  end, bufnr)
end

-- Shows `lines` in a floating window that stays until the reader presses `q` or `<Esc>`, the way
-- LazyVim's news window does. With snacks.nvim, as in LazyVim, the window is a `Snacks.win`, so
-- it looks like LazyVim's other windows; without it, a plain floating window.
---@param title string
---@param lines string[]
---@return integer win
local function show_report(title, lines)
  local width = #title + 2
  for _, line in ipairs(lines) do
    width = math.max(width, vim.fn.strdisplaywidth(line) + 2)
  end
  width = math.min(width, math.max(vim.o.columns - 4, 1))
  -- A line longer than the screen wraps, so the window grows by the rows it takes.
  local height = 0
  for _, line in ipairs(lines) do
    height = height + math.max(1, math.ceil(vim.fn.strdisplaywidth(line) / width))
  end
  local snacks = rawget(_G, "Snacks")
  if snacks and snacks.win then
    local win = snacks.win({
      text = lines,
      title = " " .. title .. " ",
      width = width,
      height = height,
      border = "rounded",
      backdrop = false,
      keys = { q = "close", ["<Esc>"] = "close" },
      wo = { wrap = true, spell = false, statuscolumn = " " },
      bo = { modifiable = false },
    })
    return win.win
  end
  local buf = vim.api.nvim_create_buf(false, true)
  vim.api.nvim_buf_set_lines(buf, 0, -1, false, lines)
  vim.bo[buf].modifiable = false
  vim.bo[buf].bufhidden = "wipe"
  local win = vim.api.nvim_open_win(buf, true, {
    relative = "editor",
    width = width,
    height = height,
    row = math.floor((vim.o.lines - height) / 2) - 1,
    col = math.floor((vim.o.columns - width) / 2),
    style = "minimal",
    border = "rounded",
    title = " " .. title .. " ",
    title_pos = "center",
  })
  vim.wo[win].wrap = true
  vim.wo[win].statuscolumn = " "
  for _, key in ipairs({ "q", "<Esc>" }) do
    require("lsg.keymap").set("n", key, "<Cmd>close<CR>", { buffer = buf, nowait = true, desc = "Close" })
  end
  return win
end

-- The lines `:Lsg status` shows. The graph's folder has a line of its own and starts with `~`
-- for the home folder, so its end, the part that tells one graph from another, stays in view.
---@param version string
---@param status table
---@return string[]
function M.status_lines(version, status)
  return {
    "Graph: " .. vim.fn.fnamemodify(status.root, ":~"),
    ("%d pages and %d journals, read in %d ms"):format(
      status.pages or 0,
      status.journals or 0,
      math.floor(status.loadMilliseconds or 0)
    ),
    "lsg " .. version,
  }
end

-- The window of the last `:Lsg status`.
---@type integer?
local status_win

-- Lists every reference and embed of the block with `id` in the quickfix list, as a click on the
-- count at a referenced block's right lists them in Logseq. The block's code lens runs this.
---@param id string
---@param bufnr? integer
function M.block_references(id, bufnr)
  bufnr = bufnr or vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.blockReferences")
  if not client then
    return
  end
  client:request("workspace/executeCommand", {
    command = "lsg.blockReferences",
    arguments = { id },
  }, function(err, result)
    if err then
      vim.notify(("lsg lsp could not list the references: %s"):format(err.message), vim.log.levels.ERROR)
      return
    end
    if not result then
      return
    end
    if #result == 0 then
      vim.notify("No references", vim.log.levels.INFO)
      return
    end
    local items = vim.lsp.util.locations_to_items(result, client.offset_encoding)
    vim.fn.setqflist({}, " ", { title = "References", items = items })
    vim.cmd("copen")
  end, bufnr)
end

-- Run a list command of the server for today and put its items in the quickfix list titled
-- `title`, or say `empty` when it has none.
local function list_in_quickfix(command, title, empty)
  local bufnr = vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, command)
  if not client then
    return
  end
  client:request("workspace/executeCommand", {
    command = command,
    arguments = {},
  }, function(err, result)
    if err then
      vim.notify(err.message, vim.log.levels.WARN)
      return
    end
    if not result or result == vim.NIL or #result == 0 then
      vim.notify(empty, vim.log.levels.INFO)
      return
    end
    local items = vim.tbl_map(function(item)
      -- An item without a place, such as a query lsg can't run, is a line of text.
      if not item.uri then
        return { text = item.text, valid = 0 }
      end
      return {
        filename = vim.uri_to_fname(item.uri),
        lnum = item.range.start.line + 1,
        col = item.range.start.character + 1,
        text = item.text,
      }
    end, result)
    vim.fn.setqflist({}, " ", { title = title, items = items })
    vim.cmd("copen")
  end, bufnr)
end

-- The blocks scheduled or due from today through the days `:scheduled/future-days` looks ahead,
-- as Logseq lists them on today's journal, in the quickfix list.
function M.scheduled()
  list_in_quickfix("lsg.scheduledDeadlines", "Scheduled and deadline", "Nothing scheduled or due in the coming days")
end

-- The results of the default queries that Logseq shows below today's journal, query after query:
-- NOW and NEXT in a new graph. A query lsg can't run is a line of text that says why.
function M.now_next()
  list_in_quickfix("lsg.nowAndNext", "Today's queries", "Today's queries found nothing")
end

function M.status()
  local bufnr = vim.api.nvim_get_current_buf()
  local client = client_for(bufnr)
  if not client then
    return
  end
  client:request("lsg/status", vim.NIL, function(err, status)
    if err or not status then
      vim.notify("lsg/status failed: " .. vim.inspect(err), vim.log.levels.ERROR)
      return
    end
    local version = client.server_info and client.server_info.version or ""
    -- A second `:Lsg status` replaces the first one's window instead of stacking another.
    if status_win and vim.api.nvim_win_is_valid(status_win) then
      vim.api.nvim_win_close(status_win, true)
    end
    status_win = show_report("lsg status", M.status_lines(version, status))
  end, bufnr)
end

-- Copies the reference or the embed of the block at the cursor, as Logseq's "Copy block ref"
-- does. With a line range, copies one for each block of the range, as Logseq's "Copy block refs"
-- and "Copy block embeds" do for a selection: references as `- ((id))` lines, a whole line each,
-- and embeds as `{{embed ((id))}}` lines, with a blank line between them.
---@param embed boolean
---@param range? integer
---@param line1? integer
---@param line2? integer
function M.copy(embed, range, line1, line2)
  local bufnr = vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.blockReference")
  if not client then
    return
  end
  local argument = block_argument(client, range, line1, line2)
  if argument.range then
    argument = { textDocument = argument.textDocument, range = argument.range }
  end
  client:request("workspace/executeCommand", {
    command = "lsg.blockReference",
    arguments = { argument },
  }, function(err, result)
    if err or not result then
      return
    end
    local text = embed and result.embed or result.reference
    local regtype = (argument.range and not embed) and "l" or "c"
    vim.fn.setreg('"', text, regtype)
    pcall(vim.fn.setreg, "+", text, regtype)
    if result.ids then
      local count = #result.ids
      local what = embed and "embed" or "reference"
      vim.notify(("Copied %d block %s%s"):format(count, what, count == 1 and "" or "s"))
    else
      vim.notify("Copied " .. text)
    end
  end, bufnr)
end

-- What `:Lsg replace` takes: the code action's kind and title for each way to replace a block
-- reference, as Logseq's menu on a reference names them.
M.replacements = {
  text = { kind = "refactor.inline", title = "Replace with text" },
  embed = { kind = "refactor.rewrite", title = "Replace with embed" },
}

-- Replaces the block reference under the cursor with the block's text or with an embed, as
-- Logseq's `mod+shift+r` and its menu on a reference do. The server plans the edit as a code
-- action, so every editor gets the same edit.
---@param how? string text or embed
function M.replace(how)
  local replacement = M.replacements[how or ""]
  if not replacement then
    vim.notify("Give text or embed", vim.log.levels.WARN)
    return
  end
  local bufnr = vim.api.nvim_get_current_buf()
  local client = client_for(bufnr)
  if not client then
    return
  end
  local params = vim.lsp.util.make_range_params(0, client.offset_encoding)
  params.context = {
    diagnostics = {},
    only = { replacement.kind },
    triggerKind = vim.lsp.protocol.CodeActionTriggerKind.Invoked,
  }
  client:request("textDocument/codeAction", params, function(err, actions)
    for _, action in ipairs(not err and actions or {}) do
      if action.title == replacement.title and action.edit then
        vim.lsp.util.apply_workspace_edit(action.edit, client.offset_encoding)
        return
      end
    end
    vim.notify("No block reference under the cursor", vim.log.levels.INFO)
  end, bufnr)
end

-- `command` is `lsg.cycleTask` for the next task state, `lsg.toggleTaskDone` for a click on
-- Logseq's checkbox, or `lsg.switchTask` for a click on its marker switch.
local function task_command(command, range, line1, line2)
  local bufnr = vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, command)
  if not client then
    return
  end
  local argument = block_argument(client, range, line1, line2)
  if argument.range then
    argument = { textDocument = argument.textDocument, range = argument.range }
  end
  client:request("workspace/executeCommand", { command = command, arguments = { argument } }, function() end, bufnr)
end

function M.task(range, line1, line2)
  task_command("lsg.cycleTask", range, line1, line2)
end

-- Checks the task under the cursor, or unchecks a DONE one, as a click on Logseq's checkbox does.
function M.done(range, line1, line2)
  task_command("lsg.toggleTaskDone", range, line1, line2)
end

-- Swaps the task under the cursor between TODO and DOING, or LATER and NOW, as a click on
-- Logseq's marker switch does.
function M.switch(range, line1, line2)
  task_command("lsg.switchTask", range, line1, line2)
end

function M.priority(letter, range, line1, line2)
  letter = (letter or ""):upper()
  if not vim.list_contains({ "A", "B", "C" }, letter) then
    vim.notify("Give a priority: A, B or C", vim.log.levels.WARN)
    return
  end
  local bufnr = vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.setPriority")
  if not client then
    return
  end
  local argument = block_argument(client, range, line1, line2)
  argument.priority = letter
  client:request("workspace/executeCommand", { command = "lsg.setPriority", arguments = { argument } }, function() end, bufnr)
end

-- Turns a numbered list on or off for the block at the cursor, or for each block of a line range,
-- as Logseq's `t n` does: when any of the blocks is numbered, each loses its number, and
-- otherwise each gets `logseq.order-list-type:: number`.
function M.number_list(range, line1, line2)
  local bufnr = vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.toggleNumberList")
  if not client then
    return
  end
  local argument = block_argument(client, range, line1, line2)
  client:request("workspace/executeCommand", { command = "lsg.toggleNumberList", arguments = { argument } }, function() end, bufnr)
end

M.headings = { "1", "2", "3", "4", "5", "6", "auto", "none" }

local heading_labels = {
  auto = "Auto: heading:: true, sized by the block's depth",
  none = "None: no heading",
}

-- Sets the heading of the block at the cursor, or of each block of a line range, as Logseq's
-- heading menu does: `1` to `6` write `#` marks, `auto` writes `heading:: true`, and `none` takes
-- the heading away. Without a heading, asks for one with `vim.ui.select`.
---@param heading? string
function M.heading(heading, range, line1, line2)
  local bufnr = vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.setHeading")
  if not client then
    return
  end
  local argument = block_argument(client, range, line1, line2)
  local function set(choice)
    if not choice then
      return
    end
    choice = choice:lower()
    if not vim.list_contains(M.headings, choice) then
      vim.notify("Give a heading: 1 to 6, auto or none", vim.log.levels.WARN)
      return
    end
    argument.heading = choice
    client:request("workspace/executeCommand", { command = "lsg.setHeading", arguments = { argument } }, function() end, bufnr)
  end
  if heading then
    return set(heading)
  end
  vim.ui.select(M.headings, {
    prompt = "Heading",
    format_item = function(item)
      return heading_labels[item] or ("H" .. item)
    end,
  }, set)
end

-- The heading key: in visual mode it takes the selected lines. A count from 1 to 6 sets that
-- level, so `2\H` writes `## `; without one it asks for the heading.
function M.heading_key()
  local count = vim.v.count
  local range, line1, line2 = 0, nil, nil
  if vim.fn.mode():match("^[vV\22]") then
    line1, line2 = vim.fn.line("v"), vim.fn.line(".")
    if line1 > line2 then
      line1, line2 = line2, line1
    end
    range = 2
    vim.cmd("normal! \27")
  end
  local heading = (count >= 1 and count <= 6) and tostring(count) or nil
  M.heading(heading, range, line1, line2)
end

-- Puts `text` after the cursor, as `p` puts text, and leaves the cursor on its last character.
local function put_after_cursor(text)
  local row, col = unpack(vim.api.nvim_win_get_cursor(0))
  local line = vim.api.nvim_get_current_line()
  local at = 0
  if line ~= "" then
    at = col + #vim.fn.matchstr(line:sub(col + 1), ".")
  end
  vim.api.nvim_buf_set_text(0, row - 1, at, row - 1, at, { text })
  vim.api.nvim_win_set_cursor(0, { row, at + #text - 1 })
end

-- Pastes the clipboard's image as Logseq does: saves it where `lsg.assetLink` says, in the
-- graph's `assets/` folder, and puts the link after the cursor.
function M.image()
  local bufnr = vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.assetLink")
  if not client then
    return
  end
  local clipboard = require("lsg.clipboard")
  local tool = clipboard.tool()
  if not tool then
    vim.notify(
      "No clipboard tool found. Install one of " .. table.concat(clipboard.tools, ", ") .. " to paste an image.",
      vim.log.levels.WARN
    )
    return
  end
  if not clipboard.has_image(tool) then
    vim.notify("The clipboard holds no image.", vim.log.levels.WARN)
    return
  end
  client:request("workspace/executeCommand", {
    command = "lsg.assetLink",
    arguments = { { textDocument = { uri = vim.uri_from_bufnr(bufnr) }, fileName = "image.png" } },
  }, function(err, asset)
    if err or not asset then
      vim.notify(err and err.message or "lsg lsp gave no file for the image.", vim.log.levels.WARN)
      return
    end
    local path = vim.uri_to_fname(asset.uri)
    vim.fn.mkdir(vim.fs.dirname(path), "p")
    local failure = clipboard.save(tool, path)
    if failure then
      vim.notify("Could not save the clipboard's image: " .. failure, vim.log.levels.WARN)
      return
    end
    if vim.api.nvim_get_current_buf() == bufnr then
      put_after_cursor(asset.link)
    end
  end, bufnr)
end

-- Copies the file at the absolute path `source` into the graph's `assets/` folder with
-- `lsg.addAsset`, as Logseq's Upload an asset does, and puts the link after the cursor.
---@param source string
function M.add_asset(source)
  local bufnr = vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.addAsset")
  if not client then
    return
  end
  client:request("workspace/executeCommand", {
    command = "lsg.addAsset",
    arguments = { { textDocument = { uri = vim.uri_from_bufnr(bufnr) }, source = source } },
  }, function(err, asset)
    if err or not asset then
      vim.notify(err and err.message or "lsg lsp added no file.", vim.log.levels.WARN)
      return
    end
    if vim.api.nvim_get_current_buf() == bufnr then
      put_after_cursor(asset.link)
    else
      -- The person moved to another buffer while the file was copied: say where it went.
      vim.notify(("Added %s. Its link: %s"):format(asset.path, asset.link))
    end
  end, bufnr)
end

-- `:Lsg asset [path]`: adds the file at `path`, with a leading `~` expanded and made absolute
-- from the current folder. The path is not expanded further, so a name with `[`, `*` or `$` names
-- that file. Without a path, types `:Lsg asset ` on the command line, where file names
-- complete.
---@param path? string
function M.asset(path)
  if not path or vim.trim(path) == "" then
    vim.api.nvim_feedkeys(":Lsg asset ", "n", false)
    return
  end
  local file = vim.fn.fnamemodify((vim.trim(path):gsub("^~/", (vim.env.HOME or "~") .. "/")), ":p")
  -- Completion escapes `[` and other characters as `fnameescape` does; take a backslash out when
  -- the path as written names no file.
  if not vim.uv.fs_stat(file) and file:find("\\") then
    local unescaped = file:gsub("\\(.)", "%1")
    if vim.uv.fs_stat(unescaped) then
      file = unescaped
    end
  end
  M.add_asset(file)
end

-- The `asset` key: types `:Lsg asset ` on the command line, ahead of any keys typed after it.
function M.asset_key()
  vim.api.nvim_feedkeys(":Lsg asset ", "ni", false)
end

-- The absolute path of the existing regular file that pasted `text` names, or nil: a `file://`
-- URI, an absolute path or a path that starts with `~/`, after surrounding spaces and one pair of
-- quotes are removed, as img-clip.nvim's `sanitize_input` removes them. A terminal escapes a
-- space in a dropped path with a backslash, so a path that names no file is tried again with
-- each backslash escape removed. A relative path is text a person means to paste.
---@param text string
---@return string?
function M.dropped_file(text)
  local line = vim.trim(text)
  line = line:match('^"(.*)"$') or line:match("^'(.*)'$") or line
  if #line == 0 or #line > 4096 or line:find("[\r\n]") then
    return nil
  end
  local candidates = {}
  if line:match("^file://") then
    local ok, path = pcall(vim.uri_to_fname, line)
    if ok then
      candidates = { path }
    end
  elseif line:match("^/") or line:match("^~/") or line:match("^%a:[\\/]") then
    local path = line:gsub("^~", vim.env.HOME or "~")
    candidates = { path, (path:gsub("\\(.)", "%1")) }
  end
  for _, path in ipairs(candidates) do
    local stat = vim.uv.fs_stat(path)
    if stat and stat.type == "file" then
      return path
    end
  end
  return nil
end

local days = { "today", "tomorrow", "yesterday", "next", "previous" }

-- Each subcommand: what it runs with the command's arguments, and what completes its argument.
-- Moves the block at the cursor, or each block of a line range, with its children, to the end of
-- the page `name` names, as dragging a bullet onto another page does in Logseq. Both pages change
-- without being saved, as a rename does, and `:wall` saves them. Without a name, types
-- `:Lsg move ` on the command line, keeping the range, where the page names complete.
---@param name? string
function M.move(name, range, line1, line2)
  local bufnr = vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.moveBlocks")
  if not client then
    return
  end
  if not name or vim.trim(name) == "" then
    local lines = (range and range > 0) and ("%d,%d"):format(line1, line2) or ""
    vim.api.nvim_feedkeys(":" .. lines .. "Lsg move ", "n", false)
    return
  end
  local argument = block_argument(client, range, line1, line2)
  argument.page = vim.trim(name)
  client:request("workspace/executeCommand", { command = "lsg.moveBlocks", arguments = { argument } }, function(err)
    -- The server shows its own warning for a refusal; this covers the other errors.
    if err and not err.message:find("moved no block", 1, true) then
      vim.notify(err.message, vim.log.levels.WARN)
    end
  end, bufnr)
end

-- The move key: types `:Lsg move ` on the command line, and `:'<,'>Lsg move ` in visual mode,
-- where `:` adds the selection's range. The keys go before any typed after the key, so a page name
-- typed quickly lands after them.
function M.move_key()
  vim.api.nvim_feedkeys(":Lsg move ", "ni", false)
end

M.subcommands = {
  journal = {
    run = function(args)
      M.journal(args[1])
    end,
    complete = function()
      return days
    end,
  },
  page = {
    run = function(args)
      M.page(table.concat(args, " "))
    end,
  },
  recent = { run = function() require("lsg.recent").pick() end },
  hierarchy = { run = function() M.hierarchy() end },
  graph = {
    run = function(args)
      if args[1] ~= nil and args[1] ~= "journals" then
        vim.notify("Lsg graph: give journals or nothing", vim.log.levels.WARN)
        return
      end
      M.graph(args[1] == "journals")
    end,
    complete = function()
      return { "journals" }
    end,
  },
  favorites = {
    run = function(args)
      if args[1] == "toggle" then
        M.toggle_favorite()
      elseif args[1] == nil then
        M.favorites()
      else
        vim.notify("Lsg favorites: give toggle or nothing", vim.log.levels.WARN)
      end
    end,
    complete = function()
      return { "toggle" }
    end,
  },
  delete = { run = function() M.delete_page() end },
  name = { run = function() M.name() end },
  -- `:Lsg open` opens the page's file in its app, and `:Lsg open folder` shows it in its folder.
  open = {
    run = function(args)
      if args[1] == "folder" then
        require("lsg.files").reveal()
      elseif args[1] == nil then
        require("lsg.files").open()
      else
        vim.notify("Lsg open: give folder or nothing", vim.log.levels.WARN)
      end
    end,
    complete = function()
      return { "folder" }
    end,
  },
  path = { run = function() require("lsg.files").copy_path() end },
  search = {
    run = function(args)
      M.search(table.concat(args, " "))
    end,
  },
  unlinked = { run = function() M.unlinked() end },
  linked = { run = function() require("lsg.linked").open() end },
  blocks = {
    run = function(args)
      require("lsg.blocks").search(table.concat(args, " "))
    end,
  },
  scheduled = { run = function() M.scheduled() end },
  now = { run = function() M.now_next() end },
  journals = { run = function() require("lsg.journals").open() end },
  home = { run = function() require("lsg.home").open() end },
  status = { run = function() M.status() end },
  preview = { run = function() require("lsg.preview").open() end },
  live = { run = function() require("lsg.live").open() end },
  ref = {
    run = function(_, opts)
      M.copy(false, opts.range, opts.line1, opts.line2)
    end,
  },
  embed = {
    run = function(_, opts)
      M.copy(true, opts.range, opts.line1, opts.line2)
    end,
  },
  replace = {
    run = function(args)
      M.replace(args[1])
    end,
    complete = function()
      return { "text", "embed" }
    end,
  },
  image = { run = function() M.image() end },
  asset = {
    run = function(args)
      M.asset(table.concat(args, " "))
    end,
    complete = function(arg_lead)
      return vim.tbl_map(vim.fn.fnameescape, vim.fn.getcompletion(arg_lead, "file"))
    end,
  },
  split = { run = function() require("lsg.link").split() end },
  link = {
    run = function(_, opts)
      if client_for(vim.api.nvim_get_current_buf()) then
        require("lsg.link").from_selection(opts.range, opts.line1, opts.line2)
      end
    end,
  },
  bold = {
    run = function(_, opts)
      if client_for(vim.api.nvim_get_current_buf()) then
        require("lsg.markup").format("bold", opts.range, opts.line1, opts.line2)
      end
    end,
  },
  italic = {
    run = function(_, opts)
      if client_for(vim.api.nvim_get_current_buf()) then
        require("lsg.markup").format("italic", opts.range, opts.line1, opts.line2)
      end
    end,
  },
  highlight = {
    run = function(_, opts)
      if client_for(vim.api.nvim_get_current_buf()) then
        require("lsg.markup").format("highlight", opts.range, opts.line1, opts.line2)
      end
    end,
  },
  strike = {
    run = function(_, opts)
      if client_for(vim.api.nvim_get_current_buf()) then
        require("lsg.markup").format("strike", opts.range, opts.line1, opts.line2)
      end
    end,
  },
  task = {
    run = function(_, opts)
      M.task(opts.range, opts.line1, opts.line2)
    end,
  },
  done = {
    run = function(_, opts)
      M.done(opts.range, opts.line1, opts.line2)
    end,
  },
  switch = {
    run = function(_, opts)
      M.switch(opts.range, opts.line1, opts.line2)
    end,
  },
  cards = {
    run = function(args)
      require("lsg.cards").open(table.concat(args, " "))
    end,
    complete = function()
      return require("lsg.cards").complete()
    end,
  },
  heading = {
    run = function(args, opts)
      M.heading(args[1], opts.range, opts.line1, opts.line2)
    end,
    complete = function()
      return M.headings
    end,
  },
  zoom = {
    run = function(args)
      if args[1] == "out" then
        require("lsg.zoom").zoom_out()
      elseif args[1] == nil or args[1] == "in" then
        require("lsg.zoom").zoom_in()
      else
        vim.notify("Lsg zoom: give in or out", vim.log.levels.WARN)
      end
    end,
    complete = function()
      return { "in", "out" }
    end,
  },
  tutorial = {
    run = function(args, opts)
      require("lsg.tutorial").open(args[1], opts.mods, opts.smods)
    end,
    complete = function()
      return require("lsg.tutorial").lessons()
    end,
  },
  move = {
    run = function(args, opts)
      M.move(table.concat(args, " "), opts.range, opts.line1, opts.line2)
    end,
  },
  -- `:Lsg query table`, `:Lsg query sort [column]` and `:Lsg query properties [column]` change the
  -- table of the query whose block holds the cursor, and `:Lsg query edit` opens its results for
  -- editing.
  query = {
    run = function(args)
      local query = require("lsg.query")
      if args[1] == "edit" then
        require("lsg.query_edit").open()
      elseif args[1] == "table" then
        query.switch_table()
      elseif args[1] == "sort" then
        query.sort(args[2])
      elseif args[1] == "properties" then
        query.properties(args[2])
      else
        vim.notify("Lsg query: give edit, table, sort or properties", vim.log.levels.WARN)
      end
    end,
    -- After `sort` or `properties`, the columns of the query at the cursor.
    complete = function(_, words)
      if words and #words >= 3 and (words[2] == "sort" or words[2] == "properties") then
        return require("lsg.query").column_names(words[2] == "properties")
      end
      return { "edit", "table", "sort", "properties" }
    end,
  },
  number = {
    run = function(_, opts)
      M.number_list(opts.range, opts.line1, opts.line2)
    end,
  },
  -- `:Lsg resize +`, `-` or `=`, or a width in pixels, for the image under the cursor.
  resize = {
    run = function(args)
      require("lsg.image").resize(args[1] or "", tonumber(args[2]))
    end,
    complete = function()
      return { "+", "-", "=" }
    end,
  },
  priority = {
    run = function(args, opts)
      M.priority(args[1], opts.range, opts.line1, opts.line2)
    end,
    complete = function()
      return { "A", "B", "C" }
    end,
  },
  -- `:Lsg episode` plays a podcast episode from the cursor's line; `pause` and `stop` control
  -- the player. The `podcast-episode` plugin's Neovim part does the work.
  episode = {
    run = function(args)
      local episode = require("lsg.plugins.podcast_episode")
      if args[1] == nil then
        if client_for(vim.api.nvim_get_current_buf(), "lsg.podcastEpisode") then
          episode.play()
        end
      elseif args[1] == "pause" then
        episode.pause()
      elseif args[1] == "stop" then
        episode.stop()
      else
        vim.notify("Lsg episode takes pause, stop or no argument", vim.log.levels.WARN)
      end
    end,
    complete = function()
      return { "pause", "stop" }
    end,
  },
}

M.order = { "journal", "journals", "home", "page", "recent", "hierarchy", "graph", "favorites", "delete", "search", "blocks", "linked", "unlinked", "scheduled", "now", "status", "ref", "embed", "replace", "task", "done", "switch", "priority", "heading", "number", "query", "split", "link", "bold", "italic", "highlight", "strike", "image", "resize", "asset", "cards", "preview", "live", "zoom", "name", "path", "open", "move", "episode", "tutorial" }

-- Runs `:Lsg`.
function M.run(opts)
  local name = opts.fargs[1]
  local sub = name and M.subcommands[name]
  if not sub then
    vim.notify("Lsg: give one of " .. table.concat(M.order, ", "), vim.log.levels.WARN)
    return
  end
  sub.run(vim.list_slice(opts.fargs, 2), opts)
end

-- Completes `:Lsg`. Neovim replaces only the text before the cursor, so when a pairing plugin
-- such as LazyVim's mini.pairs has already closed `[[` after the cursor, each item drops its own
-- closing `]]`, and `:Lsg cards [[La` completes to `[[LazyVim]]`, not `[[LazyVim]]]]`.
---@param arg_lead string
---@param cmdline string
---@param cursor? integer the byte position of the cursor in `cmdline`
function M.complete(arg_lead, cmdline, cursor)
  local items = M.complete_items(arg_lead, cmdline:sub(1, cursor or #cmdline))
  if cursor and vim.startswith(cmdline:sub(cursor + 1), "]]") then
    items = vim.tbl_map(function(item)
      return (item:gsub("%]%]$", ""))
    end, items)
  end
  return items
end

-- The items that complete `:Lsg` with the cursor at the end of `cmdline`.
---@param arg_lead string
---@param cmdline string
---@return string[]
function M.complete_items(arg_lead, cmdline)
  -- A modifier such as `:vertical` can come before `Lsg`.
  local words = vim.split(cmdline:gsub("^.-%f[%w]Lsg!?%s*", ""), "%s+")
  if #words <= 1 then
    return vim.tbl_filter(function(name)
      return vim.startswith(name, arg_lead)
    end, M.order)
  end
  if words[1] == "page" or words[1] == "search" or words[1] == "move" then
    return complete_name(arg_lead, cmdline:match("^.-%f[%w]Lsg!?%s+%a+%s+(.*)$") or "")
  end
  local sub = M.subcommands[words[1]]
  if not sub or not sub.complete then
    return {}
  end
  return vim.tbl_filter(function(item)
    return vim.startswith(item:lower(), arg_lead:lower())
  end, sub.complete(arg_lead, words))
end

return M
