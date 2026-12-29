-- Linked images with the plugin's defaults, on a copy of the LSP fixture garden, with a stand-in for
-- snacks.nvim's image module: the plugin asks it to draw in a page and in the Journals view, finds
-- `assets/` links at the graph's root, keeps the reader's own `resolve`, draws nothing with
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
local snacks = {
  image = {
    config = {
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
