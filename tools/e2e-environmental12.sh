#!/usr/bin/env bash
# Focused, fail-capable slice-31 leg: the environmental controller's *eleventh distinct id*.
#
# Artefact (f799314): createSlownessModule() =
#   PotionEffectModule.create("slowness", 3, BUFF_SLOWNESS, SLOWNESS_RFPERTICK.get(),
#                             () -> slownessAvailable.get());
# EnvironmentalConfiguration.java:130-135: SLOWNESS_RFPERTICK = slownessRFPerTick default
# 0.012, slownessAvailable default false ("work on players"). The pin has no mod-config
# surface, so the port bakes the functional state (slowness applies to players), exactly as
# for poison (slice 27) and blindness (slice 29).
# minecraft:slowness is fx(1, "slowness", 9154528, H) at this pin (potions.rs:62): registered,
# distinct, and NON-instant (no instant override), so it persists in effects= at the module's
# 540-tick duration like the earlier ids. EN12-2 proves that empirically.
#
# Arithmetic recomputed from the artefact and the port's own truncation rule, not trusted
# from the brief: radius 20 / y 100..104 gives volume (int)(20^2 x pi x 5) = 6283.
# Each module pays (int)(rfPerTick x 6283):
#   regen 9, regen+ 28, haste 6, speed 6, night vision 6, luck 12, water breathing 6,
#   poison 125, blindness 62, saturation 6, slowness (int)(0.012 x 6283) = 75.
#   The leg installs the slice-27 seven-slot set (poison in slot 0) -> 28+6+6+6+12+6+125
#   = 189, x2 => rf=378; then replaces poison with slowness -> 28+6+6+6+12+6+75
#   = 139, x2 => rf=278; then restores poison -> 378 again. (Slice 30's provisional
#   145/290 double-counted 6; 64+75=139.) Every claim is a parsed
#   field of a nonce-pinned ctl reply, never an absent error.
export LC_ALL=C
[ -z "${RFU_DEBUG:-}" ] || set -x

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/rftoolsutility
CTL=${CTL:-}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SCRATCH_ROOT=${E2E_TMP:-/tmp/opencode}
SOCK=${SOCK:-$SCRATCH_ROOT/rftoolsutility-environmental12.sock}
SELFTEST=${SELFTEST:-0}
SELFTEST_AT=${SELFTEST_AT:-environmental12}
CONTROL=${CONTROL:-0}
KEEP=${KEEP:-0}
WORLD=RFToolsUtilityE2E12
X0=200

[ -n "$CTL" ] || { echo "set CTL= to this pin's horizon-ctl (launcher-game.sh env)" >&2; exit 1; }
[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -n "$GAME" ] || { echo "set GAME= to a game built with this package" >&2; exit 1; }
if [ "$CONTROL" = 1 ]; then
    [ -n "${CONTROL_GAME:-}" ] || { echo "set CONTROL_GAME= to the unmodded Nightly" >&2; exit 1; }
    GAME=$CONTROL_GAME
fi
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

SCRATCH=$(mktemp -d "$SCRATCH_ROOT/rftoolsutility-environmental12.XXXXXX")
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
fail() { ctl logs --lines 60 >&2 || true; echo "FAIL: $*" >&2; exit 1; }
on_error() { echo "FAIL: line $1: '$2' exited $?" >&2; ctl logs --lines 40 >&2 || true; }
trap 'on_error "$LINENO" "$BASH_COMMAND"' ERR

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    if [ "$KEEP" = 1 ]; then
        echo "kept scratch: $SCRATCH" >&2
    else
        rm -rf "$SCRATCH" 2>/dev/null || true
    fi
    echo "EXIT:$status"
}
trap cleanup EXIT

launch() {
    local world=${1:-$WORLD}
    rm -f "$SOCK"
    cd "$SCRATCH"
    local args=(--game "$GAME" --world "$world" --seed 20261105 --creative --headless
                --wait --resources "$RES")
    "$CTL" --socket "$SOCK" launch "${args[@]}" >/dev/null
    ctl wait-ready 120
    ctl wait 40
}

