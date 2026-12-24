namespace    = "alaydriem"
name         = "levels"
display_name = "Levels"
version      = "26.71.1"
author       = "Alaydriem"
config_path  = "config.hcl"

claim "WorldDraw" {
  mode   = "Shared"
  reason = "Light numbers, chunk borders and spawn spheres"
}

claim "Hud" {
  mode   = "Shared"
  reason = "Info panel and mob markers"
}

keybind "toggle" {
  label       = "Cycle light levels"
  default     = "F3+L"
  capability  = "WorldDraw"
  scope       = "Global"
  config_path = "keys.toggle"
}

keybind "borders" {
  label       = "Cycle chunk borders"
  default     = "F3+G"
  capability  = "WorldDraw"
  scope       = "Global"
  config_path = "keys.borders"
}

keybind "sphere_drop" {
  label       = "Drop spawn sphere"
  default     = "F3+J"
  capability  = "WorldDraw"
  scope       = "Global"
  config_path = "keys.sphere_drop"
}

keybind "sphere_remove" {
  label       = "Remove nearest spawn sphere"
  default     = "F3+Shift+J"
  capability  = "WorldDraw"
  scope       = "Global"
  config_path = "keys.sphere_remove"
}

keybind "sphere_clear" {
  label       = "Remove all spawn spheres"
  default     = "F3+Alt+J"
  capability  = "WorldDraw"
  scope       = "Global"
  config_path = "keys.sphere_clear"
}

keybind "info" {
  label       = "Show info panel"
  default     = "F3+T"
  capability  = "Hud"
  scope       = "Global"
  config_path = "keys.info"
}

keybind "mobs" {
  label       = "Cycle mob markers"
  default     = "F3+N"
  capability  = "Hud"
  scope       = "Global"
  config_path = "keys.mobs"
}

section "visibility" {
  title = "Visibility"

  field "show_with_hidden_hud" {
    label   = "Show with the HUD hidden"
    help    = "Keeps light numbers, chunk borders and spawn spheres on when the HUD is hidden, for example in Freecam. They stay around you, not the camera"
    kind    = "bool"
    default = false
    apply   = "Live"
  }
}

section "keys" {
  title = "Keys"

  field "keys.toggle" {
    label   = "Cycle light levels"
    help    = "Goes to the next view: current light, light at night, off"
    kind    = "chord"
    default = "F3+L"
    apply   = "Live"
  }

  field "keys.borders" {
    label   = "Cycle chunk borders"
    kind    = "chord"
    default = "F3+G"
    apply   = "Live"
  }

  field "keys.sphere_drop" {
    label   = "Drop spawn sphere"
    kind    = "chord"
    default = "F3+J"
    apply   = "Live"
  }

  field "keys.sphere_remove" {
    label   = "Remove nearest spawn sphere"
    kind    = "chord"
    default = "F3+Shift+J"
    apply   = "Live"
  }

  field "keys.sphere_clear" {
    label   = "Remove all spawn spheres"
    kind    = "chord"
    default = "F3+Alt+J"
    apply   = "Live"
  }

  field "keys.info" {
    label   = "Show info panel"
    kind    = "chord"
    default = "F3+T"
    apply   = "Live"
  }

  field "keys.mobs" {
    label   = "Cycle mob markers"
    help    = "Goes to the next view: Off, Hostile, Friendly, All"
    kind    = "chord"
    default = "F3+N"
    apply   = "Live"
  }
}

section "info" {
  title = "Info panel"

  field "info.mode" {
    label   = "Key mode"
    kind    = { enum = { options = [{ value = "toggle", label = "Toggle" }, { value = "hold", label = "Hold" }] } }
    default = "toggle"
    apply   = "Live"
  }

  field "info.corner" {
    label   = "Corner"
    kind    = { enum = { options = [{ value = "top_left", label = "Top left" }, { value = "top_right", label = "Top right" }] } }
    default = "top_left"
    apply   = "Live"
  }

  field "info.refresh_seconds" {
    label   = "Refresh time"
    kind    = { float = { min = 0.05, max = 2.0, step = 0.05, unit = "s" } }
    default = 0.25
    apply   = "Live"
  }

  field "info.entity_radius" {
    label   = "Entity radius (blocks)"
    kind    = { float = { min = 4.0, max = 64.0, step = 1.0 } }
    default = 32.0
    apply   = "Live"
  }

  field "info.entity_scan_seconds" {
    label   = "Entity scan time"
    kind    = { float = { min = 0.1, max = 5.0, step = 0.1, unit = "s" } }
    default = 0.5
    apply   = "Live"
  }

  field "info.background_alpha" {
    label   = "Background opacity"
    kind    = { float = { min = 0.0, max = 1.0, step = 0.05 } }
    default = 0.5
    apply   = "Live"
  }

  field "info.top_offset" {
    label   = "Top offset"
    help    = "Moves the panel down, below the game's coordinates"
    kind    = { float = { min = 0.0, max = 200.0, step = 1.0 } }
    default = 24.0
    apply   = "Live"
  }

  field "info.show_position" {
    label   = "Position"
    help    = "Coordinates, the block you stand on, chunk and facing"
    kind    = "bool"
    default = true
    apply   = "Live"
  }

  field "info.show_world" {
    label   = "Dimension and biome"
    kind    = "bool"
    default = true
    apply   = "Live"
  }

  field "info.show_chunk" {
    label   = "Slime chunk"
    kind    = "bool"
    default = true
    apply   = "Live"
  }

  field "info.show_light" {
    label   = "Light at the feet"
    kind    = "bool"
    default = true
    apply   = "Live"
  }

  field "info.show_target" {
    label   = "Target"
    help    = "The block or entity under the crosshair"
    kind    = "bool"
    default = true
    apply   = "Live"
  }

  field "info.show_motion" {
    label   = "Speed"
    kind    = "bool"
    default = true
    apply   = "Live"
  }

  field "info.show_entities" {
    label   = "Entities"
    kind    = "bool"
    default = true
    apply   = "Live"
  }

  field "info.show_performance" {
    label   = "FPS and frame time"
    kind    = "bool"
    default = true
    apply   = "Live"
  }

  field "info.show_amml" {
    label   = "World and levels"
    help    = "World name, seed, connection, levels frame cost and memory"
    kind    = "bool"
    default = true
    apply   = "Live"
  }
}

