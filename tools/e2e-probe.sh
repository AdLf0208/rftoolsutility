#!/usr/bin/env bash
# Focused, fail-capable slice-44 leg: the teleport probe item.
#
# Artefact (f799314): TeleportProbeItem (TeleportProbeItem.java:18-44) — a
# stacksTo(1) item whose `use()` opens GuiTeleportProbe on the client; the
# GUI lists every registered receiver destination (PacketGetAllReceivers)
# plus one entry per dimension, and double-clicking force-teleports the
# player while a probe is held (PorterTools.forceTeleport:43-59).
#
# This port has no destination registry and no screen, so the probe's
# readable half rides a click on a dialed matter transmitter instead: the
# click snapshots the transmitter's stored destination and its receiver
# readiness (check_receiver_status, the analyzer's own check) onto the
# probe's `probe_data` component, read back by `/rftoolsutility probe`.
# An undialed transmitter and any other block are inert. Recorded
# deviations are in notes.md slice 44. Every claim is a parsed field of a
# nonce-pinned reply. Headless parsed readout only: no rendered output is
# claimed for this leg.
export LC_ALL=C
[ -z "${RFU_DEBUG:-}" ] || set -x

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/rftoolsutility
CTL=${CTL:-}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SCRATCH_ROOT=${E2E_TMP:-/tmp/opencode}
SOCK=${SOCK:-$SCRATCH_ROOT/rftoolsutility-probe.sock}
SELFTEST=${SELFTEST:-0}
SELFTEST_AT=${SELFTEST_AT:-probe}
CONTROL=${CONTROL:-0}
KEEP=${KEEP:-0}
WORLD=RFToolsUtilityProbe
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

SCRATCH=$(mktemp -d "$SCRATCH_ROOT/rftoolsutility-probe.XXXXXX")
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

# ---- slice 44: the teleport probe --------------------------------------------
PROBE_ITEM=rftoolsutility:teleport_probe
TRANSMITTER_BLOCK=rftoolsutility:matter_transmitter
RECEIVER_BLOCK=rftoolsutility:matter_receiver
TX_X=203; TX_Y=101; TX_Z=8
RX_X=203; RX_Y=101; RX_Z=12
ST_X=203; ST_Y=101; ST_Z=7
NONCE=0

probe_read() {
    NONCE=$((NONCE + 1))
    ctl chat "/rftoolsutility probe $NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$NONCE" || true)
    [ -n "$REPLY" ] || fail "no probe reply for nonce $NONCE"
    echo "  $REPLY" >&2
    P_DEST=$(echo "$REPLY" | sed -n 's/.*dest=\(.*\) status=.*/\1/p')
    P_STATUS=$(echo "$REPLY" | sed -n 's/.*status=\([^ ]*\).*/\1/p')
    [ -n "$P_DEST" ] && [ -n "$P_STATUS" ] \
        || fail "the probe line did not parse: $REPLY"
}

use_on_block() { # use_on_block X Y Z — stand west of it and right-click its west face
    local x=$1 y=$2 z=$3
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 $y $z.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$x" "$y" "$z" west >/dev/null
    ctl wait 3 >/dev/null
    # `ctl interact` exits non-zero when the interaction answers Pass (an
    # inert click: undialed transmitter, stone) — measured on the hosted
    # runs 49516851221/49520618521 and the forwarded remote leg, all at PB1
    # after PB0's fresh-probe read passed. The rc is therefore logged, not
    # failed on: the assertion is the parsed probe readout after the click,
    # and PB3 (same aim path, dialed transmitter) is the positive control
    # that the click lands when it should store. Reply + rc are quoted so a
    # genuine miss stays diagnosable from the log.
    local reply rc=0
    reply=$(ctl interact "$x" "$y" "$z" west 2>&1) || rc=$?
    echo "  interact $x,$y,$z west: rc=$rc $(echo "$reply" | head -c 300)" >&2
    ctl wait 8 >/dev/null
}

echo "artefact f799314: teleport probe (use opens the receiver-list GUI; double-click force-teleports with probe held); port shape: click on a dialed transmitter snapshots dest+readiness, undialed/other blocks inert"
echo "expected dial: minecraft:the_end@[203, 101, 12]; receiver ready = two clear blocks above + >= 5000 FE"

launch
arena

echo "== PB0: transmitter and receiver place; a fresh probe reads none/none =="
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
place_block "$TRANSMITTER_BLOCK" "$TX_X" "$TX_Y" "$TX_Z"
place_block "$RECEIVER_BLOCK" "$RX_X" "$RX_Y" "$RX_Z"
ctl command "execute in minecraft:the_end run setblock $ST_X $ST_Y $ST_Z minecraft:stone" >/dev/null
ctl wait 8 >/dev/null
[ "$(block_name "$ST_X" "$ST_Y" "$ST_Z")" = "minecraft:stone" ] \
    || fail "the stone control did not place at $ST_X,$ST_Y,$ST_Z"
