-- Reads an image from the system clipboard.
--
-- The tools, their order and their arguments follow img-clip.nvim by Håkon Harnes, MIT
-- licensed: https://github.com/HakonHarnes/img-clip.nvim/blob/99848daf80/lua/img-clip/clipboard.lua
-- Unlike img-clip, each tool runs without a shell, so a path with a quote or a space needs no
-- escaping.
local M = {}

-- The tools looked for, named in the warning when none applies.
M.tools = { "wl-paste", "xclip", "pngpaste", "powershell.exe" }

local function executable(name)
  return vim.fn.executable(name) == 1
end

-- The clipboard tool for this session, or nil.
---@return string?
function M.tool()
  if vim.fn.has("win32") == 1 and executable("powershell.exe") then
    return "powershell.exe"
  elseif vim.fn.has("mac") == 1 then
    return executable("pngpaste") and "pngpaste" or nil
  elseif os.getenv("WAYLAND_DISPLAY") and executable("wl-paste") then
    return "wl-paste"
  elseif os.getenv("DISPLAY") and executable("xclip") then
    return "xclip"
  end
  return nil
end

local function run(argv)
  local ok, result = pcall(function()
    return vim.system(argv, { text = false }):wait(10000)
  end)
  if not ok then
    return { code = 1, stdout = "", stderr = tostring(result) }
  end
  return result
end

-- A PowerShell script that loads Windows Forms and then runs `body`.
local function powershell(body)
  return {
    "powershell.exe",
    "-NoProfile",
    "-Command",
    "Add-Type -AssemblyName System.Windows.Forms; Add-Type -AssemblyName System.Drawing; " .. body,
  }
end

-- Whether the clipboard holds a PNG image, as `tool` reports it.
---@param tool string
---@return boolean
function M.has_image(tool)
  if tool == "wl-paste" then
    local result = run({ "wl-paste", "--list-types" })
    return result.code == 0 and (result.stdout or ""):find("image/png", 1, true) ~= nil
  elseif tool == "xclip" then
    local result = run({ "xclip", "-selection", "clipboard", "-t", "TARGETS", "-o" })
    return result.code == 0 and (result.stdout or ""):find("image/png", 1, true) ~= nil
  elseif tool == "pngpaste" then
    return run({ "pngpaste", "-" }).code == 0
  elseif tool == "powershell.exe" then
    local result = run(powershell("if ([System.Windows.Forms.Clipboard]::GetImage()) { exit 0 } else { exit 1 }"))
    return result.code == 0
  end
  return false
end

-- Saves the clipboard's image as a PNG file at `path`. Returns nil, or an error message.
---@param tool string
---@param path string
---@return string?
function M.save(tool, path)
  local result
  if tool == "powershell.exe" then
    local quoted = "'" .. path:gsub("'", "''") .. "'"
    result = run(powershell(
      "$image = [System.Windows.Forms.Clipboard]::GetImage(); if (-not $image) { exit 1 }; $image.Save("
        .. quoted
        .. ", [System.Drawing.Imaging.ImageFormat]::Png)"
    ))
  else
    local argv = ({
      ["wl-paste"] = { "wl-paste", "--type", "image/png" },
      xclip = { "xclip", "-selection", "clipboard", "-o", "-t", "image/png" },
      pngpaste = { "pngpaste", "-" },
    })[tool]
    if not argv then
      return "no clipboard tool"
    end
    result = run(argv)
    if result.code == 0 and result.stdout and #result.stdout > 0 then
      local file, open_error = io.open(path, "wb")
      if not file then
        return open_error
      end
      file:write(result.stdout)
      file:close()
      return nil
    end
  end
  if result.code == 0 and vim.uv.fs_stat(path) then
    return nil
  end
  os.remove(path)
  local message = vim.trim(result.stderr or "")
  return message ~= "" and message or (tool .. " exited with " .. tostring(result.code))
end

return M
