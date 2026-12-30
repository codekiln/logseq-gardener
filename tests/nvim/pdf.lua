-- `gx` on a PDF highlight block opens its PDF at the highlight's page: with the system's reader
-- when the plugin knows it, with the `pdf_reader` option, and otherwise with `vim.ui.open` and a
-- notice of the page. Any other link opens as with Neovim's own `gx`. The runner writes
-- pages/hls__paper_1700000000000_0.md and its PDF into a copy of the LSP fixture garden. Run by
-- `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local garden = vim.uv.fs_realpath(vim.fn.getcwd())
local pdf = garden .. "/assets/paper_1700000000000_0.pdf"

vim.cmd("edit pages/hls__paper_1700000000000_0.md")
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50) then
  fail("no logseq_gardener client attached to the hls__ page")
end

-- Record what would open, in place of the system's programs.
local opened, notices, reader = {}, {}, "org.gnome.Papers.desktop"
vim.ui.open = function(target)
  opened[#opened + 1] = { "ui.open", target }
  return nil, nil
end
local system = vim.system
vim.system = function(argv, opts, on_exit)
  if argv[1] == "xdg-mime" then
    return {
      wait = function()
        return { code = 0, stdout = reader .. "\n" }
      end,
    }
  end
  if argv[1] == "papers" or argv[1] == "zathura" then
    opened[#opened + 1] = argv
    return {}
  end
  return system(argv, opts, on_exit)
end
local executable = vim.fn.executable
vim.fn.executable = function(name)
  if name == "papers" or name == "xdg-mime" then
    return 1
  end
  return executable(name)
end
vim.notify = function(message)
  notices[#notices + 1] = message
end

local function gx_on(text)
  local line = vim.fn.search(vim.pesc(text), "cw")
  if line == 0 then
    fail("no line holds " .. text)
  end
  opened, notices = {}, {}
  -- Wait for the server's document links, then press `gx`.
  vim.wait(10000, function()
    return #require("lsg.pdf").links_under_cursor() > 0
  end, 100)
  vim.api.nvim_feedkeys(vim.keycode("gx"), "mx", false)
end

if vim.fn.has("linux") == 1 then
  gx_on("The key sentence")
  local argv = opened[1]
  if not argv or argv[1] ~= "papers" or argv[2] ~= "--page-index=3" or vim.uv.fs_realpath(argv[3]) ~= pdf then
    fail("gx with Papers as the PDF reader opened " .. vim.inspect(opened))
  end
  say("gx on a highlight ran papers --page-index=3 on its PDF")
end

reader = "org.example.Unknown.desktop"
gx_on("The key sentence")
if not opened[1] or opened[1][1] ~= "ui.open" or vim.uv.fs_realpath(opened[1][2]) ~= pdf then
  fail("gx with an unknown reader opened " .. vim.inspect(opened))
end
if notices[1] ~= "Opened paper_1700000000000_0.pdf; the highlight is on page 3" then
  fail("gx with an unknown reader said " .. vim.inspect(notices))
end
say("gx with an unknown reader opened the PDF with vim.ui.open and said the page")

require("lsg").config.pdf_reader = { "zathura", "--page={page}", "{file}" }
gx_on("The key sentence")
if not opened[1] or opened[1][1] ~= "zathura" or opened[1][2] ~= "--page=3" then
  fail("gx with pdf_reader set opened " .. vim.inspect(opened))
end
say("gx with pdf_reader set ran the reader's command with the page")

-- The `file::` link to the PDF is any other link: it opens as with Neovim's own `gx`.
vim.fn.search("\\[paper.pdf\\]", "cw")
vim.fn.search("paper.pdf", "c")
opened = {}
vim.api.nvim_feedkeys(vim.keycode("gx"), "mx", false)
if #opened ~= 1 or opened[1][1] ~= "ui.open" or opened[1][2]:find("#page=", 1, true) then
  fail("gx on the file:: link opened " .. vim.inspect(opened))
end
say("gx on a link to the PDF opened it with vim.ui.open")

-- In a highlight's text, the link under the cursor wins over the highlight's own link.
vim.fn.search("the paper", "w")
vim.wait(10000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50)
opened = {}
vim.api.nvim_feedkeys(vim.keycode("gx"), "mx", false)
if #opened ~= 1 or opened[1][1] ~= "ui.open" or opened[1][2]:find("#page=", 1, true) then
  fail("gx on a link in a highlight's text opened " .. vim.inspect(opened))
end
say("gx on a link in a highlight's text opened that link")
vim.cmd("qall!")
