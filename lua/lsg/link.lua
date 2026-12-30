-- The Logseq link under the cursor: the `ir` and `ar` text objects, the key that copies the link
-- as a reference, and the menu of what can be done with the link. The server finds the link, so
-- these see the same `[[Page]]`, `#tag`, `#[[Page]]`, `((block ref))` and page-valued property as
-- go to definition, references and rename do, as well as `[label]([[Page]])`, a block's own `id::`
-- value, a property key and the date of a `SCHEDULED:` or `DEADLINE:` line.
local server = require("lsg.server")

local M = {}

-- A block id, as Logseq writes it in `id::` and `((id))`.
local UUID = "^%x+%-%x+%-%x+%-%x+%-%x+$"

-- How long to wait for the server to find the link, in milliseconds. A text object has to answer
-- before the operator runs, so lsg asks the server and waits.
local TIMEOUT = 1000

-- The link under the cursor in the current window: its line (1-based), the byte column where it
-- starts (0-based), the byte column after its end, its text, and whether it is a block's own
-- `id::` value. Nil when the cursor is on no
-- link. lsg asks the server for `textDocument/documentHighlight`, which lists each place in the
-- buffer that names what the cursor names, and takes the shortest place that holds the cursor,
-- so in `[[Fruit [[Apple]]]]` the cursor on `Apple` finds `[[Apple]]`.
function M.at_cursor()
  local bufnr = vim.api.nvim_get_current_buf()
  local client = server.client(bufnr)
  if not client then
    return nil
  end
  local params = vim.lsp.util.make_position_params(0, client.offset_encoding)
  local answer = client:request_sync("textDocument/documentHighlight", params, TIMEOUT, bufnr)
  if not answer or answer.err or type(answer.result) ~= "table" then
    return nil
  end
  local row, col = unpack(vim.api.nvim_win_get_cursor(0))
  local line = vim.api.nvim_buf_get_lines(bufnr, row - 1, row, false)[1] or ""
  local found
  for _, highlight in ipairs(answer.result) do
    local range = highlight.range
    if range.start.line == row - 1 and range["end"].line == row - 1 then
      local first = vim.str_byteindex(line, client.offset_encoding, range.start.character, false)
      local last = vim.str_byteindex(line, client.offset_encoding, range["end"].character, false)
      if first <= col and col < last and (not found or last - first < found.last - found.first) then
        found = { row = row, first = first, last = last, text = line:sub(first + 1, last), kind = highlight.kind }
      end
    end
  end
  if not found then
    return nil
  end
  -- The server names the whole `{{embed ((id))}}`, `{{embed [[Page]]}}`, `[label]([[Page]])` or
  -- `[label](((id)))`; the link is the reference inside it.
  local inside = found.text:match("^{{embed%s+(.-)%s*}}$") or found.text:match("^%[.-%]%((.+)%)$")
  if inside and (inside:match("^%(%(.*%)%)$") or inside:match("^%[%[.*%]%]$")) then
    local at = found.text:find(inside, 1, true)
    found.first = found.first + at - 1
    found.last = found.first + #inside
    found.text = inside
  end
  -- A block's own `id::` value: the server marks it as the block's declaration (kind 3, Write).
  found.block_id = found.text:match(UUID) ~= nil
    and (found.kind == vim.lsp.protocol.DocumentHighlightKind.Write or line:match("^%s*id::%s") ~= nil)
  -- A property key, such as `due_date` in `due_date:: …`. Logseq makes the key's page with `-`
  -- for `_`, so `due_date` names the page `due-date`.
  found.property_key = line:sub(found.last + 1, found.last + 2) == "::"
  return found
end

-- The part of a link inside its brackets or after its `#`: the page name of `[[Page]]`, `#tag`
-- and `#[[Page]]`, and the id of `((block ref))`. Returns the bytes to skip at each end.
local function inner_margins(text)
  if text:match("^#%[%[.*%]%]$") then
    return 3, 2
  elseif text:match("^%[%[.*%]%]$") or text:match("^%(%(.*%)%)$") then
    return 2, 2
  elseif text:match("^#") then
    return 1, 0
  end
  return 0, 0
end

