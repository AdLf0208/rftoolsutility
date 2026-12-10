#!/usr/bin/env bash
# Focused, fail-capable slice-27 leg: the environmental controller's *seventh distinct id*.
#
# Artefact (f799314): createPoisonModule() =
#   PotionEffectModule.create("poison", 1, PlayerBuff.BUFF_POISON,
#                             POISON_RFPERTICK.get(), () -> poisonAvailable.get());
# EnvironmentalConfiguration.java:124-129: "poisonRFPerTick" default 0.02,
# "poisonAvailable" a server config boolean default false, mobsPowerMultiplier 2.0.
# The pin has no mod-config surface: the port bakes the functional state (poison applies
# to players, the value an admin opts into) and records the default-off policy as a
# deviation. The buff half (BUFF_POISON) stays blocked(no-player-buff-oracle).
# The first two modules name minecraft:regeneration at amplifiers 0/2 (0.0015/0.0045);
# haste names minecraft:haste at 0 (0.001); speed minecraft:speed at 0 (0.001);
# night vision minecraft:night_vision at 0 (0.001); luck minecraft:luck at 0 (0.002);
# water breathing a sixth, minecraft:water_breathing at 0 (0.001); poison a seventh,
# minecraft:poison at amplifier 1 (poison II) for 0.02.
#
# Arithmetic recomputed from the artefact and the port's own truncation rule, NOT trusted
# from the brief: radius 20 / y 100..104 gives volume (int)(20^2 x pi x 5) = 6283.
# Each module pays (int)(rfPerTick x 6283):
#   regen 9, regen+ 28, haste 6, speed 6, night vision 6, luck 12, water breathing 6,
#   poison (int)(0.02 x 6283) = 125
#   => eight modules sum 198, and MODE_ALL doubles it => rf = 396 FE/tick — the pure
#   arithmetic, confirmed by the port's Rust test. The artefact's ENV_MODULES is 7, so the
#   game leg installs poison in slot 0 in place of the weaker regeneration module:
#   28+6+6+6+12+6+125 = 189, x2 => rf = 378, asserted after the in-game measurement.
#
# The readout's effects= field is the player's own full LivingRef::effects list, so seven
# ids are asserted at once. Every claim is a parsed field of a nonce-pinned ctl reply,
# never an absent error.
export LC_ALL=C
[ -z "${RFU_DEBUG:-}" ] || set -x

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/rftoolsutility
CTL=${CTL:-}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SCRATCH_ROOT=${E2E_TMP:-/tmp/opencode}
SOCK=${SOCK:-$SCRATCH_ROOT/rftoolsutility-environmental8.sock}
SELFTEST=${SELFTEST:-0}
SELFTEST_AT=${SELFTEST_AT:-environmental8}
CONTROL=${CONTROL:-0}
KEEP=${KEEP:-0}
WORLD=RFToolsUtilityE2E8
X0=200

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -n "$CTL" ] || { echo "set CTL= to this pin's horizon-ctl (launcher-game.sh env)" >&2; exit 1; }
[ -n "$GAME" ] || { echo "set GAME= to a game built with this package" >&2; exit 1; }
if [ "$CONTROL" = 1 ]; then
    [ -n "${CONTROL_GAME:-}" ] || { echo "set CONTROL_GAME= to the unmodded Nightly" >&2; exit 1; }
    GAME=$CONTROL_GAME
fi
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

SCRATCH=$(mktemp -d "$SCRATCH_ROOT/rftoolsutility-environmental8.XXXXXX")
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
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

# Parse the controller's own readout. The nonce pins this reply under chat load.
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

echo "artefact f799314: poison = PotionEffectModule.create(\"poison\", 1, BUFF_POISON, 0.02, poisonAvailable); poisonRFPerTick default 0.02, MAXTICKS=180, duration=540"
echo "volume radius 20 / y 100..104 = 6283: regen 9, plus 28, haste 6, speed 6, night vision 6, luck 12, water breathing 6, poison 125, sum 198, MODE_ALL x2 = 396 (pure eight-module arithmetic)"
echo "the artefact's ENV_MODULES is 7, so the game leg installs poison into slot 0 in place of the weaker regeneration module: 28+6+6+6+12+6+125 = 189, x2 = 378; poison's own truncation is (int)(0.02x6283) = 125"

launch
arena

echo "== EN8-0: a fresh controller has no module and no effect =="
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

echo "== EN8-1: two same-potion modules give one effect at amplifier 2 and rf=74 =="
ctl chat "/rftoolsutility buffer $PX $PY $PZ 0 rftoolsutility:regeneration_module 1" >/dev/null
ctl chat "/rftoolsutility buffer $PX $PY $PZ 1 rftoolsutility:regenerationplus_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl chat "/rftoolsutility energy $PX $PY $PZ 100000" >/dev/null
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 2 ] || fail "the two modules were not inserted: $REPLY"
[ "$EN_RF" = 74 ] || fail "two modules cost rf=$EN_RF, expected 74 = (9+28)x2: $REPLY"
[ "$EN_EFFECTS" = minecraft:regeneration@2 ] \
    || fail "the two same-id modules read effects=$EN_EFFECTS, expected minecraft:regeneration@2: $REPLY"
