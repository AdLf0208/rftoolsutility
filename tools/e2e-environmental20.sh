#!/usr/bin/env bash
# Focused, fail-capable slice-39 leg: the environmental controller's noteleport BuffEModule.
#
# Artefact (f799314): createNoteleportModule() =
#   BuffEModule-style NoTeleportEModule (EnvironmentalControllerItem.java:123-126);
#   EnvironmentalConfiguration.java:108-110 sets noTeleportRFPerTick default 0.002 with
#   NO availability flag. NoTeleportEModule.tick marks the controller's area with
#   NoTeleportAreaManager.markArea on EVERY active tick (NoTeleportEModule.java:23-30);
#   ForgeEventHandlers.checkTeleport (ForgeEventHandlers.java:220-234) cancels an
#   EntityTeleportEvent.EnderPearl or .EnderEntity when the entity's source OR target
#   block position lies in a marked area whose controller affects the entity
#   (NoTeleportAreaManager.java:27-79,121-134: same dimension, truncated block y in
#   miny..=maxy, horizontal sqdist strictly < radius^2; areas untouched for 10 s are
#   revalidated against the live controller). The port marks an in-memory area cache
#   from the controller tick (grace countdown in the BE tick) and cancels in the pin's
#   ender_pearl_teleport / ender_entity_teleport hooks. Gate measured in this leg: a
#   survival ender pearl thrown from INSIDE the area leaves the player at the throw
#   position with undiminished health (parsed ctl state), while the same throw from
#   OUTSIDE the area teleports the player to the pearl (parsed position change and
#   the pearl's 5 damage). If the inside throw moved the player, the cancel
#   write-back is not honoured and the slice stops blocked(noteleport-veto-not-honoured).
#
# Arithmetic recomputed from the artefact, not trusted from the brief: radius 20 /
# y 100..104 gives volume (int)(20^2 x pi x 5) = 6283. Each module pays
# (int)(rfPerTick x 6283): regen+ 28, haste 6, speed 6, night vision 6, luck 12,
# water breathing 6, poison 125, noteleport (int)(0.002 x 6283) = 12.
#   The leg installs the slice-27 seven-slot poison set -> 189, x2 => rf=378; then puts
#   noteleport in slot 0 -> 12+28+6+6+6+12+6 = 76, x2 => rf=152 (slice 38's provisional
#   164 mis-added this row), and the player's effects= list names six potions
#   (noteleport adds none); then noteleport alone (rf=24) is installed with a SURVIVAL
#   player throwing pearls inside vs outside. Every claim is a parsed field of a
#   nonce-pinned ctl reply or a parsed state value, never an absent error. Headless
#   parsed readout only: no rendered output is claimed for this leg.
export LC_ALL=C
[ -z "${RFU_DEBUG:-}" ] || set -x

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/rftoolsutility
CTL=${CTL:-}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SCRATCH_ROOT=${E2E_TMP:-/tmp/opencode}
SOCK=${SOCK:-$SCRATCH_ROOT/rftoolsutility-environmental20.sock}
SELFTEST=${SELFTEST:-0}
SELFTEST_AT=${SELFTEST_AT:-environmental20}
CONTROL=${CONTROL:-0}
KEEP=${KEEP:-0}
WORLD=RFToolsUtilityE2E20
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

SCRATCH=$(mktemp -d "$SCRATCH_ROOT/rftoolsutility-environmental20.XXXXXX")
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

echo "artefact f799314: noteleport = NoTeleportEModule at 0.002, no availability flag; NoTeleportEModule.tick marks the area every active tick and checkTeleport cancels when source or target is in a marked area for an affected entity"
echo "volume radius 20 / y 100..104 = 6283: noteleport truncation (int)(0.002x6283)=12; ENV_MODULES=7"
echo "installable seven-slot rates: poison baseline 189x2 = 378; noteleport in slot 0 76x2 = 152; noteleport alone 12x2 = 24"

launch
arena

echo "== EN20-0: a controller with no module leaves the player with no effect (creative may_fly baseline) =="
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
# creative player may fly by game mode. (Slice 38's gate, kept as the parser check;
# slice 39's gate is the pearl veto at EN20-3.)
[ "$EN_MAYFLY" = true ] \
    || fail "the creative baseline read may_fly=$EN_MAYFLY, expected true by game mode: $REPLY"