block_name() { ctl block "$1" "$2" "$3" | jq -r '.block // .name // empty'; }

arena() {
    ctl command "execute in minecraft:the_end run tp @s $X0.5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$X0" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the End arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((X0 - 4)) 100 -14 $((X0 + 24)) 100 14 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:the_end run fill $((X0 - 4)) 101 -14 $((X0 + 24)) 108 14 minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 20
    [ "$(block_name "$X0" 100 0)" = "minecraft:stone" ] || fail "the arena floor is not stone"
}

hold() {
    ctl command "item replace entity @s hotbar.0 with $1 ${2:-1}" >/dev/null
    ctl wait 4 >/dev/null
    ctl select 1 >/dev/null
    ctl wait 2 >/dev/null
}

clear_at() {
    ctl command "execute in minecraft:the_end run kill @e[type=!player,x=$1,y=$2,z=$3,distance=..${4:-2}]" \
        >/dev/null 2>&1 || true
    ctl wait 4 >/dev/null
}

try_place() {
    local item=$1 x=$2 y=$3 z=$4 attempt reply=""
    for attempt in 1 2 3; do
        ctl select "$item" >/dev/null 2>&1 || true
        ctl wait 3 >/dev/null
        ctl look-at-block "$x" $((y - 1)) "$z" up >/dev/null 2>&1 || true
        ctl wait 1 >/dev/null
        if reply=$(ctl place "$x" "$y" "$z" --item "$item" 2>&1); then
            return 0
        fi
        echo "  place attempt $attempt refused: $(tr -d '\n' <<<"$reply" | cut -c1-240)" >&2
        clear_at "$x" "$y" "$z" 2
        ctl wait 10 >/dev/null
    done
    fail "ctl place $item at $x,$y,$z was refused three times: $(ctl inventory | jq -c '{hotbar,main}')"
}

place_block() {
    local item=$1 x=$2 y=$3 z=$4 name
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 $y $z.5" >/dev/null
    ctl wait 6 >/dev/null
    hold "$item"
    try_place "$item" "$x" "$y" "$z"
    ctl wait 6 >/dev/null
    name=$(block_name "$x" "$y" "$z")
    [ "$name" = "$item" ] || fail "$item did not place at $x,$y,$z (got '$name')"
}

environmental_read() { # x y z
    NONCE=$((NONCE + 1))
    ctl chat "/rftoolsutility environmental $1 $2 $3 $NONCE" >/dev/null
    ctl wait 1 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$NONCE" || true)
    [ -n "$REPLY" ] || fail "no environmental reply for nonce $NONCE at $1,$2,$3"
    echo "  $REPLY" >&2
    ENERGY=$(echo "$REPLY" | sed -n 's/.*energy=\([0-9-]*\).*/\1/p')
    EN_CAP=$(echo "$REPLY" | sed -n 's/.*energy=[0-9-]*\/\([0-9-]*\).*/\1/p')
    EN_ACTIVE=$(echo "$REPLY" | sed -n 's/.*active=\([a-z]*\).*/\1/p')
    EN_MODE=$(echo "$REPLY" | sed -n 's/.*mode=\([a-z]*\).*/\1/p')
    EN_RADIUS=$(echo "$REPLY" | sed -n 's/.*radius=\([0-9-]*\).*/\1/p')
    EN_RF=$(echo "$REPLY" | sed -n 's/.*rf=\([0-9-]*\).*/\1/p')
    EN_MODULES=$(echo "$REPLY" | sed -n 's/.*modules=\([0-9-]*\).*/\1/p')
    EN_EFFECT=$(echo "$REPLY" | sed -n 's/.*effect=\([^ ]*\).*/\1/p')
    EN_AMP=$(echo "$REPLY" | sed -n 's/.*amplifier=\([^ ]*\).*/\1/p')
    EN_EFFECTS=$(echo "$REPLY" | sed -n 's/.*effects=\([^ ]*\).*/\1/p')
    [ -n "$ENERGY" ] && [ -n "$EN_CAP" ] && [ -n "$EN_ACTIVE" ] && [ -n "$EN_MODE" ] \
        && [ -n "$EN_RADIUS" ] && [ -n "$EN_RF" ] && [ -n "$EN_MODULES" ] \
        && [ -n "$EN_EFFECT" ] && [ -n "$EN_AMP" ] && [ -n "$EN_EFFECTS" ] \
        || fail "the environmental line did not parse: $REPLY"
}

