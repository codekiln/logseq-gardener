-- How a Logseq graph buffer looks: folds by block, the text of referenced blocks, the namespace code
-- lens, Logseq's highlight colour, the line through finished tasks, and saving without LazyVim's Markdown formatter.
local server = require("lsg.server")

local M = {}

-- Set a window option only when it differs: setting a fold option builds the window's folds
-- again and opens the ones the reader closed.
local function set_option(win, name, value)
  if vim.wo[win][0][name] ~= value then
    vim.wo[win][0][name] = value
  end
end

-- Set the window options that fold the buffer with the server's folding ranges, or with
-- Tree-sitter's when `on` is false.
local function set_folds(buf, on)
  for _, win in ipairs(vim.fn.win_findbuf(buf)) do
    set_option(win, "foldmethod", "expr")
    set_option(win, "foldexpr", on and "v:lua.vim.lsp.foldexpr()" or "v:lua.vim.treesitter.foldexpr()")
    if on then
      set_option(win, "foldtext", "v:lua.vim.lsp.foldtext()")
      -- Level 99 opens every fold, as Logseq opens every block without a `collapsed:: true` line.
      -- `zM` and `zR` change the level, so the plugin sets `foldlevel` only the first time a window
      -- shows the buffer.
      local leveled = vim.w[win].lsg_foldlevel or {}
      if not leveled[tostring(buf)] then
        leveled[tostring(buf)] = true
        vim.w[win].lsg_foldlevel = leveled
        vim.wo[win][0].foldlevel = 99
      end
    end
  end
end

-- Logseq 0.10.15 draws `^^highlight^^` and `==highlight==` as `<mark>`: dark text on pale yellow
-- in both themes (frontend/common.css, lines 571-576). `default` lets a colour scheme override it.
local function set_highlight_group()
  vim.api.nvim_set_hl(0, "LsgHighlight", { bg = "#fef3ac", fg = "#262626", default = true })
end

-- `lsg lsp` marks the first line of a finished task with the `deprecated` token modifier, which
-- Neovim draws through `DiagnosticDeprecated`, struck through. Clearing the group for Markdown
-- leaves Rust's and other file types' deprecated tokens struck through. `default` lets a colour
-- scheme or the person's own definition win.
local function set_strikethrough_group()
  vim.api.nvim_set_hl(0, "@lsp.mod.deprecated.markdown", { default = true })
end

---@param client vim.lsp.Client
---@param buf integer
---@param config lsg.Config
function M.attach(client, buf, config)
  local group = require("lsg").group
  -- The client attaches again to the same buffer when Neovim reads the file again, so clear the
  -- fold autocommands the last attach created before creating them again.
  vim.api.nvim_clear_autocmds({
    group = group,
    buffer = buf,
    event = { "BufWinEnter", "FileType", "BufReadPost", "LspRequest" },
  })
  if client:supports_method("textDocument/foldingRange") then
    set_folds(buf, config.fold)
    -- Fold options are local to a window, so a window that shows the buffer later needs them too.
    -- Reading the file again, as `:checktime` does after an agent saves the page, runs FileType
    -- again, where LazyVim sets Tree-sitter's `foldexpr`; this autocommand runs after LazyVim's.
    vim.api.nvim_create_autocmd({ "BufWinEnter", "FileType" }, {
      group = group,
      buffer = buf,
      callback = function()
        set_folds(buf, config.fold)
      end,
    })
    if config.fold then
      require("lsg.fold").attach(client, buf)
    end
  end
  if client:supports_method("textDocument/inlayHint") then
    vim.lsp.inlay_hint.enable(config.inlay_hints, { bufnr = buf })
  end
  if client:supports_method("textDocument/codeLens") then
    vim.lsp.codelens.enable(config.codelens, { bufnr = buf })
  end
  if config.keep_format then
    -- LazyVim's switch for formatting on save in one buffer. Its Markdown extra formats with
    -- `markdownlint-cli2 --fix`, which replaces Logseq's tabs with spaces.
    vim.b[buf].autoformat = false
  end
end

---@param config lsg.Config
function M.setup(config)
  local group = require("lsg").group
  if not config.strikethrough then
    set_strikethrough_group()
    vim.api.nvim_create_autocmd("ColorScheme", { group = group, callback = set_strikethrough_group })
  end
  if config.highlight then
    set_highlight_group()
    vim.api.nvim_create_autocmd("ColorScheme", { group = group, callback = set_highlight_group })
    vim.api.nvim_create_autocmd("LspTokenUpdate", {
      group = group,
      callback = function(args)
        local token = args.data.token
        if token.type ~= "string" then
          return
        end
        local client = vim.lsp.get_client_by_id(args.data.client_id)
        if client and client.name == server.name then
          vim.lsp.semantic_tokens.highlight_token(token, args.buf, args.data.client_id, "LsgHighlight")
        end
      end,
    })
  end
end

return M
