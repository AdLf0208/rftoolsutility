#!/usr/bin/env bash
# Focused, fail-capable slice-41 leg: the charged porter.
#
# Artefact (f799314): ChargedPorterItem/ChargedPorterData
#   (ChargedPorterItem.java:50,220-265; ChargedPorterData.java:13,30-32). The item
#   carries {energy, currentTarget, targets, tpTimer}; capacity 200,000 and
#   receive 2,000/tick (TeleportConfiguration.java:105-110), extract via its own
#   internal spend only. A non-sneaking use starts the teleport: cost is the
#   transmitter's calculateRFCost marked up by half (cross-dimension 100,000 ->
#   150,000; local 5,000+10*dist, capped) spent at once, then a calculateTime
#   countdown (cross 50; local 5+10*dist/1000) runs in inventoryTick and the move
#   is deferred out of the entity tick (ForgeEventHandlers.java:50-72).
#   A sneaking useOn a receiver stores its destination; a sneaking useOn anything
#   else clears it (ChargedPorterItem.java:205-218,267-304).
#
# This port has no destination-id registry (the slice-9 deviation stands): the
# item carries the direct coordinate the slice-9 dial writes, resolved by the
# cross-level matter_receiver lookup.
#
# Arithmetic for this leg: start (200,101,0) to receiver (203,101,12), same
# dimension: dist = sqrt(3^2+12^2) = 12.37 -> 12. Start cost (5000+10*12) = 5120;
# porter cost 5120*1.5 = 7680. Start time 5+10*12/1000 = 5 ticks. A full porter
# (200,000) reads 192,320 after the spend. Every claim is a parsed field of a
# nonce-pinned reply or a parsed ctl state value. Headless parsed readout only:
# no rendered output is claimed for this leg.
export LC_ALL=C
[ -z "${RFU_DEBUG:-}" ] || set -x

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/rftoolsutility
CTL=${CTL:-}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SCRATCH_ROOT=${E2E_TMP:-/tmp/opencode}
SOCK=${SOCK:-$SCRATCH_ROOT/rftoolsutility-porter.sock}
SELFTEST=${SELFTEST:-0}
SELFTEST_AT=${SELFTEST_AT:-teleport}
CONTROL=${CONTROL:-0}
KEEP=${KEEP:-0}
WORLD=RFToolsUtilityPorter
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

SCRATCH=$(mktemp -d "$SCRATCH_ROOT/rftoolsutility-porter.XXXXXX")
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

# ---- slice 41: the charged porter ------------------------------------------
PORTER_ITEM=rftoolsutility:charged_porter
RECEIVER_BLOCK=rftoolsutility:matter_receiver
RX_X=203; RX_Y=101; RX_Z=12
SX=200; SY=101; SZ=0
NONCE=0

porter_read() {
    NONCE=$((NONCE + 1))
    ctl chat "/rftoolsutility porter $NONCE" >/dev/null
    ctl wait 2 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$NONCE" || true)
    [ -n "$REPLY" ] || fail "no porter reply for nonce $NONCE"
    echo "  $REPLY" >&2
    P_ENERGY=$(echo "$REPLY" | sed -n 's/.*energy=\([0-9-]*\)\/200000.*/\1/p')
    P_TARGET=$(echo "$REPLY" | sed -n 's/.*target=\(.*\) timer=.*/\1/p')
    P_TIMER=$(echo "$REPLY" | sed -n 's/.*timer=\([0-9-]*\).*/\1/p')
    [ -n "$P_ENERGY" ] && [ -n "$P_TARGET" ] && [ -n "$P_TIMER" ] \
        || fail "the porter line did not parse: $REPLY"
}

porter_set() { # dim x y z energy
    ctl chat "/rftoolsutility porter-set $1 $2 $3 $4 $5" >/dev/null
    ctl wait 4 >/dev/null
}

player_dim() { ctl state | jq -r '.dimension // empty'; }
player_raw() { ctl state | jq -r '.player.position | @csv'; }

