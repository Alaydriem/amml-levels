# The steps of the biome highlight run, for amml's runner (docs/ingame.md in amml). One run is one picture case: the
# levels config is written before the start, the player waits in the lush cave of the world `amml-test-biome`, takes a
# picture, goes to the Nether and back, and takes a second picture.
#   AMML_BIOME_CASE      off, flat, grid or freecam
#   AMML_BIOME_GRAPHICS  1 (Fancy) or 2 (Vibrant Visuals)
#   AMML_BIOME_SETTLE    seconds to wait for the chunks before a picture (default 45)
#   AMML_BIOME_FLY       seconds W is held in the freecam case (default 3)
#   AMML_BIOME_DOWN      seconds Shift is held before W in the freecam case, to go down (default 0)
#   AMML_BIOME_VIEW      the tp arguments of the view, "x y z yaw pitch" (default: the saved view)
# The lush cave view is the one saved in the world. It is set again before each picture, because the mouse moves of the
# start turn the camera. The freecam case has flat lines and needs the freecam mod (scripts/ingame.sh,
# AMML_FREECAM_DIST): in place of the Nether trip it flies the free camera away from the player and takes a picture
# there and one after the flight.
#
# The surface case set measures the cost on the surface: AMML_BIOME_PLACE is badlands or jungle, with the cases off,
# flat and grid. The player joins in the cave, goes to the place, waits, stands still for two 30 s windows, then flies
# straight for 30 s. A monitor (ingame-biome-monitor.ps1) writes memory, CPU time and GPU use to monitor.csv, and
# marks.txt has the UTC time of each part.
#   AMML_BIOME_SWITCH    1: after the flight, switch the highlight off and on again with keys in the manager panel
#   AMML_BIOME_WATER     1: after the flight, fill a water pool in the place and take the picture <mode>-water
#                        only: no measurement. Fill the pool, ask the game with testforblock, and take low pictures of the
#                        water with the highlight on and then off
# graphics_mode and gfx_viewdistance (30 chunks) are changed for the run only; the runner puts them back.

biome_settle="${AMML_BIOME_SETTLE:-45}"
biome_distance=480
biome_scripts="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
biome_view="${AMML_BIOME_VIEW:-2632.35 -16 -522.76 -17.56 34.19}"
biome_fly="${AMML_BIOME_FLY:-3}"
biome_down="${AMML_BIOME_DOWN:-0}"
# loader log counts, set by ingame_play and read by ingame_check
cost_at_return=0
cleared_before_close=0

# the surface places: the levels biome target and the tp arguments of the view
biome_target=lush_caves
biome_place="${AMML_BIOME_PLACE:-}"
place_view=""
case "$biome_place" in
  badlands) biome_target=mesa; place_view="2850 130 -1645 180 35" ;;
  jungle) biome_target=jungle; place_view="2536 95 -491 0 25" ;;
esac

# disables the game window, so that the person's mouse cannot act on the run; posted keys still arrive
lock_window() {
  powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass \
    -File "$(cygpath -w "$biome_scripts/ingame-biome-lock.ps1")" -ProcessId "$game_pid" | tr -d '\r' \
    || echo "window lock failed"
}

# the client size the surface pictures and GPU numbers are taken at; the game window keeps the size a person last gave
# it, so each run sets it
size_window() {
  local script line after outer width=2157 height=1278
  script="$(cygpath -w "$amml_root/scripts/resize-game-window.ps1")"
  line=$(powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass \
    -File "$script" -ProcessId "$game_pid" -Width "$width" -Height "$height" | tr -d '\r')
  after="${line##*after=}"
  outer="${after##*outer=}"
  after="${after%% *}"
  powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass \
    -File "$script" -ProcessId "$game_pid" -Width "$(( width + ${outer%x*} - ${after%x*} ))" \
    -Height "$(( height + ${outer#*x} - ${after#*x} ))" | tr -d '\r'
}

# writes the UTC time of the part that starts now
mark() {
  echo "$1 $(date -u '+%Y-%m-%d %H:%M:%S')" >> "$out_dir/marks.txt"
}

# the value of biome.highlight in the levels config now
highlight_now() {
  sed -n 's/^ *highlight = \([a-z]*\).*/\1/p' "$(mod_dir @alaydriem/levels)/config/config.hcl" | tr -d '\r'
}

