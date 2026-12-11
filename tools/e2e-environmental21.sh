#!/usr/bin/env bash
# Focused, fail-capable slice-40 leg: the environmental controller's peaceful BuffEModule
# (the last BuffEModule).
#
# Artefact (f799314): createPeacefulModule() = PeacefulEModule
#   (EnvironmentalControllerItem.java:128-130) passing PEACEFUL_RFPERTICK, whose
#   declared default is 0.001 (EnvironmentalConfiguration.java:81-83). DEFECT FIXED,
#   not adopted: PeacefulEModule.getRfPerTick() returns REGENERATION_RFPERTICK
#   (0.0015, PeacefulEModule.java:19; EnvironmentalConfiguration.java:84-86), so the
#   artefact charges the regeneration rate; the port charges the declared 0.001.
#   PeacefulEModule.tick marks the controller's area with PeacefulAreaManager.markArea
#   on EVERY active tick (PeacefulEModule.java:23-30, when active); the spawn canceler
#   (ModSetup.java:21 -> ForgeEventHandlers.onEntitySpawnEvent,
#   ForgeEventHandlers.java:237-248) refuses an Enemy whose truncated block position
#   lies in a marked area (PeacefulAreaManager.java:119-132: same dimension, y in
#   miny..=maxy, horizontal sqdist strictly < radius^2; 10 s staleness revalidated).
#   Unlike the noteleport veto there is NO affected-entity test. The port marks an
#   in-memory area cache from the controller tick (grace countdown in the BE tick,
#   the slice-39 discipline) and answers Fail in the pin's mob_spawn_placement_check
#   hook, whose write-back the pin honours (natural_spawning.rs maps Fail to false
#   and every checkSpawnRules caller drops the spawn). Gate measured in this leg:
#   a vanilla zombie spawner INSIDE the marked area spawns no zombie (parsed
#   type-filtered ctl entities count 0) while the same spawner OUTSIDE spawns
#   (parsed count > 0); a cow spawner inside still spawns (non-enemy untouched).
#   If the inside spawner produced a zombie, the Fail write-back is not honoured
#   and the slice stops blocked(peaceful-spawncheck-not-honoured).
#
# Arithmetic recomputed from the artefact, not trusted from the brief: radius 20 /
# y 100..104 gives volume (int)(20^2 x pi x 5) = 6283. Each module pays
# (int)(rfPerTick x 6283): regen+ 28, haste 6, speed 6, night vision 6, luck 12,
# water breathing 6, poison 125, peaceful (int)(0.001 x 6283) = 6 (the defective
#   regeneration rate would truncate to 9 and read rf=146 in slot 0, 18 alone).
#   The leg installs the slice-27 seven-slot poison set -> 189, x2 => rf=378; then puts
#   peaceful in slot 0 -> 6+28+6+6+6+12+6 = 70, x2 => rf=140, and the player's
#   effects= list names six potions (peaceful adds none); then peaceful alone (rf=12)
#   is installed while zombie/cow spawners are driven inside vs outside the area.
#   Every claim is a parsed field of a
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
SOCK=${SOCK:-$SCRATCH_ROOT/rftoolsutility-environmental21.sock}
SELFTEST=${SELFTEST:-0}
SELFTEST_AT=${SELFTEST_AT:-environmental21}
CONTROL=${CONTROL:-0}
KEEP=${KEEP:-0}
WORLD=RFToolsUtilityE2E21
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

SCRATCH=$(mktemp -d "$SCRATCH_ROOT/rftoolsutility-environmental21.XXXXXX")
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

echo "artefact f799314: peaceful = PeacefulEModule at the declared 0.001 (DEFECT: getRfPerTick returns the regeneration 0.0015); PeacefulEModule.tick marks the area every active tick and onEntitySpawnEvent refuses an Enemy in a marked area, with no affected-entity test"
echo "volume radius 20 / y 100..104 = 6283: peaceful truncation (int)(0.001x6283)=6 (the defective rate would give 9); ENV_MODULES=7"
echo "installable seven-slot rates: poison baseline 189x2 = 378; peaceful in slot 0 70x2 = 140; peaceful alone 6x2 = 12"

launch
arena

echo "== EN21-0: a controller with no module leaves the player with no effect (creative may_fly baseline) =="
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
# slice 40's gate is the spawn refusal at EN21-3.)
[ "$EN_MAYFLY" = true ] \
    || fail "the creative baseline read may_fly=$EN_MAYFLY, expected true by game mode: $REPLY"

echo "== EN21-1: the poison baseline reads seven ids and rf=378 (the control) =="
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

