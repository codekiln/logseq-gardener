-- `start_screen = "journal"`: LazyVim started with no file in a copy of the LSP fixture garden
-- opens today's journal, as Logseq opens a graph on today's journal. The command line sets the
-- option before VimEnter, and the check runs after it. Run by `mise run nvim:lazyvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

vim.api.nvim_create_autocmd("VimEnter", {
  once = true,
  callback = vim.schedule_wrap(function()
    local today = os.date("%Y_%m_%d")
    if not vim.wait(30000, function()
      return vim.api.nvim_buf_get_name(0):find("/journals/" .. today, 1, true) ~= nil
    end, 50) then
      fail('start_screen = "journal" left ' .. vim.inspect(vim.api.nvim_buf_get_name(0)) .. " open")
    end
    io.stdout:write('with start_screen = "journal", LazyVim opened journals/' .. today .. ".md at start\n")
    vim.cmd("qa!")
  end),
})
