-- The `lsg` the plugin runs: the `lsg` of the plugin's own release, downloaded from that release on
-- GitHub, as blink.cmp downloads its fuzzy matcher, so `:Lazy` then `U` updates both together.
-- lazy.nvim runs the download from `build.lua` after it installs or updates the plugin; `setup`
-- runs it when the release's `lsg` is missing. See openspec/specs/neovim-plugin, "Run the lsg of
-- the plugin's own release".
local M = {}

-- Where the releases' archives are. Tests point it at a `file://` folder.
M.base_url = "https://github.com/codekiln/logseq-gardener/releases/download"

-- How many release folders stay in `M.bin_dir()` after a download: the new one, and the one a
-- Neovim still running the previous release starts again if its server restarts.
M.keep = 2

local windows = jit.os == "Windows"
M.exe = windows and "lsg.exe" or "lsg"

-- The plugin's folder: three folders above this file, `lua/lsg/release.lua`.
M.root = vim.fs.dirname(vim.fs.dirname(vim.fs.dirname(debug.getinfo(1, "S").source:sub(2))))

-- What `setup` chose, for `:checkhealth lsg`: where the `lsg` came from, its path, whether a
-- download runs, and why the last download failed.
---@class lsg.ReleaseState
---@field source? "option"|"build"|"release"|"path"|"earlier"|"none"
---@field path? string
---@field downloading? boolean
---@field error? string
---@field target? string
M.state = {}

-- The plugin's version: `version` in the `Cargo.toml` at the plugin's root, which each release
-- updates.
---@param root? string
---@return string?
function M.version(root)
  local ok, lines = pcall(vim.fn.readfile, (root or M.root) .. "/Cargo.toml")
  if not ok then
    return nil
  end
  for _, line in ipairs(lines) do
    local version = line:match('^version%s*=%s*"([^"]+)"')
    if version then
      return version
    end
  end
end

-- The cargo-dist target lsg publishes for this platform, or nil when it publishes none. The
-- targets are the ones in `dist-workspace.toml`.
---@param os? string `jit.os`
---@param arch? string `jit.arch`
---@return string?
function M.target(os, arch)
  os, arch = os or jit.os, arch or jit.arch
  if os == "Linux" and arch == "x64" then
    -- The Linux build links glibc, so a musl system such as Alpine can't run it.
    if vim.uv.fs_stat("/lib/ld-musl-x86_64.so.1") then
      return nil
    end
    return "x86_64-unknown-linux-gnu"
  elseif os == "OSX" and arch == "arm64" then
    return "aarch64-apple-darwin"
  elseif os == "OSX" and arch == "x64" then
    return "x86_64-apple-darwin"
  elseif os == "Windows" and arch == "x64" then
    return "x86_64-pc-windows-msvc"
  end
end

-- The folder the downloaded releases go in, one folder for each: `v0.0.210/lsg`.
function M.bin_dir()
  return vim.fs.joinpath(vim.fn.stdpath("data"), "lsg", "bin")
end

---@param version string
function M.path(version)
  return vim.fs.joinpath(M.bin_dir(), "v" .. version, M.exe)
end

-- `lsg` built in the plugin's own folder, as in a checkout of the repository.
function M.build_path()
  return vim.fs.joinpath(M.root, "target", "release", M.exe)
end

local function executable(path)
  return path ~= nil and vim.fn.executable(path) == 1
end

