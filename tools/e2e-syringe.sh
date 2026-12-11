#!/usr/bin/env bash
# Focused, fail-capable slice-43 leg: the syringe item.
#
# Artefact (f799314): SyringeItem/SyringeData
#   (SyringeItem.java:161-188,67-70; SyringeData.java:12-17; SpawnerModule.java:87-91).
# Capture is a left-click on a living entity upstream: a new mob stores
# {mob, 1}, the same mob increments to maxMobInjections (default 10,
# SpawnerConfiguration.java:46-48), capped. `getLevel` shows level*100/10
# percent. A full syringe (level >= 10 with a mob) is what the spawner slot
# accepts (SpawnerTileEntity.testSyringe:135-170) and what the syringe module
# recipes accept (SyringeBasedRecipe.matches:62-80, percent >= 100).
#
# At this pin the left-click hook is dispatched only to LAN guests
# (lan_actions/interaction.rs:580); the world's own player — the ctl player —
# never reaches it (melee.rs attack_mob). Capture for the own player therefore
# rides the right-click interact (`ItemPart::item_interact_mob`), and the
# left-click arm is kept upstream-shaped for guests. The spawner has no menu
# in this port, so a filled syringe used on the spawner block sets its mob
# where upstream's GUI slot would (recorded deviations). Every claim is a
# parsed field of a nonce-pinned reply. Headless parsed readout only: no
# rendered output is claimed for this leg.
export LC_ALL=C
[ -z "${RFU_DEBUG:-}" ] || set -x

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/rftoolsutility
CTL=${CTL:-}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SCRATCH_ROOT=${E2E_TMP:-/tmp/opencode}
SOCK=${SOCK:-$SCRATCH_ROOT/rftoolsutility-syringe.sock}
SELFTEST=${SELFTEST:-0}
SELFTEST_AT=${SELFTEST_AT:-capture}
CONTROL=${CONTROL:-0}
KEEP=${KEEP:-0}
WORLD=RFToolsUtilitySyringe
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

SCRATCH=$(mktemp -d "$SCRATCH_ROOT/rftoolsutility-syringe.XXXXXX")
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
    ctl command "execute in minecraft:the_end run fill $((X0 - 2)) 100 -20 $((X0 + 4)) 100 20 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:the_end run fill $((X0 - 2)) 101 -20 $((X0 + 4)) 108 20 minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 20
    [ "$(block_name "$X0" 100 0)" = "minecraft:stone" ] || fail "the arena floor is not stone"
}

hold() { # hold ITEM [COUNT]
    ctl command "item replace entity @s hotbar.0 with $1 ${2:-1}" >/dev/null
    ctl wait 4 >/dev/null
    ctl select 1 >/dev/null
    ctl wait 2 >/dev/null
}

clear_at() { # clear_at X Y Z [RADIUS]
    ctl command "execute in minecraft:the_end run kill @e[type=!player,x=$1,y=$2,z=$3,distance=..${4:-2}]" \
        >/dev/null 2>&1 || true
    ctl wait 4 >/dev/null
}

try_place() { # try_place ITEM X Y Z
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

place_block() { # place_block ITEM X Y Z
    local item=$1 x=$2 y=$3 z=$4 name
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 $y $z.5" >/dev/null
    ctl wait 6 >/dev/null
    hold "$item"
    try_place "$item" "$x" "$y" "$z"
    ctl wait 6 >/dev/null
    name=$(block_name "$x" "$y" "$z")
    [ "$name" = "$item" ] || fail "$item did not place at $x,$y,$z (got '$name')"
}

# ---- slice 43: the syringe ---------------------------------------------------
SYRINGE_ITEM=rftoolsutility:syringe
SPAWNER_BLOCK=rftoolsutility:spawner
SPX=206; SPY=101; SPZ=0
NONCE=0

syringe_read() {
    NONCE=$((NONCE + 1))
    ctl chat "/rftoolsutility syringe $NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$NONCE" || true)
    [ -n "$REPLY" ] || fail "no syringe reply for nonce $NONCE"
    echo "  $REPLY" >&2
    S_MOB=$(echo "$REPLY" | sed -n 's/.*mob=\([^ ]*\).*/\1/p')
    S_LEVEL=$(echo "$REPLY" | sed -n 's/.*level=\([0-9-]*\).*/\1/p')
    S_PERCENT=$(echo "$REPLY" | sed -n 's/.*percent=\([0-9-]*\).*/\1/p')
    [ -n "$S_MOB" ] && [ -n "$S_LEVEL" ] && [ -n "$S_PERCENT" ] \
        || fail "the syringe line did not parse: $REPLY"
}

