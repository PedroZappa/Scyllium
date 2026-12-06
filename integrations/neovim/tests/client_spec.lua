--- Phase 4a: headless tests for the protocol v1 client.
--- Run with scripts/test-neovim.sh from the repository root.

local client = require("scyllium.client")

local engine_bin = vim.env.SCYLLIUM_ENGINE_BIN
  or (vim.fn.getcwd() .. "/target/debug/scyllium-engine")
local counter = 0

local function socket_path(name)
  counter = counter + 1
  return string.format(
    "%s/scyllium-4a-%d-%d-%s.sock",
    vim.uv.os_tmpdir(),
    vim.uv.os_getpid(),
    counter,
    name
  )
end

local function unlink(path)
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

local function spawn_engine(path)
  local process = {}
  local handle, spawn_err = vim.uv.spawn(engine_bin, {
    env = spawn_env({ SCYLLIUM_SOCKET = path }),
  }, function(code)
    process.set_exit(code)
  end)
  assert(handle, "failed to spawn engine: " .. tostring(spawn_err))

  local exited = false
  local exit_code = nil
  process.exited = function()
    return exited
  end
  process.exit_code = function()
    return exit_code
  end
  process.set_exit = function(code)
    exit_code = code
    exited = true
  end
  process.stop = function()
    if not exited then
      pcall(handle.kill, handle, 15)
    end
  end
  return process
end

local function wait_for_exit(process, callback)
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

local function wait_for_socket(path)
  local ready = vim.wait(4000, function()
    return vim.uv.fs_stat(path) ~= nil
  end, 10)
  assert(ready, "engine socket was not ready: " .. path)
end

local function listen(path, on_connection)
  local server = vim.uv.new_pipe()
  local bind_ok, bind_err = server:bind(path)
  assert(bind_ok, "bind failed: " .. tostring(bind_err))
  local listen_err = server:listen(16, function(err)
    if err and err ~= 0 then
      return
    end
    local incoming = vim.uv.new_pipe()
    server:accept(incoming)
    on_connection(incoming)
  end)
  assert(listen_err == nil or listen_err == 0, "listen failed: " .. tostring(listen_err))
  return server
end

local tests = {}

