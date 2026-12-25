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

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
CTL=${CTL:-}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SCRATCH_ROOT=${E2E_TMP:-/tmp/opencode}
SOCK=${SOCK:-$SCRATCH_ROOT/rftoolsutility-probe.sock}
SELFTEST=${SELFTEST:-0}
# SELFTEST is either 1 (the generic inversion; SELFTEST_AT picks the family,
# probe by default) or a family name (the workflow's SELFTEST_NAME form).
selftest_at() { # selftest_at FAMILY: this family's inverted assertion is active
    [ "${SELFTEST:-0}" != 0 ] || return 1
    if [ "${SELFTEST:-0}" = 1 ]; then
        [ "${SELFTEST_AT:-probe}" = "$1" ]
    else
        [ "$SELFTEST" = "$1" ]
    fi
}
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
    local item=$1 x=$2 y=$3 z=$4 name attempt
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 $y $z.5" >/dev/null
    ctl wait 6 >/dev/null
    # Bounded retry (3 tries): on a slow hosted runner the tp/hold/place
    # sequence can miss once (run 49645287945 read minecraft:air). A block
    # that never places still fails after the last try.
    name=""
    for attempt in 1 2 3; do
        hold "$item"
        try_place "$item" "$x" "$y" "$z"
        ctl wait 12 >/dev/null
        name=$(block_name "$x" "$y" "$z")
        [ "$name" = "$item" ] && break
        echo "  place_block $item at $x,$y,$z attempt $attempt read '$name', retrying" >&2
    done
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
if selftest_at probe; then
    fail "SELFTEST probe: the probe stored dest=$P_DEST status=$P_STATUS, expected it to stay none/none (the inverted assertion proves the probe can fail) (selftest, must fail)"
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

# ---- slice 45: force-teleport by probe (PorterTools.forceTeleport:43-59) ----
# Upstream: double-clicking a receiver-list GUI entry sends CMD_FORCE_TELEPORT;
# the server fires only while a probe is in either hand, arriving at
# x+.5/y+1/z+.5 across dimensions and y+1.5 within one. This port's GUI-less
# equivalent is `/rftoolsutility probe-teleport` while holding the probe; it
# fires only on an Ok snapshot (upstream's list holds only valid entries).
# Every claim below is a parsed ctl state (dimension + position) or a parsed
# nonce-pinned reply. Headless parsed readout only.

player_dim() { ctl state | jq -r '.dimension // empty'; }
player_raw() { ctl state | jq -r '.player.position | @csv'; }

PT_NONCE=0
probe_teleport_read() {
    PT_NONCE=$((PT_NONCE + 1))
    ctl chat "/rftoolsutility probe-teleport $PT_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$PT_NONCE" || true)
    [ -n "$REPLY" ] || fail "no probe-teleport reply for nonce $PT_NONCE"
    echo "  $REPLY" >&2
}

echo "== PB6: force-teleport with no probe in hand is inert (position unchanged) =="
ctl command "execute in minecraft:the_end run tp @s 200.5 101 0.5" >/dev/null
ctl wait 8 >/dev/null
hold "minecraft:stone"
ctl wait 6 >/dev/null
BEFORE_DIM=$(player_dim); BEFORE_POS=$(player_raw)
probe_teleport_read
case "$REPLY" in *"inert reason=no-probe"*) ;; *) fail "no-probe trigger did not read inert no-probe: $REPLY";; esac
ctl wait 10 >/dev/null
AFTER_DIM=$(player_dim); AFTER_POS=$(player_raw)
[ "$AFTER_DIM" = "$BEFORE_DIM" ] && [ "$AFTER_POS" = "$BEFORE_POS" ] \
    || fail "the no-probe trigger moved the player: before $BEFORE_DIM $BEFORE_POS, after $AFTER_DIM $AFTER_POS"
echo "  no-probe inert at $AFTER_DIM $AFTER_POS"

echo "== PB7: force-teleport with a fresh probe (no destination) is inert =="
hold "$PROBE_ITEM"
ctl wait 6 >/dev/null
probe_read
[ "$P_DEST" = "none" ] && [ "$P_STATUS" = "none" ] \
    || fail "the fresh probe reads dest=$P_DEST status=$P_STATUS, expected none/none: $REPLY"
BEFORE_DIM=$(player_dim); BEFORE_POS=$(player_raw)
probe_teleport_read
case "$REPLY" in *"inert reason=no-destination"*) ;; *) fail "no-destination trigger did not read inert no-destination: $REPLY";; esac
ctl wait 10 >/dev/null
AFTER_DIM=$(player_dim); AFTER_POS=$(player_raw)
[ "$AFTER_DIM" = "$BEFORE_DIM" ] && [ "$AFTER_POS" = "$BEFORE_POS" ] \
    || fail "the no-destination trigger moved the player: before $BEFORE_DIM $BEFORE_POS, after $AFTER_DIM $AFTER_POS"
echo "  no-destination inert at $AFTER_DIM $AFTER_POS"

echo "== PB8: re-probe the charged receiver (status ok snapshot for the fire legs) =="
ctl chat "/rftoolsutility energy $RX_X $RX_Y $RX_Z 100000" >/dev/null
ctl wait 10 >/dev/null
PB8_OK=0
for attempt in 1 2 3; do
    use_on_block "$TX_X" "$TX_Y" "$TX_Z"
    probe_read
    if [ "$P_DEST" = "minecraft:the_end@[203, 101, 12]" ] && [ "$P_STATUS" = "ok" ]; then
        PB8_OK=1
        break
    fi
    echo "  re-probe attempt $attempt read dest=$P_DEST status=$P_STATUS, retrying" >&2
done
[ "$PB8_OK" = 1 ] \
    || fail "the re-probe reads dest=$P_DEST status=$P_STATUS, expected minecraft:the_end@[203, 101, 12]/ok: $REPLY"
echo "  re-probed dest=$P_DEST status=$P_STATUS"

echo "== PB9: cross-dimension force-teleport arrives exact at receiver x+.5/y+1/z+.5 =="
ctl command "execute in minecraft:overworld run tp @s 200.5 120 0.5" >/dev/null
ctl wait 6 >/dev/null
# The probe in hand is still PB8's snapped probe (no hold() here: replacing
# the slot would swap in a fresh, destination-less probe). Verify it kept
# its snapshot before firing.
probe_read
if [ "$P_DEST" != "minecraft:the_end@[203, 101, 12]" ]; then
    fail "the held probe lost its snapshot before PB9 (dest=$P_DEST status=$P_STATUS); the PB8 probe must still be held: $REPLY"
fi
BEFORE_DIM=$(player_dim); BEFORE_POS=$(player_raw)
[ "$BEFORE_DIM" = "minecraft:overworld" ] \
    || fail "PB9 setup: the player is in $BEFORE_DIM at $BEFORE_POS, expected minecraft:overworld"
probe_teleport_read
case "$REPLY" in *"fired dim=minecraft:the_end target=[203.5, 102.0, 12.5]"*) ;; *) fail "the cross-dimension trigger did not read fired dim=minecraft:the_end target=[203.5, 102.0, 12.5]: $REPLY";; esac
ARRIVED=0
for _ in $(seq 1 25); do
    ctl wait 4 >/dev/null
    if [ "$(player_dim)" = "minecraft:the_end" ]; then ARRIVED=1; break; fi
done
P_DIM=$(player_dim); P_POS=$(player_raw)
[ "$ARRIVED" = 1 ] || fail "the player never crossed to minecraft:the_end (dimension=$P_DIM position=$P_POS)"
if selftest_at teleport; then
    fail "SELFTEST teleport: the probe force-teleported the player to $P_DIM at $P_POS, expected it to stay in minecraft:overworld (the inverted assertion proves the arrival can fail) (selftest: must fail)"
fi
[ "$P_POS" = "203.5,102.0,12.5" ] \
    || fail "the cross-dimension arrival reads $P_DIM $P_POS, expected minecraft:the_end 203.5,102.0,12.5 (receiver x+.5/y+1/z+.5)"
echo "  arrived $P_DIM $P_POS (SELFTEST_AT=teleport inverts here)"

echo "== PB10: same-dimension force-teleport arrives at the receiver column =="
ctl command "execute in minecraft:the_end run tp @s 200.5 101 8.5" >/dev/null
ctl wait 8 >/dev/null
BEFORE_DIM=$(player_dim); BEFORE_POS=$(player_raw)
probe_teleport_read
case "$REPLY" in *"fired dim=minecraft:the_end target=[203.5, 102.5, 12.5]"*) ;; *) fail "the same-dimension trigger did not read fired dim=minecraft:the_end target=[203.5, 102.5, 12.5]: $REPLY";; esac
ARRIVED=0
for _ in $(seq 1 25); do
    ctl wait 4 >/dev/null
    if [ "$(player_raw)" = "203.5,102.0,12.5" ]; then ARRIVED=1; break; fi
done
P_DIM=$(player_dim); P_POS=$(player_raw)
[ "$ARRIVED" = 1 ] \
    || fail "the same-dimension arrival never settled at the receiver column (dimension=$P_DIM position=$P_POS, before $BEFORE_DIM $BEFORE_POS)"
echo "  same-dimension arrival settled $P_DIM $P_POS (fired y+1.5, standing on the receiver top)"

echo "== PB11: a warn snapshot is inert (receiver drained after probing) =="
ctl chat "/rftoolsutility energy $RX_X $RX_Y $RX_Z 0" >/dev/null
ctl wait 10 >/dev/null
PB11_OK=0
for attempt in 1 2 3; do
    use_on_block "$TX_X" "$TX_Y" "$TX_Z"
    probe_read
    if [ "$P_DEST" = "minecraft:the_end@[203, 101, 12]" ] && [ "$P_STATUS" = "warn" ]; then
        PB11_OK=1
        break
    fi
    echo "  warn re-probe attempt $attempt read dest=$P_DEST status=$P_STATUS, retrying" >&2
done
[ "$PB11_OK" = 1 ] \
    || fail "the warn re-probe reads dest=$P_DEST status=$P_STATUS, expected minecraft:the_end@[203, 101, 12]/warn: $REPLY"
ctl command "execute in minecraft:the_end run tp @s 200.5 101 0.5" >/dev/null
ctl wait 8 >/dev/null
BEFORE_DIM=$(player_dim); BEFORE_POS=$(player_raw)
probe_teleport_read
case "$REPLY" in *"inert reason=not-ready"*) ;; *) fail "the warn trigger did not read inert not-ready: $REPLY";; esac
ctl wait 10 >/dev/null
AFTER_DIM=$(player_dim); AFTER_POS=$(player_raw)
[ "$AFTER_DIM" = "$BEFORE_DIM" ] && [ "$AFTER_POS" = "$BEFORE_POS" ] \
    || fail "the warn trigger moved the player: before $BEFORE_DIM $BEFORE_POS, after $AFTER_DIM $AFTER_POS"
echo "  warn inert at $AFTER_DIM $AFTER_POS"

# ---- slice 46: the syringe module grid craft (SyringeBasedRecipe) ----------
# Upstream: a shaped pattern whose syringe cell must hold that mob's syringe
# at percent >= 100 (SyringeBasedRecipe.java:62-80), one of each cell
# consumed. This port drives the same engine path (recipe_for matches +
# assemble) by `/rftoolsutility module-craft <result>` from the inventory.
# Syringe stacks are doctored gives carrying the syringe_data component
# (the slice-2 tank-M precedent); every percent below is read back parsed.

inv_count() { ctl inventory | jq --arg i "$1" '[.hotbar[], .main[] | select(.item == $i)] | map(.count // 1) | add // 0'; }

SY_NONCE=0
syringe_read() {
    SY_NONCE=$((SY_NONCE + 1))
    ctl chat "/rftoolsutility syringe $SY_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$SY_NONCE" || true)
    [ -n "$REPLY" ] || fail "no syringe reply for nonce $SY_NONCE"
    echo "  $REPLY" >&2
    S_MOB=$(echo "$REPLY" | sed -n 's/.*mob=\([^ ]*\).*/\1/p')
    S_PCT=$(echo "$REPLY" | sed -n 's/.*percent=\([^ ]*\).*/\1/p')
    [ -n "$S_MOB" ] && [ -n "$S_PCT" ] || fail "the syringe line did not parse: $REPLY"
}

# Move the (possibly component-carrying) syringe stack into the hotbar with
# the game's own `item … from` copy (the e2e.sh hold_carried precedent), then
# select it by item id — a plain `hold` would replace it with a fresh stack.
hold_syringe() {
    local slot
    if ! ctl inventory | jq -e '[.hotbar[] | select(.item == "rftoolsutility:syringe")] | length >= 1' >/dev/null 2>&1; then
        slot=$(ctl inventory | jq -r '[.hotbar[], .main[] | select(.item == "rftoolsutility:syringe")][0].slot // empty')
        [ -n "$slot" ] || fail "the syringe is in no inventory slot: $(ctl inventory | jq -c '{hotbar,main}')"
        ctl command "item replace entity @s hotbar.8 with minecraft:air" >/dev/null
        ctl wait 4 >/dev/null
        ctl command "item replace entity @s hotbar.8 from entity @s container.$slot" >/dev/null
        ctl wait 6 >/dev/null
    fi
    ctl select rftoolsutility:syringe >/dev/null
    ctl wait 4 >/dev/null
}

MC_NONCE=0
module_craft_read() { # module_craft_read RESULT_ID
    MC_NONCE=$((MC_NONCE + 1))
    ctl chat "/rftoolsutility module-craft $1 $MC_NONCE" >/dev/null
    ctl wait 6 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$MC_NONCE" || true)
    [ -n "$REPLY" ] || fail "no module-craft reply for nonce $MC_NONCE"
    echo "  $REPLY" >&2
}

echo "== MC0/MC1: a full witch syringe crafts regeneration_module, consuming the grid =="
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
ctl give rftoolsutility:module_template 1 >/dev/null
ctl give minecraft:golden_apple 7 >/dev/null
ctl command "give @s rftoolsutility:syringe[rftoolsutility:syringe_data={mob:\"minecraft:witch\",level:10}]" >/dev/null
ctl wait 6 >/dev/null
hold_syringe
ctl wait 6 >/dev/null
syringe_read
[ "$S_MOB" = "minecraft:witch" ] && [ "$S_PCT" = "100" ] \
    || fail "the doctored full syringe reads mob=$S_MOB percent=$S_PCT, expected minecraft:witch/100: $REPLY"
[ "$(inv_count minecraft:golden_apple)" = "7" ] \
    || fail "setup: golden_apple count is $(inv_count minecraft:golden_apple), expected 7: $(ctl inventory | jq -c '{hotbar,main}')"
[ "$(inv_count rftoolsutility:module_template)" = "1" ] \
    || fail "setup: module_template count is $(inv_count rftoolsutility:module_template), expected 1: $(ctl inventory | jq -c '{hotbar,main}')"
module_craft_read "rftoolsutility:regeneration_module"
case "$REPLY" in *"crafted result=rftoolsutility:regeneration_modulex1 mob=minecraft:witch percent=100"*) ;; *) fail "the full-syringe craft did not read crafted: $REPLY";; esac
ctl wait 6 >/dev/null
M_COUNT=$(inv_count rftoolsutility:regeneration_module)
G_COUNT=$(inv_count minecraft:golden_apple)
T_COUNT=$(inv_count rftoolsutility:module_template)
S_COUNT=$(inv_count rftoolsutility:syringe)
if selftest_at craft; then
    fail "SELFTEST craft: module-craft produced regeneration_module x$M_COUNT (golden=$G_COUNT template=$T_COUNT syringe=$S_COUNT), expected a refusal (the inverted assertion proves the craft can fail) (selftest: must fail)"
fi
[ "$M_COUNT" = "1" ] && [ "$G_COUNT" = "0" ] && [ "$T_COUNT" = "0" ] && [ "$S_COUNT" = "0" ] \
    || fail "after the craft: module=$M_COUNT golden=$G_COUNT template=$T_COUNT syringe=$S_COUNT, expected 1/0/0/0 (one of each cell consumed): $(ctl inventory | jq -c '{hotbar,main}')"
echo "  crafted: module=$M_COUNT golden=$G_COUNT template=$T_COUNT syringe=$S_COUNT"

echo "== MC2: a below-100 syringe is refused with nothing consumed =="
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
ctl give rftoolsutility:module_template 1 >/dev/null
ctl give minecraft:golden_apple 7 >/dev/null
ctl command "give @s rftoolsutility:syringe[rftoolsutility:syringe_data={mob:\"minecraft:witch\",level:5}]" >/dev/null
ctl wait 6 >/dev/null
hold_syringe
ctl wait 6 >/dev/null
syringe_read
[ "$S_MOB" = "minecraft:witch" ] && [ "$S_PCT" = "50" ] \
    || fail "the half syringe reads mob=$S_MOB percent=$S_PCT, expected minecraft:witch/50: $REPLY"