-- Whether the link names a block: a block reference or a block's own `id::` value.
local function is_block(link)
  return link.block_id or link.text:match("^%(%(.*%)%)$") ~= nil
end

-- The reference to paste elsewhere for the link: `((id))` for a block reference or a block's own
-- `id::` value, and `[[Page]]` for a page however the buffer names it. A planning date such as
-- `<2026-12-20 Sun>` has no reference of its own, so it gives nil.
function M.reference(link)
  local text = link.text
  if link.block_id then
    return "((" .. text .. "))"
  elseif text:match("^%(%(.*%)%)$") or text:match("^%[%[.*%]%]$") then
    return text
  elseif link.property_key then
    return "[[" .. (text:gsub("_", "-")) .. "]]"
  elseif text:match("^<") then
    return nil
  end
  local first, last = inner_margins(text)
  return "[[" .. text:sub(first + 1, #text - last) .. "]]"
end

-- Select from byte column `first` on line `row` to the byte before column `last` on line
-- `last_row`, in characterwise visual mode, leaving any visual mode the window is in first.
local function select_span(row, first, last_row, last)
  if vim.api.nvim_get_mode().mode:match("^[vV\22]") then
    vim.cmd("normal! \27")
  end
  vim.api.nvim_win_set_cursor(0, { row, first })
  vim.cmd("normal! v")
  if last_row == row then
    last = math.max(last - 1, first)
  else
    last = math.max(last - 1, 0)
  end
  vim.api.nvim_win_set_cursor(0, { last_row, last })
end

-- Select the link under the cursor in visual mode, the whole link for `ar` and the part inside
-- its brackets for `ir`. With no link under the cursor, end the operator or the visual mode and
-- say so, as Neovim's own `i(` ends them when the cursor is in no parentheses.
---@param around boolean
function M.select(around)
  local link = M.at_cursor()
  if not link then
    vim.notify("No Logseq link under the cursor", vim.log.levels.INFO)
    vim.cmd("normal! \27")
    return
  end
  local first, last = link.first, link.last
  if not around then
    local skip_start, skip_end = inner_margins(link.text)
    first, last = first + skip_start, last - skip_end
  end
  select_span(link.row, first, link.row, last)
end

-- Copy the link under the cursor as a reference, to the unnamed register and the clipboard, as
-- `:Lsg ref` copies a block's reference.
function M.copy()
  local link = M.at_cursor()
  local text = link and M.reference(link)
  if not text then
    vim.notify("No Logseq link under the cursor", vim.log.levels.INFO)
    return
  end
  vim.fn.setreg('"', text)
  pcall(vim.fn.setreg, "+", text)
  vim.notify("Copied " .. text)
end

-- The code actions the server offers on the link, such as creating the page it names when the page
-- has no file.
local function code_actions(client, bufnr, link)
  local params = vim.lsp.util.make_range_params(0, client.offset_encoding)
  params.context = { diagnostics = {}, triggerKind = vim.lsp.protocol.CodeActionTriggerKind.Invoked }
  local answer = client:request_sync("textDocument/codeAction", params, TIMEOUT, bufnr)
  local titles = {}
  if answer and not answer.err and type(answer.result) == "table" then
    for _, action in ipairs(answer.result) do
      if action.title then
        titles[#titles + 1] = action.title
      end
    end
  end
  return titles
end

-- The keys that run each LSP request: LazyVim's when LazyVim is loaded, and Neovim's own
-- defaults otherwise (`:help lsp-defaults`), so the menu shows a key the person can press.
local function lsp_keys()
  if _G.LazyVim ~= nil then
    return { definition = "gd", references = "gr", hover = "K", rename = "<leader>cr", code_action = "<leader>ca" }
  end
  return { definition = "CTRL-]", references = "grr", hover = "K", rename = "grn", code_action = "gra" }
end

-- The key the person set for an action, as they would type it, and none when it is unset.
local function typed_key(action)
  local key = require("lsg").config.keys[action]
  return key
      and (key:gsub("^<[Ll]ocal[Ll]eader>", function()
        return vim.g.maplocalleader or "\\"
      end))
    or ""
end

-- Show what can be done with the link under the cursor, each entry with the key that does it
-- directly, so the menu also helps a person learn those keys. Each entry runs a request the
-- server already answers.
function M.menu()
  local bufnr = vim.api.nvim_get_current_buf()
  local client = server.client(bufnr)
  local link = client and M.at_cursor()
  if not link then
    vim.notify("No Logseq link under the cursor", vim.log.levels.INFO)
    return
  end
  local block = is_block(link)
  local keys = lsp_keys()
  local entries = {
    { "Open the " .. (block and "block" or "page"), keys.definition, M.open },
    { "Open it in a split beside this page", typed_key("link_split"), M.split },
    { "List its references", keys.references, vim.lsp.buf.references },
    { "Show its hover" .. (block and "" or " and hierarchy"), keys.hover, vim.lsp.buf.hover },
  }
  if not block then
    entries[#entries + 1] = { "Rename the page", keys.rename, vim.lsp.buf.rename }
  end
  if M.reference(link) then
    entries[#entries + 1] = { "Copy its reference", typed_key("copy_link"), M.copy }
  end
  -- The code actions that have a key of their own show that key.
  local action_keys = {
    ["Replace with text"] = typed_key("replace_text"),
    ["Replace with embed"] = typed_key("replace_embed"),
  }
  for _, title in ipairs(code_actions(client, bufnr, link)) do
    local own = action_keys[title]
    entries[#entries + 1] = {
      title,
      own and own ~= "" and own or keys.code_action,
      function()
        vim.lsp.buf.code_action({
          apply = true,
          filter = function(action)
            return action.title == title
          end,
        })
      end,
    }
  end
  vim.ui.select(entries, {
    prompt = link.text,
    format_item = function(entry)
      return ("%s  %s"):format(entry[1], entry[2])
    end,
  }, function(entry)
    if entry then
      entry[3]()
    end
  end)
end

-- Open the page or block of the link that was clicked, as go to definition does, so `Ctrl-o`
-- comes back. Set on the release of the left mouse button in normal mode: by then the press has
-- put the cursor where the click landed, and a drag has started visual mode, so dragging across a
-- link still selects text. A click on plain text, past the end of a line, or on a block's own
-- `id::` value only places the cursor. From a window with 'winfixbuf' the page opens in another window.
function M.click()
  local mouse = vim.fn.getmousepos()
  local win = vim.api.nvim_get_current_win()
  if mouse.winid ~= win or mouse.line == 0 then
    return
  end
  local row = vim.api.nvim_win_get_cursor(win)[1]
  local text = vim.api.nvim_buf_get_lines(0, mouse.line - 1, mouse.line, false)[1] or ""
  if row ~= mouse.line or mouse.column > #text then
    return
  end
  local link = server.client(0) and M.at_cursor()
  if link and not link.block_id then
    M.open()
  end
end

-- The client and the target of the Logseq link under the cursor, as go to definition finds it.
-- Nothing, after a message, with no link under the cursor or when the server finds no target.
---@return vim.lsp.Client?, table?
local function definition()
  local bufnr = vim.api.nvim_get_current_buf()
  local client = server.client(bufnr)
  local link = client and M.at_cursor()
  if not link then
    vim.notify("No Logseq link under the cursor", vim.log.levels.INFO)
    return
  end
  local params = vim.lsp.util.make_position_params(0, client.offset_encoding)
  local answer = client:request_sync("textDocument/definition", params, TIMEOUT, bufnr)
  local result = answer and not answer.err and answer.result
  if type(result) == "table" and result.uri == nil and result.targetUri == nil then
    result = result[1]
  end
  if type(result) ~= "table" then
    vim.notify("lsg lsp found nothing for " .. link.text, vim.log.levels.INFO)
    return
  end
  return client, result
end

-- Open the page or block of the link under the cursor, as go to definition does. From a window
-- with 'winfixbuf', where go to definition stops with E1513, it opens in another window, as
-- `lsg.window` chooses.
function M.open()
  if not vim.wo.winfixbuf then
    vim.lsp.buf.definition()
    return
  end
  local client, result = definition()
  if not result then
    return
  end
  local _, done = require("lsg.window").for_buffer(vim.uri_to_bufnr(result.uri or result.targetUri))
  local ok, problem = pcall(vim.lsp.util.show_document, result, client.offset_encoding, { focus = true })
  done()
  if not ok then
    error(problem, 0)
  end
end

-- Open the page or block of the link under the cursor in a new window to the right, where Logseq's
-- right sidebar sits, and leave the cursor there. A page with no file opens as a new buffer, as go
-- to definition opens it, where `Ctrl-w ]` stops with E429. With no link under the cursor, or when
-- the server finds no target, no window opens.
function M.split()
  local client, result = definition()
  if not result then
    return
  end
  -- The jump list of the new window starts with this place, so `Ctrl-o` there comes back to it.
  local origin = vim.api.nvim_get_current_win()
  vim.cmd("rightbelow vsplit")
  local split = vim.api.nvim_get_current_win()
  vim.lsp.util.show_document(result, client.offset_encoding, { focus = true })
  -- When the split closes, this window gets its width back. With LazyVim's `splitkeep=screen`,
  -- Neovim rewraps the long lines and can move this window's cursor away from the link. Put the
  -- cursor back where it was just before the split closed, as the cursor comes back to this window.
  vim.api.nvim_create_autocmd("WinClosed", {
    pattern = tostring(split),
    once = true,
    callback = function()
      if not vim.api.nvim_win_is_valid(origin) then
        return
      end
      local buf = vim.api.nvim_win_get_buf(origin)
      local cursor = vim.api.nvim_win_get_cursor(origin)
      local enter = vim.api.nvim_create_autocmd("WinEnter", {
        once = true,
        callback = function()
          if vim.api.nvim_get_current_win() == origin and vim.api.nvim_win_get_buf(origin) == buf then
            pcall(vim.api.nvim_win_set_cursor, origin, cursor)
          end
        end,
      })
      -- When the split closes from another window, the cursor doesn't come back here.
      vim.schedule(function()
        pcall(vim.api.nvim_del_autocmd, enter)
      end)
    end,
  })
end

-- Open the link that was Shift-clicked in a split, as Logseq's Shift-click opens it in the right
-- sidebar. The mapping's `<LeftMouse>` has already put the cursor where the click landed. A
-- Shift-click on plain text or past the end of a line only places the cursor.
function M.shift_click()
  local mouse = vim.fn.getmousepos()
  local win = vim.api.nvim_get_current_win()
  if mouse.winid ~= win or mouse.line == 0 then
    return
  end
  local text = vim.api.nvim_buf_get_lines(0, mouse.line - 1, mouse.line, false)[1] or ""
  if vim.api.nvim_win_get_cursor(win)[1] ~= mouse.line or mouse.column > #text then
    return
  end
  if server.client(0) and M.at_cursor() then
    M.split()
  end
end

-- The Logseq links in the buffer, in order, as `lsg.links` lists them: each with its first line
-- (1-based) and byte column, and the line and byte column after its end. Nil when the server
-- doesn't answer.
local function links(client, bufnr)
  local answer = client:request_sync("workspace/executeCommand", {
    command = "lsg.links",
    arguments = { vim.uri_from_bufnr(bufnr) },
  }, TIMEOUT, bufnr)
  if not answer or answer.err or type(answer.result) ~= "table" then
    return nil
  end
  local function byte(line, character)
    local text = vim.api.nvim_buf_get_lines(bufnr, line, line + 1, false)[1] or ""
    return vim.str_byteindex(text, client.offset_encoding, character, false)
  end
  local found = {}
  for _, range in ipairs(answer.result) do
    local s, e = range.start, range["end"]
    found[#found + 1] = {
      row = s.line + 1,
      first = byte(s.line, s.character),
      last_row = e.line + 1,
      last = byte(e.line, e.character),
    }
  end
  return found
end

-- Whether position `a` comes before position `b`, each a line and a byte column.
local function before(a_row, a_col, b_row, b_col)
  return a_row < b_row or (a_row == b_row and a_col < b_col)
end

-- Move to the next Logseq link for `]r`, or the previous one for `[r`, and select the whole link,
-- the text `ar` selects. A count steps that many links. The step starts from the cursor, or in
-- visual mode from the start of the selection. Past the last or first link it wraps around when
-- `'wrapscan'` is set, as `n` does, and otherwise stays put.
---@param forward boolean
function M.step(forward)
  local bufnr = vim.api.nvim_get_current_buf()
  local client = server.client(bufnr)
  local count = vim.v.count1
  local found = client and links(client, bufnr)
  if not found then
    return
  end
  if #found == 0 then
    vim.notify("This buffer has no Logseq link", vim.log.levels.INFO)
    return
  end
  local row, col = unpack(vim.api.nvim_win_get_cursor(0))
  if vim.api.nvim_get_mode().mode:match("^[vV\22]") then
    local other = vim.fn.getpos("v")
    if before(other[2], other[3] - 1, row, col) then
      row, col = other[2], other[3] - 1
    end
  end
  -- The index of the first link after the start, or of the last link before it.
  local index
  if forward then
    index = #found + 1
    for i, link in ipairs(found) do
      if before(row, col, link.row, link.first) then
        index = i
        break
      end
    end
    index = index + count - 1
  else
    index = 0
    for i, link in ipairs(found) do
      if before(link.row, link.first, row, col) then
        index = i
      end
    end
    index = index - count + 1
  end
  if index < 1 or index > #found then
    if not vim.o.wrapscan then
      vim.notify(forward and "No next Logseq link" or "No previous Logseq link", vim.log.levels.INFO)
      return
    end
    index = (index - 1) % #found + 1
    vim.notify(forward and "Wrapped to the first Logseq link" or "Wrapped to the last Logseq link", vim.log.levels.INFO)
  end
  local link = found[index]
  select_span(link.row, link.first, link.last_row, link.last)
end

-- Whether `text` is one link that Logseq's `mod+l` puts in a link's target: a URL with a scheme
-- and `://`, a `[[page]]` reference or a `((block))` reference.
local function is_target(text)
  return text:match("^%a[%w+.%-]*://%S+$") ~= nil
    or (text:match("^%[%[.+%]%]$") ~= nil and not text:sub(3, -3):find("]]", 1, true))
    or (text:match("^%(%(.+%)%)$") ~= nil and not text:sub(3, -3):find("))", 1, true))
end

-- Writes a Markdown link as Logseq's `mod+l` does and starts Insert mode where the other half
-- goes. With `range`, as `:'<,'>Lsg link` gives it, the link takes the last visual selection:
-- selected text becomes its label, and a selected URL, page or block reference its target. With
-- no range, `[]()` goes after the cursor.
---@param range? integer the command's range count
---@param line1? integer
---@param line2? integer
function M.from_selection(range, line1, line2)
  local row, col = unpack(vim.api.nvim_win_get_cursor(0))
  if not range or range == 0 then
    local line = vim.api.nvim_get_current_line()
    local at = line == "" and 0 or col + #vim.fn.matchstr(line:sub(col + 1), ".")
    vim.api.nvim_buf_set_text(0, row - 1, at, row - 1, at, { "[]()" })
    vim.api.nvim_win_set_cursor(0, { row, at + 1 })
    vim.cmd.startinsert()
    return
  end
  local first, last = vim.fn.getpos("'<"), vim.fn.getpos("'>")
  if first[2] == 0 or first[2] < line1 or last[2] > line2 then
    vim.notify("Select the text to link first", vim.log.levels.WARN)
    return
  end
  if vim.fn.visualmode() ~= "v" or first[2] ~= last[2] then
    vim.notify("Select text on one line to make it a link", vim.log.levels.WARN)
    return
  end
  local lnum = first[2]
  local line = vim.fn.getline(lnum)
  local start = first[3] - 1
  -- The end mark is on the last character's first byte, or past the line after `v$`.
  local stop = math.min(last[3], #line)
  stop = stop + math.max(#vim.fn.matchstr(line:sub(stop), ".") - 1, 0)
  if stop <= start then
    vim.notify("Select the text to link first", vim.log.levels.WARN)
    return
  end
  local selected = line:sub(start + 1, stop)
  local text, cursor
  if is_target(selected) then
    text, cursor = "[](" .. selected .. ")", start + 1
  else
    text, cursor = "[" .. selected .. "]()", start + #selected + 3
  end
  vim.api.nvim_buf_set_text(0, lnum - 1, start, lnum - 1, stop, { text })
  vim.api.nvim_win_set_cursor(0, { lnum, cursor })
  vim.cmd.startinsert()
end

-- Whether `text` is a URL as Logseq's paste reads one: one word with a scheme whose URLs have an
-- origin. `url?` in Logseq asks Electron's `URL` for the origin, which Chromium gives `http:`,
-- `https:`, `ftp:`, `ws:`, `wss:` and `file:` URLs, and not `mailto:` or other schemes.
local function is_url(text)
  local scheme = text:match("^(%a+)://%S+$")
  return scheme ~= nil
    and ({ http = true, https = true, ftp = true, ws = true, wss = true, file = true })[scheme:lower()] == true
end

-- The link Logseq 0.10.15 writes when `pasted` goes over the selection from byte `start` to
-- `stop` of `line`, and the bytes it replaces, or nil when the paste replaces the selection as
-- usual. Follows `paste-copied-text` in Logseq's paste.cljs and `html-link-format!` in
-- editor.cljs, which leave the spaces at either end of the selection outside the link.
---@param line string
---@param start integer 0-based byte where the selection starts
---@param stop integer byte just past the selection
---@param pasted string
---@return string? link
---@return integer start
---@return integer stop
function M.paste_link_text(line, start, stop, pasted)
  while start < stop and line:sub(start + 1, start + 1) == " " do
    start = start + 1
  end
  while stop > start and line:sub(stop, stop) == " " do
    stop = stop - 1
  end
  local selected = line:sub(start + 1, stop)
  pasted = vim.trim(pasted)
  if pasted:find("\n", 1, true) or pasted == "" or selected == "" then
    return nil, start, stop
  end
  local pasted_url, selected_url = is_url(pasted), is_url(selected)
  if pasted_url == selected_url then
    return nil, start, stop
  end
  -- A selection inside a Markdown link already on the line: Logseq replaces it.
  local from = 1
  while true do
    local first, last = line:find("%[.-%]%(.-%)", from)
    if not first then
      break
    end
    if first - 1 <= start and last >= stop then
      return nil, start, stop
    end
    from = last + 1
  end
  if pasted_url then
    return "[" .. selected .. "](" .. pasted .. ")", start, stop
  end
  return "[" .. pasted .. "](" .. selected .. ")", start, stop
end

-- The current characterwise visual selection on one line, as its line number, line, and the
-- 0-based start and end bytes, or nil.
local function visual_span()
  if vim.api.nvim_get_mode().mode ~= "v" then
    return nil
  end
  local region = vim.fn.getregionpos(vim.fn.getpos("v"), vim.fn.getpos("."), { type = "v" })
  if #region ~= 1 then
    return nil
  end
  local first, last = region[1][1], region[1][2]
  local lnum = first[2]
  local line = vim.fn.getline(lnum)
  local start = first[3] - 1
  local stop = math.min(last[3], #line)
  if stop <= start then
    return nil
  end
  return lnum, line, start, stop
end

-- Writes the link for `pasted` over the visual selection when Logseq would, and returns whether
-- it did. Leaves visual mode and puts the cursor on the link's closing `)`.
---@param pasted string
---@return boolean
function M.paste_over_selection(pasted)
  local lnum, line, start, stop = visual_span()
  if not lnum then
    return false
  end
  local link
  link, start, stop = M.paste_link_text(line, start, stop, pasted)
  if not link then
    return false
  end
  -- `normal!` leaves visual mode without running keys still waiting, as in a macro.
  vim.cmd.normal({ vim.keycode("<Esc>"), bang = true })
  vim.api.nvim_buf_set_text(0, lnum - 1, start, lnum - 1, stop, { link })
  vim.api.nvim_win_set_cursor(0, { lnum, start + #link - 1 })
  return true
end

-- `p` or `P` in visual mode: a link when Logseq's paste would write one, and otherwise the
-- key's global visual-mode mapping, such as yanky.nvim's, or Vim's own key. The keys go to the
-- front of the typeahead, so a macro's later keys run after them.
---@param key string
function M.put(key)
  local register, count = vim.v.register, vim.v.count
  -- A lazy.nvim key stub loads its plugin and types the bare key again, which comes back here
  -- without the register and count of the first press.
  local pending = M.pending_put
  M.pending_put = nil
  if pending and pending.key == key then
    register, count = pending.register, pending.count
  end
  if count == 0 and vim.fn.getregtype(register) == "v" and M.paste_over_selection(vim.fn.getreg(register)) then
    return
  end
  local prefix = '"' .. register .. (count > 0 and count or "")
  for _, map in ipairs(vim.api.nvim_get_keymap("x")) do
    if map.lhs == key then
      local keys
      if map.callback and map.expr == 1 then
        keys = map.callback() or ""
        if map.replace_keycodes == 1 then
          keys = vim.keycode(keys)
        end
      elseif map.callback then
        M.pending_put = { key = key, register = register, count = count }
        map.callback()
        vim.schedule(function()
          M.pending_put = nil
        end)
        return
      elseif map.expr == 1 then
        keys = vim.fn.eval(map.rhs)
      else
        keys = vim.keycode(map.rhs or "")
      end
      vim.api.nvim_feedkeys(prefix .. keys, map.noremap == 1 and "in" or "im", false)
      return
    end
  end
  vim.api.nvim_feedkeys(prefix .. key, "in", false)
end

-- Makes the terminal's paste, which reaches Neovim through `vim.paste`, write a link over a
-- selection as Logseq does, and a video or tweet URL pasted with nothing selected as the embed
-- Logseq writes (see `lsg.paste_macro`), and a dropped file's path in Normal mode add the file to
-- `assets/` (see `lsg.commands.dropped_file`), in buffers where `enabled(buf)` is true. The approach is
-- markdown.nvim's (https://github.com/tadmccorkle/markdown.nvim, MIT), which wraps `vim.paste`
-- for the same purpose.
---@param enabled fun(buf: integer): boolean
function M.wrap_paste(enabled)
  if M.wrapped_paste then
    M.paste_enabled = enabled
    return
  end
  M.paste_enabled = enabled
  local paste = vim.paste
  M.wrapped_paste = paste
  vim.paste = function(lines, phase)
    -- A terminal delivers a dropped file as a paste of its path. In Normal mode, a paste of one
    -- line that names an existing file adds the file to `assets/` with its link, as Logseq adds
    -- a dropped file. The approach is img-clip.nvim's, by Håkon Harnes, MIT licensed, which wraps
    -- `vim.paste` to embed a dropped image, in Normal mode by default:
    -- https://github.com/HakonHarnes/img-clip.nvim/blob/99848daf80/plugin/img-clip.lua
    if
      phase == -1
      and (#lines == 1 or (#lines == 2 and lines[2] == ""))
      and vim.fn.getcmdtype() == ""
      and vim.api.nvim_get_mode().mode == "n"
      and M.paste_enabled(vim.api.nvim_get_current_buf())
    then
      local commands = require("lsg.commands")
      local file = commands.dropped_file(lines[1])
      if file then
        commands.add_asset(file)
        return true
      end
    end
    if
      phase == -1
      -- A terminal paste that ends in a newline arrives with an empty last line.
      and (#lines == 1 or (#lines == 2 and lines[2] == ""))
      and M.paste_enabled(vim.api.nvim_get_current_buf())
      and M.paste_over_selection(lines[1])
    then
      return true
    end
    -- Logseq writes the embed only with nothing selected; over a selection it writes a link or
    -- the URL as it is. A paste into the command line stays as it is too; Neovim's own `vim.paste`
    -- tells the command line by `getcmdtype()`, because the mode doesn't always start with `c`.
    if
      phase == -1
      and #lines == 1
      and vim.fn.getcmdtype() == ""
      and vim.api.nvim_get_mode().mode:match("^[niR]")
    then
      local embed = require("lsg.paste_macro").macro(lines[1])
      if embed and M.paste_enabled(vim.api.nvim_get_current_buf()) then
        return paste({ embed }, phase)
      end
    end
    return paste(lines, phase)
  end
end

return M
