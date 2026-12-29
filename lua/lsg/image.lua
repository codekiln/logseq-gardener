-- Linked images drawn under their links in a Logseq graph buffer, as Logseq shows an image in place
-- of `![label](../assets/photo.png)`. snacks.nvim's image module, by Folke Lemaitre, Apache-2.0,
-- does the drawing; LazyVim installs snacks.nvim but leaves the module off, so the plugin turns it
-- on in each graph buffer only. https://github.com/folke/snacks.nvim/blob/main/docs/image.md
--
-- The terminal must support the kitty graphics protocol, as kitty, Ghostty and WezTerm do; in tmux,
-- snacks.nvim turns on passthrough itself. Elsewhere, and without snacks.nvim, the link stays text and `gx` opens the image.
local M = {}

-- The resolve function the plugin wrapped, so it wraps it only once.
local wrapped

-- The path that an `assets/` link names in the graph at `root`, or nil for any other link. Logseq
-- 0.10.15 joins such a link to the graph's folder after dropping a leading `../` or `/`, so
-- `../assets/a.png` and `assets/a.png` both name `<root>/assets/a.png`:
-- https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1456-L1476
---@param root string
---@param src string the link's target, with `%20` and the like already decoded
---@return string?
function M.asset_path(root, src)
  local rest = src:match("^%.%./assets/(.+)$")
    or src:match("^%./assets/(.+)$")
    or src:match("^/assets/(.+)$")
    or src:match("^assets/(.+)$")
  if rest then
    return vim.fs.normalize(root .. "/assets/" .. rest)
  end
end

-- The graph that holds the file snacks.nvim names, or nil. The Journals view's buffer is named
-- `lsg://journals` and the graph's folder, which snacks.nvim normalizes to `lsg:/journals`.
---@param file string
---@return string?
local function graph_of(file)
  local root = file:match("^lsg:/+journals(/.+)$")
  if root then
    return root
  end
  if file ~= "" then
    return require("lsg.server").garden_root(file)
  end
end

-- Wraps snacks.nvim's `resolve` setting so an `assets/` link in a graph buffer finds the graph's
-- `assets/` folder, in the Journals view too. Every other link goes to the reader's own `resolve`,
-- or, when it returns nil, to snacks.nvim's search beside the file.
---@param image table snacks.nvim's image module
local function wrap_resolve(image)
  local config = image.config
  if type(config) ~= "table" or (wrapped and config.resolve == wrapped) then
    return
  end
  local own = config.resolve
  wrapped = function(file, src)
    local root = type(src) == "string" and type(file) == "string" and graph_of(file)
    local path = root and M.asset_path(root, src)
    if path then
      return path
    end
    if own then
      return own(file, src)
    end
  end
  config.resolve = wrapped
end

-- snacks.nvim's image module, when snacks.nvim is installed, or nil.
---@return table?
local function module()
  if not package.loaded["snacks"] and not pcall(require, "snacks") then
    return nil
  end
  local snacks = rawget(_G, "Snacks") or package.loaded["snacks"]
  local ok, image = pcall(function()
    return snacks.image
  end)
  if ok and type(image) == "table" then
    return image
  end
end

-- Draws the linked images of a Logseq graph buffer, unless `images` is off, snacks.nvim is missing
-- or the reader's snacks.nvim config sets `image.enabled = false`.
---@param bufnr integer
---@param config lsg.Config
function M.attach(bufnr, config)
  if not config.images then
    return
  end
  local image = module()
  local doc = image and image.doc
  if not doc or type(doc.attach) ~= "function" then
    return
  end
  if type(image.config) == "table" and image.config.enabled == false then
    return
  end
  wrap_resolve(image)
  -- snacks.nvim sets up its own cleanup of a wiped buffer's images when it draws the first one.
  doc.attach(bufnr)
end

-- What `:checkhealth lsg` reports about images.
function M.check()
  local health = vim.health
  local config = require("lsg").config
  if not config.images then
    health.info("Images are off (`images = false`): image links show as text")
    return
  end
  local image = module()
  if not image or not image.doc then
    health.info("snacks.nvim is not installed: image links show as text, and `gx` opens the image", {
      "LazyVim installs snacks.nvim; elsewhere, install folke/snacks.nvim to see images in the page",
    })
    return
  end
  if type(image.config) == "table" and image.config.enabled == false then
    health.info("Your snacks.nvim config sets `image.enabled = false`: image links show as text")
    return
  end
  local ok, supported = pcall(image.supports_terminal)
  if ok and supported then
    health.ok("This terminal draws images: snacks.nvim shows each linked image under its link")
  else
    health.warn("This terminal can't draw images: image links show as text, and `gx` opens the image", {
      "Use a terminal that supports the kitty graphics protocol, such as kitty, Ghostty or WezTerm",
      "Run :checkhealth snacks for what snacks.nvim found",
    })
  end
end

return M
