--- Protocol v1 JSON-RPC client for the Scyllium Unix socket.
---
--- This module owns connection state, request IDs and timeouts. It does not
--- start the engine, own its process or interpret editor commands; those
--- responsibilities belong to later phases (see ADR-0010).

local M = {}

M.METHODS = {
  capabilities = "scyllium.capabilities",
  status = "scyllium.status",
  shutdown = "scyllium.shutdown",
}

local DEFAULT_TIMEOUT_MS = 2000

local Client = {}
Client.__index = Client

local function is_json_nil(value)
  return value == nil or value == vim.NIL
end

local function error_of(code, message, rpc_code)
  return { code = code, message = message, rpc_code = rpc_code }
end

local function finish_entry(client, id, err, result)
  local entry = client.pending[id]
  if not entry or entry.done then
    return false
  end
  entry.done = true
  client.pending[id] = nil
  if entry.timer then
    entry.timer:stop()
    entry.timer:close()
    entry.timer = nil
  end
  entry.callback(err, result)
  return true
end

local function fail_pending(client, err)
  local entries = {}
  for id, entry in pairs(client.pending) do
    entries[#entries + 1] = { id = id, entry = entry }
  end
  for _, item in ipairs(entries) do
    finish_entry(client, item.id, err)
  end
end

function Client:_handle_line(line)
  if line == "" then
    return
  end

  local ok, message = pcall(vim.json.decode, line)
  if not ok or type(message) ~= "table" then
    fail_pending(self, error_of("malformed_response", "engine returned invalid JSON"))
    return
  end
  if message.jsonrpc ~= "2.0" then
    fail_pending(self, error_of("malformed_response", "response has an unsupported jsonrpc version"))
    return
  end

  local id = message.id
  if is_json_nil(id) or self.pending[id] == nil then
    -- Unknown IDs may be notifications from a future protocol; ignore them.
    return
  end

  local has_error = not is_json_nil(message.error)
  local has_result = not is_json_nil(message.result)
  if has_error == has_result then
    finish_entry(
      self,
      id,
      error_of("malformed_response", "response must contain exactly one of result or error")
    )
    return
  end

  if has_error then
    local rpc_error = message.error
    local rpc_code = type(rpc_error) == "table" and rpc_error.code or nil
    local rpc_message = type(rpc_error) == "table" and rpc_error.message or "unknown RPC error"
    finish_entry(self, id, error_of("rpc_error", tostring(rpc_message), rpc_code))
    return
  end

  finish_entry(self, id, nil, message.result)
end

function Client:_read_callback(err, chunk)
  if err then
    self:close(error_of("read_error", tostring(err)))
    return
  end
  if not chunk then
    self:close(error_of("disconnected", "engine closed the connection"))
    return
  end

  self.buffer = self.buffer .. chunk
  while true do
    local newline = self.buffer:find("\n", 1, true)
    if not newline then
      break
    end
    local line = self.buffer:sub(1, newline - 1)
    self.buffer = self.buffer:sub(newline + 1)
    self:_handle_line(line)
  end
end

--- Closes the connection and reports the reason to every pending request.
function Client:close(err)
  if self.closed then
    return
  end
  self.closed = true
  if self.pipe then
    self.pipe:read_stop()
    self.pipe:close()
    self.pipe = nil
  end
  fail_pending(self, err or error_of("disconnected", "client closed the connection"))
end

--- Sends one request and returns its ID. The callback receives (err, result).
function Client:request(method, callback)
  if type(method) ~= "string" or method == "" then
    callback(error_of("invalid_request", "method must be a non-empty string"))
    return nil
  end
  if type(callback) ~= "function" then
    error("callback must be a function")
  end
  if self.closed then
    callback(error_of("disconnected", "client is closed"))
    return nil
  end

  self.next_id = self.next_id + 1
  local id = self.next_id
  local timer = vim.uv.new_timer()
  local entry = { callback = callback, timer = timer, done = false }
  self.pending[id] = entry

  timer:start(self.timeout_ms, 0, function()
    finish_entry(self, id, error_of("timeout", "request timed out after " .. self.timeout_ms .. " ms"))
  end)

  local payload = vim.json.encode({ jsonrpc = "2.0", id = id, method = method }) .. "\n"
  self.pipe:write(payload, function(write_err)
    if write_err then
      finish_entry(self, id, error_of("write_error", tostring(write_err)))
    end
  end)

  return id
end

function Client:capabilities(callback)
  return self:request(M.METHODS.capabilities, callback)
end

function Client:status(callback)
  return self:request(M.METHODS.status, callback)
end

function Client:shutdown(callback)
  return self:request(M.METHODS.shutdown, callback)
end

--- Connects to an existing engine socket. The callback receives (err, client).
function M.connect(path, opts, callback)
  if type(opts) == "function" then
    callback = opts
    opts = {}
  end
  opts = opts or {}
  if type(path) ~= "string" or path == "" then
    callback(error_of("invalid_socket_path", "socket path must be a non-empty string"))
    return
  end
  if type(callback) ~= "function" then
    error("callback must be a function")
  end

  local client = setmetatable({
    pending = {},
    next_id = 0,
    buffer = "",
    closed = false,
    pipe = vim.uv.new_pipe(),
    timeout_ms = opts.timeout_ms or DEFAULT_TIMEOUT_MS,
  }, Client)

  local connect_timer = vim.uv.new_timer()
  local settled = false
  local function settle(err)
    if settled then
      return
    end
    settled = true
    connect_timer:stop()
    connect_timer:close()
    if err then
      client:close()
      callback(err)
    else
      client.pipe:read_start(function(read_err, chunk)
        client:_read_callback(read_err, chunk)
      end)
      callback(nil, client)
    end
  end

  connect_timer:start(client.timeout_ms, 0, function()
    settle(error_of("connect_timeout", "connection timed out after " .. client.timeout_ms .. " ms"))
  end)

  client.pipe:connect(path, function(connect_err)
    settle(connect_err and error_of("connect_failed", tostring(connect_err)) or nil)
  end)
end

M.Client = Client

return M
