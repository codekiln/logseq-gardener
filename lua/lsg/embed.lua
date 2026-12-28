-- Show each block embed's block and children under the embed, as Logseq 0.10.15 draws
-- `{{embed ((id))}}` in place. `lsg lsp` lays out the lines with its `lsg/blockEmbeds` request; the
-- plugin draws them as virtual lines, which the cursor skips and nothing writes to the file.
local M = {}

M.ns = vim.api.nvim_create_namespace("lsg.embed")

-- What `lsg/blockEmbeds` last answered for each buffer, so turning the switch on draws at once.
local answers = {}
-- A timer for each buffer, so a burst of typing sends one request.
local timers = {}

-- The frame in Logseq's border colour and the text as the grey text after a block reference.
-- `default` lets a colour scheme override them.
local function set_highlight_groups()
  vim.api.nvim_set_hl(0, "LsgEmbedFrame", { link = "NonText", default = true })
  vim.api.nvim_set_hl(0, "LsgEmbed", { link = "LspInlayHint", default = true })
end

local groups = {
  text = "LsgEmbed",
  tooDeep = "DiagnosticWarn",
  more = "LsgEmbedFrame",
}

-- Draw the buffer's embeds from the last answer, under the line of each embed and lined up with the
-- text of the block that writes it.
---@param buf integer
function M.draw(buf)
  if not vim.api.nvim_buf_is_valid(buf) then
    return
  end
  vim.api.nvim_buf_clear_namespace(buf, M.ns, 0, -1)
  if not require("lsg").config.embeds then
    return
  end
  local count = vim.api.nvim_buf_line_count(buf)
  for _, embed in ipairs(answers[buf] or {}) do
    local row = embed.position.line
    if row < count then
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
  client:request("lsg/blockEmbeds", { textDocument = { uri = vim.uri_from_bufnr(buf) } }, function(err, result)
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
  local group = require("lsg").group
  vim.api.nvim_clear_autocmds({ group = group, buffer = buf, event = { "LspNotify", "BufWipeout" } })
  vim.api.nvim_create_autocmd("LspNotify", {
    group = group,
    buffer = buf,
    callback = function(args)
      if args.data.client_id == client.id and args.data.method == "textDocument/didChange" then
        later(buf)
      end
    end,
  })
  vim.api.nvim_create_autocmd("BufWipeout", {
    group = group,
    buffer = buf,
    callback = function()
      answers[buf] = nil
      if timers[buf] then
        timers[buf]:close()
        timers[buf] = nil
      end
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
  vim.api.nvim_create_autocmd("ColorScheme", {
    group = require("lsg").group,
    callback = set_highlight_groups,
  })
end

return M
