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

test("presentation commands control the terminal surface", function(done)
  local controller = commands.new({ layout = "split", width = 50, height = 8 })
  local function cleanup()
    if controller.terminal:is_open() then
      controller.terminal:close(function() end)
    end
  end

  controller:execute("open", {}, function(err)
    support.guard(done, cleanup, function()
      assert(err == nil, "open failed: " .. tostring(err and err.message))
      local info = controller:diagnostics().terminal
      assert(info.open, "terminal surface did not open")
      assert(vim.api.nvim_win_is_valid(info.window), "terminal window is invalid")

      controller:execute("resize", { width = 60, height = 10 }, function(resize_err)
        support.guard(done, cleanup, function()
          assert(resize_err == nil, "resize failed: " .. tostring(resize_err and resize_err.message))
          info = controller:diagnostics().terminal
          assert(info.width == 60, "resize width was not recorded")
          assert(info.height == 10, "resize height was not recorded")

          controller:execute("close", {}, function(close_err)
            support.guard(done, cleanup, function()
              assert(close_err == nil, "close failed: " .. tostring(close_err and close_err.message))
              assert(not controller.terminal:is_open(), "terminal surface did not close")

              controller:execute("toggle", {}, function(toggle_err)
                support.guard(done, cleanup, function()
                  assert(toggle_err == nil, "toggle failed: " .. tostring(toggle_err and toggle_err.message))
                  assert(controller.terminal:is_open(), "toggle did not open the surface")
                  controller:execute("toggle", {}, function(second_err)
                    support.guard(done, cleanup, function()
                      assert(second_err == nil, "second toggle failed")
                      assert(not controller.terminal:is_open(), "toggle did not close the surface")

                      controller:execute("modules", {}, function(unsupported_err)
                        support.guard(done, cleanup, function()
                          assert(unsupported_err ~= nil, "expected an unsupported command error")
                          assert(unsupported_err.code == "unsupported_command", "unexpected code")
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
  end)
end)

test("plugin registers the user command and a status keymap", function(done)
  support.guard(done, nil, function()
    dofile(script_dir .. "../plugin/scyllium.lua")
    local user_commands = vim.api.nvim_get_commands({})
    assert(user_commands.Scyllium ~= nil, "Scyllium user command was not registered")
    assert(vim.fn.maparg("<leader>cs", "n") ~= "", "status keymap was not registered")
    assert(vim.fn.maparg("<leader>ct", "n") ~= "", "toggle keymap was not registered")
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
