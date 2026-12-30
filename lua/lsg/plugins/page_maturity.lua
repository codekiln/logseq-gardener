-- `page-maturity`'s Neovim part: the page's stage after its title on `lsg`'s top line, as
-- `Notes/Rust · Budding`. The stage comes from the server command `lsg.pageMaturity`, so Neovim
-- never decides what a `maturity::` value means. The stage is fetched whenever the title is, so it
-- changes when the page is saved. A journal has no top line, so it shows no stage.
local M = {}

local ID = "page-maturity"

-- Asks the server for the page's stage and passes its name, or nil, to `done`.
---@param client vim.lsp.Client
---@param buf integer
---@param done fun(text: string?)
local function fetch(client, buf, done)
  client:request("workspace/executeCommand", {
    command = "lsg.pageMaturity",
    arguments = { vim.uri_from_bufnr(buf) },
  }, function(err, answer)
    done(not err and type(answer) == "table" and type(answer.name) == "string" and answer.name or nil)
  end, buf)
end

---@param buf integer
---@param client vim.lsp.Client
function M.attach(buf, client)
  require("lsg.winbar").add_after(buf, ID, client, fetch)
end

---@param buf integer
function M.detach(buf)
  require("lsg.winbar").remove_after(buf, ID)
end

return M
