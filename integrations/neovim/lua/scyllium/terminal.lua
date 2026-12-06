--- Text-only Neovim terminal surface for Phase 4.
---
--- This module owns a terminal buffer, window and channel. It emits no Kitty
--- graphics escapes and performs no rendering; frame delivery remains deferred
--- by ADR-0010.

local M = {}

local Terminal = {}
Terminal.__index = Terminal

local DEFAULT_LAYOUT = "split"
local DEFAULT_WIDTH = 80
local DEFAULT_HEIGHT = 20

local function error_of(code, message, extra)
  local err = { code = code, message = message }
  if extra then
    for key, value in pairs(extra) do
      err[key] = value
    end
  end
  return err
end

local function sanitize(text)
  return (tostring(text):gsub("%c", function(character)
    if character == "\n" then
      return "\n"
    elseif character == "\t" then
      return "  "
    end
    return " "
  end))
end

function M.new(config)
  return setmetatable({
    config = config or {},
    buf = nil,
    win = nil,
    chan = nil,
    layout = nil,
    width = nil,
    height = nil,
    last_layout = nil,
    original_win = nil,
  }, Terminal)
end

function Terminal:_geometry(opts)
  local layout = opts.layout or self.last_layout or self.config.layout or DEFAULT_LAYOUT
  local width = opts.width or self.config.width or DEFAULT_WIDTH
  local height = opts.height or self.config.height or DEFAULT_HEIGHT

  if layout == "split" then
    return { split = "below", height = height }, layout, width, height
  elseif layout == "float" then
    return {
      relative = "editor",
      style = "minimal",
      border = "rounded",
      width = width,
      height = height,
      row = math.max(0, math.floor((vim.o.lines - height) / 2) - 1),
      col = math.max(0, math.floor((vim.o.columns - width) / 2) - 1),
    }, layout, width, height
  end
  return nil, layout, width, height
end

function Terminal:_header()
  self:_send(string.format(
    "Scyllium terminal surface (text-only)\nlayout=%s width=%d height=%d\n\n",
    self.layout,
    self.width,
    self.height
  ))
end

function Terminal:_send(text)
  local ok, err = pcall(vim.api.nvim_chan_send, self.chan, text)
  if not ok then
    return error_of("write_failed", tostring(err))
  end
  return nil
end

function Terminal:open(opts, callback)
  if type(opts) == "function" then
    callback = opts
    opts = {}
  end
  opts = opts or {}
  if type(callback) ~= "function" then
    error("callback must be a function")
  end
  if self:is_open() then
    callback(error_of("already_open", "Scyllium terminal is already open"))
    return
  end

  local config, layout, width, height = self:_geometry(opts)
  if not config then
    callback(error_of("unsupported_layout", "unsupported terminal layout: " .. tostring(opts.layout)))
    return
  end

  if not self.buf or not vim.api.nvim_buf_is_valid(self.buf) then
    self.buf = vim.api.nvim_create_buf(false, true)
    vim.api.nvim_buf_set_option(self.buf, "buflisted", false)
    self.chan = vim.api.nvim_open_term(self.buf, {})
  end

  local previous_win = vim.api.nvim_get_current_win()
  local opened, window_or_err = pcall(vim.api.nvim_open_win, self.buf, true, config)
  if not opened then
    vim.api.nvim_buf_delete(self.buf, { force = true })
    self.buf = nil
    self.chan = nil
    callback(error_of("open_failed", tostring(window_or_err)))
    return
  end

  self.original_win = previous_win
  self.win = window_or_err
  self.layout = layout
  self.width = width
  self.height = height
  self.last_layout = layout
  self:_header()
  callback(nil, string.format("opened %s Scyllium terminal", layout))
end

function Terminal:write(text, callback)
  if type(callback) ~= "function" then
    error("callback must be a function")
  end
  if not self:is_open() then
    callback(error_of("not_open", "Scyllium terminal is not open"))
    return
  end
  local err = self:_send(sanitize(text) .. "\n")
  callback(err, err and nil or "wrote terminal status text")
end

function Terminal:resize(opts, callback)
  if type(opts) == "function" then
    callback = opts
    opts = {}
  end
  opts = opts or {}
  if type(callback) ~= "function" then
    error("callback must be a function")
  end
  if not self:is_open() then
    callback(error_of("not_open", "Scyllium terminal is not open"))
    return
  end

  local config, layout, width, height = self:_geometry(opts)
  if not config then
    callback(error_of("unsupported_layout", "unsupported terminal layout: " .. tostring(opts.layout)))
    return
  end

  local ok, err = pcall(function()
    if layout ~= self.layout then
      vim.api.nvim_win_close(self.win, true)
      self.win = vim.api.nvim_open_win(self.buf, true, config)
    elseif layout == "float" then
      vim.api.nvim_win_set_config(self.win, config)
    else
      vim.api.nvim_win_set_height(self.win, height)
    end
  end)
  if not ok then
    callback(error_of("resize_failed", tostring(err)))
    return
  end

  self.layout = layout
  self.width = width
  self.height = height
  self.last_layout = layout
  self:_header()
  callback(nil, string.format("resized %s Scyllium terminal to %dx%d", layout, width, height))
end

function Terminal:is_open()
  return self.win ~= nil and vim.api.nvim_win_is_valid(self.win)
end

function Terminal:close(callback)
  if type(callback) ~= "function" then
    error("callback must be a function")
  end
  if not self:is_open() then
    callback(nil, "Scyllium terminal is already closed")
    return
  end

  vim.api.nvim_win_close(self.win, true)
  self.win = nil
  if self.original_win and vim.api.nvim_win_is_valid(self.original_win) then
    vim.api.nvim_set_current_win(self.original_win)
  end
  if self.buf and vim.api.nvim_buf_is_valid(self.buf) then
    vim.api.nvim_buf_delete(self.buf, { force = true })
  end
  self.buf = nil
  self.chan = nil
  callback(nil, "closed Scyllium terminal")
end

function Terminal:toggle(opts, callback)
  if type(opts) == "function" then
    callback = opts
    opts = {}
  end
  if self:is_open() then
    self:close(callback)
  else
    self:open(opts, callback)
  end
end

function Terminal:diagnostics()
  return {
    open = self:is_open(),
    layout = self.layout,
    width = self.width,
    height = self.height,
    buffer = self.buf,
    window = self.win,
    channel = self.chan,
  }
end

M.Terminal = Terminal

return M
