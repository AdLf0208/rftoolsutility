#!/usr/bin/env bash
# In-game check for RFTools Utility: the tank fills and drains a whole bucket at
# a time, holds 32,000 mB of one fluid, shows its contents as the jar's own fill
# level, and its contents travel on the block's item when it is broken (slice 2);
# the crafter runs a taught recipe from its buffer and chains one result into the
# next (slice 3); and the spawner spawns the mob its carried recipe names, for that
# recipe's own RF cost (slice 4).
#
# Every mod command is typed with `ctl chat "/cmd"`: the chat path reaches the
# command dispatcher the SDK's `register_commands`/`run_mod_command` register into
# (the retired bundle needed chat to reach `perform_command`).
#
# The End, in the void at x=200 (away from the central island and the ambient
# item entities of a generated level). The tank stands at x=202 on the stone
# floor; the cauldron of the differential at x=202, z=-8.
#
# GAME must be a game built with THIS package (flat SDK `.hmod`, mod API 0.2):
# `horizon-launcher native-build <port> --instance <i> --trust-native-code`, or
# the instance the launcher installed it into. `--dev-mod` is not used: the
# package carries its own assets/ and data/, and a dev-loaded folder would run
# the content without the native part (a tank with no block entity).
#
# Default run:
#  A  a tank placed from its item is empty: 0/32,000 mB, level 0
#  B  a water bucket fills exactly 1,000 mB, the hand becomes an empty bucket,
#     and the block's own state rises to level 1
#  C  an empty bucket drains exactly 1,000 mB back, the hand becomes a water
#     bucket, and the level falls to 0
#  D  at 31,500 mB one more bucket does not fit (500 mB of room), and the level
#     is 8
#  E  /rftoolsutility tank water 40,000 clamps to the 32,000 mB capacity
#  F  a lava bucket into a water tank does nothing (no fluid, no hand swap)
#  G  an empty bucket on an empty tank does nothing (no water bucket appears)
#  H  a vanilla cauldron takes the same water bucket (the harness's bucket click
#     works, so the tank's refusals above are the tank's)
#  I  the tank keeps its fluid across save + quit + relaunch, and the tick puts
#     the level back on the block
#  J  a broken tank's item carries the tank's contents: a survival break of a
#     tank holding 5,000 mB of water drops one tank whose Item tag has
#     `minecraft:block_entity_data` with that fluid and amount
#  K  that item, picked up and placed again, is a tank holding 5,000 mB of water
#     at level 2 (the contents came back)
#  L  an empty tank's item carries no block-entity data, and placing it gives an
#     empty tank (the same three assertions, inverted)
#  M  an item doctored to 99,999 mB places a tank clamped to the 32,000 mB
#     capacity (upstream's `FluidTank.setFluid` clamp), level 8
#  N  a crafter placed from its item is empty, knows no recipe, holds no FE and
#     has the template's horizontal facing state
#  O  a recipe is taught from the engine's own crafting table and an id the
#     table does not hold (or a slot past the machine's two) is refused
#  P  with no energy nothing is crafted
#  Q  5,000 FE and three oak logs become 12 oak planks for exactly 300 FE
#  R  an input the recipe does not take stays put and costs no energy
#  S  a full output buffer refuses the operation: no item consumed, no energy
#  T  chained crafting in `mode int`: four logs become four crafting tables
#     inside the machine, for 400 FE (no planks are ever inserted; upstream
#     charges per cycle, and a cycle runs each taught recipe once)
#  U  a broken crafter keeps its taught recipes, its buffer and its energy on its
#     own item, and placing it back restores them
#  V  the crafter's loot table is gated by `minecraft:needs_iron_tool`: a wooden
#     pickaxe breaks it and drops nothing, an iron pickaxe drops it (the control)
#  W  a spawner placed from its item knows no mob, holds no FE and holds no matter, has
#     the template's horizontal facing state, and the 70 carried spawner recipes are in
#     force (the `recipes` readout)
#  X  a mob no recipe names is refused, and `minecraft:zombie` is set from its own
#     recipe: 800 FE a spawn and the recipe's three matter amounts
#  Y  with no energy the spawner spawns nothing and its buffer does not change (the
#     counterfactual for Z)
#  Y1 800 FE with the three matter stores **empty** spawns nothing and keeps its 800 FE:
#     the matter gate (0.2.5 spent the FE and spawned without any matter)
#  Y2 one matter type one unit short (0.1/0.2/19.9 of 0.1/0.2/20) still spawns nothing and
#     spends neither the FE nor the matter
#  Z  exactly the recipe's matter (0.1/0.2/20) and its 800 FE spawn exactly one zombie
#     within 12 blocks, leave 0 FE and empty the three stores
#  Z2 a surplus (1.1/1.2/21 of 0.1/0.2/20) spawns one more zombie and leaves exactly 1 in
#     every store, so each is short by its own amount; re-setting the same mob keeps them
#  AA `minecraft:blaze` costs its own recipe's 1,000 FE and its own matter (0.1/0.5/30),
#     and setting a new mob clears the previous mob's matter
#  AB a broken spawner's item carries its mob, its numbers and its matter, and placing it
#     back restores them
#  AC a crafter3 keeps eight recipes (an eighth taught, a ninth refused with the tier's
#     count) and, stocked for eight cycles and charged exactly 800 FE, runs exactly eight
#     cycles: all eight products present at 8x their craft count and 0 FE left
#  AD a crafter2 keeps four recipes and refuses a fifth slot with its own count
#  AE the same eight teaches, the same stock and the same 800 FE on a crafter1 (the
#     counterfactual): only its two recipes are taught, only their two products appear
#  AF a survival break of the taught crafter3 drops an item carrying all eight recipes in
#     `minecraft:block_entity_data`, and placing it back keeps them and its buffer
#  AG the same crafter and spawner stand at the same x,y,z in the End and in the Overworld;
#     only the End pair is fed, and only the End pair acts: its three logs become twelve
#     planks for 300 FE, its 800 FE and its matter spawn one zombie at its own spawn point,
#     and the unfed Overworld twin keeps its buffer, its energy, its matter and its spawn
#     point empty
#  AH a matter beamer placed from its item is unlinked, empty and dark; a link must name a
#     spawner within eight blocks (a stone block and a 12-block target refused) and linking it
#     to itself unlinks it; 4,000 FE and eight of the zombie recipe's item1 (rotten flesh) make
#     two sends of 2,000 FE each: six left, sent=2, store 2,0,0; item2 (dirt) makes 2,2,0; the
#     living item3 (beef, a 1.5 yield) makes 2,2,3; a material the recipe does not take
#     (cobblestone) is refused with no item and no FE spent; 0 FE sends nothing; no redstone
#     sends nothing and goes dark; an empty slot clears the glow; a broken beamer's item carries
#     its destination, material and energy back
#
# SELFTEST=1 flips B's assertion (the tank must still read 0 mB), proving the
# scenario can fail: it prints FAIL and exits non-zero.
# SELFTEST=1 SELFTEST_AT=restore flips K's assertion instead (the restored tank
# must read 0 mB), which is slice 2's own fail-capable leg.
# SELFTEST=1 SELFTEST_AT=craft flips Q's assertion (the crafter must have made
# nothing and spent nothing), which is slice 3's own fail-capable leg.
# SELFTEST=1 SELFTEST_AT=spawn flips Z's assertion (the spawner must have spawned
# nothing and spent nothing, matter included), which is slice 4's own fail-capable leg.
# SELFTEST=1 SELFTEST_AT=tiers flips AC's assertion (the crafter3 must have crafted
# nothing and spent nothing), which is slice 5's own fail-capable leg.
# SELFTEST=1 SELFTEST_AT=dimension flips AG's assertion (the End spawner must have spawned
# nothing at its own spawn point), which is slice 6's own fail-capable leg.
# SELFTEST=1 SELFTEST_AT=gate flips Y1's assertion (800 FE with no matter must have
# spawned anyway), which is slice 7's own fail-capable leg.
# SELFTEST=1 SELFTEST_AT=beamer flips AH2's assertion (the beamer's two sends must have
# added no matter), which is slice 8's own fail-capable leg.
# SELFTEST=1 SELFTEST_AT=dial_check flips AI9's assertion (a 3,000 FE receiver's check must
# have charged nothing), which is slice 69's own fail-capable leg.
# SELFTEST=1 SELFTEST_AT=environmental_players flips AI10's assertion (the whitelisted player
# must have read no effect), which is slice 71's own fail-capable leg.
# SELFTEST=1 SELFTEST_AT=tablet_redstone flips AI11's assertion (the tablet must have read no
# redstone line), which is slice 72's own fail-capable leg.
# SELFTEST=1 SELFTEST_AT=tablet_monitor flips AI12's assertion (the tablet must have read no
# block-monitor line), which is slice 76's own fail-capable leg.
# SELFTEST=1 SELFTEST_AT=wire flips AJ's assertion (the fed wire chain's far lamp must have
# stayed dark), which is the wire family's re-verification at 7ec3f5b (slice 74).
# SELFTEST=1 SELFTEST_AT=tank_filter flips AK2's assertion (the lava click must have been
# accepted while the filter slot holds a water bucket).
#
# The tank's filter phase (AK) uses the tank's own one-slot content menu:
# an empty-hand click opens it on the integrated screen and `ctl click-slot`
# puts a water bucket into (or takes it out of) the filter slot.
#
# CONTROL=1 runs the same scenario on the Nightly WITHOUT this package
# (CONTROL_GAME, exported by launcher-game.sh): the tank item is not there, so A
# fails and the log says what it proved.
set -Eeuo pipefail
export LC_ALL=C
[ -z "${RFU_DEBUG:-}" ] || set -x

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
# Both binaries come from the campaign pin (0a875da): GAME from `gh-slice.sh prepare (hosted)`,
# CTL from the same export.
CTL=${CTL:-}
GAME=${GAME:-}   # a launcher-built game carrying this package (see the header)
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SOCK=${SOCK:-/tmp/opencode/rftoolsutility-e2e.sock}
# `/tmp` is a 7.5 GB tmpfs on the campaign box; the launcher's export sets `E2E_TMP` to a
# folder on /home, so the scratch home goes there when it is set.
SCRATCH_ROOT=${E2E_TMP:-/tmp/opencode}
SELFTEST=${SELFTEST:-0}
SELFTEST_AT=${SELFTEST_AT:-fill}
# SELFTEST is either 1 (the generic inversion; SELFTEST_AT picks the family,
# fill by default) or a family name (the workflow's SELFTEST_NAME form).
selftest_at() { # selftest_at FAMILY: this family's inverted assertion is active
    [ "${SELFTEST:-0}" != 0 ] || return 1
    if [ "${SELFTEST:-0}" = 1 ]; then
        [ "${SELFTEST_AT:-fill}" = "$1" ]
    else
        [ "$SELFTEST" = "$1" ]
    fi
}
CONTROL=${CONTROL:-0}
KEEP=${KEEP:-0}
WORLD=RFToolsUtilityE2E
X0=200
SX=$((X0 + 2))
EXPECT_CAPACITY=32000
BUCKET=1000
BLOCK=rftoolsutility:tank
WATER_BUCKET=minecraft:water_bucket
LAVA_BUCKET=minecraft:lava_bucket
EMPTY_BUCKET=minecraft:bucket
CAULDRON=minecraft:cauldron
CRAFTER=rftoolsutility:crafter1
TIER2_BLOCK=rftoolsutility:crafter2
TIER3_BLOCK=rftoolsutility:crafter3
SPAWNER_BLOCK=rftoolsutility:spawner
BEAMER_BLOCK=rftoolsutility:matter_beamer
SZ=3   # the spawner's z in the arena: clear of the tank's and the crafter's cells
ZC2=16  # slice 6: the two-dimension phase's crafter twins (the arena floor runs to z=20)
ZS2=18  # ... its spawner twins, facing south so the spawn point is z=19

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -n "$CTL" ] || { echo "set CTL= to the horizon-ctl of this pin (hosted workflow env (gh-slice.sh))" >&2; exit 1; }
[ -n "$GAME" ] || { echo "set GAME= to a game built with this package: horizon-launcher native-build $PORT --instance <i> --trust-native-code" >&2; exit 1; }
if [ "$CONTROL" = 1 ]; then
    [ -n "${CONTROL_GAME:-}" ] || { echo "set CONTROL_GAME= to the unmodded Nightly game" >&2; exit 1; }
    GAME=$CONTROL_GAME
fi
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

SCRATCH=$(mktemp -d "$SCRATCH_ROOT/rftoolsutility-home.XXXXXX")
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"
# Screenshots are part of the default leg (owner ruling 2026-12-19): the workflow exports
# SHOT_DIR (its e2e-shots/ artifact path); a local run keeps them in scratch.
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
say() { ctl chat "/$1" >/dev/null; }
fail() { echo "FAIL: $*" >&2; ctl logs --lines 60 >&2 || true; exit 1; }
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

launch() { # launch [WORLD]
    local world=${1:-$WORLD}
    rm -f "$SOCK"
    cd "$SCRATCH"
    # --offscreen, not --headless: the default leg captures a screenshot, and the pin's
    # `--headless` means no GPU ("no screenshots"); offscreen renders without a window.
    local args=(--game "$GAME" --world "$world" --seed 20261105 --creative --offscreen
                --wait --resources "$RES")
    "$CTL" --socket "$SOCK" launch "${args[@]}" >/dev/null
    ctl wait-ready 120
    ctl wait 40
}

# `ctl block` answers {pos, block, state, loaded}; the state is a string such as
# `rftoolsutility:tank[level=1]`.
block_name() { ctl block "$1" "$2" "$3" | jq -r '.block // empty'; }
block_level() { ctl block "$1" "$2" "$3" | jq -r '.state // empty' | sed -n 's/.*\[level=\([0-9]*\)\].*/\1/p'; }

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
    ctl command "execute in minecraft:the_end run tp @s $X0.5 101 0.5" >/dev/null
    ctl wait 20
    [ "$(block_name "$X0" 100 0)" = "minecraft:stone" ] || fail "the arena floor is not stone"
    [ "$(block_name "$X0" 101 0)" = "minecraft:air" ] || fail "the arena air above the floor is not air"
}

# `/rftoolsutility info X Y Z`: the line, then the parsed fields.
NONCE=0
info() { # info X Y Z
    NONCE=$((NONCE + 1))
    say "rftoolsutility info $1 $2 $3 $NONCE"
    ctl wait 12 >/dev/null
    INFO_LINE=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 "nonce=$NONCE" || true)
    [ -n "$INFO_LINE" ] || fail "no fresh /rftoolsutility info reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_info.py" "$INFO_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the info line did not parse: $INFO_LINE"
    echo "  $INFO_LINE" >&2
    echo "  parsed: fluid=$FLUID amount=$AMOUNT/$CAPACITY level=$LEVEL held=$HELD_ITEM x$HELD_COUNT" >&2
}

expect_amount() { [ "$AMOUNT" = "$1" ] || fail "the tank holds $AMOUNT mB, expected $1"; }
expect_level() { [ "$LEVEL" = "$1" ] || fail "the block's level is $LEVEL, expected $1"; }
expect_held() { [ "$HELD_ITEM" = "$1" ] || fail "the hand holds $HELD_ITEM, expected $1"; }
expect_block_level() { # expect_block_level X Y Z LEVEL
    local got
    got=$(block_level "$1" "$2" "$3")
    [ "$got" = "$4" ] || fail "the block state at $1,$2,$3 has level '$got', expected $4"
}

# Hold one item in the first hotbar slot and select it.
hold() { # hold ITEM [COUNT]
    ctl command "item replace entity @s hotbar.0 with $1 ${2:-1}" >/dev/null
    ctl wait 4 >/dev/null
    ctl select 1 >/dev/null
    ctl wait 2 >/dev/null
}

# Click ITEM from the hand down onto the floor under X Y Z. Retries the click twice: the
# client's selection and aim settle a tick or two after a teleport, and a `place` that lands
# before that is refused by the server (seen once, on the tank's doctored-item phase).
# `ctl place` refuses a target a mob or a dropped item stands on ("the block did not
# change (blocked by an entity, or the item cannot be placed)"). Clear the two blocks around
# the target and try again: the arena's own floor lets the End's endermen wander in over a
# long run, which cost a run here.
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

# `ctl place --item` places from the hotbar only, and a machine broken while its buffer holds
# items drops those beside it, so `ctl collect` can fill the hotbar and leave the machine's own
# item in the main inventory (AF hit exactly that). Free the last hotbar slot and put the carried
# stack there with the game's own `item` command: `container.<slot>` names a player's raw
# inventory slot, and `from` copies, which is all a placement needs.
hold_carried() { # hold_carried ITEM
    local item=$1 slot
    if ctl inventory | jq -e "[.hotbar[] | select(.item == \"$item\")] | length >= 1" >/dev/null 2>&1; then
        return 0
    fi
    slot=$(ctl inventory | jq -r --arg i "$item" '[.main[] | select(.item == $i)][0].slot // empty')
    [ -n "$slot" ] || fail "the carried $item is in no inventory slot: $(ctl inventory | jq -c '{hotbar,main}')"
    ctl command "item replace entity @s hotbar.8 with minecraft:air" >/dev/null
    ctl wait 4 >/dev/null
    ctl command "item replace entity @s hotbar.8 from entity @s container.$slot" >/dev/null
    ctl wait 6 >/dev/null
    ctl inventory | jq -e "[.hotbar[] | select(.item == \"$item\")] | length >= 1" >/dev/null \
        || fail "the carried $item did not reach the hotbar: $(ctl inventory | jq -c '{hotbar,main}')"
}

