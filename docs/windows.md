# Porting to Windows

Rendering (wgpu), the window (eframe), sound (cpal) and file dialogs (rfd) all support Windows. What is left is a short list of Linux-only spots.

## Status

With the first item below fixed, the code builds for `x86_64-pc-windows-gnu`. The result has not been run on Windows yet.

## Needed to compile

- **`src/media.rs`**: `Proxy` reads frames with `std::os::unix::fs::FileExt::read_exact_at`. The Windows version is `std::os::windows::fs::FileExt::seek_read`. It can return fewer bytes than asked for, so call it in a loop.

## Needed to work properly

- **Folders**: these use `HOME` and the `XDG_*` variables, which Windows does not set, and fall back to `/tmp`.
  - `src/ui/mod.rs`, `data_dir`: autosave, own presets and the crash log. Use `%APPDATA%`.
  - `src/media.rs`, `cache_dir`: preview copies. Use `%LOCALAPPDATA%`.
  - `src/ui/export_box.rs`, `State::default`: the export folder. Use `%USERPROFILE%`.
- **System fonts**: `src/text.rs` lists them with `fc-list`. Without it only the bundled fonts show up.
- **"Play it" and "Show in folder"**: `src/ui/export_box.rs` calls `xdg-open`. Use `explorer`.
- **Console windows**: set `windows_subsystem = "windows"` for release builds, and start `ffmpeg` and `ffprobe` with `CREATE_NO_WINDOW`. They are started in `src/media.rs` and `src/export.rs`.
- **ffmpeg**: it is not preinstalled on Windows, so ship it next to the exe or tell people how to get it.

## Packaging

`install.sh` and `packaging/` are for Linux desktops. Windows needs an `.ico`, an installer and a file type entry for `.hardcut`.

## Checking a port

`hardcut frame` and `hardcut export` work without a window, so the same project can be rendered on both systems and compared. `hardcut shot` clicks through the editor without a window; its steps are listed in `src/shot.rs`.