en_set() { # x y z radius miny maxy mode enabled
    ctl chat "/rftoolsutility environmental-set $1 $2 $3 $4 $5 $6 $7 $8" >/dev/null
    ctl wait 2 >/dev/null
}

clear_effect() {
    ctl chat "/effect clear @s" >/dev/null 2>&1 || true
    ctl wait 2 >/dev/null
}

PX=$X0; PY=101; PZ=0
NONCE=0

echo "artefact f799314: slowness = PotionEffectModule.create(\"slowness\", 3, BUFF_SLOWNESS, SLOWNESS_RFPERTICK.get(), () -> slownessAvailable.get()) at 0.012; availability flag baked functional (pin has no mod-config surface)"
echo "volume radius 20 / y 100..104 = 6283: slowness's own truncation (int)(0.012x6283)=75; ENV_MODULES=7"
echo "installable seven-slot rates: poison baseline 189x2 = 378; slowness replacing poison 139x2 = 278"

launch
arena

echo "== EN12-0: a controller with no module leaves the player with no effect =="
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
place_block "rftoolsutility:environmental_controller" "$PX" "$PY" "$PZ"
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl command "execute in minecraft:the_end run tp @s $((PX + 2)).5 $PY $PZ.5" >/dev/null
ctl wait 6 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_CAP" = 500000 ] || fail "the controller's capacity is $EN_CAP, expected 500000: $REPLY"
[ "$EN_MODE" = all ] && [ "$EN_RADIUS" = 20 ] \
    || fail "environmental-set did not save the area/mode: $REPLY"
[ "$ENERGY" = 0 ] && [ "$EN_ACTIVE" = false ] && [ "$EN_MODULES" = 0 ] \
    && [ "$EN_RF" = 0 ] && [ "$EN_EFFECTS" = none ] \
    || fail "a fresh, unpowered controller is not empty and inactive: $REPLY"

echo "== EN12-1: the poison baseline reads seven ids and rf=378 (the control) =="
clear_effect
ctl chat "/rftoolsutility buffer $PX $PY $PZ 0 rftoolsutility:poison_module 1" >/dev/null
ctl chat "/rftoolsutility buffer $PX $PY $PZ 1 rftoolsutility:regenerationplus_module 1" >/dev/null
ctl chat "/rftoolsutility buffer $PX $PY $PZ 2 rftoolsutility:haste_module 1" >/dev/null
ctl chat "/rftoolsutility buffer $PX $PY $PZ 3 rftoolsutility:speed_module 1" >/dev/null
ctl chat "/rftoolsutility buffer $PX $PY $PZ 4 rftoolsutility:nightvision_module 1" >/dev/null
ctl chat "/rftoolsutility buffer $PX $PY $PZ 5 rftoolsutility:luck_module 1" >/dev/null
ctl chat "/rftoolsutility buffer $PX $PY $PZ 6 rftoolsutility:waterbreathing_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl chat "/rftoolsutility energy $PX $PY $PZ 100000" >/dev/null
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 7 ] || fail "the seven baseline modules were not inserted: $REPLY"
[ "$EN_RF" = 378 ] || fail "the baseline seven-slot rate is rf=$EN_RF, expected (28+6+6+6+12+6+125)x2=378: $REPLY"
[ "$EN_EFFECTS" = minecraft:poison@1,minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0,minecraft:night_vision@0,minecraft:luck@0,minecraft:water_breathing@0 ] \
    || fail "the baseline seven ids read effects=$EN_EFFECTS: $REPLY"