module_craft_read "rftoolsutility:regeneration_module"
case "$REPLY" in *"inert reason=syringe-low percent=50"*) ;; *) fail "the below-100 craft did not read inert syringe-low percent=50: $REPLY";; esac
ctl wait 6 >/dev/null
[ "$(inv_count rftoolsutility:syringe)" = "1" ] \
    && [ "$(inv_count minecraft:golden_apple)" = "7" ] \
    && [ "$(inv_count rftoolsutility:module_template)" = "1" ] \
    && [ "$(inv_count rftoolsutility:regeneration_module)" = "0" ] \
    || fail "the refused craft consumed something: syringe=$(inv_count rftoolsutility:syringe) golden=$(inv_count minecraft:golden_apple) template=$(inv_count rftoolsutility:module_template) module=$(inv_count rftoolsutility:regeneration_module): $(ctl inventory | jq -c '{hotbar,main}')"
syringe_read
[ "$S_PCT" = "50" ] || fail "after the refusal the syringe reads percent=$S_PCT, expected 50 (unconsumed): $REPLY"
echo "  below-100 refused, syringe still percent=$S_PCT"

echo "== MC3: a wrong-mob syringe is refused with nothing consumed =="
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
ctl give rftoolsutility:module_template 1 >/dev/null
ctl give minecraft:golden_apple 7 >/dev/null
ctl command "give @s rftoolsutility:syringe[rftoolsutility:syringe_data={mob:\"minecraft:cow\",level:10}]" >/dev/null
ctl wait 6 >/dev/null
hold_syringe
ctl wait 6 >/dev/null
syringe_read
[ "$S_MOB" = "minecraft:cow" ] && [ "$S_PCT" = "100" ] \
    || fail "the cow syringe reads mob=$S_MOB percent=$S_PCT, expected minecraft:cow/100: $REPLY"
module_craft_read "rftoolsutility:regeneration_module"
case "$REPLY" in *"inert reason=syringe-mob mob=minecraft:cow"*) ;; *) fail "the wrong-mob craft did not read inert syringe-mob mob=minecraft:cow: $REPLY";; esac
ctl wait 6 >/dev/null
[ "$(inv_count rftoolsutility:syringe)" = "1" ] \
    && [ "$(inv_count rftoolsutility:regeneration_module)" = "0" ] \
    || fail "the wrong-mob refusal consumed something: syringe=$(inv_count rftoolsutility:syringe) module=$(inv_count rftoolsutility:regeneration_module): $(ctl inventory | jq -c '{hotbar,main}')"
echo "  wrong-mob refused, syringe unconsumed"

echo "== MC4: an unknown module result is refused =="
module_craft_read "rftoolsutility:not_a_module"
case "$REPLY" in *"inert reason=no-recipe"*) ;; *) fail "the unknown module did not read inert no-recipe: $REPLY";; esac
echo "  unknown module refused"

# ---- slice 47: the screen + text module (parsed state subset) --------------
# Upstream: a screen block whose eleven module slots hold modules
# (ScreenContainer SCREEN_MODULES=11); the text module is a record
# (line, color, align, large). This port writes slots by harness command
# (the GUI's equivalent, buffer precedent) and reads them back parsed;
# flush face rendering has no exact pin surface (billboard world text only),
# so no rendered claim is made here. Headless parsed readout only.

SCREEN_BLOCK=rftoolsutility:screen
SC_X=203; SC_Y=101; SC_Z=16
SC_NONCE=100

screen_read() { # screen_read [extra args...] — /rftoolsutility screen <pos> [nonce]
    SC_NONCE=$((SC_NONCE + 1))
    ctl chat "/rftoolsutility screen $SC_X $SC_Y $SC_Z $SC_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$SC_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen reply for nonce $SC_NONCE"
    echo "  $REPLY" >&2
}

screen_set_read() { # screen_set_read SLOT KIND TEXT
    SC_NONCE=$((SC_NONCE + 1))
    ctl chat "/rftoolsutility screen-set $SC_X $SC_Y $SC_Z $1 $2 $3 $SC_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$SC_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-set reply for nonce $SC_NONCE"
    echo "  $REPLY" >&2
}

echo "== SC0: a screen placed from its item reads modules=0 =="
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
place_block "$SCREEN_BLOCK" "$SC_X" "$SC_Y" "$SC_Z"
ctl command "gamemode survival" >/dev/null
ctl wait 6 >/dev/null
screen_read
case "$REPLY" in *"screen at [203, 101, 16]: modules=0"*) ;; *) fail "a fresh screen did not read modules=0: $REPLY";; esac
echo "  fresh screen reads modules=0"

echo "== SC1: screen-set writes a text module, readout parses the exact line =="
screen_set_read 0 text HelloScreen
case "$REPLY" in *'[0]=text:"HelloScreen" color=ffffff align=left large=false'*) ;; *) fail "the screen-set reply did not parse the written module: $REPLY";; esac
screen_read
case "$REPLY" in *'modules=1 powered=false [0]=text:"HelloScreen" color=ffffff align=left large=false'*) ;; *) fail "the screen readout did not parse the written module: $REPLY";; esac
if selftest_at screen; then
    fail "SELFTEST screen: the screen reads modules=1 with [0]=text:\"HelloScreen\" (observed: $REPLY), expected modules=0 (the inverted assertion proves the write can fail) (selftest: must fail)"
fi
echo "  written and read back exact"

echo "== SC2: an unknown module kind is refused, state unchanged =="
screen_set_read 0 counter Noon
case "$REPLY" in *"screen-set refused: unknown module counter"*) ;; *) fail "the unknown module did not read refused: $REPLY";; esac
screen_read
case "$REPLY" in *'modules=1 powered=false [0]=text:"HelloScreen"'*) ;; *) fail "the refused write changed the screen: $REPLY";; esac
echo "  unknown module refused, line intact"

echo "== SC3: a slot past the eleven is refused, state unchanged =="
screen_set_read 11 text HelloScreen
case "$REPLY" in *"screen-set refused: slot 11 is outside the screen's 11 module slots"*) ;; *) fail "the out-of-range slot did not read refused: $REPLY";; esac
screen_read
case "$REPLY" in *'modules=1 powered=false [0]=text:"HelloScreen"'*) ;; *) fail "the refused slot write changed the screen: $REPLY";; esac
echo "  slot 11 refused, line intact"

# ---- slice 48: the screen controller (60,000 FE, 20-tick power pass) -------
# Upstream: the controller scans for screens within 32 blocks, then every
# 20 ticks powers each linked screen whose modules' cost x20 fits the
# remaining energy (ScreenControllerTileEntity.tickServer). The text
# module's cost is its config default 0 (textRFPerTick), so a powered text
# screen draws exactly nothing while powered=true. Linking here is by
# explicit command (the beamer-link precedent; scan-all not ported).

CTRL_BLOCK=rftoolsutility:screen_controller
CT_X=200; CT_Y=101; CT_Z=16
CC_NONCE=200

controller_read() {
    CC_NONCE=$((CC_NONCE + 1))
    ctl chat "/rftoolsutility screen-controller $CT_X $CT_Y $CT_Z $CC_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$CC_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-controller reply for nonce $CC_NONCE"
    echo "  $REPLY" >&2
}

screen_link_read() { # screen_link_read SCREEN_X SCREEN_Y SCREEN_Z
    CC_NONCE=$((CC_NONCE + 1))
    ctl chat "/rftoolsutility screen-link $CT_X $CT_Y $CT_Z $1 $2 $3 $CC_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$CC_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-link reply for nonce $CC_NONCE"
    echo "  $REPLY" >&2
}

echo "== CC0: a controller placed from its item reads energy=0/60000 screens=0 =="
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
place_block "$CTRL_BLOCK" "$CT_X" "$CT_Y" "$CT_Z"
ctl command "gamemode survival" >/dev/null
ctl wait 6 >/dev/null
controller_read
case "$REPLY" in *"energy=0/60000 screens=0"*) ;; *) fail "a fresh controller did not read energy=0/60000 screens=0: $REPLY";; esac
screen_read
case "$REPLY" in *'powered=false'*) ;; *) fail "the unlinked screen did not read powered=false: $REPLY";; esac
echo "  fresh controller empty; screen unpowered"

echo "== CC1: link the screen by command, charge the controller exact =="
screen_link_read "$SC_X" "$SC_Y" "$SC_Z"
case "$REPLY" in *"linked [203, 101, 16] screens=1"*) ;; *) fail "the link did not read linked screens=1: $REPLY";; esac
controller_read
case "$REPLY" in *"screens=1 [203, 101, 16]"*) ;; *) fail "the controller readout did not parse the linked screen: $REPLY";; esac
ctl chat "/rftoolsutility energy $CT_X $CT_Y $CT_Z 5000" >/dev/null
ctl wait 6 >/dev/null
controller_read
case "$REPLY" in *"energy=5000/60000"*) ;; *) fail "the charged controller did not read energy=5000/60000: $REPLY";; esac
echo "  linked and charged 5000/60000"

echo "== CC2: powered pass: line parses exact, energy falls by text cost x ticks (0) =="
ctl wait 60 >/dev/null
controller_read
case "$REPLY" in *"energy=5000/60000"*) ;; *) fail "after >=3 power passes the controller reads $REPLY, expected energy=5000/60000 (text cost 0 x 20 per pass)";; esac
screen_read
case "$REPLY" in *'modules=1 powered=true [0]=text:"HelloScreen"'*) ;; *) fail "the linked screen did not read powered=true with its line: $REPLY";; esac
if selftest_at controller; then
    fail "SELFTEST controller: the screen reads powered=true with its line and the controller still holds 5000/60000 (observed: $REPLY), expected unpowered/empty (the inverted assertion proves the pass can fail) (selftest: must fail)"
fi
echo "  pass powered the screen; energy unchanged at the text cost of 0"

echo "== CC3: detach (link to self) unpowers the screen, nothing drawn =="
screen_link_read "$CT_X" "$CT_Y" "$CT_Z"
case "$REPLY" in *"detached all screens"*) ;; *) fail "the detach did not read detached: $REPLY";; esac
ctl wait 45 >/dev/null
screen_read
case "$REPLY" in *'modules=1 powered=false [0]=text:"HelloScreen"'*) ;; *) fail "the detached screen did not read powered=false with its line: $REPLY";; esac
controller_read
case "$REPLY" in *"energy=5000/60000 screens=0"*) ;; *) fail "after detach the controller did not read energy=5000/60000 screens=0: $REPLY";; esac
echo "  detached: screen unpowered, controller still 5000/60000"

echo "== CC4: unknown link targets and positions are refused =="
screen_link_read 203 101 20
case "$REPLY" in *"refused: [203, 101, 20] is not a screen"*) ;; *) fail "the empty-pos link did not read refused not-a-screen: $REPLY";; esac
CC_NONCE=$((CC_NONCE + 1))
ctl chat "/rftoolsutility screen-controller 190 101 16 $CC_NONCE" >/dev/null
# The no-controller refusal is the plain feedback line (no nonce suffix, the
# sensor/analyzer precedent), so match the text itself, with retries while
# the reply lands.
REPLY=""
for _ in 1 2 3; do
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 "No screen controller there." || true)
    [ -n "$REPLY" ] && break
done
[ -n "$REPLY" ] || fail "the unknown controller pos did not read refused (no reply captured)"
echo "  unknown targets refused"

# ---- slice 49: the screen hitblock (attack forwarding) ---------------------
# Upstream: the hitblock stores dx/dy/dz to its screen and its attack
# forwards the hit there (ScreenHitBlock.java:55-79). This port forwards
# {from, face, count} into the screen's saved record — the pin's left-click
# event carries no fractional location (recorded sub-block). Attacks are
# ctl swings at the aimed face; the dig is cancelled server-side.

HITBLOCK=rftoolsutility:screen_hitblock
HB_X=203; HB_Y=101; HB_Z=18
HB_NONCE=300

hitblock_read() {
    HB_NONCE=$((HB_NONCE + 1))
    ctl chat "/rftoolsutility hitblock $HB_X $HB_Y $HB_Z $HB_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$HB_NONCE" || true)
    [ -n "$REPLY" ] || fail "no hitblock reply for nonce $HB_NONCE"
    echo "  $REPLY" >&2
}

hitblock_link_read() { # hitblock_link_read SCREEN_X SCREEN_Y SCREEN_Z
    HB_NONCE=$((HB_NONCE + 1))
    ctl chat "/rftoolsutility hitblock-link $HB_X $HB_Y $HB_Z $1 $2 $3 $HB_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$HB_NONCE" || true)
    [ -n "$REPLY" ] || fail "no hitblock-link reply for nonce $HB_NONCE"
    echo "  $REPLY" >&2
}

attack_hitblock() {
    ctl command "execute in minecraft:the_end run tp @s 201.5 101 18.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$HB_X" "$HB_Y" "$HB_Z" west >/dev/null
    ctl wait 3 >/dev/null
    ctl attack >/dev/null 2>&1 || true
    ctl wait 8 >/dev/null
}

echo "== HB0: a hitblock placed from its item reads dx=0 dy=0 dz=0 hits=0 =="
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
place_block "$HITBLOCK" "$HB_X" "$HB_Y" "$HB_Z"
ctl command "gamemode survival" >/dev/null
ctl wait 6 >/dev/null
hitblock_read
case "$REPLY" in *"dx=0 dy=0 dz=0 hits=0"*) ;; *) fail "a fresh hitblock did not read dx=0 dy=0 dz=0 hits=0: $REPLY";; esac
echo "  fresh hitblock unlinked at zero offset"

echo "== HB1: an unlinked attack forwards nothing to the screen =="
attack_hitblock
hitblock_read
case "$REPLY" in *"hits=1"*) ;; *) fail "the unlinked attack did not count on the hitblock: $REPLY";; esac
screen_read
case "$REPLY" in *"lasthit="*) fail "the unlinked attack forwarded a hit to the screen: $REPLY";; *) ;; esac
echo "  unlinked attack counted locally, screen untouched"

echo "== HB2: link the hitblock to the screen (dx=0 dy=0 dz=-2) =="
hitblock_link_read "$SC_X" "$SC_Y" "$SC_Z"
case "$REPLY" in *"linked [203, 101, 16] dx=0 dy=0 dz=-2"*) ;; *) fail "the link did not read linked dx=0 dy=0 dz=-2: $REPLY";; esac
hitblock_read
case "$REPLY" in *"dx=0 dy=0 dz=-2 hits=1"*) ;; *) fail "the linked hitblock did not read its offset: $REPLY";; esac
echo "  linked at offset 0,0,-2"

echo "== HB3: linked attacks forward {from, face, count} to the screen =="
attack_hitblock
attack_hitblock
screen_read
case "$REPLY" in *'lasthit=[203, 101, 18]@[-1, 0, 0] count=2'*) ;; *) fail "the screen did not read the forwarded lasthit count=2 face=[-1, 0, 0]: $REPLY";; esac
if selftest_at hitblock; then
    fail "SELFTEST hitblock: the screen reads lasthit=[203, 101, 18]@[-1, 0, 0] count=2 (observed: $REPLY), expected no forwarded hit (the inverted assertion proves the forwarding can fail) (selftest: must fail)"
fi
hitblock_read
case "$REPLY" in *"hits=3"*) ;; *) fail "the hitblock did not count all three attacks: $REPLY";; esac
echo "  two linked attacks forwarded exact, hitblock hits=3"

echo "== HB4: unknown link targets and positions are refused =="
hitblock_link_read 190 101 16
case "$REPLY" in *"refused: [190, 101, 16] is not a screen"*) ;; *) fail "the empty-pos link did not read refused not-a-screen: $REPLY";; esac
HB_NONCE=$((HB_NONCE + 1))
ctl chat "/rftoolsutility hitblock 190 101 16 $HB_NONCE" >/dev/null
REPLY=""
for _ in 1 2 3; do
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 "No hitblock there." || true)
    [ -n "$REPLY" ] && break
done
[ -n "$REPLY" ] || fail "the unknown hitblock pos did not read refused (no reply captured)"
echo "  unknown targets refused"

# ---- slice 50: the tablet screen + screen link (reference on the stack) ----
# Upstream: ScreenLinkItem.useOn stores the clicked screen's position on
# the link item's component (any other block clears it); the tablet holds
# such link items and opens the referenced screen. This port carries the
# reference on the held tablet/link stack and reads it back parsed
# (pos + the screen's first text line); the remote GUI is not ported.

TB_NONCE=400
tablet_read() {
    TB_NONCE=$((TB_NONCE + 1))
    ctl chat "/rftoolsutility tablet $TB_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$TB_NONCE" || true)
    [ -n "$REPLY" ] || fail "no tablet reply for nonce $TB_NONCE"
    echo "  $REPLY" >&2
}