# Place ITEM from the player's hand at X Y Z (the player stands two blocks west).
place_block() { # place_block ITEM X Y Z
    local item=$1 x=$2 y=$3 z=$4 name="" attempt
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 $y $z.5" >/dev/null
    ctl wait 8 >/dev/null
    # Slot 10's long leg reaches the teleporter phase after the spawner/beamer breaks and the
    # two-dimension fills. By then the support under a late target can be gone and an enderman can
    # stand on it: `ctl place` then either refuses with "no visible face … against" or silently
    # answers "Could not set the block" in chat. Restore the floor, clear entities, and verify the
    # block that actually ended up there — the old helper trusted the command's exit status and
    # let both flakes reach an assertion as "block is air".
    ctl command "execute in minecraft:the_end run setblock $x $((y - 1)) $z minecraft:stone" >/dev/null
    ctl wait 4 >/dev/null
    hold "$item"
    for attempt in 1 2 3; do
        if [ "$attempt" -gt 1 ]; then
            # Retry from another side: run 49659126538 proved a tank at
            # [202,101,12] occludes the west stance for [203,101,12] ("no
            # face ... is visible from here: rftoolsutility:tank ... is in
            # the way"), and the x-1 stance stands inside that cell. South
            # on attempt 2, north on attempt 3.
            if [ "$attempt" -eq 2 ]; then
                ctl command "execute in minecraft:the_end run tp @s $x.5 $y $((z + 2)).5" >/dev/null
            else
                ctl command "execute in minecraft:the_end run tp @s $x.5 $y $((z - 2)).5" >/dev/null
            fi
            ctl wait 12 >/dev/null
        fi
        clear_at "$x" "$y" "$z" 2
        local look_reply=""
        look_reply=$(ctl look-at-block "$x" $((y - 1)) "$z" up 2>&1) || true
        ctl wait 2 >/dev/null
        local reply=""
        reply=$(ctl place "$x" "$y" "$z" --item "$item" 2>&1) || true
        ctl wait 8 >/dev/null
        name=$(block_name "$x" "$y" "$z")
        [ "$name" = "$item" ] && return 0
        echo "  place attempt $attempt: $x,$y,$z reads '$name', look: $(tr -d '\n' <<<"$look_reply" | cut -c1-160), place reply: $(tr -d '\n' <<<"$reply" | cut -c1-240), retrying" >&2
        ctl command "execute in minecraft:the_end run setblock $x $((y - 1)) $z minecraft:stone" >/dev/null
        ctl wait 4 >/dev/null
        hold "$item"
    done
    fail "$item did not place at $x,$y,$z (last '$name')"
}

place_tank() { # place_tank X Y Z
    place_block "$BLOCK" "$1" "$2" "$3"
}

# Right-click the tank from two blocks away, holding ITEM.
click_with() { # click_with X Y Z ITEM
    local x=$1 y=$2 z=$3
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    hold "$4"
    ctl interact "$x" "$y" "$z" >/dev/null
    ctl wait 12 >/dev/null
}

set_tank() { # set_tank X Y Z FLUID MB
    say "rftoolsutility tank $1 $2 $3 $4 $5"
    ctl wait 12 >/dev/null
    ctl messages 8 | jq -r '.chat[]' | grep -m1 'Tank at' >&2 || true
}

# A survival break: the drop path (block_drops) does not fire for a creative
# break, so the contents-on-the-item phases switch the player to survival and
# hold the tank's own tool.
break_block() { # break_block X Y Z TOOL
    local x=$1 y=$2 z=$3
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    hold "$4"
    ctl break "$x" "$y" "$z" >/dev/null || fail "ctl break at $x,$y,$z failed"
    ctl wait 10 >/dev/null
    local got
    got=$(block_name "$x" "$y" "$z")
    [ "$got" = "minecraft:air" ] || fail "the block at $x,$y,$z is '$got' after the break, expected air"
}

# The chat line `/data get entity @s Inventory` replies for everything the player carries: an
# item's own components ride with it, in whichever slot picked it up. (`SelectedItem` reads the
# hotbar only, and a collected drop can land in the main inventory — that flaked AF once, where
# the line read back as the iron pickaxe the break held.)
held_item_line() { # held_item_line [ITEM]
    local item=${1:-$BLOCK} line
    ctl command "data get entity @s Inventory" >/dev/null
    ctl wait 6 >/dev/null
    line=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 'has the following entity data' || true)
    if [[ "$line" == *"id: \"$item\""* ]]; then printf '%s\n' "$line"; fi
}

# Collect the drop (`ctl collect` walks to it), then stand on its block as a fallback.
pick_up() { # pick_up X Y Z [ITEM]
    local item=${4:-$BLOCK}
    ctl collect 8 >/dev/null 2>&1 || true
    ctl wait 10 >/dev/null
    if ! ctl inventory | jq -e "[.hotbar[], .main[] | select(.item == \"$item\")] | length >= 1" >/dev/null; then
        ctl command "execute in minecraft:the_end run tp @s $1.5 $2 $3.5" >/dev/null
        ctl wait 20 >/dev/null
    fi
    ctl inventory | jq -e "[.hotbar[], .main[] | select(.item == \"$item\")] | length >= 1" >/dev/null \
        || fail "the broken block's $item item was not picked up: $(ctl inventory | jq -c '{hotbar,main}')"
}

# Place the tank item the player already carries. Never `/item replace` here:
# that hands a fresh, empty tank and proves nothing about the carried one.
place_kept() { # place_kept X Y Z [ITEM]
    local x=$1 y=$2 z=$3 item=${4:-$BLOCK}
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    hold_carried "$item"
    try_place "$item" "$x" "$y" "$z"
    ctl wait 6 >/dev/null
    [ "$(block_name "$x" "$y" "$z")" = "$item" ] || fail "the carried $item did not place at $x,$y,$z"
}


# ---------------------------------------------------------------------------
# The crafter (slice 3): readouts and the harness's controls
# ---------------------------------------------------------------------------

# `/rftoolsutility crafter X Y Z`, parsed into C_ENERGY/C_CAP/C_SPEED/C_MODE/C_KEEP/
# C_RECIPES/C_IN/C_OUT.
crafter() { # crafter X Y Z
    NONCE=$((NONCE + 1))
    say "rftoolsutility crafter $1 $2 $3 $NONCE"
    ctl wait 12 >/dev/null
    local line
    line=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 "nonce=$NONCE" || true)
    [ -n "$line" ] || fail "no fresh /rftoolsutility crafter reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_crafter.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the crafter line did not parse: $line"
    echo "  $line" >&2
}

# Run a crafter control and keep its own reply (the newest `/rftoolsutility:` line, after a
# 12-tick wait); the caller asserts on that text and on the readout that follows.
control() { # control ARGS…
    say "rftoolsutility $*"
    ctl wait 12 >/dev/null
    # `ctl messages` lists the newest line first, so `-m1` is this command's own reply.
    REPLY=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 '/rftoolsutility' || true)
    echo "  $REPLY" >&2
}

teach() { control recipe "$@"; }
set_slot() { control buffer "$@"; }
set_energy() { control energy "$@"; }
set_setting() { control setting "$@"; }
set_mob() { control mob "$@"; }

expect_energy() { [ "$C_ENERGY" = "$1" ] || fail "the crafter holds $C_ENERGY FE, expected $1"; }
expect_recipes() { [ "$C_RECIPES" = "$1" ] || fail "the crafter's recipes read '$C_RECIPES', expected '$1'"; }
expect_in() { [ "$C_IN" = "$1" ] || fail "the crafter's buffer reads '$C_IN', expected '$1'"; }
expect_out() { [ "$C_OUT" = "$1" ] || fail "the crafter's output reads '$C_OUT', expected '$1'"; }
# The total number of ITEM in the crafter's input buffer, across however many slots (and
# however they merged): `in_total minecraft:crafting_table`.
in_total() { # in_total ITEM
    printf '%s' "$C_IN" | tr ';' '\n' | sed -n "s/.*=$1x\([0-9]*\)$/\1/p" \
        | awk '{sum += $1} END {print sum + 0}'
}
in_has() { [[ "$C_IN" == *"$1"* ]] || fail "the crafter's buffer '$C_IN' does not hold '$1'"; }


# ---------------------------------------------------------------------------
# The spawner (slice 4): its readout, its mob setting and the mobs it spawns
# ---------------------------------------------------------------------------

# `/rftoolsutility spawner X Y Z`, parsed into S_ENERGY/S_CAP/S_MOB/S_COST/S_NEEDS/
# S_MATTER/S_SPAWNED/S_NONCE.
spawner() { # spawner X Y Z
    NONCE=$((NONCE + 1))
    say "rftoolsutility spawner $1 $2 $3 $NONCE"
    ctl wait 12 >/dev/null
    local line
    line=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 "nonce=$NONCE" || true)
    [ -n "$line" ] || fail "no fresh /rftoolsutility spawner reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_spawner.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the spawner line did not parse: $line"
    echo "  $line" >&2
}

expect_spawn_energy() { [ "$S_ENERGY" = "$1" ] || fail "the spawner holds $S_ENERGY FE, expected $1"; }
expect_mob() { [ "$S_MOB" = "$1" ] || fail "the spawner's mob reads '$S_MOB', expected '$1'"; }
expect_cost() { [ "$S_COST" = "$1" ] || fail "the spawner's cost reads '$S_COST', expected '$1'"; }
expect_needs() { [ "$S_NEEDS" = "$1" ] || fail "the spawner's matter needs read '$S_NEEDS', expected '$1'"; }
expect_matter() { [ "$S_MATTER" = "$1" ] || fail "the spawner's matter reads '$S_MATTER', expected '$1'"; }
expect_spawned() { [ "$S_SPAWNED" = "$1" ] || fail "the spawner has spawned $S_SPAWNED mobs, expected $1"; }

# `/rftoolsutility matter X Y Z a b c`: what a matter beamer's successful send adds to the
# three stores (`SpawnerTileEntity.addMatter`), capped at `maxMatterStorage`; a negative amount
# drains a store. The beamer block itself is a later slice, so this is the harness's route to
# the store the gate reads.
feed_matter() { control matter "$@"; }

# Empty the three stores before a phase states its own precondition: the command adds, so a
# drain past empty leaves 0.
matter_reset() { # matter_reset X Y Z
    feed_matter "$1" "$2" "$3" -7000 -7000 -7000
    spawner "$1" "$2" "$3"
    expect_matter 0,0,0
}
expect_spawner_state() { # expect_spawner_state X Y Z
    local got
    got=$(ctl block "$1" "$2" "$3" | jq -r '.state // empty')
    echo "  block state $got" >&2
    case "$got" in
        *facing=north*|*facing=south*|*facing=east*|*facing=west*) ;;
        *) fail "the spawner has no horizontal facing state: $got" ;;
    esac
}

# How many mobs of TYPE are within RADIUS blocks of X Y Z, counted from the parsed
# `ctl entities` reply (`pos` per entity, so the distance is to the spawner, not to the player).
near() { # near TYPE X Y Z RADIUS
    ctl entities 32 "$1" | jq --arg t "$1" --argjson x "$2" --argjson y "$3" --argjson z "$4" --argjson r "$5" \
        '[.entities[] | select(.type == $t and .kind == "mob")
          | select(((.pos[0]-$x) * (.pos[0]-$x) + (.pos[1]-$y) * (.pos[1]-$y)
                    + (.pos[2]-$z) * (.pos[2]-$z)) <= ($r * $r))] | length'
}

kill_mobs() { ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null; ctl wait 10 >/dev/null; }


# ---------------------------------------------------------------------------
# The matter beamer (slice 8): its readout, its link and its material slot
# ---------------------------------------------------------------------------

# `/rftoolsutility beamer X Y Z`, parsed into B_ENERGY/B_CAP/B_DEST/B_SLOT/B_SENT/B_LIT/B_NONCE.
beamer() { # beamer X Y Z
    NONCE=$((NONCE + 1))
    say "rftoolsutility beamer $1 $2 $3 $NONCE"
    ctl wait 12 >/dev/null
    local line
    line=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 "nonce=$NONCE" || true)
    [ -n "$line" ] || fail "no fresh /rftoolsutility beamer reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_beamer.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the beamer line did not parse: $line"
    echo "  $line" >&2
}

expect_beamer_energy() { [ "$B_ENERGY" = "$1" ] || fail "the matter beamer holds $B_ENERGY FE, expected $1"; }
expect_beamer_slot() { [ "$B_SLOT" = "$1" ] || fail "the matter beamer's slot reads '$B_SLOT', expected '$1'"; }
expect_beamer_dest() { [ "$B_DEST" = "$1" ] || fail "the matter beamer's destination reads '$B_DEST', expected '$1'"; }
expect_sent() { [ "$B_SENT" = "$1" ] || fail "the matter beamer has sent $B_SENT time(s), expected $1"; }
expect_lit() { [ "$B_LIT" = "$1" ] || fail "the matter beamer's lit state reads '$B_LIT', expected '$1'"; }

# `/rftoolsutility link <beamer> <dest>`: a wrench's two clicks, as a command.
link() { control link "$@"; }
# `/rftoolsutility buffer <beamer> 0 <item> <count>`: the beamer's one material slot.
set_material() { control buffer "$@"; }

# Pick a drop up without walking: `ctl collect` walks to it, and a walk off the arena floor is a
# 35-block fall. Stand on the item entity's own position instead (`ctl entities` lists dropped
# items with their `pos`).
pick_up_at() { # pick_up_at X Y Z ITEM
    local item=$4 pos x y z round
    # Bounded retry (5 rounds): on a slow hosted runner the dropped item
    # entity can be missing from one `entities` read and the pickup tick
    # can lag the tp (run 49656912126). A drop that never arrives still
    # fails after the last round.
    for round in 1 2 3 4 5; do
        pos=$(ctl entities 12 minecraft:item | jq -r --argjson x "$1" --argjson z "$3" \
            '[.entities[] | select(((.pos[0]-$x)*(.pos[0]-$x) + (.pos[2]-$z)*(.pos[2]-$z)) <= 16)]
             | .[0].pos // empty')
        if [ -n "$pos" ]; then
            x=$(jq -r '.[0]' <<<"$pos"); y=$(jq -r '.[1]' <<<"$pos"); z=$(jq -r '.[2]' <<<"$pos")
            ctl command "execute in minecraft:the_end run tp @s $x $y $z" >/dev/null
            ctl wait 20 >/dev/null
        else
            ctl wait 20 >/dev/null
        fi
        if ctl inventory | jq -e "[.hotbar[], .main[] | select(.item == \"$item\")] | length >= 1" >/dev/null; then
            return 0
        fi
        echo "  pick_up_at $item round $round: not in inventory yet, retrying" >&2
    done
    fail "the broken block's $item item was not picked up: $(ctl inventory | jq -c '{hotbar,main}')"
}

echo "== launch (The End arena, the package's own content and code) =="
launch
arena

# Survival from here: the engine's own `FluidUtil` path (the SDK's
# `fluid_util::interact_with_fluid_handler`) keeps a creative player's container
# stack, so the bucket swap a survival player sees would never happen. Vanilla's
# creative rule is the deviation recorded in notes.md; the mod's mechanic is the
# survival one, and the drop phases need survival too (a creative break drops
# nothing).
ctl command "gamemode survival" >/dev/null
ctl wait 4 >/dev/null

ctl command "item replace entity @s hotbar.0 with $BLOCK 1" >/dev/null
ctl wait 4 >/dev/null
ctl inventory | jq -e "[.hotbar[], .main[] | select(.item == \"$BLOCK\")] | length >= 1" >/dev/null \
    || fail "the tank item did not register: $(ctl inventory | jq -c '{hotbar,main}')"
echo "  items: $(ctl inventory | jq -c '[.hotbar[], .main[] | select(.item != null) | .item | select(startswith("rftoolsutility:"))] | unique')"

echo "== A: a tank placed from its item is empty =="
place_tank "$SX" 101 0
info "$SX" 101 0
[ "$CAPACITY" = "$EXPECT_CAPACITY" ] || fail "the tank's capacity reads $CAPACITY, expected $EXPECT_CAPACITY"
[ "$AMOUNT" = 0 ] || fail "a fresh tank holds $AMOUNT mB"
[ "$FLUID" = empty ] || fail "a fresh tank holds '$FLUID'"
[ "$LEVEL" = 0 ] || fail "a fresh tank's level is $LEVEL"
expect_block_level "$SX" 101 0 0
echo "  block $(block_name "$SX" 101 0), $AMOUNT/$CAPACITY mB, level $LEVEL"

echo "== B: a water bucket fills exactly 1,000 mB and the hand becomes an empty bucket =="
click_with "$SX" 101 0 "$WATER_BUCKET"
info "$SX" 101 0
if [ "$SELFTEST" = 1 ] && [ "$SELFTEST_AT" = fill ]; then
    echo "(selftest: asserting the tank is still empty)"
    expect_amount 0
else
    expect_amount "$BUCKET"
fi
[ "$FLUID" = "minecraft:water" ] || fail "the tank holds '$FLUID', expected minecraft:water"
expect_held "$EMPTY_BUCKET"
expect_level 1
expect_block_level "$SX" 101 0 1
echo "  one water bucket: $AMOUNT mB of $FLUID, level $LEVEL, hand $HELD_ITEM"
ctl inventory | jq -e "[.hotbar[] | select(.item == \"$EMPTY_BUCKET\")] | length == 1" >/dev/null \
    || fail "the client's hotbar does not show the empty bucket: $(ctl inventory | jq -c '.hotbar')"
echo "  client hotbar: $(ctl inventory | jq -c '[.hotbar[] | select(.item != null)]')"

echo "== C: an empty bucket drains exactly 1,000 mB back =="
click_with "$SX" 101 0 "$EMPTY_BUCKET"
info "$SX" 101 0
expect_amount 0
[ "$FLUID" = empty ] || fail "an emptied tank holds '$FLUID'"
expect_held "$WATER_BUCKET"
expect_level 0
expect_block_level "$SX" 101 0 0
echo "  one drain: $AMOUNT mB, level $LEVEL, hand $HELD_ITEM"

echo "== D: at 31,500 mB one more bucket does not fit =="
set_tank "$SX" 101 0 minecraft:water 31500
info "$SX" 101 0
expect_amount 31500
expect_level 8
click_with "$SX" 101 0 "$WATER_BUCKET"
info "$SX" 101 0
expect_amount 31500
expect_held "$WATER_BUCKET"
echo "  500 mB of room: still $AMOUNT mB, the bucket stayed in the hand"

echo "== E: the capacity is 32,000 mB =="
set_tank "$SX" 101 0 minecraft:water 40000
info "$SX" 101 0
expect_amount "$EXPECT_CAPACITY"
expect_level 8
click_with "$SX" 101 0 "$WATER_BUCKET"
info "$SX" 101 0
expect_amount "$EXPECT_CAPACITY"
echo "  40,000 mB asked, $AMOUNT mB held; a full tank takes no bucket"

echo "== F: a lava bucket into a water tank does nothing =="
set_tank "$SX" 101 0 minecraft:water 1000
info "$SX" 101 0
expect_amount 1000
click_with "$SX" 101 0 "$LAVA_BUCKET"
info "$SX" 101 0
expect_amount 1000
[ "$FLUID" = "minecraft:water" ] || fail "the tank now holds '$FLUID'"
expect_held "$LAVA_BUCKET"
echo "  one fluid at a time: $AMOUNT mB of $FLUID, the lava bucket stayed"

echo "== G: an empty bucket on an empty tank does nothing =="
set_tank "$SX" 101 0 minecraft:water 0
click_with "$SX" 101 0 "$EMPTY_BUCKET"
info "$SX" 101 0
expect_amount 0
expect_held "$EMPTY_BUCKET"
expect_block_level "$SX" 101 0 0
echo "  empty tank, empty bucket: $AMOUNT mB, hand $HELD_ITEM"

echo "== H: a vanilla cauldron takes the same water bucket =="
ctl command "execute in minecraft:the_end run setblock $SX 101 -8 $CAULDRON" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$SX" 101 -8)" = "$CAULDRON" ] || fail "the cauldron did not place"
click_with "$SX" 101 -8 "$WATER_BUCKET"
CAULDRON_NOW=$(block_name "$SX" 101 -8)
echo "  the cauldron at $SX,101,-8 is now '$CAULDRON_NOW'" >&2
[ "$CAULDRON_NOW" = "minecraft:water_cauldron" ] \
    || fail "the cauldron became '$CAULDRON_NOW', expected minecraft:water_cauldron"
