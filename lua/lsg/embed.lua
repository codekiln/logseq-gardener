-- Show what each embed holds under the embed, as Logseq 0.10.15 draws `{{embed ((id))}}` and
-- `{{embed [[Page]]}}` in place: the embedded block and its children, or the embedded page's title
-- and blocks. `lsg lsp` lays out the lines with its `lsg/embeds` request; the plugin draws them as
-- virtual lines, which the cursor skips and nothing writes to the file.
local M = {}

M.ns = vim.api.nvim_create_namespace("lsg.embed")

-- The module's own autocommands, so clearing them for a buffer leaves other modules' alone.
local group = vim.api.nvim_create_augroup("lsg.embed", { clear = true })

-- What `lsg/embeds` last answered for each buffer, so turning the switch on draws at once.
local answers = {}
-- A timer for each buffer, so a burst of typing sends one request.
local timers = {}

-- The frame in Logseq's border colour and the text as the grey text after a block reference.
-- `default` lets a colour scheme override them.
local function set_highlight_groups()
  vim.api.nvim_set_hl(0, "LsgEmbedFrame", { link = "NonText", default = true })
  vim.api.nvim_set_hl(0, "LsgEmbed", { link = "LspInlayHint", default = true })
  -- An embedded page's title, which Logseq shows as a link above the page's blocks.
  vim.api.nvim_set_hl(0, "LsgEmbedTitle", { link = "Title", default = true })
end

local groups = {
  text = "LsgEmbed",
  title = "LsgEmbedTitle",
  tooDeep = "DiagnosticWarn",
  more = "LsgEmbedFrame",
}

-- How many characters of the block's first line show after the embed while the switch is off, as
-- the server shortens a block reference's inlay hint.
local FIRST_LINE = 60

-- Scroll each window whose cursor is on the embed's line just enough to show the lines under it.
-- Neovim scrolls to the cursor's line but not to the virtual lines below it, so an embed on the
-- last line of a page would show none of its lines.
local function reveal(buf, row, count)
  for _, win in ipairs(vim.fn.win_findbuf(buf)) do
    if vim.api.nvim_win_get_cursor(win)[1] - 1 == row then
      local top = vim.fn.line("w0", win)
      local used = vim.api.nvim_win_text_height(win, { start_row = top - 1, end_row = row }).all
      -- Keep the cursor's line in view: scroll it to the top at most.
      local over = math.min(used + count - vim.api.nvim_win_get_height(win), row + 1 - top)
      if over > 0 then
        vim.api.nvim_win_call(win, function()
          vim.cmd("normal! " .. over .. vim.keycode("<C-e>"))
        end)
      end
    end
  end
end

-- Draw the buffer's embeds from the last answer: under the line of each embed and lined up with the
-- text of the block that writes it, or, with the switch off, a block embed's first line in grey after
-- the embed, as Neovim shows the text of a block reference, and nothing for a page embed.
---@param buf integer
function M.draw(buf)
  if not vim.api.nvim_buf_is_valid(buf) then
    return
  end
  vim.api.nvim_buf_clear_namespace(buf, M.ns, 0, -1)
  local config = require("lsg").config
  local count = vim.api.nvim_buf_line_count(buf)
  for _, embed in ipairs(answers[buf] or {}) do
    local row = embed.position.line
    if row < count and config.embeds then
      local line = vim.api.nvim_buf_get_lines(buf, row, row + 1, false)[1] or ""
      local pad = string.rep(" ", vim.fn.strdisplaywidth(line:match("^%s*%-? ?") or ""))
      local virt_lines = {}
      for _, item in ipairs(embed.lines) do
        virt_lines[#virt_lines + 1] = {
          { pad .. item.prefix, "LsgEmbedFrame" },
          { item.text, groups[item.kind] or "LsgEmbed" },
        }
      end
      vim.api.nvim_buf_set_extmark(buf, M.ns, row, 0, { virt_lines = virt_lines })
      reveal(buf, row, #virt_lines)
    elseif row < count and embed.id and config.inlay_hints and embed.lines[1] and embed.lines[1].text ~= "" then
      local text = embed.lines[1].text:gsub("^#+%s+", "")
      if vim.fn.strchars(text) > FIRST_LINE then
        text = vim.fn.strcharpart(text, 0, FIRST_LINE) .. "…"
      end
      vim.api.nvim_buf_set_extmark(buf, M.ns, row, 0, { virt_text = { { text, "LspInlayHint" } } })
    end
  end
end

-- Ask `lsg lsp` for the buffer's embeds and draw them.
---@param buf integer
function M.fetch(buf)
  local client = require("lsg.server").client(buf)
  if not client or not vim.api.nvim_buf_is_valid(buf) then
    return
  end
  local tick = vim.b[buf].changedtick
  client:request("lsg/embeds", { textDocument = { uri = vim.uri_from_bufnr(buf) } }, function(err, result)
    -- An answer to a request sent before a later change would draw the embeds at old lines.
    if err or not vim.api.nvim_buf_is_valid(buf) or vim.b[buf].changedtick ~= tick then
      return
    end
    answers[buf] = result or {}
    M.draw(buf)
  end, buf)
end

-- Fetch the embeds of every buffer of a client, as the server asks when an embedded block changes.
---@param client_id integer
function M.refresh(client_id)
  local client = vim.lsp.get_client_by_id(client_id)
  for buf in pairs(client and client.attached_buffers or {}) do
    M.fetch(buf)
  end
end

-- Fetch the embeds again a moment after the last change to the buffer.
local function later(buf)
  local timer = timers[buf]
  if not timer then
    timer = assert(vim.uv.new_timer())
    timers[buf] = timer
  end
  timer:start(150, 0, vim.schedule_wrap(function()
    M.fetch(buf)
  end))
end

---@param client vim.lsp.Client
---@param buf integer
function M.attach(client, buf)
  vim.api.nvim_clear_autocmds({ group = group, buffer = buf })
  vim.api.nvim_create_autocmd("LspNotify", {
    group = group,
    buffer = buf,
    callback = function(args)
      if args.data.client_id == client.id and args.data.method == "textDocument/didChange" then
        later(buf)
      end
    end,
  })
  -- When the buffer goes, or the server stops, drop its embeds.
  vim.api.nvim_create_autocmd({ "BufWipeout", "LspDetach" }, {
    group = group,
    buffer = buf,
    callback = function(args)
      if args.event == "LspDetach" and args.data.client_id ~= client.id then
        return
      end
      answers[buf] = nil
      if timers[buf] then
        timers[buf]:close()
        timers[buf] = nil
      end
      if vim.api.nvim_buf_is_valid(buf) then
        vim.api.nvim_buf_clear_namespace(buf, M.ns, 0, -1)
      end
      vim.api.nvim_clear_autocmds({ group = group, buffer = buf })
    end,
  })
  M.fetch(buf)
end

-- Show or hide the embeds in every buffer.
---@param on boolean
function M.set(on)
  require("lsg").config.embeds = on
  for buf in pairs(answers) do
    M.draw(buf)
  end
end

function M.setup()
  set_highlight_groups()
  vim.api.nvim_clear_autocmds({ group = group, event = "ColorScheme" })
  vim.api.nvim_create_autocmd("ColorScheme", {
    group = group,
    callback = set_highlight_groups,
  })
end

return M
