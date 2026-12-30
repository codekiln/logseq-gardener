-- The `lsg` the plugin runs, from a fake release served from a `file://` folder: the download
-- leaves `bin/vX.Y.Z/lsg`, a wrong checksum leaves nothing, older releases are pruned to two, the
-- order of `cmd`, the plugin's own build, the download and `PATH`, and `build.lua` downloading in
-- a coroutine as lazy.nvim runs it. Run by `mise run lsp:nvim-check`, with Neovim's data folder in
-- the work folder.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local release = require("lsg.release")
local target = release.target()
if not target or jit.os == "Windows" then
  say("no prebuilt lsg for " .. jit.os .. " " .. jit.arch .. ", so the release checks are skipped")
  return
end

local function sh(cmd)
  local result = vim.system(cmd, { text = true }):wait()
  if result.code ~= 0 then
    fail(table.concat(cmd, " ") .. ": " .. (result.stderr or ""))
  end
  return result.stdout
end

local work = vim.fn.tempname()
local releases = work .. "/releases"

-- A release `version` whose `lsg` prints that version. `checksum` replaces the right one. `flat`
-- puts the files at the archive's root, as cargo-dist's `.zip` for Windows does.
local function publish(version, checksum, flat)
  local folder = ("%s/v%s"):format(releases, version)
  local inner = ("%s/logseq-gardener-%s"):format(folder, target)
  vim.fn.mkdir(inner, "p")
  vim.fn.writefile({ "#!/bin/sh", "echo lsg " .. version }, inner .. "/lsg")
  vim.uv.fs_chmod(inner .. "/lsg", 493)
  vim.fn.writefile({ "notes" }, inner .. "/README.md")
  local name = ("logseq-gardener-%s.tar.xz"):format(target)
  if flat then
    sh({ "tar", "-cJf", folder .. "/" .. name, "-C", inner, "lsg", "README.md" })
  else
    sh({ "tar", "-cJf", folder .. "/" .. name, "-C", folder, "logseq-gardener-" .. target })
  end
  local cmd, parse = release.checksum_command(folder .. "/" .. name)
  local hash = checksum or parse(sh(cmd))
  vim.fn.writefile({ hash .. " *" .. name }, folder .. "/" .. name .. ".sha256")
end

-- A plugin folder at `version`, with this checkout's `release.lua` and `build.lua`, its downloads
-- pointed at the fake releases.
local root = vim.fs.dirname(vim.fs.dirname(vim.fs.dirname(debug.getinfo(1, "S").source:sub(2))))
local plugin = work .. "/plugin"
local function plugin_at(version)
  vim.fn.mkdir(plugin .. "/lua/lsg", "p")
  vim.fn.writefile({ "[package]", 'name = "logseq-gardener"', ('version = "%s"'):format(version) }, plugin .. "/Cargo.toml")
  local source = table.concat(vim.fn.readfile(root .. "/lua/lsg/release.lua"), "\n")
  local base = "file://" .. releases
  source = source:gsub('M%.base_url = "[^"]+"', function()
    return ('M.base_url = "%s"'):format(base)
  end)
  vim.fn.writefile(vim.split(source, "\n"), plugin .. "/lua/lsg/release.lua")
  vim.fn.writefile(vim.fn.readfile(root .. "/build.lua"), plugin .. "/build.lua")
end

release.root = plugin
release.base_url = "file://" .. releases
plugin_at("9.9.9")
publish("9.9.9")

local function install()
  local done, err, path = false, nil, nil
  release.install(function(e, p)
    done, err, path = true, e, p
  end)
  if not vim.wait(20000, function()
    return done
  end, 20) then
    fail("the download did not end")
  end
  return err, path
end

-- With no download yet, the plugin would run the lsg on PATH, this checkout's build, and download.
local choice = release.choose(nil)
if not choice.download or choice.source ~= "path" then
  fail("before a download, choose gave " .. vim.inspect(choice))
end

local err, path = install()
local expected = release.bin_dir() .. "/v9.9.9/lsg"
if err or path ~= expected or vim.fn.executable(expected) ~= 1 then
  fail(("the download gave %s, %s"):format(err, path))
end
if vim.trim(sh({ expected, "--version" })) ~= "lsg 9.9.9" then
  fail("the downloaded lsg is not the release's")
