-- Close the fold at "- Apple cake" in pages/Recipes.md, insert `collapsed:: true` inside it, wait
-- for lsg lsp's next folding answer, and print whether the fold is still closed.
local function say(s) io.stdout:write(s .. "\n") end
vim.wait(20000, function() return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0 end, 50)
vim.wait(20000, function() return vim.fn.foldlevel(4) > 0 end, 50)
vim.cmd("normal! zR")
vim.api.nvim_win_set_cursor(0, { 3, 0 })
vim.cmd("normal! zc")
say(("before: line 3 closed %d..%d"):format(vim.fn.foldclosed(3), vim.fn.foldclosedend(3)))
local answers = 0
vim.api.nvim_create_autocmd("LspRequest", { callback = function(ev)
  if ev.data.request.method == "textDocument/foldingRange" and ev.data.request.type == "complete" then
    answers = answers + 1
  end
end })
-- After the properties, at the block's indentation plus two spaces.
vim.api.nvim_buf_set_lines(0, 5, 5, false, { "  collapsed:: true" })
say(("right after the edit: line 3 closed %d..%d"):format(vim.fn.foldclosed(3), vim.fn.foldclosedend(3)))
local got = vim.wait(10000, function() return answers > 0 end, 20)
vim.wait(300)
say(("folding answers after the edit: %d (waited: %s)"):format(answers, tostring(got)))
say(("after the answer: line 3 closed %d..%d"):format(vim.fn.foldclosed(3), vim.fn.foldclosedend(3)))
-- And the reverse: open the fold, remove the line, check it stays open.
vim.cmd("normal! zo")
answers = 0
vim.api.nvim_buf_set_lines(0, 5, 6, false, {})
vim.wait(10000, function() return answers > 0 end, 20)
vim.wait(300)
say(("after removing the line from the open fold: line 3 closed %d"):format(vim.fn.foldclosed(3)))
vim.cmd("qall!")