echo "== EN21-2: peaceful in slot 0 replaces poison, rf=140, and names no potion =="
clear_effect
ctl chat "/rftoolsutility buffer $PX $PY $PZ 0 rftoolsutility:peaceful_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl chat "/rftoolsutility energy $PX $PY $PZ 100000" >/dev/null
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 7 ] || fail "the seven modules were not installed: $REPLY"
[ "$EN_RF" = 140 ] || fail "peaceful replacing poison cost rf=$EN_RF, expected (6+28+6+6+6+12+6)x2=140 (ENV_MODULES=7; the defective regen rate would read 146): $REPLY"
[ "$EN_EFFECTS" = minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0,minecraft:night_vision@0,minecraft:luck@0,minecraft:water_breathing@0 ] \
    || fail "seven slots with peaceful read effects=$EN_EFFECTS, expected the six potion ids (no poison, and peaceful names no potion): $REPLY"
E2=$ENERGY
ctl wait 65 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
D2=$((E2 - ENERGY))
[ "$D2" -gt 0 ] && [ $((D2 % 140)) -eq 0 ] \
    || fail "the peaceful-configuration buffer fell by $D2 FE, not a positive multiple of 140: $REPLY"
echo "  peaceful configuration: the buffer fell $D2 FE = $((D2 / 140)) x 140 FE/tick over 65 ticks (238 less per tick than the poison baseline)"

echo "== EN21-3: peaceful alone refuses a hostile spawner spawn inside, permits it outside =="
# Clear every slot, then install peaceful alone. The area is marked by the
# controller tick on every active tick (upstream markArea per tick), so a few ticks
# of powered running is enough for the refusal to be live; no player buff counts.
for slot in 0 1 2 3 4 5 6; do
    ctl chat "/rftoolsutility buffer $PX $PY $PZ $slot minecraft:stick 0" >/dev/null
done
ctl wait 10 >/dev/null
clear_effect
# The outside-control platform (30 blocks from the controller: beyond radius 20),
# and a grass patch inside (in 26.3 animals_spawnable_on holds only grass_block,
# measured from the prepared tag; a dirt patch spawned no cow in 2400 ticks).
ctl command "execute in minecraft:the_end run fill $((PX + 26)) 100 -6 $((PX + 44)) 100 6 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill $((PX - 4)) 100 -12 $((PX + 12)) 100 4 minecraft:grass_block" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:zombie]" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow]" >/dev/null
ctl wait 10 >/dev/null
# Install peaceful alone, creative player inside the area (spawners tick within 16):
ctl command "execute in minecraft:the_end run tp @s $((PX + 2)).5 $PY $PZ.5" >/dev/null
ctl wait 6 >/dev/null
ctl chat "/rftoolsutility buffer $PX $PY $PZ 0 rftoolsutility:peaceful_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl chat "/rftoolsutility energy $PX $PY $PZ 100000" >/dev/null
ctl wait 20 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 1 ] && [ "$EN_RF" = 12 ] && [ "$EN_EFFECTS" = none ] \
    || fail "peaceful alone read modules=$EN_MODULES rf=$EN_RF effects=$EN_EFFECTS, expected 1/12/none (its (int)(0.001x6283)=6 trunc, doubled; the defective regen rate would read 18): $REPLY"
entity_count() { ctl entities 16 "$1" | jq -r '.entities | length'; }
place_spawner() { # x y z kind
    ctl command "execute in minecraft:the_end run setblock $1 $2 $3 minecraft:spawner{SpawnData:{entity:{id:\"minecraft:$4\"}}}" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$1" "$2" "$3")" = "minecraft:spawner" ] \
        || fail "the $4 spawner did not place at $1,$2,$3 (got '$(block_name "$1" "$2" "$3")')"
    echo "  $4 spawner placed at $1,$2,$3: block=$(block_name "$1" "$2" "$3")"
}
# Inside hostile drive: a vanilla zombie spawner inside the marked area (its
# spawn attempts run checkSpawnRules -> mob_spawn_placement_check with reason
# Spawner; peaceful answers Fail for the enemy kind inside the area).
place_spawner $((PX + 4)) $PY 4 zombie
ctl wait 1200 >/dev/null
INSIDE_ZOMBIES=$(entity_count minecraft:zombie)
echo "  inside zombie spawner: parsed zombie count within 16 of the player = $INSIDE_ZOMBIES after 1200 ticks; entities=$(ctl entities 16 minecraft:zombie | jq -c '.entities[0:3]')"
[ "$INSIDE_ZOMBIES" = 0 ] \
    || fail "the inside zombie spawner produced $INSIDE_ZOMBIES zombies inside the marked peaceful area: the SpawnCheck::Fail write-back is not honoured, blocked(peaceful-spawncheck-not-honoured) applies"
