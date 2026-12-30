-- Journey: see the pages under a namespace, then go to one.
--
-- For each sampled namespace: open today's journal with :Lsg journal, write a link to the
-- namespace and hover it, as `K` does, and look for the Hierarchy and the pages Logseq lists
-- under it, including a page that only links name. Then type the namespace and a slash, find
-- the first page under it in the completion menu, and go to its definition. Reads the
-- namespaces from $LSG_JOURNEY_NAMESPACES and writes one result per step to
-- $LSG_JOURNEY_RESULTS.

local samples = vim.json.decode(table.concat(vim.fn.readfile(vim.env.LSG_JOURNEY_NAMESPACES), "\n"), { luanil = { object = true, array = true } })
local results = {}
local garden = vim.uv.fs_realpath(vim.fn.getcwd())

local function record(sample, step, passed, detail)
  table.insert(results, { name = sample.name, kind = sample.kind, step = step, passed = passed, detail = detail })
  return passed
end

local function finish()
  vim.fn.writefile({ vim.json.encode(results) }, vim.env.LSG_JOURNEY_RESULTS)
  vim.cmd("qall!")
end

local attached = vim.wait(60000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener" }) > 0
end, 50)
if not attached then
  table.insert(results, { name = "", kind = "", step = "start the server", passed = false, detail = "no client" })
  finish()
end
local client = vim.lsp.get_clients({ name = "logseq_gardener" })[1]
client:request_sync("lsg/status", vim.NIL, 120000, 0)

local function key(text)
  return vim.trim(text):lower()
end

-- Whether the hover's Markdown has a list row whose label is `label`, at any depth.
local function lists(markdown, label)
  for line in (markdown .. "\n"):gmatch("([^\n]*)\n") do
    local row = line:match("^%s*%- (.*)$")
    if row and key(row) == key(label) then
      return true
    end
  end
  return false
end

for _, sample in ipairs(samples) do
  vim.cmd("silent! Lsg journal")
  local today = os.date("%Y_%m_%d")
  local opened = vim.wait(10000, function()
    return vim.api.nvim_buf_get_name(0):find("/journals/" .. today, 1, true) ~= nil
  end, 50)
  if record(sample, "open today's journal", opened, vim.api.nvim_buf_get_name(0)) then
    local journal = vim.api.nvim_get_current_buf()
    local line = vim.api.nvim_buf_line_count(journal)
    vim.api.nvim_buf_set_lines(journal, line, line, false, { "- [[" .. sample.name .. "]]" })
    local response = client:request_sync("textDocument/hover", {
      textDocument = vim.lsp.util.make_text_document_params(journal),
      position = { line = line, character = 5 },
    }, 20000, journal)
    local contents = response and response.result and response.result.contents
    local markdown = type(contents) == "table" and (contents.value or "") or (contents or "")
    local hierarchy = markdown:match("\nHierarchy\n(.*)$")
    record(sample, "hover on the link shows the Hierarchy", hierarchy ~= nil,
      hierarchy and "" or vim.fn.strcharpart(markdown, 0, 200))
    record(sample, "the Hierarchy lists the first page under it", hierarchy ~= nil and lists(hierarchy, sample.first),
      sample.first)
    if sample.link_only then
      record(sample, "the Hierarchy lists a page that only links name",
        hierarchy ~= nil and lists(hierarchy, sample.link_only), sample.link_only)
    end
    -- On the namespace's own page, a code lens on the first line counts the pages under it,
    -- as many as the Hierarchy lists.
    if sample.has_file then
      vim.api.nvim_win_set_cursor(0, { line + 1, 5 })
      local places
      vim.lsp.buf.definition({
        on_list = function(list)
          places = list.items
        end,
      })
      vim.wait(10000, function()
        return places ~= nil
      end, 50)
      local title
      if places and places[1] then
        vim.cmd("silent! edit " .. vim.fn.fnameescape(places[1].filename))
        local page = vim.api.nvim_get_current_buf()
        local lenses = client:request_sync("textDocument/codeLens", {
          textDocument = vim.lsp.util.make_text_document_params(page),
        }, 20000, page)
        local lens = lenses and lenses.result and lenses.result[1]
        title = lens and lens.command and lens.command.title
        vim.cmd("silent! buffer " .. journal)
      end
      local noun = sample.rows == 1 and "page" or "pages"
      local wanted = ("%d %s under %s"):format(sample.rows, noun, sample.name)
      record(sample, "the page's code lens counts the pages under it", title ~= nil and key(title) == key(wanted),
        ("lens %s, expected %s"):format(title or "none", wanted))
    end
    -- Go to the first page under the namespace through the completion menu.
    local typed = "- [[" .. sample.name .. "/"
    vim.api.nvim_buf_set_lines(journal, line, line + 1, false, { typed })
    local found = client:request_sync("textDocument/completion", {
      textDocument = vim.lsp.util.make_text_document_params(journal),
      position = { line = line, character = #typed },
      context = { triggerKind = 1 },
    }, 20000, journal)
    local items = found and found.result and (found.result.items or found.result) or {}
    table.sort(items, function(a, b)
      return (a.sortText or a.label) < (b.sortText or b.label)
    end)
    local item
    for index = 1, math.min(10, #items) do
      if key(items[index].label) == key(sample.first_name) then
        item = items[index]
      end
    end
    if record(sample, "the menu after the namespace offers the first page", item ~= nil, typed) then
      if item.textEdit then
        vim.lsp.util.apply_text_edits({ item.textEdit }, journal, client.offset_encoding)
      else
        vim.api.nvim_buf_set_lines(journal, line, line + 1, false, { "- [[" .. (item.insertText or item.label) })
      end
      vim.api.nvim_win_set_cursor(0, { line + 1, 5 })
      local places
      vim.lsp.buf.definition({
        on_list = function(list)
          places = list.items
        end,
      })
      vim.wait(10000, function()
        return places ~= nil
      end, 50)
      if places and places[1] then
        vim.cmd("silent! edit " .. vim.fn.fnameescape(places[1].filename))
      end
      local target = vim.api.nvim_buf_get_name(0)
      local moved = vim.api.nvim_get_current_buf() ~= journal
      local inside = target:sub(1, #garden + 1) == garden .. "/" and target:find("/pages/", 1, true) ~= nil
      record(sample, "go to definition opens that page", moved and inside, target)
      if moved then
        vim.cmd("silent! buffer " .. journal)
      end
    end
    vim.api.nvim_buf_set_lines(journal, line, -1, false, {})
    vim.bo[journal].modified = false
  end
end
finish()