tablet_link_read() { # tablet_link_read X Y Z
    TB_NONCE=$((TB_NONCE + 1))
    ctl chat "/rftoolsutility tablet-link $1 $2 $3 $TB_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$TB_NONCE" || true)
    [ -n "$REPLY" ] || fail "no tablet-link reply for nonce $TB_NONCE"
    echo "  $REPLY" >&2
}

echo "== TB0: a fresh tablet reads screen=none =="
ctl give rftoolsutility:tablet_screen 1 >/dev/null
ctl wait 6 >/dev/null
hold "rftoolsutility:tablet_screen"
ctl wait 6 >/dev/null
tablet_read
case "$REPLY" in *"tablet screen=none"*) ;; *) fail "a fresh tablet did not read screen=none: $REPLY";; esac
echo "  fresh tablet unlinked"

echo "== TB1: tablet-link to an empty pos is refused, still none =="
tablet_link_read 190 101 16
case "$REPLY" in *"inert reason=not-a-screen pos=[190, 101, 16]"*) ;; *) fail "the empty-pos link did not read inert not-a-screen: $REPLY";; esac
tablet_read
case "$REPLY" in *"tablet screen=none"*) ;; *) fail "the refused link changed the tablet: $REPLY";; esac
echo "  unknown pos refused, tablet still none"

echo "== TB2: link by command; tablet readout parses referenced pos + exact line =="
tablet_link_read "$SC_X" "$SC_Y" "$SC_Z"
case "$REPLY" in *'screen=minecraft:the_end@[203, 101, 16] line=HelloScreen'*) ;; *) fail "the tablet-link reply did not parse the linked screen+line: $REPLY";; esac
tablet_read
case "$REPLY" in *'tablet screen=minecraft:the_end@[203, 101, 16] line=HelloScreen'*) ;; *) fail "the tablet readout did not parse the referenced screen+line: $REPLY";; esac
if selftest_at tablet; then
    fail "SELFTEST tablet: the tablet reads screen=minecraft:the_end@[203, 101, 16] line=HelloScreen (observed: $REPLY), expected screen=none (the inverted assertion proves the link can fail) (selftest: must fail)"
fi
echo "  linked by command; pos + line parse exact"

echo "== TB3: clicking the screen with the link item stores the same reference =="
ctl give rftoolsutility:screen_link 1 >/dev/null
ctl wait 6 >/dev/null
hold "rftoolsutility:screen_link"
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_end run tp @s 201.5 101 16.5" >/dev/null
ctl wait 8 >/dev/null
ctl look-at-block "$SC_X" "$SC_Y" "$SC_Z" west >/dev/null
ctl wait 3 >/dev/null
ctl interact "$SC_X" "$SC_Y" "$SC_Z" west >/dev/null 2>&1 || true
ctl wait 8 >/dev/null
tablet_read
case "$REPLY" in *'tablet screen=minecraft:the_end@[203, 101, 16] line=HelloScreen'*) ;; *) fail "the clicked link item did not read the referenced screen+line: $REPLY";; esac
echo "  click-linked reference parses exact"

echo "== TB4: clicking a non-screen clears the link item's reference =="
use_on_block 203 101 7
ctl wait 8 >/dev/null
tablet_read
case "$REPLY" in *"tablet screen=none"*) ;; *) fail "the stone click did not clear the link reference: $REPLY";; esac
echo "  non-screen click cleared the reference"

# ---- slice 51: the redstone screen module (parsed channel value) -----------
# Upstream: RedstoneScreenModule.getData reads the referenced channel's value
# from the world-saved RedstoneChannels table (channel != -1; :174-190) and
# the client renders the exact value in analog mode or the yes/no text
# digitally (RedstoneClientScreenModule.render:44-60). This port carries the
# channel + analog mode on the screen's module slot and resolves the value
# from the same table slice 18 proved; the renderer is not ported. The
# transmitter leg reuses slice 18's proven input-side write: a vanilla
# redstone block beside its input face drives the channel.

RS_TX_X=201; RS_TX_Y=101; RS_TX_Z=4
RS_IN_X=201; RS_IN_Y=101; RS_IN_Z=3
RS_CHANNEL=30
RS_NONCE=500

redstone_module_set() { # redstone_module_set SLOT CHANNEL ANALOG
    RS_NONCE=$((RS_NONCE + 1))
    ctl chat "/rftoolsutility screen-redstone $SC_X $SC_Y $SC_Z $1 $2 $3 $RS_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$RS_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-redstone reply for nonce $RS_NONCE"
    echo "  $REPLY" >&2
}

echo "== RS0: a redstone-fed channel reads exact in a digital screen module =="
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
place_block "rftoolsutility:redstone_transmitter" "$RS_TX_X" "$RS_TX_Y" "$RS_TX_Z"
ctl command "execute in minecraft:the_end run setblock $RS_IN_X $RS_IN_Y $RS_IN_Z minecraft:redstone_block" >/dev/null
ctl chat "/rftoolsutility redstone-set $RS_TX_X $RS_TX_Y $RS_TX_Z $RS_CHANNEL false north" >/dev/null
ctl wait 8 >/dev/null
redstone_module_set 1 "$RS_CHANNEL" false
case "$REPLY" in *"[1]=redstone:channel=$RS_CHANNEL value=15 analog=false text=on"*) ;; *) fail "the fed redstone module did not read value=15 text=on: $REPLY";; esac
if selftest_at screen_redstone; then
    fail "SELFTEST screen_redstone: the screen reads [1]=redstone:channel=$RS_CHANNEL value=15 text=on (observed: $REPLY), expected the channel to read empty (the inverted assertion proves the channel read can fail) (selftest: must fail)"
fi
echo "  channel $RS_CHANNEL reads 15, digital text on"

echo "== RS1: removing the source drains the channel, text flips to off =="
ctl command "execute in minecraft:the_end run setblock $RS_IN_X $RS_IN_Y $RS_IN_Z minecraft:air" >/dev/null
ctl wait 30 >/dev/null
screen_read
case "$REPLY" in *"[1]=redstone:channel=$RS_CHANNEL value=0 analog=false text=off"*) ;; *) fail "the drained redstone module did not read value=0 text=off: $REPLY";; esac
echo "  channel $RS_CHANNEL reads 0, digital text off"

echo "== RS2: a fed channel reads its exact number in an analog module =="
ctl command "execute in minecraft:the_end run setblock $RS_IN_X $RS_IN_Y $RS_IN_Z minecraft:redstone_block" >/dev/null
ctl wait 30 >/dev/null
redstone_module_set 2 "$RS_CHANNEL" true
case "$REPLY" in *"[2]=redstone:channel=$RS_CHANNEL value=15 analog=true text=15"*) ;; *) fail "the analog redstone module did not read value=15 text=15: $REPLY";; esac
echo "  analog module reads 15 as a number"

echo "== RS3: an unknown channel reads as a fresh 0 channel; channel -1 is refused =="
redstone_module_set 3 99 false
case "$REPLY" in *"[3]=redstone:channel=99 value=0 analog=false text=off"*) ;; *) fail "an unknown channel did not read as a fresh 0 channel: $REPLY";; esac
redstone_module_set 3 -1 false
case "$REPLY" in *"screen-redstone refused: channel -1 is the block-monitor mode, not ported"*) ;; *) fail "channel -1 was not refused: $REPLY";; esac
screen_read
case "$REPLY" in *"[3]=redstone:channel=99"*) ;; *) fail "the refused write changed slot 3: $REPLY";; esac
echo "  unknown channel reads 0; -1 refused unchanged"

# ---- slice 65: the redstone module's block-monitor mode (channel -1) -------
# Upstream: RedstoneScreenModule.getData:178-189 - an active module whose
# channel is -1 resolves its GlobalPos level and reads
# world.getSignal(pos.relative(side), side.getOpposite()), the strength the
# block beside the target puts out toward the module's side; validate:201-223
# makes it active only in the screen's dimension and within 64 blocks per
# axis. This port writes the mode with its target + side
# (screen-redstone-monitor) and resolves the same LevelRef::signal read.

RSM_TX=203; RSM_TY=101; RSM_TZ=10
RSM_NONCE=600

redstone_monitor_set() { # redstone_monitor_set SLOT SIDE ANALOG
    RSM_NONCE=$((RSM_NONCE + 1))
    ctl chat "/rftoolsutility screen-redstone-monitor $SC_X $SC_Y $SC_Z $1 $RSM_TX $RSM_TY $RSM_TZ $2 $3 $RSM_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$RSM_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-redstone-monitor reply for nonce $RSM_NONCE"
    echo "  $REPLY" >&2
}

echo "== RS4: a block-monitor module reads the signal of the block on its side =="
ctl command "execute in minecraft:the_end run setblock $RSM_TX $RSM_TY $RSM_TZ minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run setblock $((RSM_TX - 1)) $RSM_TY $RSM_TZ minecraft:redstone_block" >/dev/null
ctl command "execute in minecraft:the_end run setblock $((RSM_TX + 1)) $RSM_TY $RSM_TZ minecraft:air" >/dev/null
redstone_monitor_set 4 west false
case "$REPLY" in
    *"[4]=redstone:channel=-1 target=$RSM_TX,$RSM_TY,$RSM_TZ side=west active=true value=15 analog=false text=on"*) ;;
    *) fail "the west monitor did not read 15 from the redstone block: $REPLY" ;;
esac
if selftest_at screen_redstone_monitor; then
    fail "SELFTEST screen_redstone_monitor: the monitor reads value=15 through its west side (observed: $REPLY), expected no signal (the inverted assertion proves the monitor read can fail) (selftest: must fail)"
fi
echo "  west side reads 15"

echo "== RS5: the opposite side reads 0 (the differential) =="
redstone_monitor_set 5 east false
case "$REPLY" in
    *"[5]=redstone:channel=-1 target=$RSM_TX,$RSM_TY,$RSM_TZ side=east active=true value=0 analog=false text=off"*) ;;
    *) fail "the east monitor did not read 0 beside air: $REPLY" ;;
esac
echo "  east side reads 0"

echo "== RS6: analog mode prints the exact number =="
redstone_monitor_set 6 west true
case "$REPLY" in
    *"[6]=redstone:channel=-1 target=$RSM_TX,$RSM_TY,$RSM_TZ side=west active=true value=15 analog=true text=15"*) ;;
    *) fail "the analog monitor did not read 15 as a number: $REPLY" ;;
esac
echo "  analog reads 15"

echo "== RS7: a target beyond 64 blocks is inactive =="
RSM_TZ=90
redstone_monitor_set 7 west false
case "$REPLY" in
    *"[7]=redstone:channel=-1 target=$RSM_TX,$RSM_TY,90 side=west active=false value=0 analog=false text=off"*) ;;
    *) fail "the far monitor was not inactive: $REPLY" ;;
esac
RSM_TZ=10
echo "  far target inactive, value 0"

echo "== RS8: removing the source drains the stored monitor to 0 =="
ctl command "execute in minecraft:the_end run setblock $((RSM_TX - 1)) $RSM_TY $RSM_TZ minecraft:air" >/dev/null
ctl wait 8 >/dev/null
screen_read
case "$REPLY" in
    *"[4]=redstone:channel=-1 target=$RSM_TX,$RSM_TY,$RSM_TZ side=west active=true value=0 analog=false text=off"*) ;;
    *) fail "the monitor did not drain to 0 after the source was removed: $REPLY" ;;
esac
# Restore the anchor block: the inventory family later places at [204, 101, 10]
# from [202.5, 101, 10.5], and a solid [203, 101, 10] would block that ray.
ctl command "execute in minecraft:the_end run setblock $RSM_TX $RSM_TY $RSM_TZ minecraft:air" >/dev/null
echo "  source removed, stored monitor reads 0; anchor restored to air"

# ---- slice 52: the clock screen module (time of day) -----------------------
# Upstream: ClockScreenModule is a record (color, line, large) with no server
# data; ClockClientScreenModule.render derives HH:MM from the level clock
# ((t/1000+6)%24, (t%1000)*60/1000) and draws line + " " + time. This port
# resolves it from the level's day time (Level.getOverworldClockTime - the
# clock /time set moves; upstream read getGameTime, the elapsed-tick defect
# the notes record) and prints it parsed. The daylight cycle is frozen so the
# value read is exact, not a race with the ticking clock.
#
# The expectation is the vanilla marker itself, not `ctl state.day_time`: the
# module reads the shared Overworld clock, while `ctl state` reports the clock
# of the player's *current* level (the End here, whose own clock does not
# follow /time set in the Overworld). /time set day is 1000 ticks -> 07:00 and
# /time set midnight is 18000 -> 00:00, so the two exact reads are also the
# differential (a getGameTime read, or the End's clock, fails both).

CK_SLOT=5

echo "== CK0: a clock module reads the time of day (day) =="
ctl give rftoolsutility:clock_module 1 >/dev/null
ctl command "gamerule advance_time false" >/dev/null
ctl command "execute in minecraft:overworld run time set day" >/dev/null
ctl wait 6 >/dev/null
screen_set_read "$CK_SLOT" clock Noon
EXPECT=07:00
case "$REPLY" in *"[5]=clock:\"Noon\" time=$EXPECT"*) ;; *) fail "the clock module did not read time=$EXPECT after time set day: $REPLY";; esac
echo "  clock module reads Noon $EXPECT"

echo "== CK1: time set midnight moves it (the differential) =="
ctl command "execute in minecraft:overworld run time set midnight" >/dev/null
ctl wait 6 >/dev/null
screen_read
EXPECT=00:00
case "$REPLY" in *"[5]=clock:\"Noon\" time=$EXPECT"*) ;; *) fail "the clock module did not follow midnight to time=$EXPECT: $REPLY";; esac
if selftest_at screen_clock; then
    fail "SELFTEST screen_clock: the screen reads [5]=clock:\"Noon\" time=$EXPECT (observed: $REPLY), expected the clock to read empty (the inverted assertion proves the time read can fail) (selftest: must fail)"
fi
echo "  clock module follows midnight to $EXPECT (day read 07:00)"
ctl command "gamerule advance_time true" >/dev/null

echo "== CK2: an unknown module kind is still refused unchanged =="
# A colon is not allowed in Brigadier's unquoted word, so the text is plain
# (the unknown KIND is what this leg probes, not the text).
screen_set_read "$CK_SLOT" counter Noon
case "$REPLY" in *"screen-set refused: unknown module counter"*) ;; *) fail "the unknown module did not read refused: $REPLY";; esac
screen_read
case "$REPLY" in *"[5]=clock:\"Noon\""*) ;; *) fail "the refused write changed the clock slot: $REPLY";; esac
echo "  unknown module refused; the clock slot intact"

# ---- slice 53: the counter screen module (parsed counter value) -------------
# Upstream: CounterScreenModule is a record (GlobalPos pos, active, line,
# color, cntcolor, format, align, monitor); getData reads the referenced
# CounterTileEntity's current count when the module is active
# (CounterScreenModule.java:115-135), and validate marks it active only in the
# same dimension within 64 blocks per axis (:137-155). The client renders the
# line and the count, 0 when the data is null, or <invalid> for an unset
# position (CounterClientScreenModule.render:36-64). This port carries the
# target position + the line on the screen's module slot, resolves the count
# from the counter block's saved state, and prints it parsed; the renderer,
# the colors, the format, the align, the monitor and the plus variant are not
# ported. The counter block's input is a vanilla wall lever on its north face
# (the slice-14 counter leg's own proven pulse).

CN_BLOCK=rftoolsutility:counter
CN_X=204; CN_Y=101; CN_Z=14
CN_IN_X=204; CN_IN_Y=101; CN_IN_Z=13
CN_FAR_X=269
CN_NONCE=600

counter_module_set() { # counter_module_set SLOT TX TY TZ LINE
    CN_NONCE=$((CN_NONCE + 1))
    ctl chat "/rftoolsutility screen-counter $SC_X $SC_Y $SC_Z $1 $2 $3 $4 $5 $CN_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$CN_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-counter reply for nonce $CN_NONCE"
    echo "  $REPLY" >&2
}

counter_block_read() {
    CN_NONCE=$((CN_NONCE + 1))
    ctl chat "/rftoolsutility counter $CN_X $CN_Y $CN_Z $CN_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$CN_NONCE" || true)
    [ -n "$REPLY" ] || fail "no counter reply for nonce $CN_NONCE"
    echo "  $REPLY" >&2
}

counter_pulse() { # one clean rising edge of the lever on the counter's input face
    ctl command "execute in minecraft:the_end run setblock $CN_IN_X $CN_IN_Y $CN_IN_Z minecraft:lever[face=wall,facing=south,powered=true]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run setblock $CN_IN_X $CN_IN_Y $CN_IN_Z minecraft:lever[face=wall,facing=south,powered=false]" >/dev/null
    ctl wait 8 >/dev/null
}

