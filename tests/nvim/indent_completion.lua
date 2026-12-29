-- lsg's Neovim plugin inside LazyVim: a `/` command chosen in blink.cmp's menu replaces the typed
-- command exactly when Tab or Shift+Tab changes the block's indent around it, or Alt+k moves the
-- block. Tab comes in one burst with the command, as a fast typist or `tmux send-keys` sends the
-- keys, and each key also comes while the menu shows: issue #1817.
-- Run by `mise run nvim:lazyvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local blink = require("blink.cmp")
local cases = {
  {
    name = "o, Tab and /query in one burst",
    lines = { "- Apple", "- Pear" },
    keys = { "o<Tab>/query" },
    want = { "- Apple", "- Pear", "\t- {{query }}" },
  },
  {
    name = "o, Shift+Tab and /query in one burst",
    lines = { "- Apple", "\t- Pear" },
    keys = { "o<S-Tab>/query" },
    want = { "- Apple", "\t- Pear", "- {{query }}" },
  },
  {
    name = "Tab while the menu after /query shows",
    lines = { "- Apple", "- Pear" },
    keys = { "o/query", "<Tab>" },
    want = { "- Apple", "- Pear", "\t- {{query }}" },
  },
  {
    name = "Shift+Tab while the menu after /query shows",
    lines = { "- Apple", "\t- Pear" },
    keys = { "o/query", "<S-Tab>" },
    want = { "- Apple", "\t- Pear", "- {{query }}" },
  },
  {
    name = "Alt+k while the menu after /query shows",
    lines = { "- Apple", "- Pear" },
    keys = { "o/query", "<A-k>" },
    want = { "- Apple", "- {{query }}", "- Pear" },
  },
}

-- Waits until blink.cmp's menu shows `Query` first, then calls `next`.
local function when_query_listed(case, next)
  local waited = 0
  local function poll()
    local items = blink.is_menu_visible() and blink.get_items() or {}
    if items[1] and items[1].label == "Query" then
      return next()
    end
    waited = waited + 100
    if waited > 10000 then
      local labels = vim.tbl_map(function(item)
        return item.label
      end, items)
      fail(("after %s, blink.cmp's menu lists %s, not Query first"):format(case.name, vim.inspect(labels)))
    end
    vim.defer_fn(poll, 100)
  end
  poll()
end

local run_case
run_case = function(at)
  local case = cases[at]
  if not case then
    return vim.cmd("qall!")
  end
  vim.cmd.edit(vim.fn.fnameescape(("%s/pages/Indent completion %d.md"):format(vim.fn.getcwd(), at)))
  local buf = vim.api.nvim_get_current_buf()
  local function start()
    if #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) == 0 then
      return vim.defer_fn(start, 100)
    end
    vim.api.nvim_buf_set_lines(buf, 0, -1, false, case.lines)
    vim.api.nvim_win_set_cursor(0, { #case.lines, 0 })
    local function send(k)
      if k > #case.keys then
        return when_query_listed(case, function()
          blink.accept()
          vim.defer_fn(function()
            vim.cmd.stopinsert()
            local lines = vim.api.nvim_buf_get_lines(buf, 0, -1, false)
            if not vim.deep_equal(lines, case.want) then
              fail(("accepting Query after %s gave %s"):format(case.name, vim.inspect(lines)))
            end
            say(("after %s, accepting Query leaves %s"):format(case.name, vim.inspect(case.want)))
            vim.defer_fn(function()
              run_case(at + 1)
            end, 300)
          end, 500)
        end)
      end
      -- One burst: every key of the step reaches the typeahead before Neovim acts on any of them.
      vim.api.nvim_feedkeys(vim.keycode(case.keys[k]), "t", false)
      if k < #case.keys then
        when_query_listed(case, function()
          send(k + 1)
        end)
      else
        vim.defer_fn(function()
          send(k + 1)
        end, 300)
      end
    end
    vim.defer_fn(function()
      send(1)
    end, 500)
  end
  start()
end

vim.defer_fn(function()
  fail("the indent completion check did not finish within 90 seconds")
end, 90000)
run_case(1)