echo "== EN20-1: the poison baseline reads seven ids and rf=378 (the control) =="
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

echo "== EN20-2: noteleport in slot 0 replaces poison, rf=152, and names no potion =="
clear_effect
ctl chat "/rftoolsutility buffer $PX $PY $PZ 0 rftoolsutility:noteleport_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl chat "/rftoolsutility energy $PX $PY $PZ 100000" >/dev/null
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 7 ] || fail "the seven modules were not installed: $REPLY"
[ "$EN_RF" = 152 ] || fail "noteleport replacing poison cost rf=$EN_RF, expected (12+28+6+6+6+12+6)x2=152 (ENV_MODULES=7): $REPLY"
[ "$EN_EFFECTS" = minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0,minecraft:night_vision@0,minecraft:luck@0,minecraft:water_breathing@0 ] \
    || fail "seven slots with noteleport read effects=$EN_EFFECTS, expected the six potion ids (no poison, and noteleport names no potion): $REPLY"
E2=$ENERGY
ctl wait 65 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
D2=$((E2 - ENERGY))
[ "$D2" -gt 0 ] && [ $((D2 % 152)) -eq 0 ] \
    || fail "the noteleport-configuration buffer fell by $D2 FE, not a positive multiple of 152: $REPLY"
echo "  noteleport configuration: the buffer fell $D2 FE = $((D2 / 152)) x 152 FE/tick over 65 ticks (226 less per tick than the poison baseline)"

echo "== EN20-3: noteleport alone vetoes an inside pearl throw, and permits an outside one =="
# Clear every slot, then install noteleport alone. The area is marked by the
# controller tick on every active tick (upstream markArea per tick), so a few ticks
# of powered running is enough for the veto to be live; no player buff is involved.
for slot in 0 1 2 3 4 5 6; do
    ctl chat "/rftoolsutility buffer $PX $PY $PZ $slot minecraft:stick 0" >/dev/null
done
ctl wait 10 >/dev/null
clear_effect
# The outside-control platform (30 blocks from the controller: beyond radius 20),
# extended so an outside pearl lands on stone.
ctl command "execute in minecraft:the_end run fill $((PX + 26)) 100 -6 $((PX + 44)) 100 6 minecraft:stone" >/dev/null
ctl wait 6 >/dev/null
ctl command "gamemode survival" >/dev/null
ctl wait 10 >/dev/null
echo "  gamerule natural_health_regeneration false -> $(ctl command 'gamerule natural_health_regeneration false')"
ctl wait 4 >/dev/null
clear_effect
ctl command "effect give @s minecraft:instant_health 1 10" >/dev/null
ctl wait 10 >/dev/null
# Install noteleport alone, survival player inside the area:
ctl command "execute in minecraft:the_end run tp @s $((PX + 2)).5 $PY $PZ.5" >/dev/null
ctl wait 6 >/dev/null
ctl chat "/rftoolsutility buffer $PX $PY $PZ 0 rftoolsutility:noteleport_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl chat "/rftoolsutility energy $PX $PY $PZ 100000" >/dev/null
ctl wait 20 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 1 ] && [ "$EN_RF" = 24 ] && [ "$EN_EFFECTS" = none ] \
    || fail "noteleport alone read modules=$EN_MODULES rf=$EN_RF effects=$EN_EFFECTS, expected 1/24/none (its (int)(0.002x6283)=12 trunc, doubled): $REPLY"
hold "minecraft:ender_pearl" 4
ctl wait 6 >/dev/null
[ "$(ctl state | jq -r '.player.on_ground')" = true ] \
    || fail "the inside player is not grounded before the pearl throw: $(ctl state | jq -c '.player')"
