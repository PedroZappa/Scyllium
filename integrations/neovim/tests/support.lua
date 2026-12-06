--- Shared helpers for headless Neovim integration tests.

local M = {}

M.engine_bin = vim.env.SCYLLIUM_ENGINE_BIN
  or (vim.fn.getcwd() .. "/target/debug/scyllium-engine")

local counter = 0

function M.socket_path(name)
  counter = counter + 1
  return string.format(
    "%s/scyllium-4b-%d-%d-%s.sock",
    vim.uv.os_tmpdir(),
    vim.uv.os_getpid(),
    counter,
    name
  )
end

function M.unlink(path)
  if vim.uv.fs_stat(path) then
    pcall(vim.uv.fs_unlink, path)
  end
end

local function spawn_env(overrides)
  local env = {}
  for key, value in pairs(vim.uv.os_environ() or {}) do
    if overrides[key] == nil then
      env[#env + 1] = key .. "=" .. value
    end
  end
  for key, value in pairs(overrides) do
    env[#env + 1] = key .. "=" .. value
  end
  return env
end

function M.spawn_engine(path)
  local process = {}
  local handle
  local spawn_err
  handle, spawn_err = vim.uv.spawn(M.engine_bin, {
    env = spawn_env({ SCYLLIUM_SOCKET = path }),
  }, function(code, signal)
    process.set_exit(code, signal)
    if not handle:is_closing() then
      handle:close()
    end
  end)
  assert(handle, "failed to spawn engine: " .. tostring(spawn_err))

  local exited = false
  local exit_code = nil
  local exit_signal = nil
  process.pid = handle:get_pid()
  process.exited = function()
    return exited
  end
  process.exit_code = function()
    return exit_code
  end
  process.set_exit = function(code, signal)
    exit_code = code
    exit_signal = signal
    exited = true
  end
  process.stop = function()
    if not exited then
      pcall(handle.kill, handle, 15)
    end
  end
  return process
end

function M.wait_for_socket(path)
  local ready = vim.wait(4000, function()
    return vim.uv.fs_stat(path) ~= nil
  end, 10)
  assert(ready, "engine socket was not ready: " .. path)
end

function M.wait_for_exit(process, callback)
  if process.exited() then
    callback(nil)
    return
  end

  local timer = vim.uv.new_timer()
  local elapsed = 0
  timer:start(10, 10, function()
    if process.exited() then
      timer:stop()
      timer:close()
      callback(nil)
    elseif elapsed >= 4000 then
      timer:stop()
      timer:close()
      callback("engine did not exit")
    else
      elapsed = elapsed + 10
    end
  end)
end

function M.guard(done, cleanup, fn)
  local ok, err = pcall(fn)
  if not ok then
    if cleanup then
      cleanup()
    end
    done(tostring(err))
  end
end

function M.run(tests)
  for _, case in ipairs(tests) do
    local finished = false
    local failure = nil
    local function done(err)
      if finished then
        return
      end
      finished = true
      failure = err
    end

    local ok, setup_err = pcall(case.fn, done)
    if not ok then
      done(tostring(setup_err))
    end

    local waited = vim.wait(6000, function()
      return finished
    end, 10)
    if not waited then
      done("timed out")
    end
    if failure then
      io.stderr:write("FAIL " .. case.name .. ": " .. tostring(failure) .. "\n")
      vim.cmd("qa!")
      return
    end
    io.stdout:write("ok - " .. case.name .. "\n")
  end
  vim.cmd("qa!")
end

return M