ctl inventory | jq -e "[.hotbar[] | select(.item == \"$EMPTY_BUCKET\")] | length >= 1" >/dev/null \
    || fail "the cauldron did not empty the bucket: $(ctl inventory | jq -c '.hotbar')"
echo "  the same click emptied the bucket into $CAULDRON_NOW"

echo "== I: the tank keeps its fluid across save and relaunch =="
set_tank "$SX" 101 0 minecraft:water 5000
info "$SX" 101 0
expect_amount 5000
ctl save >/dev/null
ctl wait 10 >/dev/null
ctl quit >/dev/null 2>&1 || true
sleep 2
launch
# No arena() here: its air fill would take the tank with it.
ctl command "execute in minecraft:the_end run tp @s $((SX - 2)).5 101 0.5" >/dev/null
ctl wait 40 >/dev/null
[ "$(block_name "$SX" 101 0)" = "$BLOCK" ] || fail "the tank did not survive the relaunch"
info "$SX" 101 0
expect_amount 5000
[ "$FLUID" = "minecraft:water" ] || fail "after the relaunch the tank holds '$FLUID'"
expect_block_level "$SX" 101 0 2
echo "  after save + relaunch: $AMOUNT mB of $FLUID, level $(block_level "$SX" 101 0)"

echo "== J: a broken tank carries its contents on its item =="
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
place_tank "$SX" 101 -6
set_tank "$SX" 101 -6 minecraft:water 5000
info "$SX" 101 -6
expect_amount 5000
expect_block_level "$SX" 101 -6 2
break_block "$SX" 101 -6 minecraft:iron_pickaxe
pick_up "$SX" 101 -6
DROP_LINE=$(held_item_line)
[ -n "$DROP_LINE" ] || fail "no /data get reply for the picked-up tank: $(ctl messages 8 | jq -c '.chat')"
echo "  $DROP_LINE" >&2
eval "$(python3 "$PORT/tools/parse_drop.py" "$DROP_LINE" 5000)" \
    || fail "the dropped tank does not carry 5,000 mB of water: $DROP_LINE"
[ "${ok:-0}" = 1 ] || fail "the drop's block-entity data did not parse: $DROP_LINE"
echo "  the picked-up tank carries $carried mB of $carried_fluid ($component)"

echo "== K: the item puts the contents back when it is placed =="
place_kept "$SX" 101 6
info "$SX" 101 6
if [ "$SELFTEST" = 1 ] && [ "$SELFTEST_AT" = restore ]; then
    echo "(selftest: asserting the restored tank is empty)"
    expect_amount 0
fi
expect_amount 5000
[ "$FLUID" = "minecraft:water" ] || fail "the restored tank holds '$FLUID', expected minecraft:water"
expect_level 2
expect_block_level "$SX" 101 6 2
echo "  placed from its own item: $AMOUNT mB of $FLUID, level $LEVEL"

echo "== L: an empty tank's item carries nothing (the same check, inverted) =="
place_tank "$SX" 101 -12
info "$SX" 101 -12
expect_amount 0
break_block "$SX" 101 -12 minecraft:iron_pickaxe
pick_up "$SX" 101 -12
DROP_LINE=$(held_item_line)
[ -n "$DROP_LINE" ] || fail "no /data get reply for the picked-up empty tank: $(ctl messages 8 | jq -c '.chat')"
echo "  $DROP_LINE" >&2
eval "$(python3 "$PORT/tools/parse_drop.py" "$DROP_LINE" none)" \
    || fail "an empty tank's item carries block-entity data: $DROP_LINE"
[ "${ok:-0}" = 1 ] || fail "the empty drop did not parse: $DROP_LINE"
place_kept "$SX" 101 -12
info "$SX" 101 -12
expect_amount 0
expect_level 0
echo "  an empty tank's item: $component, placed back as $AMOUNT mB"

echo "== M: a doctored item places a tank clamped to 32,000 mB =="
ctl command "give @s rftoolsutility:tank[minecraft:block_entity_data={id:\"rftoolsutility:tank\",fluids:[{Fluid:\"minecraft:water\",Amount:99999}]}]" >/dev/null
ctl wait 8 >/dev/null
place_kept "$SX" 101 12
info "$SX" 101 12
expect_amount "$EXPECT_CAPACITY"
expect_level 8
expect_block_level "$SX" 101 12 8
echo "  99,999 mB asked by the item, $AMOUNT mB in the placed tank (level $LEVEL)"


echo "== N: a crafter placed from its item is empty and knows no recipe =="
place_block "$CRAFTER" "$SX" 101 -18
crafter "$SX" 101 -18
[ "$C_CAP" = 50000 ] || fail "the crafter's capacity reads $C_CAP, expected 50000"
expect_energy 0
expect_recipes -
expect_in -
expect_out -
CRAFTER_STATE=$(ctl block "$SX" 101 -18 | jq -r '.state // empty')
echo "  block state $CRAFTER_STATE" >&2
case "$CRAFTER_STATE" in
    *facing=north*|*facing=south*|*facing=east*|*facing=west*) ;;
    *) fail "the crafter has no horizontal facing state: $CRAFTER_STATE" ;;
esac

echo "== O: a recipe is taught from the engine's table, and a bad one is refused =="
teach "$SX" 101 -18 0 minecraft:oak_planks
[[ "$REPLY" == *"crafts minecraft:oak_planks"* ]] || fail "teaching oak_planks did not answer: $REPLY"
crafter "$SX" 101 -18
expect_recipes minecraft:oak_planks
# A slot past this machine's two, and an id the crafting table does not hold: both refused.
teach "$SX" 101 -18 5 minecraft:oak_planks
[[ "$REPLY" == *"2 recipe slots"* ]] || fail "a fifth recipe slot was not refused: $REPLY"
teach "$SX" 101 -18 0 minecraft:iron_ingot_from_smelting
[[ "$REPLY" == *"no crafting recipe"* ]] || fail "a smelting recipe was not refused: $REPLY"
crafter "$SX" 101 -18
expect_recipes minecraft:oak_planks
echo "  the crafter still knows only $C_RECIPES"

echo "== P: with no energy nothing is crafted =="
set_slot "$SX" 101 -18 10 minecraft:oak_log 3
ctl wait 30 >/dev/null
crafter "$SX" 101 -18
expect_energy 0
expect_in 10=minecraft:oak_logx3
expect_out -
echo "  three logs, no FE: $C_IN, output '$C_OUT'"

echo "== Q: 5,000 FE and three logs become twelve planks for 300 FE =="
set_energy "$SX" 101 -18 5000
ctl wait 40 >/dev/null
crafter "$SX" 101 -18
if [ "$SELFTEST" = 1 ] && [ "$SELFTEST_AT" = craft ]; then
    echo "(selftest: asserting the crafter made nothing and spent nothing)"
    expect_energy 5000
    expect_in 10=minecraft:oak_logx3
    expect_out -
else
    expect_energy 4700
    expect_in -
    expect_out 36=minecraft:oak_planksx12
fi
echo "  three logs crafted: $C_OUT, $C_ENERGY FE left"

echo "== R: an input the recipe does not take is left alone and costs nothing =="
set_slot "$SX" 101 -18 10 minecraft:cobblestone 3
set_energy "$SX" 101 -18 1000
ctl wait 30 >/dev/null
crafter "$SX" 101 -18
expect_energy 1000
expect_in 10=minecraft:cobblestonex3
echo "  cobblestone is no plank: $C_IN, $C_ENERGY FE untouched"

echo "== S: a full output refuses the operation (nothing consumed, no energy) =="
# Setup runs at 0 FE so nothing crafts while the machine is being filled.
set_energy "$SX" 101 -18 0
for slot in 36 37 38 39; do
    set_slot "$SX" 101 -18 "$slot" minecraft:wooden_pickaxe 1
done
set_slot "$SX" 101 -18 10 minecraft:oak_log 2
set_energy "$SX" 101 -18 1000
ctl wait 30 >/dev/null
crafter "$SX" 101 -18
expect_energy 1000
expect_in 10=minecraft:oak_logx2
[ "$C_OUT" = "36=minecraft:wooden_pickaxex1;37=minecraft:wooden_pickaxex1;38=minecraft:wooden_pickaxex1;39=minecraft:wooden_pickaxex1" ] \
    || fail "the four output slots did not stay as they were: $C_OUT"
echo "  no room for planks: $C_ENERGY FE untouched, the logs stay"

echo "== T: chained crafting in int mode turns four logs into four crafting tables =="
# The machine is emptied and reconfigured at 0 FE, so only the four logs below are crafted.
set_energy "$SX" 101 -18 0
for slot in 36 37 38 39; do
    set_slot "$SX" 101 -18 "$slot" minecraft:air 0
done
set_slot "$SX" 101 -18 10 minecraft:air 0
set_setting "$SX" 101 -18 mode int
set_setting "$SX" 101 -18 speed slow
teach "$SX" 101 -18 1 minecraft:crafting_table
[[ "$REPLY" == *"crafts minecraft:crafting_table"* ]] || fail "teaching the crafting table did not answer: $REPLY"
set_slot "$SX" 101 -18 10 minecraft:oak_log 4
set_energy "$SX" 101 -18 5000
ctl wait 60 >/dev/null
crafter "$SX" 101 -18
# Upstream charges per *cycle* (`rf * i`), and a cycle runs each taught recipe once: four
# cycles, two crafts each, is 400 FE.
expect_energy 4600
expect_out -
[ "$(in_total minecraft:crafting_table)" = 4 ] \
    || fail "four logs did not become four crafting tables inside the machine: $C_IN"
echo "  four logs ($C_ENERGY FE left) chained into four tables in the buffer: $C_IN"

echo "== U: a broken crafter keeps its recipes, buffer and energy on its item =="
ctl command "gamemode survival" >/dev/null
ctl wait 20 >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
break_block "$SX" 101 -18 minecraft:iron_pickaxe
# A survival break needs the player to be in reach; the drop is the crafter's own item.
pick_up "$SX" 101 -18 "$CRAFTER"
DROP_LINE=$(held_item_line "$CRAFTER")
[ -n "$DROP_LINE" ] || fail "no /data get reply for the picked-up crafter: $(ctl messages 8 | jq -c '.chat')"
[[ "$DROP_LINE" == *"minecraft:block_entity_data"* ]] \
    || fail "the dropped crafter carries no block-entity data: $DROP_LINE"
echo "  $DROP_LINE" >&2
place_kept "$SX" 101 -18 "$CRAFTER"
crafter "$SX" 101 -18
expect_recipes "minecraft:oak_planks+minecraft:crafting_table"
expect_energy 4600
[ "$(in_total minecraft:crafting_table)" = 4 ] \
    || fail "the placed crafter lost its crafting tables: $C_IN"
echo "  the placed crafter still knows $C_RECIPES, holds $C_ENERGY FE and $C_IN"


echo "== V: the crafter drops only for an iron-tier pickaxe (the needs_iron_tool tag) =="
ctl command "gamemode survival" >/dev/null
ctl wait 20 >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
place_block "$CRAFTER" "$SX" 101 18
break_block "$SX" 101 18 minecraft:wooden_pickaxe
ctl collect 8 >/dev/null 2>&1 || true
ctl wait 10 >/dev/null
if ctl inventory | jq -e "[.hotbar[], .main[] | select(.item == \"$CRAFTER\")] | length >= 1" >/dev/null; then
    fail "a wooden pickaxe broke the crafter and it dropped: the block is not needs_iron_tool"
fi
echo "  a wooden pickaxe broke the crafter and dropped nothing"
# The control: the same block, the same break, with a tool the tag accepts.
place_block "$CRAFTER" "$SX" 101 18
break_block "$SX" 101 18 minecraft:iron_pickaxe
pick_up "$SX" 101 18 "$CRAFTER"
echo "  an iron pickaxe broke the same block and the item came back"


echo "== W: a spawner placed from its item knows no mob, and the 70 recipes are in force =="
# Creative from here: a zombie or a blaze within two blocks of the player would otherwise
# hit a survival player during the 60-tick waits, and no phase below needs survival until AB.
ctl command "gamemode creative" >/dev/null
ctl wait 10 >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
place_block "$SPAWNER_BLOCK" "$SX" 101 "$SZ"
spawner "$SX" 101 "$SZ"
[ "$S_CAP" = 200000 ] || fail "the spawner's capacity reads $S_CAP, expected 200000"
expect_spawn_energy 0
expect_mob none
expect_cost -
expect_needs -
expect_matter 0,0,0
expect_spawned 0
expect_spawner_state "$SX" 101 "$SZ"
NONCE=$((NONCE + 1))
control recipes "$NONCE"
[[ "$REPLY" == *"nonce=$NONCE"* ]] || fail "no fresh /rftoolsutility recipes reply for nonce $NONCE: $REPLY"
[[ "$REPLY" == *"70 spawner recipes"* ]] || fail "the carried mob recipes are not in force: $REPLY"
[[ "$REPLY" == *"zombie=800"* ]] || fail "minecraft:zombie's recipe does not read 800 FE: $REPLY"
[[ "$REPLY" == *"blaze=1000"* ]] || fail "minecraft:blaze's recipe does not read 1000 FE: $REPLY"
echo "  the machine knows no mob; $REPLY"

echo "== X: a mob no recipe names is refused, and the zombie is set from its own recipe =="
set_mob "$SX" 101 "$SZ" minecraft:not_a_mob
[[ "$REPLY" == *"no spawner recipe for minecraft:not_a_mob"* ]] || fail "an unknown mob was not refused: $REPLY"
spawner "$SX" 101 "$SZ"
expect_mob none
set_mob "$SX" 101 "$SZ" minecraft:zombie
[[ "$REPLY" == *"spawns minecraft:zombie for 800 FE"* ]] || fail "the zombie was not set from its recipe's 800 FE: $REPLY"
spawner "$SX" 101 "$SZ"
expect_mob minecraft:zombie
expect_cost 800
expect_needs 0.1,0.2,20
expect_matter 0,0,0
expect_spawn_energy 0
expect_spawned 0
echo "  the refused id changed nothing; the zombie's recipe gives 800 FE and $S_NEEDS"

echo "== Y: with no energy the spawner spawns nothing and spends nothing (Z's counterfactual) =="
ctl wait 60 >/dev/null
spawner "$SX" 101 "$SZ"
expect_spawn_energy 0
expect_matter 0,0,0
expect_spawned 0
ZOMBIES=$(near minecraft:zombie "$SX" 101 "$SZ" 8)
[ "$ZOMBIES" = 0 ] || fail "the spawner spawned $ZOMBIES zombie(s) with no energy"
echo "  0 FE, 60 ticks: no zombie, the machine spawned $S_SPAWNED and holds $S_ENERGY FE"

