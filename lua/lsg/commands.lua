-- The `:Lsg` command and its subcommands. Each runs a command of the buffer's `lsg lsp` client.
local server = require("lsg.server")

local M = {}

-- The buffer's client when it offers `command`, or nil after a warning.
---@param bufnr integer
---@param command? string
---@return vim.lsp.Client?
local function client_for(bufnr, command)
  local client = server.client(bufnr)
  if not client then
    vim.notify("lsg lsp is not attached to this buffer. Open a page of a Logseq garden.", vim.log.levels.WARN)
    return nil
  end
  if command and not server.offers(client, command) then
    vim.notify(("The running lsg lacks %s. Update lsg to use this command."):format(command), vim.log.levels.WARN)
    return nil
  end
  return client
end

-- The argument the server takes for the cursor's block, or for every block with a line in the
-- range from line `line1` to line `line2`.
local function block_argument(client, range, line1, line2)
  local argument = vim.lsp.util.make_position_params(0, client.offset_encoding)
  if range and range > 0 then
    -- From the start of the first line to the start of the line after the last one.
    argument.range = {
      start = { line = line1 - 1, character = 0 },
      ["end"] = { line = line2, character = 0 },
    }
    argument.position = nil
  end
  return argument
end

---@param day? string today, tomorrow, yesterday, next, previous or a date
function M.journal(day)
  local bufnr = vim.api.nvim_get_current_buf()
  local client = server.client(bufnr) or vim.lsp.get_clients({ name = server.name })[1]
  if not client then
    vim.notify("lsg lsp is not running. Open a page of a Logseq garden first.", vim.log.levels.WARN)
    return
  end
  if not server.offers(client, "lsg.openJournal") then
    vim.notify("The running lsg lacks lsg.openJournal. Update lsg to use this command.", vim.log.levels.WARN)
    return
  end
  client:exec_cmd({
    title = "Open a journal",
    command = "lsg.openJournal",
    arguments = { day or "today", vim.uri_from_bufnr(bufnr) },
  }, { bufnr = bufnr })
end

---@param name? string
function M.page(name)
  local bufnr = vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.openPage")
  if not client then
    return
  end
  local function open(chosen)
    if chosen and chosen ~= "" then
      client:exec_cmd({ title = "Open a page", command = "lsg.openPage", arguments = { chosen } }, { bufnr = bufnr })
    end
  end
  if name and name ~= "" then
    open(name)
  else
    vim.ui.input({ prompt = "Page: ", completion = "customlist,v:lua.require'lsg.commands'.complete_page" }, open)
  end
end

-- Names that complete `typed`, from the server's `lsg.pageNames`.
---@param typed string
---@return string[]
function M.page_names(typed)
  local client = server.client()
  if not client or not server.offers(client, "lsg.pageNames") then
    return {}
  end
  local response = client:request_sync("workspace/executeCommand", {
    command = "lsg.pageNames",
    arguments = { typed },
  }, 2000, 0)
  return response and response.result or {}
end

function M.complete_page(arg_lead)
  return M.page_names(arg_lead)
end

---@param bufnr? integer
function M.hierarchy(bufnr)
  bufnr = bufnr or vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.namespacePages")
  if not client then
    return
  end
  client:request("workspace/executeCommand", {
    command = "lsg.namespacePages",
    arguments = { vim.uri_from_bufnr(bufnr) },
  }, function(err, pages)
    if err or not pages or #pages == 0 then
      vim.notify("No pages under this page", vim.log.levels.INFO)
      return
    end
    vim.ui.select(pages, {
      prompt = "Pages under this page",
      format_item = function(page)
        return page.exists and page.name or page.name .. " (no file)"
      end,
    }, function(page)
      if page then
        vim.cmd.edit(vim.fn.fnameescape(vim.uri_to_fname(page.uri)))
      end
    end)
  end, bufnr)
end

function M.unlinked()
  local bufnr = vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.unlinkedReferences")
  if not client then
    return
  end
  client:request("workspace/executeCommand", {
    command = "lsg.unlinkedReferences",
    arguments = { vim.uri_from_bufnr(bufnr) },
  }, function(err, result)
    if err or not result then
      return
    end
    if #result == 0 then
      vim.notify("No unlinked references", vim.log.levels.INFO)
      return
    end
    local items = vim.lsp.util.locations_to_items(result, client.offset_encoding)
    vim.fn.setqflist({}, " ", { title = "Unlinked references", items = items })
    vim.cmd("copen")
  end, bufnr)
