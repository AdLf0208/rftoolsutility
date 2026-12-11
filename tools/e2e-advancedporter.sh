#!/usr/bin/env bash
# Focused, fail-capable slice-42 leg: the advanced charged porter.
#
# Artefact (f799314): AdvancedChargedPorterItem (AdvancedChargedPorterItem.java:16,28-54)
# over ChargedPorterItem/ChargedPorterData (ChargedPorterItem.java:50,179-181,220-304;
# ChargedPorterData.java:13,30-32,47-59). The item carries {energy, currentTarget,
# targets, tpTimer} in the persistent `rftoolsutility:chargedporter_data` component;
# capacity 1,000,000 and receive 2,000 per call (TeleportConfiguration.java:102-110,
# ChargedPorterItem.java:117). A non-sneaking use starts the teleport at the transmitter
# cost x1.5 (cross-dimension 100,000 -> 150,000; local 5,000+10*dist, capped) spent at
# once; the countdown is calculateTime / getSpeedBonus (advanced 4:
# TeleportConfiguration.java:111-113) — cross-dimension 50/4 = 12 ticks. A sneaking
# right-click on a receiver stores it in the first free of 8 slots (deduped; the first
# store becomes the selection); cycling (`PorterTools.cycleDestination`,
# PorterTools.java:66-110) moves the selection among resolvable stored targets.
#
# This port has no destination-id registry and no GUI (the slice-9 deviation and the
# recorded GuiAdvancedPorter gap stand): the item carries direct coordinates, sneak-use
# is inert where upstream opens the GUI, and the wheel sends the same `porter-cycle`
# chat command a player can type. Every claim is a parsed field of a
# nonce-pinned reply or a parsed ctl state value. Headless parsed readout only: no
# rendered output is claimed for this leg.
#
# Arithmetic: cross-dimension leg (the_end start (200,101,0) -> overworld receiver
# (300,101,12)): cost 100,000*1.5 = 150,000 (a full porter reads 850,000), countdown
# 50/4 = 12 ticks. Local dist-12 stores are selection-only here (no local teleport leg).
export LC_ALL=C
[ -z "${RFU_DEBUG:-}" ] || set -x

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/rftoolsutility
CTL=${CTL:-}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SCRATCH_ROOT=${E2E_TMP:-/tmp/opencode}
SOCK=${SOCK:-$SCRATCH_ROOT/rftoolsutility-advancedporter.sock}
SELFTEST=${SELFTEST:-0}
SELFTEST_AT=${SELFTEST_AT:-arrival}
CONTROL=${CONTROL:-0}
KEEP=${KEEP:-0}
WORLD=RFToolsUtilityAdvancedPorter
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

SCRATCH=$(mktemp -d "$SCRATCH_ROOT/rftoolsutility-advancedporter.XXXXXX")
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

arena() { # arena DIM: floor + clear air around the pad in DIM
    local dim=$1
    ctl command "execute in $dim run tp @s $X0.5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$X0" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the $dim arena chunk never loaded"
    ctl command "execute in $dim run fill $((X0 - 2)) 100 -20 $((X0 + 4)) 100 20 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in $dim run fill $((X0 - 2)) 101 -20 $((X0 + 4)) 108 20 minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in $dim run kill @e[type=!player]" >/dev/null
    ctl wait 20
    [ "$(block_name "$X0" 100 0)" = "minecraft:stone" ] || fail "the $dim arena floor is not stone"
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

place_block() { # place_block ITEM X Y Z  (in the_end)
    local item=$1 x=$2 y=$3 z=$4 name
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 $y $z.5" >/dev/null
    ctl wait 6 >/dev/null
    hold "$item"
    try_place "$item" "$x" "$y" "$z"
    ctl wait 6 >/dev/null
    name=$(block_name "$x" "$y" "$z")
    [ "$name" = "$item" ] || fail "$item did not place at $x,$y,$z (got '$name')"
}

# ---- slice 42: the advanced charged porter -----------------------------------
ADV_ITEM=rftoolsutility:advanced_charged_porter
BASIC_ITEM=rftoolsutility:charged_porter
RECEIVER_BLOCK=rftoolsutility:matter_receiver
AX=203; BX=206; AY=101; AZ=12
CX=300; CY=101; CZ=12
SX=200; SY=101; SZ=0
NONCE=0

porter_read() { # porter_read [CAP]  (default the advanced million)
    local cap=${1:-1000000}
    NONCE=$((NONCE + 1))
    ctl chat "/rftoolsutility porter $NONCE" >/dev/null
    ctl wait 2 >/dev/null
    REPLY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "nonce=$NONCE" || true)
    [ -n "$REPLY" ] || fail "no porter reply for nonce $NONCE"
    echo "  $REPLY" >&2
    P_ENERGY=$(echo "$REPLY" | sed -n "s/.*energy=\([0-9-]*\)\/$cap.*/\1/p")
    P_TARGET=$(echo "$REPLY" | sed -n 's/.*target=\(.*\) timer=.*/\1/p')
    P_TIMER=$(echo "$REPLY" | sed -n 's/.*timer=\([0-9-]*\).*/\1/p')
    P_TARGETS=$(echo "$REPLY" | sed -n 's/.*targets=\[\(.*\)\] sel=.*/\1/p')
    P_SEL=$(echo "$REPLY" | sed -n 's/.*sel=\([0-9-]*\).*/\1/p')
    [ -n "$P_ENERGY" ] && [ -n "$P_TARGET" ] && [ -n "$P_TIMER" ] && [ -n "$P_TARGETS" ] && [ -n "$P_SEL" ] \
        || fail "the porter line did not parse (cap $cap): $REPLY"
}