echo "== Y1: 800 FE with no matter spawns nothing and pays nothing (the matter gate) =="
# The gap slice 4 recorded, closed here: upstream's tick returns early until all three matter
# amounts are stored, and 0.2.5 spent the energy and spawned without them. Same machine, same
# 800 FE as Z, one difference: the stores are empty.
matter_reset "$SX" 101 "$SZ"
set_energy "$SX" 101 "$SZ" 800
ctl wait 60 >/dev/null
spawner "$SX" 101 "$SZ"
if [ "$SELFTEST" = 1 ] && [ "$SELFTEST_AT" = gate ]; then
    echo "(selftest: asserting the spawner spawned with no matter at all)"
    expect_spawn_energy 0
    expect_spawned 1
    expect_matter 0,0,0
    ZOMBIES=$(near minecraft:zombie "$SX" 101 "$SZ" 5)
    [ "$ZOMBIES" = 1 ] || fail "the spawner spawned $ZOMBIES zombie(s), expected 1"
else
    expect_spawn_energy 800
    expect_spawned 0
    expect_matter 0,0,0
    ZOMBIES=$(near minecraft:zombie "$SX" 101 "$SZ" 5)
    [ "$ZOMBIES" = 0 ] \
        || fail "the spawner spawned $ZOMBIES zombie(s) with no matter: $(ctl entities 32 minecraft:zombie | jq -c '.entities')"
fi
echo "  800 FE and no matter: $ZOMBIES zombie(s), $S_ENERGY FE kept, matter=$S_MATTER, spawned=$S_SPAWNED"
kill_mobs

echo "== Y2: one matter type one unit short still spawns nothing =="
# The gate is per type, not a total: two stores full and the third one unit short is a refusal.
feed_matter "$SX" 101 "$SZ" 0.1 0.2 19.9
spawner "$SX" 101 "$SZ"
expect_spawn_energy 800
expect_matter 0.1,0.2,19.9
ctl wait 60 >/dev/null
spawner "$SX" 101 "$SZ"
expect_spawn_energy 800
expect_spawned 0
expect_matter 0.1,0.2,19.9
ZOMBIES=$(near minecraft:zombie "$SX" 101 "$SZ" 5)
[ "$ZOMBIES" = 0 ] || fail "the spawner spawned $ZOMBIES zombie(s) with 19.9 of 20 matter"
echo "  0.1/0.2/19.9 of 0.1/0.2/20: $ZOMBIES zombie(s), $S_ENERGY FE kept, matter=$S_MATTER"

echo "== Z: exactly the recipe's matter and its 800 FE spawn one zombie and spend both =="
# The buffer is emptied first: a feed with the FE already there is itself the spawn the readout
# below would read (the tick runs between the command and the read).
matter_reset "$SX" 101 "$SZ"
set_energy "$SX" 101 "$SZ" 0
feed_matter "$SX" 101 "$SZ" 0.1 0.2 20
spawner "$SX" 101 "$SZ"
expect_matter 0.1,0.2,20
set_energy "$SX" 101 "$SZ" 800
ctl wait 60 >/dev/null
spawner "$SX" 101 "$SZ"
if [ "$SELFTEST" = 1 ] && [ "$SELFTEST_AT" = spawn ]; then
    echo "(selftest: asserting the spawner spawned nothing and spent nothing)"
    expect_spawn_energy 800
    expect_spawned 0
    expect_matter 0.1,0.2,20
    ZOMBIES=$(near minecraft:zombie "$SX" 101 "$SZ" 12)
    [ "$ZOMBIES" = 0 ] || fail "the spawner spawned $ZOMBIES zombie(s), expected 0"
else
    expect_spawn_energy 0
    expect_spawned 1
    expect_matter 0,0,0
    # Radius 12, not 5: the zombie wanders during `wait 60` + the readout
    # (run 49642775481 read spawned=2 yet counted 0 within 5). The exact
    # count still fails on 0 or 2 spawns.
    ZOMBIES=$(near minecraft:zombie "$SX" 101 "$SZ" 12)
    [ "$ZOMBIES" = 1 ] \
        || fail "the spawner spawned $ZOMBIES zombie(s) within 12 blocks of $SX,101,$SZ, expected 1: $(ctl entities 32 minecraft:zombie | jq -c '.entities')"
fi
echo "  800 FE and 0.1/0.2/20 spent: $ZOMBIES zombie within 12 blocks, $S_ENERGY FE left, matter=$S_MATTER, spawned=$S_SPAWNED"
kill_mobs

echo "== Z2: each store is short by exactly its own amount, not by one of them =="
# 1.1 / 1.2 / 21 is one more than each of 0.1 / 0.2 / 20, and the three leftovers are exact in
# binary (0.5 + 0.5 + 1.0 would not be): a spawn must leave exactly 1 in every store, so a spend
# that took 0.1 from all three (or 20 from all three) shows up as the wrong triple.
set_energy "$SX" 101 "$SZ" 0
feed_matter "$SX" 101 "$SZ" 1.1 1.2 21
set_energy "$SX" 101 "$SZ" 800
ctl wait 60 >/dev/null
spawner "$SX" 101 "$SZ"
expect_spawn_energy 0
expect_spawned 2
expect_matter 1,1,1
ZOMBIES=$(near minecraft:zombie "$SX" 101 "$SZ" 12)
[ "$ZOMBIES" = 1 ] \
    || fail "the spawner spawned $ZOMBIES zombie(s) within 12 blocks of $SX,101,$SZ, expected 1"
# Re-setting the same mob keeps a store (`SpawnerTileEntity.testSyringe` only clears it when the
# mob changes); AA is the other half of that rule.
set_mob "$SX" 101 "$SZ" minecraft:zombie
spawner "$SX" 101 "$SZ"
expect_mob minecraft:zombie
expect_matter 1,1,1
echo "  1.1/1.2/21 spent 0.1/0.2/20: matter=$S_MATTER, $ZOMBIES zombie, spawned=$S_SPAWNED"
kill_mobs

echo "== AA: minecraft:blaze costs its own recipe's 1,000 FE and its own matter =="
set_mob "$SX" 101 "$SZ" minecraft:blaze
[[ "$REPLY" == *"spawns minecraft:blaze for 1000 FE"* ]] || fail "the blaze was not set from its recipe's 1000 FE: $REPLY"
spawner "$SX" 101 "$SZ"
expect_mob minecraft:blaze
expect_cost 1000
expect_needs 0.1,0.5,30
expect_matter 0,0,0
set_energy "$SX" 101 "$SZ" 0
feed_matter "$SX" 101 "$SZ" 0.1 0.5 30
set_energy "$SX" 101 "$SZ" 1000
ctl wait 60 >/dev/null
spawner "$SX" 101 "$SZ"
expect_spawn_energy 0
expect_spawned 3
expect_matter 0,0,0
BLAZES=$(near minecraft:blaze "$SX" 101 "$SZ" 12)
[ "$BLAZES" = 1 ] \
    || fail "the spawner spawned $BLAZES blaze(s) within 12 blocks of $SX,101,$SZ, expected 1: $(ctl entities 32 minecraft:blaze | jq -c '.entities')"
echo "  1,000 FE and 0.1/0.5/30 spent: $BLAZES blaze within 12 blocks, $S_ENERGY FE left, matter=$S_MATTER, spawned=$S_SPAWNED"
kill_mobs

echo "== AB: a broken spawner's item carries its mob, its numbers and its matter, and placing it back restores them =="
# A triple the blaze recipe does not need, with 0 FE, so nothing spawns and the drop has
# something to carry: the item's `minecraft:block_entity_data` is the machine's own compound.
set_energy "$SX" 101 "$SZ" 0
feed_matter "$SX" 101 "$SZ" 1.5 2.5 42
spawner "$SX" 101 "$SZ"
expect_matter 1.5,2.5,42
expect_spawn_energy 0
ctl command "gamemode survival" >/dev/null
ctl wait 20 >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
break_block "$SX" 101 "$SZ" minecraft:iron_pickaxe
pick_up "$SX" 101 "$SZ" "$SPAWNER_BLOCK"
DROP_LINE=$(held_item_line "$SPAWNER_BLOCK")
[ -n "$DROP_LINE" ] || fail "no /data get reply for the picked-up spawner: $(ctl messages 8 | jq -c '.chat')"
[[ "$DROP_LINE" == *"minecraft:block_entity_data"* ]] \
    || fail "the dropped spawner carries no block-entity data: $DROP_LINE"
echo "  $DROP_LINE" >&2
place_kept "$SX" 101 "$SZ" "$SPAWNER_BLOCK"
spawner "$SX" 101 "$SZ"
expect_mob minecraft:blaze
expect_cost 1000
expect_needs 0.1,0.5,30
expect_matter 1.5,2.5,42
expect_spawned 3
expect_spawn_energy 0
echo "  the placed spawner still spawns $S_MOB for $S_COST FE with matter=$S_MATTER (spawned=$S_SPAWNED)"

echo "== AC: a crafter3 keeps eight recipes and runs exactly eight cycles =="
# The jar's own line for the tier: "This machine can handle up to 8 recipes at once".
ctl command "gamemode creative" >/dev/null
ctl wait 10 >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
place_block "$TIER3_BLOCK" "$SX" 101 -4
crafter "$SX" 101 -4
expect_recipes -
expect_energy 0
expect_in -
expect_out -
# Eight recipes, each with its own ingredient and a product no other recipe of the eight
# consumes, so the cycle's own results can never feed a later cycle and every product
# counted below is that recipe's own craft count.
TIER_RECIPES=(minecraft:crafting_table minecraft:chest minecraft:stick minecraft:furnace \
              minecraft:sugar_from_sugar_cane minecraft:paper minecraft:bread minecraft:gold_nugget)
for index in "${!TIER_RECIPES[@]}"; do
    teach "$SX" 101 -4 "$index" "${TIER_RECIPES[$index]}"
    [[ "$REPLY" == *"crafts ${TIER_RECIPES[$index]}"* ]] \
        || fail "teaching slot $index (${TIER_RECIPES[$index]}) did not answer: $REPLY"
done
crafter "$SX" 101 -4
TIER_EIGHT="minecraft:crafting_table+minecraft:chest+minecraft:stick+minecraft:furnace+minecraft:sugar_from_sugar_cane+minecraft:paper+minecraft:bread+minecraft:gold_nugget"
expect_recipes "$TIER_EIGHT"
# A ninth slot is past this tier's own count (`CrafterBaseTE.setRecipe`'s bound).
teach "$SX" 101 -4 8 minecraft:oak_planks
[[ "$REPLY" == *"this crafter has 8 recipe slots"* ]] \
    || fail "a ninth recipe slot was not refused with this tier's 8: $REPLY"
echo "  eight recipes taught; the ninth slot says: $REPLY"

# Eight cycles' stock at 0 FE, then exactly 800 FE: eight 100 FE cycles. A recipe that does
# not craft in a cycle ends that tick's cycle early, so the energy cannot reach 0 unless all
# eight cycles ran with all eight recipes.
set_setting "$SX" 101 -4 mode int
set_setting "$SX" 101 -4 speed slow
set_energy "$SX" 101 -4 0
set_slot "$SX" 101 -4 11 minecraft:oak_planks 64
set_slot "$SX" 101 -4 12 minecraft:birch_planks 48
set_slot "$SX" 101 -4 13 minecraft:cobblestone 64
set_slot "$SX" 101 -4 14 minecraft:sugar_cane 32
set_slot "$SX" 101 -4 15 minecraft:wheat 24
set_slot "$SX" 101 -4 16 minecraft:gold_ingot 8
set_energy "$SX" 101 -4 800
ctl wait 120 >/dev/null
crafter "$SX" 101 -4
if [ "$SELFTEST" = 1 ] && [ "$SELFTEST_AT" = tiers ]; then
    echo "(selftest: asserting the crafter3 crafted nothing and spent nothing)"
    expect_energy 800
    [ "$(in_total minecraft:crafting_table)" = 0 ] \
        || fail "the crafter3 crafted with the selftest on: $C_IN"
    [ "$(in_total minecraft:chest)" = 0 ] \
        || fail "the crafter3 crafted with the selftest on: $C_IN"
else
    expect_energy 0
    [ "$(in_total minecraft:crafting_table)" = 8 ] \
        || fail "eight cycles gave $(in_total minecraft:crafting_table) crafting tables, expected 8"
    [ "$(in_total minecraft:chest)" = 8 ] \
        || fail "eight cycles gave $(in_total minecraft:chest) chests, expected 8"
    [ "$(in_total minecraft:stick)" = 32 ] \
        || fail "eight cycles gave $(in_total minecraft:stick) sticks, expected 32"
    [ "$(in_total minecraft:furnace)" = 8 ] \
        || fail "eight cycles gave $(in_total minecraft:furnace) furnaces, expected 8"
    [ "$(in_total minecraft:sugar)" = 8 ] \
        || fail "eight cycles gave $(in_total minecraft:sugar) sugar, expected 8"
    [ "$(in_total minecraft:paper)" = 24 ] \
        || fail "eight cycles gave $(in_total minecraft:paper) paper, expected 24"
    [ "$(in_total minecraft:bread)" = 8 ] \
        || fail "eight cycles gave $(in_total minecraft:bread) bread, expected 8"
    [ "$(in_total minecraft:gold_nugget)" = 72 ] \
        || fail "eight cycles gave $(in_total minecraft:gold_nugget) gold nuggets, expected 72"
fi
echo "  eight cycles at 800 FE: $C_ENERGY FE left, $C_IN"

echo "== AD: a crafter2 keeps four recipes and refuses a fifth slot =="
place_block "$TIER2_BLOCK" "$SX" 101 -6
crafter "$SX" 101 -6
expect_recipes -
for index in 0 1 2 3; do
    teach "$SX" 101 -6 "$index" "${TIER_RECIPES[$index]}"
    [[ "$REPLY" == *"crafts ${TIER_RECIPES[$index]}"* ]] \
        || fail "teaching crafter2 slot $index (${TIER_RECIPES[$index]}) did not answer: $REPLY"
done
crafter "$SX" 101 -6
expect_recipes "minecraft:crafting_table+minecraft:chest+minecraft:stick+minecraft:furnace"
teach "$SX" 101 -6 4 minecraft:oak_planks
[[ "$REPLY" == *"this crafter has 4 recipe slots"* ]] \
    || fail "a fifth recipe slot on a crafter2 was not refused with 4: $REPLY"
crafter "$SX" 101 -6
expect_recipes "minecraft:crafting_table+minecraft:chest+minecraft:stick+minecraft:furnace"
echo "  a crafter2 keeps four recipes; a fifth says: $REPLY"

echo "== AE: the same eight recipes on a crafter1 stop at two (the counterfactual) =="
place_block "$CRAFTER" "$SX" 101 -10
for index in "${!TIER_RECIPES[@]}"; do
    teach "$SX" 101 -10 "$index" "${TIER_RECIPES[$index]}"
    if [ "$index" -lt 2 ]; then
        [[ "$REPLY" == *"crafts ${TIER_RECIPES[$index]}"* ]] \
            || fail "teaching crafter1 slot $index did not answer: $REPLY"
    else
        [[ "$REPLY" == *"this crafter has 2 recipe slots"* ]] \
            || fail "a crafter1 accepted slot $index: $REPLY"
    fi
done
crafter "$SX" 101 -10
expect_recipes "minecraft:crafting_table+minecraft:chest"
# The same script, the same stock and the same 800 FE: only the two recipes this tier keeps
# are in the machine, so only those two products can appear.
set_setting "$SX" 101 -10 mode int
set_setting "$SX" 101 -10 speed slow
set_energy "$SX" 101 -10 0
set_slot "$SX" 101 -10 11 minecraft:oak_planks 64
set_slot "$SX" 101 -10 12 minecraft:birch_planks 48
set_slot "$SX" 101 -10 13 minecraft:cobblestone 64
set_slot "$SX" 101 -10 14 minecraft:sugar_cane 32
set_slot "$SX" 101 -10 15 minecraft:wheat 24
set_slot "$SX" 101 -10 16 minecraft:gold_ingot 8
set_energy "$SX" 101 -10 800
ctl wait 120 >/dev/null
crafter "$SX" 101 -10
expect_energy 0
[ "$(in_total minecraft:crafting_table)" = 8 ] \
    || fail "the crafter1 made $(in_total minecraft:crafting_table) crafting tables, expected 8"
[ "$(in_total minecraft:chest)" = 8 ] \
    || fail "the crafter1 made $(in_total minecraft:chest) chests, expected 8"
for product in stick furnace sugar paper bread gold_nugget; do
    [ "$(in_total "minecraft:$product")" = 0 ] \
        || fail "the crafter1 crafted $product, which this tier never taught: $C_IN"
done
echo "  the same script on a crafter1 (two recipes, 800 FE): $C_IN"

echo "== AF: a broken crafter3 carries its eight recipes and places back with them =="
ctl command "gamemode survival" >/dev/null
ctl wait 20 >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
break_block "$SX" 101 -4 minecraft:iron_pickaxe
pick_up "$SX" 101 -4 "$TIER3_BLOCK"
DROP_LINE=$(held_item_line "$TIER3_BLOCK")
[ -n "$DROP_LINE" ] || fail "no /data get reply for the picked-up crafter3: $(ctl messages 8 | jq -c '.chat')"
[[ "$DROP_LINE" == *"minecraft:block_entity_data"* ]] \
    || fail "the dropped crafter3 carries no block-entity data: $DROP_LINE"
for recipe in "${TIER_RECIPES[@]}"; do
    [[ "$DROP_LINE" == *"id: \"$recipe\""* ]] \
        || fail "the dropped crafter3 does not carry the taught $recipe: $DROP_LINE"
