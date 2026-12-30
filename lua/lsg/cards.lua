-- Review a Logseq flashcard deck: pick a deck, then review its due cards in a floating window
-- with Logseq's own keys. `P` previews every card of the deck, with `n` for the next card and
-- `R` to reset a card's schedule, and `S` shuffles the cards still to come, as the two
-- switches in the header of Logseq's review do. `lsg lsp` computes each schedule as Logseq
-- 0.10.15 does and sends the edit of the card's `card-*` lines, so Logseq Desktop agrees with
-- every score and reset given here. A review opened from a `{{cards}}` block ends, as in
-- Logseq, by writing a `Summary: …` block under it.
local server = require("lsg.server")

local M = {}

-- The extmark that keeps the place of the `{{cards}}` line a review was opened from, as the
-- scores of cards above it in the same file add lines.
local deck_ns = vim.api.nvim_create_namespace("lsg_cards_deck")

M.finished = "Congrats, you've reviewed all the cards for this query, see you next time! 💯"

-- The phases of a card, as Logseq's review dialog has them.
local FRONT, ANSWERS, CLOZES = 1, 2, 3

local scores = {
  f = { 1, "Forgotten" },
  t = { 3, "Took a while to recall" },
  r = { 5, "Remembered" },
}

---@param bufnr integer
---@return vim.lsp.Client?
local function client_for(bufnr)
  local client = server.client(bufnr)
  if not client then
    vim.notify("lsg lsp is not attached to this buffer. Open a page of a Logseq graph.", vim.log.levels.WARN)
    return nil
  end
  if not server.offers(client, "lsg.cardDecks") then
    vim.notify("The running lsg lacks lsg.cardDecks. Update lsg to review flashcards.", vim.log.levels.WARN)
    return nil
  end
  return client
end

-- The text with each `{{cloze …}}` hidden as Logseq shows it, `[...]` or `(cue)`, or revealed
-- as `[answer]`.
---@param text string
---@param reveal boolean
function M.cloze(text, reveal)
  return (text:gsub("{{cloze%s+(.-)}}", function(inner)
    local answer, cue = inner:match("^(.-)%s*\\\\%s*(.-)%s*$")
    answer = vim.trim(answer or inner)
    if reveal then
      return "[" .. answer .. "]"
    end
    if cue and cue ~= "" then
      return "(" .. cue .. ")"
    end
    return "[...]"
  end))
end

-- The phase after `phase`, as Logseq's `Sided-Cloze-Card` steps: the answers, then the clozes
-- when the card has any, then back to the front, which means the card can be scored. A card
-- with a cloze and no children goes from the front straight to its clozes.
local function next_phase(card, phase)
  local children = card.back ~= ""
  if phase == FRONT then
    return (children or not card.cloze) and ANSWERS or CLOZES
  elseif phase == ANSWERS then
    return card.cloze and CLOZES or FRONT
  end
  return FRONT
end

local function lines_of(text)
  return vim.split(text, "\n", { plain = true })
end

-- The window's lines for the review's current state.
local function render(review)
  local lines = {}
  local card = review.cards[review.index]
  if review.empty and review.preview then
    lines = { ("The deck %s holds no cards."):format(review.deck) }
  elseif review.empty then
    lines = {
      ("No cards due in %s."):format(review.deck),
      "",
      ("The deck holds %d %s."):format(review.total, review.total == 1 and "card" or "cards"),
    }
    if review.next_due then
      table.insert(lines, ("The next card is due %s."):format(review.next_due))
    end
  elseif not card then
    lines = { M.finished }
    if review.notice then
      vim.list_extend(lines, { "", review.notice })
    end
  else
    table.insert(lines, table.concat(card.breadcrumb or {}, " › "))
    table.insert(lines, "")
    local reveal = review.phase == CLOZES
    vim.list_extend(lines, lines_of(M.cloze(card.front, reveal)))
    if review.phase ~= FRONT and card.back ~= "" then
      table.insert(lines, "")
      vim.list_extend(lines, lines_of(M.cloze(card.back, reveal)))
    end
    if review.notice then
      table.insert(lines, "")
      table.insert(lines, review.notice)
    end
  end
  return lines
end

-- The keys the current phase accepts, for the window's footer.
local function footer(review)
  local card = review.cards[review.index]
  local switches = "P Preview   S Shuffle   q Close "
  if review.empty or not card then
    return " " .. switches
  end
  local after = next_phase(card, review.phase)
  if review.preview then
    local show = after == FRONT and "Hide answers" or after == CLOZES and "Show clozes" or "Show answers"
    return (" s %s   n Next   R Reset   %s"):format(show, switches)
  end
  if after == FRONT then
    return " f Forgotten   t Took a while to recall   r Remembered   q Close "
  end
  return (" s %s   %s"):format(after == CLOZES and "Show clozes" or "Show answers", switches)
