# Hardcut

A desktop video editor for montages, written in Rust. Drag clips in, pick presets, export. Everything is rendered on the graphics card in linear light at 16 bits per channel, with real motion blur on every shake, move and transition.

![The Hardcut editor](docs/screenshot.png)

## Features

- **158 effects, 100 transitions, 101 text templates, 24 looks and 7 speed ramps.** Every setting stays editable and can be keyframed.
- **Kill effects** build up to a line on the clip and hit on it. Add one at the playhead and the hit lands there, or drag the line to move it.
- **Auto edit**: import clips and a song, pick one of nine styles, and get a normal timeline cut to the beat.
- **3D text** with bevels and materials, plus 53 letter animations and 25 loops. One-word-at-a-time texts can follow the beat.
- **Your own presets**: save any clip's effects or text, and paste effects from one clip to others.
- **Watermarks** in text or picture, blurred edges, round corners and shadows.
- **Export** to H.264, HEVC, AV1 and ProRes, on the CPU or with NVENC.

## Install

Hardcut runs on Linux. A Windows port is planned; see [docs/windows.md](docs/windows.md).

You need a recent stable Rust, `ffmpeg` and `ffprobe` on the PATH, a GPU with Vulkan, and the ALSA development files.

```sh
git clone https://github.com/d3xondev/hardcut.git
cd hardcut
./install.sh
```

That builds Hardcut and adds it to the app menu. To run it without installing:

```sh
cargo run --release
```

Press <kbd>F1</kbd> in the editor to see all shortcuts.

## Command line

```sh
hardcut project.hardcut                                           # open a project
hardcut export project.hardcut out.mp4 [h264|hevc|av1|prores] [gpu]
hardcut frame project.hardcut 2.5 out.png                         # one frame as a picture
hardcut presets                                                   # every preset as JSON
```

## Source layout

| Path | What it does |
| --- | --- |
| `src/presets.rs` | Effects, looks, transitions, text templates and speed ramps. Add new ones here. |
| `src/shaders/` | The effects themselves, in WGSL. |
| `src/engine.rs`, `src/gpu.rs` | Turn a project and a moment into a picture. |
| `src/motion.rs` | Camera moves and letter animations. |
| `src/model.rs` | Projects, tracks, clips and keyframes. |
| `src/media.rs`, `src/audio.rs` | Reading files, preview copies and sound. |
| `src/auto.rs` | Auto edit. |
| `src/export.rs`, `src/cli.rs` | Export and the command line. |
| `src/shot.rs` | Drives the editor without a window, for screenshots and tests. |
| `src/ui/` | The editor window. |

Preview copies are kept in `~/.cache/hardcut` and can be deleted at any time. The last session is saved in `~/.local/share/hardcut`.

## Licence

You may use, change and share Hardcut for free, but you may not sell it. Videos you make with it are yours, and you may sell those. The full terms are in [LICENSE](LICENSE) (MIT with the Commons Clause).

## Third-party assets

The bundled fonts are under the SIL Open Font License ([text fonts](assets/fonts/OFL.txt), [interface fonts](assets/ui/OFL.txt)). The icons are from [Lucide](https://lucide.dev) ([licence](assets/ui/LUCIDE-LICENSE.txt)).