done
echo "  $DROP_LINE" >&2
place_kept "$SX" 101 -4 "$TIER3_BLOCK"
crafter "$SX" 101 -4
expect_recipes "$TIER_EIGHT"
[ "$(in_total minecraft:crafting_table)" = 8 ] \
    || fail "the placed crafter3 lost its buffer: $C_IN"
echo "  the placed crafter3 still knows $C_RECIPES and keeps its buffer: $C_IN"

echo "== AG: the same machine at the same position in two dimensions acts in its own =="
# The reviewer's regression on PR #1643: with a crafter (and a spawner) at the same x,y,z in
# the End and in another dimension, the tick must act in the dimension it runs in. 0.2.4
# resolved the tick's level by scanning the loaded levels for one holding a matching block at
# the position, so it took the first in dimension order (the Overworld). The measured symptom:
# the End spawner read its own energy, then asked the Overworld to spawn, which refuses a level
# that is not in place, so it spawned nothing and paid nothing (the End had 0 zombies at 800 FE
# with the twin next door). The crafter's recipe lookup tolerated the parked level, so it still
# crafted. Only the End pair is fed here, and only the End pair may act. Coordinates are the
# arena's own: the End pair stands on the arena floor, and the Overworld twin gets a sealed
# stone room at the same y (the Overworld at y=101 can be ocean or mountain, which would drown
# the twin or refuse a spawn).

# The player's level is what `ctl block`, `ctl entities` and the mod's own readouts read, so
# each twin is read from inside its own dimension: hop there, read, hop back.
to_dim() { # to_dim DIM Z
    ctl command "execute in $1 run tp @s $((X0 - 2)).5 101 $2.5" >/dev/null
    ctl wait 10 >/dev/null
}
to_end() { to_dim minecraft:the_end 0; }

# The End pair: the arena's own floor under them, both chunks forceloaded so they keep
# ticking while the player reads the Overworld twin.
ctl command "execute in minecraft:the_end run forceload add 194 8 210 28" >/dev/null
ctl command "execute in minecraft:the_end run setblock $SX 101 $ZC2 $CRAFTER" >/dev/null
ctl command "execute in minecraft:the_end run setblock $SX 101 $ZS2 $SPAWNER_BLOCK[facing=south]" >/dev/null
# The Overworld pair: a solid cube with a carved room, so the twin stands in dry air whatever
# the terrain there is, and its own spawn point (z=19) has a floor and room above it.
ctl command "execute in minecraft:overworld run forceload add 194 8 210 28" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill 194 96 8 210 111 28 minecraft:stone" >/dev/null
ctl command "execute in minecraft:overworld run fill 198 101 12 204 108 24 minecraft:air" >/dev/null
ctl command "execute in minecraft:overworld run kill @e[type=!player]" >/dev/null 2>&1 || true
ctl command "execute in minecraft:overworld run setblock $SX 101 $ZC2 $CRAFTER" >/dev/null
ctl command "execute in minecraft:overworld run setblock $SX 101 $ZS2 $SPAWNER_BLOCK[facing=south]" >/dev/null
ctl wait 10 >/dev/null

[ "$(block_name "$SX" 101 "$ZC2")" = "$CRAFTER" ] \
    || fail "the End crafter twin is not at $SX 101 $ZC2"
[ "$(block_name "$SX" 101 "$ZS2")" = "$SPAWNER_BLOCK" ] \
    || fail "the End spawner twin is not at $SX 101 $ZS2"
to_dim minecraft:overworld "$ZS2"
[ "$(block_name "$SX" 101 "$ZC2")" = "$CRAFTER" ] \
    || fail "the Overworld crafter twin is not at $SX 101 $ZC2"
[ "$(block_name "$SX" 101 "$ZS2")" = "$SPAWNER_BLOCK" ] \
    || fail "the Overworld spawner twin is not at $SX 101 $ZS2"
echo "  twins: crafter and spawner at $SX,101,$ZC2 and $SX,101,$ZS2 in the End and the Overworld" >&2
to_end

# Only the End crafter is fed: one taught recipe, three logs and 300 FE for three operations.
teach "$SX" 101 "$ZC2" 0 minecraft:oak_planks
[[ "$REPLY" == *"crafts minecraft:oak_planks"* ]] \
    || fail "teaching the End twin's crafter did not answer: $REPLY"
set_slot "$SX" 101 "$ZC2" 10 minecraft:oak_log 3
set_energy "$SX" 101 "$ZC2" 0
set_energy "$SX" 101 "$ZC2" 300
ctl wait 60 >/dev/null
crafter "$SX" 101 "$ZC2"
expect_energy 0
expect_recipes minecraft:oak_planks
expect_in -
expect_out 36=minecraft:oak_planksx12
echo "  the fed End crafter: $C_OUT, $C_ENERGY FE left" >&2

# The unfed twin must be untouched: same position, same block, no buffer, no energy.
to_dim minecraft:overworld "$ZS2"
crafter "$SX" 101 "$ZC2"
expect_energy 0
expect_recipes -
expect_in -
expect_out -
echo "  the unfed Overworld twin: '$C_IN' in, '$C_OUT' out, '$C_RECIPES', $C_ENERGY FE" >&2
to_end

# Now the same for the spawner: only the End one is fed — its mob, its matter and its FE — and
# its mob must appear at its own spawn point in its own dimension.
kill_mobs
set_mob "$SX" 101 "$ZS2" minecraft:zombie
[[ "$REPLY" == *"spawns minecraft:zombie for 800 FE"* ]] \
    || fail "the End twin's zombie was not set from its 800 FE recipe: $REPLY"
set_energy "$SX" 101 "$ZS2" 0
feed_matter "$SX" 101 "$ZS2" 0.1 0.2 20
spawner "$SX" 101 "$ZS2"
expect_matter 0.1,0.2,20
set_energy "$SX" 101 "$ZS2" 800
ctl wait 60 >/dev/null
spawner "$SX" 101 "$ZS2"
expect_mob minecraft:zombie
END_ENERGY=$S_ENERGY
END_SPAWNED=$S_SPAWNED
END_MATTER=$S_MATTER
END_ZOMBIES=$(near minecraft:zombie "$SX" 101 $((ZS2 + 1)) 5)
to_dim minecraft:overworld "$ZS2"
TWIN_ZOMBIES=$(near minecraft:zombie "$SX" 101 $((ZS2 + 1)) 5)
spawner "$SX" 101 "$ZS2"
TWIN_STATE="energy=$S_ENERGY spawned=$S_SPAWNED matter=$S_MATTER"
to_end
echo "  zombies at $SX,101,$((ZS2 + 1)): the End has $END_ZOMBIES, the Overworld twin has \
$TWIN_ZOMBIES; the End spawner reads $END_ENERGY FE, matter=$END_MATTER and spawned=$END_SPAWNED; \
the twin reads $TWIN_STATE" >&2
if [ "$SELFTEST" = 1 ] && [ "$SELFTEST_AT" = dimension ]; then
    echo "(selftest: asserting the End's spawner spawned nothing at its own spawn point)"
    [ "$END_ZOMBIES" = 0 ] \
        || fail "the End's spawner spawned $END_ZOMBIES zombie(s) in its own dimension, expected 0"
else
    [ "$END_ZOMBIES" = 1 ] || fail "the End's spawner spawned $END_ZOMBIES zombie(s) at \
$SX,101,$((ZS2 + 1)) in its own dimension, expected 1: $(ctl entities 32 minecraft:zombie | jq -c '.entities')"
fi
[ "$TWIN_ZOMBIES" = 0 ] || fail "the End's spawner put $TWIN_ZOMBIES zombie(s) at the Overworld \
twin's spawn point: the tick acted in the wrong dimension"
[ "$END_ENERGY" = 0 ] || fail "the End's spawner still holds $END_ENERGY FE after 60 ticks, expected 0"
[ "$END_SPAWNED" = 1 ] || fail "the End's spawner has spawned $END_SPAWNED mob(s), expected 1"
[ "$END_MATTER" = 0,0,0 ] || fail "the End's spawner kept matter=$END_MATTER after its spawn, expected 0,0,0"
[ "$TWIN_STATE" = "energy=0 spawned=0 matter=0,0,0" ] \
    || fail "the Overworld twin changed: $TWIN_STATE (expected energy=0 spawned=0 matter=0,0,0)"
echo "  the End spawner acted in the End; the Overworld twin stayed empty" >&2

echo "== AH: the matter beamer fills the spawner's stores from the material its recipe names =="
# The feed half of slice 7's gate. Upstream's `MatterBeamerTileEntity` is a 200,000 FE machine with
# one material slot, a 20-tick clock, a redstone signal, a wrench-linked spawner and a
# `beamRfPerObject` cost; its send adds the material's `blocks * factor` to the store the
# spawner's recipe's `item1..3` names.
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
place_block "$BEAMER_BLOCK" 200 101 -12
beamer 200 101 -12
[ "$B_CAP" = 200000 ] || fail "the matter beamer's capacity reads $B_CAP, expected 200000"
expect_beamer_energy 0
expect_beamer_dest none
expect_beamer_slot -
expect_sent 0
expect_lit false
echo "  the fresh beamer: $B_ENERGY/$B_CAP FE, dest=$B_DEST, slot=$B_SLOT, sent=$B_SENT, lit=$B_LIT"

echo "== AH1: a link names a spawner within eight blocks; linking the beamer to itself unlinks it =="
ctl command "execute in minecraft:the_end run setblock 200 101 -14 minecraft:stone" >/dev/null
ctl wait 6 >/dev/null
link 200 101 -12 200 101 -14
[[ "$REPLY" == *"is not a spawner"* ]] || fail "a link to a stone block was not refused: $REPLY"
beamer 200 101 -12
expect_beamer_dest none
place_block "$SPAWNER_BLOCK" 200 101 -16
link 200 101 -12 200 101 -16
[[ "$REPLY" == *"sends to the spawner at"* ]] || fail "the spawner link was not made: $REPLY"
beamer 200 101 -12
expect_beamer_dest "[200,101,-16]"
# 12.17 blocks: upstream's maxBeamDistance is 8.
link 200 101 -12 202 101 0
[[ "$REPLY" == *"too far"* ]] || fail "a 12-block link was not refused past maxBeamDistance: $REPLY"
beamer 200 101 -12
expect_beamer_dest "[200,101,-16]"
link 200 101 -12 200 101 -12
[[ "$REPLY" == *"is unlinked"* ]] || fail "linking the beamer to itself did not unlink it: $REPLY"
beamer 200 101 -12
expect_beamer_dest none
link 200 101 -12 200 101 -16
[[ "$REPLY" == *"sends to the spawner at"* ]] || fail "the relink was not made: $REPLY"
echo "  linked to [200,101,-16]; a stone and a 12-block target were refused, and its own position unlinked it"

# The spawner's mob is the recipe the beamer matches against; 0 FE, so nothing spawns during the
# matter phases (a feed with the FE there is itself the spawn the next readout would read).
set_mob 200 101 -16 minecraft:zombie
[[ "$REPLY" == *"spawns minecraft:zombie for 800 FE"* ]] || fail "the spawner's zombie was not set: $REPLY"
matter_reset 200 101 -16
set_energy 200 101 -16 0

echo "== AH2: item1's material feeds the first store; 4,000 FE is two sends of 2,000 =="
set_material 200 101 -12 0 minecraft:rotten_flesh 8
set_energy 200 101 -12 4000
ctl command "execute in minecraft:the_end run setblock 200 101 -11 minecraft:redstone_block" >/dev/null
ctl wait 40 >/dev/null
beamer 200 101 -12
expect_beamer_energy 0
expect_beamer_slot minecraft:rotten_fleshx6
expect_sent 2
expect_lit true
spawner 200 101 -16
if [ "$SELFTEST" = 1 ] && [ "$SELFTEST_AT" = beamer ]; then
    echo "(selftest: asserting the beamer's sends added no matter)"
    expect_matter 0,0,0
else
    expect_matter 2,0,0
fi
expect_spawn_energy 0
expect_spawned 0
echo "  two sends: $B_SLOT, $B_ENERGY FE left, the store $S_MATTER"

echo "== AH3: item2's material (a list object) feeds the second store =="
set_material 200 101 -12 0 minecraft:dirt 8
set_energy 200 101 -12 4000
ctl wait 40 >/dev/null
beamer 200 101 -12
expect_beamer_energy 0
expect_beamer_slot minecraft:dirtx6
expect_sent 4
spawner 200 101 -16
expect_matter 2,2,0
echo "  two more sends: $B_SLOT, the stores $S_MATTER"

echo "== AH4: the living item (item3) carries its yield tag's factor: beef is 1.5 a block =="
set_material 200 101 -12 0 minecraft:beef 8
set_energy 200 101 -12 4000
ctl wait 40 >/dev/null
beamer 200 101 -12
expect_beamer_energy 0
expect_beamer_slot minecraft:beefx6
expect_sent 6
spawner 200 101 -16
expect_matter 2,2,3
echo "  beef feeds the living store: two blocks at 1.5, so $S_MATTER"

echo "== AH5: a material the recipe does not take is refused without spending anything =="
# Upstream consumes the FE before `addMatter` and burns it when the material is refused; the port
# writes the store and the FE only when the send happened.
set_material 200 101 -12 0 minecraft:cobblestone 8
set_energy 200 101 -12 4000
ctl wait 40 >/dev/null
beamer 200 101 -12
expect_beamer_energy 4000
expect_beamer_slot minecraft:cobblestonex8
expect_sent 6
spawner 200 101 -16
expect_matter 2,2,3
echo "  cobblestone is no material for the zombie: $B_SLOT kept, $B_ENERGY FE kept, stores $S_MATTER"

echo "== AH6: with no energy the beamer sends nothing =="
# The buffer is emptied *before* the material goes in: with the 4,000 FE of AH5 still there, the
# fresh material is itself a send during the command's own wait (slice 7's trap, the same one).
set_energy 200 101 -12 0
set_material 200 101 -12 0 minecraft:rotten_flesh 8
ctl wait 40 >/dev/null
beamer 200 101 -12
expect_beamer_energy 0
expect_beamer_slot minecraft:rotten_fleshx8
expect_sent 6
spawner 200 101 -16
expect_matter 2,2,3
echo "  0 FE: $B_SLOT stays, sent=$B_SENT, stores $S_MATTER"

echo "== AH7: without a redstone signal the beamer sends nothing and goes dark =="
ctl command "execute in minecraft:the_end run setblock 200 101 -11 minecraft:air" >/dev/null
ctl wait 4 >/dev/null
set_energy 200 101 -12 4000
ctl wait 20 >/dev/null
beamer 200 101 -12
expect_beamer_energy 4000
expect_beamer_slot minecraft:rotten_fleshx8
expect_sent 6
expect_lit false
echo "  unpowered: $B_ENERGY FE kept, $B_SLOT kept, lit=$B_LIT"

echo "== AH8: an empty slot clears the beamer's glow =="
# The slot is emptied before the signal returns, for the same reason as AH6.
set_material 200 101 -12 0 minecraft:air 0
ctl command "execute in minecraft:the_end run setblock 200 101 -11 minecraft:redstone_block" >/dev/null
ctl wait 20 >/dev/null
beamer 200 101 -12
expect_beamer_slot -
expect_beamer_energy 4000
expect_sent 6
expect_lit false
echo "  an empty slot: slot=$B_SLOT, lit=$B_LIT"

echo "== AH9: a broken beamer's item carries its destination, its material and its energy =="
ctl command "execute in minecraft:the_end run setblock 200 101 -11 minecraft:air" >/dev/null
ctl wait 4 >/dev/null
set_material 200 101 -12 0 minecraft:rotten_flesh 1
set_energy 200 101 -12 800
ctl command "gamemode survival" >/dev/null
ctl wait 20 >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
break_block 200 101 -12 minecraft:iron_pickaxe
pick_up_at 200 101 -12 "$BEAMER_BLOCK"
DROP_LINE=$(held_item_line "$BEAMER_BLOCK")
[ -n "$DROP_LINE" ] || fail "no /data get reply for the picked-up matter beamer: $(ctl messages 8 | jq -c '.chat')"
[[ "$DROP_LINE" == *"minecraft:block_entity_data"* ]] \
    || fail "the dropped beamer carries no block-entity data: $DROP_LINE"
echo "  $DROP_LINE" >&2
place_kept 200 101 -12 "$BEAMER_BLOCK"
beamer 200 101 -12
expect_beamer_dest "[200,101,-16]"
expect_beamer_slot minecraft:rotten_fleshx1
expect_beamer_energy 800
expect_sent 6
echo "  the placed beamer still sends to $B_DEST with $B_SLOT and $B_ENERGY FE"

# ---- slice 9: the matter transmitter / receiver / booster -----------------------
TRANSMITTER_BLOCK=rftoolsutility:matter_transmitter
RECEIVER_BLOCK=rftoolsutility:matter_receiver
TX_X=203; TX_Y=101; TX_Z=8
RX_X=203; RX_Y=101; RX_Z=12