# closes the manager panel when the modmanager log has more opened than closed lines
panel_close() {
  if [ "$(count_lines modmanager 'panel opened')" -gt "$(count_lines modmanager 'panel closed')" ]; then
    post_chord "17,16,121"
    sleep 2
  fi
}

# the highlight changes the loader has logged in this run
highlight_events() {
  count_lines loader 'biome tint set [{]|biome tint cleared'
}

# opens the manager panel, moves back with Shift+Tab to the biome highlight switch, presses it and closes the panel.
# The panel is opened and closed once first, because the first opening of a session has another focus order. The
# switch is found by the loader's log; another switch that changes the config on the way is pressed back
toggle_highlight() {
  local i from config before
  config="$(mod_dir @alaydriem/levels)/config/config.hcl"
  before="$out_dir/config-before.hcl"
  from=$(highlight_events)
  post_chord "17,16,121"
  sleep 3
  panel_close
  post_chord "17,16,121"
  sleep 3
  for (( i = 0; i < 39; i++ )); do post_chord "16,9" > /dev/null; done
  for (( i = 0; i < 8; i++ )); do
    cp "$config" "$before"
    post_key 32 > /dev/null
    sleep 4
    [ "$(highlight_events)" != "$from" ] && break
    cmp -s "$before" "$config" || { post_key 32 > /dev/null; sleep 4; }
    post_chord "16,9" > /dev/null
  done
  echo "highlight is $(highlight_now) after $i more steps, loader changes $from to $(highlight_events)"
  panel_close
}

# a stone floor with a water pool in the highlighted biome, seen from above
water_picture() {
  # the game then answers each fill on the HUD, so the picture shows that the water was placed
  chat_command "gamerule sendcommandfeedback true"
  chat_command "tp @s 2850 126 -1640 180 45"
  sleep 5
  chat_command "fill 2845 119 -1653 2855 119 -1643 stone"
  chat_command "fill 2845 120 -1653 2855 120 -1643 stone"
  chat_command "fill 2848 120 -1650 2852 120 -1646 water"
  sleep 15
  shot "$(biome_mode)-water"
}

# the water pool from a low angle, the same view with the highlight on and off. The picture <mode>-water-answer
# shows the game's answers to fill and testforblock
water_compare() {
  local low="2850 121 -1643.5 180 22" i
  chat_command "gamerule sendcommandfeedback true"
  chat_command "tp @s 2850 126 -1640 180 45"
  sleep 90
  alive || return 0
  chat_command "fill 2845 119 -1653 2855 119 -1643 stone"
  chat_command "fill 2845 120 -1653 2855 120 -1643 stone"
  chat_command "fill 2848 120 -1650 2852 120 -1646 water"
  chat_command "testforblock 2850 120 -1648 water"
  sleep 2
  shot "$(biome_mode)-water-answer"
  chat_command "tp @s $low"
  sleep 20
  shot "$(biome_mode)-water-low-on"
  for i in 1 2 3; do
    [ "$(count_lines loader 'biome tint cleared')" -gt 0 ] && break
    toggle_highlight
  done
  sleep 45
  chat_command "tp @s $low"
  sleep 20
  shot "$(biome_mode)-water-low-off"
}

surface_play() {
  local name monitor
  if [ "${AMML_BIOME_WATER:-}" = "only" ]; then water_compare; return 0; fi
  name="$(biome_mode)-$biome_place-$AMML_BIOME_CASE"
  rm -f "$out_dir/monitor.stop" "$out_dir/marks.txt"
  powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass \
    -File "$(cygpath -w "$biome_scripts/ingame-biome-monitor.ps1")" -ProcessId "$game_pid" \
    -Out "$(cygpath -w "$out_dir/monitor.csv")" -Stop "$(cygpath -w "$out_dir/monitor.stop")" > /dev/null 2>&1 &
  monitor=$!
  mark join
  sleep 20
  mark tp
  chat_command "tp @s $place_view"
  sleep 100
  alive || return 0
  note_other_games still
  lock_window
  mark still1
  sleep 30
  mark still1_end
  shot "$name"
  sleep 30
  lock_window
  mark still2
  sleep 30
  mark still2_end
  alive || return 0
  lock_window
  mark fly
  post_key 87 down
  sleep 30
  post_key 87 up
  mark fly_end
  sleep 20
  alive || return 0
  shot "$name-after-flight"
  mark end
  if [ "${AMML_BIOME_SWITCH:-}" = "1" ]; then
    mark switch_off
    toggle_highlight
    sleep 45
    shot "$name-switched-off"
    mark switch_on
    toggle_highlight
    sleep 45
    mark switch_end
  fi
  if [ "${AMML_BIOME_WATER:-}" = "1" ]; then water_picture; fi
  note_other_games end
  : > "$out_dir/monitor.stop"
  wait "$monitor" || true
}