section "mobs" {
  title = "Mob markers"

  field "mobs.mode" {
    label   = "Mob view"
    help    = "Which mobs the mod marks when you join a world. The key changes it for the session only"
    kind    = { enum = { options = [{ value = "off", label = "Off" }, { value = "hostile", label = "Hostile" }, { value = "friendly", label = "Friendly" }, { value = "all", label = "All" }] } }
    default = "off"
    apply   = "Live"
  }

  field "mobs.range" {
    label   = "Range"
    help    = "How many blocks from you, in every direction, the mod looks for mobs"
    kind    = { int = { min = 8, max = 256, step = 8 } }
    default = 64
    apply   = "Live"
  }

  field "mobs.players" {
    label   = "Show other players"
    help    = "Marks other players too, with the friendly style"
    kind    = "bool"
    default = false
    apply   = "Live"
  }

  field "mobs.hostile_color" {
    label   = "Hostile color"
    help    = "The color of the full box on hostile mobs"
    kind    = { color = { alpha = true, encoding = "FloatArray4" } }
    default = [1.0, 0.549, 0.102, 1.0]
    apply   = "Live"
  }

  field "mobs.friendly_color" {
    label   = "Friendly color"
    help    = "The color of the corner brackets on friendly mobs"
    kind    = { color = { alpha = true, encoding = "FloatArray4" } }
    default = [0.239, 0.608, 1.0, 1.0]
    apply   = "Live"
  }

  field "mobs.labels" {
    label   = "Labels"
    help    = "Aimed: one name on the mob nearest the screen center. Near: names on close mobs. None: no names"
    kind    = { enum = { options = [{ value = "aimed", label = "Aimed" }, { value = "near", label = "Near" }, { value = "none", label = "None" }] } }
    default = "aimed"
    apply   = "Live"
  }

  field "mobs.label_range" {
    label   = "Label range"
    help    = "With Near labels, mobs closer than this many blocks get a name"
    kind    = { int = { min = 0, max = 128, step = 1 } }
    default = 24
    apply   = "Live"
  }

  field "mobs.max_labels" {
    label   = "Most labels"
    help    = "With Near labels, the most names on the screen at one time"
    kind    = { int = { min = 1, max = 32, step = 1 } }
    default = 8
    apply   = "Live"
  }

  field "mobs.edge_arrows" {
    label   = "Edge arrows"
    help    = "Shows an arrow at the screen edge for mobs that are off the screen"
    kind    = "bool"
    default = true
    apply   = "Live"
  }

  field "mobs.max_arrows" {
    label   = "Most arrows"
    help    = "The most edge arrows on the screen at one time"
    kind    = { int = { min = 0, max = 32, step = 1 } }
    default = 8
    apply   = "Live"
  }
}

section "light" {
  title = "Light"

  field "light.red_max" {
    label   = "Red up to"
    help    = "Mobs spawn at or below this"
    kind    = { int = { min = 0, max = 15, step = 1 } }
    default = 0
    apply   = "Live"
  }

  field "light.yellow_max" {
    label   = "Yellow up to"
    kind    = { int = { min = 0, max = 15, step = 1 } }
    default = 7
    apply   = "Live"
  }
}