near() { # near LABEL X Y Z  (parsed position P_POS within 0.75 of the point)
    local px py pz
    px=$(echo "$P_POS" | cut -d, -f1 | tr -d '"')
    py=$(echo "$P_POS" | cut -d, -f2 | tr -d '"')
    pz=$(echo "$P_POS" | cut -d, -f3 | tr -d '"')
    awk -v a="$px" -v b="$2" -v c="$py" -v d="$3" -v e="$pz" -v f="$4" \
        'BEGIN{ if ((a-b)<-0.75||(a-b)>0.75||(c-d)<-0.75||(c-d)>0.75||(e-f)<-0.75||(e-f)>0.75) exit 1 }' \
        || fail "$1: the player is at $P_POS, expected near [$2,$3,$4]"
}

stand_start() {
    ctl command "execute in minecraft:the_end run tp @s $SX.5 $SY $SZ.5" >/dev/null
    ctl wait 8 >/dev/null
    P_DIM=$(player_dim); P_POS=$(player_raw)
    [ "$P_DIM" = "minecraft:the_end" ] || fail "the player is in '$P_DIM' before a porter use, expected minecraft:the_end"
}

echo "artefact f799314: porter (200000 cap, 2000/tick receive, 1.5x start cost, calculateTime countdown, deferred move); start (200,101,0) -> receiver (203,101,12) same dimension: dist trunc 12, cost (5000+120)*1.5=7680, time 5"

launch
arena

echo "== CP0: the receiver places from its item and a fresh porter reads empty =="
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
place_block "$RECEIVER_BLOCK" "$RX_X" "$RX_Y" "$RX_Z"
hold "$PORTER_ITEM"
ctl wait 6 >/dev/null
porter_read
[ "$P_ENERGY" = "0" ] && [ "$P_TARGET" = "none" ] && [ "$P_TIMER" = "-1" ] \
    || fail "a fresh porter reads energy=$P_ENERGY target=$P_TARGET timer=$P_TIMER, expected 0/none/-1: $REPLY"

echo "== CP1: a sneaking right-click on the receiver dials the held porter to it =="
# The proven sneak-click shape (modularrouters e2e): hold shift down, let the
# server's shift flag sync, then interact. `interact --sneak` clicks two ticks
# after pressing shift, before the server flag lands, so use_on reads not
# sneaking and takes the (inert, uncharged) start branch instead of dialing.
ctl command "execute in minecraft:the_end run tp @s $((RX_X - 2)).5 $RX_Y $RX_Z.5" >/dev/null
ctl wait 8 >/dev/null
ctl look-at-block "$RX_X" "$RX_Y" "$RX_Z" west >/dev/null
ctl wait 3 >/dev/null
ctl key shift down >/dev/null
ctl wait 2 >/dev/null
ctl interact "$RX_X" "$RX_Y" "$RX_Z" west >/dev/null || fail "the sneak right-click on the receiver failed"
ctl key shift up >/dev/null
ctl wait 6 >/dev/null
porter_read
[ "$P_TARGET" = "minecraft:the_end@[$RX_X, $RX_Y, $RX_Z]" ] \
    || fail "the sneak-click did not dial the receiver (target=$P_TARGET): $REPLY"
[ "$P_ENERGY" = "0" ] && [ "$P_TIMER" = "-1" ] \
    || fail "dialing changed the charge/countdown (energy=$P_ENERGY timer=$P_TIMER): $REPLY"
echo "  sneak-dialed target=$P_TARGET"

echo "== survival from here: the porter legs =="
ctl command "gamemode survival" >/dev/null
ctl wait 6 >/dev/null
ctl key shift up >/dev/null 2>&1 || true

echo "== CP2: an uncharged porter with a target is inert (the control) =="
stand_start
near "start" "$SX.5" "$SY" "$SZ.5"
ctl use-item >/dev/null
ctl wait 40 >/dev/null
P_DIM=$(player_dim); P_POS=$(player_raw)
echo "  uncharged: dimension=$P_DIM position=$P_POS"
near "uncharged porter moved the player" "$SX.5" "$SY" "$SZ.5"
# Read the held porter itself: re-`hold`ing would replace the dialed stack with a fresh one.
porter_read
[ "$P_ENERGY" = "0" ] && [ "$P_TIMER" = "-1" ] \
    || fail "the uncharged porter spent or armed (energy=$P_ENERGY timer=$P_TIMER): $REPLY"
