if vim.g.loaded_scyllium then
  return
end
vim.g.loaded_scyllium = 1

local commands = require("scyllium.commands")

local controller = commands.new({
  engine_bin = vim.g.scyllium_engine_bin,
  socket_path = vim.g.scyllium_socket,
  layout = vim.g.scyllium_layout,
  width = vim.g.scyllium_width,
  height = vim.g.scyllium_height,
})

local function execute(arg)
  local action = arg ~= "" and arg or "status"
  controller:execute(action, {}, function(err, message)
    if err then
      vim.notify("Scyllium: " .. err.message, vim.log.levels.ERROR)
    else
      vim.notify("Scyllium: " .. message, vim.log.levels.INFO)
    end
  end)
end

vim.api.nvim_create_user_command("Scyllium", function(opts)
  execute(opts.args)
end, {
  nargs = "?",
  complete = function()
    return commands.AVAILABLE
  end,
  desc = "Control the Scyllium visualization runtime",
})

vim.keymap.set("n", "<leader>cs", "<cmd>Scyllium status<CR>", { desc = "Scyllium status" })
vim.keymap.set("n", "<leader>ct", "<cmd>Scyllium toggle<CR>", { desc = "Toggle Scyllium terminal" })
