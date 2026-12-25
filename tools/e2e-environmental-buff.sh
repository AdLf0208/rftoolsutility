#!/usr/bin/env bash
# Focused, fail-capable slice-70 re-verification leg: the environmental controller's
# featherfalling family at pin 7ec3f5b. Slice 70's brief names fifteen modules as
# "remaining", but all twenty-one carried module items are already in the runtime
# table and the glue (slices 20-40): this leg re-proves the buff family at the
# current pin, in the same default leg, with a screenshot, and adds the plain
# featherfalling halving differential the brief asks for. No product change: the
# delivered 0.2.68 package stays.
#
# Derived from the proven slice-37 leg (e2e-environmental18.sh), whose header follows.
#
# Focused, fail-capable slice-37 leg: the environmental controller's featherfallingplus BuffEModule.
#
# Artefact (f799314): createFeatherfallingPlusModule() =
#   BuffEModule.create(PlayerBuff.BUFF_FEATHERFALLINGPLUS, FEATHERFALLINGPLUS_RFPERTICK.get())
#   (EnvironmentalControllerItem.java:80-85); EnvironmentalConfiguration.java:63-65 sets
#   featherfallingPlusRFPerTick default 0.003 with NO availability flag. It is a player buff,
#   not a potion effect (BuffEModule.java: apply() returns false for non-players; tick()
#   adds the buff to affected players every MAXTICKS=180 ticks, BuffProperties.addBuff
#   keeps it for ticks+5). Its semantics are ForgeEventHandlers.onLivingFall
#   (lines 198-208): two independent `if`s — plain featherfalling halves the multiplier,
#   then BUFF_FEATHERFALLINGPLUS cancels the fall (setCanceled(true)), so cancel dominates
#   when both buffs are carried. The jar lang line agrees: "Damage will be reduced to zero".
#   Gate: the pin honours the cancel write-back (landing.rs returns without damage on
#   cancel; the SDK dispatcher writes event.cancelled back to *cancel).
#
# Arithmetic recomputed from the artefact, not trusted from the brief: radius 20 /
# y 100..104 gives volume (int)(20^2 x pi x 5) = 6283. Each module pays
# (int)(rfPerTick x 6283): regen+ 28, haste 6, speed 6, night vision 6, luck 12,
# water breathing 6, poison 125, featherfallingplus (int)(0.003 x 6283) = 18.
#   The leg installs the slice-27 seven-slot poison set -> 189, x2 => rf=378; then puts
#   featherfallingplus in slot 0 -> 18+28+6+6+6+12+6 = 82, x2 => rf=164, and the player's
#   effects= list names six potions (featherfallingplus adds none); then, with every potion
#   slot cleared so no regeneration confounds the health read, a survival fall inside
#   the area loses ZERO health vs a damaged same-height fall outside it (after the buff's
#   185-tick countdown has expired outside); a co-installed plain+plus pair also loses 0
#   (cancel dominates the halving). Every claim is a parsed field of a nonce-pinned
#   ctl reply or a parsed health value, never an absent error.
export LC_ALL=C
[ -z "${RFU_DEBUG:-}" ] || set -x

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
CTL=${CTL:-}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SCRATCH_ROOT=${E2E_TMP:-/tmp/opencode}
SOCK=${SOCK:-$SCRATCH_ROOT/rftoolsutility-environmental18.sock}
SELFTEST=${SELFTEST:-0}
SELFTEST_AT=${SELFTEST_AT:-environmental18}
CONTROL=${CONTROL:-0}
KEEP=${KEEP:-0}
WORLD=RFToolsUtilityE2E18
X0=200

[ -n "$CTL" ] || { echo "set CTL= to this pin's horizon-ctl (hosted workflow env (gh-slice.sh))" >&2; exit 1; }
[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -n "$GAME" ] || { echo "set GAME= to a game built with this package" >&2; exit 1; }
if [ "$CONTROL" = 1 ]; then
    [ -n "${CONTROL_GAME:-}" ] || { echo "set CONTROL_GAME= to the unmodded Nightly" >&2; exit 1; }
    GAME=$CONTROL_GAME
fi
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