porter_set() { # dim x y z energy
    ctl chat "/rftoolsutility porter-set $1 $2 $3 $4 $5" >/dev/null
    ctl wait 4 >/dev/null
}

porter_cycle_cmd() { # next|prev — the chat path the wheel sends
    ctl chat "/rftoolsutility porter-cycle $1" >/dev/null
    ctl wait 6 >/dev/null
}

sneak_click() { # X Y Z — the proven shape: shift down, let the server flag sync, interact
    local x=$1 y=$2 z=$3 face=${4:-west} reply=""
    ctl look-at-block "$x" "$y" "$z" "$face" >/dev/null
    ctl wait 3 >/dev/null
    ctl key shift down >/dev/null
    ctl wait 2 >/dev/null
    if ! reply=$(ctl interact "$x" "$y" "$z" "$face" 2>&1); then
        ctl key shift up >/dev/null 2>&1 || true
        echo "  sneak right-click at $x,$y,$z failed: $reply" >&2
        return 1
    fi
    ctl key shift up >/dev/null
    ctl wait 6 >/dev/null
}

player_dim() { ctl state | jq -r '.dimension // empty'; }
player_raw() { ctl state | jq -r '.player.position | @csv'; }

near() { # near LABEL X Y Z
    local px py pz
    px=$(echo "$P_POS" | cut -d, -f1 | tr -d '"')
    py=$(echo "$P_POS" | cut -d, -f2 | tr -d '"')
    pz=$(echo "$P_POS" | cut -d, -f3 | tr -d '"')
    awk -v a="$px" -v b="$2" -v c="$py" -v d="$3" -v e="$pz" -v f="$4" \
        'BEGIN{ if ((a-b)<-0.75||(a-b)>0.75||(c-d)<-0.75||(c-d)>0.75||(e-f)<-0.75||(e-f)>0.75) exit 1 }' \
        || fail "$1: the player is at $P_POS, expected near [$2,$3,$4]"
}

stand_start() { # in the_end at the pad
    ctl command "execute in minecraft:the_end run tp @s $SX.5 $SY $SZ.5" >/dev/null
    ctl wait 8 >/dev/null
    P_DIM=$(player_dim); P_POS=$(player_raw)
    [ "$P_DIM" = "minecraft:the_end" ] || fail "the player is in '$P_DIM' before a porter use, expected minecraft:the_end"
}

echo "artefact f799314: advanced porter (1000000 cap, 2000/tick receive, 8 targets, speedBonus 4, 1.5x start cost, calculateTime/4 countdown, deferred move); cross-dimension leg the_end (200,101,0) -> overworld (300,101,12): cost 100000*1.5=150000, countdown 50/4=12"

launch
arena minecraft:the_end

