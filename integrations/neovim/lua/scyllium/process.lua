--- Engine discovery, ownership and reconnection for the Neovim client.
---
--- This module owns process handles and socket-path selection. Protocol work
--- stays in `scyllium.client`; editor commands and terminal layouts come later
--- (ADR-0010).

local M = {}

local client = require("scyllium.client")

local DEFAULT_TIMEOUT_MS = 2000
local DEFAULT_PROBE_TIMEOUT_MS = 250
local DEFAULT_RETRIES = 3
local DEFAULT_RETRY_DELAY_MS = 20
local DEFAULT_MAX_RETRY_DELAY_MS = 500
local MAX_PATH_CANDIDATES = 16

local Session = {}
Session.__index = Session

local counter = 0

local function error_of(code, message, extra)
  local err = { code = code, message = message }
  if extra then
    for key, value in pairs(extra) do
      err[key] = value
    end
  end
  return err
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

--- Returns a unique explicit socket path for a client-owned engine.
function M.socket_path(name)
  counter = counter + 1
  return string.format(
    "%s/scyllium-%d-%d-%s.sock",
    vim.uv.os_tmpdir(),
    vim.uv.os_getpid(),
    counter,
    name or "client"
  )
end

local function candidate_path(base, index)
  if index == 0 then
    return base
  end
  return string.format("%s.%d", base, index)
end

local function wait_for_socket(path, timeout_ms, callback)
  if vim.uv.fs_stat(path) then
    callback(nil)
    return
  end

  local started = vim.uv.now()
  local timer = vim.uv.new_timer()
  local function finish(err)
    timer:stop()
    timer:close()
    callback(err)
  end

  timer:start(5, 5, function()
    if vim.uv.fs_stat(path) then
      finish(nil)
    elseif vim.uv.now() - started >= timeout_ms then
      finish(error_of("socket_timeout", "engine socket was not created in time", { path = path }))
    end
  end)
end

local function wait_for_exit(process, timeout_ms, callback)
  if process.exited then
    callback(nil)
    return
  end

  local started = vim.uv.now()
  local timer = vim.uv.new_timer()
  local function finish(err)
    timer:stop()
    timer:close()
    callback(err)
  end

  timer:start(5, 5, function()
    if process.exited then
      finish(nil)
    elseif vim.uv.now() - started >= timeout_ms then
      finish(error_of("exit_timeout", "engine did not exit in time", { pid = process.pid }))
    end
  end)
end

local function spawn_engine(bin, path)
  local process = {
    pid = nil,
    exited = false,
    exit_code = nil,
  }
  local handle
  local spawn_err
  handle, spawn_err = vim.uv.spawn(bin, {
    env = spawn_env({ SCYLLIUM_SOCKET = path }),
  }, function(code, signal)
    process.exited = true
    process.exit_code = code
    process.exit_signal = signal
    if not handle:is_closing() then
      handle:close()
    end
  end)
  if not handle then
    return nil, error_of("spawn_failed", tostring(spawn_err), { path = path })
  end

  process.pid = handle:get_pid()
  process.handle = handle
  process.stop = function()
    if not process.exited then
      pcall(handle.kill, handle, 15)
    end
  end
  return process
end

function Session:disconnect()
  if self.client then
    self.client:close()
    self.client = nil
  end
end

--- Reconnects to the same socket with bounded retries and backoff.
function Session:reconnect(opts, callback)
  if type(opts) == "function" then
    callback = opts
    opts = {}
  end
  opts = opts or {}
  if type(callback) ~= "function" then
    error("callback must be a function")
  end
  if self._reconnecting then
    callback(error_of("reconnect_in_progress", "a reconnect is already running"))
    return
  end
  self._reconnecting = true

  local retries = opts.retries or self.retries
  local delay = opts.retry_delay_ms or self.retry_delay_ms
  local timeout_ms = opts.timeout_ms or self.timeout_ms
  local max_delay = opts.max_retry_delay_ms or self.max_retry_delay_ms

  if self.owned and self.process.exited then
    self._reconnecting = false
    callback(error_of(
      "process_exited",
      "owned engine exited and is not restarted automatically",
      { pid = self.process.pid }
    ))
    return
  end

  local attempts = 0
  local function try()
    self:disconnect()
    client.connect(self.socket_path, { timeout_ms = timeout_ms }, function(err, new_client)
      if not err then
        self.client = new_client
        self._reconnecting = false
        callback(nil, new_client)
        return
      end

      attempts = attempts + 1
      if attempts > retries then
        self._reconnecting = false
        callback(error_of("reconnect_failed", "reconnection attempts exhausted", {
          attempts = attempts,
          last_error = err,
          socket_path = self.socket_path,
        }))
        return
      end

      local backoff = math.min(delay * 2 ^ (attempts - 1), max_delay)
      vim.defer_fn(try, backoff)
    end)
  end

  try()