spawner_read() {
    NONCE=$((NONCE + 1))
    ctl chat "/rftoolsutility spawner $SPX $SPY $SPZ $NONCE" >/dev/null
    ctl wait 8 >/dev/null
    local line
    line=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 "nonce=$NONCE" || true)
    [ -n "$line" ] || fail "no fresh spawner reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_spawner.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the spawner line did not parse: $line"
    echo "  $line" >&2
}

# `ctl interact-entity` on the cow: the capture lands server-side but the
# reply may never return (measured 2026-12-11: the raw call hung past 60 s
# while the readout already read the capture, slice43b-probe-interact2.log).
# Bound the call and assert on the parsed readout below, as the retries did.
interact_entity_timed() { # interact_entity_timed ID
    timeout -k 5 30 "$CTL" --socket "$SOCK" interact-entity "$1" >/dev/null 2>&1 || true
}

capture_once() { # capture_once EXPECTED_LEVEL — right-click the cow until the level reads it
    local want=$1 tries=0
    while [ $tries -lt 6 ]; do
        ctl look-at-entity "$COW_ID" >/dev/null 2>&1 || true
        ctl wait 2 >/dev/null
        interact_entity_timed "$COW_ID"
        ctl wait 4 >/dev/null
        syringe_read
        [ "$S_LEVEL" = "$want" ] && return 0
        tries=$((tries + 1))
    done
    fail "capture did not reach level $want (mob=$S_MOB level=$S_LEVEL percent=$S_PERCENT): $REPLY"
}

use_on_spawner() {
    ctl command "execute in minecraft:the_end run tp @s $((SPX - 2)).5 $SPY $SPZ.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$SPX" "$SPY" "$SPZ" west >/dev/null
    ctl wait 3 >/dev/null
    ctl interact "$SPX" "$SPY" "$SPZ" west >/dev/null || fail "the right-click on the spawner failed"
    ctl wait 8 >/dev/null
}

echo "artefact f799314: syringe (capture {mob,1} then +1 to 10 capped; percent=level*10; full = the spawner slot's and the module recipes' threshold); cow recipe power=800 needs=0.1,0.2,20"

launch
arena

echo "== SY0: the spawner places and a fresh syringe reads empty =="
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
# The spawner refuses `ctl place` from the pad ("no visible face", measured — the
# slice-42 receiver-B trap); setblock + readback places it, and the port's
# resolution is the block lookup either way.
ctl command "execute in minecraft:the_end run setblock $SPX $SPY $SPZ $SPAWNER_BLOCK" >/dev/null
ctl wait 8 >/dev/null
[ "$(block_name "$SPX" "$SPY" "$SPZ")" = "$SPAWNER_BLOCK" ] \
    || fail "the spawner did not place at $SPX,$SPY,$SPZ (got '$(block_name "$SPX" "$SPY" "$SPZ")')"
hold "$SYRINGE_ITEM"
ctl wait 6 >/dev/null
syringe_read
[ "$S_MOB" = "none" ] && [ "$S_LEVEL" = "0" ] && [ "$S_PERCENT" = "0" ] \
    || fail "a fresh syringe reads mob=$S_MOB level=$S_LEVEL percent=$S_PERCENT, expected none/0/0: $REPLY"

echo "== SY1: an empty syringe on the spawner is inert (no mob set) =="
use_on_spawner
spawner_read
[ "$S_MOB" = "none" ] \
    || fail "the empty syringe set the spawner's mob to '$S_MOB', expected none: $line"

echo "== survival from here: the capture legs =="
ctl command "gamemode survival" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_end run tp @s 200.5 101 0.5" >/dev/null
ctl wait 8 >/dev/null
ctl command "execute in minecraft:the_end run summon minecraft:cow 202.5 101 0.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 6 >/dev/null
COW_ID=$(ctl entities 12 cow | jq -r '.entities[0].id // empty')
[ -n "$COW_ID" ] || fail "the cow to capture was not found: $(ctl entities 12 cow | jq -c '.entities')"

echo "== SY2: the first capture stores the cow at level 1 =="
capture_once 1
[ "$S_MOB" = "minecraft:cow" ] && [ "$S_PERCENT" = "10" ] \
    || fail "the first capture reads mob=$S_MOB level=$S_LEVEL percent=$S_PERCENT, expected minecraft:cow/1/10: $REPLY"
if [ "${SELFTEST:-0}" = 1 ] && [ "${SELFTEST_AT:-}" = capture ]; then
    fail "SELFTEST capture: the syringe captured the cow at level $S_LEVEL, expected it to stay empty (the inverted assertion proves the capture can fail)"
fi
echo "  captured mob=$S_MOB level=$S_LEVEL percent=$S_PERCENT"

echo "== SY3: nine more injections fill it to 10, and the eleventh is capped =="
for want in 2 3 4 5 6 7 8 9 10; do
    capture_once "$want"