SCRATCH=$(mktemp -d "$SCRATCH_ROOT/rftoolsutility-environmental-buff.XXXXXX")
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
fail() { ctl logs --lines 60 >&2 || true; echo "FAIL: $*" >&2; exit 1; }
# SELFTEST is either 1 (the generic inversion; SELFTEST_AT picks the family) or a
# family name (the hosted workflow passes its selftest_name input as SELFTEST).
selftest_at() { # selftest_at FAMILY
    [ "${SELFTEST:-0}" != 0 ] || return 1
    if [ "${SELFTEST:-0}" = 1 ]; then
        [ "${SELFTEST_AT:-environmental18}" = "$1" ]
    else
        [ "$SELFTEST" = "$1" ]
    fi
}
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
    local args=(--game "$GAME" --world "$world" --seed 20261105 --creative --offscreen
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

echo "artefact f799314: featherfallingplus = BuffEModule.create(BUFF_FEATHERFALLINGPLUS, FEATHERFALLINGPLUS_RFPERTICK.get()) at 0.003, no availability flag; onLivingFall cancels a buffed player's fall"
echo "volume radius 20 / y 100..104 = 6283: featherfallingplus truncation (int)(0.003x6283)=18; ENV_MODULES=7"
echo "installable seven-slot rates: poison baseline 189x2 = 378; featherfallingplus in slot 0 82x2 = 164"

launch
arena

echo "== EN18-0: a controller with no module leaves the player with no effect =="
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

echo "== EN18-1: the poison baseline reads seven ids and rf=378 (the control) =="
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

echo "== EN18-2: featherfallingplus in slot 0 replaces poison, rf=164, and names no potion =="
clear_effect
ctl chat "/rftoolsutility buffer $PX $PY $PZ 0 rftoolsutility:featherfallingplus_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl chat "/rftoolsutility energy $PX $PY $PZ 100000" >/dev/null
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 7 ] || fail "the seven modules were not installed: $REPLY"
[ "$EN_RF" = 164 ] || fail "featherfallingplus replacing poison cost rf=$EN_RF, expected (18+28+6+6+6+12+6)x2=164 (ENV_MODULES=7): $REPLY"
[ "$EN_EFFECTS" = minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0,minecraft:night_vision@0,minecraft:luck@0,minecraft:water_breathing@0 ] \
    || fail "seven slots with featherfallingplus read effects=$EN_EFFECTS, expected the six potion ids (no poison, and featherfallingplus names no potion): $REPLY"
E2=$ENERGY
ctl wait 65 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
D2=$((E2 - ENERGY))
[ "$D2" -gt 0 ] && [ $((D2 % 164)) -eq 0 ] \
    || fail "the featherfallingplus-configuration buffer fell by $D2 FE, not a positive multiple of 164: $REPLY"
echo "  featherfallingplus configuration: the buffer fell $D2 FE = $((D2 / 164)) x 164 FE/tick over 65 ticks (214 less per tick than the poison baseline)"

echo "== EN18-3: featherfallingplus alone cancels the fall damage inside the area vs a damaged fall outside =="
health_now() { ctl state | jq -r '.player.health'; }
heal_full() {
    ctl command "effect give @s minecraft:instant_health 1 10" >/dev/null
    ctl wait 4 >/dev/null
}
fall_from() { # x (feet x), falls from y=121.5 to the y=101 floor: a 20.5-block fall
    ctl command "execute in minecraft:the_end run tp @s $1 121.5 $PZ.5" >/dev/null
    ctl wait 5 >/dev/null
    echo "  fall-start at x=$1: $(ctl state | jq -c '{position: .player.position, health: .player.health, on_ground: .player.on_ground}')" >&2
    # Poll for the landing and return at once: a fixed long wait lets natural
    # regeneration heal between the fall and the health read (the 0.2.36 first
    # run read 4.5 then 5.0 health on consecutive reads), which is why the
    # fall leg also disables natural_health_regeneration below.
    local landed=false
    for _ in $(seq 1 40); do
        ctl wait 2 >/dev/null
        if [ "$(ctl state | jq -r '.player.on_ground')" = true ]; then
            landed=true
            break
        fi
    done
    [ "$landed" = true ] || fail "the fall at x=$1 never landed (on_ground stayed false)"
    echo "  fall-end at x=$1: $(ctl state | jq -c '{position: .player.position, health: .player.health, on_ground: .player.on_ground}')" >&2
}
# Clear every slot and let the controller deactivate, then install featherfallingplus alone:
# its reactivation grants the buff on the first due tick, fresh to its 185-tick countdown.
for slot in 0 1 2 3 4 5 6; do
    ctl chat "/rftoolsutility buffer $PX $PY $PZ $slot minecraft:stick 0" >/dev/null
