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
-- The `doc.on_update_pre` function the plugin wrapped, so it wraps it only once.
local sized

-- The placements snacks.nvim drew in each graph buffer, by placement id, for the resize keys.
---@type table<integer, table<integer, table>>
M.placements = {}

-- Each resize key changes the width by this factor, so a shrink after a grow gives the width back.
M.step = 1.25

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

-- The map Logseq writes right after an image link that ends at byte `stop` of `line`, such as
-- `{:height 331, :width 397}`, or nil. It ends at the first `}`, as Logseq's parser reads it.
---@param line string
---@param stop integer the 1-based byte of the link's closing `)`
---@return string?
function M.map_after(line, stop)
  return line:sub(stop + 1):match("^{[^}]*}")
end

-- The width and height a map such as `{:height 331, :width 397}` saves, each nil when missing.
---@param map? string
---@return number?, number?
function M.saved_size(map)
  if not map then
    return nil, nil
  end
  local width = tonumber(map:match(":width[%s,]+(%d+%.?%d*)"))
  local height = tonumber(map:match(":height[%s,]+(%d+%.?%d*)"))
  return width, height
end

-- The image links of `line`, in order, each with its 1-based first and last byte, map included,
-- the byte of its closing `)` and its map.
---@param line string
---@return {first: integer, last: integer, stop: integer, map: string?}[]
function M.links(line)
  local links = {}
  for first, stop in line:gmatch("()!%b[]%b()()") do
    local map = M.map_after(line, stop - 1)
    links[#links + 1] = { first = first, stop = stop - 1, last = stop - 1 + (map and #map or 0), map = map }
  end
  return links
end

-- The pixels of a terminal cell and snacks.nvim's guess of the screen's scale, or nil.
local function terminal(image)
  local ok, size = pcall(function()
    return image.terminal.size()
  end)
  if ok and type(size) == "table" and size.cell_width and size.cell_height and size.scale then
    return size
  end
end

-- Sets a placement's size from the width saved after its link, as Logseq 0.10.15 sets the image's
-- width from `:width` (`resizable-image` in `block.cljs`). snacks.nvim turns an image's own pixels
-- into columns as pixels × scale ÷ cell width, so the saved width goes through the same sum.
-- Without a saved width, the placement keeps snacks.nvim's `doc` settings.
---@param image table snacks.nvim's image module
---@param p table a snacks.nvim placement
local function size_placement(image, p)
  local opts, buf = p.opts, p.buf
  if type(opts) ~= "table" or type(buf) ~= "number" or not vim.api.nvim_buf_is_valid(buf) then
    return
  end
  if not vim.b[buf].lsg_images or type(opts.range) ~= "table" then
    return
  end
  M.placements[buf] = M.placements[buf] or {}
  M.placements[buf][p.id] = p
  local doc = type(image.config.doc) == "table" and image.config.doc or {}
  local row, stop = opts.range[3], opts.range[4]
  local line = vim.api.nvim_buf_get_lines(buf, row - 1, row, false)[1] or ""
  local width = M.saved_size(M.map_after(line, stop))
  local cell = terminal(image)
  if not (width and cell) then
    opts.width, opts.max_width, opts.height, opts.max_height = doc.width, doc.max_width, doc.height, doc.max_height
    return
  end
  local columns = math.max(1, math.ceil(width * cell.scale / cell.cell_width))
  for _, win in ipairs(vim.fn.win_findbuf(buf)) do
    columns = math.min(columns, vim.api.nvim_win_get_width(win))
  end
  opts.width, opts.max_width = columns, columns
  -- The width decides: the height may reach the window's, and snacks.nvim keeps the proportions.
  opts.height, opts.max_height = doc.height, nil
end

-- Wraps snacks.nvim's `doc.on_update_pre` so each image in a graph buffer shows at its saved size.
-- The reader's own function still runs.
---@param image table snacks.nvim's image module
local function wrap_update(image)
  local doc = type(image.config) == "table" and image.config.doc
  if type(doc) ~= "table" or (sized and doc.on_update_pre == sized) then
    return
  end
  local own = doc.on_update_pre
  sized = function(p)
    pcall(size_placement, image, p)
    if own then
      return own(p)
    end
  end
  doc.on_update_pre = sized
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
  wrap_update(image)
  vim.b[bufnr].lsg_images = true
  vim.api.nvim_create_autocmd("BufWipeout", {
    buffer = bufnr,
    once = true,
    callback = function()
      M.placements[bufnr] = nil
    end,
  })
  -- snacks.nvim sets up its own cleanup of a wiped buffer's images when it draws the first one.
  doc.attach(bufnr)
end

-- The size in pixels snacks.nvim drew the image link at `link` of line `row` in, and the image's own
-- width in the same pixels, the widest snacks.nvim draws it; nil when snacks.nvim hasn't drawn it.
---@param bufnr integer
---@param row integer 1-based
---@param link {first: integer, stop: integer}
---@return number?, number?, number?
local function drawn_size(bufnr, row, link)
  local image = module()
  local cell = image and terminal(image)
  if not cell then
    return nil
  end
  for _, p in pairs(M.placements[bufnr] or {}) do
    local range, state = p.opts and p.opts.range, p._state
    if not p.closed and range and state and state.loc and range[1] == row and range[2] < link.stop and range[4] >= link.first then
      local loc = state.loc
      local ok, own = pcall(function()
        return image.util.fit(p.img.file, { width = 100000, height = 100000 }, { info = p.img.info })
      end)
      local own_width = ok and type(own) == "table" and own.width and own.width * cell.cell_width / cell.scale or nil
      return loc.width * cell.cell_width / cell.scale, loc.height * cell.cell_height / cell.scale, own_width
    end
  end
end

-- Resizes the image under the cursor, or else the first image on the cursor's line, as a drag on
-- the image's edge does in Logseq: `+` makes it `M.step` times wider `count` times, `-` as much
-- narrower, `=` takes its saved size away, and a number of pixels sets its width. The image keeps
-- its proportions, and `lsg lsp` writes `{:height H, :width W}` after the link.
---@param how string `+`, `-`, `=` or a width in pixels
---@param count? integer
function M.resize(how, count)
  local bufnr = vim.api.nvim_get_current_buf()
  if vim.api.nvim_buf_get_name(bufnr):match("^lsg://journals") then
    vim.notify("The Journals view can't resize an image: open the journal with <CR> and resize it there", vim.log.levels.WARN)
    return
  end
  local width_given = tonumber(how)
  if not (how == "+" or how == "-" or how == "=" or (width_given and width_given >= 1)) then
    vim.notify("Lsg resize: give +, -, = or a width in pixels", vim.log.levels.WARN)
    return
  end
  local row, col = unpack(vim.api.nvim_win_get_cursor(0))
  local line = vim.api.nvim_get_current_line()
  local links = M.links(line)
  local link = links[1]
  for _, each in ipairs(links) do
    if each.first <= col + 1 and col + 1 <= each.last then
      link = each
    end
  end
  if not link then
    vim.notify("No image link, such as ![photo](../assets/photo.png), on this line", vim.log.levels.WARN)
    return
  end
  local size
  if how ~= "=" then
    local width, height = M.saved_size(link.map)
    local drawn_width, drawn_height, own_width = drawn_size(bufnr, row, link)
    if not (width and height) then
      if width and drawn_width then
        height = width * drawn_height / drawn_width
      else
        width, height = drawn_width, drawn_height
      end
    end
    if not (width and height) then
      vim.notify(
        "lsg can't tell this image's size until snacks.nvim draws it in the page, as kitty and Ghostty do. Run :checkhealth lsg to see whether this terminal draws images",
        vim.log.levels.WARN
      )
      return
    end
    local factor = width_given and width_given / width or M.step ^ ((how == "+" and 1 or -1) * (count or 1))
    -- snacks.nvim never draws an image larger than its own size, so a wider saved width would change
    -- nothing on the screen.
    if own_width and factor > 1 and width * factor > own_width then
      if width >= own_width - 0.5 then
        vim.notify("This image already shows at its own size, the largest snacks.nvim draws it", vim.log.levels.INFO)
        return
      end
      factor = own_width / width
    end
    size = {
      width = math.max(1, math.floor(width * factor + 0.5)),
      height = math.max(1, math.floor(height * factor + 0.5)),
    }
  end
  local server = require("lsg.server")
  local client = server.client(bufnr)
  if not client then
    vim.notify("lsg lsp is not attached to this buffer. Open a page of a Logseq graph.", vim.log.levels.WARN)
    return
  end
  if not server.offers(client, "lsg.resizeImage") then
    vim.notify("The running lsg lacks lsg.resizeImage. Update lsg to use this command.", vim.log.levels.WARN)
    return
  end
  local argument = {
    textDocument = { uri = vim.uri_from_bufnr(bufnr) },
    position = { line = row - 1, character = vim.str_utfindex(line, client.offset_encoding, link.first - 1, false) },
  }
  if size then
    argument.width, argument.height = size.width, size.height
  end
  -- The server shows its own message when it refuses.
  client:request("workspace/executeCommand", { command = "lsg.resizeImage", arguments = { argument } }, function() end, bufnr)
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