POS0=$(ctl state | jq -c '.player.position')
H0=$(ctl state | jq -r '.player.health')
echo "  inside throw start: position=$POS0 health=$H0 state=$(ctl state | jq -c '{position: .player.position, health: .player.health, on_ground: .player.on_ground}')"
ctl look-at $((PX + 16)) 100 0 >/dev/null 2>&1 || true
ctl wait 3 >/dev/null
ctl use-item >/dev/null 2>&1 || true
ctl wait 40 >/dev/null
POS1=$(ctl state | jq -c '.player.position')
H1=$(ctl state | jq -r '.player.health')
echo "  inside throw end:   position=$POS1 health=$H1 state=$(ctl state | jq -c '{position: .player.position, health: .player.health, on_ground: .player.on_ground}')"
INSIDE_STAYED=$(python3 -c "
import json,sys
a=json.loads('$POS0'); b=json.loads('$POS1')
print('yes' if max(abs(b[i]-a[i]) for i in range(3)) < 1.0 else 'no')")
[ "$INSIDE_STAYED" = yes ] && [ "$H1" = "$H0" ] \
    || fail "the inside pearl throw moved or hurt the player (from $POS0 health $H0 to $POS1 health $H1): the ender_pearl_teleport cancel is not honoured, blocked(noteleport-veto-not-honoured) applies"
echo "  inside: the player stayed at the throw position $POS1 with health $H1 unchanged (the pearl was spent by the cancel)"
if [ "$SELFTEST" = 1 ] && [ "$SELFTEST_AT" = environmental20 ]; then
    fail "SELFTEST environmental20: the inside pearl throw left the player at $POS1 health $H1, unmoved and undamaged as the artefact requires, expected the assertion inverted"
fi
# Outside control: the same player, beyond radius 20 (source and target both
# outside the marked area), throws the same pearl: it must teleport the player
# to the pearl's landing and deal the pearl's 5 damage.
ctl command "execute in minecraft:the_end run tp @s $((PX + 30)).5 $PY $PZ.5" >/dev/null
ctl wait 10 >/dev/null
[ "$(ctl state | jq -r '.player.on_ground')" = true ] \
    || fail "the outside player is not grounded before the pearl throw: $(ctl state | jq -c '.player')"
POS2=$(ctl state | jq -c '.player.position')
H2=$(ctl state | jq -r '.player.health')
echo "  outside throw start: position=$POS2 health=$H2"
ctl look-at $((PX + 42)) 100 0 >/dev/null 2>&1 || true
ctl wait 3 >/dev/null
ctl use-item >/dev/null 2>&1 || true
ctl wait 40 >/dev/null
POS3=$(ctl state | jq -c '.player.position')
H3=$(ctl state | jq -r '.player.health')
echo "  outside throw end:   position=$POS3 health=$H3 state=$(ctl state | jq -c '{position: .player.position, health: .player.health, on_ground: .player.on_ground}')"
OUTSIDE_MOVED=$(python3 -c "
import json
a=json.loads('$POS2'); b=json.loads('$POS3')
d2=(b[0]-a[0])**2+(b[2]-a[2])**2
print('yes' if d2 > 9.0 else 'no')")
[ "$OUTSIDE_MOVED" = yes ] \
    || fail "the outside pearl throw did not teleport the player (from $POS2 to $POS3): the differential is vacuous"
OUT_HEALTH_OK=$(python3 -c "print('yes' if float('$H3') < float('$H2') else 'no')")
[ "$OUT_HEALTH_OK" = yes ] \
    || fail "the outside pearl teleport dealt no damage (health $H2 -> $H3), expected the pearl's 5"
echo "  outside: the player teleported from $POS2 to $POS3 and health fell $H2 -> $H3 (the pearl's damage), so the inside veto is the area rule, not a dead pearl path"

echo "== EN20-4: an unknown module id is refused =="
if refusal=$(ctl give rftoolsutility:not_a_module 1 2>&1); then rc=0; else rc=$?; fi
echo "  give: rc=$rc $refusal"
[ "$rc" -ne 0 ] || [[ "$refusal" == *"Unknown"* ]] \
    || fail "an unknown module id was not refused: $refusal"

echo "PASS: with noteleport in slot 0 (the artefact's ENV_MODULES is 7) the parsed FE/tick changes from 378 to 152 = (12+28+6+6+6+12+6)x2 with noteleport (int)(0.002x6283)=12, the player's effects= list names the six potion ids and none for noteleport, the real buffer drop follows 152 over 65 ticks, and noteleport alone (rf=24) vetoes a survival ender pearl thrown from inside the marked area (parsed ctl state position unchanged and health undiminished, the pin's ender_pearl_teleport cancel spent the pearl) while the same throw outside the area teleports the player with the pearl's damage (parsed position change and health fall); a controller with no module leaves the player at effects=none; SELFTEST_AT=environmental20 ends EXIT:1."