surface_check() {
  local name
  name="$(biome_mode)-$biome_place-$AMML_BIOME_CASE"
  check levels "levels: manager linked" "manager link"
  if [ "${AMML_BIOME_WATER:-}" = "only" ]; then
    local picture
    for picture in water-answer water-low-on water-low-off; do
      if [ -f "$out_dir/$(biome_mode)-$picture.png" ]; then info "screenshot" "$out_dir/$(biome_mode)-$picture.png"
      else fail "screenshot $picture" "not taken"; fi
    done
    check loader "biome tint set .*minecraft:$biome_target" "biome tint set: $biome_target"
    check loader "biome tint cleared" "highlight switched off"
    return 0
  fi
  if [ "$AMML_BIOME_CASE" = "off" ]; then
    if [ "$(count_lines loader 'biome tint set')" -eq 0 ]; then ok "highlight off: no biome tint set"
    else fail "highlight off: no biome tint set" "the loader log has 'biome tint set' lines"; fi
  else
    check loader "biome tint set .*minecraft:$biome_target.*$AMML_BIOME_CASE" "biome tint set: $biome_target, $AMML_BIOME_CASE"
    if [ "$(run_lines loader | grep '"biome tint cost"' | grep -c '"hits":[1-9]' || true)" -gt 0 ]; then
      ok "cost windows with painted blocks"
    else
      fail "cost windows with painted blocks" "no biome tint cost window with hits above 0"
    fi
  fi
  check loader 'perf .*overlay\.present' "frame perf lines"
  if [ -s "$out_dir/monitor.csv" ] && grep -q '^end ' "$out_dir/marks.txt"; then ok "monitor rows and end mark"
  else fail "monitor" "no monitor.csv or no end mark"; fi
  run_lines loader | grep -E 'biome tint|overlay\.present|panic' > "$out_dir/biome-lines.txt" || true
  run_lines levels | grep -E 'telemetry fps|levels: biome|panic' >> "$out_dir/biome-lines.txt" || true
  if [ -f "$out_dir/$name.png" ]; then info "screenshot" "$out_dir/$name.png"; else fail "screenshot $name" "not taken"; fi
  return 0
}

# types one character. `powershell -File` cannot take a lone `-` as a value, so the minus sign goes through -Command
type_char() {
  if [ "$1" = "-" ]; then
    powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass \
      -Command "& '$(cygpath -w "$amml_root/scripts/post-char.ps1")' -ProcessId $game_pid -Char ([char]45)" > /dev/null \
      || echo "posting char - failed"
  else
    post_char "$1" > /dev/null
  fi
}

# the Minecraft processes other than the game of this run, one line each under label $1; they can change the times
note_other_games() {
  echo "$1: own game pid $game_pid" >> "$out_dir/other-games.txt"
  powershell.exe -NoProfile -NonInteractive -Command \
    "Get-Process -Name Minecraft.Windows -ErrorAction SilentlyContinue | Where-Object { \$_.Id -ne $game_pid } | ForEach-Object { '$1: other pid ' + \$_.Id + ' ' + \$_.Path }" \
    | tr -d '\r' >> "$out_dir/other-games.txt" || true
}

# flies the free camera (F3+P), takes a picture under flight and one after it; $1 is fancy or vibrant
freecam_flight() {
  local try
  echo "--- flight on (F3+P)"
  for try in 1 2 3; do
    alive || break
    post_chord "114,80"
    wait_line freecam "freecam on free_camera=set" 8 && break
  done
  if [ "$biome_down" != "0" ]; then
    echo "--- hold Shift for $biome_down s"
    post_key 16 down
    sleep "$biome_down"
    post_key 16 up
  fi
  echo "--- hold W for $biome_fly s"
  post_key 87 down
  sleep "$biome_fly"
  post_key 87 up
  wait_line freecam "flight moved distance=" 10 || true
  sleep "$biome_settle"
  alive || return 0
  note_other_games picture
  shot "$1-freecam"
  echo "--- flight off (F3+P)"
  post_chord "114,80"
  wait_line freecam "freecam off free_camera=released" 10 || true
  sleep 5
  alive || return 0
  shot "$1-freecam-after"
  note_other_games end
  cleared_before_close=$(count_lines loader "biome tint cleared")
}