end

local function title(review)
  local mode
  if review.preview then
    -- Logseq's preview counts Current/Total.
    mode = ("preview %d/%d"):format(math.min(review.index, #review.cards), review.total)
  else
    local left = math.max(#review.cards - review.index + 1, 0)
    mode = ("%d due"):format(review.empty and 0 or left)
  end
  return (" Flashcards: %s · %s%s "):format(review.deck, mode, review.random and " · shuffled" or "")
end

local function draw(review)
  if not vim.api.nvim_win_is_valid(review.win) then
    return
  end
  vim.bo[review.buf].modifiable = true
  vim.api.nvim_buf_set_lines(review.buf, 0, -1, false, render(review))
  vim.bo[review.buf].modifiable = false
  vim.api.nvim_win_set_config(review.win, {
    title = title(review),
    title_pos = "center",
    footer = footer(review),
    footer_pos = "center",
  })
  vim.api.nvim_win_set_cursor(review.win, { 1, 0 })
end

local function close(review)
  if vim.api.nvim_win_is_valid(review.win) then
    vim.api.nvim_win_close(review.win, true)
  end
end

-- Whether the file of `uri` has a loaded buffer, and unsaved changes, before an edit.
local function buffer_state(uri)
  local buf = vim.fn.bufnr(vim.uri_to_fname(uri))
  local loaded = buf ~= -1 and vim.api.nvim_buf_is_loaded(buf)
  return { loaded = loaded, modified = loaded and vim.bo[buf].modified }
end

-- After the server's edit reached the page's buffer: save a buffer that had no unsaved
-- changes, unload one the edit loaded, and leave one with unsaved changes as it is. Saving
-- skips autocommands, so a format-on-save leaves the rest of the page alone. `what` names
-- the change for the message about unsaved changes.
local function save_page(review, uri, before, what)
  local fname = vim.uri_to_fname(uri)
  local buf = vim.fn.bufnr(fname)
  review.notice = nil
  if buf ~= -1 and vim.api.nvim_buf_is_loaded(buf) then
    if before.modified then
      review.notice = ("%s has unsaved changes, so %s is saved when you save that page."):format(
        vim.fn.fnamemodify(fname, ":t"),
        what
      )
    else
      vim.api.nvim_buf_call(buf, function()
        vim.cmd("silent lockmarks noautocmd update")
      end)
      if not before.loaded then
        pcall(vim.api.nvim_buf_delete, buf, {})
      end
    end
  end
end

local function save_card_page(review, card, before)
  save_page(review, card.uri, before, "the schedule")
  local matrix = vim.fn.bufnr(review.root .. "/logseq/srs-of-matrix.edn")
  if matrix ~= -1 and vim.api.nvim_buf_is_loaded(matrix) then
    vim.cmd("checktime " .. matrix)
  end
end

-- After the last score of a review opened from a `{{cards}}` block, write Logseq's
-- `Summary: …` block under it, as Logseq's review does when its last card is scored.
local function write_summary(review)
  local block = review.block
  if not block or review.preview or not server.offers(review.client, "lsg.writeReviewSummary") then
    return
  end
  local block_start, before = block.blockStart, nil
  local buf = block.bufnr
  if buf and vim.api.nvim_buf_is_loaded(buf) then
    before = { loaded = true, modified = vim.bo[buf].modified }
    local mark = vim.api.nvim_buf_get_extmark_by_id(buf, deck_ns, block.mark, {})
    if mark[1] then
      block_start = vim.api.nvim_buf_get_offset(buf, mark[1])
    end
  else
    before = buffer_state(vim.uri_from_fname(review.root .. "/" .. block.path))
  end
  local kept = review.notice
  review.busy = true
  review.client:request("workspace/executeCommand", {
    command = "lsg.writeReviewSummary",
    arguments = {
      {
        path = block.path,
        blockStart = block_start,
        firstLine = block.firstLine,
        cards = #review.cards,
        forgotten = review.counts[1],
        hard = review.counts[3],
        remembered = review.counts[5],
      },
    },
  }, function(err, answer)
    vim.schedule(function()
      review.busy = false
      local notes = {}
      if err then
        notes = { kept, err.message }
      else
        save_page(review, answer.uri, before, "the summary")
        local unsaved = review.notice
        if unsaved and kept and kept:gsub("the schedule is saved", "the summary is saved") == unsaved then
          -- One page holds the last card and the deck: say so once.
          kept, unsaved = nil, kept:gsub("the schedule is saved", "the schedule and the summary are saved")
        end
        notes = { kept, "Wrote a review summary under the deck.", unsaved }
      end
      local shown = {}
      for i = 1, 3 do
        if notes[i] then
          shown[#shown + 1] = notes[i]
        end
      end
      review.notice = table.concat(shown, " ")
      draw(review)
    end)
  end)
end

local function score(review, key)
  local card = review.cards[review.index]
  if review.preview or review.busy or not card or next_phase(card, review.phase) ~= FRONT then
    return
  end
  local before = buffer_state(card.uri)
  review.busy = true
  review.client:request("workspace/executeCommand", {
    command = "lsg.scoreCard",
    arguments = {
      { path = card.path, blockStart = card.blockStart, firstLine = card.firstLine, score = scores[key][1] },
    },
  }, function(err)
    vim.schedule(function()
      review.busy = false
      if err then
        review.notice = err.message
        draw(review)
        return
      end
      save_card_page(review, card, before)
      review.counts[scores[key][1]] = review.counts[scores[key][1]] + 1
      review.index = review.index + 1
      review.phase = FRONT
      draw(review)
      if review.index > #review.cards then
        write_summary(review)
      end
    end)
  end)
end

-- Put the cards after the shown one in the order the server gave, or shuffled once in random
-- mode. The shown card and the cards already passed keep their places. Logseq shuffles on each
-- redraw, which can repeat or skip a card; shuffling once reviews each card once.
local function arrange(review)
  local kept, seen = {}, {}
  for position = 1, math.min(review.index, #review.cards) do
    kept[position] = review.cards[position]
    seen[review.cards[position]] = true
  end
  local rest = vim.tbl_filter(function(card)
    return not seen[card]
  end, review.source)
  if review.random then
    for i = #rest, 2, -1 do
      local j = math.random(i)
      rest[i], rest[j] = rest[j], rest[i]
    end
  end
  review.cards = vim.list_extend(kept, rest)
end

-- Ask the server for the deck's due cards, or every card in preview, and start from the first.
local function load(review)
  review.busy = true
  local argument = { deck = review.deck, all = review.preview or nil }
  review.client:request(
    "workspace/executeCommand",
    { command = "lsg.deckCards", arguments = { argument } },
    function(err, answer)
      vim.schedule(function()
        review.busy = false
        if err then
          -- Keep the mode that matches the cards still on screen.
          review.preview = not review.preview
          review.notice = err.message
          draw(review)
          return
        end
        review.source = answer.cards or {}
        review.total = answer.total or 0
        review.next_due = answer.nextDue ~= vim.NIL and answer.nextDue or nil
        review.cards = {}
        review.index = 1
        review.phase = FRONT
        review.notice = nil
        arrange(review)
        review.empty = #review.cards == 0
        draw(review)
      end)
    end
  )
end

-- `R` in preview: write Logseq's reset values into the shown card, as its Reset button does,
-- and keep the card on screen.
local function reset(review)
  local card = review.cards[review.index]
  if not review.preview or review.busy or not card then
    return
  end
  if not server.offers(review.client, "lsg.resetCard") then
    review.notice = "The running lsg lacks lsg.resetCard. Update lsg to reset a card."
    draw(review)
    return
  end
  local before = buffer_state(card.uri)
  review.busy = true
  review.client:request("workspace/executeCommand", {
    command = "lsg.resetCard",
    arguments = { { path = card.path, blockStart = card.blockStart, firstLine = card.firstLine } },
  }, function(err)
    vim.schedule(function()
      review.busy = false
      if err then
        review.notice = err.message
      else
        save_card_page(review, card, before)
        local reset_note = "Reset: this card is due now."
        review.notice = review.notice and (reset_note .. " " .. review.notice) or reset_note
      end
      draw(review)
    end)
  end)
end

-- Opens the review window for a deck's due cards.
---@param client vim.lsp.Client
---@param deck string a `{{cards}}` query, or `All`
---@param block? table the `{{cards}}` block the review was opened from, as `lsg.cardDecks`
--- gives it, which gets the summary at the end of the review
function M.review(client, deck, block)
  local review = {
    client = client,
    root = client.root_dir or client.config.root_dir,
    deck = deck,
    block = block,
    -- The scores the server accepted, by Logseq's score: 1, 3 and 5.
    counts = { [1] = 0, [3] = 0, [5] = 0 },
    preview = false,
    random = false,
    source = {},
    cards = {},
    total = 0,
    index = 1,
    phase = FRONT,
  }
  client:request(
    "workspace/executeCommand",
    { command = "lsg.deckCards", arguments = { { deck = deck } } },
    function(err, answer)
      vim.schedule(function()
        if err then
          vim.notify(err.message, vim.log.levels.WARN)
          return
        end
        review.source = answer.cards or {}
        review.total = answer.total or 0
        review.next_due = answer.nextDue ~= vim.NIL and answer.nextDue or nil
        arrange(review)
        review.empty = #review.cards == 0
        review.buf = vim.api.nvim_create_buf(false, true)
        vim.bo[review.buf].bufhidden = "wipe"
        vim.bo[review.buf].filetype = "markdown"
        local width = math.min(80, math.floor(vim.o.columns * 0.8))
        local height = math.min(20, math.floor(vim.o.lines * 0.6))
        review.win = vim.api.nvim_open_win(review.buf, true, {
          relative = "editor",
          width = width,
          height = height,
          row = math.floor((vim.o.lines - height) / 2) - 1,
          col = math.floor((vim.o.columns - width) / 2),
          style = "minimal",
          border = "rounded",
          title = title(review),
          title_pos = "center",
        })
        vim.wo[review.win].wrap = true
        vim.wo[review.win].linebreak = true
        M.current = review
        local function map(lhs, fn, desc)
          require("lsg.keymap").set("n", lhs, fn, { buffer = review.buf, nowait = true, silent = true, desc = desc })
        end
        map("s", function()
          local card = review.cards[review.index]
          if not card or review.busy then
            return
          end
          local after = next_phase(card, review.phase)
          -- A review scores the card once the answers show; a preview hides them again.
          if after ~= FRONT or review.preview then
            review.phase = after
            draw(review)
          end
        end, "Show answers")
        map("n", function()
          if review.preview and not review.busy and review.cards[review.index] then
            review.index = review.index + 1
            review.phase = FRONT
            review.notice = nil
            draw(review)
          end
        end, "Next card")
        map("R", function()
          reset(review)
        end, "Reset the card's schedule")
        map("P", function()
          if not review.busy then
            review.preview = not review.preview
            load(review)
          end
        end, "Preview every card")
        map("S", function()
          review.random = not review.random
          arrange(review)
          draw(review)
        end, "Shuffle the cards")
        for key, spec in pairs(scores) do
          map(key, function()
            score(review, key)
          end, spec[2])
        end
        map("q", function()
          close(review)
        end, "Close")
        map("<Esc>", function()
          close(review)
        end, "Close")
        draw(review)
      end)
    end
  )
end

-- The deck queries and `All`, with their counts, from the buffer's server, and `here`, the
-- deck of the `{{cards}}` block at `position` when one is given and the block has one.
---@param client vim.lsp.Client
---@param position? table a text document and a position in it
---@param callback fun(decks: {query: string, due: integer, total: integer}[], here: string?, here_block: table?)
local function decks(client, position, callback)
  client:request("workspace/executeCommand", { command = "lsg.cardDecks", arguments = { position or {} } }, function(err, answer)
    vim.schedule(function()
      if err then
        vim.notify(err.message, vim.log.levels.WARN)
        return
      end
      local here = answer.here
      local here_block = answer.hereBlock
      callback(
        answer.decks or {},
        here ~= vim.NIL and here or nil,
        here_block ~= nil and here_block ~= vim.NIL and here_block or nil
      )
    end)
  end, vim.api.nvim_get_current_buf())
end

-- `:Lsg cards [deck]` and `<localleader>f`: review the named deck, or the deck of the
-- `{{cards}}` block under the cursor, as a click on that block does in Logseq, or pick one.
---@param deck? string
---@param garden_client? vim.lsp.Client the client to ask, such as the start screen's garden client
function M.open(deck, garden_client)
  local client = garden_client or client_for(vim.api.nvim_get_current_buf())
  if not client then
    return
  end
  if deck and deck ~= "" then
    M.review(client, deck)
    return
  end
  local position = not garden_client and vim.lsp.util.make_position_params(0, client.offset_encoding) or nil
  local buf = vim.api.nvim_get_current_buf()
  decks(client, position, function(list, here, here_block)
    if here then
      if here_block and vim.api.nvim_buf_is_loaded(buf) then
        local row = vim.api.nvim_buf_call(buf, function()
          return vim.fn.byte2line(here_block.blockStart + 1)
        end)
        if row > 0 then
          here_block.bufnr = buf
          here_block.mark = vim.api.nvim_buf_set_extmark(buf, deck_ns, row - 1, 0, {})
        end
      end
      M.review(client, here, here_block)
      return
    end
    vim.ui.select(list, {
      prompt = "Review flashcards",
      format_item = function(item)
        return ("%s  %d/%d"):format(item.query, item.due, item.total)
      end,
    }, function(choice)
      if choice then
        M.review(client, choice.query)
      end
    end)
  end)
end

-- The deck queries for `:Lsg cards` completion.
---@return string[]
function M.complete()
  local client = server.client()
  if not client or not server.offers(client, "lsg.cardDecks") then
    return {}
  end
  local answer = client:request_sync(
    "workspace/executeCommand",
    { command = "lsg.cardDecks", arguments = { {} } },
    1000,
    vim.api.nvim_get_current_buf()
  )
  local result = answer and answer.result
  if not result then
    return {}
  end
  return vim.tbl_map(function(item)
    return item.query
  end, result.decks or {})
end

return M
