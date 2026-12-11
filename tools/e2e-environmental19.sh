#!/usr/bin/env bash
# Focused, fail-capable slice-38 leg: the environmental controller's flight BuffEModule.
#
# Artefact (f799314): createFlightModule() =
#   BuffEModule.create(PlayerBuff.BUFF_FLIGHT, FLIGHT_RFPERTICK.get())
#   (EnvironmentalControllerItem.java:87-92); EnvironmentalConfiguration.java:66-68 sets
#   flightRFPerTick default 0.004 with NO availability flag. It is a player buff,
#   not a potion effect (BuffEModule.java: apply() returns false for non-players; tick()
#   adds the buff to affected players every MAXTICKS=180 ticks, BuffProperties.addBuff
#   keeps it for ticks+5). Its sprout is BuffProperties.performBuffs (lines 103-118):
#   while BUFF_FLIGHT is carried it sets abilities.mayfly = true (saving the old value
#   on the first grant) and calls onUpdateAbilities; on expiry it restores the saved
#   value (true for a creative player) and clears flying when mayfly drops.
#   Gate measured in this leg: the pinned `PlayerRef::set_abilities` write must read
#   back through the stamped `PlayerRef::may_fly` handle (the readout's may_fly=
#   field) as true for a buffed SURVIVAL player inside the area, and false again
#   after the buff expires outside it. If that read-back were false inside, this
#   leg fails and the slice stops blocked(flight-abilities-not-honoured).
#
# Arithmetic recomputed from the artefact, not trusted from the brief: radius 20 /
# y 100..104 gives volume (int)(20^2 x pi x 5) = 6283. Each module pays
# (int)(rfPerTick x 6283): regen+ 28, haste 6, speed 6, night vision 6, luck 12,
# water breathing 6, poison 125, flight (int)(0.004 x 6283) = 25.
#   The leg installs the slice-27 seven-slot poison set -> 189, x2 => rf=378; then puts
#   flight in slot 0 -> 25+28+6+6+6+12+6 = 89, x2 => rf=178, and the player's
#   effects= list names six potions (flight adds none); then, with every slot cleared
#   and the creative-phase buff expired, flight alone is installed on a SURVIVAL
#   player inside the area, whose parsed may_fly= reads true, and after the buff
#   expires outside the area the same parsed readout reads false with the player
#   grounded. A double-tap jump under flight input is attempted and its parsed
#   position reported; if the headless key path produces no parsed rise that is
#   stated as an input limitation, never claimed as a rise. Every claim is a parsed
#   field of a nonce-pinned ctl reply or a parsed state value, never an absent error.
export LC_ALL=C
[ -z "${RFU_DEBUG:-}" ] || set -x

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/rftoolsutility
CTL=${CTL:-}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SCRATCH_ROOT=${E2E_TMP:-/tmp/opencode}
SOCK=${SOCK:-$SCRATCH_ROOT/rftoolsutility-environmental19.sock}
SELFTEST=${SELFTEST:-0}
SELFTEST_AT=${SELFTEST_AT:-environmental19}
CONTROL=${CONTROL:-0}
KEEP=${KEEP:-0}
WORLD=RFToolsUtilityE2E19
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

SCRATCH=$(mktemp -d "$SCRATCH_ROOT/rftoolsutility-environmental19.XXXXXX")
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
    EN_MAYFLY=$(echo "$REPLY" | sed -n 's/.*may_fly=\([a-z]*\).*/\1/p')
    [ -n "$ENERGY" ] && [ -n "$EN_CAP" ] && [ -n "$EN_ACTIVE" ] && [ -n "$EN_MODE" ] \
        && [ -n "$EN_RADIUS" ] && [ -n "$EN_RF" ] && [ -n "$EN_MODULES" ] \
        && [ -n "$EN_EFFECT" ] && [ -n "$EN_AMP" ] && [ -n "$EN_EFFECTS" ] \
        && [ -n "$EN_MAYFLY" ] \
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

echo "artefact f799314: flight = BuffEModule.create(BUFF_FLIGHT, FLIGHT_RFPERTICK.get()) at 0.004, no availability flag; BuffProperties.performBuffs sets abilities.mayfly=true while carried"
echo "volume radius 20 / y 100..104 = 6283: flight truncation (int)(0.004x6283)=25; ENV_MODULES=7"
echo "installable seven-slot rates: poison baseline 189x2 = 378; flight in slot 0 89x2 = 178; flight alone 25x2 = 50"

