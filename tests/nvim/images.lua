-- Linked images with the plugin's defaults, on a copy of the LSP fixture garden, with a stand-in for
-- snacks.nvim's image module: the plugin asks it to draw in a page and in the Journals view, finds
-- `assets/` links at the graph's root, keeps the reader's own `resolve`, draws an image at the width
-- Logseq saved, resizes the image under the cursor with `\+`, `\-`, `\=` and `:Lsg resize`, draws nothing with
-- `images = false` or `image.enabled = false`, and opens a page with no error without snacks.nvim.
-- Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local garden = vim.uv.fs_realpath(vim.fn.getcwd())
local image = require("lsg.image")
local config = require("lsg").config

-- A Markdown file outside the graph, opened before snacks.nvim's stand-in exists.
local outside = vim.fn.tempname() .. ".md"
vim.fn.writefile({ "- ![cake](assets/cake.png)" }, outside)

-- The stand-in records which buffers the plugin asks it to draw in.
local attached = {}
-- The reader's own `on_update_pre`, which the plugin keeps.
local own_updates = 0
local snacks = {
  image = {
    -- The image's own size is 60 by 30 cells.
    util = {
      fit = function()
        return { width = 60, height = 30 }
      end,
    },
    -- A terminal whose cells are 10 by 20 pixels, at a scale of 1.
    terminal = {
      size = function()
        return { cell_width = 10, cell_height = 20, scale = 1 }
      end,
    },
    config = {
      doc = {
        max_width = 80,
        max_height = 40,
        on_update_pre = function()
          own_updates = own_updates + 1
        end,
      },
      -- The reader's own resolve, which the plugin keeps for every other link.
      resolve = function(_, src)
        if src == "own.png" then
          return "/own/own.png"
        end
      end,
    },
    doc = {
      attach = function(buf)
        attached[buf] = true
      end,
    },
  },
}
package.loaded["snacks"] = snacks
_G.Snacks = snacks

local function wait_attached(buf, what)
  if not vim.wait(20000, function()
    return attached[buf]
  end, 50) then
    fail("the plugin did not ask snacks.nvim to draw images in " .. what)
  end
end

-- pages/Recipes.md was open before the stand-in existed, so open another page.
vim.cmd("edit pages/Fruit___Apple.md")
local page = vim.api.nvim_get_current_buf()
wait_attached(page, "pages/Fruit___Apple.md")

local resolve = snacks.image.config.resolve
local apple = garden .. "/pages/Fruit___Apple.md"
local cake = garden .. "/assets/cake.png"
for _, src in ipairs({ "../assets/cake.png", "assets/cake.png", "./assets/cake.png", "/assets/cake.png" }) do
  local got = resolve(apple, src)
  if got ~= cake then
    fail(("resolve(%q) in a page gave %s, expected %s"):format(src, tostring(got), cake))
  end
end
local nested = resolve(garden .. "/journals/2026_01_03.md", "../assets/photos/my cake.png")
if nested ~= garden .. "/assets/photos/my cake.png" then
  fail("resolve of a link to a folder in assets/ gave " .. tostring(nested))
end
if resolve(apple, "own.png") ~= "/own/own.png" then
  fail("the reader's own resolve was not kept for a link outside assets/")
end
if resolve(apple, "https://example.com/cake.png") ~= nil then
  fail("an https link should go to snacks.nvim's own search")
end
if resolve(outside, "assets/cake.png") ~= nil then
  fail("a Markdown file outside a graph should go to snacks.nvim's own search")
end
say("an assets/ link in a page finds the graph's assets/ folder, and other links keep the reader's resolve")

-- A saved width sets the placement's width in columns: 400 pixels × scale 1 ÷ 10 = 40.
vim.api.nvim_set_current_buf(page)
local last = vim.api.nvim_buf_line_count(page)
vim.api.nvim_buf_set_lines(page, last, last, false, { "- A cake ![cake](../assets/cake.png){:height 200, :width 400} to bake" })
local row = last + 1
local update = snacks.image.config.doc.on_update_pre
local placement = { id = 1, buf = page, opts = { range = { row, 9, row, 36 } } }
update(placement)
if placement.opts.width ~= 40 or placement.opts.max_width ~= 40 or placement.opts.max_height ~= nil then
  fail("a saved width of 400 gave " .. vim.inspect(placement.opts))
end
if own_updates ~= 1 then
  fail("the reader's own on_update_pre did not run")
end
-- A saved width wider than the window fits in the window.
vim.api.nvim_buf_set_lines(page, row - 1, row, false, { "- A cake ![cake](../assets/cake.png){:height 200, :width 99999} to bake" })
update(placement)
if placement.opts.width > vim.api.nvim_win_get_width(0) then
  fail("a saved width wider than the window gave " .. placement.opts.width .. " columns")
