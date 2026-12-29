namespace    = "alaydriem"
name         = "levels"
display_name = "Levels"
version      = "26.71.2"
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

keybind "biome" {
  label       = "Toggle biome highlight"
  default     = "F3+B"
  capability  = "WorldDraw"
  scope       = "Global"
  config_path = "keys.biome"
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

  field "keys.biome" {
    label   = "Toggle biome highlight"
    help    = "Turns the highlight of the target biome on and off. With no target biome it plays a low sound"
    kind    = "chord"
    default = "F3+B"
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

section "biome" {
  title = "Biome"

  field "biome.highlight" {
    label   = "Highlight target biome"
    kind    = "bool"
    default = false
    apply   = "Live"
  }

  field "biome.target" {
    label   = "Target biome"
    kind    = { enum = { options = [
      { value = "none", label = "None" },
      { value = "bamboo_jungle", label = "Bamboo jungle" },
      { value = "bamboo_jungle_hills", label = "Bamboo jungle hills" },
      { value = "basalt_deltas", label = "Basalt deltas" },
      { value = "beach", label = "Beach" },
      { value = "birch_forest", label = "Birch forest" },
      { value = "birch_forest_hills", label = "Birch forest hills" },
      { value = "birch_forest_hills_mutated", label = "Birch forest hills mutated" },
      { value = "birch_forest_mutated", label = "Birch forest mutated" },
      { value = "cherry_grove", label = "Cherry grove" },
      { value = "cold_beach", label = "Cold beach" },
      { value = "cold_ocean", label = "Cold ocean" },
      { value = "cold_taiga", label = "Cold taiga" },
      { value = "cold_taiga_hills", label = "Cold taiga hills" },
      { value = "cold_taiga_mutated", label = "Cold taiga mutated" },
      { value = "crimson_forest", label = "Crimson forest" },
      { value = "dappled_forest", label = "Dappled forest" },
      { value = "deep_cold_ocean", label = "Deep cold ocean" },
      { value = "deep_dark", label = "Deep dark" },
      { value = "deep_frozen_ocean", label = "Deep frozen ocean" },
      { value = "deep_lukewarm_ocean", label = "Deep lukewarm ocean" },
      { value = "deep_ocean", label = "Deep ocean" },
      { value = "deep_warm_ocean", label = "Deep warm ocean" },
      { value = "desert", label = "Desert" },
      { value = "desert_hills", label = "Desert hills" },
      { value = "desert_mutated", label = "Desert mutated" },
      { value = "dripstone_caves", label = "Dripstone caves" },
      { value = "extreme_hills", label = "Extreme hills" },
      { value = "extreme_hills_edge", label = "Extreme hills edge" },
      { value = "extreme_hills_mutated", label = "Extreme hills mutated" },
      { value = "extreme_hills_plus_trees", label = "Extreme hills plus trees" },
      { value = "extreme_hills_plus_trees_mutated", label = "Extreme hills plus trees mutated" },
      { value = "flower_forest", label = "Flower forest" },
      { value = "forest", label = "Forest" },
      { value = "forest_hills", label = "Forest hills" },
      { value = "frozen_ocean", label = "Frozen ocean" },
      { value = "frozen_peaks", label = "Frozen peaks" },
      { value = "frozen_river", label = "Frozen river" },
      { value = "grove", label = "Grove" },
      { value = "ice_caves", label = "Ice caves" },
      { value = "ice_mountains", label = "Ice mountains" },
      { value = "ice_plains", label = "Ice plains" },
      { value = "ice_plains_spikes", label = "Ice plains spikes" },
      { value = "jagged_peaks", label = "Jagged peaks" },
      { value = "jungle", label = "Jungle" },
      { value = "jungle_edge", label = "Jungle edge" },
      { value = "jungle_edge_mutated", label = "Jungle edge mutated" },
      { value = "jungle_hills", label = "Jungle hills" },
      { value = "jungle_mutated", label = "Jungle mutated" },
      { value = "legacy_frozen_ocean", label = "Legacy frozen ocean" },
      { value = "lukewarm_ocean", label = "Lukewarm ocean" },
      { value = "lush_caves", label = "Lush caves" },
      { value = "mangrove_swamp", label = "Mangrove swamp" },
      { value = "meadow", label = "Meadow" },
      { value = "mega_taiga", label = "Mega taiga" },
      { value = "mega_taiga_hills", label = "Mega taiga hills" },
      { value = "mesa", label = "Mesa" },
      { value = "mesa_bryce", label = "Mesa bryce" },
      { value = "mesa_plateau", label = "Mesa plateau" },
      { value = "mesa_plateau_mutated", label = "Mesa plateau mutated" },
      { value = "mesa_plateau_stone", label = "Mesa plateau stone" },
      { value = "mesa_plateau_stone_mutated", label = "Mesa plateau stone mutated" },
      { value = "mushroom_island", label = "Mushroom island" },
      { value = "mushroom_island_shore", label = "Mushroom island shore" },
      { value = "hell", label = "Nether wastes" },
      { value = "ocean", label = "Ocean" },
      { value = "pale_garden", label = "Pale garden" },
      { value = "plains", label = "Plains" },
      { value = "redwood_taiga_hills_mutated", label = "Redwood taiga hills mutated" },
      { value = "redwood_taiga_mutated", label = "Redwood taiga mutated" },
      { value = "river", label = "River" },
      { value = "roofed_forest", label = "Roofed forest" },
      { value = "roofed_forest_mutated", label = "Roofed forest mutated" },
      { value = "savanna", label = "Savanna" },
      { value = "savanna_mutated", label = "Savanna mutated" },
      { value = "savanna_plateau", label = "Savanna plateau" },
      { value = "savanna_plateau_mutated", label = "Savanna plateau mutated" },
      { value = "snowy_slopes", label = "Snowy slopes" },
      { value = "soulsand_valley", label = "Soulsand valley" },
      { value = "stone_beach", label = "Stone beach" },
      { value = "stony_peaks", label = "Stony peaks" },
      { value = "sulfur_caves", label = "Sulfur caves" },
      { value = "sunflower_plains", label = "Sunflower plains" },
      { value = "swampland", label = "Swampland" },
      { value = "swampland_mutated", label = "Swampland mutated" },
      { value = "taiga", label = "Taiga" },
      { value = "taiga_hills", label = "Taiga hills" },
      { value = "taiga_mutated", label = "Taiga mutated" },
      { value = "warm_ocean", label = "Warm ocean" },
      { value = "warped_forest", label = "Warped forest" },
    ] } }
    default = "none"
    apply   = "Live"
  }

  field "biome.lines" {
    label   = "Lines"
    kind    = { enum = { options = [{ value = "flat", label = "Flat surfaces" }, { value = "grid", label = "4 x 4 squares" }] } }
    default = "flat"
    apply   = "Live"
  }

  field "biome.colors.bamboo_jungle" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "bamboo_jungle" }
  }

  field "biome.line_colors.bamboo_jungle" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "bamboo_jungle" }
  }

  field "biome.colors.bamboo_jungle_hills" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "bamboo_jungle_hills" }
  }

  field "biome.line_colors.bamboo_jungle_hills" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "bamboo_jungle_hills" }
  }

  field "biome.colors.basalt_deltas" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.251, 0.878, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "basalt_deltas" }
  }

  field "biome.line_colors.basalt_deltas" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.882, 0.29, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "basalt_deltas" }
  }

  field "biome.colors.beach" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "beach" }
  }

  field "biome.line_colors.beach" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.063, 0.094, 0.251, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "beach" }
  }

  field "biome.colors.birch_forest" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "birch_forest" }
  }

  field "biome.line_colors.birch_forest" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "birch_forest" }
  }

  field "biome.colors.birch_forest_hills" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "birch_forest_hills" }
  }

  field "biome.line_colors.birch_forest_hills" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "birch_forest_hills" }
  }

  field "biome.colors.birch_forest_hills_mutated" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "birch_forest_hills_mutated" }
  }

  field "biome.line_colors.birch_forest_hills_mutated" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "birch_forest_hills_mutated" }
  }

  field "biome.colors.birch_forest_mutated" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "birch_forest_mutated" }
  }

  field "biome.line_colors.birch_forest_mutated" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "birch_forest_mutated" }
  }

  field "biome.colors.cherry_grove" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.31, 0.549, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "cherry_grove" }
  }

  field "biome.line_colors.cherry_grove" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "cherry_grove" }
  }

  field "biome.colors.cold_beach" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.361, 0.878, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "cold_beach" }
  }

  field "biome.line_colors.cold_beach" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.063, 0.094, 0.251, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "cold_beach" }
  }

  field "biome.colors.cold_ocean" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "cold_ocean" }
  }

  field "biome.line_colors.cold_ocean" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "cold_ocean" }
  }

  field "biome.colors.cold_taiga" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.361, 0.878, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "cold_taiga" }
  }

  field "biome.line_colors.cold_taiga" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "cold_taiga" }
  }

  field "biome.colors.cold_taiga_hills" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.361, 0.878, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "cold_taiga_hills" }
  }

  field "biome.line_colors.cold_taiga_hills" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "cold_taiga_hills" }
  }

  field "biome.colors.cold_taiga_mutated" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.361, 0.878, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "cold_taiga_mutated" }
  }

  field "biome.line_colors.cold_taiga_mutated" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "cold_taiga_mutated" }
  }

  field "biome.colors.crimson_forest" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.251, 0.878, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "crimson_forest" }
  }

  field "biome.line_colors.crimson_forest" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.882, 0.29, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "crimson_forest" }
  }

  field "biome.colors.dappled_forest" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "dappled_forest" }
  }

  field "biome.line_colors.dappled_forest" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "dappled_forest" }
  }

  field "biome.colors.deep_cold_ocean" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "deep_cold_ocean" }
  }

  field "biome.line_colors.deep_cold_ocean" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "deep_cold_ocean" }
  }

  field "biome.colors.deep_dark" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.878, 0.69, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "deep_dark" }
  }

  field "biome.line_colors.deep_dark" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.882, 0.29, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "deep_dark" }
  }

  field "biome.colors.deep_frozen_ocean" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "deep_frozen_ocean" }
  }

  field "biome.line_colors.deep_frozen_ocean" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "deep_frozen_ocean" }
  }

  field "biome.colors.deep_lukewarm_ocean" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "deep_lukewarm_ocean" }
  }

  field "biome.line_colors.deep_lukewarm_ocean" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "deep_lukewarm_ocean" }
  }

  field "biome.colors.deep_ocean" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "deep_ocean" }
  }

  field "biome.line_colors.deep_ocean" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "deep_ocean" }
  }

  field "biome.colors.deep_warm_ocean" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "deep_warm_ocean" }
  }

  field "biome.line_colors.deep_warm_ocean" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "deep_warm_ocean" }
  }

  field "biome.colors.desert" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "desert" }
  }

  field "biome.line_colors.desert" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.063, 0.094, 0.251, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "desert" }
  }

  field "biome.colors.desert_hills" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "desert_hills" }
  }

  field "biome.line_colors.desert_hills" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.063, 0.094, 0.251, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "desert_hills" }
  }

  field "biome.colors.desert_mutated" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "desert_mutated" }
  }

  field "biome.line_colors.desert_mutated" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.063, 0.094, 0.251, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "desert_mutated" }
  }

  field "biome.colors.dripstone_caves" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.8, 0.561, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "dripstone_caves" }
  }

  field "biome.line_colors.dripstone_caves" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.882, 0.29, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "dripstone_caves" }
  }

  field "biome.colors.extreme_hills" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "extreme_hills" }
  }

  field "biome.line_colors.extreme_hills" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "extreme_hills" }
  }

  field "biome.colors.extreme_hills_edge" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "extreme_hills_edge" }
  }

  field "biome.line_colors.extreme_hills_edge" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "extreme_hills_edge" }
  }

  field "biome.colors.extreme_hills_mutated" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "extreme_hills_mutated" }
  }

  field "biome.line_colors.extreme_hills_mutated" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "extreme_hills_mutated" }
  }

  field "biome.colors.extreme_hills_plus_trees" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "extreme_hills_plus_trees" }
  }

  field "biome.line_colors.extreme_hills_plus_trees" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "extreme_hills_plus_trees" }
  }

  field "biome.colors.extreme_hills_plus_trees_mutated" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "extreme_hills_plus_trees_mutated" }
  }

  field "biome.line_colors.extreme_hills_plus_trees_mutated" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "extreme_hills_plus_trees_mutated" }
  }

  field "biome.colors.flower_forest" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "flower_forest" }
  }

  field "biome.line_colors.flower_forest" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "flower_forest" }
  }

  field "biome.colors.forest" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "forest" }
  }

  field "biome.line_colors.forest" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "forest" }
  }

  field "biome.colors.forest_hills" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "forest_hills" }
  }

  field "biome.line_colors.forest_hills" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "forest_hills" }
  }

  field "biome.colors.frozen_ocean" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "frozen_ocean" }
  }

  field "biome.line_colors.frozen_ocean" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "frozen_ocean" }
  }

  field "biome.colors.frozen_peaks" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.361, 0.878, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "frozen_peaks" }
  }

  field "biome.line_colors.frozen_peaks" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.063, 0.094, 0.251, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "frozen_peaks" }
  }

  field "biome.colors.frozen_river" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.361, 0.878, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "frozen_river" }
  }

  field "biome.line_colors.frozen_river" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "frozen_river" }
  }

  field "biome.colors.grove" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.361, 0.878, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "grove" }
  }

  field "biome.line_colors.grove" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "grove" }
  }

  field "biome.colors.hell" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.251, 0.878, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "hell" }
  }

  field "biome.line_colors.hell" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.882, 0.29, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "hell" }
  }

  field "biome.colors.ice_caves" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.361, 0.878, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "ice_caves" }
  }

  field "biome.line_colors.ice_caves" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.063, 0.094, 0.251, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "ice_caves" }
  }

  field "biome.colors.ice_mountains" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.361, 0.878, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "ice_mountains" }
  }

  field "biome.line_colors.ice_mountains" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "ice_mountains" }
  }

  field "biome.colors.ice_plains" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.361, 0.878, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "ice_plains" }
  }

  field "biome.line_colors.ice_plains" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "ice_plains" }
  }

  field "biome.colors.ice_plains_spikes" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.361, 0.878, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "ice_plains_spikes" }
  }

  field "biome.line_colors.ice_plains_spikes" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.063, 0.094, 0.251, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "ice_plains_spikes" }
  }

  field "biome.colors.jagged_peaks" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.361, 0.878, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "jagged_peaks" }
  }

  field "biome.line_colors.jagged_peaks" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.063, 0.094, 0.251, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "jagged_peaks" }
  }

  field "biome.colors.jungle" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "jungle" }
  }

  field "biome.line_colors.jungle" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "jungle" }
  }

  field "biome.colors.jungle_edge" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "jungle_edge" }
  }

  field "biome.line_colors.jungle_edge" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "jungle_edge" }
  }

  field "biome.colors.jungle_edge_mutated" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "jungle_edge_mutated" }
  }

  field "biome.line_colors.jungle_edge_mutated" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "jungle_edge_mutated" }
  }

  field "biome.colors.jungle_hills" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "jungle_hills" }
  }

  field "biome.line_colors.jungle_hills" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "jungle_hills" }
  }

  field "biome.colors.jungle_mutated" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "jungle_mutated" }
  }

  field "biome.line_colors.jungle_mutated" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "jungle_mutated" }
  }

  field "biome.colors.legacy_frozen_ocean" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "legacy_frozen_ocean" }
  }

  field "biome.line_colors.legacy_frozen_ocean" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "legacy_frozen_ocean" }
  }

  field "biome.colors.lukewarm_ocean" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "lukewarm_ocean" }
  }

  field "biome.line_colors.lukewarm_ocean" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "lukewarm_ocean" }
  }

  field "biome.colors.lush_caves" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.8, 0.561, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "lush_caves" }
  }

  field "biome.line_colors.lush_caves" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "lush_caves" }
  }

  field "biome.colors.mangrove_swamp" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mangrove_swamp" }
  }

  field "biome.line_colors.mangrove_swamp" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mangrove_swamp" }
  }

  field "biome.colors.meadow" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "meadow" }
  }

  field "biome.line_colors.meadow" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "meadow" }
  }

  field "biome.colors.mega_taiga" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mega_taiga" }
  }

  field "biome.line_colors.mega_taiga" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mega_taiga" }
  }

  field "biome.colors.mega_taiga_hills" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mega_taiga_hills" }
  }

  field "biome.line_colors.mega_taiga_hills" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mega_taiga_hills" }
  }

  field "biome.colors.mesa" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.251, 0.878, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mesa" }
  }

  field "biome.line_colors.mesa" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mesa" }
  }

  field "biome.colors.mesa_bryce" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.251, 0.878, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mesa_bryce" }
  }

  field "biome.line_colors.mesa_bryce" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mesa_bryce" }
  }

  field "biome.colors.mesa_plateau" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.251, 0.878, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mesa_plateau" }
  }

  field "biome.line_colors.mesa_plateau" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mesa_plateau" }
  }

  field "biome.colors.mesa_plateau_mutated" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.251, 0.878, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mesa_plateau_mutated" }
  }

  field "biome.line_colors.mesa_plateau_mutated" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mesa_plateau_mutated" }
  }

  field "biome.colors.mesa_plateau_stone" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.251, 0.878, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mesa_plateau_stone" }
  }

  field "biome.line_colors.mesa_plateau_stone" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mesa_plateau_stone" }
  }

  field "biome.colors.mesa_plateau_stone_mutated" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.251, 0.878, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mesa_plateau_stone_mutated" }
  }

  field "biome.line_colors.mesa_plateau_stone_mutated" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mesa_plateau_stone_mutated" }
  }

  field "biome.colors.mushroom_island" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.251, 0.878, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mushroom_island" }
  }

  field "biome.line_colors.mushroom_island" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mushroom_island" }
  }

  field "biome.colors.mushroom_island_shore" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.251, 0.878, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mushroom_island_shore" }
  }

  field "biome.line_colors.mushroom_island_shore" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "mushroom_island_shore" }
  }

  field "biome.colors.ocean" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "ocean" }
  }

  field "biome.line_colors.ocean" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "ocean" }
  }

  field "biome.colors.pale_garden" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "pale_garden" }
  }

  field "biome.line_colors.pale_garden" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "pale_garden" }
  }

  field "biome.colors.plains" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "plains" }
  }

  field "biome.line_colors.plains" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "plains" }
  }

  field "biome.colors.redwood_taiga_hills_mutated" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "redwood_taiga_hills_mutated" }
  }

  field "biome.line_colors.redwood_taiga_hills_mutated" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "redwood_taiga_hills_mutated" }
  }

  field "biome.colors.redwood_taiga_mutated" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "redwood_taiga_mutated" }
  }

  field "biome.line_colors.redwood_taiga_mutated" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "redwood_taiga_mutated" }
  }

  field "biome.colors.river" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "river" }
  }

  field "biome.line_colors.river" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "river" }
  }

  field "biome.colors.roofed_forest" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "roofed_forest" }
  }

  field "biome.line_colors.roofed_forest" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "roofed_forest" }
  }

  field "biome.colors.roofed_forest_mutated" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "roofed_forest_mutated" }
  }

  field "biome.line_colors.roofed_forest_mutated" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "roofed_forest_mutated" }
  }

  field "biome.colors.savanna" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "savanna" }
  }

  field "biome.line_colors.savanna" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "savanna" }
  }

  field "biome.colors.savanna_mutated" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "savanna_mutated" }
  }

  field "biome.line_colors.savanna_mutated" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "savanna_mutated" }
  }

  field "biome.colors.savanna_plateau" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "savanna_plateau" }
  }

  field "biome.line_colors.savanna_plateau" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "savanna_plateau" }
  }

  field "biome.colors.savanna_plateau_mutated" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "savanna_plateau_mutated" }
  }

  field "biome.line_colors.savanna_plateau_mutated" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "savanna_plateau_mutated" }
  }

  field "biome.colors.snowy_slopes" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.361, 0.878, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "snowy_slopes" }
  }

  field "biome.line_colors.snowy_slopes" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.063, 0.094, 0.251, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "snowy_slopes" }
  }

  field "biome.colors.soulsand_valley" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.251, 0.878, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "soulsand_valley" }
  }

  field "biome.line_colors.soulsand_valley" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.882, 0.29, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "soulsand_valley" }
  }

  field "biome.colors.stone_beach" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "stone_beach" }
  }

  field "biome.line_colors.stone_beach" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.063, 0.094, 0.251, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "stone_beach" }
  }

  field "biome.colors.stony_peaks" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.8, 0.561, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "stony_peaks" }
  }

  field "biome.line_colors.stony_peaks" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.882, 0.29, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "stony_peaks" }
  }

  field "biome.colors.sulfur_caves" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [0.8, 0.561, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "sulfur_caves" }
  }

  field "biome.line_colors.sulfur_caves" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.882, 0.29, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "sulfur_caves" }
  }

  field "biome.colors.sunflower_plains" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "sunflower_plains" }
  }

  field "biome.line_colors.sunflower_plains" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "sunflower_plains" }
  }

  field "biome.colors.swampland" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "swampland" }
  }

  field "biome.line_colors.swampland" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "swampland" }
  }

  field "biome.colors.swampland_mutated" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "swampland_mutated" }
  }

  field "biome.line_colors.swampland_mutated" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "swampland_mutated" }
  }

  field "biome.colors.taiga" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "taiga" }
  }

  field "biome.line_colors.taiga" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "taiga" }
  }

  field "biome.colors.taiga_hills" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "taiga_hills" }
  }

  field "biome.line_colors.taiga_hills" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "taiga_hills" }
  }

  field "biome.colors.taiga_mutated" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "taiga_mutated" }
  }

  field "biome.line_colors.taiga_mutated" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "taiga_mutated" }
  }

  field "biome.colors.warm_ocean" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "warm_ocean" }
  }

  field "biome.line_colors.warm_ocean" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 1.0, 1.0, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "warm_ocean" }
  }

  field "biome.colors.warped_forest" {
    label     = "Tint color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.31, 0.639, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "warped_forest" }
  }

  field "biome.line_colors.warped_forest" {
    label     = "Line color"
    kind      = { color = { alpha = false, encoding = "FloatArray4" } }
    default   = [1.0, 0.882, 0.29, 1.0]
    apply     = "Live"
    show_when = { field = "biome.target", equals = "warped_forest" }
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