echo "== AP0: receivers place and a fresh advanced porter reads empty =="
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
place_block "$RECEIVER_BLOCK" "$AX" "$AY" "$AZ"
# Receiver B by setblock + readback: ctl place refused B three times from the pad
# ("no visible face", slice42-e2e-red1-placeb.log) although A placed by item above;
# the porter's resolution is the block lookup either way.
ctl command "execute in minecraft:the_end run setblock $BX $AY $AZ rftoolsutility:matter_receiver" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$BX" "$AY" "$AZ")" = "$RECEIVER_BLOCK" ] \
    || fail "receiver B did not read back at $BX,$AY,$AZ (got '$(block_name "$BX" "$AY" "$AZ")')"
hold "$ADV_ITEM"
ctl wait 6 >/dev/null
porter_read
[ "$P_ENERGY" = "0" ] && [ "$P_TARGET" = "none" ] && [ "$P_TIMER" = "-1" ] \
    && [ "$P_TARGETS" = "none,none,none,none,none,none,none,none" ] && [ "$P_SEL" = "-" ] \
    || fail "a fresh advanced porter reads energy=$P_ENERGY target=$P_TARGET timer=$P_TIMER targets=[$P_TARGETS] sel=$P_SEL, expected 0/none/-1/all-none/-: $REPLY"

echo "== AP1: sneak-clicks store A then B in slots 0/1; the first store selects =="
ctl command "execute in minecraft:the_end run tp @s $((AX - 2)).5 $AY $AZ.5" >/dev/null
ctl wait 8 >/dev/null
sneak_click "$AX" "$AY" "$AZ" west || fail "the sneak right-click on receiver A failed"
porter_read
[ "$P_TARGET" = "minecraft:the_end@[$AX, $AY, $AZ]" ] && [ "$P_SEL" = "0" ] \
    || fail "the first sneak-click did not store+select A (target=$P_TARGET sel=$P_SEL): $REPLY"
[ "$P_ENERGY" = "0" ] && [ "$P_TIMER" = "-1" ] \
    || fail "dialing changed the charge/countdown (energy=$P_ENERGY timer=$P_TIMER): $REPLY"
echo "  stored A: targets=[$P_TARGETS] sel=$P_SEL"
ctl command "execute in minecraft:the_end run tp @s $((BX - 2)).5 $AY $AZ.5" >/dev/null
ctl wait 8 >/dev/null
porter_read
echo "  pre-click B (after tp): target=$P_TARGET sel=$P_SEL targets=[$P_TARGETS]"
sneak_click "$BX" "$AY" "$AZ" west || fail "the sneak right-click on receiver B failed"
porter_read
[ "$P_TARGET" = "minecraft:the_end@[$AX, $AY, $AZ]" ] && [ "$P_SEL" = "0" ] \
    || fail "storing B moved the selection (target=$P_TARGET sel=$P_SEL): $REPLY"
case "$P_TARGETS" in
    "minecraft:the_end@[$AX, $AY, $AZ],minecraft:the_end@[$BX, $AY, $AZ],none,none,none,none,none,none") ;;
    *) fail "B did not land in slot 1 (targets=[$P_TARGETS]): $REPLY" ;;
esac
echo "  stored B: targets=[$P_TARGETS] sel=$P_SEL"

echo "== AP2: re-clicking A is a duplicate — no new slot, selection unmoved =="
ctl command "execute in minecraft:the_end run tp @s $((AX - 2)).5 $AY $AZ.5" >/dev/null
ctl wait 8 >/dev/null
sneak_click "$AX" "$AY" "$AZ" west || fail "the sneak right-click on receiver A (duplicate) failed"
porter_read
case "$P_TARGETS" in
    "minecraft:the_end@[$AX, $AY, $AZ],minecraft:the_end@[$BX, $AY, $AZ],none,none,none,none,none,none") ;;
    *) fail "the duplicate store changed the list (targets=[$P_TARGETS]): $REPLY" ;;
esac
[ "$P_SEL" = "0" ] || fail "the duplicate store moved the selection (sel=$P_SEL): $REPLY"

