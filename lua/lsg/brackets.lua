-- The `[[` and `]]` around page links. Logseq 0.10.15 shows them unless `:ui/show-brackets? false`
-- is set in `logseq/config.edn`, and its `mod+c mod+b` switches them off and on
-- (frontend/components/block.cljs, `page-reference`). The plugin follows the same setting, and
-- hides the brackets by concealing them, so the cursor's line still shows them and nothing is
-- written to the file. `show_brackets` in `setup()` or the `lsg_brackets` switch overrides
-- `config.edn`.
--
-- Two other plugins also hide brackets. Neovim's Tree-sitter highlights for Markdown read `[[x]]`
-- as a link `[x]` inside brackets and hide the inner `[` and `]`; while the brackets show, the plugin
-- draws those two again. render-markdown.nvim, which LazyVim's Markdown extra installs, hides all
-- four and draws an icon, which Logseq doesn't; in a Logseq graph buffer the plugin has it draw the
-- link as Logseq does instead.
local M = {}

M.ns = vim.api.nvim_create_namespace("lsg.brackets")

-- The module's own autocommands, so clearing them for a buffer leaves other modules' alone.
local group = vim.api.nvim_create_augroup("lsg.brackets", { clear = true })

-- The Logseq graph buffers the module draws in, each with whether its graph's `config.edn` sets
-- `:ui/show-brackets? false`.
local buffers = {}

-- Whether the graph at `root` sets `:ui/show-brackets? false` in `logseq/config.edn`.
---@param root string?
---@return boolean
function M.config_hides(root)
  local ok, lines = pcall(vim.fn.readfile, (root or "") .. "/logseq/config.edn")
  if not root or not ok then
    return false
  end
  for _, line in ipairs(lines) do
    if line:gsub(";.*$", ""):match(":ui/show%-brackets%?%s+false") then
      return true
    end
  end
  return false
end

-- Whether the brackets are hidden in a buffer: `show_brackets` when it is set, otherwise what the
-- buffer's graph sets in `config.edn`.
---@param buf integer
---@return boolean
function M.hidden(buf)
  local show = require("lsg").config.show_brackets
  if show ~= nil then
    return not show
  end
  local state = buffers[buf]
  if state then
    return state.config_hides
  end
  return M.config_hides(require("lsg.server").garden_root(buf))
end

