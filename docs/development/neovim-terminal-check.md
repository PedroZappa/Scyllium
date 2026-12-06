# Neovim terminal surface check (operator-run)

These checks require a human observing a real Neovim window. The coding agent
runs with captured, non-TTY output and cannot see rendered terminal surfaces,
so it must not mark this item complete on its own.

## What you need

- Neovim 0.10+ with Lua `vim.uv` support (0.12.7 was used in development).
- Kitty or Ghostty, outside tmux. tmux presentation is deferred (ADR-0005).
- Repository checked out and `integrations/neovim` available on `runtimepath`.

## Procedure

1. Open a terminal window outside tmux and start Neovim from the repository
   root:

   ```sh
   nvim --clean --cmd "set runtimepath^=$(pwd)/integrations/neovim"
   ```

2. For the split check, set the layout before the plugin loads, for example in
   an init file or with `--cmd`:

   ```vim
   let g:scyllium_layout = 'split'
   let g:scyllium_height = 12
   ```

3. Run `:Scyllium open`. Confirm a split terminal opens with a plain-text
   Scyllium status header and no stray escape sequences.

4. Run `:Scyllium resize`. Confirm the split height changes to the configured
   value and the terminal remains usable.

5. Press `<leader>ct` twice. Confirm the surface closes and reopens without
   leaving stale windows or buffers.

6. For the floating check, restart Neovim with:

   ```vim
   let g:scyllium_layout = 'float'
   let g:scyllium_width = 60
   let g:scyllium_height = 12
   ```

   Repeat steps 3–5 and confirm the floating border and dimensions change on
   resize.

7. Run `:Scyllium close` at the end. Confirm normal editing works afterwards.

## What to report

Record, for both `split` and `float`:

- terminal name and version, OS and Neovim version;
- `opened`, `resized`, `toggled` and `cleanup_clean` as pass/fail;
- any stray text, escape output or unusable terminal after close.

Do not infer a pass from headless tests. The headless suite verifies buffer
lifecycle and geometry, not rendered appearance.