done
ctl wait 40 >/dev/null
clear_effect
ctl chat "/rftoolsutility buffer $PX $PY $PZ 0 rftoolsutility:featherfallingplus_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl chat "/rftoolsutility energy $PX $PY $PZ 100000" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((PX + 2)).5 $PY $PZ.5" >/dev/null
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 1 ] && [ "$EN_RF" = 36 ] && [ "$EN_EFFECTS" = none ] \
    || fail "featherfallingplus alone read modules=$EN_MODULES rf=$EN_RF effects=$EN_EFFECTS, expected 1/36/none (its (int)(0.003x6283)=18 trunc, doubled): $REPLY"
# The outside-control platform (30 blocks from the controller: beyond radius 20).
ctl command "execute in minecraft:the_end run fill $((PX + 26)) 100 -6 $((PX + 34)) 100 6 minecraft:stone" >/dev/null
ctl wait 6 >/dev/null
ctl command "gamemode survival" >/dev/null
ctl wait 10 >/dev/null
# Natural regeneration would heal between landing and the health read and
# shrink the measured loss; the rule id is measured in the pin's
# gamerules.rs (`natural_health_regeneration`, default true).
echo "  gamerule natural_health_regeneration false -> $(ctl command 'gamerule natural_health_regeneration false')"
ctl wait 4 >/dev/null
clear_effect
heal_full
H0=$(health_now)
echo "  inside fall: health before=$H0"
awk -v h="$H0" 'BEGIN{exit !(h >= 19.9)}' || fail "the player did not start the inside fall at full health (health=$H0)"
fall_from "$((PX + 2)).5"
HIN=$(health_now)
LIN=$(awk -v a="$H0" -v b="$HIN" 'BEGIN{print a-b}')
echo "  inside fall: health $H0 -> $HIN (lost $LIN)"
# Outside control: same height, same floor, after the buff has expired outside the area.
ctl command "execute in minecraft:the_end run tp @s $((PX + 30)).5 $PY $PZ.5" >/dev/null
ctl wait 220 >/dev/null
heal_full
H1=$(health_now)
awk -v h="$H1" 'BEGIN{exit !(h >= 19.9)}' || fail "the player did not start the outside fall at full health (health=$H1)"
fall_from "$((PX + 30)).5"
HOUT=$(health_now)
LOUT=$(awk -v a="$H1" -v b="$HOUT" 'BEGIN{print a-b}')
echo "  outside fall: health $H1 -> $HOUT (lost $LOUT)"
awk -v l="$LIN" 'BEGIN{exit !(l < 0.01)}' || fail "the inside fall lost $LIN health, expected 0: featherfallingplus must cancel, not halve"
awk -v l="$LOUT" 'BEGIN{exit !(l > 0)}' || fail "the outside control fall hurt nobody (lost $LOUT)"
echo "  inside loss $LIN is zero while the outside loss $LOUT is positive, as onLivingFall's setCanceled(true) requires"
# Co-installed pair (cheap dominance case): plain featherfalling halves first, then
# featherfallingplus cancels — the cancel dominates, so the inside fall again loses 0.
# Install both alone (2 modules: (6+18)x2 = rf 48), re-grant fresh, fall inside again.
ctl command "execute in minecraft:the_end run tp @s $((PX + 2)).5 $PY $PZ.5" >/dev/null
ctl wait 6 >/dev/null
ctl chat "/rftoolsutility buffer $PX $PY $PZ 1 rftoolsutility:featherfalling_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl chat "/rftoolsutility energy $PX $PY $PZ 100000" >/dev/null
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 2 ] && [ "$EN_RF" = 48 ] && [ "$EN_EFFECTS" = none ] \
    || fail "plain+plus alone read modules=$EN_MODULES rf=$EN_RF effects=$EN_EFFECTS, expected 2/48/none ((6+18) trunc, doubled): $REPLY"
heal_full
HB=$(health_now)
awk -v h="$HB" 'BEGIN{exit !(h >= 19.9)}' || fail "the player did not start the co-installed fall at full health (health=$HB)"
fall_from "$((PX + 2)).5"
HB2=$(health_now)
LB=$(awk -v a="$HB" -v b="$HB2" 'BEGIN{print a-b}')
echo "  co-installed inside fall: health $HB -> $HB2 (lost $LB)"
awk -v l="$LB" 'BEGIN{exit !(l < 0.01)}' || fail "the co-installed plain+plus fall lost $LB health, expected 0: the plus cancel must dominate the plain halving"
echo "  co-installed plain+plus loss $LB is zero: cancel dominates halving, as the handler's two independent ifs require"
if selftest_at environmental18; then
    fail "SELFTEST environmental18: the inside fall lost $LIN health, zero as the artefact requires, expected the assertion inverted (selftest: must fail)"