local function test(name, fn)
  tests[#tests + 1] = { name = name, fn = fn }
end

local function guard(done, cleanup, fn)
  local ok, err = pcall(fn)
  if not ok then
    if cleanup then
      cleanup()
    end
    done(tostring(err))
  end
end

test("queries capabilities and status and shuts down the engine", function(done)
  local path = socket_path("query")
  local process = nil
  local connection = nil
  local function cleanup()
    if connection then
      connection:close()
      connection = nil
    end
    if process then
      process.stop()
    end
    unlink(path)
  end

  process = spawn_engine(path)
  wait_for_socket(path)

  client.connect(path, { timeout_ms = 2000 }, function(err, handle)
    guard(done, cleanup, function()
      assert(err == nil, "connect failed: " .. tostring(err and err.message))
      connection = handle

      connection:capabilities(function(cap_err, result)
        guard(done, cleanup, function()
          assert(cap_err == nil, "capabilities failed: " .. tostring(cap_err and cap_err.message))
          assert(result.protocol_version == 1, "unexpected protocol version")

          connection:status(function(status_err, status)
            guard(done, cleanup, function()
              assert(status_err == nil, "status failed: " .. tostring(status_err and status_err.message))
              assert(status.state == "running", "unexpected state: " .. tostring(status.state))

              connection:shutdown(function(shutdown_err, shutdown_result)
                guard(done, cleanup, function()
                  assert(shutdown_err == nil, "shutdown failed: " .. tostring(shutdown_err and shutdown_err.message))
                  assert(shutdown_result.state == "stopping", "unexpected shutdown state")
                  connection:close()
                  connection = nil
                  wait_for_exit(process, function(exit_err)
                    guard(done, cleanup, function()
                      assert(exit_err == nil, tostring(exit_err))
                      assert(process.exit_code() == 0, "engine exited with " .. tostring(process.exit_code()))
                      cleanup()
                      done()
                    end)
                  end)
                end)
              end)
            end)
          end)
        end)
      end)
    end)
  end)
end)

test("reports malformed responses explicitly", function(done)
  local path = socket_path("malformed")
  local server = nil
  local connection = nil
  local function cleanup()
    if connection then
      connection:close()
      connection = nil
    end
    if server then
      server:close()
      server = nil
    end
    unlink(path)
  end

  server = listen(path, function(pipe)
    pipe:read_start(function()
      pipe:write("not json\n")
    end)
  end)

  client.connect(path, { timeout_ms = 2000 }, function(err, handle)
    guard(done, cleanup, function()
      assert(err == nil, "connect failed: " .. tostring(err and err.message))
      connection = handle
      connection:status(function(response_err)
        guard(done, cleanup, function()
          assert(response_err ~= nil, "expected a malformed response error")
          assert(response_err.code == "malformed_response", "unexpected code: " .. tostring(response_err.code))
          cleanup()
          done()
        end)
      end)
    end)
  end)
end)

test("reports disconnection explicitly", function(done)
  local path = socket_path("disconnect")
  local server = nil
  local connection = nil
  local function cleanup()
    if connection then
      connection:close()
      connection = nil
    end
    if server then
      server:close()
      server = nil
    end
    unlink(path)
  end

  server = listen(path, function(pipe)
    pipe:read_start(function()
      pipe:close()
    end)
  end)

  client.connect(path, { timeout_ms = 2000 }, function(err, handle)
    guard(done, cleanup, function()
      assert(err == nil, "connect failed: " .. tostring(err and err.message))
      connection = handle
      connection:status(function(response_err)
        guard(done, cleanup, function()
          assert(response_err ~= nil, "expected a disconnect error")
          assert(response_err.code == "disconnected", "unexpected code: " .. tostring(response_err.code))
          cleanup()
          done()
        end)
      end)
    end)
  end)
end)

test("correlates out-of-order responses by request id", function(done)
  local path = socket_path("ordering")
  local server = nil
  local connection = nil
  local received = 0
  local function cleanup()
    if connection then
      connection:close()
      connection = nil
    end
    if server then
      server:close()
      server = nil
    end
    unlink(path)
  end

  server = listen(path, function(pipe)
    pipe:read_start(function(_, chunk)
      if not chunk then
        return
      end
      for _ in chunk:gmatch("\n") do
        received = received + 1
      end
      if received >= 2 then
        pipe:write('{"jsonrpc":"2.0","id":2,"result":{"state":"running"}}\n')
        pipe:write('{"jsonrpc":"2.0","id":1,"result":{"protocol_version":1}}\n')
      end
    end)
  end)

  client.connect(path, { timeout_ms = 2000 }, function(err, handle)
    guard(done, cleanup, function()
      assert(err == nil, "connect failed: " .. tostring(err and err.message))
      connection = handle
      local capabilities_result = nil
      local status_result = nil

      local function check()
        if not capabilities_result or not status_result then
          return
        end
        guard(done, cleanup, function()
          assert(capabilities_result.protocol_version == 1, "capabilities response was misrouted")
          assert(status_result.state == "running", "status response was misrouted")
          cleanup()
          done()
        end)
      end

      connection:capabilities(function(cap_err, result)
        guard(done, cleanup, function()
          assert(cap_err == nil, "capabilities failed: " .. tostring(cap_err and cap_err.message))
          capabilities_result = result
          check()
        end)
      end)

      connection:status(function(status_err, result)
        guard(done, cleanup, function()
          assert(status_err == nil, "status failed: " .. tostring(status_err and status_err.message))
          status_result = result
          check()
        end)
      end)
    end)
  end)
end)

local function run()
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

run()