# types one chat command: `/` opens the chat with the slash, then the text and Enter
chat_command() {
  local text="$1" i
  post_key 191
  sleep 1
  for (( i = 0; i < ${#text}; i++ )); do
    type_char "${text:$i:1}"
  done
  post_key 13
  sleep 1
}

# fancy or vibrant, from AMML_BIOME_GRAPHICS
biome_mode() {
  if [ "${AMML_BIOME_GRAPHICS:-}" = "2" ]; then echo vibrant; else echo fancy; fi
}

# the value of options.txt key $1 in the first options file of the instance's data_dir that has it
option_value() {
  local options value
  for options in "$data_dir"/Minecraft\ Bedrock*/Users/*/games/com.mojang/minecraftpe/options.txt; do
    [ -f "$options" ] || continue
    value=$(sed -n "s/^$1:\([^\r]*\).*/\1/p" "$options")
    [ -n "$value" ] && { echo "$value"; return 0; }
  done
  return 1
}

# sets options.txt key $1 to $2 for the run
option_for_run() {
  local from
  from=$(option_value "$1") || { echo "no '$1' in the options.txt of $data_dir"; return 1; }
  if [ "$from" = "$2" ]; then echo "$1 is already $2"; return 0; fi
  run_option_set "$1" "$from" "$2"
}

ingame_setup() {
  local config_dir highlight=true lines=flat pristine
  case "${AMML_BIOME_CASE:-}" in
    off) highlight=false ;;
    flat | freecam) ;;
    grid) lines=grid ;;
    *) echo "AMML_BIOME_CASE must be off, flat, grid or freecam, got '${AMML_BIOME_CASE:-}'"; return 1 ;;
  esac
  case "${AMML_BIOME_GRAPHICS:-}" in
    1 | 2) ;;
    *) echo "AMML_BIOME_GRAPHICS must be 1 (Fancy) or 2 (Vibrant Visuals), got '${AMML_BIOME_GRAPHICS:-}'"; return 1 ;;
  esac
  # without the copied world the runner would seed this folder from the shared test world, which has no lush cave
  for pristine in "$data_dir"/Minecraft\ Bedrock*/Users/*/games/com.mojang/amml-pristine-worlds/"$world"; do
    [ -f "$pristine/levelname.txt" ] || continue
    if [ "$(tr -d '\r\n' < "$pristine/levelname.txt")" = "amml-test" ]; then
      echo "$pristine is a copy of the shared test world: delete it and $world, then copy the lush cave world there"
      return 1
    fi
  done
  config_dir="$(mod_dir @alaydriem/levels)/config"
  mkdir -p "$config_dir"
  printf 'telemetry = true\n\nbiome {\n  highlight = %s\n  target = "%s"\n  lines = "%s"\n}\n' \
    "$highlight" "$biome_target" "$lines" > "$config_dir/config.hcl"
  echo "wrote the levels run config (highlight $highlight, lines $lines) to $config_dir/config.hcl"
  option_for_run graphics_mode "$AMML_BIOME_GRAPHICS"
  option_for_run gfx_viewdistance "$biome_distance"
  echo "AMML_PERF=${AMML_PERF:-}"
}

ingame_play() {
  local name
  name="$(biome_mode)-$AMML_BIOME_CASE"
  lock_window
  wait_line modmanager "manager enabled" 180 || true
  wait_line levels "levels: manager linked" 120 || true
  wait_line loader 'top screen name .*hud_screen' 120 || return 0
  lock_window
  size_window
  : > "$out_dir/other-games.txt"
  note_other_games start
  if [ -n "$biome_place" ]; then surface_play; return 0; fi
  chat_command "tp @s $biome_view"
  if [ "$AMML_BIOME_CASE" != "off" ]; then
    wait_line loader "biome tint set" 30 || true
    wait_line loader "biome tint rebuild done" 60 || true
    wait_line loader "biome tint first block" 60 || true
  fi
  echo "--- settle ${biome_settle} s"
  if [ "$AMML_BIOME_CASE" = "freecam" ]; then
    wait_line freecam "freecam linked" 120 || true
    sleep "$biome_settle"
    alive || return 0
    freecam_flight "$(biome_mode)"
    return 0
  fi
  sleep "$biome_settle"
  alive || return 0
  note_other_games picture
  shot "$name"
  echo "--- dimension change (nether and back)"
  # y 129 is above the Nether roof: no suffocation, lava or fall damage in creative
  chat_command "execute in nether run tp @s ~ 129 ~"
  sleep 25
  alive || return 0
  shot nether
  cost_at_return=$(count_lines loader '"biome tint cost"')
  chat_command "execute in overworld run tp @s $biome_view"
  sleep "$biome_settle"
  alive || return 0
  shot after-rejoin
  note_other_games end
}

ingame_check() {
  local name picture
  if [ -n "$biome_place" ]; then surface_check; return 0; fi
  name="$(biome_mode)-$AMML_BIOME_CASE"
  check levels "levels: manager linked" "manager link"
  if [ "$AMML_BIOME_CASE" = "off" ]; then
    if [ "$(count_lines loader 'biome tint set')" -eq 0 ]; then
      ok "highlight off: no biome tint set"
    else
      fail "highlight off: no biome tint set" "the loader log has 'biome tint set' lines"
    fi
  else
    check levels "levels: biome highlight" "levels asked for the highlight"
    local lines="$AMML_BIOME_CASE" later
    if [ "$lines" = "freecam" ]; then lines=flat; fi
    check loader "biome tint set .*minecraft:lush_caves.*$lines" "biome tint set: lush_caves, $lines"
    check loader "biome tint rebuild done" "biome tint rebuild done"
    check loader "biome tint first block" "biome tint first block"
    if [ "$(count_lines loader 'biome tint rebuild refused|biome tint lines not available')" -eq 0 ]; then
      ok "no refused rebuild and lines available"
    else
      fail "biome tint warnings" "see the loader log"
    fi
    if [ "$AMML_BIOME_CASE" != "freecam" ]; then
      later=$(run_lines loader | grep '"biome tint cost"' | tail -n +$(( cost_at_return + 1 )) | grep -c '"hits":[1-9]' || true)
      if [ "$later" -gt 0 ]; then
        ok "tinted blocks built after the return ($later cost windows with hits)"
      else
        fail "tinted blocks built after the return" "no later biome tint cost window with hits above 0"
      fi
    fi
  fi
  if [ "${AMML_PERF:-}" = "1" ]; then check loader 'perf .*overlay\.present' "frame perf lines"; fi
  info "dimension lines in the levels log" "$(count_lines levels 'dimension changed, rescanning')"
  run_lines loader | grep -E 'biome tint|overlay\.present|top screen name .*hud_screen|panic' > "$out_dir/biome-lines.txt" || true
  run_lines levels | grep -E 'telemetry fps|dimension changed|levels: biome|panic' >> "$out_dir/biome-lines.txt" || true
  if [ "$AMML_BIOME_CASE" = "freecam" ]; then
    check freecam "freecam linked" "freecam linked"
    check freecam "freecam on free_camera=set" "F3+P: flight on"
    check freecam "flight moved distance=" "W held: flight moved"
    check freecam "freecam off free_camera=released" "F3+P: flight off"
    info "flight" "$(run_lines freecam | grep -o -E 'flight moved distance=[0-9.]+' | tail -n 1)"
    if [ "$(count_lines loader 'biome tint set')" -eq 1 ] && [ "$cleared_before_close" -eq 0 ]; then
      ok "one biome tint set, no clear before the close"
    else
      fail "one biome tint set, no clear before the close" "$(count_lines loader 'biome tint set') set, $cleared_before_close cleared"
    fi
    run_lines freecam >> "$out_dir/biome-lines.txt" || true
    set -- "$(biome_mode)-freecam" "$(biome_mode)-freecam-after"
  else
    set -- "$name" nether after-rejoin
  fi
  info "log lines" "$out_dir/biome-lines.txt"
  for picture in "$@"; do
    if [ -f "$out_dir/$picture.png" ]; then
      info "screenshot" "$out_dir/$picture.png"
    else
      fail "screenshot $picture" "not taken"
    fi
  done
  return 0
}