transmitter() { # transmitter X Y Z  -> T_DIAL T_ENERGY T_STATE
    NONCE=$((NONCE + 1))
    control transmitter "$1" "$2" "$3" "$NONCE"
    local line="$REPLY"
    T_ENERGY=$(echo "$line" | sed -n 's/.*energy=\([0-9]*\)\/200000.*/\1/p')
    T_DIAL=$(echo "$line" | sed -n 's/.*dial=\([^ ]*\).*/\1/p')
    T_STATE=$(echo "$line" | sed -n 's/.*state=\([^ ]*\).*/\1/p')
}
set_dial() { control dial "$@"; }
player_dim() { ctl state | jq -r '.dimension // empty'; }
player_raw() { ctl state | jq -r '.player.position | @csv'; }
expect_arrived() { # expect_arrived DIM X Y Z
    [ "$P_DIM" = "$1" ] || fail "the player is in '$P_DIM', expected '$1'"
    # Compare the arrival coordinate within one block (the teleport lands at block+0.5/+1).
    local px py pz
    px=$(echo "$P_POS" | cut -d, -f1 | tr -d '"')
    py=$(echo "$P_POS" | cut -d, -f2 | tr -d '"')
    pz=$(echo "$P_POS" | cut -d, -f3 | tr -d '"')
    awk -v a="$px" -v b="$2" -v c="$py" -v d="$3" -v e="$pz" -v f="$4" \
        'BEGIN{ if ((a-b)<-0.75||(a-b)>0.75||(c-d)<-0.75||(c-d)>0.75||(e-f)<-0.75||(e-f)>0.75) exit 1 }' \
        || fail "the player landed at $P_POS, expected near [$2,$3,$4]"
}

echo "== AI: a transmitter and a receiver placed from their items read empty and idle =="
ctl command "gamemode creative" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_end run setblock $TX_X $TX_Y $TX_Z minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock $RX_X $RX_Y $RX_Z minecraft:air" >/dev/null
place_block "$TRANSMITTER_BLOCK" "$TX_X" "$TX_Y" "$TX_Z"
place_block "$RECEIVER_BLOCK" "$RX_X" "$RX_Y" "$RX_Z"
ctl wait 8 >/dev/null
[ "$(block_name "$TX_X" "$TX_Y" "$TX_Z")" = "$TRANSMITTER_BLOCK" ] || fail "the transmitter did not place"
[ "$(block_name "$RX_X" "$RX_Y" "$RX_Z")" = "$RECEIVER_BLOCK" ] || fail "the receiver did not place"
transmitter "$TX_X" "$TX_Y" "$TX_Z"
[ "$T_ENERGY" = "0" ] || fail "a fresh transmitter holds $T_ENERGY FE, expected 0"
[ "$T_DIAL" = "none" ] || fail "a fresh transmitter is dialed to $T_DIAL, expected none"
[ "$T_STATE" = "idle" ] || fail "a fresh transmitter is $T_STATE, expected idle"
echo "  $REPLY"

echo "== AI1: standing in the beam of an undialed transmitter moves nothing (the control) =="
set_energy "$TX_X" "$TX_Y" "$TX_Z" 200000
ctl command "execute in minecraft:the_end run tp @s $TX_X.5 $((TX_Y + 1)) $TX_Z.5" >/dev/null
ctl wait 60 >/dev/null
P_DIM=$(player_dim); P_POS=$(player_raw)
echo "  undialed: dimension=$P_DIM position=$P_POS"
expect_arrived minecraft:the_end "$TX_X.5" "$((TX_Y + 1))" "$TX_Z.5"

echo "== AI2: dialing the transmitter to the receiver teleports the player to it =="
set_dial "$TX_X" "$TX_Y" "$TX_Z" minecraft:the_end "$RX_X" "$RX_Y" "$RX_Z"
ctl command "execute in minecraft:the_end run tp @s $TX_X.5 $((TX_Y + 1)) $TX_Z.5" >/dev/null
ctl wait 80 >/dev/null
P_DIM=$(player_dim); P_POS=$(player_raw)
echo "  dialed: dimension=$P_DIM position=$P_POS"
if [ "${SELFTEST:-0}" = 1 ] && [ "${SELFTEST_AT:-}" = teleport ]; then
    # Invert the assertion: the player must NOT have moved for this leg to pass.
    if awk -v p="$(echo "$P_POS" | cut -d, -f3 | tr -d '"')" -v s="$((TX_Z + 0.5))" \
        'BEGIN{ d=p-s; if(d<0)d=-d; exit (d<0.75) }'; then
        fail "SELFTEST teleport: the player was still in the beam, expected a teleport to z=$RX_Z"
    fi
fi
expect_arrived minecraft:the_end "$RX_X.5" "$((RX_Y + 1))" "$RX_Z.5"
transmitter "$TX_X" "$TX_Y" "$TX_Z"
echo "  after the teleport the transmitter reads $REPLY"

# ---- slice 68: the dialing family -------------------------------------------------
DIALER_BLOCK=rftoolsutility:dialing_device
SD_BLOCK=rftoolsutility:simple_dialer
DIM=minecraft:the_end
DX=202; DY=101; DZ=8
SDX=204; SDY=101; SDZ=8

expect_transmitter_dial() { # expect_transmitter_dial X Y Z [DIM RX RY RZ | none]
    transmitter "$1" "$2" "$3"
    if [ "$4" = none ]; then
        [[ "$REPLY" == *"dial=none"* ]] || fail "the transmitter reads '$REPLY', expected no dial"
    else
        [[ "$REPLY" == *"dial=$4@[$5, $6, $7]"* ]] \
            || fail "the transmitter reads '$REPLY', expected dial=$4@[$5, $6, $7]"
    fi
}
dialer() { # dialer X Y Z -> DL_ENERGY DL_TX DL_NEAREST DL_DESTS
    NONCE=$((NONCE + 1))
    control dialer "$1" "$2" "$3" "$NONCE"
    local line="$REPLY"
    DL_ENERGY=$(echo "$line" | sed -n 's/.*energy=\([0-9]*\)\/[0-9]*.*/\1/p')
    DL_TX=$(echo "$line" | sed -n 's/.*transmitters=\([0-9]*\).*/\1/p')
    DL_NEAREST=$(echo "$line" | sed -n 's/.*nearest=\(\[[^]]*\]\).*/\1/p')
    DL_DESTS=$(echo "$line" | sed -n 's/.*destinations=\([0-9]*\).*/\1/p')
    DL_ENERGY=${DL_ENERGY:-0}; DL_TX=${DL_TX:-0}; DL_DESTS=${DL_DESTS:-0}
}
destinations() { # destinations -> DEST_REPLY
    NONCE=$((NONCE + 1))
    control destinations "$NONCE"
    DEST_REPLY=$REPLY
}

echo "== AI3: a dialing device beside the transmitter controls it, and the receiver is a destination =="
# Stand within reach of the layout (the AI2 teleport left the player on the receiver).
ctl command "execute in minecraft:the_end run tp @s $((TX_X)).5 101 $((TX_Z + 2)).5" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_end run setblock $DX $DY $DZ minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock $SDX $SDY $SDZ minecraft:air" >/dev/null
place_block "$DIALER_BLOCK" "$DX" "$DY" "$DZ"
ctl wait 8 >/dev/null
[ "$(block_name "$DX" "$DY" "$DZ")" = "$DIALER_BLOCK" ] || fail "the dialing device did not place"
set_energy "$DX" "$DY" "$DZ" 50000
dialer "$DX" "$DY" "$DZ"
[ "$DL_ENERGY" = 50000 ] || fail "the dialing device holds $DL_ENERGY FE, expected 50000"
[ "$DL_TX" -ge 1 ] || fail "the dialing device sees $DL_TX transmitters, expected the one at $TX_X,$TX_Y,$TX_Z"
[ "$DL_NEAREST" = "[$TX_X, $TX_Y, $TX_Z]" ] \
    || fail "the dialing device's nearest transmitter is '$DL_NEAREST', expected [$TX_X, $TX_Y, $TX_Z]"
[ "$DL_DESTS" -ge 1 ] || fail "the destination table holds $DL_DESTS entries, expected the receiver"
destinations
R_ID=$(printf '%s' "$DEST_REPLY" | grep -o "[0-9]*=$DIM@\[$RX_X, $RX_Y, $RX_Z\]" | head -1 | cut -d= -f1 || true)
[ -n "$R_ID" ] || fail "the receiver at $RX_X,$RX_Y,$RX_Z is not in the destination table: $DEST_REPLY"
echo "  the receiver at $RX_X,$RX_Y,$RX_Z is destination id $R_ID"

echo "== AI4: dialing by destination id points the transmitter at the receiver =="
set_dial "$TX_X" "$TX_Y" "$TX_Z" none 0 0 0
ctl wait 10 >/dev/null
expect_transmitter_dial "$TX_X" "$TX_Y" "$TX_Z" none
set_energy "$DX" "$DY" "$DZ" 50000
control dialer-dial "$DX" "$DY" "$DZ" "$R_ID" false
[[ "$REPLY" == *"dialed the transmitter at [$TX_X, $TX_Y, $TX_Z] to destination $R_ID"* ]] \
    || fail "the dialing device did not dial: $REPLY"
[[ "$REPLY" == *"49000 FE left"* ]] || fail "the dial did not cost 1,000 FE: $REPLY"
expect_transmitter_dial "$TX_X" "$TX_Y" "$TX_Z" "$DIM" "$RX_X" "$RX_Y" "$RX_Z"
control dialer-dial "$DX" "$DY" "$DZ" 999 false
[[ "$REPLY" == *"refused destination 999"* ]] || fail "an unknown destination was not refused: $REPLY"
expect_transmitter_dial "$TX_X" "$TX_Y" "$TX_Z" "$DIM" "$RX_X" "$RX_Y" "$RX_Z"
if selftest_at dial; then
    fail "SELFTEST dial: the transmitter is dialed to $DIM@[$RX_X, $RX_Y, $RX_Z] (observed: $REPLY), expected it to stay undialed (the inverted assertion proves the dial can fail) (selftest: must fail)"
fi

echo "== AI5: a player standing on the dial-by-id transmitter arrives at the receiver =="
set_energy "$TX_X" "$TX_Y" "$TX_Z" 200000
ctl command "execute in minecraft:the_end run tp @s $TX_X.5 $((TX_Y + 1)) $TX_Z.5" >/dev/null
ctl wait 80 >/dev/null
P_DIM=$(player_dim); P_POS=$(player_raw)
echo "  dial-by-id arrival: dimension=$P_DIM position=$P_POS"
expect_arrived "$DIM" "$RX_X.5" "$((RX_Y + 1))" "$RX_Z.5"

echo "== AI5b: a once dial is spent by its teleport =="
set_energy "$TX_X" "$TX_Y" "$TX_Z" 200000
control dialer-dial "$DX" "$DY" "$DZ" "$R_ID" true
[[ "$REPLY" == *"dialed the transmitter"* ]] || fail "the once dial was refused: $REPLY"
expect_transmitter_dial "$TX_X" "$TX_Y" "$TX_Z" "$DIM" "$RX_X" "$RX_Y" "$RX_Z"
ctl command "execute in minecraft:the_end run tp @s $TX_X.5 $((TX_Y + 1)) $TX_Z.5" >/dev/null
ctl wait 80 >/dev/null
P_DIM=$(player_dim); P_POS=$(player_raw)
expect_arrived "$DIM" "$RX_X.5" "$((RX_Y + 1))" "$RX_Z.5"
expect_transmitter_dial "$TX_X" "$TX_Y" "$TX_Z" none
echo "  the once dial was cleared by its teleport: $REPLY"

echo "== AI6: the simple dialer dials on a rising redstone edge only =="
place_block "$SD_BLOCK" "$SDX" "$SDY" "$SDZ"
ctl wait 8 >/dev/null
[ "$(block_name "$SDX" "$SDY" "$SDZ")" = "$SD_BLOCK" ] || fail "the simple dialer did not place"
control simpledialer-set "$SDX" "$SDY" "$SDZ" "$TX_X" "$TX_Y" "$TX_Z" "$R_ID" false north
set_dial "$TX_X" "$TX_Y" "$TX_Z" none 0 0 0
ctl wait 10 >/dev/null
control simpledialer "$SDX" "$SDY" "$SDZ"
[[ "$REPLY" == *"transmitter=$DIM@[$TX_X, $TX_Y, $TX_Z]"* ]] \
    || fail "the simple dialer does not hold the transmitter: $REPLY"
[[ "$REPLY" == *"receiver=$R_ID"* ]] || fail "the simple dialer does not hold the receiver id: $REPLY"
[[ "$REPLY" == *"resolved=$DIM@[$RX_X, $RX_Y, $RX_Z]"* ]] \
    || fail "the simple dialer does not resolve the receiver id through the table: $REPLY"
ctl wait 20 >/dev/null
expect_transmitter_dial "$TX_X" "$TX_Y" "$TX_Z" none
echo "  no redstone: the simple dialer dialed nothing"
ctl command "execute in minecraft:the_end run setblock $SDX $SDY $((SDZ - 1)) minecraft:redstone_block" >/dev/null
ctl wait 20 >/dev/null
expect_transmitter_dial "$TX_X" "$TX_Y" "$TX_Z" "$DIM" "$RX_X" "$RX_Y" "$RX_Z"
echo "  a redstone rising edge: the simple dialer dialed the transmitter"
set_dial "$TX_X" "$TX_Y" "$TX_Z" none 0 0 0
ctl wait 30 >/dev/null
expect_transmitter_dial "$TX_X" "$TX_Y" "$TX_Z" none
echo "  still powered: an emptied dial is not re-written (the edge, not the level)"
ctl command "execute in minecraft:the_end run setblock $SDX $SDY $((SDZ - 1)) minecraft:air" >/dev/null
ctl wait 10 >/dev/null
ctl command "execute in minecraft:the_end run setblock $SDX $SDY $((SDZ - 1)) minecraft:redstone_block" >/dev/null
ctl wait 20 >/dev/null
expect_transmitter_dial "$TX_X" "$TX_Y" "$TX_Z" "$DIM" "$RX_X" "$RX_Y" "$RX_Z"
echo "  power off and on again: the next rising edge dialed again"

echo "== AI7: the destination table survives save + relaunch =="
ctl save >/dev/null
ctl wait 10 >/dev/null
ctl quit >/dev/null 2>&1 || true
sleep 2
launch
ctl command "execute in minecraft:the_end run tp @s $((X0 + 2)).5 101 0.5" >/dev/null
ctl wait 40 >/dev/null
destinations
[[ "$DEST_REPLY" == *"$R_ID=$DIM@[$RX_X, $RX_Y, $RX_Z]"* ]] \
    || fail "after a relaunch the destination table lost id $R_ID: $DEST_REPLY"
echo "  after save + relaunch: $DEST_REPLY"

echo "== AI9: the dialer's receiver check answers the receiver's own mask for 5,000 FE =="
control dialer-dial "$DX" "$DY" "$DZ" "$R_ID" false
[[ "$REPLY" == *"dialed the transmitter"* ]] || fail "the dial before the check failed: $REPLY"
expect_transmitter_dial "$TX_X" "$TX_Y" "$TX_Z" "$DIM" "$RX_X" "$RX_Y" "$RX_Z"
set_energy "$DX" "$DY" "$DZ" 50000
set_energy "$RX_X" "$RX_Y" "$RX_Z" 3000
control dialer-check "$DX" "$DY" "$DZ" "$R_ID"
CHECK_REPLY=$REPLY
[[ "$CHECK_REPLY" == *"receiver power low"* ]] || fail "a 3,000 FE receiver was not reported low on power: $CHECK_REPLY"
[[ "$CHECK_REPLY" == *"45000 FE left"* ]] || fail "the check did not cost exactly 5,000 FE: $CHECK_REPLY"
dialer "$DX" "$DY" "$DZ"
[ "$DL_ENERGY" = 45000 ] || fail "after one check the dialing device holds $DL_ENERGY FE, expected 45000"
set_energy "$RX_X" "$RX_Y" "$RX_Z" 5000
control dialer-check "$DX" "$DY" "$DZ" "$R_ID"
[[ "$REPLY" == *": ok"* ]] || fail "a 5,000 FE receiver was not ok: $REPLY"
[[ "$REPLY" == *"40000 FE left"* ]] || fail "the second check did not cost exactly 5,000 FE: $REPLY"
echo "  the checks: 45,000 then 40,000 FE left, low then ok"
control dialer-dial "$DX" "$DY" "$DZ" -1 false
[[ "$REPLY" == *"interrupted"* ]] || fail "the interrupt was not answered as interrupted: $REPLY"
expect_transmitter_dial "$TX_X" "$TX_Y" "$TX_Z" none
echo "  the interrupt cleared the transmitter's dial"
if selftest_at dial_check; then
    fail "SELFTEST dial_check: a 3,000 FE receiver was answered 'receiver power low' and charged 5,000 FE (observed: $CHECK_REPLY), expected the check to refuse without a charge (the inverted assertion proves the check can fail) (selftest: must fail)"
fi

echo "== AI8: the dialing family on screen =="
ctl command "execute in minecraft:the_end run tp @s $((TX_X)).5 101 $((RX_Z + 4)).5" >/dev/null
ctl wait 10 >/dev/null
ctl look-at "$((TX_X))" 101.5 "$DZ" >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
ctl screenshot "$SHOT_DIR/rftoolsutility-dialing.png" \
    || fail "the screenshot leg captured no frame (offscreen)"
echo "  screenshot: rftoolsutility-dialing.png (the dialing device, transmitter and simple dialer)"

