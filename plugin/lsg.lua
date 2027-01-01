-- The `:Lsg` command. Everything else starts with `require("lsg").setup()`.
if vim.g.loaded_lsg then
  return
end
vim.g.loaded_lsg = true

vim.api.nvim_create_user_command("Lsg", function(opts)
  require("lsg.commands").run(opts)
end, {
  nargs = "*",
  range = true,
  complete = function(arg_lead, cmdline, cursor)
    return require("lsg.commands").complete(arg_lead, cmdline, cursor)
  end,
  desc = "Logseq graph: journal, journals, home, page, hierarchy, graph, favorites, search, linked, unlinked, status, ref, embed, task, priority, heading, number, split, link, bold, italic, highlight, strike, image, asset, cards, preview, zoom, tutorial",
})
