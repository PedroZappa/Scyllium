--- Phase 4d: headless tests for the text-only Neovim terminal surface.

local script_dir = debug.getinfo(1, "S").source:match("@(.*/)")
package.path = script_dir .. "?.lua;" .. package.path

local support = require("support")
local terminal = require("scyllium.terminal")

local tests = {}
local function test(name, fn)
  tests[#tests + 1] = { name = name, fn = fn }
end

local function cleanup_surface(surface)
  if surface:is_open() then
    pcall(function()
      surface:close(function() end)
    end)
  end
end

test("opens, writes and resizes a split terminal", function(done)
  local surface = terminal.new({ layout = "split", width = 60, height = 10 })
  local original_win = vim.api.nvim_get_current_win()
  local function cleanup()
    cleanup_surface(surface)
  end

  surface:open({}, function(err)
    support.guard(done, cleanup, function()
      assert(err == nil, "open failed: " .. tostring(err and err.message))
      assert(surface:is_open(), "surface is not open")
      assert(vim.api.nvim_buf_get_option(surface.buf, "buftype") == "terminal", "buffer is not terminal")
      assert(vim.api.nvim_win_get_height(surface.win) == 10, "split height was not applied")

      surface:write("STATE running\n", function(write_err)
        support.guard(done, cleanup, function()
          assert(write_err == nil, "write failed: " .. tostring(write_err and write_err.message))
          vim.defer_fn(function()
            support.guard(done, cleanup, function()
              local lines = vim.api.nvim_buf_get_lines(surface.buf, 0, -1, false)
              local content = table.concat(lines, "\n")
              assert(content:find("STATE running", 1, true), "written text is missing")
              assert(not content:find("\27", 1, true), "terminal surface emitted an escape byte")

              surface:resize({ width = 70, height = 14 }, function(resize_err)
                support.guard(done, cleanup, function()
                  assert(resize_err == nil, "resize failed: " .. tostring(resize_err and resize_err.message))
                  assert(vim.api.nvim_win_get_height(surface.win) == 14, "resize height was not applied")
                  assert(surface:diagnostics().width == 70, "resize width was not recorded")

                  surface:close(function(close_err)
                    support.guard(done, cleanup, function()
                      assert(close_err == nil, "close failed: " .. tostring(close_err and close_err.message))
                      assert(not surface:is_open(), "surface remained open")
                      assert(
                        vim.api.nvim_get_current_win() == original_win,
                        "original window focus was not restored"
                      )
                      cleanup()
                      done()
                    end)
                  end)
                end)
              end)
            end)
          end, 10)
        end)
      end)
    end)
  end)
end)

test("opens, resizes and closes a floating terminal", function(done)
  local surface = terminal.new()
  local function cleanup()
    cleanup_surface(surface)
  end

  surface:open({ layout = "float", width = 40, height = 8 }, function(err)
    support.guard(done, cleanup, function()
      assert(err == nil, "open failed: " .. tostring(err and err.message))
      local config = vim.api.nvim_win_get_config(surface.win)
      assert(config.width == 40, "float width was not applied")
      assert(config.height == 8, "float height was not applied")

      surface:resize({ width = 50, height = 10 }, function(resize_err)
        support.guard(done, cleanup, function()
          assert(resize_err == nil, "resize failed: " .. tostring(resize_err and resize_err.message))
          config = vim.api.nvim_win_get_config(surface.win)
          assert(config.width == 50, "resized float width was not applied")
          assert(config.height == 10, "resized float height was not applied")

          surface:close(function(close_err)
            support.guard(done, cleanup, function()
              assert(close_err == nil, "close failed: " .. tostring(close_err and close_err.message))
              cleanup()
              done()
            end)
          end)
        end)
      end)
    end)
  end)
end)

test("toggle opens and closes the surface", function(done)
  local surface = terminal.new({ layout = "split", width = 50, height = 6 })
  local function cleanup()
    cleanup_surface(surface)
  end

  surface:toggle({}, function(err)
    support.guard(done, cleanup, function()
      assert(err == nil, "toggle open failed: " .. tostring(err and err.message))
      assert(surface:is_open(), "toggle did not open the surface")
      surface:toggle({}, function(second_err)
        support.guard(done, cleanup, function()
          assert(second_err == nil, "toggle close failed: " .. tostring(second_err and second_err.message))
          assert(not surface:is_open(), "toggle did not close the surface")
          cleanup()
          done()
        end)
      end)
    end)
  end)
end)

test("reports invalid layouts and writes while closed", function(done)
  local surface = terminal.new()
  local function cleanup()
    cleanup_surface(surface)
  end

  surface:open({ layout = "bogus" }, function(err)
    support.guard(done, cleanup, function()
      assert(err ~= nil, "expected an unsupported layout error")
      assert(err.code == "unsupported_layout", "unexpected code: " .. tostring(err.code))
      surface:write("text", function(write_err)
        support.guard(done, cleanup, function()
          assert(write_err ~= nil, "expected a not_open error")
          assert(write_err.code == "not_open", "unexpected code: " .. tostring(write_err.code))
          surface:resize({}, function(resize_err)
            support.guard(done, cleanup, function()
              assert(resize_err ~= nil, "expected a not_open resize error")
              assert(resize_err.code == "not_open", "unexpected code: " .. tostring(resize_err.code))
              cleanup()
              done()
            end)
          end)
        end)
      end)
    end)
  end)
end)

test("diagnostics reflect the surface lifecycle", function(done)
  local surface = terminal.new({ layout = "float", width = 30, height = 6 })
  local function cleanup()
    cleanup_surface(surface)
  end

  surface:open({}, function(err)
    support.guard(done, cleanup, function()
      assert(err == nil, "open failed: " .. tostring(err and err.message))
      local info = surface:diagnostics()
      assert(info.open, "diagnostics did not report open")
      assert(info.layout == "float", "diagnostics layout is wrong")
      assert(info.buffer == surface.buf, "diagnostics buffer is wrong")
      surface:close(function()
        support.guard(done, cleanup, function()
          info = surface:diagnostics()
          assert(not info.open, "diagnostics still report open")
          assert(info.buffer == nil, "diagnostics still report a buffer")
          cleanup()
          done()
        end)
      end)
    end)
  end)
end)

support.run(tests)