echo "== AI10: the environmental controller's player list gates the whitelist and the blacklist =="
ENV_BLOCK=rftoolsutility:environmental_controller
EX=202; EY=101; EZ=6
# The tank from the persistence phase is still standing at (202,101,6) and this is the
# last phase, so clear the cell (and keep the floor under it) before the controller goes in.
ctl command "execute in minecraft:the_end run setblock $EX $EY $EZ minecraft:air" >/dev/null
ctl wait 4 >/dev/null
env_read() { # env_read -> EN_EFFECTS EN_PLAYERS EN_ACTIVE EN_ENERGY
    NONCE=$((NONCE + 1))
    control environmental "$EX" "$EY" "$EZ" "$NONCE"
    local line="$REPLY"
    EN_EFFECTS=$(echo "$line" | sed -n 's/.*effects=\([^ ]*\).*/\1/p')
    EN_PLAYERS=$(echo "$line" | sed -n 's/.*players=\([^ ]*\).*/\1/p')
    EN_ACTIVE=$(echo "$line" | sed -n 's/.*active=\([a-z]*\).*/\1/p')
    EN_ENERGY=$(echo "$line" | sed -n 's/.*energy=\([0-9]*\)\/.*/\1/p')
    echo "  $line" >&2
}
env_clear() { ctl command "effect clear @s" >/dev/null; ctl wait 2 >/dev/null; }
env_phase() { # env_phase MODE [PLAYERS] -> EN_EFFECTS EN_PLAYERS EN_ACTIVE EN_ENERGY
    env_clear
    if [ "$#" -ge 2 ]; then
        control environmental-set "$EX" "$EY" "$EZ" 20 100 104 "$1" true "$2"
    else
        control environmental-set "$EX" "$EY" "$EZ" 20 100 104 "$1" true
    fi
    # Charge after the set: a fresh controller's default area (radius 50, y 30..70)
    # costs 6,440 FE/tick and drains a buffer charged first within seconds.
    set_energy "$EX" "$EY" "$EZ" 100000
    ctl wait 40 >/dev/null
    env_read
}
place_block "$ENV_BLOCK" "$EX" "$EY" "$EZ"
control buffer "$EX" "$EY" "$EZ" 0 rftoolsutility:poison_module 1
ctl command "execute in minecraft:the_end run tp @s $((EX + 2)).5 $EY $EZ.5" >/dev/null
ctl wait 20 >/dev/null
# The empty whitelist affects nobody (`isPlayerAffected`: whitelist contains(name)).
env_phase whitelist
[ "$EN_ACTIVE" = true ] || fail "the charged controller did not activate: $REPLY"
[ -n "$EN_ENERGY" ] || fail "the readout carried no energy: $REPLY"
[ "$EN_ENERGY" -gt 90000 ] || fail "the controller did not keep its charge: energy=$EN_ENERGY"
[ "$EN_PLAYERS" = "-" ] || fail "a fresh controller's player list reads '$EN_PLAYERS', expected '-'"
[ "$EN_EFFECTS" = none ] || fail "an empty whitelist affected the player: effects=$EN_EFFECTS"
echo "  the empty whitelist: effects=none"
# The player's own name, from the server's /list, is what the whitelist matches.
ctl chat "/list" >/dev/null
ctl wait 4 >/dev/null
PLAYER_NAME=$(ctl messages 12 | jq -r '.chat[]' | sed -nE 's/.*players online: ([^,]+).*/\1/p' | head -1)
[ -n "$PLAYER_NAME" ] || fail "the player name did not parse from /list: $(ctl messages 8 | jq -c '.chat')"
env_phase whitelist "$PLAYER_NAME"
[ "$EN_PLAYERS" = "$PLAYER_NAME" ] || fail "the whitelist did not save $PLAYER_NAME: $REPLY"
[ "$EN_EFFECTS" = minecraft:poison@1 ] || fail "the whitelisted player read effects=$EN_EFFECTS, expected minecraft:poison@1"
WL_EFFECTS=$EN_EFFECTS
echo "  the whitelist of $PLAYER_NAME: effects=$WL_EFFECTS"
# The same name in a blacklist excludes the player.
env_phase blacklist "$PLAYER_NAME"
[ "$EN_EFFECTS" = none ] || fail "the blacklisted player read effects=$EN_EFFECTS, expected none"
echo "  the blacklist of $PLAYER_NAME: effects=none"
# Someone else listed leaves the player affected.
env_phase blacklist SomebodyElse
[ "$EN_EFFECTS" = minecraft:poison@1 ] || fail "a blacklist of SomebodyElse left the player at effects=$EN_EFFECTS, expected minecraft:poison@1"
echo "  the blacklist of SomebodyElse: effects=minecraft:poison@1"
# A dash clears the list again.
env_phase whitelist -
[ "$EN_PLAYERS" = "-" ] && [ "$EN_EFFECTS" = none ] \
    || fail "a dash did not clear the list: players=$EN_PLAYERS effects=$EN_EFFECTS"
env_clear
ctl screenshot "$SHOT_DIR/rftoolsutility-environmental-players.png" \
    || fail "the screenshot leg captured no frame (offscreen)"
echo "  screenshot: rftoolsutility-environmental-players.png (the controller and its module)"
if selftest_at environmental_players; then
    fail "SELFTEST environmental_players: the whitelisted player read effects=$WL_EFFECTS, expected the list to be ignored (the inverted assertion proves the list can fail) (selftest: must fail)"
fi

echo "== AI11: the tablet reads a redstone module on its linked screen =="
# Slice 72: the tablet's one-line readout took only the first text module; a
# redstone module on the linked screen now renders its own text, the channel's
# value from the world table (RedstoneClientScreenModule.render: the exact
# number in analog mode, the yes/no text digitally).
TB_SCREEN_X=204; TB_SCREEN_Y=101; TB_SCREEN_Z=-2
TB_TX=200; TB_TY=101; TB_TZ=-6
# A fresh strip for this last phase's blocks: no earlier machine may share a cell.
ctl command "execute in minecraft:the_end run fill 198 $TB_TY -17 204 $TB_TY -1 minecraft:air" >/dev/null
ctl wait 10 >/dev/null
place_block "rftoolsutility:screen" "$TB_SCREEN_X" "$TB_SCREEN_Y" "$TB_SCREEN_Z"
place_block "rftoolsutility:redstone_transmitter" "$TB_TX" "$TB_TY" "$TB_TZ"
ctl chat "/rftoolsutility redstone-set $TB_TX $TB_TY $TB_TZ 9 true north" >/dev/null
ctl wait 12 >/dev/null
# `redstone-set` answers "Redstone channel set to 9, analog=true, input to the north." with no
# `/rftoolsutility` prefix, so `control`'s prefix picker cannot read it (it took an older line).
TB_SET=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 'Redstone channel set to 9' || true)
[ -n "$TB_SET" ] || fail "the transmitter did not take channel 9: $(ctl messages 12 | jq -r '.chat[]' | head -3 | tr '\n' '|')"
echo "  $TB_SET" >&2
# Nine dust fed by a redstone block: the ninth, the transmitter's input, settles
# at 15 - 8 = 7 (each dust decrements by one).
ctl command "execute in minecraft:the_end run fill $TB_TX $TB_TY -15 $TB_TX $TB_TY -7 minecraft:redstone_wire" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_end run setblock $TB_TX $TB_TY -16 minecraft:redstone_block" >/dev/null
ctl wait 30 >/dev/null
TB_LINE_STATE=$(ctl block "$TB_TX" "$TB_TY" -7 | jq -r '.state // empty')
[[ "$TB_LINE_STATE" == *"power=7"* ]] \
    || fail "the dust line at [$TB_TX,$TB_TY,-7] reads '$TB_LINE_STATE', expected power=7"
TB_NONCE=700
tablet_read() {
    TB_NONCE=$((TB_NONCE + 1))
    ctl chat "/rftoolsutility tablet $TB_NONCE" >/dev/null
    ctl wait 8 >/dev/null
    TB_REPLY=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 "nonce=$TB_NONCE" || true)
    [ -n "$TB_REPLY" ] || fail "no tablet reply for nonce $TB_NONCE"
    echo "  $TB_REPLY" >&2
}
ctl give rftoolsutility:tablet_screen 1 >/dev/null
ctl wait 6 >/dev/null
hold "rftoolsutility:tablet_screen"
control tablet-link "$TB_SCREEN_X" "$TB_SCREEN_Y" "$TB_SCREEN_Z"
[[ "$REPLY" == *"screen=minecraft:the_end@[$TB_SCREEN_X, $TB_SCREEN_Y, $TB_SCREEN_Z]"* ]] \
    || fail "the tablet did not link to the screen: $REPLY"
control screen-redstone "$TB_SCREEN_X" "$TB_SCREEN_Y" "$TB_SCREEN_Z" 0 9 true
[[ "$REPLY" == *"[0]=redstone:channel=9 value=7"* ]] \
    || fail "the analog redstone module did not read 7 on the screen: $REPLY"
tablet_read
[[ "$TB_REPLY" == *"line=7"* ]] \
    || fail "the tablet did not read the analog redstone module's 7: $TB_REPLY"
if selftest_at tablet_redstone; then
    fail "SELFTEST tablet_redstone: the tablet reads line=7 for channel 9 at power 7 (observed: $TB_REPLY), expected no redstone line (the inverted assertion proves the tablet redstone read can fail) (selftest: must fail)"
fi

echo "== AI11b: the drained channel reads 0, and a digital module reads on/off =="
ctl command "execute in minecraft:the_end run setblock $TB_TX $TB_TY -16 minecraft:air" >/dev/null
ctl wait 30 >/dev/null
TB_LINE_STATE=$(ctl block "$TB_TX" "$TB_TY" -7 | jq -r '.state // empty')
[[ "$TB_LINE_STATE" == *"power=0"* ]] \
    || fail "the drained dust at [$TB_TX,$TB_TY,-7] reads '$TB_LINE_STATE', expected power=0"
tablet_read
[[ "$TB_REPLY" == *"line=0"* ]] \
    || fail "the tablet did not follow the drained channel to 0: $TB_REPLY"
control screen-redstone "$TB_SCREEN_X" "$TB_SCREEN_Y" "$TB_SCREEN_Z" 0 9 false
ctl command "execute in minecraft:the_end run setblock $TB_TX $TB_TY -16 minecraft:redstone_block" >/dev/null
ctl wait 30 >/dev/null
tablet_read
[[ "$TB_REPLY" == *"line=on"* ]] \
    || fail "the digital tablet module did not read on at power 7: $TB_REPLY"
ctl command "execute in minecraft:the_end run tp @s 202.5 $TB_TY -1.5" >/dev/null
ctl wait 10 >/dev/null
ctl look-at-block "$TB_SCREEN_X" "$TB_SCREEN_Y" "$TB_SCREEN_Z" west >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl screenshot "$SHOT_DIR/rftoolsutility-tablet-redstone.png" \
    || fail "the screenshot leg captured no frame (offscreen)"
echo "  screenshot: rftoolsutility-tablet-redstone.png (the screen and the held tablet)"
ctl command "execute in minecraft:the_end run setblock $TB_TX $TB_TY -16 minecraft:air" >/dev/null
ctl wait 30 >/dev/null
tablet_read
[[ "$TB_REPLY" == *"line=off"* ]] \
    || fail "the digital tablet module did not read off at power 0: $TB_REPLY"

echo "== AI12: the tablet reads a block-monitor module on its linked screen =="
# Slice 76: the monitor mode (channel -1) asks the block beside its target for
# the signal toward the target (RedstoneScreenModule.getData), resolved through
# the screen's own level; the tablet line renders that resolved signal like the
# screen readout does (RedstoneClientScreenModule.render: the exact number in
# analog mode, the yes/no text digitally).
TM_TX=200; TM_TY=101; TM_TZ=-3
ctl command "execute in minecraft:the_end run setblock $TM_TX $TM_TY $TM_TZ minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run setblock $((TM_TX - 1)) $TM_TY $TM_TZ minecraft:redstone_block" >/dev/null
ctl wait 8 >/dev/null
control screen-redstone-monitor "$TB_SCREEN_X" "$TB_SCREEN_Y" "$TB_SCREEN_Z" 0 "$TM_TX" "$TM_TY" "$TM_TZ" west true
[[ "$REPLY" == *"[0]=redstone:channel=-1 target=$TM_TX,$TM_TY,$TM_TZ side=west active=true value=15 analog=true text=15"* ]] \
    || fail "the monitor module did not read 15 from the redstone block: $REPLY"
tablet_read
[[ "$TB_REPLY" == *"line=15"* ]] \
    || fail "the tablet did not read the block monitor's 15: $TB_REPLY"
if selftest_at tablet_monitor; then
    fail "SELFTEST tablet_monitor: the tablet reads line=15 for the block monitor at power 15 (observed: $TB_REPLY), expected no block-monitor line (the inverted assertion proves the tablet monitor read can fail) (selftest: must fail)"
fi
# The differential: the same module beside stone reads 0.
ctl command "execute in minecraft:the_end run setblock $((TM_TX - 1)) $TM_TY $TM_TZ minecraft:stone" >/dev/null
ctl wait 8 >/dev/null
tablet_read
[[ "$TB_REPLY" == *"line=0"* ]] \
    || fail "the tablet did not follow the monitor to 0 beside stone: $TB_REPLY"
# Digital mode: on while the redstone block is there, off with the source removed.
ctl command "execute in minecraft:the_end run setblock $((TM_TX - 1)) $TM_TY $TM_TZ minecraft:redstone_block" >/dev/null
ctl wait 8 >/dev/null
control screen-redstone-monitor "$TB_SCREEN_X" "$TB_SCREEN_Y" "$TB_SCREEN_Z" 0 "$TM_TX" "$TM_TY" "$TM_TZ" west false
tablet_read
[[ "$TB_REPLY" == *"line=on"* ]] \
    || fail "the digital tablet monitor did not read on at power 15: $TB_REPLY"
ctl screenshot "$SHOT_DIR/rftoolsutility-tablet-monitor.png" \
    || fail "the screenshot leg captured no frame (offscreen)"
echo "  screenshot: rftoolsutility-tablet-monitor.png (the screen module and the held tablet)"
ctl command "execute in minecraft:the_end run fill $((TM_TX - 1)) $TM_TY $TM_TZ $TM_TX $TM_TY $TM_TZ minecraft:air" >/dev/null
ctl wait 8 >/dev/null
tablet_read
[[ "$TB_REPLY" == *"line=off"* ]] \
    || fail "the digital tablet monitor did not read off with the source removed: $TB_REPLY"

echo "== AJ: the wire passes its input side's strength to its output side only =="
# The wire was ported in slice 19; this is its proof in the default leg at 7ec3f5b.
# A redstone block on a north-facing wire's input side lights a vanilla lamp against
# its output side and stamps the wire's own state at signal 15; the block removed
# darkens both; a second wire in the chain reads the first's strength unchanged
# (`WireTileEntity.getRedstoneOutput` returns its cached powerLevel as-is - a wire is
# a pass-through, not vanilla dust's one-per-block decrement).
WX=200; WY=101
W_IN=-19; W_1=-18; W_2=-17; W_LAMP1=-17; W_LAMP2=-16
ctl command "execute in minecraft:the_end run fill $((WX - 1)) $WY -20 $((WX + 3)) $((WY + 1)) -14 minecraft:air" >/dev/null
ctl wait 8 >/dev/null
ctl command "gamemode creative" >/dev/null
ctl wait 4 >/dev/null
wire_state() { ctl block "$1" "$2" "$3" | jq -r '.state // empty'; }
lamp_lit() { wire_state "$1" "$2" "$3" | grep -q 'lit=true'; }
wire_signal() { wire_state "$1" "$2" "$3" | sed -n 's/.*signal=\([0-9][0-9]*\).*/\1/p'; }
wire_read() { # wire_read X Y Z -> Q_INPUT Q_POWER Q_OUTPUT Q_FORWARD Q_FACING Q_LAMP
    NONCE=$((NONCE + 1))
    say "rftoolsutility wire $1 $2 $3 $NONCE"
    ctl wait 12 >/dev/null
    local line
    line=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 "nonce=$NONCE" || true)
    [ -n "$line" ] || fail "no fresh /rftoolsutility wire reply for nonce $NONCE at $1,$2,$3: $(ctl messages 8 | jq -c '.chat')"
    echo "  $line" >&2
    Q_INPUT=$(sed -n 's/.*input=\([0-9-]*\).*/\1/p' <<<"$line")
    Q_POWER=$(sed -n 's/.*power=\([0-9-]*\).*/\1/p' <<<"$line")
    Q_OUTPUT=$(sed -n 's/.*output=\([0-9-]*\).*/\1/p' <<<"$line")
    Q_FORWARD=$(sed -n 's/.*forward=\(\[[^]]*\]\).*/\1/p' <<<"$line")
    Q_FACING=$(sed -n 's/.*facing=\([a-z]*\).*/\1/p' <<<"$line")
    Q_LAMP=$(sed -n 's/.*lamp=\([a-z]*\).*/\1/p' <<<"$line")
    [ -n "$Q_INPUT" ] && [ -n "$Q_POWER" ] && [ -n "$Q_OUTPUT" ] && [ -n "$Q_FORWARD" ] \
        && [ -n "$Q_FACING" ] && [ -n "$Q_LAMP" ] \
        || fail "the wire line did not parse: $line"
    [ "$Q_POWER" = "$Q_OUTPUT" ] || fail "the wire's power and output disagree in the reply: $line"
}

echo "== AJ0: the wire is placed from its item and set north, and the lamp is dark unfed =="
place_block "rftoolsutility:wire" "$WX" "$WY" "$W_1"
ctl chat "/rftoolsutility wire-set $WX $WY $W_1 north" >/dev/null
ctl wait 8 >/dev/null
ctl command "execute in minecraft:the_end run setblock $WX $WY $W_LAMP1 minecraft:redstone_lamp" >/dev/null
ctl wait 20 >/dev/null
wire_read "$WX" "$WY" "$W_1"
[ "$Q_INPUT" = 0 ] && [ "$Q_POWER" = 0 ] && [ "$Q_FACING" = north ] \
    || fail "a fresh, unfed wire reads input=$Q_INPUT power=$Q_POWER facing=$Q_FACING, expected 0/0/north"
