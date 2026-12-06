--- User-facing Scyllium commands and diagnostics.
---
--- A controller owns the current session so tests can create isolated
--- instances. The plugin entry point creates the singleton used by Neovim.

local M = {}

local process = require("scyllium.process")
local terminal = require("scyllium.terminal")

M.AVAILABLE = {
  "start",
  "connect",
  "stop",
  "status",
  "open",
  "close",
  "toggle",
  "resize",
}

local Controller = {}
Controller.__index = Controller

local function error_of(code, message, extra)
  local err = { code = code, message = message }
  if extra then
    for key, value in pairs(extra) do
      err[key] = value
    end
  end
  return err
end

function M.new(config)
  return setmetatable({
    config = config or {},
    session = nil,
    last_error = nil,
    terminal = (config and config.terminal) or terminal.new(config),
  }, Controller)
end

function Controller:finish(callback, err, message)
  self.last_error = err
  callback(err, message)
end

function Controller:_start(cfg, callback)
  if self.session then
    if self.session.owned and self.session.process and self.session.process.exited then
      self.session = nil
    else
      self:finish(callback, nil, "Scyllium is already connected")
      return
    end
  end

  process.acquire({
    socket_path = cfg.socket_path,
    engine_bin = cfg.engine_bin,
    timeout_ms = cfg.timeout_ms,
    probe_timeout_ms = cfg.probe_timeout_ms,
  }, function(err, session)
    if err then
      self:finish(callback, err)
      return
    end
    self.session = session
    self:finish(callback, nil, "connected to " .. session.socket_path)
  end)
end

function Controller:_connect(cfg, callback)
  if not self.session then
    self:_start(cfg, callback)
    return
  end

  self.session:reconnect({
    retries = cfg.retries,
    retry_delay_ms = cfg.retry_delay_ms,
    timeout_ms = cfg.timeout_ms,
  }, function(err)
    if err then
      self:finish(callback, err)
      return
    end
    self:finish(callback, nil, "reconnected to " .. self.session.socket_path)
  end)
end

function Controller:_stop(callback)
  if not self.session then
    self:finish(callback, error_of("not_connected", "no Scyllium session is active"))
    return
  end

  local session = self.session
  session:stop(function(err)
    if err then
      self:finish(callback, err)
      return
    end
    self.session = nil
    self:finish(callback, nil, "stopped owned Scyllium engine")
  end)
end

function Controller:_status(callback)
  if not self.session then
    self:finish(callback, error_of("not_connected", "no Scyllium session is active"))
    return
  end

  self.session.client:status(function(err, result)
    if err then
      self:finish(callback, err)
      return
    end
    local message = string.format(
      "state=%s protocol_version=%s owned=%s socket=%s",
      tostring(result.state),
      tostring(result.protocol_version),
      tostring(self.session.owned),
      self.session.socket_path
    )
    self:finish(callback, nil, message)
  end)
end

function Controller:execute(action, opts, callback)
  if type(opts) == "function" then
    callback = opts
    opts = {}
  end
  opts = opts or {}
  if type(callback) ~= "function" then
    error("callback must be a function")
  end

  local settled = false
  local function finish(err, message)
    if settled then
      return
    end
    settled = true
    self:finish(callback, err, message)
  end

  local name = tostring(action or ""):match("^%s*(.-)%s*$"):lower()
  if name == "" then
    finish(error_of("usage", "usage: Scyllium <" .. table.concat(M.AVAILABLE, "|") .. ">"))
    return
  end

  local cfg = {}
  for key, value in pairs(self.config) do
    cfg[key] = value
  end
  for key, value in pairs(opts) do
    cfg[key] = value
  end

  local ok, handler = pcall(function()
    if name == "start" then
      return function()
        self:_start(cfg, finish)
      end
    elseif name == "connect" then
      return function()
        self:_connect(cfg, finish)
      end
    elseif name == "stop" then
      return function()
        self:_stop(finish)
      end
    elseif name == "status" then
      return function()
        self:_status(finish)
      end
    elseif name == "open" or name == "close" or name == "toggle" or name == "resize" then
      return function()
        local surface_opts = {
          layout = cfg.layout,
          width = cfg.width,
          height = cfg.height,
        }
        if name == "open" then
          self.terminal:open(surface_opts, finish)
        elseif name == "close" then
          self.terminal:close(finish)
        elseif name == "resize" then
          self.terminal:resize(surface_opts, finish)
        else
          self.terminal:toggle(surface_opts, finish)
        end
      end
    end
    return nil
  end)

  if not ok then
    finish(error_of("internal_error", tostring(handler)))
    return
  end
  if not handler then
    finish(error_of("unsupported_command", "unknown Scyllium command: " .. name))
    return
  end

  local handler_ok, handler_err = pcall(handler)
  if not handler_ok then
    finish(error_of("internal_error", tostring(handler_err)))
  end
end

function Controller:diagnostics()
  return {
    connected = self.session ~= nil,
    owned = self.session and self.session.owned or false,
    socket_path = self.session and self.session.socket_path or nil,
    terminal = self.terminal:diagnostics(),
    last_error = self.last_error,
  }
end

M.Controller = Controller

return M