echo "== CN0: a counter block counts two lever pulses to current=2 of limit 3 =="
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
place_block "$CN_BLOCK" "$CN_X" "$CN_Y" "$CN_Z"
ctl command "gamemode survival" >/dev/null
ctl wait 6 >/dev/null
ctl chat "/rftoolsutility counter-set $CN_X $CN_Y $CN_Z 3 north" >/dev/null
ctl wait 20 >/dev/null
counter_pulse
counter_pulse
counter_block_read
case "$REPLY" in *"limit=3 current=2 output=0"*) ;; *) fail "two pulses did not read limit=3 current=2 output=0: $REPLY";; esac
echo "  two pulses -> current=2"

echo "== CN1: the screen counter module reads its target's count =="
counter_module_set 6 "$CN_X" "$CN_Y" "$CN_Z" Count
case "$REPLY" in *'[6]=counter:"Count" target=204,101,14 active=true count=2'*) ;; *) fail "the counter module did not read count=2: $REPLY";; esac
if selftest_at screen_counter; then
    fail "SELFTEST screen_counter: the screen reads [6]=counter:\"Count\" target=204,101,14 active=true count=2 (observed: $REPLY), expected the counter to read 0 (the inverted assertion proves the count read can fail) (selftest: must fail)"
fi
echo "  module reads count=2"

echo "== CN2: a target beyond 64 blocks reads inactive with no count =="
counter_module_set 7 "$CN_FAR_X" "$CN_Y" "$CN_Z" Far
case "$REPLY" in *'[7]=counter:"Far" target=269,101,14 active=false count=0'*) ;; *) fail "the far target did not read active=false count=0: $REPLY";; esac
echo "  far target inactive, count 0"

echo "== CN3: a non-counter target reads 0 (upstream's null data renders 0) =="
counter_module_set 8 "$SC_X" "$SC_Y" "$SC_Z" NotCounter
case "$REPLY" in *'[8]=counter:"NotCounter" target=203,101,16 active=true count=0'*) ;; *) fail "the non-counter target did not read count=0: $REPLY";; esac
echo "  non-counter target reads 0"

echo "== CN4: the limit-th pulse resets the count (output latches 15) =="
counter_pulse
counter_block_read
case "$REPLY" in *"limit=3 current=0 output=15"*) ;; *) fail "the third pulse did not reset to current=0 output=15: $REPLY";; esac
screen_read
case "$REPLY" in *'[6]=counter:"Count" target=204,101,14 active=true count=0'*) ;; *) fail "the module did not follow the reset to count=0: $REPLY";; esac
echo "  third pulse reset the count to 0"

echo "== CN5: a slot past the eleven is refused, state unchanged =="
counter_module_set 11 "$CN_X" "$CN_Y" "$CN_Z" Over
case "$REPLY" in *"screen-counter refused: slot 11 is outside the screen's 11 module slots"*) ;; *) fail "the out-of-range slot did not read refused: $REPLY";; esac
screen_read
case "$REPLY" in *'[6]=counter:"Count"'*) ;; *) fail "the refused write changed slot 6: $REPLY";; esac
echo "  slot 11 refused, slot 6 intact"

# ---- slice 54: the energy screen module (parsed energy amount) --------------
# Upstream: EnergyBarScreenModule is a record (GlobalPos pos, Direction side,
# line, color, align, rfRenderer, monitor); getData checks
# EnergyTools.isEnergyTE(te, side) then reads getEnergyLevelMulti ->
# (energy, maxEnergy) (EnergyBarScreenModule.java:139-153), and validate marks
# it active only in the same dimension within 64 blocks per axis (:155-170).
# The client draws the bar and the formatted text, 0 when the data is null,
# <invalid> for an unset position (EnergyBarClientScreenModule.render:36-64,
# ScreenLevelHelper.render). This port carries the target position, the face
# and the line on the screen's module slot, resolves amount/capacity through
# the pin's ENERGY capability, and prints them parsed; the renderer, the
# colors, the format, the bar mode, the align, the monitor and the plus
# variant are not ported.

EN_BLOCK=rftoolsutility:energy_module
EN_NONCE=700
EN_SLOT=9

energy_module_set() { # energy_module_set SLOT TX TY TZ LINE SIDE
    EN_NONCE=$((EN_NONCE + 1))
    ctl chat "/rftoolsutility screen-energy $SC_X $SC_Y $SC_Z $1 $2 $3 $4 $5 $6 $EN_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$EN_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-energy reply for nonce $EN_NONCE"
    echo "  $REPLY" >&2
}

echo "== EN0: the energy module reads a charged controller's amount and capacity =="
ctl chat "/rftoolsutility energy $CT_X $CT_Y $CT_Z 5000" >/dev/null
ctl wait 6 >/dev/null
controller_read
case "$REPLY" in *"energy=5000/60000"*) ;; *) fail "the controller did not hold 5000/60000: $REPLY";; esac
energy_module_set $EN_SLOT "$CT_X" "$CT_Y" "$CT_Z" Power up
case "$REPLY" in *"[9]=energy:\"Power\" target=200,101,16 side=up active=true amount=5000 max=60000"*) ;; *) fail "the energy module did not read amount=5000 max=60000: $REPLY";; esac
if selftest_at screen_energy; then
    fail "SELFTEST screen_energy: the screen reads [9]=energy:\"Power\" target=200,101,16 side=up active=true amount=5000 max=60000 (observed: $REPLY), expected the energy module to read 0 (the inverted assertion proves the energy read can fail) (selftest: must fail)"
fi
echo "  module reads amount=5000 max=60000"

echo "== EN1: a drained controller reads its new amount (the differential) =="
ctl chat "/rftoolsutility energy $CT_X $CT_Y $CT_Z 2500" >/dev/null
ctl wait 6 >/dev/null
screen_read
case "$REPLY" in *"[9]=energy:\"Power\" target=200,101,16 side=up active=true amount=2500 max=60000"*) ;; *) fail "the module did not follow the drain to amount=2500: $REPLY";; esac
echo "  module follows the drain to amount=2500"

echo "== EN2: a target beyond 64 blocks reads inactive with no amount =="
energy_module_set 10 269 "$CT_Y" "$CT_Z" Far up
case "$REPLY" in *"[10]=energy:\"Far\" target=269,101,16 side=up active=false amount=0 max=0"*) ;; *) fail "the far target did not read active=false amount=0: $REPLY";; esac
echo "  far target inactive, amount 0"

echo "== EN3: a target without an energy capability reads 0 (upstream's null data) =="
energy_module_set 10 "$SC_X" "$SC_Y" "$SC_Z" NoEnergy up
case "$REPLY" in *"[10]=energy:\"NoEnergy\" target=203,101,16 side=up active=true amount=0 max=0"*) ;; *) fail "the non-energy target did not read amount=0: $REPLY";; esac
echo "  non-energy target reads 0"

echo "== EN4: a slot past the eleven is refused, state unchanged =="
energy_module_set 11 "$CT_X" "$CT_Y" "$CT_Z" Over up
case "$REPLY" in *"screen-energy refused: slot 11 is outside the screen's 11 module slots"*) ;; *) fail "the out-of-range slot did not read refused: $REPLY";; esac
screen_read
case "$REPLY" in *"[9]=energy:\"Power\""*) ;; *) fail "the refused write changed slot 9: $REPLY";; esac
echo "  slot 11 refused, slot 9 intact"

echo "== EN5: an unknown side is refused unchanged =="
EN_NONCE=$((EN_NONCE + 1))
ctl chat "/rftoolsutility screen-energy $SC_X $SC_Y $SC_Z $EN_SLOT $CT_X $CT_Y $CT_Z Power sideways $EN_NONCE" >/dev/null
REPLY=""
for _ in 1 2 3; do
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "unknown side" || true)
    [ -n "$REPLY" ] && break
done
case "$REPLY" in *"unknown side (down|up|north|south|west|east)."*) ;; *) fail "the unknown side did not read refused: $REPLY";; esac
screen_read
case "$REPLY" in *"[9]=energy:\"Power\" target=200,101,16 side=up"*) ;; *) fail "the refused side changed slot 9: $REPLY";; esac
echo "  unknown side refused, slot 9 intact"

# ---- slice 55: the fluid screen module (parsed tank amount) -----------------
# Upstream: FluidBarScreenModule is a record (GlobalPos pos, line, color,
# align, mbRenderer, monitor); getData resolves the fluid capability at the
# target with no side, reads tank 0's amount (when its fluid is not empty) and
# its capacity, and validate marks it active only in the same dimension within
# 64 blocks per axis (FluidBarScreenModule.java:145-192). The client draws the
# bar and the formatted text, 0 when the data is null and <invalid> for an
# unset position (FluidBarClientScreenModule.render:40-58). This port carries
# the target and the line on the screen's module slot, resolves amount and
# capacity through the pin's FLUIDS capability, and prints them parsed; the
# renderer, the colors, the format, the bar mode, the align and the monitor
# are not ported (the plus variant is the FLP legs' own item).

FL_BLOCK=rftoolsutility:fluid_module
FL_NONCE=800
FL_SLOT=10
TANK_X=202; TANK_Y=101; TANK_Z=20

fluid_module_set() { # fluid_module_set SLOT TX TY TZ LINE
    FL_NONCE=$((FL_NONCE + 1))
    ctl chat "/rftoolsutility screen-fluid $SC_X $SC_Y $SC_Z $1 $2 $3 $4 $5 $FL_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$FL_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-fluid reply for nonce $FL_NONCE"
    echo "  $REPLY" >&2
}

tank_set() { # tank_set MB - the tank command's own readout confirms the stored amount
    ctl chat "/rftoolsutility tank $TANK_X $TANK_Y $TANK_Z minecraft:water $1" >/dev/null
    ctl wait 6 >/dev/null
    TANK_REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 'Tank at' || true)
    [ -n "$TANK_REPLY" ] || fail "no tank reply after setting $1 mB"
    echo "  $TANK_REPLY" >&2
}

echo "== FL0: a placed tank filled to 2000 mB, read through a fluid module =="
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
place_block "rftoolsutility:tank" "$TANK_X" "$TANK_Y" "$TANK_Z"
ctl command "gamemode survival" >/dev/null
ctl wait 6 >/dev/null
tank_set 2000
case "$TANK_REPLY" in *"2000/32000"*) ;; *) fail "the tank did not hold 2000/32000: $TANK_REPLY";; esac
fluid_module_set $FL_SLOT "$TANK_X" "$TANK_Y" "$TANK_Z" Mb
case "$REPLY" in *"[10]=fluid:\"Mb\" target=202,101,20 active=true amount=2000 max=32000"*) ;; *) fail "the fluid module did not read amount=2000 max=32000: $REPLY";; esac
if selftest_at screen_fluid; then
    fail "SELFTEST screen_fluid: the screen reads [10]=fluid:\"Mb\" target=202,101,20 active=true amount=2000 max=32000 (observed: $REPLY), expected the fluid module to read 0 (the inverted assertion proves the fluid read can fail) (selftest: must fail)"
fi
echo "  module reads amount=2000 max=32000"

echo "== FL1: a drained tank reads its new amount (the differential) =="
tank_set 500
screen_read
case "$REPLY" in *"[10]=fluid:\"Mb\" target=202,101,20 active=true amount=500 max=32000"*) ;; *) fail "the module did not follow the drain to amount=500: $REPLY";; esac
echo "  module follows the drain to amount=500"

echo "== FL2: a target beyond 64 blocks reads inactive with no amount =="
fluid_module_set 9 269 "$TANK_Y" "$TANK_Z" Far
case "$REPLY" in *"[9]=fluid:\"Far\" target=269,101,20 active=false amount=0 max=0"*) ;; *) fail "the far target did not read active=false amount=0: $REPLY";; esac
echo "  far target inactive, amount 0"

echo "== FL3: a target without a fluid capability reads 0 (upstream's null data) =="
fluid_module_set 9 "$SC_X" "$SC_Y" "$SC_Z" NoFluid
case "$REPLY" in *"[9]=fluid:\"NoFluid\" target=203,101,16 active=true amount=0 max=0"*) ;; *) fail "the non-fluid target did not read amount=0: $REPLY";; esac
echo "  non-fluid target reads 0"

echo "== FL4: a slot past the eleven is refused, state unchanged =="
fluid_module_set 11 "$TANK_X" "$TANK_Y" "$TANK_Z" Over
case "$REPLY" in *"screen-fluid refused: slot 11 is outside the screen's 11 module slots"*) ;; *) fail "the out-of-range slot did not read refused: $REPLY";; esac
screen_read
case "$REPLY" in *"[10]=fluid:\"Mb\""*) ;; *) fail "the refused write changed slot 10: $REPLY";; esac
echo "  slot 11 refused, slot 10 intact"

# ---- slice 56: the inventory screen module (parsed container slots) ----------
# Upstream: InventoryScreenModule is a record (slot1..slot4, GlobalPos pos,
# active, monitor); getData resolves the block's item capability with no side
# (CapabilityTools.getItemCapabilitySafe) and reads getStackInSlot(slotN) for
# the four configured slots (-1 and a slot past the size read EMPTY), and
# validate marks it active only in the same dimension within 64 blocks per
# axis (InventoryScreenModule.java). The client draws the item icons and their
# counts. This port carries the target and the four slot indices on the
# screen's module slot, resolves the target's slots through the pin's ITEMS
# capability, and prints the handler's slot count and each configured slot's
# stack parsed; the renderer, the colours, the monitor and the plus variant are
# not ported. The crafter's ghost grid is filled by its own `/rftoolsutility
# recipe` command (the GUI's selected-recipe write), so the target is a real
# 41-slot carried container.

IN_X=204; IN_Y=101; IN_Z=10
IN_NONCE=900
IN_SLOT=8

inventory_module_set() { # inventory_module_set SLOT TX TY TZ S1 S2 S3 S4
    IN_NONCE=$((IN_NONCE + 1))
    ctl chat "/rftoolsutility screen-inventory $SC_X $SC_Y $SC_Z $1 $2 $3 $4 $5 $6 $7 $8 $IN_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$IN_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-inventory reply for nonce $IN_NONCE"
    echo "  $REPLY" >&2
}

echo "== IN0: a taught crafter recipe fills ghost slot 0, read through an inventory module =="
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
place_block rftoolsutility:crafter1 "$IN_X" "$IN_Y" "$IN_Z"
ctl command "gamemode survival" >/dev/null
ctl wait 6 >/dev/null
ctl give rftoolsutility:inventory_module 1 >/dev/null
ctl wait 4 >/dev/null
[ "$(inv_count rftoolsutility:inventory_module)" = "1" ] \
    || fail "the inventory module item did not arrive: $(ctl inventory | jq -c '{hotbar,main}')"
ctl chat "/rftoolsutility recipe $IN_X $IN_Y $IN_Z 0 minecraft:lever" >/dev/null
ctl wait 8 >/dev/null
inventory_module_set $IN_SLOT "$IN_X" "$IN_Y" "$IN_Z" 0 1 2 3
case "$REPLY" in *"[8]=inventory:target=204,101,10 active=true slots=41 [0]=minecraft:stick x1 [1]=- [2]=- [3]=minecraft:cobblestone x1"*) ;; *) fail "the inventory module did not read the crafter's 41 slots and the taught grid: $REPLY";; esac
if selftest_at screen_inventory; then
    fail "SELFTEST screen_inventory: the screen reads [8]=inventory:target=204,101,10 active=true slots=41 [0]=minecraft:stick x1 (observed: $REPLY), expected the inventory module to read no stacks (the inverted assertion proves the inventory read can fail) (selftest: must fail)"
fi
echo "  module reads slots=41 with the taught grid"

echo "== IN1: a re-taught recipe clears ghost slot 0 (the differential) =="
ctl chat "/rftoolsutility recipe $IN_X $IN_Y $IN_Z 0 minecraft:shears" >/dev/null
ctl wait 8 >/dev/null
screen_read
case "$REPLY" in *"[8]=inventory:target=204,101,10 active=true slots=41 [0]=- [1]=minecraft:iron_ingot x1 [2]=- [3]=minecraft:iron_ingot x1"*) ;; *) fail "the module did not follow the re-taught recipe (slot 0 cleared): $REPLY";; esac
echo "  module follows the change: slot 0 removed"

echo "== IN2: a target beyond 64 blocks reads inactive with no slots =="
inventory_module_set 9 269 "$IN_Y" "$IN_Z" 0 1 2 3
case "$REPLY" in *"[9]=inventory:target=269,101,10 active=false slots=0 [0]=- [1]=- [2]=- [3]=-"*) ;; *) fail "the far target did not read active=false slots=0: $REPLY";; esac
echo "  far target inactive, no slots"

echo "== IN3: a target without an item capability reads 0 (upstream's null data) =="
inventory_module_set 9 "$SC_X" "$SC_Y" "$SC_Z" 0 1 2 3
case "$REPLY" in *"[9]=inventory:target=203,101,16 active=true slots=0 [0]=- [1]=- [2]=- [3]=-"*) ;; *) fail "the non-container target did not read slots=0: $REPLY";; esac
echo "  non-container target reads 0 slots"