end

--- Stops an engine only when this client started it.
function Session:stop(callback)
  if type(callback) ~= "function" then
    error("callback must be a function")
  end
  if not self.owned then
    callback(error_of("not_owned", "shared engine was not started by this client"))
    return
  end
  if self.process.exited then
    self:disconnect()
    callback(nil)
    return
  end
  if not self.client or self.client.closed then
    callback(error_of("client_unavailable", "reconnect before stopping the owned engine"))
    return
  end

  self.client:shutdown(function(err, result)
    if err then
      callback(err)
      return
    end
    wait_for_exit(self.process, self.timeout_ms, function(exit_err)
      self:disconnect()
      callback(exit_err, result)
    end)
  end)
end

local function new_session(fields)
  return setmetatable({
    client = fields.client,
    owned = fields.owned,
    socket_path = fields.socket_path,
    process = fields.process,
    pid = fields.owned and fields.process.pid or nil,
    timeout_ms = fields.timeout_ms or DEFAULT_TIMEOUT_MS,
    retries = fields.retries or DEFAULT_RETRIES,
    retry_delay_ms = fields.retry_delay_ms or DEFAULT_RETRY_DELAY_MS,
    max_retry_delay_ms = fields.max_retry_delay_ms or DEFAULT_MAX_RETRY_DELAY_MS,
    _reconnecting = false,
  }, Session)
end

--- Acquires an engine: reuse a live socket or start and own a new process.
function M.acquire(opts, callback)
  opts = opts or {}
  if type(callback) ~= "function" then
    error("callback must be a function")
  end

  local base_path = opts.socket_path or M.socket_path("engine")
  local bin = opts.engine_bin or vim.g.scyllium_engine_bin
    or vim.env.SCYLLIUM_ENGINE_BIN or "scyllium-engine"
  local timeout_ms = opts.timeout_ms or DEFAULT_TIMEOUT_MS
  local probe_timeout_ms = opts.probe_timeout_ms or math.min(DEFAULT_PROBE_TIMEOUT_MS, timeout_ms)

  client.connect(base_path, { timeout_ms = probe_timeout_ms }, function(err, existing)
    if not err then
      callback(nil, new_session({
        client = existing,
        owned = false,
        socket_path = base_path,
        timeout_ms = timeout_ms,
        retries = opts.retries,
        retry_delay_ms = opts.retry_delay_ms,
        max_retry_delay_ms = opts.max_retry_delay_ms,
      }))
      return
    end

    -- A stale socket is not deleted. Use a different explicit path so no
    -- other process's socket path is touched.
    local chosen = base_path
    local index = 0
    while vim.uv.fs_stat(chosen) and index < MAX_PATH_CANDIDATES do
      index = index + 1
      chosen = candidate_path(base_path, index)
    end
    if index >= MAX_PATH_CANDIDATES then
      callback(error_of("no_socket_path", "all candidate socket paths are occupied", {
        base_path = base_path,
      }))
      return
    end

    local process, spawn_error = spawn_engine(bin, chosen)
    if not process then
      callback(spawn_error)
      return
    end

    wait_for_socket(chosen, timeout_ms, function(socket_err)
      if socket_err then
        process.stop()
        callback(socket_err)
        return
      end
      client.connect(chosen, { timeout_ms = timeout_ms }, function(connect_err, new_client)
        if connect_err then
          process.stop()
          callback(connect_err)
          return
        end
        callback(nil, new_session({
          client = new_client,
          owned = true,
          socket_path = chosen,
          process = process,
          timeout_ms = timeout_ms,
          retries = opts.retries,
          retry_delay_ms = opts.retry_delay_ms,
          max_retry_delay_ms = opts.max_retry_delay_ms,
        }))
      end)
    end)
  end)
end

M.Session = Session

return M
