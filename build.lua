-- lazy.nvim runs this file after it installs or updates the plugin, when the plugin's spec names no
-- `build`: it downloads the `lsg` of the plugin's release, so `:Lazy` then `U` updates the plugin
-- and the `lsg` it runs together. lazy.nvim runs it in a coroutine, and each yield shows the
-- message in lazy.nvim's window and lets Neovim go on while the download runs.
local root = vim.fs.dirname(debug.getinfo(1, "S").source:sub(2))
local release = dofile(root .. "/lua/lsg/release.lua")

-- lazy.nvim resumes a build that yields on each pass of its loop, so the build yields once with
-- its message and then suspends until the download calls back.
local ok, async = pcall(require, "lazy.async")
local task = ok and async.running and async.running() or nil
local message = ("Downloading lsg %s"):format(release.version() or "")
if coroutine.isyieldable() then
  coroutine.yield({ msg = message, level = vim.log.levels.TRACE })
end
local done, failure, path = false, nil, nil
release.install(function(err, result)
  done, failure, path = true, err, result
  if task then
    task:resume()
  end
end)
while not done do
  if task then
    task:suspend()
  elseif coroutine.isyieldable() then
    coroutine.yield()
  else
    vim.wait(50)
  end
end
if failure then
  error(failure)
end
if not path and coroutine.isyieldable() then
  coroutine.yield({ msg = "lsg publishes no prebuilt lsg for this platform, so the plugin runs the lsg on PATH", level = vim.log.levels.WARN })
end