[ "$P_TARGET" = "minecraft:the_end@[$RX_X, $RX_Y, $RX_Z]" ] \
    || fail "the uncharged use cleared the dial (target=$P_TARGET): $REPLY"

echo "== CP3: a charged porter with no target is inert (the control) =="
porter_set none 0 0 0 200000
porter_read
[ "$P_ENERGY" = "200000" ] && [ "$P_TARGET" = "none" ] \
    || fail "porter-set none did not stage the control (energy=$P_ENERGY target=$P_TARGET): $REPLY"
stand_start
ctl use-item >/dev/null
ctl wait 40 >/dev/null
P_DIM=$(player_dim); P_POS=$(player_raw)
echo "  target-less: dimension=$P_DIM position=$P_POS"
near "target-less porter moved the player" "$SX.5" "$SY" "$SZ.5"
porter_read
[ "$P_ENERGY" = "200000" ] && [ "$P_TIMER" = "-1" ] \
    || fail "the target-less porter spent or armed (energy=$P_ENERGY timer=$P_TIMER): $REPLY"

echo "== CP4: a charged, dialed porter teleports to the receiver and spends 7680 =="
porter_set minecraft:the_end "$RX_X" "$RX_Y" "$RX_Z" 200000
porter_read
[ "$P_ENERGY" = "200000" ] || fail "porter-set did not charge the porter (energy=$P_ENERGY): $REPLY"
stand_start
ctl use-item >/dev/null
ctl wait 80 >/dev/null
P_DIM=$(player_dim); P_POS=$(player_raw)
echo "  charged: dimension=$P_DIM position=$P_POS"
if [ "${SELFTEST:-0}" = 1 ] && [ "${SELFTEST_AT:-}" = teleport ]; then
    if near "selftest" "$RX_X.5" "$((RX_Y + 1))" "$RX_Z.5" 2>/dev/null; then
        fail "SELFTEST teleport: the player arrived at $P_POS, expected it to stay at the start (the inverted assertion proves the arrival can fail)"
    fi
fi
[ "$P_DIM" = "minecraft:the_end" ] || fail "the player is in '$P_DIM', expected minecraft:the_end"
near "charged porter arrival" "$RX_X.5" "$((RX_Y + 1))" "$RX_Z.5"
# Read the held porter itself: re-`hold`ing would replace the spent stack with a fresh one.
porter_read
[ "$P_ENERGY" = "192320" ] && [ "$P_TIMER" = "-1" ] \
    || fail "after the teleport the porter reads energy=$P_ENERGY timer=$P_TIMER, expected 192320/-1 (200000 - (5000+120)*1.5): $REPLY"
[ "$P_TARGET" = "minecraft:the_end@[$RX_X, $RX_Y, $RX_Z]" ] \
    || fail "the teleport cleared the dialed target (target=$P_TARGET): $REPLY"

echo "== CP5: an unknown porter id is refused =="
if refusal=$(ctl give rftoolsutility:not_a_porter 1 2>&1); then rc=0; else rc=$?; fi
echo "  give: rc=$rc $refusal"
[ "$rc" -ne 0 ] || [[ "$refusal" == *"Unknown"* ]] \
    || fail "an unknown porter id was not refused: $refusal"

echo "PASS: a fresh porter reads 0/none/-1; a sneaking right-click on the receiver dials it; in survival an uncharged dialed porter and a charged target-less porter leave the parsed position unchanged and spend nothing; a charged dialed porter spends 7680 FE ((5000+10*12)*1.5) and moves the parsed position to the receiver coordinate (203.5,102,12.5) with timer=-1; an unknown id is refused; SELFTEST_AT=teleport inverts the arrival and fails."
