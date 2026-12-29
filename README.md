<div align="center">

<img src="./assets/readme.png" alt="Levels" width="256">

# Alaydriem's Levels

[![Release](https://img.shields.io/github/v/release/alaydriem/amml-levels?include_prereleases)](https://github.com/alaydriem/amml-levels/releases)
[![Build](https://img.shields.io/github/actions/workflow/status/alaydriem/amml-levels/build.yml?branch=master&label=build)](https://github.com/alaydriem/amml-levels/actions/workflows/build.yml)
[![License](https://img.shields.io/github/license/alaydriem/amml-levels)](./LICENSE)
![Minecraft Bedrock](https://img.shields.io/badge/Minecraft_Bedrock-1.26.51%2C%201.26.60-62B47A)
[![AMML](https://img.shields.io/badge/AMML-mod-4A90D9)](https://github.com/alaydriem/amml)

</div>

A client-side helper set for Minecraft Bedrock. It has six features:

- Light numbers on the top face of each block where a mob can spawn.
- Chunk borders around you.
- Spawn sphere markers that you drop in the world.
- An info panel with your position, the world, the target and nearby entities.
- Mob markers on the hostile and friendly mobs around you.
- A biome highlight that tints the blocks of one biome.

The mod reads data your game already has and sends nothing to the server.

## Features

Hold <kbd>F3</kbd> and press a key. The keys can be changed on the mod manager's Keybinds page.

| Keys | Action |
| --- | --- |
| <kbd>F3</kbd> + <kbd>L</kbd> | Cycle light numbers: current light, light at night, off |
| <kbd>F3</kbd> + <kbd>G</kbd> | Cycle chunk borders: off, 1 chunk, 3×3 chunks |
| <kbd>F3</kbd> + <kbd>J</kbd> | Drop a spawn sphere at your position |
| <kbd>F3</kbd> + <kbd>Shift</kbd> + <kbd>J</kbd> | Remove the nearest spawn sphere |
| <kbd>F3</kbd> + <kbd>Alt</kbd> + <kbd>J</kbd> | Remove all spawn spheres |
| <kbd>F3</kbd> + <kbd>T</kbd> | Show the info panel |
| <kbd>F3</kbd> + <kbd>N</kbd> | Cycle mob markers: off, hostile, friendly, all |
| <kbd>F3</kbd> + <kbd>B</kbd> | Turn the biome highlight on and off |

### Light numbers

Each spawnable block shows a number on its top face:

| Colour | Light |
| --- | --- |
| Red | 0 |
| Yellow | 1–7 |
| Green | 8–15 |

The number is the light above the block at the current time of day, so open ground reads 15 at noon and lower at night. Numbers update within a quarter second when you place or break a light. They start off in each world.

Press the key again to see the light each block has at full night, at any time of day. Open ground with no other light reads 4 in this view. At full night, both views show the same numbers. In the Nether and the End they are always the same. A third press turns the numbers off.

### Chunk borders

Borders draw on the walls of the chunk you stand in, or on the 3×3 chunks around you. The borders follow you when you
cross into another chunk. They start off in each world.

### Spawn spheres

A dropped sphere shows the mob spawn shell around its center. The inner shell is green at 24 blocks. The outer shell is
red at 44.5 blocks. A sphere is drawn while you are within 96 blocks of its center. Up to 16 spheres can exist at once.
When you drop a 17th, the oldest is removed. Spheres last for one session. They are removed when you leave the world.

### Info panel

The panel shows in the top left corner, below the game's coordinates. It can show:

- Your coordinates, the block you stand on, the chunk and the facing
- The dimension and the biome
- Whether you stand in a slime chunk
- The light at your feet
- The block or entity under the crosshair
- Your speed
- The entity counts within 32 blocks
- The frame rate and the frame time
- The world name, the seed, the connection, and the frame cost and memory of levels

Each line can be turned off in the settings. The key toggles the panel by default. Set `info.mode` to `"hold"` to show
the panel only while you hold the key.

### Mob markers

The key goes to the next view: off, hostile, friendly, all. Hostile mobs get a full orange box. Friendly mobs get blue
corner brackets. The mod marks mobs within 64 blocks. An arrow at the screen edge points to a marked mob that is off the
screen. By default, the mob nearest the screen center shows its name. The markers start off in each world. Set
`mobs.mode` to start each world in a different view. The key changes the view for the session only.

The overlays hide with the HUD (<kbd>F1</kbd>). Set `show_with_hidden_hud` to keep the light numbers, chunk borders and
spawn spheres on, for example in Freecam.

### Biome highlight

Select `biome.target` in the settings, then press <kbd>F3</kbd> + <kbd>B</kbd>. The blocks of that biome get a tint
and lines. Each biome has its own tint color and line color. The defaults are picked to show on its blocks, for example
pink with white lines on green land and water, pink with dark blue lines on sand, and light blue with yellow lines
in the Nether wastes. Change
them with `Tint color` and `Line color` under the target biome. A change takes effect after
half a second, and the game then builds the chunks again. Turning the highlight off takes effect at once.

The key changes the `biome.highlight` setting, so the switch in the settings and the key show the same state. The key
acts at once. With no target biome it changes nothing and plays a low sound.

`biome.lines` sets the lines that are drawn with the tint: `"flat"` outlines each flat surface, `"grid"` draws 4 x 4
squares. Lines are drawn on whole solid blocks only. Plants, leaves and glass get the tint but no lines. Water gets no
tint.

The highlight stays on in Freecam. Opening the mod manager panel ends a Freecam flight, so to change the biome, change
it first and then start Freecam again.

The highlight needs an AMML loader with biome tint and Alaydriem's Mod Manager 26.70.0 or later.

## Installation

Install it with the [AMML launcher](https://github.com/alaydriem/amml/releases/latest). The launcher also installs the AMML loader and Alaydriem's Mod Manager, which this mod needs.

## Configuration

Settings are in the mod manager panel and saved to `config.hcl` in the mod's config folder. Scan and sphere count
settings apply after a restart.

| Setting | Default | Description |
| --- | --- | --- |
| `keys.toggle` | `"F3+L"` | Cycle light numbers |
| `keys.borders` | `"F3+G"` | Cycle chunk borders |
| `keys.sphere_drop` | `"F3+J"` | Drop a spawn sphere |
| `keys.sphere_remove` | `"F3+Shift+J"` | Remove the nearest spawn sphere |
| `keys.sphere_clear` | `"F3+Alt+J"` | Remove all spawn spheres |
| `keys.info` | `"F3+T"` | Show the info panel |
| `keys.mobs` | `"F3+N"` | Cycle mob markers |
| `keys.biome` | `"F3+B"` | Turn the biome highlight on and off |
| `borders.line_color` / `borders.center_color` | | RGBA colours, 0–1 |
| `borders.edge_alpha` | `0.69` | Opacity of the chunk edges (0–1) |
| `borders.slime_highlight` | `true` | Draw the borders of slime chunks in green (Overworld only) |
| `borders.line_width` / `borders.edge_width` | `0.04` / `0.08` | Line and chunk edge width (half the width and half the alpha under Vibrant Visuals) |
| `spheres.max_markers` | `16` | Most spheres at once (1–64) |
| `spheres.show_distance` | `96.0` | Distance at which a sphere is drawn |
| `spheres.inner_radius` / `spheres.outer_radius` | `24.0` / `44.5` | Shell radii in blocks |
| `spheres.inner_color` / `spheres.outer_color` | | RGBA colours, 0–1 |
| `spheres.spin` | `2.5` | Spin speed of both shells |
| `scan.radius` | `24` | Radius in blocks (1–32) |
| `scan.pass_seconds` | `0.25` | Time for one full scan |
| `scan.max_labels` | `8192` | Max numbers drawn (nearest first) |
| `scan.max_columns_per_frame` | `512` | Max block columns read per frame |
| `light.red_max` | `0` | Highest light shown red |
| `light.yellow_max` | `7` | Highest light shown yellow |
| `label.red` / `label.yellow` / `label.green` | | RGBA colours, 0–1 |
| `label.lift` | `0.02` | Height above the block (0–0.05) |
| `label.scale` | `1.0` | Number size (pixel size, 0.04 block at 1) |
| `info.mode` | `"toggle"` | `"toggle"` or `"hold"` |
| `info.corner` | `"top_left"` | `"top_left"` or `"top_right"` |
| `info.refresh_seconds` | `0.25` | Time between panel updates (0.05–2) |
| `info.entity_radius` | `32.0` | Radius of the entity count in blocks (4–64) |
| `info.entity_scan_seconds` | `0.5` | Time between entity counts (0.1–5) |
| `info.background_alpha` | `0.5` | Panel background opacity (0–1) |
| `info.top_offset` | `24.0` | Moves the panel down, below the game's coordinates (0–200) |
| `info.show_position` / `show_world` / `show_chunk` / `show_light` / `show_target` / `show_motion` / `show_entities` / `show_performance` / `show_amml` | `true` | Show or hide each panel line |
| `mobs.mode` | `"off"` | View when you join a world: `"off"`, `"hostile"`, `"friendly"` or `"all"` |
| `mobs.range` | `64` | Distance in blocks at which mobs are marked (8–256) |
| `mobs.players` | `false` | Mark other players with the friendly style |
| `mobs.hostile_color` / `mobs.friendly_color` | | RGBA colours, 0–1 |
| `mobs.labels` | `"aimed"` | `"aimed"`: the mob nearest the screen center. `"near"`: close mobs. `"none"`: no names |
| `mobs.label_range` | `24` | With `"near"`, mobs closer than this get a name (0–128) |
| `mobs.max_labels` | `8` | With `"near"`, most names at once (1–32) |
| `mobs.edge_arrows` | `true` | Arrows at the screen edge for mobs off the screen |
| `mobs.max_arrows` | `8` | Most edge arrows at once (0–32) |
| `biome.highlight` | `false` | Tint the blocks of one biome |
| `biome.target` | `"none"` | The biome to highlight, for example `"lush_caves"` |
| `biome.lines` | `"flat"` | `"flat"`: outline flat surfaces. `"grid"`: 4 x 4 squares |
| `biome.colors.<biome>` | by biome | Tint color of each biome, RGBA, 0–1 (alpha is not used) |
| `biome.line_colors.<biome>` | by biome | Line color of each biome, RGBA, 0–1 (alpha is not used) |
| `show_with_hidden_hud` | `false` | Keep light numbers, chunk borders and spawn spheres on when the HUD is hidden |
| `telemetry` | `false` | Log frame rate, cost and memory |
| `memory_budget_mb` | `32` | Memory budget |

## Building

Requires Windows x64, [mise](https://mise.jdx.dev), rustup and [cargo-nextest](https://nexte.st). The workspace
depends on the public release tags of `amml` and `amml-modmanager` (git dependencies in `Cargo.toml`); cargo fetches them.

```powershell
mise trust
mise run preflight
mise run check
mise run test
mise run package
```

`mise run package` writes `dist/@alaydriem/levels/` (`alaydriem_levels.dll`, `amml.hcl` and `icon.png`). `mise run install --instance <name>` runs `package`, then copies it into `%LOCALAPPDATA%\amml\instances\<name>\mods\amml\@alaydriem\levels\`. Close the game first.

## License

BSD 3-Clause. Copyright (c) 2026 Charles R. Portwood II. See [LICENSE](./LICENSE).
