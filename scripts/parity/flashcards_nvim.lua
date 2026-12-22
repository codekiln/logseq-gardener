-- Review every due card of `All` with `:Lsg cards`, scoring each with the key in
-- vim.g.lsg_scores (such as "r"), then quit. Run by scripts/parity/logseq_flashcards.py.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end
if not vim.wait(30000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50) then
  fail("no logseq_gardener client attached")
end
local cards = require("lsg.cards")
vim.cmd("Lsg cards All")
if not vim.wait(20000, function()
  return cards.current ~= nil and vim.api.nvim_win_is_valid(cards.current.win)
end, 50) then
  fail("the review did not open")
end
local review = cards.current
io.stdout:write(("due %d\n"):format(#review.cards))
for key in (vim.g.lsg_scores or ""):gmatch("%a") do
  local index = review.index
  for _ = 1, 3 do
    vim.api.nvim_feedkeys("s", "mtx", false)
  end
  vim.api.nvim_feedkeys(key, "mtx", false)
  if not vim.wait(20000, function()
    return review.index == index + 1
  end, 50) then
    fail("the score " .. key .. " did not finish: " .. tostring(review.notice))
  end
end
vim.cmd("qall!")