fi

echo "== EN18-3b: plain featherfalling alone halves the fall damage inside vs the outside control =="
# The brief's own featherfalling_module assertion, with the artefact's semantics: plain
# featherfalling HALVES the multiplier (ForgeEventHandlers.onLivingFall's first if), it does
# not cancel (the jar lang line: "Damage will be half the normal value"). The outside loss
# $LOUT above is the no-buff reference at the same height; the buff expires outside the area.
for slot in 0 1 2 3 4 5 6; do
    ctl chat "/rftoolsutility buffer $PX $PY $PZ $slot minecraft:stick 0" >/dev/null
done
# 220 ticks: the buff countdowns drain in the controller's own tick, and the
# co-installed pair's fresh plus grant must expire (185 ticks) before the fall,
# or the plus cancel would still mask the plain halving.
ctl wait 220 >/dev/null
clear_effect
ctl chat "/rftoolsutility buffer $PX $PY $PZ 0 rftoolsutility:featherfalling_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl chat "/rftoolsutility energy $PX $PY $PZ 100000" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((PX + 2)).5 $PY $PZ.5" >/dev/null
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 1 ] && [ "$EN_RF" = 12 ] && [ "$EN_EFFECTS" = none ] \
    || fail "featherfalling alone read modules=$EN_MODULES rf=$EN_RF effects=$EN_EFFECTS, expected 1/12/none (its (int)(0.001x6283)=6 trunc, doubled): $REPLY"
heal_full
HP=$(health_now)
awk -v h="$HP" 'BEGIN{exit !(h >= 19.9)}' || fail "the player did not start the plain featherfalling fall at full health (health=$HP)"
fall_from "$((PX + 2)).5"
HP2=$(health_now)
LP=$(awk -v a="$HP" -v b="$HP2" 'BEGIN{print a-b}')
echo "  plain inside fall: health $HP -> $HP2 (lost $LP; the outside control lost $LOUT)"
awk -v a="$LP" -v b="$LOUT" 'BEGIN{exit !(a < b)}' \
    || fail "the plain featherfalling fall lost $LP health, expected less than the outside $LOUT (the halving)"
awk -v a="$LP" -v b="$LOUT" 'BEGIN{exit !(2*a >= b - 1 && 2*a <= b + 1)}' \
    || fail "the plain featherfalling loss $LP is not half the outside $LOUT"
echo "  plain loss $LP is half the outside $LOUT, as onLivingFall's multiplier / 2 requires"
if selftest_at environmental_featherfall; then
    fail "SELFTEST environmental_featherfall: the plain fall lost $LP health, half the outside $LOUT as the artefact requires, expected the assertion inverted (selftest: must fail)"
fi
ctl screenshot "$SHOT_DIR/rftoolsutility-environmental.png" \
    || fail "the screenshot leg captured no frame (offscreen)"
echo "  screenshot: rftoolsutility-environmental.png"

echo "== EN18-4: an unknown module id is refused =="
if refusal=$(ctl give rftoolsutility:not_a_module 1 2>&1); then rc=0; else rc=$?; fi
echo "  give: rc=$rc $refusal"
[ "$rc" -ne 0 ] || [[ "$refusal" == *"Unknown"* ]] \
    || fail "an unknown module id was not refused: $refusal"

echo "PASS: with featherfallingplus in slot 0 (the artefact's ENV_MODULES is 7) the parsed FE/tick changes from 378 to 164 = (18+28+6+6+6+12+6)x2 with featherfallingplus (int)(0.003x6283)=18, the player's effects= list names the six potion ids and none for featherfallingplus, the real buffer drop follows 164 over 65 ticks, and a survival fall inside the area loses zero health vs a damaged outside fall (onLivingFall's setCanceled(true), players only) while featherfallingplus alone reads rf=36 and a co-installed plain+plus pair (rf=48) also loses zero; plain featherfalling alone reads rf=12 and its inside fall loses half the outside control's health (onLivingFall's multiplier / 2); a controller with no module leaves the player at effects=none; SELFTEST_AT=environmental18 and SELFTEST=environmental_featherfall each end EXIT:1."