[ "$Q_FORWARD" = "[$WX, $WY, $((W_1 + 1))]" ] \
    || fail "the north-facing wire forwards to $Q_FORWARD, expected the lamp side [$WX, $WY, $((W_1 + 1))]"
if lamp_lit "$WX" "$WY" "$W_LAMP1"; then fail "the lamp is lit with no source"; fi

echo "== AJ1: a redstone block on the input side lights the lamp on the output side =="
ctl command "execute in minecraft:the_end run setblock $WX $WY $W_IN minecraft:redstone_block" >/dev/null
ctl wait 30 >/dev/null
lamp_lit "$WX" "$WY" "$W_LAMP1" \
    || fail "the lamp against the wire's output side is dark while the input side is fed: $(wire_state $WX $WY $W_LAMP1)"
[ "$(wire_signal $WX $WY $W_1)" = 15 ] \
    || fail "the fed wire's signal state is '$(wire_signal $WX $WY $W_1)', expected 15: $(wire_state $WX $WY $W_1)"
wire_read "$WX" "$WY" "$W_1"
[ "$Q_INPUT" = 15 ] && [ "$Q_POWER" = 15 ] \
    || fail "the fed wire reads input=$Q_INPUT power=$Q_POWER, expected 15/15"
[ "$Q_LAMP" = lit ] || fail "the wire's live lamp read is $Q_LAMP, expected lit"

echo "== AJ2: removing the redstone block darkens the lamp and the wire =="
ctl command "execute in minecraft:the_end run setblock $WX $WY $W_IN minecraft:air" >/dev/null
ctl wait 30 >/dev/null
if lamp_lit "$WX" "$WY" "$W_LAMP1"; then fail "the lamp stayed lit after the redstone block was removed"; fi
[ "$(wire_signal $WX $WY $W_1)" = 0 ] \
    || fail "the unfed wire's signal state is '$(wire_signal $WX $WY $W_1)', expected 0"
wire_read "$WX" "$WY" "$W_1"
[ "$Q_INPUT" = 0 ] && [ "$Q_POWER" = 0 ] \
    || fail "the unfed wire reads input=$Q_INPUT power=$Q_POWER, expected 0/0"

echo "== AJ3: a second wire in the chain reads the first's strength unchanged =="
ctl command "execute in minecraft:the_end run setblock $WX $WY $W_LAMP1 minecraft:air" >/dev/null
place_block "rftoolsutility:wire" "$WX" "$WY" "$W_2"
ctl chat "/rftoolsutility wire-set $WX $WY $W_2 north" >/dev/null
ctl wait 8 >/dev/null
ctl command "execute in minecraft:the_end run setblock $WX $WY $W_LAMP2 minecraft:redstone_lamp" >/dev/null
ctl command "execute in minecraft:the_end run setblock $WX $WY $W_IN minecraft:redstone_block" >/dev/null
ctl wait 40 >/dev/null
wire_read "$WX" "$WY" "$W_1"
W1_POWER=$Q_POWER
wire_read "$WX" "$WY" "$W_2"
[ "$Q_INPUT" = 15 ] || fail "the second wire reads input=$Q_INPUT, expected 15 from the first wire"
[ "$Q_POWER" = "$W1_POWER" ] \
    || fail "the second wire passes $Q_POWER, the first $W1_POWER - a wire chain must pass the same strength"
[ "$Q_POWER" = 15 ] \
    || fail "the chain's second wire passes $Q_POWER, expected 15 (the artefact passes powerLevel through; vanilla dust's one-per-block decrement is not this block's rule)"
lamp_lit "$WX" "$WY" "$W_LAMP2" || fail "the lamp at the end of the two-wire chain is dark"

echo "== AJ4: the wire run on screen =="
ctl command "execute in minecraft:the_end run tp @s 202.5 $WY -17.5" >/dev/null
ctl wait 10 >/dev/null
ctl look-at-block "$WX" "$WY" "$W_2" east >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl screenshot "$SHOT_DIR/rftoolsutility-wire.png" \
    || fail "the screenshot leg captured no frame (offscreen)"
echo "  screenshot: rftoolsutility-wire.png (the fed two-wire chain and its lamp)"
if selftest_at wire; then
    fail "SELFTEST wire: the redstone block feeds the wire chain and the far lamp is lit (observed: $(wire_state $WX $WY $W_LAMP2)), expected it dark (the inverted assertion proves the wire leg can fail) (selftest: must fail)"
fi

echo "== AK0: a fresh tank and its working cells =="
FX=202; FY=101; FZ=10
ctl command "execute in minecraft:the_end run fill $((FX - 1)) $FY $FZ $((FX + 1)) $((FY + 2)) $FZ minecraft:air" >/dev/null
ctl wait 4 >/dev/null
ctl command "execute in minecraft:the_end run setblock $FX 100 $FZ minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run setblock $FX $FY $FZ rftoolsutility:tank" >/dev/null
ctl command "gamemode survival" >/dev/null
ctl wait 8 >/dev/null
[ "$(block_name "$FX" "$FY" "$FZ")" = "$BLOCK" ] \
    || fail "the tank did not set at $FX,$FY,$FZ: $(ctl block "$FX" "$FY" "$FZ" | jq -c .)"
info "$FX" "$FY" "$FZ"
expect_amount 0

# The tank's one-slot menu (`TankTE.CONTAINER_FACTORY` / `data/rftoolsutility/horizon/menu/tank.json`):
# an empty-hand click opens the block's own content menu on the integrated screen;
# `ctl click-slot` puts a bucket into (or takes it out of) the filter slot.
open_tank_menu() { # X Y Z -> FILTER_SLOT
    ctl command "execute in minecraft:the_end run tp @s $(($1 - 2)).5 $2 $3.5" >/dev/null
    ctl wait 6 >/dev/null
    # An empty *hand* opens the menu; select an empty hotbar slot so the bucket
    # held in hotbar.0 stays available to click into the filter slot.
    ctl select 9 >/dev/null
    ctl wait 4 >/dev/null
    ctl look-at-block "$1" "$2" "$3" west >/dev/null 2>&1 || true
    ctl wait 2 >/dev/null
    ctl interact "$1" "$2" "$3" >/dev/null || fail "the interact did not open the tank menu"
    ctl wait-for screen container --timeout 10 >/dev/null \
        || fail "the tank did not open a menu (screen=$(ctl state | jq -r '.screen // ""'))"
    # Let the client finish building the container layout before synthesizing
    # pixel clicks: click-slot uses slot_position() while the hit test uses the
    # last built layout, so a click on the first frame can land on a stale rect.
    ctl wait 12 >/dev/null
    local n
    n=$(ctl screen | jq '[.slots[] | select(.slot >= 300)] | length')
    [ "$n" = 1 ] || fail "the tank menu shows $n container slots, expected 1: $(ctl screen | jq -c '.slots')"
    FILTER_SLOT=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300) | .slot] | .[0]')
    echo "  tank menu filter slot: $FILTER_SLOT ($(ctl screen | jq -c --argjson s "$FILTER_SLOT" '[.slots[] | select(.slot == $s)]')))" >&2
}

filter_items() { # read the tank block entity's Items tag from the server (/data get)
    ctl command "data get block $FX $FY $FZ Items" >/dev/null
    ctl wait 4 >/dev/null
    ctl messages 10 | jq -r '.chat[]' | grep -m1 'has the following block data' || true
}

menu_put_filter() { # ITEM -> picks ITEM from the hotbar and clicks it into FILTER_SLOT
    hold "$1"
    open_tank_menu "$FX" "$FY" "$FZ"
    local src
    src=$(ctl screen | jq -r --arg i "$1" '[.slots[] | select(.slot < 300 and .item == $i) | .slot][0] // ""')
    [ -n "$src" ] || fail "$1 is not in the open tank menu's inventory slots: $(ctl screen | jq -c '.slots')"
    ctl click-slot "$src" >/dev/null || fail "cannot pick up $1 from slot $src"
    ctl wait 6 >/dev/null
    echo "  after pick: slots=$(ctl screen | jq -c '[.slots[] | select(.item != null)]'); carried=$(ctl menu | jq -c '.carried')" >&2
    ctl click-slot "$FILTER_SLOT" >/dev/null || fail "cannot click $1 into filter slot $FILTER_SLOT"
    ctl wait 12 >/dev/null
    echo "  after place: slots=$(ctl screen | jq -c '[.slots[] | select(.item != null)]'); carried=$(ctl menu | jq -c '.carried'); nbt=$(filter_items)" >&2
    ctl close >/dev/null 2>&1 || true
    ctl wait 6 >/dev/null
    open_tank_menu "$FX" "$FY" "$FZ"
    echo "  reopened filter slot: $(ctl screen | jq -c --argjson s "$FILTER_SLOT" '[.slots[] | select(.slot == $s)]'); slots=$(ctl screen | jq -c '[.slots[] | select(.item != null)]'); carried=$(ctl menu | jq -c '.carried')" >&2
    ctl close >/dev/null 2>&1 || true
    ctl wait 4 >/dev/null
    if filter_items | grep -q "$1"; then
        echo "  the tank's filter slot holds $1 (server block data)" >&2
    else
        fail "the tank's filter slot does not hold $1 after the menu click: $(filter_items)"
    fi
}

echo "== AK1: a water bucket clicked into the tank's menu filter slot =="
menu_put_filter "$WATER_BUCKET"

echo "== AK2: the water filter refuses lava and still admits water =="
click_with "$FX" "$FY" "$FZ" "$LAVA_BUCKET"
info "$FX" "$FY" "$FZ"
if selftest_at tank_filter; then
    echo "(selftest: asserting the lava click was accepted)"
    expect_amount "$BUCKET"
    [ "$FLUID" = "minecraft:lava" ] || fail "the selftest expected lava, the tank holds '$FLUID'"
    fail "SELFTEST tank_filter: the water-filtered tank accepted lava ($AMOUNT mB of $FLUID), expected the lava click to be refused (the inverted assertion proves the filter lock can fail) (selftest: must fail)"
else
    expect_amount 0
    [ "$FLUID" = empty ] || fail "the water-filtered tank took '$FLUID' (the filter may be empty: check the menu slot reply above)"
    expect_held "$LAVA_BUCKET"
fi
click_with "$FX" "$FY" "$FZ" "$WATER_BUCKET"
info "$FX" "$FY" "$FZ"
expect_amount "$BUCKET"
[ "$FLUID" = "minecraft:water" ] || fail "the filtered tank holds '$FLUID', expected minecraft:water"
click_with "$FX" "$FY" "$FZ" "$EMPTY_BUCKET"
info "$FX" "$FY" "$FZ"
expect_amount 0
echo "  filter water: lava refused, water filled, drained back to $AMOUNT mB"

echo "== AK3: clear the filter through the menu, and lava is accepted =="
open_tank_menu "$FX" "$FY" "$FZ"
echo "  before clear: filter slot=$(ctl screen | jq -c --argjson s "$FILTER_SLOT" '[.slots[] | select(.slot == $s)]'); carried=$(ctl menu | jq -c '.carried')" >&2
ctl click-slot "$FILTER_SLOT" >/dev/null || fail "cannot take the filter stack out of slot $FILTER_SLOT"
ctl wait 12 >/dev/null
echo "  after clear click: filter slot=$(ctl screen | jq -c --argjson s "$FILTER_SLOT" '[.slots[] | select(.slot == $s)]'); carried=$(ctl menu | jq -c '.carried'); nbt=$(filter_items)" >&2
ctl close >/dev/null 2>&1 || true
ctl wait 6 >/dev/null
if filter_items | grep -q "$WATER_BUCKET"; then
    fail "the filter slot still holds $WATER_BUCKET after clearing through the menu: $(filter_items)"
fi
echo "  no filter: the filter slot is empty (server block data)" >&2
click_with "$FX" "$FY" "$FZ" "$LAVA_BUCKET"
info "$FX" "$FY" "$FZ"
expect_amount "$BUCKET"
[ "$FLUID" = "minecraft:lava" ] || fail "the cleared tank holds '$FLUID', expected minecraft:lava"
echo "  no filter: the same lava bucket fills $AMOUNT mB"

echo "== AK4: the filtered tank and its menu on screen =="
menu_put_filter "$WATER_BUCKET"
open_tank_menu "$FX" "$FY" "$FZ"
ctl command "execute in minecraft:the_end run tp @s $((FX - 3)).5 101 $FZ.5" >/dev/null
ctl wait 8 >/dev/null
ctl look-at-block "$FX" "$FY" "$FZ" west >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl screenshot "$SHOT_DIR/rftoolsutility-tank-filter.png" \
    || fail "the screenshot leg captured no frame (offscreen)"
echo "  screenshot: rftoolsutility-tank-filter.png (the tank's open menu with the water bucket filter)"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null

echo "PASS: a fresh tank is empty (level 0); a water bucket fills exactly 1,000 mB, swaps the hand to an empty bucket and raises the block's level to 1; an empty bucket drains exactly 1,000 mB back and restores the water bucket and level 0; at 31,500 mB one more bucket does not fit; the capacity is exactly 32,000 mB; a lava bucket is refused by a water tank; an empty bucket on an empty tank does nothing; the same click fills a vanilla cauldron (so the click path works); 5,000 mB of water survive save + relaunch with the level re-mirrored to 2; a broken 5,000 mB tank drops one tank whose item carries minecraft:block_entity_data with that water, and placing that item restores a 5,000 mB tank at level 2; an empty tank's item carries no block-entity data and places back empty; an item doctored to 99,999 mB places a tank clamped to the 32,000 mB capacity; a crafter placed from its item is empty and knows no recipe; a recipe is taught from the engine's crafting table while a fifth slot and a smelting recipe are refused; no energy crafts nothing; 5,000 FE and three logs become twelve planks for exactly 300 FE; an input the recipe does not take is left alone; a full output buffer refuses the operation without consuming or spending; chained crafting in int mode turns four logs into four crafting tables for 400 FE; a broken crafter keeps its recipes, buffer and energy on its own item, which placing back restores; its loot is gated by the iron-tool tag, so a wooden pickaxe drops nothing and an iron one drops it; a spawner placed from its item knows no mob, holds no FE and no matter, and 70 mob recipes are in force; a mob no recipe names is refused while minecraft:zombie is set from its own 800 FE recipe with its own matter amounts; with no energy it spawns nothing; with no energy it spawns nothing, and 800 FE with the three matter stores empty spawns nothing and keeps its 800 FE (the matter gate); one matter type one unit short spawns nothing and spends nothing; exactly the recipe's 0.1/0.2/20 and its 800 FE spawn exactly one zombie within 12 blocks and leave 0 FE and empty stores; a surplus of 1.1/1.2/21 spawns one more and leaves exactly 1 in every store (each short by its own amount), and re-setting the same mob keeps them; minecraft:blaze costs its own 1,000 FE and its own 0.1/0.5/30 matter and spawns one blaze, and setting a new mob clears the previous mob's matter; a broken spawner's item carries its mob, its numbers and its matter, which placing it back restores; a crafter3 keeps eight taught recipes and, stocked for eight cycles and charged 800 FE, runs exactly eight cycles with all eight products (0 FE left); a crafter2 keeps four recipes and refuses a fifth; the same eight teaches and the same stock on a crafter1 stop at its two recipes and craft only their two products; a broken crafter3's item carries all eight recipes in minecraft:block_entity_data, which placing it back keeps; and with the same crafter and spawner at the same x,y,z in the End and the Overworld, only the fed End pair acts — twelve planks for 300 FE and one zombie at its own spawn point for its FE and its matter — while the unfed Overworld twin keeps its buffer, its energy, its matter and its spawn point empty; a matter beamer placed from its item is unlinked, empty and dark, a link must name a spawner within eight blocks and its own position unlinks it, 4,000 FE and eight rotten flesh are two sends of 2,000 FE each into the zombie recipe's first store (6 left, 2,0,0), dirt feeds the second (2,2,0), the living beef feeds the third at its 1.5 yield (2,2,3), a material the recipe does not take and a machine at 0 FE and an unpowered machine and an empty slot all send nothing, and a broken beamer's item carries its destination, its material and its energy back; a dialing device beside a transmitter sees exactly that transmitter and the registered receiver as a destination; dialing by destination id points the transmitter at the receiver for 1,000 FE while an unknown id is refused and changes nothing; a player standing on the dial-by-id transmitter arrives at the receiver; and the simple dialer dials on a redstone rising edge only (a held signal never re-dials), a once dial is spent by the teleport it performs, with the destination table surviving save + relaunch; and a dialing device's receiver check charges exactly 5,000 FE and answers the receiver's own mask (receiver power low at 3,000 FE, ok at 5,000), while an interrupt clears the transmitter's dial; and the environmental controller's player list gates its whitelist and blacklist: an empty whitelist affects nobody, the whitelisted player gets poison, a blacklist of that player excludes them and a blacklist of someone else does not, and a dash clears the list; and the tablet reads a redstone module on its linked screen: the analog module prints channel 9's exact 7 (the dust line at power 7) and 0 after the line drains, and the digital module prints on then off; and the wire passes its input side's strength to its output side only: a redstone block on its input side lights the lamp against its output side and stamps its own state at signal 15, removing the block darkens both, and a second wire in the chain reads the same 15 (a pass-through, not vanilla dust's decrement); and a water bucket clicked into the tank's own menu filter slot: lava is refused while water still fills, and taking the bucket back out of the menu filter slot lets the same lava bucket fill (the refusal is the filter's)"
