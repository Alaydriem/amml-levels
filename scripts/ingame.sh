# The body of the ingame mise task: packages levels and modmanager, then runs them in game through amml's mod-neutral
# runner (`mise run ingame-run`, see docs/ingame.md in amml). The steps of the run are in scripts/ingame-steps.sh.
# With the argument `biome` it is the body of the ingame-biome task: one picture case of the biome highlight, with the
# steps in scripts/ingame-biome-steps.sh. AMML_BIOME_RUN (default 1) keeps the output of repeated runs apart. The case
# freecam also installs the packaged freecam mod of AMML_FREECAM_DIST (<dist>/@alaydriem/freecam).
set -e
mode="${1:-}"
case "$mode" in
  "") ;;
  biome)
    case "${AMML_BIOME_CASE:-}" in
      off | flat | grid) ;;
      freecam)
        [ -f "${AMML_FREECAM_DIST:-}/amml.hcl" ] || { echo "set AMML_FREECAM_DIST to the packaged freecam mod folder"; exit 1; } ;;
      *) echo "set AMML_BIOME_CASE to off, flat, grid or freecam"; exit 1 ;;
    esac
    case "${AMML_BIOME_GRAPHICS:-}" in
      1) graphics=fancy ;;
      2) graphics=vibrant ;;
      *) echo "set AMML_BIOME_GRAPHICS to 1 (Fancy) or 2 (Vibrant Visuals)"; exit 1 ;;
    esac
    export AMML_PERF="${AMML_PERF:-1}" ;;
  *) echo "unknown argument '$mode'"; exit 1 ;;
esac
amml="${usage_amml:-${AMML_DIR:-../amml}}"
[ -f "$amml/scripts/ingame-run.sh" ] || { echo "no amml checkout at '$amml' (--amml, else AMML_DIR, else ../amml)"; exit 1; }
amml="$(cd "$amml" && pwd -P)"
modmanager="${usage_modmanager:-${AMML_MODMANAGER_DIR:-../modmanager}}"
[ -f "$modmanager/mise.toml" ] || { echo "no modmanager checkout at '$modmanager' (--modmanager, else AMML_MODMANAGER_DIR, else ../modmanager)"; exit 1; }
modmanager="$(cd "$modmanager" && pwd -P)"

mise run package
mise --cd "$modmanager" run package
args=(--instance "${usage_instance:?--instance is required}"
  --mod "$PWD/dist/@alaydriem/levels" --mod "$modmanager/dist/@amml/modmanager")
if [ "$mode" = "biome" ]; then
  args+=(--world-copy biome --name levels-biome --steps "$PWD/scripts/ingame-biome-steps.sh"
    --out "$PWD/target/ingame/biome/$graphics-${AMML_BIOME_PLACE:+$AMML_BIOME_PLACE-}$AMML_BIOME_CASE-${AMML_BIOME_RUN:-1}")
  if [ "$AMML_BIOME_CASE" = "freecam" ]; then args+=(--mod "$AMML_FREECAM_DIST"); fi
else
  args+=(--world-copy levels --steps "$PWD/scripts/ingame-steps.sh")
fi
mise --cd "$amml" run ingame-run -- "${args[@]}"