E1=$ENERGY
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
D1=$((E1 - ENERGY))
[ "$D1" -gt 0 ] && [ $((D1 % 74)) -eq 0 ] \
    || fail "the two-module buffer fell by $D1 FE, not a positive multiple of 74: $REPLY"
echo "  two modules: the buffer fell $D1 FE = $((D1 / 74)) x 74 FE/tick"

echo "== EN8-2: the distinct haste module adds its own id and its own 12 FE/tick =="
clear_effect
ctl chat "/rftoolsutility buffer $PX $PY $PZ 2 rftoolsutility:haste_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 3 ] || fail "the haste module was not inserted into slot 2: $REPLY"
[ "$EN_RF" = 86 ] \
    || fail "three modules cost rf=$EN_RF, expected 86 = (9+28+6)x2 (a 12 rise from 74): $REPLY"
[ "$EN_EFFECTS" = minecraft:regeneration@2,minecraft:haste@0 ] \
    || fail "three modules read effects=$EN_EFFECTS, expected minecraft:regeneration@2,minecraft:haste@0: $REPLY"
E2=$ENERGY
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
D2=$((E2 - ENERGY))
[ "$D2" -gt 0 ] && [ $((D2 % 86)) -eq 0 ] \
    || fail "the three-module buffer fell by $D2 FE, not a positive multiple of 86: $REPLY"
echo "  three modules: the buffer fell $D2 FE = $((D2 / 86)) x 86 FE/tick"

echo "== EN8-3: the distinct speed module adds a THIRD id and its own 12 FE/tick =="
clear_effect
ctl chat "/rftoolsutility buffer $PX $PY $PZ 3 rftoolsutility:speed_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 4 ] || fail "the speed module was not inserted into slot 3: $REPLY"
[ "$EN_RF" = 98 ] \
    || fail "four modules cost rf=$EN_RF, expected 98 = (9+28+6+6)x2 (a 12 rise from 86): $REPLY"
[ "$EN_EFFECTS" = minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0 ] \
    || fail "four modules read effects=$EN_EFFECTS, expected minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0: $REPLY"

echo "== EN8-4: the distinct night vision module adds a FOURTH id and its own 12 FE/tick =="
clear_effect
ctl chat "/rftoolsutility buffer $PX $PY $PZ 4 rftoolsutility:nightvision_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 5 ] || fail "the night vision module was not inserted into slot 4: $REPLY"
[ "$EN_RF" = 110 ] \
    || fail "five modules cost rf=$EN_RF, expected 110 = (9+28+6+6+6)x2 (a 12 rise from 98): $REPLY"
[ "$EN_EFFECTS" = minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0,minecraft:night_vision@0 ] \
    || fail "five modules read effects=$EN_EFFECTS, expected minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0,minecraft:night_vision@0: $REPLY"
E4=$ENERGY
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
D4=$((E4 - ENERGY))
[ "$D4" -gt 0 ] && [ $((D4 % 110)) -eq 0 ] \
    || fail "the five-module buffer fell by $D4 FE, not a positive multiple of 110: $REPLY"
echo "  five modules: the buffer fell $D4 FE = $((D4 / 110)) x 110 FE/tick"

echo "== EN8-5: the distinct luck module adds a FIFTH id and its own 24 FE/tick =="
clear_effect
ctl chat "/rftoolsutility buffer $PX $PY $PZ 5 rftoolsutility:luck_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 6 ] || fail "the luck module was not inserted into slot 5: $REPLY"
[ "$EN_RF" = 134 ] \
    || fail "six modules cost rf=$EN_RF, expected 134 = (9+28+6+6+6+12)x2 (a 24 rise from 110): $REPLY"
[ "$EN_EFFECTS" = minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0,minecraft:night_vision@0,minecraft:luck@0 ] \
    || fail "six modules read effects=$EN_EFFECTS, expected minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0,minecraft:night_vision@0,minecraft:luck@0: $REPLY"
E5=$ENERGY
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
D5=$((E5 - ENERGY))
[ "$D5" -gt 0 ] && [ $((D5 % 134)) -eq 0 ] \
    || fail "the six-module buffer fell by $D5 FE, not a positive multiple of 134: $REPLY"
echo "  six modules: the buffer fell $D5 FE = $((D5 / 134)) x 134 FE/tick (24 more per tick than five)"

echo "== EN8-6: the distinct water breathing module adds a SIXTH id and its own 12 FE/tick =="
clear_effect
ctl chat "/rftoolsutility buffer $PX $PY $PZ 6 rftoolsutility:waterbreathing_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 7 ] || fail "the water breathing module was not inserted into slot 6: $REPLY"
[ "$EN_RF" = 146 ] \
    || fail "seven modules cost rf=$EN_RF, expected 146 = (9+28+6+6+6+12+6)x2 (a 12 rise from 134; the brief's 122 is stale): $REPLY"