echo "== IN4: a slot past the eleven is refused, state unchanged =="
inventory_module_set 11 "$IN_X" "$IN_Y" "$IN_Z" 0 1 2 3
case "$REPLY" in *"screen-inventory refused: slot 11 is outside the screen's 11 module slots"*) ;; *) fail "the out-of-range slot did not read refused: $REPLY";; esac
screen_read
case "$REPLY" in *"[8]=inventory:target=204,101,10"*) ;; *) fail "the refused write changed slot 8: $REPLY";; esac
echo "  slot 11 refused, slot 8 intact"

# ---- slice 57: the machine information screen module (parsed machine FE) ----
# Upstream: MachineInformationScreenModule is a record (tag, GlobalPos pos,
# active, labcolor, txtcolor, monitor); getData resolves rftoolsbase's
# IMachineInformation capability at the target with no side, answers
# "[BAD TAG]" for a tag outside the machine's count and the tag's own string
# otherwise, and validate marks it active only in the same dimension within 64
# blocks per axis (MachineInformationScreenModule.java:64-126). The client
# draws the label and the line, "<invalid>" when the data is null
# (MachineInformationClientScreenModule.render:39-62). This port maps the
# machine-information surface to the pin's ENERGY block capability (the one
# the energy module reads): tag 0 = the stored FE, tag 1 = the buffer's
# capacity, tag 2 = the charge progress in percent, any other tag =
# "[BAD TAG]". It carries the target, the tag and the label on the screen's
# module slot and prints the parsed values; the renderer, the colors, the
# monitor and the plus variant are not ported.

MI_NONCE=1000
MI_SLOT=7
MI_X=204; MI_Y=101; MI_Z=10   # the crafter the inventory legs placed

machineinfo_module_set() { # machineinfo_module_set SLOT TX TY TZ LINE TAG
    MI_NONCE=$((MI_NONCE + 1))
    ctl chat "/rftoolsutility screen-machineinfo $SC_X $SC_Y $SC_Z $1 $2 $3 $4 $5 $6 $MI_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$MI_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-machineinfo reply for nonce $MI_NONCE"
    echo "  $REPLY" >&2
}

echo "== MI0: a charged crafter's FE and progress read through a machineinfo module =="
ctl chat "/rftoolsutility energy $MI_X $MI_Y $MI_Z 5000" >/dev/null
ctl wait 6 >/dev/null
machineinfo_module_set $MI_SLOT "$MI_X" "$MI_Y" "$MI_Z" Info 0
case "$REPLY" in *"[7]=machineinfo:\"Info\" target=204,101,10 active=true tag=0 value=\"5000\" energy=5000 max=50000 progress=10"*) ;; *) fail "the machineinfo module did not read energy=5000 progress=10: $REPLY";; esac
if selftest_at screen_machineinfo; then
    fail "SELFTEST screen_machineinfo: the screen reads [7]=machineinfo:\"Info\" target=204,101,10 active=true tag=0 value=\"5000\" energy=5000 max=50000 progress=10 (observed: $REPLY), expected the machineinfo module to read no energy (the inverted assertion proves the machine read can fail) (selftest: must fail)"
fi
echo "  module reads energy=5000 progress=10"

echo "== MI1: a drained crafter reads its new amount and progress (the differential) =="
ctl chat "/rftoolsutility energy $MI_X $MI_Y $MI_Z 1000" >/dev/null
ctl wait 6 >/dev/null
screen_read
case "$REPLY" in *"[7]=machineinfo:\"Info\" target=204,101,10 active=true tag=0 value=\"1000\" energy=1000 max=50000 progress=2"*) ;; *) fail "the module did not follow the drain to energy=1000 progress=2: $REPLY";; esac
echo "  module follows the drain to energy=1000 progress=2"

echo "== MI2: a target beyond 64 blocks reads inactive with no amount =="
machineinfo_module_set 6 269 "$MI_Y" "$MI_Z" Far 0
case "$REPLY" in *"[6]=machineinfo:\"Far\" target=269,101,10 active=false tag=0 value=\"<invalid>\" energy=0 max=0 progress=0"*) ;; *) fail "the far target did not read active=false energy=0: $REPLY";; esac
echo "  far target inactive, energy 0"

echo "== MI3: a target without an energy capability reads 0 (upstream's null data) =="
machineinfo_module_set 6 "$SC_X" "$SC_Y" "$SC_Z" NoMachine 0
case "$REPLY" in *"[6]=machineinfo:\"NoMachine\" target=203,101,16 active=true tag=0 value=\"<invalid>\" energy=0 max=0 progress=0"*) ;; *) fail "the non-machine target did not read energy=0: $REPLY";; esac
echo "  non-machine target reads 0"

echo "== MI4: the tag selects the field, and a tag past the machine's count reads [BAD TAG] =="
machineinfo_module_set 6 "$MI_X" "$MI_Y" "$MI_Z" Max 1
case "$REPLY" in *"tag=1 value=\"50000\""*) ;; *) fail "tag 1 did not read the capacity: $REPLY";; esac
machineinfo_module_set 6 "$MI_X" "$MI_Y" "$MI_Z" Bad 9
case "$REPLY" in *"tag=9 value=\"[BAD TAG]\""*) ;; *) fail "tag 9 did not read [BAD TAG]: $REPLY";; esac
echo "  tag 1 reads the capacity, tag 9 reads [BAD TAG]"

echo "== MI5: a slot past the eleven is refused, state unchanged =="
machineinfo_module_set 11 "$MI_X" "$MI_Y" "$MI_Z" Over 0
case "$REPLY" in *"screen-machineinfo refused: slot 11 is outside the screen's 11 module slots"*) ;; *) fail "the out-of-range slot did not read refused: $REPLY";; esac
screen_read
case "$REPLY" in *"[7]=machineinfo:\"Info\""*) ;; *) fail "the refused write changed slot 7: $REPLY";; esac
echo "  slot 11 refused, slot 7 intact"

# ---- slice 58: the button screen module (redstone channel write) ----------
# Upstream: ButtonScreenModule is a record (line, channel, toggle, button,
# color, buttonColor, align) with no target position; validate is always
# active. getData answers the channel's state (> 0) for a toggle and null
# otherwise; mouseClick writes the world-saved RedstoneChannels table: a
# toggle flips the channel ((value == 0) ? 15 : 0), a non-toggle sets 15 on the
# click and 0 on the release, and channel -1 only prints "Module is not
# linked to redstone channel!" (ButtonScreenModule.java). This port carries
# the channel, toggle and line on the screen's module slot, writes the same
# table slice 18 proved, and the command is the GUI-less press (for a
# non-toggle: down, then up on the next press). The renderer, the button text,
# the two colors and the align are not ported.

BT_SLOT=4
BT_CHANNEL=31
BT_CHANNEL2=32
BT_RX_X=200; BT_RX_Y=101; BT_RX_Z=6
BT_NONCE=1100

button_module_set() { # button_module_set SLOT CHANNEL TOGGLE LINE
    BT_NONCE=$((BT_NONCE + 1))
    ctl chat "/rftoolsutility screen-button $SC_X $SC_Y $SC_Z $1 $2 $3 $4 $BT_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$BT_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-button reply for nonce $BT_NONCE"
    echo "  $REPLY" >&2
}

button_receiver_read() { # the pair's parsed readout at the receiver
    BT_NONCE=$((BT_NONCE + 1))
    ctl chat "/rftoolsutility redstone $BT_RX_X $BT_RX_Y $BT_RX_Z $BT_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$BT_NONCE" || true)
    [ -n "$REPLY" ] || fail "no redstone reply for nonce $BT_NONCE"
    echo "  $REPLY" >&2
}

echo "== BT0: a toggle button press writes its redstone channel to 15 =="
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
place_block rftoolsutility:redstone_receiver "$BT_RX_X" "$BT_RX_Y" "$BT_RX_Z"
ctl command "gamemode survival" >/dev/null
ctl wait 6 >/dev/null
ctl chat "/rftoolsutility redstone-set $BT_RX_X $BT_RX_Y $BT_RX_Z $BT_CHANNEL false north" >/dev/null
ctl wait 8 >/dev/null
ctl give rftoolsutility:button_module 1 >/dev/null
ctl wait 4 >/dev/null
[ "$(inv_count rftoolsutility:button_module)" = "1" ] \
    || fail "the button module item did not arrive: $(ctl inventory | jq -c '{hotbar,main}')"
button_module_set $BT_SLOT "$BT_CHANNEL" true Press
case "$REPLY" in *"[4]=button:\"Press\" channel=31 toggle=true held=false value=15 state=on"*) ;; *) fail "the toggle button did not read value=15 state=on: $REPLY";; esac
if selftest_at screen_button; then
    fail "SELFTEST screen_button: the button module reads [4]=button:\"Press\" channel=31 toggle=true value=15 state=on (observed: $REPLY), expected the channel to stay at 0 (the inverted assertion proves the channel write can fail) (selftest: must fail)"
fi
button_receiver_read
case "$REPLY" in *"redstone receiver at [200, 101, 6]: channel=31"*"value=15"*) ;; *) fail "the receiver did not read the pressed channel at 15: $REPLY";; esac
echo "  channel 31 reads 15 on the screen and on the receiver"

echo "== BT1: pressing the toggle again clears the channel to 0 =="
button_module_set $BT_SLOT "$BT_CHANNEL" true Press
case "$REPLY" in *"[4]=button:\"Press\" channel=31 toggle=true held=false value=0 state=off"*) ;; *) fail "the second toggle press did not read value=0 state=off: $REPLY";; esac
button_receiver_read
case "$REPLY" in *"redstone receiver at [200, 101, 6]: channel=31"*"value=0"*) ;; *) fail "the receiver did not follow the cleared channel: $REPLY";; esac
echo "  channel 31 reads 0 again"

echo "== BT2: a non-toggle press holds 15 and the next press releases it =="
ctl chat "/rftoolsutility redstone-set $BT_RX_X $BT_RX_Y $BT_RX_Z $BT_CHANNEL2 false north" >/dev/null
ctl wait 8 >/dev/null
button_module_set $BT_SLOT "$BT_CHANNEL2" false Pulse
case "$REPLY" in *"[4]=button:\"Pulse\" channel=32 toggle=false held=true value=15 state=none"*) ;; *) fail "the non-toggle press did not read held=true value=15: $REPLY";; esac
button_receiver_read
case "$REPLY" in *"redstone receiver at [200, 101, 6]: channel=32"*"value=15"*) ;; *) fail "the receiver did not read the held channel at 15: $REPLY";; esac
button_module_set $BT_SLOT "$BT_CHANNEL2" false Pulse
case "$REPLY" in *"[4]=button:\"Pulse\" channel=32 toggle=false held=false value=0 state=none"*) ;; *) fail "the release did not read held=false value=0: $REPLY";; esac
button_receiver_read
case "$REPLY" in *"redstone receiver at [200, 101, 6]: channel=32"*"value=0"*) ;; *) fail "the receiver did not follow the released channel: $REPLY";; esac
echo "  channel 32 pulses 15 then 0"

echo "== BT3: channel -1 is refused and changes nothing =="
button_module_set $BT_SLOT -1 true Nope
case "$REPLY" in *"screen-button refused: Module is not linked to redstone channel!"*) ;; *) fail "channel -1 was not refused: $REPLY";; esac
screen_read
case "$REPLY" in *"[4]=button:\"Pulse\" channel=32"*) ;; *) fail "the refused channel changed slot 4: $REPLY";; esac
echo "  channel -1 refused, slot 4 intact"

echo "== BT4: a slot past the eleven is refused, state unchanged =="
button_module_set 11 "$BT_CHANNEL" true Over
case "$REPLY" in *"screen-button refused: slot 11 is outside the screen's 11 module slots"*) ;; *) fail "the out-of-range slot did not read refused: $REPLY";; esac
screen_read
case "$REPLY" in *"[4]=button:\"Pulse\" channel=32"*) ;; *) fail "the refused slot write changed slot 4: $REPLY";; esac
echo "  slot 11 refused, slot 4 intact"

# ---- slice 59: the energy plus screen module (always active, 5x cost) ------
# Upstream: EnergyPlusModuleItem extends EnergyModuleItem and overrides only
# isPlusModule() = true; ScreenTileEntity passes it to validate (a plus module
# is always active, before the 64-block check) and charges
# getRfPerTick() * 5 (ScreenTileEntity.java:660-663). The same
# EnergyBarScreenModule reads the ENERGY capability. This port carries the
# plus flag on the energy module, writes it with screen-energyplus, prints
# plus=true, and proves the pass cost by the controller's stable energy floor
# (1000 mod 400 = 200 for plus, then 200 mod 80 = 40 for plain). The renderer,
# the colors, the format, the monitor and the item GUI are not ported.

EP_SC_X=201; EP_SC_Y=101; EP_SC_Z=14
EP_CT_X=200; EP_CT_Y=101; EP_CT_Z=14
EP_TX=268; EP_TY=101; EP_TZ=16     # 65 blocks east of the screen at 203
EP_SLOT=0
EP_NONCE=1200

energy_module_set_at() { # energy_module_set_at SLOT TX TY TZ LINE SIDE (the plain module on the EP screen)
    EP_NONCE=$((EP_NONCE + 1))
    ctl chat "/rftoolsutility screen-energy $EP_SC_X $EP_SC_Y $EP_SC_Z $1 $2 $3 $4 $5 $6 $EP_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$EP_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-energy reply for nonce $EP_NONCE"
    echo "  $REPLY" >&2
}

energyplus_module_set() { # energyplus_module_set SLOT TX TY TZ LINE SIDE
    EP_NONCE=$((EP_NONCE + 1))
    ctl chat "/rftoolsutility screen-energyplus $EP_SC_X $EP_SC_Y $EP_SC_Z $1 $2 $3 $4 $5 $6 $EP_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$EP_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-energyplus reply for nonce $EP_NONCE"
    echo "  $REPLY" >&2
}

ep_screen_read() {
    EP_NONCE=$((EP_NONCE + 1))
    ctl chat "/rftoolsutility screen $EP_SC_X $EP_SC_Y $EP_SC_Z $EP_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$EP_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen reply for nonce $EP_NONCE"
    echo "  $REPLY" >&2
}

ep_controller_read() {
    EP_NONCE=$((EP_NONCE + 1))
    ctl chat "/rftoolsutility screen-controller $EP_CT_X $EP_CT_Y $EP_CT_Z $EP_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$EP_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-controller reply for nonce $EP_NONCE"
    echo "  $REPLY" >&2
}

echo "== EP0: the plain energy module is the differential control at 65 blocks =="
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
place_block "$SCREEN_BLOCK" "$EP_SC_X" "$EP_SC_Y" "$EP_SC_Z"
place_block "$CTRL_BLOCK" "$EP_CT_X" "$EP_CT_Y" "$EP_CT_Z"
ctl command "gamemode survival" >/dev/null
ctl wait 6 >/dev/null
ctl give rftoolsutility:energyplus_module 1 >/dev/null
ctl wait 4 >/dev/null
[ "$(inv_count rftoolsutility:energyplus_module)" = "1" ] \
    || fail "the energyplus module item did not arrive: $(ctl inventory | jq -c '{hotbar,main}')"
ctl command "execute in minecraft:the_end run forceload add $EP_TX $EP_TZ" >/dev/null
ctl command "execute in minecraft:the_end run setblock $EP_TX $EP_TY $EP_TZ rftoolsutility:crafter1" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$EP_TX" "$EP_TY" "$EP_TZ")" = "rftoolsutility:crafter1" ] \
    || fail "the far target did not place at $EP_TX,$EP_TY,$EP_TZ"
ctl chat "/rftoolsutility energy $EP_TX $EP_TY $EP_TZ 5000" >/dev/null
ctl wait 6 >/dev/null
energy_module_set_at $EP_SLOT "$EP_TX" "$EP_TY" "$EP_TZ" Far up
case "$REPLY" in *"[0]=energy:\"Far\" target=268,101,16 side=up active=false amount=0 max=0"*) ;; *) fail "the plain module at 65 blocks did not read active=false amount=0: $REPLY";; esac
echo "  plain module at 65 blocks inactive, amount 0"

echo "== EP1: the plus module at the same 65-block target reads active and the amount =="
energyplus_module_set $EP_SLOT "$EP_TX" "$EP_TY" "$EP_TZ" Far up
case "$REPLY" in *"[0]=energy:\"Far\" target=268,101,16 side=up plus=true active=true amount=5000 max=50000"*) ;; *) fail "the plus module at 65 blocks did not read plus=true active=true amount=5000 max=50000: $REPLY";; esac
if selftest_at screen_energyplus; then
    fail "SELFTEST screen_energyplus: the screen reads [0]=energy:\"Far\" target=268,101,16 side=up plus=true active=true amount=5000 max=50000 (observed: $REPLY), expected the plus module to read 0 (the inverted assertion proves the plus read can fail) (selftest: must fail)"