echo "== AP3: cycling moves the selection (chat path the wheel sends; sneak-use inert; wheel probed) =="
# Sneak-use is inert at this port (upstream opens its GUI there — the recorded GUI
# gap): shift held + use-item must not move the selection or spend charge.
ctl key shift down >/dev/null
ctl wait 3 >/dev/null
ctl use-item >/dev/null
ctl wait 2 >/dev/null
ctl key shift up >/dev/null
ctl wait 8 >/dev/null
porter_read
[ "$P_TARGET" = "minecraft:the_end@[$AX, $AY, $AZ]" ] && [ "$P_SEL" = "0" ] && [ "$P_ENERGY" = "0" ] \
    || fail "sneak-use moved the selection or spent charge (target=$P_TARGET sel=$P_SEL energy=$P_ENERGY): $REPLY"
echo "  sneak-use inert (sel=0, energy=0)"
porter_cycle_cmd next
porter_read
[ "$P_TARGET" = "minecraft:the_end@[$BX, $AY, $AZ]" ] && [ "$P_SEL" = "1" ] \
    || fail "porter-cycle next did not cycle A->B (target=$P_TARGET sel=$P_SEL): $REPLY"
echo "  porter-cycle next cycled A->B (sel=1)"
porter_cycle_cmd prev
porter_read
[ "$P_TARGET" = "minecraft:the_end@[$AX, $AY, $AZ]" ] && [ "$P_SEL" = "0" ] \
    || fail "porter-cycle prev did not cycle B->A (target=$P_TARGET sel=$P_SEL): $REPLY"
echo "  porter-cycle prev cycled B->A (sel=0)"
# Wheel probe: one notch up should cycle next through the client hook. Headless
# scroll-at may not reach the hook; either outcome is logged, and the chat path the
# wheel sends is then driven to the same selection either way.
before_target=$P_TARGET
ctl scroll-at 10 10 1 >/dev/null 2>&1 || true
ctl wait 10 >/dev/null
porter_read
if [ "$P_TARGET" = "minecraft:the_end@[$BX, $AY, $AZ]" ]; then
    echo "  wheel drive worked headless: scroll-at cycled A->B (sel=1)"
    porter_cycle_cmd prev
    porter_read
    [ "$P_SEL" = "0" ] || fail "settling back to A after the wheel probe failed (sel=$P_SEL): $REPLY"
else
    echo "  wheel drive did not cycle headless (target=$P_TARGET sel=$P_SEL, was $before_target); the client hook is wired to the same porter-cycle command driven above/below"
    porter_cycle_cmd next
    porter_read
    [ "$P_TARGET" = "minecraft:the_end@[$BX, $AY, $AZ]" ] && [ "$P_SEL" = "1" ] \
        || fail "the chat cycle path did not cycle A->B (target=$P_TARGET sel=$P_SEL): $REPLY"
    porter_cycle_cmd prev
    porter_read
    [ "$P_SEL" = "0" ] || fail "settling back to A failed (sel=$P_SEL): $REPLY"
fi

echo "== AP4: cross-dimension store, cycle to it, survival teleport (150000 spent, 50/4 countdown) =="
# Receiver C in the overworld: floor + setblock (resolution is the block lookup), read back.
ctl command "execute in minecraft:overworld run tp @s $((CX - 2)).5 $((CY + 1)) $CZ.5" >/dev/null
ctl wait 30 >/dev/null
arena_c_loaded=false
for _ in $(seq 1 40); do
    if [ "$(ctl block "$CX" "$CY" "$CZ" | jq -r '.loaded // false')" = true ]; then arena_c_loaded=true; break; fi
    ctl wait 5 >/dev/null
done
[ "$arena_c_loaded" = true ] || fail "the overworld C chunk never loaded"
ctl command "execute in minecraft:overworld run fill $((CX - 4)) $((CY - 1)) $((CZ - 4)) $((CX + 4)) $((CY - 1)) $((CZ + 4)) minecraft:stone" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run setblock $CX $CY $CZ rftoolsutility:matter_receiver" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$CX" "$CY" "$CZ")" = "$RECEIVER_BLOCK" ] \
    || fail "receiver C did not read back at $CX,$CY,$CZ (got '$(block_name "$CX" "$CY" "$CZ")')"