section "label" {
  title = "Labels"

  field "label.red" {
    label   = "Red colour"
    kind    = { color = { alpha = true, encoding = "FloatArray4" } }
    default = [1.0, 0.25, 0.25, 1.0]
    apply   = "Live"
  }

  field "label.yellow" {
    label   = "Yellow colour"
    kind    = { color = { alpha = true, encoding = "FloatArray4" } }
    default = [1.0, 0.85, 0.2, 1.0]
    apply   = "Live"
  }

  field "label.green" {
    label   = "Green colour"
    kind    = { color = { alpha = true, encoding = "FloatArray4" } }
    default = [0.35, 1.0, 0.35, 1.0]
    apply   = "Live"
  }

  field "label.lift" {
    label   = "Lift"
    help    = "Height above the block"
    kind    = { float = { min = 0.0, max = 0.05, step = 0.005 } }
    default = 0.02
    apply   = "Live"
  }

  field "label.scale" {
    label   = "Scale"
    help    = "Pixel size, 0.04 block at 1"
    kind    = { float = { min = 0.25, max = 4.0, step = 0.05 } }
    default = 1.0
    apply   = "Live"
  }
}

section "borders" {
  title = "Chunk borders"

  field "borders.line_color" {
    label   = "Line colour"
    kind    = { color = { alpha = true, encoding = "FloatArray4" } }
    default = [1.0, 1.0, 1.0, 0.6]
    apply   = "Live"
  }

  field "borders.edge_alpha" {
    label   = "Chunk edge opacity"
    kind    = { float = { min = 0.0, max = 1.0, step = 0.01 } }
    default = 0.69
    apply   = "Live"
  }

  field "borders.center_color" {
    label   = "Center line colour"
    kind    = { color = { alpha = true, encoding = "FloatArray4" } }
    default = [1.0, 1.0, 1.0, 0.6]
    apply   = "Live"
  }

  field "borders.line_width" {
    label   = "Line width"
    kind    = { float = { min = 0.01, max = 0.5, step = 0.01 } }
    default = 0.04
    apply   = "Live"
  }

  field "borders.edge_width" {
    label   = "Chunk edge width"
    kind    = { float = { min = 0.01, max = 0.5, step = 0.01 } }
    default = 0.08
    apply   = "Live"
  }

  field "borders.slime_highlight" {
    label   = "Highlight slime chunks"
    help    = "Draws the borders of slime chunks in green, in the Overworld only"
    kind    = "bool"
    default = true
    apply   = "Live"
  }
}

section "spheres" {
  title = "Spawn spheres"

  field "spheres.max_markers" {
    label   = "Maximum markers"
    kind    = { int = { min = 1, max = 64, step = 1 } }
    default = 16
    apply   = "Restart"
  }

  field "spheres.show_distance" {
    label   = "Show distance"
    kind    = { float = { min = 8.0, max = 256.0, step = 1.0 } }
    default = 96.0
    apply   = "Live"
  }

  field "spheres.inner_radius" {
    label   = "Inner radius"
    kind    = { float = { min = 1.0, max = 128.0, step = 0.5 } }
    default = 24.0
    apply   = "Live"
  }

  field "spheres.outer_radius" {
    label   = "Outer radius"
    kind    = { float = { min = 1.0, max = 128.0, step = 0.5 } }
    default = 44.5
    apply   = "Live"
  }

  field "spheres.inner_color" {
    label   = "Inner colour"
    kind    = { color = { alpha = true, encoding = "FloatArray4" } }
    default = [0.0, 1.0, 0.008, 0.08]
    apply   = "Live"
  }

  field "spheres.outer_color" {
    label   = "Outer colour"
    kind    = { color = { alpha = true, encoding = "FloatArray4" } }
    default = [1.0, 0.02, 0.008, 0.08]
    apply   = "Live"
  }

  field "spheres.spin" {
    label   = "Spin speed"
    kind    = { float = { min = -90.0, max = 90.0, step = 0.5 } }
    default = 2.5
    apply   = "Live"
  }
}

section "scan" {
  title = "Scan"

  field "scan.radius" {
    label   = "Radius (blocks)"
    kind    = { int = { min = 1, max = 32, step = 1 } }
    default = 24
    apply   = "Restart"
  }

  field "scan.pass_seconds" {
    label   = "Pass time"
    help    = "Time to rescan the whole radius"
    kind    = { float = { min = 0.05, max = 5.0, step = 0.05, unit = "s" } }
    default = 0.25
    apply   = "Restart"
  }

  field "scan.max_labels" {
    label   = "Most labels"
    help    = "Nearest are kept"
    kind    = { int = { min = 1, max = 139425, step = 256 } }
    default = 8192
    apply   = "Restart"
  }

  field "scan.max_columns_per_frame" {
    label   = "Columns per frame"
    kind    = { int = { min = 1, max = 4225, step = 16 } }
    default = 512
    apply   = "Restart"
  }
}

section "debug" {
  title = "Debug"

  field "telemetry" {
    label   = "Telemetry"
    help    = "Logs frame cost and memory every 2 s"
    kind    = "bool"
    default = false
    apply   = "Live"
  }

  field "memory_budget_mb" {
    label   = "Memory budget (MB)"
    help    = "Telemetry warns above it"
    kind    = { int = { min = 1, max = 1024, step = 1 } }
    default = 32
    apply   = "Restart"
  }
}