launch
arena

echo "== EN19-0: a controller with no module leaves the player with no effect (creative may_fly baseline) =="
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
# Creative baseline: the readout's may_fly= is the stamped handle's own value; a
# creative player may fly by game mode. The gate is the SURVIVAL read at EN19-3.
[ "$EN_MAYFLY" = true ] \
    || fail "the creative baseline read may_fly=$EN_MAYFLY, expected true by game mode: $REPLY"

echo "== EN19-1: the poison baseline reads seven ids and rf=378 (the control) =="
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

echo "== EN19-2: flight in slot 0 replaces poison, rf=178, and names no potion =="
clear_effect
ctl chat "/rftoolsutility buffer $PX $PY $PZ 0 rftoolsutility:flight_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl chat "/rftoolsutility energy $PX $PY $PZ 100000" >/dev/null
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 7 ] || fail "the seven modules were not installed: $REPLY"
[ "$EN_RF" = 178 ] || fail "flight replacing poison cost rf=$EN_RF, expected (25+28+6+6+6+12+6)x2=178 (ENV_MODULES=7): $REPLY"
[ "$EN_EFFECTS" = minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0,minecraft:night_vision@0,minecraft:luck@0,minecraft:water_breathing@0 ] \
    || fail "seven slots with flight read effects=$EN_EFFECTS, expected the six potion ids (no poison, and flight names no potion): $REPLY"
E2=$ENERGY
ctl wait 65 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
D2=$((E2 - ENERGY))
[ "$D2" -gt 0 ] && [ $((D2 % 178)) -eq 0 ] \
    || fail "the flight-configuration buffer fell by $D2 FE, not a positive multiple of 178: $REPLY"
echo "  flight configuration: the buffer fell $D2 FE = $((D2 / 178)) x 178 FE/tick over 65 ticks (200 less per tick than the poison baseline)"

echo "== EN19-3: flight alone sets a survival player's may_fly=true inside, and restores false after expiry outside =="
# Clear every slot and let the creative-phase flight buff expire (its 185-tick
# countdown, decremented by the controller tick), so the survival grant below is
# the first grant and saves oldAllow=false, as upstream's performBuffs does.
for slot in 0 1 2 3 4 5 6; do
    ctl chat "/rftoolsutility buffer $PX $PY $PZ $slot minecraft:stick 0" >/dev/null
done
ctl wait 220 >/dev/null
clear_effect
# The outside-control platform (30 blocks from the controller: beyond radius 20).
ctl command "execute in minecraft:the_end run fill $((PX + 26)) 100 -6 $((PX + 34)) 100 6 minecraft:stone" >/dev/null
ctl wait 6 >/dev/null
ctl command "gamemode survival" >/dev/null
ctl wait 10 >/dev/null
echo "  gamerule natural_health_regeneration false -> $(ctl command 'gamerule natural_health_regeneration false')"
ctl wait 4 >/dev/null
clear_effect
# Install flight alone on the survival player, inside the area:
ctl command "execute in minecraft:the_end run tp @s $((PX + 2)).5 $PY $PZ.5" >/dev/null
ctl wait 6 >/dev/null
ctl chat "/rftoolsutility buffer $PX $PY $PZ 0 rftoolsutility:flight_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl chat "/rftoolsutility energy $PX $PY $PZ 100000" >/dev/null
ctl wait 20 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 1 ] && [ "$EN_RF" = 50 ] && [ "$EN_EFFECTS" = none ] \
    || fail "flight alone read modules=$EN_MODULES rf=$EN_RF effects=$EN_EFFECTS, expected 1/50/none (its (int)(0.004x6283)=25 trunc, doubled): $REPLY"
# Gate: poll the nonce-pinned readout until the survival player's may_fly= parses
# true. The controller grants on its due tick (180-tick cadence; the first powered
# tick after activation is due at once), so this is bounded well under one cadence.
INSIDE_MAYFLY=false
for _ in $(seq 1 40); do
    environmental_read "$PX" "$PY" "$PZ"
    if [ "$EN_MAYFLY" = true ]; then
        INSIDE_MAYFLY=true
        break
    fi
    ctl wait 10 >/dev/null