echo "  inside: the zombie spawner produced no zombie in 1200 ticks (every enemy spawn attempt inside the marked area was refused)"
if [ "$SELFTEST" = 1 ] && [ "$SELFTEST_AT" = environmental21 ]; then
    fail "SELFTEST environmental21: the inside zombie spawner produced $INSIDE_ZOMBIES zombies in 1200 ticks, refused as the artefact requires, expected the assertion inverted"
fi
ctl command "execute in minecraft:the_end run setblock $((PX + 4)) $PY 4 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:zombie]" >/dev/null
ctl wait 10 >/dev/null
# Outside control: the same zombie spawner beyond radius 20 (30 blocks from the
# controller) with the player beside it: it must spawn, or the inside refusal
# above proves nothing about the area rule.
ctl command "execute in minecraft:the_end run tp @s $((PX + 28)).5 $PY $PZ.5" >/dev/null
ctl wait 10 >/dev/null
place_spawner $((PX + 30)) $PY 4 zombie
OUTSIDE_ZOMBIES=0
for _ in $(seq 1 40); do
    ctl wait 60 >/dev/null
    OUTSIDE_ZOMBIES=$(entity_count minecraft:zombie)
    [ "$OUTSIDE_ZOMBIES" -gt 0 ] && break
done
echo "  outside zombie spawner: parsed zombie count within 16 of the player = $OUTSIDE_ZOMBIES (up to 2400 ticks); entities=$(ctl entities 16 minecraft:zombie | jq -c '.entities[0:3]')"
[ "$OUTSIDE_ZOMBIES" -gt 0 ] \
    || fail "the outside zombie spawner produced no zombie in 2400 ticks: the differential is vacuous"
echo "  outside: the same spawner spawned $OUTSIDE_ZOMBIES zombie(s) outside the marked area, so the inside refusal is the peaceful area rule, not a dead spawner path"
ctl command "execute in minecraft:the_end run setblock $((PX + 30)) $PY 4 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:zombie]" >/dev/null
ctl wait 10 >/dev/null
# Passive differential, same marked area: a cow spawner (non-enemy) still spawns.
# The cow predicate also needs bright()>8 (Animal.isBrightEnoughToSpawn), which
# the unlit End arena never reaches (measured: 0 cows in 2400 ticks on dirt), so
# this phase runs last, under a glowstone ceiling that satisfies the predicate
# honestly; the zombie phases above ran in the dark, untouched by it. The poll
# spans several spawner delay cycles (200..799 ticks each upstream).
ctl command "execute in minecraft:the_end run fill $((PX)) 103 -8 $((PX + 8)) 103 0 minecraft:glowstone" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((PX + 2)).5 $PY $PZ.5" >/dev/null
ctl wait 10 >/dev/null
place_spawner $((PX + 4)) $PY -4 cow
INSIDE_COWS=0
for _ in $(seq 1 40); do
    ctl wait 60 >/dev/null
    INSIDE_COWS=$(entity_count minecraft:cow)
    [ "$INSIDE_COWS" -gt 0 ] && break
done
echo "  inside cow spawner: parsed cow count within 16 of the player = $INSIDE_COWS (up to 2400 ticks); entities=$(ctl entities 16 minecraft:cow | jq -c '.entities[0:3]')"
[ "$INSIDE_COWS" -gt 0 ] \
    || fail "the inside cow spawner produced no cow in 2400 ticks even under glowstone: the non-enemy differential is vacuous (the refusal is not shown to spare passives)"
echo "  inside passive: the cow spawner spawned inside the same marked area, so the refusal names enemies only"
ctl command "execute in minecraft:the_end run setblock $((PX + 4)) $PY -4 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow]" >/dev/null
ctl wait 10 >/dev/null

echo "== EN21-4: an unknown module id is refused =="
if refusal=$(ctl give rftoolsutility:not_a_module 1 2>&1); then rc=0; else rc=$?; fi
echo "  give: rc=$rc $refusal"
[ "$rc" -ne 0 ] || [[ "$refusal" == *"Unknown"* ]] \
    || fail "an unknown module id was not refused: $refusal"

echo "PASS: with peaceful in slot 0 (the artefact's ENV_MODULES is 7) the parsed FE/tick changes from 378 to 140 = (6+28+6+6+6+12+6)x2 with peaceful at its declared (int)(0.001x6283)=6 (the defective regen rate would read 146), the player's effects= list names the six potion ids and none for peaceful, the real buffer drop follows 140 over 65 ticks, and peaceful alone (rf=12) refuses a zombie spawner's spawns inside the marked area (parsed type-filtered entity count 0 after 1200 ticks, the pin's SpawnCheck::Fail write-back honoured) while a cow spawner inside the same area still spawns and the same zombie spawner outside the area spawns (parsed entity present); a controller with no module leaves the player at effects=none; SELFTEST_AT=environmental21 ends EXIT:1."
