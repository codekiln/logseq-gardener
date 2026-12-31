-- Bold, italics, highlight and strikethrough on a selection, as Logseq 0.10.15's `mod+b`,
-- `mod+i`, `mod+shift+h` and `mod+shift+s` write them with `format-text!` in editor.cljs, and as
-- the live view's block editor writes them in live.js. The edit changes only the selected text,
-- which only the editor holds, so it needs no server command, as `:Lsg link` needs none.
local M = {}

-- The Markdown marker of each style, from Logseq's config.cljs.
M.markers = { bold = "**", italic = "*", highlight = "==", strike = "~~" }

-- Writes `marker` twice at byte `at` of line `lnum` and starts Insert mode between the two, as
-- Logseq does with nothing selected.
local function insert_pair(lnum, at, marker)
  vim.api.nvim_buf_set_text(0, lnum - 1, at, lnum - 1, at, { marker .. marker })
  vim.api.nvim_win_set_cursor(0, { lnum, at + #marker })
  vim.cmd.startinsert()
end

-- The line after `marker` goes around bytes `start` to `stop` of `line`, or comes off when it sits
-- just outside them, and where the text inside starts and stops in the new line. `start` and
-- `stop` must already leave out the whitespace at the selection's ends.
---@param line string
---@param start integer 0-based byte where the text starts
---@param stop integer byte just past the text
---@param marker string
---@return string line, integer start, integer stop
function M.toggle(line, start, stop, marker)
  local n = #marker
  local before, text, after = line:sub(1, start), line:sub(start + 1, stop), line:sub(stop + 1)
  if before:sub(-n) == marker and after:sub(1, n) == marker then
    return before:sub(1, -n - 1) .. text .. after:sub(n + 1), start - n, stop - n
  end
  return before .. marker .. text .. marker .. after, start + n, stop + n
end

-- Formats the last visual selection with `style`, a key of `M.markers`, when `range` is set, as
-- `:'<,'>Lsg bold` gives it, and otherwise writes the pair of markers after the cursor.
---@param style string
---@param range? integer the command's range count
---@param line1? integer
---@param line2? integer
function M.format(style, range, line1, line2)
  local marker = M.markers[style]
  if not range or range == 0 then
    local row, col = unpack(vim.api.nvim_win_get_cursor(0))
    local line = vim.api.nvim_get_current_line()
    insert_pair(row, line == "" and 0 or col + #vim.fn.matchstr(line:sub(col + 1), "."), marker)
    return
  end
  local first, last = vim.fn.getpos("'<"), vim.fn.getpos("'>")
  if first[2] == 0 or first[2] < line1 or last[2] > line2 then
    vim.notify("Select the text to format first", vim.log.levels.WARN)
    return
  end
  if vim.fn.visualmode() ~= "v" or first[2] ~= last[2] then
    vim.notify("Select text on one line to format it", vim.log.levels.WARN)
    return
  end
  local lnum = first[2]
  local line = vim.fn.getline(lnum)
  local start = first[3] - 1
  -- The end mark is on the last character's first byte, or past the line after `v$`.
  local stop = math.min(last[3], #line)
  stop = stop + math.max(#vim.fn.matchstr(line:sub(stop), ".") - 1, 0)
  -- Whitespace at the ends stays outside the markers, as in the live view.
  local picked = line:sub(start + 1, stop)
  local lead, trail = #picked:match("^%s*"), #picked:match("%s*$")
  if lead == #picked then
    insert_pair(lnum, stop, marker)
    return
  end
  start, stop = start + lead, stop - trail
  local changed, from, to = M.toggle(line, start, stop, marker)
  vim.api.nvim_buf_set_text(0, lnum - 1, 0, lnum - 1, #line, { changed })
  -- The cursor goes on the text's last character, and `gv` selects the text again.
  local last_char = to - #vim.fn.matchstr(changed:sub(1, to), ".$")
  vim.api.nvim_buf_set_mark(0, "<", lnum, from, {})
  vim.api.nvim_buf_set_mark(0, ">", lnum, last_char, {})
  vim.api.nvim_win_set_cursor(0, { lnum, last_char })
end

return M