# Settle on the floor by C and prove the parsed position before clicking (the first
# cross-dimension click raced the switch: slice42-e2e-red5-clickc.log).
ctl command "execute in minecraft:overworld run tp @s $((CX - 2)).5 $CY $CZ.5" >/dev/null
ctl wait 12 >/dev/null
P_DIM=$(player_dim); P_POS=$(player_raw)
[ "$P_DIM" = "minecraft:overworld" ] || fail "the player is in '$P_DIM' before the C click, expected minecraft:overworld"
near "pre-click C stand" "$((CX - 2)).5" "$CY" "$CZ.5"
clicked_c=false
for attempt in 1 2 3; do
    if sneak_click "$CX" "$CY" "$CZ" west; then clicked_c=true; break; fi
    echo "  C sneak-click attempt $attempt failed; re-standing and retrying" >&2
    ctl command "execute in minecraft:overworld run tp @s $((CX - 2)).5 $CY $CZ.5" >/dev/null
    ctl wait 12 >/dev/null
done
[ "$clicked_c" = true ] || fail "the sneak right-click on receiver C failed three times"
porter_read
case "$P_TARGETS" in
    *"minecraft:overworld@[$CX, $CY, $CZ]"*) ;;
    *) fail "C did not join the stored list (targets=[$P_TARGETS]): $REPLY" ;;
esac
[ "$P_SEL" = "0" ] || fail "storing C moved the selection (sel=$P_SEL): $REPLY"
# Cycle forward until C is selected (slots A,B,C — at most two steps from A).
tries=0
while [ "$P_SEL" != "2" ] && [ "$tries" -lt 3 ]; do
    porter_cycle_cmd next
    porter_read
    tries=$((tries + 1))
done
[ "$P_SEL" = "2" ] && [ "$P_TARGET" = "minecraft:overworld@[$CX, $CY, $CZ]" ] \
    || fail "cycling never selected C (target=$P_TARGET sel=$P_SEL): $REPLY"
echo "  C stored in slot 2 and selected (sel=2)"
porter_set minecraft:overworld "$CX" "$CY" "$CZ" 1000000
porter_read
[ "$P_ENERGY" = "1000000" ] && [ "$P_TARGET" = "minecraft:overworld@[$CX, $CY, $CZ]" ] && [ "$P_TIMER" = "-1" ] \
    || fail "porter-set did not stage the charged cross-dimension porter (energy=$P_ENERGY target=$P_TARGET timer=$P_TIMER): $REPLY"

echo "== survival from here: the teleport leg =="
ctl command "gamemode survival" >/dev/null
ctl wait 6 >/dev/null
ctl key shift up >/dev/null 2>&1 || true
stand_start
near "start" "$SX.5" "$SY" "$SZ.5"
ctl use-item >/dev/null
ctl wait 2 >/dev/null
porter_read
echo "  after use: energy=$P_ENERGY timer=$P_TIMER (spend at start; countdown 50/4=12)"
[ "$P_ENERGY" = "850000" ] \
    || fail "the cross-dimension start did not spend 150000 at once (energy=$P_ENERGY, expected 850000 = 1000000-100000*1.5): $REPLY"
case "$P_TIMER" in
    ''|*[!0-9-]*) fail "the countdown timer did not parse (timer=$P_TIMER): $REPLY" ;;
esac
if [ "$P_TIMER" -lt 1 ] || [ "$P_TIMER" -gt 12 ]; then
    fail "the countdown after use reads timer=$P_TIMER, expected 1..=12 (calculateTime 50 / speedBonus 4): $REPLY"
fi
timer_first=$P_TIMER
arrived=false
for _ in $(seq 1 20); do
    ctl wait 4 >/dev/null
    if [ "$(player_dim)" = "minecraft:overworld" ]; then arrived=true; break; fi
done
P_DIM=$(player_dim); P_POS=$(player_raw)
echo "  arrival check: dimension=$P_DIM position=$P_POS (first parsed timer $timer_first)"
if [ "${SELFTEST:-0}" = 1 ] && [ "${SELFTEST_AT:-}" = arrival ]; then
    if [ "$P_DIM" = "minecraft:overworld" ]; then
        fail "SELFTEST arrival: the player crossed to $P_DIM at $P_POS, expected it to stay in the_end (the inverted assertion proves the arrival can fail)"
    fi