done
[ "$S_MOB" = "minecraft:cow" ] && [ "$S_PERCENT" = "100" ] \
    || fail "the filled syringe reads mob=$S_MOB level=$S_LEVEL percent=$S_PERCENT, expected minecraft:cow/10/100: $REPLY"
ctl look-at-entity "$COW_ID" >/dev/null 2>&1 || true
ctl wait 2 >/dev/null
interact_entity_timed "$COW_ID"
ctl wait 6 >/dev/null
syringe_read
[ "$S_LEVEL" = "10" ] && [ "$S_PERCENT" = "100" ] \
    || fail "the eleventh injection moved the level to $S_LEVEL (percent $S_PERCENT), expected the cap at 10/100: $REPLY"
echo "  filled mob=$S_MOB level=$S_LEVEL percent=$S_PERCENT (capped)"

echo "== SY4: the filled syringe on the spawner sets its mob, unconsumed =="
use_on_spawner
spawner_read
[ "$S_MOB" = "minecraft:cow" ] && [ "$S_COST" = "800" ] \
    || fail "the filled syringe set mob='$S_MOB' cost='$S_COST', expected minecraft:cow/800: $line"
[ "$S_NEEDS" = "0.1,0.2,20" ] \
    || fail "the cow's needs read '$S_NEEDS', expected 0.1,0.2,20: $line"
syringe_read
[ "$S_MOB" = "minecraft:cow" ] && [ "$S_LEVEL" = "10" ] \
    || fail "feeding the spawner consumed the syringe (mob=$S_MOB level=$S_LEVEL), expected it kept full: $REPLY"

echo "== SY5: a fresh syringe on a non-living target is inert =="
ctl command "item replace entity @s hotbar.1 with $SYRINGE_ITEM 1" >/dev/null
ctl wait 4 >/dev/null
ctl select 2 >/dev/null
ctl wait 4 >/dev/null
ctl command "execute in minecraft:the_end run tp @s 200.5 101 0.5" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_end run summon minecraft:item 201.5 101.5 0.5 {Item:{id:\"minecraft:stone\",count:1},PickupDelay:32767s,NoGravity:1b}" >/dev/null
ctl wait 6 >/dev/null
ITEM_ID=$(ctl entities 12 item | jq -r '.entities[0].id // empty')
[ -n "$ITEM_ID" ] || fail "the dropped item to click was not found: $(ctl entities 12 item | jq -c '.entities')"
for _ in 1 2; do
    ctl look-at-entity "$ITEM_ID" >/dev/null 2>&1 || true
    ctl wait 2 >/dev/null
    interact_entity_timed "$ITEM_ID"
    ctl wait 4 >/dev/null
done
syringe_read
[ "$S_MOB" = "none" ] && [ "$S_LEVEL" = "0" ] && [ "$S_PERCENT" = "0" ] \
    || fail "the non-living click captured something (mob=$S_MOB level=$S_LEVEL percent=$S_PERCENT), expected none/0/0: $REPLY"
echo "  non-living click left the fresh syringe at none/0/0"

echo "== SY6: fed, the syringe-set spawner spawns its cow =="
ctl chat "/rftoolsutility energy $SPX $SPY $SPZ 200000" >/dev/null
ctl wait 8 >/dev/null
ctl chat "/rftoolsutility matter $SPX $SPY $SPZ 0.1 0.2 20" >/dev/null
ctl wait 8 >/dev/null
spawned=0
for _ in $(seq 1 20); do
    ctl wait 20 >/dev/null
    spawner_read
    spawned=$S_SPAWNED
    [ "$spawned" -ge 1 ] && break
done
[ "$spawned" -ge 1 ] || fail "the fed spawner spawned $spawned mobs in 400 ticks, expected at least 1: $line"
echo "  spawned=$spawned after feeding (matter 0.1/0.2/20, energy 200000)"

echo "== SY7: an unknown syringe id is refused =="
if refusal=$(ctl give rftoolsutility:not_a_syringe 1 2>&1); then rc=0; else rc=$?; fi
echo "  give: rc=$rc $refusal"
[ "$rc" -ne 0 ] || [[ "$refusal" == *"Unknown"* ]] \
    || fail "an unknown syringe id was not refused: $refusal"

echo "PASS: a fresh syringe reads none/0/0; an empty syringe on the spawner sets no mob; a survival right-click captures the cow at level 1 (percent 10), nine more fill it to 10/100 with the eleventh capped, the filled syringe sets the spawner to minecraft:cow (cost 800, needs 0.1,0.2,20) unconsumed and the fed spawner spawns; a fresh syringe on a dropped item stays none/0/0; an unknown id is refused; SELFTEST_AT=capture inverts the first capture and fails."
