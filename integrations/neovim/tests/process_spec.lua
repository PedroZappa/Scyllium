--- Phase 4b: headless tests for engine discovery, ownership and reconnection.
--- Run with scripts/test-neovim.sh from the repository root.

local script_dir = debug.getinfo(1, "S").source:match("@(.*/)")
package.path = script_dir .. "?.lua;" .. package.path

local support = require("support")
local client = require("scyllium.client")
local process = require("scyllium.process")

local tests = {}
local function test(name, fn)
  tests[#tests + 1] = { name = name, fn = fn }
end

test("reuses a live engine without owning it", function(done)
  local path = support.socket_path("reuse")
  local engine = support.spawn_engine(path)
  local session = nil
  local function cleanup()
    if session then
      session:disconnect()
    end
    engine.stop()
    support.unlink(path)
  end

  support.wait_for_socket(path)
  process.acquire({
    socket_path = path,
    engine_bin = support.engine_bin,
    timeout_ms = 2000,
  }, function(err, acquired)
    support.guard(done, cleanup, function()
      assert(err == nil, "acquire failed: " .. tostring(err and err.message))
      session = acquired
      assert(session.owned == false, "existing engine must not be owned")
      assert(session.pid == nil, "reused engine must not expose a PID")

      session.client:status(function(status_err, status)
        support.guard(done, cleanup, function()
          assert(status_err == nil, "status failed: " .. tostring(status_err and status_err.message))
          assert(status.state == "running", "unexpected state: " .. tostring(status.state))

          session:stop(function(stop_err)
            support.guard(done, cleanup, function()
              assert(stop_err ~= nil, "shared engine must not be stopped")
              assert(stop_err.code == "not_owned", "unexpected code: " .. tostring(stop_err.code))
              assert(not engine.exited(), "shared engine was stopped")

              session:disconnect()
              client.connect(path, { timeout_ms = 2000 }, function(direct_err, direct)
                support.guard(done, cleanup, function()
                  assert(direct_err == nil, "engine stopped after client disconnect")
                  direct:status(function(again_err, again)
                    support.guard(done, cleanup, function()
                      assert(again_err == nil, "status after reconnect failed")
                      assert(again.state == "running", "unexpected state after reconnect")
                      direct:shutdown(function(shutdown_err)
                        support.guard(done, cleanup, function()
                          assert(shutdown_err == nil, "cleanup shutdown failed")
                          direct:close()
                          support.wait_for_exit(engine, function(exit_err)
                            support.guard(done, cleanup, function()
                              assert(exit_err == nil, tostring(exit_err))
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
  end)
end)

test("detects a stale socket without deleting it", function(done)
  local path = support.socket_path("stale")
  local stale = assert(io.open(path, "w"))
  stale:write("stale")
  stale:close()
  local session = nil
  local function cleanup()
    if session then
      session:disconnect()
    end
    support.unlink(path)
    if session and session.socket_path ~= path then
      support.unlink(session.socket_path)
    end
  end

  process.acquire({
    socket_path = path,
    engine_bin = support.engine_bin,
    timeout_ms = 2000,
  }, function(err, acquired)
    support.guard(done, cleanup, function()
      assert(err == nil, "acquire failed: " .. tostring(err and err.message))
      session = acquired
      assert(session.owned, "new engine should be owned")
      assert(session.socket_path ~= path, "stale path must not be reused")
      assert(session.pid ~= nil, "owned engine should expose a PID")
      assert(vim.uv.fs_stat(path) ~= nil, "stale socket must not be deleted")

      session.client:status(function(status_err, status)
        support.guard(done, cleanup, function()
          assert(status_err == nil, "status failed: " .. tostring(status_err and status_err.message))
          assert(status.state == "running", "unexpected state: " .. tostring(status.state))

          session:stop(function(stop_err)
            support.guard(done, cleanup, function()
              assert(stop_err == nil, "stop failed: " .. tostring(stop_err and stop_err.message))
              assert(vim.uv.fs_stat(session.socket_path) == nil, "owned socket was not removed")
              cleanup()
              done()
            end)
          end)
        end)
      end)
    end)
  end)
end)

test("reconnects a dropped owned connection", function(done)
  local path = support.socket_path("reconnect")
  local session = nil
  local function cleanup()
    if session then
      session:disconnect()
      if session.owned and not session.process.exited then
        session.process.stop()
      end
    end
    support.unlink(path)
  end

  process.acquire({
    socket_path = path,
    engine_bin = support.engine_bin,
    timeout_ms = 2000,
  }, function(err, acquired)
    support.guard(done, cleanup, function()
      assert(err == nil, "acquire failed: " .. tostring(err and err.message))
      session = acquired
      session.client:close()

      session:reconnect({
        retries = 2,
        retry_delay_ms = 10,
        timeout_ms = 500,
      }, function(reconnect_err, new_client)
        support.guard(done, cleanup, function()
          assert(reconnect_err == nil, "reconnect failed: " .. tostring(reconnect_err and reconnect_err.message))
          assert(new_client == session.client, "session did not adopt the new client")
          session.client:status(function(status_err, status)
            support.guard(done, cleanup, function()
              assert(status_err == nil, "status after reconnect failed")
              assert(status.state == "running", "unexpected state after reconnect")
              session:stop(function(stop_err)
                support.guard(done, cleanup, function()
                  assert(stop_err == nil, "stop failed: " .. tostring(stop_err and stop_err.message))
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

test("reports reconnect failure after an owned process exits", function(done)
  local path = support.socket_path("exited")
  local session = nil
  local function cleanup()
    support.unlink(path)
  end

  process.acquire({
    socket_path = path,
    engine_bin = support.engine_bin,
    timeout_ms = 2000,
  }, function(err, acquired)
    support.guard(done, cleanup, function()
      assert(err == nil, "acquire failed: " .. tostring(err and err.message))
      session = acquired
      session:stop(function(stop_err)
        support.guard(done, cleanup, function()
          assert(stop_err == nil, "stop failed: " .. tostring(stop_err and stop_err.message))
          session:reconnect({
            retries = 2,
            retry_delay_ms = 10,
            timeout_ms = 200,
          }, function(reconnect_err)
            support.guard(done, cleanup, function()
              assert(reconnect_err ~= nil, "expected a reconnect error")
              assert(
                reconnect_err.code == "process_exited" or reconnect_err.code == "reconnect_failed",
                "unexpected code: " .. tostring(reconnect_err.code)
              )
              cleanup()
              done()
            end)
          end)
        end)
      end)
    end)
  end)
end)

support.run(tests)