echo "== EN12-2: slowness in slot 0 carries minecraft:slowness@3 and the rate 278 =="
clear_effect
ctl chat "/rftoolsutility buffer $PX $PY $PZ 0 rftoolsutility:slowness_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl chat "/rftoolsutility energy $PX $PY $PZ 100000" >/dev/null
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 7 ] || fail "the slowness module was not inserted into slot 0: $REPLY"
[ "$EN_RF" = 278 ] || fail "slowness replacing poison cost rf=$EN_RF, expected (28+6+6+6+12+6+75)x2=278 (ENV_MODULES=7): $REPLY"
[ "$EN_EFFECTS" = minecraft:slowness@3,minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0,minecraft:night_vision@0,minecraft:luck@0,minecraft:water_breathing@0 ] \
    || fail "seven slots read effects=$EN_EFFECTS, expected the eleventh distinct id minecraft:slowness@3 first and no poison: $REPLY"
if [ "$SELFTEST" = 1 ] && [ "$SELFTEST_AT" = environmental12 ]; then
    # Invert the effect assertion: slowness must be the artefact's amplifier 3, not 2.
    case ",$EN_EFFECTS," in
        *,minecraft:slowness@3,*)
            fail "SELFTEST environmental12: the powered slowness module read minecraft:slowness@3, expected the amplifier inverted"
            ;;
    esac
fi
E2=$ENERGY
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
D2=$((E2 - ENERGY))
[ "$D2" -gt 0 ] && [ $((D2 % 278)) -eq 0 ] \
    || fail "the slowness-configuration buffer fell by $D2 FE, not a positive multiple of 278: $REPLY"
echo "  slowness configuration: the buffer fell $D2 FE = $((D2 / 278)) x 278 FE/tick (100 less per tick than the poison baseline)"

echo "== EN12-3: restoring poison removes slowness' own id and restores 378 FE/tick (differential) =="
clear_effect
ctl chat "/rftoolsutility buffer $PX $PY $PZ 0 rftoolsutility:poison_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl chat "/rftoolsutility energy $PX $PY $PZ 100000" >/dev/null
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 7 ] && [ "$EN_RF" = 378 ] \
    || fail "restoring poison did not restore the 378 FE/tick readout: $REPLY"
[ "$EN_EFFECTS" = minecraft:poison@1,minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0,minecraft:night_vision@0,minecraft:luck@0,minecraft:water_breathing@0 ] \
    || fail "after removing slowness the full effect list read $EN_EFFECTS, expected poison@1 and six others with no slowness: $REPLY"

echo "== EN12-4: an unknown module id is refused =="
if refusal=$(ctl give rftoolsutility:not_a_module 1 2>&1); then rc=0; else rc=$?; fi
echo "  give: rc=$rc $refusal"
[ "$rc" -ne 0 ] || [[ "$refusal" == *"Unknown"* ]] \
    || fail "an unknown module id was not refused: $refusal"

echo "PASS: with slowness replacing poison in slot 0 (the artefact's ENV_MODULES is 7) the player's own game effect store reads effects=minecraft:slowness@3,minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0,minecraft:night_vision@0,minecraft:luck@0,minecraft:water_breathing@0 (seven distinct ids, slowness the eleventh artefact id at amplifier 3), the parsed FE/tick changes from 378 to 278 = (28+6+6+6+12+6+(int)(0.012x6283)=75)x2, and the real buffer drop follows it; restoring poison removes slowness' id and restores 378; a controller with no module leaves the player at effects=none; SELFTEST_AT=environmental12 ends EXIT:1."