fi
echo "  plus module active at 65 blocks, amount=5000"

echo "== EP2: the controller charges the plus module 5x (floor 200, then plain floor 40) =="
ep_controller_read
case "$REPLY" in *"energy=0/60000 screens=0"*) ;; *) fail "the fresh controller is not empty: $REPLY";; esac
EP_NONCE=$((EP_NONCE + 1))
ctl chat "/rftoolsutility screen-link $EP_CT_X $EP_CT_Y $EP_CT_Z $EP_SC_X $EP_SC_Y $EP_SC_Z $EP_NONCE" >/dev/null
ctl wait 4 >/dev/null
REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$EP_NONCE" || true)
case "$REPLY" in *"linked [201, 101, 14] screens=1"*) ;; *) fail "the fresh link did not read linked screens=1: $REPLY";; esac
ctl chat "/rftoolsutility energy $EP_CT_X $EP_CT_Y $EP_CT_Z 1000" >/dev/null
ctl wait 6 >/dev/null
ctl wait 320 >/dev/null
ep_controller_read
case "$REPLY" in *"energy=200/60000"*) ;; *) fail "the plus pass cost did not floor the controller at 200 (1000 mod 400): $REPLY";; esac
echo "  plus pass cost 400 (controller floor 200)"
energy_module_set_at $EP_SLOT "$EP_TX" "$EP_TY" "$EP_TZ" Far up
ctl wait 320 >/dev/null
ep_controller_read
case "$REPLY" in *"energy=40/60000"*) ;; *) fail "the plain pass cost did not floor the controller at 40 (200 mod 80): $REPLY";; esac
echo "  plain pass cost 80 (controller floor 40)"

echo "== EP3: a slot past the eleven is refused, state unchanged =="
energyplus_module_set 11 "$EP_TX" "$EP_TY" "$EP_TZ" Over up
case "$REPLY" in *"screen-energyplus refused: slot 11 is outside the screen's 11 module slots"*) ;; *) fail "the out-of-range plus slot did not read refused: $REPLY";; esac
ep_screen_read
case "$REPLY" in *"[0]=energy:\"Far\""*) ;; *) fail "the refused plus write changed slot 0: $REPLY";; esac
echo "  slot 11 refused, slot 0 intact"

# ---- slice 60: the fluid plus screen module (always active, 5x cost) --------
# Upstream: FluidPlusModuleItem extends FluidModuleItem and overrides only
# isPlusModule() = true; ScreenTileEntity passes it to validate (a plus module
# is always active, before the 64-block check) and charges getRfPerTick() * 5
# (ScreenTileEntity.java:660-663). The same FluidBarScreenModule reads the
# FLUIDS capability. This port carries the plus flag on the fluid module,
# writes it with screen-fluidplus, prints plus=true, and proves the pass cost
# by the controller's stable energy floor (1000 mod 400 = 200 for plus, then
# 200 mod 80 = 40 for plain). The renderer, the colors, the format, the
# monitor and the item GUI are not ported.

FLP_SC_X=201; FLP_SC_Y=101; FLP_SC_Z=18
FLP_CT_X=200; FLP_CT_Y=101; FLP_CT_Z=18
FLP_TX=266; FLP_TY=101; FLP_TZ=18     # 65 blocks east of the screen at 201
FLP_SLOT=0
FLP_NONCE=1300

fluid_module_set_at() { # fluid_module_set_at SLOT TX TY TZ LINE (the plain module on the FLP screen)
    FLP_NONCE=$((FLP_NONCE + 1))
    ctl chat "/rftoolsutility screen-fluid $FLP_SC_X $FLP_SC_Y $FLP_SC_Z $1 $2 $3 $4 $5 $FLP_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$FLP_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-fluid reply for nonce $FLP_NONCE"
    echo "  $REPLY" >&2
}

fluidplus_module_set() { # fluidplus_module_set SLOT TX TY TZ LINE
    FLP_NONCE=$((FLP_NONCE + 1))
    ctl chat "/rftoolsutility screen-fluidplus $FLP_SC_X $FLP_SC_Y $FLP_SC_Z $1 $2 $3 $4 $5 $FLP_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$FLP_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-fluidplus reply for nonce $FLP_NONCE"
    echo "  $REPLY" >&2
}

flp_screen_read() {
    FLP_NONCE=$((FLP_NONCE + 1))
    ctl chat "/rftoolsutility screen $FLP_SC_X $FLP_SC_Y $FLP_SC_Z $FLP_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$FLP_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen reply for nonce $FLP_NONCE"
    echo "  $REPLY" >&2
}

flp_controller_read() {
    FLP_NONCE=$((FLP_NONCE + 1))
    ctl chat "/rftoolsutility screen-controller $FLP_CT_X $FLP_CT_Y $FLP_CT_Z $FLP_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$FLP_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-controller reply for nonce $FLP_NONCE"
    echo "  $REPLY" >&2
}

echo "== FLP0: the plain fluid module is the differential control at 65 blocks =="
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
place_block "$SCREEN_BLOCK" "$FLP_SC_X" "$FLP_SC_Y" "$FLP_SC_Z"
place_block "$CTRL_BLOCK" "$FLP_CT_X" "$FLP_CT_Y" "$FLP_CT_Z"
ctl command "gamemode survival" >/dev/null
ctl wait 6 >/dev/null
ctl give rftoolsutility:fluidplus_module 1 >/dev/null
ctl wait 4 >/dev/null
[ "$(inv_count rftoolsutility:fluidplus_module)" = "1" ] \
    || fail "the fluidplus module item did not arrive: $(ctl inventory | jq -c '{hotbar,main}')"
ctl command "execute in minecraft:the_end run forceload add $FLP_TX $FLP_TZ" >/dev/null
ctl command "execute in minecraft:the_end run setblock $FLP_TX $FLP_TY $FLP_TZ rftoolsutility:tank" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$FLP_TX" "$FLP_TY" "$FLP_TZ")" = "rftoolsutility:tank" ] \
    || fail "the far tank did not place at $FLP_TX,$FLP_TY,$FLP_TZ"
ctl chat "/rftoolsutility tank $FLP_TX $FLP_TY $FLP_TZ minecraft:water 5000" >/dev/null
ctl wait 6 >/dev/null
FLP_TANK_REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 'Tank at' || true)
case "$FLP_TANK_REPLY" in *"5000/32000"*) ;; *) fail "the far tank did not hold 5000/32000: $FLP_TANK_REPLY";; esac
fluid_module_set_at $FLP_SLOT "$FLP_TX" "$FLP_TY" "$FLP_TZ" Far
case "$REPLY" in *"[0]=fluid:\"Far\" target=266,101,18 active=false amount=0 max=0"*) ;; *) fail "the plain module at 65 blocks did not read active=false amount=0: $REPLY";; esac
echo "  plain module at 65 blocks inactive, amount 0"

echo "== FLP1: the plus module at the same 65-block target reads active and the amount =="
fluidplus_module_set $FLP_SLOT "$FLP_TX" "$FLP_TY" "$FLP_TZ" Far
case "$REPLY" in *"[0]=fluid:\"Far\" target=266,101,18 plus=true active=true amount=5000 max=32000"*) ;; *) fail "the plus module at 65 blocks did not read plus=true active=true amount=5000 max=32000: $REPLY";; esac
if selftest_at screen_fluidplus; then
    fail "SELFTEST screen_fluidplus: the screen reads [0]=fluid:\"Far\" target=266,101,18 plus=true active=true amount=5000 max=32000 (observed: $REPLY), expected the plus module to read 0 (the inverted assertion proves the plus read can fail) (selftest: must fail)"
fi
echo "  plus module active at 65 blocks, amount=5000"

echo "== FLP2: a drained far tank reads its new amount (the differential) =="
ctl chat "/rftoolsutility tank $FLP_TX $FLP_TY $FLP_TZ minecraft:water 2500" >/dev/null
ctl wait 6 >/dev/null
flp_screen_read
case "$REPLY" in *"[0]=fluid:\"Far\" target=266,101,18 plus=true active=true amount=2500 max=32000"*) ;; *) fail "the plus module did not follow the drain to amount=2500: $REPLY";; esac
echo "  plus module follows the drain to amount=2500"

echo "== FLP3: the controller charges the plus module 5x (floor 200, then plain floor 40) =="
flp_controller_read
case "$REPLY" in *"energy=0/60000 screens=0"*) ;; *) fail "the fresh controller is not empty: $REPLY";; esac
FLP_NONCE=$((FLP_NONCE + 1))
ctl chat "/rftoolsutility screen-link $FLP_CT_X $FLP_CT_Y $FLP_CT_Z $FLP_SC_X $FLP_SC_Y $FLP_SC_Z $FLP_NONCE" >/dev/null
ctl wait 4 >/dev/null
REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$FLP_NONCE" || true)
case "$REPLY" in *"linked [201, 101, 18] screens=1"*) ;; *) fail "the fresh link did not read linked screens=1: $REPLY";; esac
ctl chat "/rftoolsutility energy $FLP_CT_X $FLP_CT_Y $FLP_CT_Z 1000" >/dev/null
ctl wait 6 >/dev/null
ctl wait 320 >/dev/null
flp_controller_read
case "$REPLY" in *"energy=200/60000"*) ;; *) fail "the plus pass cost did not floor the controller at 200 (1000 mod 400): $REPLY";; esac
echo "  plus pass cost 400 (controller floor 200)"
fluid_module_set_at $FLP_SLOT "$FLP_TX" "$FLP_TY" "$FLP_TZ" Far
ctl wait 320 >/dev/null
flp_controller_read
case "$REPLY" in *"energy=40/60000"*) ;; *) fail "the plain pass cost did not floor the controller at 40 (200 mod 80): $REPLY";; esac
echo "  plain pass cost 80 (controller floor 40)"

echo "== FLP4: a slot past the eleven is refused, state unchanged =="
fluidplus_module_set 11 "$FLP_TX" "$FLP_TY" "$FLP_TZ" Over
case "$REPLY" in *"screen-fluidplus refused: slot 11 is outside the screen's 11 module slots"*) ;; *) fail "the out-of-range plus slot did not read refused: $REPLY";; esac
flp_screen_read
case "$REPLY" in *"[0]=fluid:\"Far\""*) ;; *) fail "the refused plus write changed slot 0: $REPLY";; esac
echo "  slot 11 refused, slot 0 intact"

# ---- slice 61: the counter plus screen module (always active, 5x cost) ------
# Upstream: CounterPlusModuleItem extends CounterModuleItem and overrides only
# isPlusModule() = true; ScreenTileEntity passes it to validate (a plus module
# is always active, before the 64-block check) and charges getRfPerTick() * 5
# (ScreenTileEntity.java:660-663). The same CounterScreenModule reads the
# referenced CounterTileEntity's current count. This port carries the plus flag
# on the counter module, writes it with screen-counterplus, prints plus=true,
# and proves the pass cost by the controller's stable energy floor
# (1000 mod 400 = 200 for plus, then 200 mod 80 = 40 for plain). The renderer,
# the colors, the format, the monitor and the item GUI are not ported.

CNP_SC_X=201; CNP_SC_Y=101; CNP_SC_Z=19
CNP_CT_X=200; CNP_CT_Y=101; CNP_CT_Z=19
CNP_X=266; CNP_Y=101; CNP_Z=19       # 65 blocks east of the screen at 201
CNP_IN_X=266; CNP_IN_Y=101; CNP_IN_Z=18
CNP_SLOT=0
CNP_NONCE=1400

counter_module_set_at() { # counter_module_set_at SLOT TX TY TZ LINE (the plain module on the CNP screen)
    CNP_NONCE=$((CNP_NONCE + 1))
    ctl chat "/rftoolsutility screen-counter $CNP_SC_X $CNP_SC_Y $CNP_SC_Z $1 $2 $3 $4 $5 $CNP_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$CNP_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-counter reply for nonce $CNP_NONCE"
    echo "  $REPLY" >&2
}

counterplus_module_set() { # counterplus_module_set SLOT TX TY TZ LINE
    CNP_NONCE=$((CNP_NONCE + 1))
    ctl chat "/rftoolsutility screen-counterplus $CNP_SC_X $CNP_SC_Y $CNP_SC_Z $1 $2 $3 $4 $5 $CNP_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$CNP_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-counterplus reply for nonce $CNP_NONCE"
    echo "  $REPLY" >&2
}

cnp_screen_read() {
    CNP_NONCE=$((CNP_NONCE + 1))
    ctl chat "/rftoolsutility screen $CNP_SC_X $CNP_SC_Y $CNP_SC_Z $CNP_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$CNP_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen reply for nonce $CNP_NONCE"
    echo "  $REPLY" >&2
}

cnp_controller_read() {
    CNP_NONCE=$((CNP_NONCE + 1))
    ctl chat "/rftoolsutility screen-controller $CNP_CT_X $CNP_CT_Y $CNP_CT_Z $CNP_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$CNP_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-controller reply for nonce $CNP_NONCE"
    echo "  $REPLY" >&2
}

cnp_pulse() { # one clean rising edge of the far counter's lever
    ctl command "execute in minecraft:the_end run setblock $CNP_IN_X $CNP_IN_Y $CNP_IN_Z minecraft:lever[face=wall,facing=south,powered=true]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run setblock $CNP_IN_X $CNP_IN_Y $CNP_IN_Z minecraft:lever[face=wall,facing=south,powered=false]" >/dev/null
    ctl wait 8 >/dev/null
}

cnp_counter_read() {
    CNP_NONCE=$((CNP_NONCE + 1))
    ctl chat "/rftoolsutility counter $CNP_X $CNP_Y $CNP_Z $CNP_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$CNP_NONCE" || true)
    [ -n "$REPLY" ] || fail "no counter reply for nonce $CNP_NONCE"
    echo "  $REPLY" >&2
}

echo "== CNP0: a far counter driven to current=2; the plain module is inactive at 65 blocks =="
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
place_block "$SCREEN_BLOCK" "$CNP_SC_X" "$CNP_SC_Y" "$CNP_SC_Z"
place_block "$CTRL_BLOCK" "$CNP_CT_X" "$CNP_CT_Y" "$CNP_CT_Z"
ctl command "gamemode survival" >/dev/null
ctl wait 6 >/dev/null
ctl give rftoolsutility:counterplus_module 1 >/dev/null
ctl wait 4 >/dev/null
[ "$(inv_count rftoolsutility:counterplus_module)" = "1" ] \
    || fail "the counterplus module item did not arrive: $(ctl inventory | jq -c '{hotbar,main}')"
ctl command "execute in minecraft:the_end run forceload add $CNP_X $CNP_Z" >/dev/null
ctl command "execute in minecraft:the_end run setblock $CNP_X $CNP_Y $CNP_Z rftoolsutility:counter" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$CNP_X" "$CNP_Y" "$CNP_Z")" = "rftoolsutility:counter" ] \
    || fail "the far counter did not place at $CNP_X,$CNP_Y,$CNP_Z"
ctl chat "/rftoolsutility counter-set $CNP_X $CNP_Y $CNP_Z 3 north" >/dev/null
ctl wait 20 >/dev/null
cnp_pulse
cnp_pulse
cnp_counter_read
case "$REPLY" in *"limit=3 current=2 output=0"*) ;; *) fail "two pulses on the far counter did not read limit=3 current=2: $REPLY";; esac
counter_module_set_at $CNP_SLOT "$CNP_X" "$CNP_Y" "$CNP_Z" Far
case "$REPLY" in *"[0]=counter:\"Far\" target=266,101,19 active=false count=0"*) ;; *) fail "the plain module at 65 blocks did not read active=false count=0: $REPLY";; esac
echo "  far counter current=2; plain module at 65 blocks inactive, count 0"

echo "== CNP1: the plus module at the same 65-block target reads active and the count =="
counterplus_module_set $CNP_SLOT "$CNP_X" "$CNP_Y" "$CNP_Z" Far
case "$REPLY" in *"[0]=counter:\"Far\" target=266,101,19 plus=true active=true count=2"*) ;; *) fail "the plus module at 65 blocks did not read plus=true active=true count=2: $REPLY";; esac
if selftest_at screen_counterplus; then
    fail "SELFTEST screen_counterplus: the screen reads [0]=counter:\"Far\" target=266,101,19 plus=true active=true count=2 (observed: $REPLY), expected the plus module to read 0 (the inverted assertion proves the plus read can fail) (selftest: must fail)"
fi
echo "  plus module active at 65 blocks, count=2"