-- Skip an inline code span that starts at `i`, a run of backticks, and give the index after its
-- closing run, or after the opening run when no run of the same length closes it.
local function skip_code(line, i)
  local run = line:match("^`+", i)
  local close = line:find(run, i + #run, true)
  while close and line:sub(close + #run, close + #run) == "`" do
    close = line:find(run, close + #run + 1, true)
  end
  return close and close + #run or i + #run
end

-- Each page link `[[…]]` outside code, as the 0-based row and the byte columns of its `[[` and its
-- `]]`. A link inside another link keeps its brackets, as in Logseq. A tag `#[[…]]` and the target
-- of a Markdown link `[label]([[…]])` are left out: Logseq draws neither with brackets.
---@param lines string[]
---@return {row: integer, open: integer, close: integer}[]
function M.links(lines)
  local links = {}
  local fence
  for row, line in ipairs(lines) do
    local text = line:match("^%s*(.-)$")
    local mark = text:match("^(```+)") or text:match("^(~~~+)")
    if fence then
      if mark and mark:sub(1, 1) == fence:sub(1, 1) and #mark >= #fence then
        fence = nil
      end
    elseif mark then
      fence = mark
    else
      local depth, open, i = 0, nil, 1
      while i <= #line do
        local c = line:sub(i, i)
        if c == "`" then
          i = skip_code(line, i)
        elseif line:sub(i, i + 1) == "[[" then
          if depth == 0 then
            local before = line:sub(math.max(i - 2, 1), i - 1)
            open = (before:sub(-1) ~= "#" and before ~= "](") and i or nil
          end
          depth = depth + 1
          i = i + 2
        elseif line:sub(i, i + 1) == "]]" and depth > 0 then
          depth = depth - 1
          if depth == 0 and open and i > open + 2 then
            links[#links + 1] = { row = row - 1, open = open - 1, close = i - 1 }
          end
          i = i + 2
        else
          i = i + 1
        end
      end
      -- A block that starts with a fence on its bullet's line, such as `- ```lua`.
      fence = text:match("^%- (```+)") or text:match("^%- (~~~+)")
    end
  end
  return links
end

-- What render-markdown.nvim draws in place of a link: its text, in brackets while they show. A tag
-- `#[[x]]` shows as `#x`, as in Logseq.
---@param ctx {buf: integer, row: integer, start_col: integer, end_col: integer}
---@return string?
local function markdown_link_text(ctx)
  if ctx.end_col - ctx.start_col < 4 then
    return nil
  end
  local text = vim.api.nvim_buf_get_text(ctx.buf, ctx.row, ctx.start_col + 2, ctx.row, ctx.end_col - 2, {})[1]
  local before = ctx.start_col > 0
    and vim.api.nvim_buf_get_text(ctx.buf, ctx.row, ctx.start_col - 1, ctx.row, ctx.start_col, {})[1]
  if before == "#" or M.hidden(ctx.buf) then
    return text
  end
  return "[[" .. text .. "]]"
end

-- Have render-markdown.nvim draw each link in a buffer as Logseq does: no icon, and the brackets
-- only while they show. It keeps a copy of its settings for each buffer, so the change stays in this
-- buffer. Without render-markdown.nvim, before it reads the buffer, or with its wiki links turned
-- off, this does nothing.
---@param buf integer
-- render-markdown.nvim draws with the new settings at its next update, such as when the cursor
-- moves. Only the switch asks it to draw at once: asking while the buffer opens reopened the folds
-- the plugin had just closed over `collapsed:: true` blocks.
---@param redraw? boolean draw at once, as after the switch
local function markdown_links(buf, redraw)
  local ok, state = pcall(require, "render-markdown.state")
  local config = ok and type(state.get_config) == "function" and state.get_config(buf)
  local wiki = type(config) == "table" and type(config.link) == "table" and config.link.wiki
  if type(wiki) ~= "table" or wiki.enabled == false then
    return
  end
  if wiki.body ~= markdown_link_text then
    wiki.icon = ""
    wiki.body = markdown_link_text
  end
  if not redraw then
    return
  end
  pcall(function()
    require("render-markdown.api").render({ buf = buf })
  end)
end

-- Conceal the brackets in a buffer, or show them.
---@param buf integer
function M.draw(buf)
  if not vim.api.nvim_buf_is_valid(buf) then
    return
  end
  vim.api.nvim_buf_clear_namespace(buf, M.ns, 0, -1)
  local hidden = M.hidden(buf)
  local lines = vim.api.nvim_buf_get_lines(buf, 0, -1, false)
  for _, link in ipairs(M.links(lines)) do
    if hidden then
      for _, col in ipairs({ link.open, link.close }) do
        vim.api.nvim_buf_set_extmark(buf, M.ns, link.row, col, { end_col = col + 2, conceal = "", priority = 200 })
      end
    else
      -- Above Tree-sitter's priority, 100, so its hidden `[` and `]` show again.
      for _, mark in ipairs({ { link.open + 1, "[" }, { link.close, "]" } }) do
        vim.api.nvim_buf_set_extmark(buf, M.ns, link.row, mark[1], {
          end_col = mark[1] + 1,
          conceal = mark[2],
          priority = 200,
        })
      end
    end
  end
end

-- Follow the bracket setting in a Logseq graph buffer, and again after each change to it.
---@param buf integer
function M.attach(buf)
  buffers[buf] = { config_hides = M.config_hides(require("lsg.server").garden_root(buf)) }
  vim.api.nvim_clear_autocmds({ group = group, buffer = buf })
  vim.api.nvim_create_autocmd({ "TextChanged", "TextChangedI", "TextChangedP" }, {
    group = group,
    buffer = buf,
    callback = function()
      M.draw(buf)
    end,
  })
  -- render-markdown.nvim may read the buffer after the server attaches, or read it again, such as
  -- after `:edit`, so set up its links each time a window shows the buffer.
  vim.api.nvim_create_autocmd("BufWinEnter", {
    group = group,
    buffer = buf,
    callback = function()
      markdown_links(buf)
    end,
  })
  vim.api.nvim_create_autocmd("BufWipeout", {
    group = group,
    buffer = buf,
    callback = function()
      buffers[buf] = nil
      vim.api.nvim_clear_autocmds({ group = group, buffer = buf })
    end,
  })
  M.draw(buf)
  markdown_links(buf)
  vim.schedule(function()
    if buffers[buf] then
      markdown_links(buf)
    end
  end)
end

-- Show or hide the brackets in every Logseq graph buffer, whatever `config.edn` says.
---@param show boolean
function M.set(show)
  require("lsg").config.show_brackets = show
  for buf in pairs(buffers) do
    M.draw(buf)
    markdown_links(buf, true)
  end
end

return M
