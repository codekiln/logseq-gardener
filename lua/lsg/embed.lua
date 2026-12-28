-- The embed Logseq 0.10.15 writes when a person pastes a video or tweet URL: `{{video url}}` for a
-- YouTube, Loom, Vimeo or Bilibili URL and `{{twitter url}}` for a Twitter or X URL, so the video
-- plays and the tweet shows in place. Follows `wrap-macro-url` in Logseq's paste.cljs:
-- https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L49-L57
local M = {}

-- JavaScript's `\S`. Vim's `\S` matches all but a space and a tab. JavaScript's also refuses the
-- other characters it counts as space, such as a no-break space, so a URL copied from a web page
-- with one at its end gets no embed, as in Logseq.
local S = [=[[^ \t\r\n\f\v\u00a0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000\ufeff]]=]

-- Logseq's video regular expressions from frontend/util/text.cljs, in Vim's very magic syntax,
-- with `\C` for a case-sensitive match, `%(` for a group that captures nothing, and `S` for
-- JavaScript's `\S`. JavaScript's `[\w-]` is `[A-Za-z0-9_-]`, and `[\S^\?]` matches what `\S`
-- matches.
-- https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/text.cljs#L12-L23
local video_patterns = {
  -- YouTube
  [[\v\C^%(%(https?:)?//)?%(%(www|m).)?%(youtube.com|youtu.be|y2u.be|youtube-nocookie.com)%(/%([A-Za-z0-9_-]+\?v\=|embed/|v/)?)%([A-Za-z0-9_-]+)%(]] .. S .. [[+)?$]],
  -- Loom
  [[\v\C^%(%(https?:)?//)?%(%(www).)?%(loom.com)%(/%(share/|embed/))%([A-Za-z0-9_-]+)%(]] .. S .. [[+)?$]],
  -- Vimeo
  [[\v\C^%(%(https?:)?//)?%(%(www).)?%(player.vimeo.com|vimeo.com)%(/%(video/)?)%([A-Za-z0-9_-]+)%(]] .. S .. [[+)?$]],
  -- Bilibili
  [[\v\C^%(%(https?:)?//)?%(%(www).)?%(bilibili.com)%(/%(video/)?)%([A-Za-z0-9_-]+)%(\?p\=%(\d+))?%(]] .. S .. [[+)?$]],
}

local compiled

local function is_video(url)
  compiled = compiled or vim.tbl_map(vim.regex, video_patterns)
  for _, regex in ipairs(compiled) do
    if regex:match_str(url) then
      return true
    end
  end
  return false
end

-- Logseq wraps only text that its `url?` reads as a URL, which needs a scheme, so a video URL
-- written without `https://` stays as written. Of the schemes, only `http` and `https` reach a
-- match, because each pattern allows no other.
local function has_scheme(text)
  return text:match("^https?://") ~= nil
end

---Returns the macro Logseq writes when `text` is pasted, or nil when Logseq pastes `text` as it is.
---@param text string
---@return string?
function M.macro(text)
  if not has_scheme(text) or text:find("[\r\n]") then
    return nil
  end
  if is_video(text) then
    return "{{video " .. text .. "}}"
  end
  -- JavaScript's `.` in `^https://twitter\.com.*?$` matches anything but a line break.
  if text:match("^https://twitter%.com") or text:match("^https://x%.com") then
    return "{{twitter " .. text .. "}}"
  end
  return nil
end

return M