end
choice = release.choose(nil)
if choice.source ~= "release" or choice.cmd[1] ~= expected or choice.cmd[2] ~= "lsp" or choice.download then
  fail("after the download, choose gave " .. vim.inspect(choice))
end
say("the plugin downloads the lsg of its release to " .. expected .. " and runs it")

choice = release.choose({ "lsg", "lsp" })
if choice.source ~= "option" or choice.cmd[1] ~= "lsg" or choice.download then
  fail("with cmd set, choose gave " .. vim.inspect(choice))
end
say("the cmd option wins over the download")

vim.fn.mkdir(plugin .. "/target/release", "p")
vim.fn.writefile({ "#!/bin/sh", "echo lsg 9.9.9" }, plugin .. "/target/release/lsg")
vim.uv.fs_chmod(plugin .. "/target/release/lsg", 493)
choice = release.choose(nil)
if choice.source ~= "build" or choice.cmd[1] ~= plugin .. "/target/release/lsg" then
  fail("with a build in the plugin's folder, choose gave " .. vim.inspect(choice))
end
vim.fn.delete(plugin .. "/target", "rf")
say("a build in the plugin's folder wins over the download")

-- A checksum that differs leaves no release folder.
plugin_at("9.9.8")
publish("9.9.8", string.rep("0", 64))
err, path = install()
if not err or not err:find("checksum", 1, true) or path then
  fail("a wrong checksum gave " .. vim.inspect({ err, path }))
end
if vim.uv.fs_stat(release.bin_dir() .. "/v9.9.8") then
  fail("a wrong checksum left " .. release.bin_dir() .. "/v9.9.8")
end
if release.state.error ~= err then
  fail(":checkhealth lsg would not see the failed download")
end
say("a download whose checksum differs is refused: " .. err)

-- A failed download falls back to the lsg on PATH.
local ready
release.resolve(nil, function(cmd)
  ready = cmd
end)
if not vim.wait(20000, function()
  return ready ~= nil
end, 20) then
  fail("resolve never called back after a failed download")
end
if ready[1] ~= vim.fn.exepath("lsg") or release.state.source ~= "path" then
  fail("after a failed download, resolve gave " .. vim.inspect(ready))
end
say("after a failed download, the plugin runs the lsg on PATH")

-- Older releases: two stay.
for _, version in ipairs({ "9.9.6", "9.9.7" }) do
  local dir = release.bin_dir() .. "/v" .. version
  vim.fn.mkdir(dir, "p")
  vim.fn.writefile({ "#!/bin/sh" }, dir .. "/lsg")
  vim.uv.fs_chmod(dir .. "/lsg", 493)
end
vim.fn.delete(release.bin_dir() .. "/v9.9.9", "rf")
plugin_at("9.9.9")
err = install()
if err then
  fail(err)
end
local left = release.downloaded()
if not vim.deep_equal(left, { "9.9.9", "9.9.7" }) then
  fail("after the download, the release folders are " .. vim.inspect(left))
end
say("after a download, the two newest release folders stay")

-- An archive with its files at the root, as the Windows `.zip` has.
plugin_at("9.9.10")
publish("9.9.10", nil, true)
err, path = install()
if err or vim.trim(sh({ release.bin_dir() .. "/v9.9.10/lsg", "--version" })) ~= "lsg 9.9.10" then
  fail("an archive with lsg at its root gave " .. vim.inspect({ err, path }))
end
vim.fn.delete(release.bin_dir() .. "/v9.9.10", "rf")
plugin_at("9.9.9")
say("an archive with lsg at its root, as the Windows zip has, downloads too")

-- build.lua, as lazy.nvim runs it: in a coroutine that yields while the download runs.
vim.fn.delete(release.bin_dir() .. "/v9.9.9", "rf")
local build = loadfile(plugin .. "/build.lua")
local co = coroutine.create(build)
local yields, finished = 0, false
local ok, message = coroutine.resume(co)
while ok and coroutine.status(co) ~= "dead" do
  yields = yields + 1
  vim.wait(10)
  ok, message = coroutine.resume(co)
end
finished = ok
if not finished then
  fail("build.lua failed: " .. tostring(message))
end
if yields == 0 or vim.fn.executable(release.bin_dir() .. "/v9.9.9/lsg") ~= 1 then
  fail(("build.lua yielded %d times and left no lsg"):format(yields))
end
say("build.lua downloads the release's lsg and yields to lazy.nvim while it waits")

vim.fn.delete(work, "rf")
vim.cmd("qall!")