[ "$EN_EFFECTS" = minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0,minecraft:night_vision@0,minecraft:luck@0,minecraft:water_breathing@0 ] \
    || fail "seven modules read effects=$EN_EFFECTS, expected minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0,minecraft:night_vision@0,minecraft:luck@0,minecraft:water_breathing@0: $REPLY"
E6=$ENERGY
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
D6=$((E6 - ENERGY))
[ "$D6" -gt 0 ] && [ $((D6 % 146)) -eq 0 ] \
    || fail "the seven-module buffer fell by $D6 FE, not a positive multiple of 146: $REPLY"
echo "  seven modules: the buffer fell $D6 FE = $((D6 / 146)) x 146 FE/tick (12 more per tick than six)"

echo "== EN8-7: poison in slot 0 (replacing the weaker regeneration) adds a SEVENTH id at amplifier 1 =="
clear_effect
ctl chat "/rftoolsutility buffer $PX $PY $PZ 0 rftoolsutility:poison_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
# Poison costs 378 FE/tick here (against the earlier phases' 146), so recharge before
# the drop measurement; otherwise the controller deactivates at ~114 FE and D7 reads 0.
ctl chat "/rftoolsutility energy $PX $PY $PZ 100000" >/dev/null
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 7 ] || fail "the poison module was not inserted into slot 0: $REPLY"
[ "$EN_RF" = 378 ] \
    || fail "the seven-slot configuration with poison cost rf=$EN_RF, expected 378 = (28+6+6+6+12+6+125)x2 (ENV_MODULES is 7): $REPLY"
[ "$EN_EFFECTS" = minecraft:poison@1,minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0,minecraft:night_vision@0,minecraft:luck@0,minecraft:water_breathing@0 ] \
    || fail "seven slots read effects=$EN_EFFECTS, expected minecraft:poison@1,minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0,minecraft:night_vision@0,minecraft:luck@0,minecraft:water_breathing@0: $REPLY"
if [ "$SELFTEST" = 1 ] && [ "$SELFTEST_AT" = environmental8 ]; then
    # Invert one amplifier: the poison effect must be the artefact's amplifier 1, not 0.
    case ",$EN_EFFECTS," in
        *,minecraft:poison@1,*)
            fail "SELFTEST environmental8: the powered poison module read minecraft:poison@1, expected the amplifier inverted"
            ;;
    esac
fi
E7=$ENERGY
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
D7=$((E7 - ENERGY))
[ "$D7" -gt 0 ] && [ $((D7 % 378)) -eq 0 ] \
    || fail "the poison-configuration buffer fell by $D7 FE, not a positive multiple of 378: $REPLY"
echo "  poison configuration: the buffer fell $D7 FE = $((D7 / 378)) x 378 FE/tick (232 more per tick than seven modules without poison)"

echo "== EN8-8: restoring regeneration in slot 0 removes poison's id and restores 146 FE/tick (differential) =="
clear_effect
ctl chat "/rftoolsutility buffer $PX $PY $PZ 0 rftoolsutility:regeneration_module 1" >/dev/null
en_set "$PX" "$PY" "$PZ" 20 100 104 all true
ctl wait 60 >/dev/null
environmental_read "$PX" "$PY" "$PZ"
[ "$EN_MODULES" = 7 ] && [ "$EN_RF" = 146 ] \
    || fail "restoring regeneration did not restore the 146 FE/tick readout: $REPLY"
[ "$EN_EFFECTS" = minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0,minecraft:night_vision@0,minecraft:luck@0,minecraft:water_breathing@0 ] \
    || fail "after removing poison the full effect list read $EN_EFFECTS, expected minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0,minecraft:night_vision@0,minecraft:luck@0,minecraft:water_breathing@0: $REPLY"

echo "== EN8-9: an unknown module id is refused =="
if refusal=$(ctl give rftoolsutility:not_a_module 1 2>&1); then rc=0; else rc=$?; fi
echo "  give: rc=$rc $refusal"
[ "$rc" -ne 0 ] || [[ "$refusal" == *"Unknown"* ]] \
    || fail "an unknown module id was not refused: $refusal"

echo "PASS: with poison in slot 0 in place of the weaker regeneration module (the artefact's ENV_MODULES is 7) the player's own game effect store reads effects=minecraft:poison@1,minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0,minecraft:night_vision@0,minecraft:luck@0,minecraft:water_breathing@0 (seven distinct ids/amplifiers, poison at the artefact's amplifier 1), the parsed FE/tick rises from 146 to 378 = (28+6+6+6+12+6+(int)(0.02x6283)=125)x2, and the real buffer drop follows it; restoring regeneration removes poison's id and restores six ids and 146; SELFTEST_AT=environmental8 ends EXIT:1."