-- The release folders in `M.bin_dir()`, newest first.
---@return string[]
function M.downloaded()
  local versions = {}
  for name, kind in vim.fs.dir(M.bin_dir()) do
    local version = kind == "directory" and name:match("^v(%d+%.%d+%.%d+)$")
    if version and executable(M.path(version)) then
      versions[#versions + 1] = version
    end
  end
  table.sort(versions, function(a, b)
    return vim.version.lt(b, a)
  end)
  return versions
end

-- The `lsg` to run when the release's own can't: the one on `PATH`, else the newest downloaded.
---@return string? path, "path"|"earlier"|nil source
function M.fallback()
  local found = vim.fn.exepath("lsg")
  if found ~= "" then
    return found, "path"
  end
  local newest = M.downloaded()[1]
  if newest then
    return M.path(newest), "earlier"
  end
end

-- Choose the `lsg` to run, as design decision 3 of plugin-downloads-its-lsg says: the `cmd`
-- option, the plugin's own build, the release's download, then the fallback. `download` is true
-- when the release's `lsg` is missing and this platform has one to download.
---@param cmd? string[] the `cmd` option
---@return { cmd: string[], source: string, path?: string, download: boolean }
function M.choose(cmd)
  if cmd then
    return { cmd = cmd, source = "option", path = vim.fn.exepath(cmd[1]), download = false }
  end
  if executable(M.build_path()) then
    return { cmd = { M.build_path(), "lsp" }, source = "build", path = M.build_path(), download = false }
  end
  local version, target = M.version(), M.target()
  if version and target and executable(M.path(version)) then
    return { cmd = { M.path(version), "lsp" }, source = "release", path = M.path(version), download = false }
  end
  local path, source = M.fallback()
  return {
    cmd = { path or "lsg", "lsp" },
    source = source or "none",
    path = path,
    download = version ~= nil and target ~= nil,
  }
end

-- Run a command and call `done(err, result)` on the main loop.
local function run(cmd, done)
  local ok, err = pcall(vim.system, cmd, { text = true }, vim.schedule_wrap(function(result)
    if result.code ~= 0 then
      done(("%s failed: %s"):format(cmd[1], vim.trim(result.stderr or "")))
    else
      done(nil, result)
    end
  end))
  if not ok then
    vim.schedule(function()
      done(("%s could not run: %s"):format(cmd[1], err))
    end)
  end
end

-- The command that prints a file's SHA-256, and how to read the hash from what it prints.
---@param file string
---@return string[]?, fun(stdout: string): string?
function M.checksum_command(file)
  if vim.fn.executable("sha256sum") == 1 then
    return { "sha256sum", file }, function(out)
      return out:match("^(%x+)")
    end
  elseif vim.fn.executable("shasum") == 1 then
    return { "shasum", "-a", "256", file }, function(out)
      return out:match("^(%x+)")
    end
  elseif vim.fn.executable("certutil") == 1 then
    return { "certutil", "-hashfile", file, "SHA256" }, function(out)
      local line = vim.split(out, "\r?\n")[2] or ""
      return line:gsub("%s", ""):match("^(%x+)$")
    end
  end
  return nil, function() end
end

-- Remove every release folder but the newest `M.keep`, and the temporary folder of any download
-- that started more than a day ago, which a Neovim that quit mid-download left behind.
function M.prune()
  for i, version in ipairs(M.downloaded()) do
    if i > M.keep then
      vim.fn.delete(vim.fs.joinpath(M.bin_dir(), "v" .. version), "rf")
    end
  end
  for name, kind in vim.fs.dir(M.bin_dir()) do
    local folder = vim.fs.joinpath(M.bin_dir(), name)
    local stat = kind == "directory" and name:match("^%.download%-") and vim.uv.fs_stat(folder)
    if stat and os.time() - stat.mtime.sec > 86400 then
      vim.fn.delete(folder, "rf")
    end
  end
end

-- `tar`, which unpacks the `.tar.xz` and, on Windows, the `.zip`. On Windows, the `tar.exe` that
-- Windows ships reads a `.zip`; Git for Windows' GNU tar, which can come first on `PATH`, can't.
function M.tar()
  local system = windows and vim.env.SystemRoot and vim.fs.joinpath(vim.env.SystemRoot, "System32", "tar.exe")
  if system and vim.uv.fs_stat(system) then
    return system
  end
  return "tar"
end

-- Download the `lsg` of `version` for `target`, check its checksum, and put it at `M.path(version)`.
-- Calls `done(err, path)` on the main loop.
---@param version string
---@param target string
---@param done fun(err?: string, path?: string)
function M.download(version, target, done)
  local dir = M.bin_dir()
  vim.fn.mkdir(dir, "p")
  local tmp = vim.uv.fs_mkdtemp(vim.fs.joinpath(dir, ".download-XXXXXX"))
  if not tmp then
    return vim.schedule(function()
      done("could not make a folder in " .. dir)
    end)
  end
  local function finish(err, path)
    vim.fn.delete(tmp, "rf")
    if not err then
      M.prune()
    end
    done(err, path)
  end
  local name = ("logseq-gardener-%s%s"):format(target, windows and ".zip" or ".tar.xz")
  local url = ("%s/v%s/%s"):format(M.base_url, version, name)
  local archive = vim.fs.joinpath(tmp, name)
  -- A network that hangs, such as a stalled connection, fails the download instead of holding the
  -- server back until curl gives up.
  local curl = { "curl", "--fail", "--location", "--silent", "--show-error", "--connect-timeout", "15",
    "--speed-limit", "1024", "--speed-time", "30", "--output" }
  run(vim.list_extend(vim.deepcopy(curl), { archive, url }), function(err)
    if err then
      return finish(("could not download %s: %s"):format(url, err))
    end
    run(vim.list_extend(vim.deepcopy(curl), { archive .. ".sha256", url .. ".sha256" }), function(err2)
      if err2 then
        return finish(("could not download %s.sha256: %s"):format(url, err2))
      end
      local expected = (vim.fn.readfile(archive .. ".sha256")[1] or ""):match("^(%x+)")
      local cmd, parse = M.checksum_command(archive)
      if not cmd then
        return finish("no sha256sum, shasum or certutil to check the checksum of " .. name)
      end
      run(cmd, function(err3, result)
        local actual = not err3 and parse(result.stdout or "")
        if not actual then
          return finish(("could not compute the checksum of %s: %s"):format(name, err3 or "no hash printed"))
        end
        if not expected or actual:lower() ~= expected:lower() then
          return finish(("the checksum of %s is %s, but the release says %s"):format(name, actual, expected or "nothing"))
        end
        run({ M.tar(), "-xf", archive, "-C", tmp }, function(err4)
          if err4 then
            return finish(("could not unpack %s: %s"):format(name, err4))
          end
          -- A `.tar.xz` holds the folder `logseq-gardener-<target>/`; a `.zip` holds the files at its root.
          local unpacked = vim.fs.joinpath(tmp, "logseq-gardener-" .. target, M.exe)
          if not vim.uv.fs_stat(unpacked) then
            unpacked = vim.fs.joinpath(tmp, M.exe)
          end
          local out = vim.fs.joinpath(tmp, "v" .. version)
          vim.fn.mkdir(out, "p")
          if not vim.uv.fs_rename(unpacked, vim.fs.joinpath(out, M.exe)) then
            return finish(("%s holds no %s"):format(name, M.exe))
          end
          -- A rename puts the whole folder in place at once, so another Neovim never runs half a
          -- binary. When another Neovim finished first, its folder stays.
          local final = vim.fs.dirname(M.path(version))
          if not vim.uv.fs_rename(out, final) and not executable(M.path(version)) then
            return finish("could not move the download to " .. final)
          end
          finish(nil, M.path(version))
        end)
      end)
    end)
  end)
end

-- The download `setup` or `build.lua` started, so a second caller waits for the same one.
local waiting = nil

-- Download the `lsg` of the plugin's release when it is missing. Calls `done(err, path)`, with
-- neither when the platform has no prebuilt `lsg`.
---@param done fun(err?: string, path?: string)
function M.install(done)
  local version, target = M.version(), M.target()
  if not version or not target then
    return vim.schedule(done)
  end
  if executable(M.path(version)) then
    return vim.schedule(function()
      done(nil, M.path(version))
    end)
  end
  if waiting then
    waiting[#waiting + 1] = done
    return
  end
  waiting = { done }
  M.state.downloading = true
  M.download(version, target, function(err, path)
    local callbacks = waiting or {}
    waiting = nil
    M.state.downloading = false
    M.state.error = err
    for _, callback in ipairs(callbacks) do
      callback(err, path)
    end
  end)
end

-- Choose the `lsg` for `setup` and call `ready(cmd)` with its command: at once when it is there,
-- or after downloading the release's `lsg`. A failed download warns once and runs the fallback.
---@param cmd? string[] the `cmd` option
---@param ready fun(cmd: string[])
function M.resolve(cmd, ready)
  local choice = M.choose(cmd)
  M.state = { source = choice.source, path = choice.path, target = M.target() }
  if not choice.download then
    return ready(choice.cmd)
  end
  local version = M.version()
  vim.notify(("lsg: downloading lsg %s for the plugin"):format(version), vim.log.levels.INFO)
  M.install(function(err, path)
    if path then
      M.state.source, M.state.path = "release", path
      vim.notify(("lsg: downloaded lsg %s"):format(version), vim.log.levels.INFO)
      return ready({ path, "lsp" })
    end
    local fallback = choice.path and ("the lsg at " .. choice.path) or "no lsg"
    vim.notify(
      ("lsg: could not download lsg %s, so the plugin runs %s. See :checkhealth lsg\n%s"):format(version, fallback, err or ""),
      vim.log.levels.WARN
    )
    ready(choice.cmd)
  end)
end

return M
