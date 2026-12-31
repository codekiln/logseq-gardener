-- lsg's display settings as switches that can change while Neovim runs. With snacks.nvim, each is
-- a `Snacks.toggle` with a stable id, so snacks.nvim's Zen mode can set it from its `toggles`
-- table, and its key shows the switch's state in which-key, as LazyVim's `<leader>u` keys do.
local M = {}

-- By id: the which-key name, the name in the keymap's description when it differs (each lsg keymap's
-- description starts with Logseq already), the key action in `keys`, and how to read and set the switch.
M.toggles = {
  lsg_block_gaps = {
    name = "Space Between Blocks",
    action = "toggle_block_gaps",
    get = function()
      return require("lsg").config.block_gaps
    end,
    set = function(on)
      require("lsg.gaps").set(on)
    end,
  },
  lsg_brackets = {
    name = "Brackets Around Page Links",
    action = "toggle_brackets",
    get = function()
      return not require("lsg.brackets").hidden(vim.api.nvim_get_current_buf())
    end,
    set = function(on)
      require("lsg.brackets").set(on)
    end,
  },
  lsg_codelens = {
    name = "Page and Reference Counts",
    action = "toggle_codelens",
    get = function()
      return vim.lsp.codelens.is_enabled({ bufnr = 0 })
    end,
    set = function(on)
      vim.lsp.codelens.enable(on, { bufnr = 0 })
    end,
  },
  lsg_document_mode = {
    name = "Document Mode",
    action = "toggle_document_mode",
    get = function()
      return require("lsg").config.document_mode
    end,
    set = function(on)
      require("lsg.document").set(on)
    end,
  },
  lsg_embeds = {
    name = "Block Embeds in Place",
    action = "toggle_embeds",
    get = function()
      return require("lsg").config.embeds
    end,
    set = function(on)
      require("lsg.embed").set(on)
    end,
  },
  lsg_queries = {
    name = "Query Results in Place",
    action = "toggle_queries",
    get = function()
      return require("lsg").config.queries
    end,
    set = function(on)
      require("lsg.query").set(on)
    end,
  },
  lsg_format = {
    name = "Format Logseq Page on Save",
    -- The keymap's description already starts with Logseq.
    keymap = "Format Page on Save",
    action = "toggle_format",
    get = function()
      return require("lsg").config.format
    end,
    set = function(on)
      require("lsg").config.format = on
    end,
  },
  lsg_highlight = {
    name = "Logseq Highlights",
    keymap = "Highlights",
    action = "toggle_highlight",
    get = function()
      return require("lsg").config.highlight
    end,
    set = function(on)
      require("lsg.display").set_highlight(on)
    end,
  },
  lsg_live_follow = {
    name = "Live View Follows Neovim",
    action = "toggle_live_follow",
    get = function()
      return require("lsg").config.live_follow
    end,
    set = function(on)
      require("lsg.live").set_follow(on)
    end,
  },
  lsg_picker_names = {
    name = "Page Names in Pickers",
    action = "toggle_picker_names",
    get = function()
      return require("lsg").config.picker_names
    end,
    set = function(on)
      require("lsg.picker").set(on)
    end,
  },
  lsg_strikethrough = {
    name = "Line Through Finished Tasks",
    action = "toggle_strikethrough",
    get = function()
      return require("lsg").config.strikethrough
    end,
    set = function(on)
      require("lsg.display").set_strikethrough(on)
    end,
  },
  lsg_winbar = {
    name = "Page Name on Top Line",
    action = "toggle_winbar",
    get = function()
      return require("lsg").config.winbar
    end,
    set = function(on)
      require("lsg.winbar").set(on)
    end,
  },
}

-- The `Snacks.toggle` for an id, or nil without snacks.nvim.
---@param id string
local function snacks_toggle(id)
  local ok, snacks = pcall(require, "snacks")
  if not ok or type(snacks) ~= "table" or not snacks.toggle then
    return nil
  end
  local existing = snacks.toggle.get(id)
  if existing then
    return existing
  end
  local spec = M.toggles[id]
  return snacks.toggle.new({ id = id, name = spec.name, get = spec.get, set = spec.set })
end

-- Register every switch with snacks.nvim when it is installed. Without it, this does nothing.
function M.register()
  for id in pairs(M.toggles) do
    snacks_toggle(id)
  end
end

-- Map each switch's key in a Logseq graph buffer: through `Snacks.toggle` when snacks.nvim is
-- installed, otherwise a key that flips the switch and says what it did.
---@param bufnr integer
---@param keys table<string, string|false>
function M.attach(bufnr, keys)
  for id, spec in pairs(M.toggles) do
    local lhs = keys[spec.action]
    if lhs then
      local toggle = snacks_toggle(id)
      if toggle then
        -- The description starts with the plugin's word, as every lsg keymap does.
        toggle:map(lhs, { buffer = bufnr, desc = require("lsg.keymap").desc("Toggle " .. (spec.keymap or spec.name)) })
      else
        require("lsg.keymap").set("n", lhs, function()
          local on = not spec.get()
          spec.set(on)
          vim.notify((on and "Enabled " or "Disabled ") .. spec.name, vim.log.levels.INFO)
        end, { buffer = bufnr, desc = "Toggle " .. (spec.keymap or spec.name), silent = true })
      end
    end
  end
end

return M