hold "$PROBE_ITEM"
ctl wait 6 >/dev/null
probe_read
[ "$P_DEST" = "none" ] && [ "$P_STATUS" = "none" ] \
    || fail "a fresh probe reads dest=$P_DEST status=$P_STATUS, expected none/none: $REPLY"

echo "== survival from here: the probe legs =="
ctl command "gamemode survival" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_end run tp @s 200.5 101 0.5" >/dev/null
ctl wait 8 >/dev/null

echo "== PB1: probe use on an undialed transmitter is inert =="
use_on_block "$TX_X" "$TX_Y" "$TX_Z"
probe_read
[ "$P_DEST" = "none" ] && [ "$P_STATUS" = "none" ] \
    || fail "the undialed transmitter stored a probe (dest=$P_DEST status=$P_STATUS), expected none/none: $REPLY"
echo "  undialed click left the probe at none/none"

echo "== PB2: probe use on a stone block is inert =="
use_on_block "$ST_X" "$ST_Y" "$ST_Z"
probe_read
[ "$P_DEST" = "none" ] && [ "$P_STATUS" = "none" ] \
    || fail "the stone click stored a probe (dest=$P_DEST status=$P_STATUS), expected none/none: $REPLY"
echo "  stone click left the probe at none/none"

echo "== PB3: dial the transmitter, charge the receiver, probe it =="
ctl chat "/rftoolsutility dial $TX_X $TX_Y $TX_Z minecraft:the_end $RX_X $RX_Y $RX_Z" >/dev/null
ctl wait 10 >/dev/null
ctl chat "/rftoolsutility energy $RX_X $RX_Y $RX_Z 100000" >/dev/null
ctl wait 10 >/dev/null
# The click's hand write is deferred one tick; retry the click until the
# snapshot parses (the porter/syringe legs' shape), bounding the tries.
PB3_OK=0
for attempt in 1 2 3; do
    use_on_block "$TX_X" "$TX_Y" "$TX_Z"
    probe_read
    if [ "$P_DEST" = "minecraft:the_end@[203, 101, 12]" ] && [ "$P_STATUS" = "ok" ]; then
        PB3_OK=1
        break
    fi
    echo "  probe attempt $attempt read dest=$P_DEST status=$P_STATUS, retrying" >&2
done
[ "$PB3_OK" = 1 ] \
    || fail "the dialed probe reads dest=$P_DEST status=$P_STATUS, expected minecraft:the_end@[203, 101, 12]/ok: $REPLY"
if [ "${SELFTEST:-0}" = 1 ] && [ "${SELFTEST_AT:-}" = probe ]; then
    fail "SELFTEST probe: the probe stored dest=$P_DEST status=$P_STATUS, expected it to stay none/none (the inverted assertion proves the probe can fail)"
fi
echo "  probed dest=$P_DEST status=$P_STATUS"

echo "== PB4: drain the receiver and re-probe reads warn (readiness is parsed, not assumed) =="
ctl chat "/rftoolsutility energy $RX_X $RX_Y $RX_Z 0" >/dev/null
ctl wait 10 >/dev/null
PB4_OK=0
for attempt in 1 2 3; do
    use_on_block "$TX_X" "$TX_Y" "$TX_Z"
    probe_read
    if [ "$P_DEST" = "minecraft:the_end@[203, 101, 12]" ] && [ "$P_STATUS" = "warn" ]; then
        PB4_OK=1
        break
    fi
    echo "  re-probe attempt $attempt read dest=$P_DEST status=$P_STATUS, retrying" >&2
done
[ "$PB4_OK" = 1 ] \
    || fail "the drained-receiver probe reads dest=$P_DEST status=$P_STATUS, expected minecraft:the_end@[203, 101, 12]/warn: $REPLY"
echo "  re-probed dest=$P_DEST status=$P_STATUS"

echo "== PB5: an unknown probe id is refused =="
if refusal=$(ctl give rftoolsutility:not_a_probe 1 2>&1); then rc=0; else rc=$?; fi
echo "  give: rc=$rc $refusal"
[ "$rc" -ne 0 ] || [[ "$refusal" == *"Unknown"* ]] \
    || fail "an unknown probe id was not refused: $refusal"

echo "PASS: a fresh probe reads none/none; survival probe use on an undialed transmitter and on stone are inert; dialed and charged, the probe parses dest=minecraft:the_end@[203, 101, 12] status=ok; drained, it re-reads status=warn at the same destination; an unknown id is refused; SELFTEST_AT=probe inverts the dialed probe and fails."