done
[ "$INSIDE_MAYFLY" = true ] \
    || fail "the inside survival player never read may_fly=true (last may_fly=$EN_MAYFLY): the set_abilities write-back is not honoured, blocked(flight-abilities-not-honoured) applies: $REPLY"
echo "  inside survival player: parsed may_fly=$EN_MAYFLY (nonce-pinned readout)"
if [ "$SELFTEST" = 1 ] && [ "$SELFTEST_AT" = environmental19 ]; then
    fail "SELFTEST environmental19: the inside survival player read may_fly=true, true as the artefact requires, expected the assertion inverted"
fi
# Flight input attempt: a double-tap jump (vanilla's flight toggle) then hold jump
# to ascend. The parsed position is reported either way; a rise is claimed only
# when the parsed y actually rose, otherwise the headless key-path limitation is
# stated and the may_fly flip above remains the proved gate.
Y0=$(ctl state | jq -r '.player.position[1]')
echo "  flight input attempt: y before=$Y0 at $(ctl state | jq -c '{position: .player.position, on_ground: .player.on_ground}')"
ctl key space tap >/dev/null 2>&1 || true
ctl wait 3 >/dev/null
ctl key space tap >/dev/null 2>&1 || true
ctl wait 2 >/dev/null
ctl key space down >/dev/null 2>&1 || true
ctl wait 30 >/dev/null
Y1=$(ctl state | jq -r '.player.position[1]')
echo "  flight input attempt: y after=$Y1 at $(ctl state | jq -c '{position: .player.position, on_ground: .player.on_ground}')"
ctl key space up >/dev/null 2>&1 || true
ctl release >/dev/null 2>&1 || true
ctl wait 10 >/dev/null
RISE=$(awk -v a="$Y0" -v b="$Y1" 'BEGIN{print (b-a > 0.5) ? "rose" : "none"}')
if [ "$RISE" = rose ]; then
    RISE_VERDICT="rose from y=$Y0 to y=$Y1 under the double-tap jump flight input"
else
    RISE_VERDICT="produced no parsed rise through the headless key path (input limitation stated; the parsed may_fly flip is the proved gate, y stayed $Y0 -> $Y1)"
fi
echo "  flight input verdict: $RISE_VERDICT"
# Outside control: same player, beyond radius 20, after the buff's countdown has
# expired; the expiry restore in the controller tick clears may_fly to the saved
# survival value (false) and stops flight.
ctl command "execute in minecraft:the_end run tp @s $((PX + 30)).5 $PY $PZ.5" >/dev/null
ctl wait 220 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MAYFLY" = false ] \
    || fail "the outside survival player read may_fly=$EN_MAYFLY after the buff expired, expected false (the saved oldAllow): $REPLY"
OUT_STATE=$(ctl state | jq -c '{position: .player.position, on_ground: .player.on_ground}')
echo "  outside survival player: parsed may_fly=$EN_MAYFLY, state=$OUT_STATE"
[ "$(ctl state | jq -r '.player.on_ground')" = true ] \
    || fail "the outside player is not grounded after the flight buff expired: $OUT_STATE"
echo "  outside loss of flight: may_fly=false parsed and the player stays grounded, as performBuffs' expiry restore requires"

echo "== EN19-4: an unknown module id is refused =="
if refusal=$(ctl give rftoolsutility:not_a_module 1 2>&1); then rc=0; else rc=$?; fi
echo "  give: rc=$rc $refusal"
[ "$rc" -ne 0 ] || [[ "$refusal" == *"Unknown"* ]] \
    || fail "an unknown module id was not refused: $refusal"

echo "PASS: with flight in slot 0 (the artefact's ENV_MODULES is 7) the parsed FE/tick changes from 378 to 178 = (25+28+6+6+6+12+6)x2 with flight (int)(0.004x6283)=25, the player's effects= list names the six potion ids and none for flight, the real buffer drop follows 178 over 65 ticks, and flight alone (rf=50) sets a survival player inside the area to a parsed may_fly=true (the set_abilities write-back reaching the stamped may_fly read) while the same player outside, after the buff expires, reads may_fly=false and stays grounded (performBuffs' grant/expiry, players only), with the flight-input verdict '$RISE_VERDICT'; a controller with no module leaves the player at effects=none; SELFTEST_AT=environmental19 ends EXIT:1."
