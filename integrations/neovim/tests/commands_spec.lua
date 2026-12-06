--- Phase 4c: headless tests for Neovim commands and diagnostics.
--- Run with scripts/test-neovim.sh from the repository root.

local script_dir = debug.getinfo(1, "S").source:match("@(.*/)")
package.path = script_dir .. "?.lua;" .. package.path

local support = require("support")
local commands = require("scyllium.commands")

local tests = {}
local function test(name, fn)
  tests[#tests + 1] = { name = name, fn = fn }
end

test("status without a session reports not_connected", function(done)
  local controller = commands.new()
  controller:execute("status", {}, function(err)
    support.guard(done, nil, function()
      assert(err ~= nil, "expected an error")
      assert(err.code == "not_connected", "unexpected code: " .. tostring(err.code))
      assert(controller:diagnostics().last_error == err, "error was not recorded")
      done()
    end)
  end)
end)

test("start, status and stop manage an owned engine", function(done)
  local path = support.socket_path("commands-owned")
  local controller = commands.new()
  local function cleanup()
    if controller.session then
      if controller.session.owned then
        controller.session.process.stop()
      else
        controller.session:disconnect()
      end
    end
    support.unlink(path)
  end

  controller:execute("start", {
    socket_path = path,
    engine_bin = support.engine_bin,
    timeout_ms = 2000,
  }, function(start_err, start_message)
    support.guard(done, cleanup, function()
      assert(start_err == nil, "start failed: " .. tostring(start_err and start_err.message))
      assert(start_message:find(path, 1, true), "start did not report the socket path")
      assert(controller.session.owned, "engine should be owned")

      controller:execute("status", {}, function(status_err, status_message)
        support.guard(done, cleanup, function()
          assert(status_err == nil, "status failed: " .. tostring(status_err and status_err.message))
          assert(status_message:find("state=running", 1, true), "missing running state")
          assert(status_message:find("owned=true", 1, true), "missing ownership")

          controller:execute("stop", {}, function(stop_err, stop_message)
            support.guard(done, cleanup, function()
              assert(stop_err == nil, "stop failed: " .. tostring(stop_err and stop_err.message))
              assert(stop_message:find("stopped", 1, true), "stop did not report success")
              assert(controller.session == nil, "session was not cleared")
              cleanup()
              done()
            end)
          end)
        end)
      end)
    end)
  end)
end)

test("connect reconnects and stop refuses a shared engine", function(done)
  local path = support.socket_path("commands-shared")
  local engine = support.spawn_engine(path)
  local controller = commands.new()
  local function cleanup()
    if controller.session then
      controller.session:disconnect()
    end
    engine.stop()
    support.unlink(path)
  end

  support.wait_for_socket(path)
  controller:execute("start", {
    socket_path = path,
    engine_bin = support.engine_bin,
    timeout_ms = 2000,
  }, function(start_err)
    support.guard(done, cleanup, function()
      assert(start_err == nil, "start failed: " .. tostring(start_err and start_err.message))
      assert(not controller.session.owned, "existing engine must not be owned")

      controller:execute("connect", {
        retries = 1,
        retry_delay_ms = 10,
        timeout_ms = 500,
      }, function(connect_err, connect_message)
        support.guard(done, cleanup, function()
          assert(connect_err == nil, "connect failed: " .. tostring(connect_err and connect_err.message))
          assert(connect_message:find("reconnected", 1, true), "missing reconnect report")

          controller:execute("stop", {}, function(stop_err)
            support.guard(done, cleanup, function()
              assert(stop_err ~= nil, "shared engine must not be stopped")
              assert(stop_err.code == "not_owned", "unexpected code: " .. tostring(stop_err.code))
              assert(controller.session ~= nil, "session should remain after refused stop")
              cleanup()
              done()
            end)
          end)
        end)
      end)
    end)
  end)
end)

test("presentation commands report not implemented", function(done)
  local controller = commands.new()
  local actions = { "open", "close", "toggle" }
  local index = 0

  local function next_action()
    index = index + 1
    if index > #actions then
      controller:execute("modules", {}, function(err)
        support.guard(done, nil, function()
          assert(err ~= nil, "expected an unsupported command error")
          assert(err.code == "unsupported_command", "unexpected code: " .. tostring(err.code))
          done()
        end)
      end)
      return
    end

    controller:execute(actions[index], {}, function(err)
      support.guard(done, nil, function()
        assert(err ~= nil, "expected a not_implemented error for " .. actions[index])
        assert(err.code == "not_implemented", "unexpected code: " .. tostring(err.code))
        next_action()
      end)
    end)
  end

  next_action()
end)

test("plugin registers the user command and a status keymap", function(done)
  support.guard(done, nil, function()
    dofile(script_dir .. "../plugin/scyllium.lua")
    local user_commands = vim.api.nvim_get_commands({})
    assert(user_commands.Scyllium ~= nil, "Scyllium user command was not registered")
    assert(vim.fn.maparg("<leader>cs", "n") ~= "", "status keymap was not registered")
    done()
  end)
end)

test("user command reports errors through vim.notify", function(done)
  support.guard(done, nil, function()
    local original_notify = vim.notify
    local captured = nil
    vim.notify = function(message, level)
      captured = { message = message, level = level }
    end
    vim.cmd("Scyllium status")
    vim.notify = original_notify

    assert(captured ~= nil, "no notification was emitted")
    assert(captured.message:find("no Scyllium session is active", 1, true), "error text was not reported")
    assert(captured.level == vim.log.levels.ERROR, "wrong notification level")
    done()
  end)
end)

support.run(tests)