fi
[ "$arrived" = true ] || fail "the player never crossed dimensions (dimension=$P_DIM position=$P_POS)"
[ "$P_DIM" = "minecraft:overworld" ] || fail "the player is in '$P_DIM', expected minecraft:overworld"
near "cross-dimension arrival" "$CX.5" "$((CY + 1))" "$CZ.5"
porter_read
[ "$P_ENERGY" = "850000" ] && [ "$P_TIMER" = "-1" ] \
    || fail "after the teleport the porter reads energy=$P_ENERGY timer=$P_TIMER, expected 850000/-1: $REPLY"
[ "$P_TARGET" = "minecraft:overworld@[$CX, $CY, $CZ]" ] && [ "$P_SEL" = "2" ] \
    || fail "the teleport changed the selection (target=$P_TARGET sel=$P_SEL): $REPLY"

echo "== AP5: a charged advanced porter with no selection is inert (the control) =="
porter_set none 0 0 0 1000000
porter_read
[ "$P_ENERGY" = "1000000" ] && [ "$P_TARGET" = "none" ] && [ "$P_SEL" = "-" ] \
    || fail "porter-set none did not stage the control (energy=$P_ENERGY target=$P_TARGET sel=$P_SEL): $REPLY"
case "$P_TARGETS" in
    *"minecraft:overworld@[$CX, $CY, $CZ]"*) ;;
    *) fail "clearing the selection dropped the stored list (targets=[$P_TARGETS]): $REPLY" ;;
esac
ctl command "execute in minecraft:overworld run tp @s $SX.5 $((SY + 5)) $SZ.5" >/dev/null 2>&1 || true
# Stand back in the_end for a like-for-like parsed position.
ctl command "execute in minecraft:the_end run tp @s $SX.5 $SY $SZ.5" >/dev/null
ctl wait 8 >/dev/null
P_DIM=$(player_dim); P_POS=$(player_raw)
ctl use-item >/dev/null
ctl wait 40 >/dev/null
P_DIM=$(player_dim); P_POS=$(player_raw)
echo "  target-less: dimension=$P_DIM position=$P_POS"
near "target-less advanced porter moved the player" "$SX.5" "$SY" "$SZ.5"
porter_read
[ "$P_ENERGY" = "1000000" ] && [ "$P_TIMER" = "-1" ] \
    || fail "the target-less advanced porter spent or armed (energy=$P_ENERGY timer=$P_TIMER): $REPLY"

echo "== AP6: unknown id refused; porter-cycle refuses the basic porter =="
hold "$BASIC_ITEM"
ctl wait 6 >/dev/null
porter_set minecraft:the_end "$AX" "$AY" "$AZ" 200000
porter_read 200000
[ "$P_ENERGY" = "200000" ] && [ "$P_TARGET" = "minecraft:the_end@[$AX, $AY, $AZ]" ] \
    || fail "the basic porter control did not stage (energy=$P_ENERGY target=$P_TARGET): $REPLY"
ctl chat "/rftoolsutility porter-cycle next" >/dev/null
ctl wait 6 >/dev/null
REFUSAL=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 "porter-cycle is for the advanced" || true)
[ -n "$REFUSAL" ] || fail "porter-cycle on the basic porter was not refused with its gate line"
echo "  refusal: $REFUSAL"
porter_read 200000
[ "$P_TARGET" = "minecraft:the_end@[$AX, $AY, $AZ]" ] \
    || fail "the refused cycle moved the basic porter's dial (target=$P_TARGET): $REPLY"
if refusal=$(ctl give rftoolsutility:not_a_porter 1 2>&1); then rc=0; else rc=$?; fi
echo "  give: rc=$rc $refusal"
[ "$rc" -ne 0 ] || [[ "$refusal" == *"Unknown"* ]] \
    || fail "an unknown porter id was not refused: $refusal"

echo "PASS: a fresh advanced porter reads 0/1000000 with an empty 8-slot list; sneak-clicks store receivers (first store selects, duplicates refused a slot); sneak-use is inert and the chat cycle path (next/prev, wheel probed) moves the parsed selection; a survival cross-dimension teleport spends 150000 at once (1000000 -> 850000) under a 50/4=12 countdown and lands parsed in minecraft:overworld at the receiver; a selection-less advanced porter is inert; the basic porter and unknown ids are refused their cycles/gives; SELFTEST_AT=arrival inverts the crossing and fails."