end

function M.status()
  local bufnr = vim.api.nvim_get_current_buf()
  local client = client_for(bufnr)
  if not client then
    return
  end
  client:request("lsg/status", vim.NIL, function(err, status)
    if err or not status then
      vim.notify("lsg/status failed: " .. vim.inspect(err), vim.log.levels.ERROR)
      return
    end
    vim.notify(
      ("lsg %s: %s\n%d pages and %d journals, read in %d ms"):format(
        client.server_info and client.server_info.version or "",
        status.root,
        status.pages or 0,
        status.journals or 0,
        math.floor(status.loadMilliseconds or 0)
      ),
      vim.log.levels.INFO
    )
  end, bufnr)
end

---@param embed boolean
function M.copy(embed)
  local bufnr = vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.blockReference")
  if not client then
    return
  end
  client:request("workspace/executeCommand", {
    command = "lsg.blockReference",
    arguments = { vim.lsp.util.make_position_params(0, client.offset_encoding) },
  }, function(err, result)
    if err or not result then
      return
    end
    local text = embed and result.embed or result.reference
    vim.fn.setreg('"', text)
    pcall(vim.fn.setreg, "+", text)
    vim.notify("Copied " .. text)
  end, bufnr)
end

function M.task(range, line1, line2)
  local bufnr = vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.cycleTask")
  if not client then
    return
  end
  local argument = block_argument(client, range, line1, line2)
  if argument.range then
    argument = { textDocument = argument.textDocument, range = argument.range }
  end
  client:request("workspace/executeCommand", { command = "lsg.cycleTask", arguments = { argument } }, function() end, bufnr)
end

function M.priority(letter, range, line1, line2)
  letter = (letter or ""):upper()
  if not vim.list_contains({ "A", "B", "C" }, letter) then
    vim.notify("Give a priority: A, B or C", vim.log.levels.WARN)
    return
  end
  local bufnr = vim.api.nvim_get_current_buf()
  local client = client_for(bufnr, "lsg.setPriority")
  if not client then
    return
  end
  local argument = block_argument(client, range, line1, line2)
  argument.priority = letter
  client:request("workspace/executeCommand", { command = "lsg.setPriority", arguments = { argument } }, function() end, bufnr)
end

local days = { "today", "tomorrow", "yesterday", "next", "previous" }

-- Each subcommand: what it runs with the command's arguments, and what completes its argument.
M.subcommands = {
  journal = {
    run = function(args)
      M.journal(args[1])
    end,
    complete = function()
      return days
    end,
  },
  page = {
    run = function(args)
      M.page(table.concat(args, " "))
    end,
    complete = function(lead)
      return M.page_names(lead)
    end,
  },
  hierarchy = { run = function() M.hierarchy() end },
  unlinked = { run = function() M.unlinked() end },
  status = { run = function() M.status() end },
  ref = { run = function() M.copy(false) end },
  embed = { run = function() M.copy(true) end },
  task = {
    run = function(_, opts)
      M.task(opts.range, opts.line1, opts.line2)
    end,
  },
  priority = {
    run = function(args, opts)
      M.priority(args[1], opts.range, opts.line1, opts.line2)
    end,
    complete = function()
      return { "A", "B", "C" }
    end,
  },
}

M.order = { "journal", "page", "hierarchy", "unlinked", "status", "ref", "embed", "task", "priority" }

-- Runs `:Lsg`.
function M.run(opts)
  local name = opts.fargs[1]
  local sub = name and M.subcommands[name]
  if not sub then
    vim.notify("Lsg: give one of " .. table.concat(M.order, ", "), vim.log.levels.WARN)
    return
  end
  sub.run(vim.list_slice(opts.fargs, 2), opts)
end

-- Completes `:Lsg`.
function M.complete(arg_lead, cmdline)
  local words = vim.split(cmdline:gsub("^%S*Lsg!?%s*", ""), "%s+")
  if #words <= 1 then
    return vim.tbl_filter(function(name)
      return vim.startswith(name, arg_lead)
    end, M.order)
  end
  local sub = M.subcommands[words[1]]
  if not sub or not sub.complete then
    return {}
  end
  if words[1] == "page" then
    return sub.complete(table.concat(vim.list_slice(words, 2), " "))
  end
  return vim.tbl_filter(function(item)
    return vim.startswith(item:lower(), arg_lead:lower())
  end, sub.complete(arg_lead))
end

return M