end
-- Without a saved width, snacks.nvim's own settings come back.
vim.api.nvim_buf_set_lines(page, row - 1, row, false, { "- A cake ![cake](../assets/cake.png) to bake" })
update(placement)
if placement.opts.width ~= nil or placement.opts.max_width ~= 80 or placement.opts.max_height ~= 40 then
  fail("a link with no saved size gave " .. vim.inspect(placement.opts))
end
say("an image shows at the width Logseq saved, fits in the window, and goes back to snacks.nvim's size without one")

-- Resizing writes the map Logseq writes, through lsg lsp.
local function wait_line(want, what)
  if not vim.wait(20000, function()
    return vim.api.nvim_buf_get_lines(page, row - 1, row, false)[1] == want
  end, 50) then
    fail(what .. " left " .. vim.api.nvim_buf_get_lines(page, row - 1, row, false)[1] .. ", expected " .. want)
  end
end
vim.api.nvim_win_set_cursor(0, { row, 2 })
-- With no saved size, the first resize starts from the drawn size: 40 by 10 cells are 400 by 200 pixels.
placement._state = { loc = { width = 40, height = 10 } }
placement.img = { file = garden .. "/assets/cake.png" }
vim.cmd("normal \\+")
wait_line("- A cake ![cake](../assets/cake.png){:height 250, :width 500} to bake", "\\+")
vim.cmd("normal \\-")
wait_line("- A cake ![cake](../assets/cake.png){:height 200, :width 400} to bake", "\\-")
vim.cmd("normal 2\\-")
wait_line("- A cake ![cake](../assets/cake.png){:height 128, :width 256} to bake", "2\\-")
vim.cmd("Lsg resize 128")
wait_line("- A cake ![cake](../assets/cake.png){:height 64, :width 128} to bake", ":Lsg resize 128")
vim.cmd("normal \\=")
wait_line("- A cake ![cake](../assets/cake.png) to bake", "\\=")
-- \+ stops at the image's own width, 60 cells or 600 pixels, the widest snacks.nvim draws it.
vim.cmd("normal 3\\+")
wait_line("- A cake ![cake](../assets/cake.png){:height 300, :width 600} to bake", "3\\+ past the image's own width")
vim.cmd("normal \\+")
vim.wait(300)
wait_line("- A cake ![cake](../assets/cake.png){:height 300, :width 600} to bake", "\\+ at the image's own width")
vim.cmd("normal \\=")
wait_line("- A cake ![cake](../assets/cake.png) to bake", "\\= after 3\\+")
-- Not drawn and no saved size: nothing is written.
placement.closed = true
vim.cmd("normal \\+")
vim.wait(300)
wait_line("- A cake ![cake](../assets/cake.png) to bake", "\\+ on an image that isn't drawn")
placement.closed = nil
say("\\+, \\-, a count, :Lsg resize and \\= write the size Logseq writes, and an undrawn image writes nothing")

-- The Journals view, whose buffer has no file of its own.
vim.cmd("Lsg journals")
local view = vim.api.nvim_get_current_buf()
if not vim.api.nvim_buf_get_name(view):match("^lsg://journals") then
  fail(":Lsg journals opened " .. vim.api.nvim_buf_get_name(view))
end
wait_attached(view, "the Journals view")
-- snacks.nvim passes the normalized buffer name, `lsg:/journals…`.
local in_view = resolve(vim.fs.normalize(vim.api.nvim_buf_get_name(view)), "../assets/cake.png")
if in_view ~= cake then
  fail("resolve in the Journals view gave " .. tostring(in_view) .. ", expected " .. cake)
end
say("the Journals view draws images, and its assets/ links find the graph's assets/ folder")

-- Attaching again wraps resolve only once.
image.attach(page, config)
if snacks.image.config.resolve ~= resolve then
  fail("attaching again wrapped resolve a second time")
end

-- `images = false`, and the reader's `image.enabled = false`, draw nothing.
local scratch = vim.api.nvim_create_buf(true, false)
config.images = false
image.attach(scratch, config)
config.images = true
snacks.image.config.enabled = false
image.attach(scratch, config)
snacks.image.config.enabled = nil
if attached[scratch] then
  fail("the plugin asked snacks.nvim to draw with images off")
end
say("images = false and image.enabled = false draw nothing")

-- Without snacks.nvim, a page opens with no error.
package.loaded["snacks"] = nil
_G.Snacks = nil
local ok, err = pcall(image.attach, scratch, config)
if not ok then
  fail("without snacks.nvim, attaching failed: " .. tostring(err))
end
vim.cmd("edit pages/Recipes.md")
say("without snacks.nvim a page opens with no error")
vim.cmd("qall!")