echo "== CNP2: the limit-th pulse resets the far counter and the plus module follows =="
cnp_pulse
cnp_counter_read
case "$REPLY" in *"limit=3 current=0 output=15"*) ;; *) fail "the third pulse did not reset the far counter to current=0 output=15: $REPLY";; esac
cnp_screen_read
case "$REPLY" in *"[0]=counter:\"Far\" target=266,101,19 plus=true active=true count=0"*) ;; *) fail "the plus module did not follow the reset to count=0: $REPLY";; esac
echo "  third pulse reset the far counter; the plus module reads count=0"

echo "== CNP3: the controller charges the plus module 5x (floor 200, then plain floor 40) =="
cnp_controller_read
case "$REPLY" in *"energy=0/60000 screens=0"*) ;; *) fail "the fresh controller is not empty: $REPLY";; esac
CNP_NONCE=$((CNP_NONCE + 1))
ctl chat "/rftoolsutility screen-link $CNP_CT_X $CNP_CT_Y $CNP_CT_Z $CNP_SC_X $CNP_SC_Y $CNP_SC_Z $CNP_NONCE" >/dev/null
ctl wait 4 >/dev/null
REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$CNP_NONCE" || true)
case "$REPLY" in *"linked [201, 101, 19] screens=1"*) ;; *) fail "the fresh link did not read linked screens=1: $REPLY";; esac
ctl chat "/rftoolsutility energy $CNP_CT_X $CNP_CT_Y $CNP_CT_Z 1000" >/dev/null
ctl wait 6 >/dev/null
ctl wait 320 >/dev/null
cnp_controller_read
case "$REPLY" in *"energy=200/60000"*) ;; *) fail "the plus pass cost did not floor the controller at 200 (1000 mod 400): $REPLY";; esac
echo "  plus pass cost 400 (controller floor 200)"
counter_module_set_at $CNP_SLOT "$CNP_X" "$CNP_Y" "$CNP_Z" Far
ctl wait 320 >/dev/null
cnp_controller_read
case "$REPLY" in *"energy=40/60000"*) ;; *) fail "the plain pass cost did not floor the controller at 40 (200 mod 80): $REPLY";; esac
echo "  plain pass cost 80 (controller floor 40)"

echo "== CNP4: a slot past the eleven is refused, state unchanged =="
counterplus_module_set 11 "$CNP_X" "$CNP_Y" "$CNP_Z" Over
case "$REPLY" in *"screen-counterplus refused: slot 11 is outside the screen's 11 module slots"*) ;; *) fail "the out-of-range plus slot did not read refused: $REPLY";; esac
cnp_screen_read
case "$REPLY" in *"[0]=counter:\"Far\""*) ;; *) fail "the refused plus write changed slot 0: $REPLY";; esac
echo "  slot 11 refused, slot 0 intact"

# ---- slice 62: the inventory plus screen module (parsed container read) ----
# Upstream: InventoryPlusModuleItem extends InventoryModuleItem and overrides
# only isPlusModule() = true; InventoryScreenModule.validate(world, p, isPlus)
# answers withActive(true) for a plus module before any position check, and
# ScreenTileEntity charges getRfPerTick() * 5 (ScreenTileEntity.java:660-663).
# The same InventoryScreenModule reads up to four slots of the target's item
# handler. This port carries the plus flag on the inventory module, writes it
# with screen-inventoryplus, prints plus=true, and proves the pass cost by the
# controller's stable energy floor (1000 mod 400 = 200 for plus, then
# 200 mod 80 = 40 for plain). The renderer, the colours and the item GUI are
# not ported.

INP_SC_X=201; INP_SC_Y=101; INP_SC_Z=12
INP_CT_X=200; INP_CT_Y=101; INP_CT_Z=12
INP_X=266; INP_Y=101; INP_Z=12       # 65 blocks east of the screen at 201
INP_SLOT=0
INP_NONCE=1500

inventory_module_set_at() { # inventory_module_set_at SLOT TX TY TZ S1 S2 S3 S4 (the plain module on the INP screen)
    INP_NONCE=$((INP_NONCE + 1))
    ctl chat "/rftoolsutility screen-inventory $INP_SC_X $INP_SC_Y $INP_SC_Z $1 $2 $3 $4 $5 $6 $7 $8 $INP_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$INP_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-inventory reply for nonce $INP_NONCE"
    echo "  $REPLY" >&2
}

inventoryplus_module_set() { # inventoryplus_module_set SLOT TX TY TZ S1 S2 S3 S4
    INP_NONCE=$((INP_NONCE + 1))
    ctl chat "/rftoolsutility screen-inventoryplus $INP_SC_X $INP_SC_Y $INP_SC_Z $1 $2 $3 $4 $5 $6 $7 $8 $INP_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$INP_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-inventoryplus reply for nonce $INP_NONCE"
    echo "  $REPLY" >&2
}

inp_screen_read() {
    INP_NONCE=$((INP_NONCE + 1))
    ctl chat "/rftoolsutility screen $INP_SC_X $INP_SC_Y $INP_SC_Z $INP_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$INP_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen reply for nonce $INP_NONCE"
    echo "  $REPLY" >&2
}

inp_controller_read() {
    INP_NONCE=$((INP_NONCE + 1))
    ctl chat "/rftoolsutility screen-controller $INP_CT_X $INP_CT_Y $INP_CT_Z $INP_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$INP_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-controller reply for nonce $INP_NONCE"
    echo "  $REPLY" >&2
}

echo "== INP0: a taught far crafter; the plain inventory module is inactive at 65 blocks =="
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
place_block "$SCREEN_BLOCK" "$INP_SC_X" "$INP_SC_Y" "$INP_SC_Z"
place_block "$CTRL_BLOCK" "$INP_CT_X" "$INP_CT_Y" "$INP_CT_Z"
ctl command "gamemode survival" >/dev/null
ctl wait 6 >/dev/null
ctl give rftoolsutility:inventoryplus_module 1 >/dev/null
ctl wait 4 >/dev/null
[ "$(inv_count rftoolsutility:inventoryplus_module)" = "1" ] \
    || fail "the inventoryplus module item did not arrive: $(ctl inventory | jq -c '{hotbar,main}')"
ctl command "execute in minecraft:the_end run forceload add $INP_X $INP_Z" >/dev/null
ctl command "execute in minecraft:the_end run setblock $INP_X $INP_Y $INP_Z rftoolsutility:crafter1" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$INP_X" "$INP_Y" "$INP_Z")" = "rftoolsutility:crafter1" ] \
    || fail "the far crafter did not place at $INP_X,$INP_Y,$INP_Z"
ctl chat "/rftoolsutility recipe $INP_X $INP_Y $INP_Z 0 minecraft:lever" >/dev/null
ctl wait 8 >/dev/null
inventory_module_set_at $INP_SLOT "$INP_X" "$INP_Y" "$INP_Z" 0 1 2 3
case "$REPLY" in *"[0]=inventory:target=266,101,12 active=false slots=0 [0]=- [1]=- [2]=- [3]=-"*) ;; *) fail "the plain module at 65 blocks did not read active=false slots=0: $REPLY";; esac
echo "  far crafter taught; plain module at 65 blocks inactive, no slots"

echo "== INP1: the plus module at the same 65-block target reads active and the taught grid =="
inventoryplus_module_set $INP_SLOT "$INP_X" "$INP_Y" "$INP_Z" 0 1 2 3
case "$REPLY" in *"[0]=inventory:target=266,101,12 plus=true active=true slots=41 [0]=minecraft:stick x1 [1]=- [2]=- [3]=minecraft:cobblestone x1"*) ;; *) fail "the plus module at 65 blocks did not read plus=true active=true slots=41 with the taught grid: $REPLY";; esac
if selftest_at screen_inventoryplus; then
    fail "SELFTEST screen_inventoryplus: the screen reads [0]=inventory:target=266,101,12 plus=true active=true slots=41 [0]=minecraft:stick x1 (observed: $REPLY), expected the plus module to read no slots (the inverted assertion proves the plus read can fail) (selftest: must fail)"
fi
echo "  plus module active at 65 blocks, 41 slots, taught grid"

echo "== INP2: a re-taught recipe follows through the plus module =="
ctl chat "/rftoolsutility recipe $INP_X $INP_Y $INP_Z 0 minecraft:shears" >/dev/null
ctl wait 8 >/dev/null
inp_screen_read
case "$REPLY" in *"[0]=inventory:target=266,101,12 plus=true active=true slots=41 [0]=- [1]=minecraft:iron_ingot x1 [2]=- [3]=minecraft:iron_ingot x1"*) ;; *) fail "the plus module did not follow the re-taught recipe: $REPLY";; esac
echo "  plus module follows the re-taught grid"

echo "== INP3: the controller charges the plus module 5x (floor 200, then plain floor 40) =="
inp_controller_read
case "$REPLY" in *"energy=0/60000 screens=0"*) ;; *) fail "the fresh controller is not empty: $REPLY";; esac
INP_NONCE=$((INP_NONCE + 1))
ctl chat "/rftoolsutility screen-link $INP_CT_X $INP_CT_Y $INP_CT_Z $INP_SC_X $INP_SC_Y $INP_SC_Z $INP_NONCE" >/dev/null
ctl wait 4 >/dev/null
REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$INP_NONCE" || true)
case "$REPLY" in *"linked [201, 101, 12] screens=1"*) ;; *) fail "the fresh link did not read linked screens=1: $REPLY";; esac
ctl chat "/rftoolsutility energy $INP_CT_X $INP_CT_Y $INP_CT_Z 1000" >/dev/null
ctl wait 6 >/dev/null
ctl wait 320 >/dev/null
inp_controller_read
case "$REPLY" in *"energy=200/60000"*) ;; *) fail "the plus pass cost did not floor the controller at 200 (1000 mod 400): $REPLY";; esac
echo "  plus pass cost 400 (controller floor 200)"
inventory_module_set_at $INP_SLOT "$INP_X" "$INP_Y" "$INP_Z" 0 1 2 3
ctl wait 320 >/dev/null
inp_controller_read
case "$REPLY" in *"energy=40/60000"*) ;; *) fail "the plain pass cost did not floor the controller at 40 (200 mod 80): $REPLY";; esac
echo "  plain pass cost 80 (controller floor 40)"

echo "== INP4: a slot past the eleven is refused, state unchanged =="
inventoryplus_module_set 11 "$INP_X" "$INP_Y" "$INP_Z" 0 1 2 3
case "$REPLY" in *"screen-inventoryplus refused: slot 11 is outside the screen's 11 module slots"*) ;; *) fail "the out-of-range plus slot did not read refused: $REPLY";; esac
inp_screen_read
case "$REPLY" in *"[0]=inventory:target=266,101,12"*) ;; *) fail "the refused plus write changed slot 0: $REPLY";; esac
echo "  slot 11 refused, slot 0 intact"


# ---- slice 63: the channel block family (RedstoneChannelBlock + redstone_information) ----
# Upstream: RedstoneChannelBlock.useItemOn:66-127. A RedstoneInformationItem click adds
# the block's channel to the item's RedstoneInformationData channel set ("Added channel N!" /
# "Channel N was already added!" / "Block has no channel yet!"); a channel block item click
# copies block->item ("Channel set to N!") or, sneaking, item->block. An unset side allocates
# RedstoneChannels.newChannel() - the world table slice 18 already ported. Implicit components
# carry the channel on the block item across place/break. The redstone_information GUI is
# blocked(no-information-oracle) and not ported.

CH_RX_X=202; CH_RX_Y=101; CH_RX_Z=9
CH_RX2_X=202; CH_RX2_Y=101; CH_RX2_Z=11
CH_RX3_X=204; CH_RX3_Y=101; CH_RX3_Z=9
CH_TX_X=204; CH_TX_Y=101; CH_TX_Z=11
CH_LEVER_X=204; CH_LEVER_Y=101; CH_LEVER_Z=10
CH_NONCE=1600
CH_INFO=rftoolsutility:redstone_information
CH_ITEM=rftoolsutility:redstone_receiver

hold_slot() { # hold_slot SLOT ITEM [COUNT]
    ctl command "item replace entity @s hotbar.$(( $1 - 1 )) with $2 ${3:-1}" >/dev/null
    ctl wait 4 >/dev/null
    ctl select "$1" >/dev/null
    ctl wait 2 >/dev/null
}

select_slot() {
    ctl select "$1" >/dev/null
    ctl wait 2 >/dev/null
}

channel_item_read() {
    CH_NONCE=$((CH_NONCE + 1))
    ctl chat "/rftoolsutility channel-item $CH_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$CH_NONCE" || true)
    [ -n "$REPLY" ] || fail "no channel-item reply for nonce $CH_NONCE"
    echo "  $REPLY" >&2
}

redstone_read() { # redstone_read X Y Z
    CH_NONCE=$((CH_NONCE + 1))
    ctl chat "/rftoolsutility redstone $1 $2 $3 $CH_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$CH_NONCE" || true)
    [ -n "$REPLY" ] || fail "no redstone reply for nonce $CH_NONCE"
    echo "  $REPLY" >&2
}

log_count() {
    ctl logs --lines 1000000 | wc -l
}

# The channel block's messages go to the game log (the server feedback path), not the
# client chat window `ctl messages` reads. Retry the log tail since a per-click baseline.
expect_log_since() { # expect_log_since BASELINE TEXT
    local attempt now
    for attempt in 1 2 3 4 5; do
        now=$(log_count)
        if [ "$now" -gt "$1" ] && ctl logs --lines $((now - $1)) | grep -qF "$2"; then
            REPLY=$(ctl logs --lines $((now - $1)) | grep -F "$2" | tail -1)
            return 0
        fi
        ctl wait 10 >/dev/null
    done
    REPLY=$(ctl logs --lines 8 | tail -4 | tr '\n' '|')
    return 1
}

channel_click() { # channel_click X Y Z [--sneak]
    local x=$1 y=$2 z=$3 sneak=${4:-}
    CLICK_BASE=$(log_count)
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 $y $z.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl look-at-block "$x" "$y" "$z" west >/dev/null
    ctl wait 3 >/dev/null
    local reply rc=0
    if [ -n "$sneak" ]; then
        reply=$(ctl interact "$x" "$y" "$z" west --sneak 2>&1) || rc=$?
    else
        reply=$(ctl interact "$x" "$y" "$z" west 2>&1) || rc=$?
    fi
    echo "  interact $x,$y,$z west$sneak: rc=$rc $(echo "$reply" | head -c 200)" >&2
    ctl wait 8 >/dev/null
    REPLY=""
}

alloc_channel() { # alloc_channel - parse the allocated id out of the log, retrying
    local attempt
    for attempt in 1 2 3 4 5; do
        REPLY=$(ctl logs --lines $(( $(log_count) - CLICK_BASE + 1 )) 2>/dev/null | grep -F "Channel set to " | tail -1)
        ALLOC=$(echo "$REPLY" | sed -n 's/.*Channel set to \([0-9][0-9]*\)!.*/\1/p')
        [ -n "$ALLOC" ] && return 0
        ctl wait 10 >/dev/null
    done
    return 1
}

place_receiver() { # place_receiver X Y Z
    ctl command "execute in minecraft:the_end run setblock $1 $2 $3 rftoolsutility:redstone_receiver" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$1" "$2" "$3")" = "rftoolsutility:redstone_receiver" ] \
        || fail "the receiver did not place at $1,$2,$3"
}

echo "== CH0: the information item gains the block's channel =="
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
place_receiver "$CH_RX_X" "$CH_RX_Y" "$CH_RX_Z"
ctl chat "/rftoolsutility redstone-set $CH_RX_X $CH_RX_Y $CH_RX_Z 5 true north" >/dev/null
ctl wait 6 >/dev/null
hold "$CH_INFO"
channel_item_read
case "$REPLY" in *"channels=- channel=-"*) ;; *) fail "a fresh information item already carries data: $REPLY";; esac
channel_click "$CH_RX_X" "$CH_RX_Y" "$CH_RX_Z"
expect_log_since "$CLICK_BASE" "Added channel 5!" || fail "the first channel click did not answer Added channel 5!: $REPLY"
channel_item_read
case "$REPLY" in *"channels=[5] channel=-"*) ;; *) fail "the information item did not gain channel 5: $REPLY";; esac
if selftest_at channel; then
    fail "SELFTEST channel: the information item reads channels=[5] (observed: $REPLY), expected no channel (the inverted assertion proves the channel write can fail) (selftest: must fail)"
fi
echo "  the information item reads channels=[5]"

echo "== CH1: a second click answers already added and the set is unchanged =="
channel_click "$CH_RX_X" "$CH_RX_Y" "$CH_RX_Z"
expect_log_since "$CLICK_BASE" "Channel 5 was already added!" || fail "the second channel click did not answer already added: $REPLY"
channel_item_read
case "$REPLY" in *"channels=[5] channel=-"*) ;; *) fail "the second click changed the channel set: $REPLY";; esac
echo "  the second click left the set at [5]"

