# The steps of levels' in-game run, for amml's runner (docs/ingame.md in amml). F3+L takes the world draw lease; F3+G,
# F3+J and F3+Alt+J build borders and spheres; a chat command changes the dimension and back; F3+L shows the
# night light, and once more ends the lease.
# Set AMML_LEVELS_TELEMETRY_CONFIG to a levels config file to use it in place of the default `telemetry = true`.

# the dimension rows are globals: ingame_play sets them, ingame_check reads them
built_before=0
built_after=0
dim_before=0
dim_after=0

# F3 (VK 0x72 = 114) then the key
f3_chord() { post_chord "114,$1"; }

# types one chat command: `/` opens the chat with the slash, then the text and Enter
chat_command() {
  local text="$1" i
  post_key 191
  sleep 1
  for (( i = 0; i < ${#text}; i++ )); do
    post_char "${text:$i:1}" > /dev/null
  done
  post_key 13
  sleep 1
}

# the colour "r g b" of one fixed pixel of screenshot $1, or empty
pixel() { ps_run png-pixel.ps1 -Path "$(cygpath -w "$out_dir/$1.png")" -X 640 -Y 480 | tr -d '\r' || true; }

# the mod reads <mod>/config/config.hcl; the telemetry line `world drawn` needs telemetry on
ingame_setup() {
  local config_dir
  config_dir="$(mod_dir @alaydriem/levels)/config"
  mkdir -p "$config_dir"
  if [ -n "${AMML_LEVELS_TELEMETRY_CONFIG:-}" ]; then
    [ -f "$AMML_LEVELS_TELEMETRY_CONFIG" ] || { echo "AMML_LEVELS_TELEMETRY_CONFIG '$AMML_LEVELS_TELEMETRY_CONFIG' is not a file"; return 1; }
    cp "$AMML_LEVELS_TELEMETRY_CONFIG" "$config_dir/config.hcl"
  else
    printf 'telemetry = true\n' > "$config_dir/config.hcl"
  fi
  echo "wrote the levels run config (telemetry on) to $config_dir/config.hcl"
}

ingame_play() {
  local try
  wait_line modmanager "manager enabled" 180 || true
  wait_line levels "levels: manager linked" 120 || true
  wait_line loader 'top screen name .*hud_screen' 120 || return 0
  sleep 5
  alive || return 0
  echo "--- before the lease (screenshot)"
  shot off_before
  echo "--- lease on (F3+L)"
  for try in 1 2 3; do
    alive || break
    f3_chord 76
    wait_line levels "levels: world draw lease held" 8 && break
  done
  wait_line levels "levels: scan columns=[1-9][0-9]* surfaces=[1-9][0-9]*" 60 || true
  wait_line levels "levels: mesh built slot=label quads=[1-9][0-9]*" 60 || true
  wait_line levels "levels: world drawn meshes=[1-9][0-9]* vibrant=[01]" 60 || true
  sleep 1
  shot lease_on
  echo "--- borders (F3+G)"
  f3_chord 71
  wait_line levels "levels: mesh built slot=border quads=" 20 || true
  echo "--- sphere (F3+J)"
  f3_chord 74
  wait_line levels "levels: sphere dropped count=1" 15 || true
  wait_line levels "levels: mesh built slot=shell quads=" 20 || true
  echo "--- sphere clear (F3+Alt+J)"
  post_chord "114,18,74"
  wait_line levels "levels: spheres cleared" 15 || true
  echo "--- dimension change (nether and back): the plan changes, the border mesh is built again"
  built_before=$(count_lines levels "levels: mesh built slot=border")
  dim_before=$(count_lines levels "dimension changed, rescanning")
  # y 129 is above the Nether roof and y 320 is open air in the overworld: no suffocation, lava or fall damage in creative.
  # A dimension change does not make meshes stale, so the proof is a new border build and two rescans
  chat_command "execute in nether run tp @s ~ 129 ~"
  # the Nether load screen can take about 20 s; the mod compares dimensions only on frames with a player
  sleep 20
  chat_command "execute in overworld run tp @s ~ 320 ~"
  wait_line levels "levels: mesh built slot=border" 40 "$built_before" || true
  built_after=$(count_lines levels "levels: mesh built slot=border")
  dim_after=$(count_lines levels "dimension changed, rescanning")
  echo "--- night light (F3+L)"
  f3_chord 76
  sleep 1
  shot night_light
  echo "--- lease off (F3+L)"
  f3_chord 76
  wait_line levels "levels: world draw lease released" 15 || true
  sleep 1
  shot lease_off
}

ingame_check() {
  local name
  check levels "levels: manager linked" "manager link"
  check loader 'event offered .*"render\.world_rendered"' "event offered render.world_rendered"
  check loader 'area adapter .*"world\.scan_surfaces"' "area adapter world.scan_surfaces"
  # the catalog has one render.world_canvas row, version 2: the loader line names the area, compat checks the version
  check loader 'area adapter .*"render\.world_canvas"' "area adapter render.world_canvas (version 2)"
  check levels "levels: world draw lease held" "F3+L: world draw lease held"
  check levels "levels: scan columns=[1-9][0-9]* surfaces=[1-9][0-9]*" "scan columns and surfaces above 0"
  check levels "levels: mesh built slot=label quads=[1-9][0-9]*" "label mesh built (quads above 0)"
  check levels "levels: world drawn meshes=[1-9][0-9]* vibrant=[01]" "world drawn (meshes above 0)"
  check levels "levels: mesh built slot=border quads=" "F3+G: border mesh built"
  check levels "levels: sphere dropped count=1" "F3+J: sphere dropped"
  check levels "levels: mesh built slot=shell quads=" "sphere shell mesh built"
  check levels "levels: spheres cleared" "F3+Alt+J: spheres cleared"
  if [ "$built_after" -gt "$built_before" ]; then
    ok "dimension change: border mesh built again ($built_before -> $built_after)"
  else
    fail "dimension change: border mesh built again" "levels log: $built_before -> $built_after"
  fi
  # the mod rescans when LocalPlayer::dimension().id() changes: two lines (to the Nether and back) prove the loader's id
  if [ "$dim_after" -ge $(( dim_before + 2 )) ]; then
    ok "dimension change: rescans seen ($dim_before -> $dim_after)"
  else
    fail "dimension change: rescans seen" "levels log: $dim_before -> $dim_after, want 2 more"
  fi
  info "stale rebuild is attended (A5: Vibrant Visuals on/off makes every mesh stale)" "$(count_lines levels 'levels: meshes stale, rebuilt') stale lines seen"
  check levels "levels: world draw lease released" "F3+L: world draw lease released"
  # reported, not a pass by itself: the frame at one point differs with the lease on
  if [ -f "$out_dir/off_before.png" ] && [ -f "$out_dir/lease_on.png" ]; then
    info "pixel (640,480)" "before the lease: $(pixel off_before); with the lease: $(pixel lease_on); after: $(pixel lease_off)"
  fi
  for name in off_before lease_on night_light lease_off; do
    [ -f "$out_dir/$name.png" ] && info "screenshot" "$out_dir/$name.png"
  done
  return 0
}