echo "== CH2: a plain item click writes nothing =="
hold_slot 2 minecraft:stick
channel_click "$CH_RX_X" "$CH_RX_Y" "$CH_RX_Z"
channel_item_read
case "$REPLY" in *"Channel item minecraft:stick: channels=- channel=-"*) ;; *) fail "a plain item click wrote data: $REPLY";; esac
select_slot 1
channel_item_read
case "$REPLY" in *"channels=[5] channel=-"*) ;; *) fail "the plain click disturbed the information item: $REPLY";; esac
echo "  the stick carries nothing and the information item still reads [5]"

echo "== CH3: a block with no channel answers and writes nothing =="
place_receiver "$CH_RX2_X" "$CH_RX2_Y" "$CH_RX2_Z"
channel_click "$CH_RX2_X" "$CH_RX2_Y" "$CH_RX2_Z"
expect_log_since "$CLICK_BASE" "Block has no channel yet!" || fail "an unset block did not answer no channel: $REPLY"
channel_item_read
case "$REPLY" in *"channels=[5] channel=-"*) ;; *) fail "the no-channel click changed the item: $REPLY";; esac
echo "  unset block answered, item unchanged"

echo "== CH4: the block item copies the channel and allocates a table id =="
hold_slot 2 "$CH_ITEM"
channel_click "$CH_RX_X" "$CH_RX_Y" "$CH_RX_Z"
expect_log_since "$CLICK_BASE" "Channel set to 5!" || fail "the block item did not copy channel 5: $REPLY"
channel_item_read
case "$REPLY" in *"Channel item rftoolsutility:redstone_receiver: channels=- channel=5"*) ;; *) fail "the block item does not carry channel 5: $REPLY";; esac
ctl chat "/rftoolsutility redstone-set $CH_RX2_X $CH_RX2_Y $CH_RX2_Z 9 true north" >/dev/null
ctl wait 6 >/dev/null
channel_click "$CH_RX2_X" "$CH_RX2_Y" "$CH_RX2_Z" --sneak
expect_log_since "$CLICK_BASE" "Channel set to 5!" || fail "the sneak click did not set the block from the item: $REPLY"
redstone_read "$CH_RX2_X" "$CH_RX2_Y" "$CH_RX2_Z"
case "$REPLY" in *"channel=5"*) ;; *) fail "the sneaked block did not take channel 5: $REPLY";; esac
place_receiver "$CH_RX3_X" "$CH_RX3_Y" "$CH_RX3_Z"
channel_click "$CH_RX3_X" "$CH_RX3_Y" "$CH_RX3_Z"
alloc_channel || fail "the allocation click did not name a channel: $REPLY"
channel_item_read
case "$REPLY" in *"channel=$ALLOC "*) ;; *) fail "the item did not take the allocated channel $ALLOC: $REPLY";; esac
redstone_read "$CH_RX3_X" "$CH_RX3_Y" "$CH_RX3_Z"
case "$REPLY" in *"channel=$ALLOC "*) ;; *) fail "the block did not keep the allocated channel $ALLOC: $REPLY";; esac
ctl command "execute in minecraft:the_end run setblock $CH_TX_X $CH_TX_Y $CH_TX_Z rftoolsutility:redstone_transmitter" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$CH_TX_X" "$CH_TX_Y" "$CH_TX_Z")" = "rftoolsutility:redstone_transmitter" ] \
    || fail "the transmitter did not place at $CH_TX_X,$CH_TX_Y,$CH_TX_Z"
ctl chat "/rftoolsutility redstone-set $CH_TX_X $CH_TX_Y $CH_TX_Z $ALLOC true north" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_end run setblock $CH_LEVER_X $CH_LEVER_Y $CH_LEVER_Z minecraft:redstone_block" >/dev/null
ctl wait 20 >/dev/null
redstone_read "$CH_RX3_X" "$CH_RX3_Y" "$CH_RX3_Z"
case "$REPLY" in *"value=15 "*) ;; *) fail "the allocated channel $ALLOC is not the table key the transmitter writes: $REPLY";; esac
ctl command "execute in minecraft:the_end run setblock $CH_LEVER_X $CH_LEVER_Y $CH_LEVER_Z minecraft:air" >/dev/null
ctl wait 20 >/dev/null
redstone_read "$CH_RX3_X" "$CH_RX3_Y" "$CH_RX3_Z"
case "$REPLY" in *"value=0 "*) ;; *) fail "the allocated channel $ALLOC did not follow the lever off: $REPLY";; esac
echo "  channel 5 copied both ways; allocated $ALLOC is the live table key"

echo "== CH5: a placed channel item restores its channel =="
ctl command "execute in minecraft:the_end run tp @s 198.5 101 9.5" >/dev/null
ctl wait 6 >/dev/null
try_place "$CH_ITEM" 200 101 9
ctl wait 8 >/dev/null
redstone_read 200 101 9
case "$REPLY" in *"channel=$ALLOC "*) ;; *) fail "the placed block did not take the item's channel $ALLOC: $REPLY";; esac
echo "  the placed block reads the carried channel"

echo "== CH6: a broken channel block keeps its channel on the drop =="
ctl command "gamemode survival" >/dev/null
ctl wait 10 >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
hold minecraft:iron_pickaxe
ctl command "execute in minecraft:the_end run tp @s $((CH_RX_X - 1)).5 $CH_RX_Y $CH_RX_Z.5" >/dev/null
ctl wait 8 >/dev/null
ctl break "$CH_RX_X" "$CH_RX_Y" "$CH_RX_Z" >/dev/null || fail "ctl break at $CH_RX_X,$CH_RX_Y,$CH_RX_Z failed"
ctl wait 10 >/dev/null
[ "$(block_name "$CH_RX_X" "$CH_RX_Y" "$CH_RX_Z")" = "minecraft:air" ] \
    || fail "the receiver did not break"
ctl collect 8 >/dev/null 2>&1 || true
ctl wait 10 >/dev/null
if ! ctl inventory | jq -e "[.hotbar[], .main[] | select(.item == \"$CH_ITEM\")] | length >= 1" >/dev/null; then
    ctl command "execute in minecraft:the_end run tp @s $((CH_RX_X - 1)).5 $CH_RX_Y $CH_RX_Z.5" >/dev/null
    ctl wait 20 >/dev/null
fi
ctl command "data get entity @s Inventory" >/dev/null
ctl wait 6 >/dev/null
DROP_LINE=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 'has the following entity data' || true)
[ -n "$DROP_LINE" ] || fail "no inventory data line after the break"
[[ "$DROP_LINE" == *"rftoolsutility:redstonechannel_data"* ]] \
    || fail "the broken channel block's drop carries no channel component: $DROP_LINE"
echo "  the drop carries redstonechannel_data"

# ---- slice 64: the button module's channel click arm -----------------------
# Upstream: RedstoneChannelBlock.useItemOn's ButtonModuleItem arm (88-104). A plain
# click copies the block's channel (getChannel(true), allocating when unset) onto the
# module's MODULE_BUTTON_DATA; a sneaking click sets the block from ButtonModuleItem.
# getChannel(stack) (allocating a table id into the module when it has none). Upstream
# writes ITEM_REDSTONECHANNEL_DATA in the plain branch, a component the module never
# reads (its tooltip and press read MODULE_BUTTON_DATA) - the port writes the module
# data so the copied channel is the one the press uses: an upstream defect fixed.

CHB_RX_X=202; CHB_RX_Y=101; CHB_RX_Z=13
CHB_RX2_X=202; CHB_RX2_Y=101; CHB_RX2_Z=15
CHB_SC_X=202; CHB_SC_Y=101; CHB_SC_Z=17
CHB_ITEM=rftoolsutility:button_module

button_press_read() { # screen-button-held SLOT
    CH_NONCE=$((CH_NONCE + 1))
    ctl chat "/rftoolsutility screen-button-held $CHB_SC_X $CHB_SC_Y $CHB_SC_Z $1 $CH_NONCE" >/dev/null
    ctl wait 4 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$CH_NONCE" || true)
    [ -n "$REPLY" ] || fail "no screen-button-held reply for nonce $CH_NONCE"
    echo "  $REPLY" >&2
}

ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null

echo "== CHB0: the button module takes the block's channel =="
hold_slot 2 "$CHB_ITEM"
channel_item_read
case "$REPLY" in *"Channel item $CHB_ITEM: channels=- channel=- module=- toggle=false line=\"\""*) ;; *) fail "a fresh button module already carries data: $REPLY";; esac
place_receiver "$CHB_RX_X" "$CHB_RX_Y" "$CHB_RX_Z"
ctl chat "/rftoolsutility redstone-set $CHB_RX_X $CHB_RX_Y $CHB_RX_Z 5 true north" >/dev/null
ctl wait 6 >/dev/null
channel_click "$CHB_RX_X" "$CHB_RX_Y" "$CHB_RX_Z"
expect_log_since "$CLICK_BASE" "Channel set to 5!" || fail "the button module click did not copy channel 5: $REPLY"
channel_item_read
case "$REPLY" in *"module=5 toggle=false line=\"\""*) ;; *) fail "the button module did not take channel 5: $REPLY";; esac
if selftest_at channel_button; then
    fail "SELFTEST channel_button: the button module reads module=5 after the channel-5 receiver click (observed: $REPLY), expected no channel (the inverted assertion proves the module channel write can fail) (selftest: must fail)"
fi
echo "  the button module reads module=5"

echo "== CHB1: a sneaking click sets the block from the module =="
place_receiver "$CHB_RX2_X" "$CHB_RX2_Y" "$CHB_RX2_Z"
ctl chat "/rftoolsutility redstone-set $CHB_RX2_X $CHB_RX2_Y $CHB_RX2_Z 9 true north" >/dev/null
ctl wait 6 >/dev/null
redstone_read "$CHB_RX2_X" "$CHB_RX2_Y" "$CHB_RX2_Z"
case "$REPLY" in *"channel=9"*) ;; *) fail "the second receiver is not on channel 9: $REPLY";; esac
channel_click "$CHB_RX2_X" "$CHB_RX2_Y" "$CHB_RX2_Z" --sneak
expect_log_since "$CLICK_BASE" "Channel set to 5!" || fail "the sneak click did not set the block from the module: $REPLY"
redstone_read "$CHB_RX2_X" "$CHB_RX2_Y" "$CHB_RX2_Z"
case "$REPLY" in *"channel=5"*) ;; *) fail "the sneaked block did not take the module's channel 5: $REPLY";; esac
echo "  the block moved from 9 to the module's 5"

echo "== CHB2: the module pressed on a screen uses its copied channel =="
place_block rftoolsutility:screen "$CHB_SC_X" "$CHB_SC_Y" "$CHB_SC_Z"
select_slot 2   # place_block holds the screen in slot 1; the module is in slot 2
button_press_read 0
case "$REPLY" in *"[0]=button:\"\" channel=5 toggle=false held=true value=15 state=none"*) ;; *) fail "the held module did not press channel 5: $REPLY";; esac
redstone_read "$CHB_RX_X" "$CHB_RX_Y" "$CHB_RX_Z"
case "$REPLY" in *"channel=5"*"value=15 "*) ;; *) fail "the press did not drive the channel-5 receiver: $REPLY";; esac
echo "  the press wrote channel 5, the receiver reads 15"

echo "PASS: a fresh probe reads none/none; survival probe use on an undialed transmitter and on stone are inert; dialed and charged, the probe parses dest=minecraft:the_end@[203, 101, 12] status=ok; drained, it re-reads status=warn at the same destination; an unknown id is refused; no-probe and no-destination triggers are inert with the position unchanged; cross-dimension force-teleport arrives exact at 203.5,102,12.5 in minecraft:the_end (SELFTEST_AT=teleport inverts it); same-dimension force-teleport settles at the receiver column; a warn snapshot is inert; a full witch syringe crafts regeneration_module consuming the whole grid, below-100 and wrong-mob syringes are refused unconsumed (SELFTEST_AT=craft inverts the craft); a screen placed reads modules=0, screen-set writes a text module read back exact, unknown kinds and slot 11 are refused unchanged (SELFTEST_AT=screen inverts the write); a controller linked to the screen and charged 5000/60000 powers it (line parses exact, energy falls by the text cost 0), detach unpowers it with nothing drawn (SELFTEST_AT=controller inverts the pass); a hitblock linked at dx=0 dy=0 dz=-2 forwards its attacks to the screen (lasthit from/face/count parsed exact), unlinked it forwards nothing (SELFTEST_AT=hitblock inverts the forwarding); a tablet linked by command and by screen click reads the referenced pos + exact line, unlinked none, unknown pos refused (SELFTEST_AT=tablet inverts the link); a screen redstone module linked to a transmitter-fed channel reads its exact 15/0 in digital text and its exact number in analog mode while an unknown channel reads as a fresh 0 and -1 is refused unchanged (SELFTEST_AT=screen_redstone inverts the channel read); a clock module reads 07:00 after time set day and 00:00 after time set midnight with the daylight cycle frozen (SELFTEST_AT=screen_clock inverts the time read); a counter module reads its target block's exact count 2 after two lever pulses and 0 after the limit-th pulse resets it, a target beyond 64 blocks reads inactive with count 0, a non-counter target reads 0 and slot 11 is refused unchanged (SELFTEST_AT=screen_counter inverts the count read); an energy module reads a charged controller's exact amount=5000 max=60000 and follows a drain to 2500, a target beyond 64 blocks reads inactive with amount 0, a target with no energy capability reads 0, slot 11 and an unknown side are refused unchanged (SELFTEST_AT=screen_energy inverts the energy read); a fluid module reads a tank's exact amount=2000 max=32000 and follows a drain to 500, a target beyond 64 blocks reads inactive with amount 0, a target without a fluid capability reads 0 and slot 11 is refused unchanged (SELFTEST_AT=screen_fluid inverts the fluid read); an inventory module reads a carried crafter's exact 41 slots and the taught ghost grid (slot 0 = minecraft:stick x1), follows a re-taught recipe that clears slot 0, a target beyond 64 blocks reads inactive with no slots, a target without an item capability reads 0 slots and slot 11 is refused unchanged (SELFTEST_AT=screen_inventory inverts the container read); a machineinfo module reads a charged crafter's exact energy=5000 max=50000 progress=10 and follows a drain to energy=1000 progress=2, a target beyond 64 blocks reads inactive with no energy, a target without an energy capability reads 0, tag 1 reads the capacity and tag 9 reads [BAD TAG], and slot 11 is refused unchanged (SELFTEST_AT=screen_machineinfo inverts the machine read); a button module press writes its redstone channel and reads it back on the screen and through a receiver (toggle 15 then 0, non-toggle 15 held then 0 released) while channel -1 and slot 11 are refused unchanged (SELFTEST_AT=screen_button inverts the channel write); an energy plus module reads a charged crafter at 65 blocks as active with its exact amount while the plain module at the same target is inactive, the controller floors 1000 FE at 200 for the plus pass cost (400) and at 40 for the plain (80), and slot 11 is refused unchanged (SELFTEST_AT=screen_energyplus inverts the plus read); a fluid plus module reads a far tank at 65 blocks as active with its exact amount while the plain module at the same target is inactive, the controller floors 1000 FE at 200 for the plus pass cost (400) and at 40 for the plain (80), and slot 11 is refused unchanged (SELFTEST_AT=screen_fluidplus inverts the plus read); a counter plus module reads a far counter at 65 blocks as active with its exact count while the plain module at the same target is inactive, follows the limit-th reset to 0, the controller floors 1000 FE at 200 for the plus pass cost (400) and at 40 for the plain (80), and slot 11 is refused unchanged (SELFTEST_AT=screen_counterplus inverts the plus read); an inventory plus module reads a taught far crafter at 65 blocks as active with its exact 41 slots and ghost grid while the plain module at the same target is inactive, follows a re-taught grid, the controller floors 1000 FE at 200 for the plus pass cost (400) and at 40 for the plain (80), and slot 11 is refused unchanged (SELFTEST_AT=screen_inventoryplus inverts the plus read); a channel-5 receiver teaches the information item channel 5 (a second click already-added, unchanged) while a stick click writes nothing and an unset block answers no-channel, the block item copies channel 5 both ways and an allocated id is the live world-table key, a placed item restores its channel and a broken block keeps it on the drop (SELFTEST_AT=channel inverts the channel write); a button module click copies a receiver's channel 5 onto the module (read back module=5 through channel-item), a sneaking click moves a channel-9 receiver to the module's 5, and pressing the held module on a screen writes channel 5 (the receiver reads 15) (SELFTEST_AT=channel_button inverts the module channel write); a block-monitor redstone module (channel -1) reads the exact 15 of a redstone block through its facing side while the opposite side reads 0, analog prints 15, a target 74 blocks away reads inactive, and the removed source drains the stored monitor to 0 (SELFTEST_AT=screen_redstone_monitor inverts the monitor read); SELFTEST_AT=probe inverts the dialed probe and fails."
