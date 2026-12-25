//! RFTools Utility — the tank, the crafter and the spawner, as one `impl Hooks` at the crate
//! root.
//!
//! The carried content is this package's own `assets/` and `data/`; the behaviour is here.
//! [`TankPart`] and [`TankItemPart`] are the tank: a block entity whose tick mirrors its one
//! 32,000 mB tank into the block's `level` state, a bucket click the port performs itself, and
//! the contents travelling on the item. [`CrafterPart`] is the crafter: 41 slots, 50,000 FE and
//! a tick that runs taught 3x3 recipes from its buffer. [`SpawnerPart`] is the spawner:
//! 200,000 FE and a tick that spawns the mob its own recipe names, for that recipe's RF cost;
//! [`SpawnerRecipeKind`] is the `rftoolsutility:spawner` recipe kind its 70 carried mob recipes
//! need. [`SensorPart`], [`SequencerPart`], [`TimerPart`] and [`CounterPart`] are the four logic
//! blocks: a ten-tick block check, a rising-edge-driven 64-step pattern, a rising-edge-reloaded
//! delay that emits a one-tick 15 pulse every `delay` ticks, and a rising-edge pulse counter that
//! latches 15 when its count reaches the limit, all emitting a real 15/0 redstone signal.
//! [`AnalogPart`] and [`LogicPart`] are two redstone-output siblings: the analog compares
//! two side inputs and emits the artefact's own multiply-and-offset arithmetic clamped to 0..15,
//! and the logic gate combines three side signals into one 15/0 output through an eight-cell truth
//! table (`-1` keeps the previous output). [`InvCheckerPart`] checks the live item slots of the
//! neighbour on its input side every ten ticks and emits 15 when the configured slot holds at
//! least the configured count of a matching item; its matcher, damage mode, tag and input side are
//! written by `/rftoolsutility invchecker-set` in place of `GuiInvChecker`. [`RedTransmitterPart`]
//! and [`RedReceiverPart`] are the wireless channel pair: the transmitter writes the input-side
//! redstone strength into a numbered channel in the save's own mod-data file (the pin's equivalent
//! of the artefact's world-saved `RedstoneChannels`), and the receiver emits 15 in digital mode or
//! the exact 0..15 strength in analog mode; `/rftoolsutility redstone-set` replaces the two GUIs.
//! [`WirePart`] is the last logic sibling: a `LogicSlabBlock` that passes the input-side neighbour's
//! strength to the output side only, so a run of wires carries a signal down a line, with the
//! loop-guarded neighbour-change nudge of `WireTileEntity.checkRedstone`. Its input side and cached
//! strength live in the block state because the redstone hook can read state but not block-entity
//! data; `/rftoolsutility wire-set` replaces the GUI that set the jar's `logic_facing`.
//! [`EnvironmentalPart`] is the environmental controller: a 500,000 FE block entity with seven
//! module slots whose server tick reads the living entities in its radius/y-area and applies its
//! modules' effects every 180 ticks, at the artefact's volume-scaled FE/tick. Regeneration and
//! regeneration+ name `minecraft:regeneration` at amplifiers 0 and 2 (the stronger wins, each pays
//! its own cost); the slice-22 haste module names a distinct `minecraft:haste` at amplifier 0,
//! the slice-23 speed module a distinct `minecraft:speed` at amplifier 0, the slice-24 night
//! vision module a distinct `minecraft:night_vision` at amplifier 0, the slice-25 luck module a
//! distinct `minecraft:luck` at amplifier 0, the slice-26 water breathing module a distinct
//! `minecraft:water_breathing` at amplifier 0, and the slice-27 poison module a distinct
//! `minecraft:poison` at amplifier 1, so seven ids/amplifiers coexist.
//! `/rftoolsutility environmental` reads the player's full effect list
//! from the game's own effect store; `environmental-set` and `buffer` replace the GUI. The
//! client-only `EnvironmentalRenderer` is dropped as a standing deviation.
//! (The display-only `digit` is not ported: upstream's whole behaviour is a client renderer, with
//! no redstone output for a fail-capable lamp assertion.) The `/rftoolsutility …` commands serve
//! the harness, because upstream's controls are its GUIs.
//!
//! The numbers — the capacity, the fill level, what a bucket click does, the craft loop, the
//! spawn cost — are in [`runtime`], a plain module with no `mod_api` types, so `cargo test`
//! alone proves them.
use mod_api::{
    self, ActiveEffect, BlockClick, BlockDropsEvent, BlockEntityPart, BlockEntityRef,
    BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, BlockSignalEvent,
    ClientHost, Command, CommandArgumentValue, CommandSource, ComponentId, ComponentTypesEvent,
    Compound, ConfigPath, ContainerClickEvent, CraftingGrid, CraftingRecipeCodec,
    CraftingRecipeKind, Direction, ENERGY, EffectKey, EnderEntityTeleportEvent,
    EnderPearlTeleportEvent, EnergyHandler, FLUIDS, Flow, FluidResource, FluidStack, Hand, Hooks,
    Host, HostBlockStates, HostSide, HostTransaction, ITEM_FLUIDS, ITEMS, Identifier,
    InteractionResult, InventoryTickEvent, IsSignalSourceEvent, ItemComponentHandler,
    ItemInteractMobEvent, ItemKey, ItemPart, ItemPlace, ItemResource, ItemStack,
    LeftClickBlockEvent, LevelHost, LevelRef, LivingFallEvent, LoopContext, MenuContainer,
    MenuPart, MenuSlotRulesEvent, MobCategory, MobSpawnPlacementCheckEvent, ModContainer,
    ModEnergyBuffer, ModFluidTanks, MouseScrollingEvent, NeighbourUpdate, OnBlockPlacedByEvent,
    OnLeftClickEntityEvent, PlayerRef, PlayerToggleFlightEvent, RecipeInput, RegisterCommandsEvent,
    Registrar, RegistrationContext, RunModCommandEvent, Screen, ScreenEvent, ServerHost,
    ServerTickEvent, SpawnCheck, SpawnReason, Tag, Text, Transaction, UseItemEvent,
    UseItemOnBlockEvent, UseItemOnEvent, UseOnEvent, UsePhase, fluid_util,
};
use std::sync::{Mutex, OnceLock};

pub mod runtime;

use crate::runtime::{
    environmental_listed, environmental_players, environmental_players_update,
    redstone_monitor_module_active, redstone_monitor_query, screen_set_redstone_monitor,
};
use runtime::{
    ADVANCED_MAX_TARGETS, ADVANCED_PORTER_CAPACITY, ADVANCED_PORTER_SPEED_BONUS, AVERAGE_YIELD,
    AnalogData, AnalyzerStatus, BEAMER_CAPACITY, BEAMER_RECEIVE, BOOST_RF, BUCKET, BUFFER_IN,
    BUFFER_IN_SLOTS, BUFFER_OUT, BUFFER_OUT_SLOTS, CAPACITY, CHANNEL_UNSET, CONTROLLER_CAPACITY,
    CRAFTER_CAPACITY, CRAFTER_RECEIVE, CRAFTER_SLOTS, ChannelClick, ChannelItemKind, CheckStack,
    Click, CounterData, CounterState, CraftMode, CrafterTier, DIALER_CAPACITY, DIALER_H_RANGE,
    DIALER_RECEIVE, DIALER_V_RANGE, DamageMode, Destination, DestinationTable,
    ENVIRONMENTAL_CAPACITY, ENVIRONMENTAL_EFFECT_DURATION, ENVIRONMENTAL_MOB_MULTIPLIER,
    ENVIRONMENTAL_RECEIVE, FEATHERFALLING_BUFF_TICKS, FEATHERFALLINGPLUS_BUFF_TICKS,
    FLIGHT_BUFF_TICKS, GHOST_INPUT, GHOST_RESULT, HIGH_YIELD, InformationData, InvCheckerData,
    LOW_YIELD, LogicInputs, LogicTable, MATTER_STORAGE, MAX_BEAM_DISTANCE, MatterSource, MobRecipe,
    ModuleSide, NOTELEPORT_AREA_GRACE_TICKS, NoTeleportArea, PEACEFUL_AREA_GRACE_TICKS,
    PORTER_CAPACITY, PorterAdd, PorterData, PorterTick, ProbeData, RECEIVER_CAPACITY,
    RECEIVER_RECEIVE, REDSTONE_CHANNEL_UNSET, RF_PER_TICK, RedstoneChannels, SCREEN_MODULE_SLOTS,
    SENSOR_OFF, SENSOR_ON, SPAWNER_CAPACITY, SPAWNER_RECEIVE, ScreenModule, ScreenModuleKind,
    SensorKind, SequencerData, SequencerMode, SequencerState, Speed, SyringeData,
    TRANSMITTER_CAPACITY, TRANSMITTER_RECEIVE, TabletLink, Tank, TimerData, TimerState, add_matter,
    analog_branch, analog_neighbours, analog_output, analyzer_due, analyzer_status, beam_due,
    beam_reach, beam_send, bucket_click, bucket_click_filtered, button_module_state, button_press,
    carried, channel_click, check_output, clamped, clock_module_text, clock_module_time,
    controller_pass, controller_reach, counter_module_active, counter_signal,
    counter_tick as run_counter_tick, counterplus_module_active, dial_status_text,
    energy_module_active, energyplus_module_active, environmental_affected,
    environmental_default_maxy, environmental_default_miny, environmental_default_mode,
    environmental_default_radius, environmental_due, environmental_effects, environmental_in_area,
    environmental_module_total, environmental_rf_needed, environmental_volume, featherfalling_fall,
    fill_level, flight_granted_may_fly, flight_restored_may_fly, fluid_module_active,
    fluidplus_module_active, force_teleport, format_channels, hit_forward, holds_filter_item,
    in_beam, invchecker_countdown, invchecker_due, invchecker_signal, inventory_module_active,
    inventory_slot_index, inventoryplus_module_active, logic_cell, logic_neighbours, logic_output,
    machineinfo_module_active, machineinfo_progress, machineinfo_value, noteleport_vetoed,
    parse_channels, peaceful_spawn_refused, placements, plan, porter_add_target, porter_cycle,
    porter_receive_tiered, porter_start_bonus, porter_tick, probe_click, receiver_output,
    receiver_ready, receiver_registration, recipe_for, redstone_module_text, result_range,
    rising_edge, screen_pass_cost, screen_set_button, screen_set_counter, screen_set_counterplus,
    screen_set_energy, screen_set_energyplus, screen_set_fluid, screen_set_fluidplus,
    screen_set_inventory, screen_set_inventoryplus, screen_set_machineinfo, screen_set_module,
    screen_set_redstone, sensor_due, sensor_front, sensor_sees, sensor_signal,
    sequencer_tick as run_sequencer_tick, simple_dialer_rising, spawn_at, spawn_cycle, spend,
    start_cost, start_time, steps, syringe_capture, syringe_is_full, syringe_matches_recipe,
    syringe_percent, syringe_recipe_matches, tablet_line, timer_signal,
    timer_tick as run_timer_tick, transmitter_update, wire_forward, wire_loop_allows, wire_output,
    wire_source,
};

/// The tank block and its item (`TankModule.TANK`).
const TANK: &str = "rftoolsutility:tank";
/// The block entity type the port declares for it (`EntityBlock.newBlockEntity`).
const TANK_TYPE: &str = "tank";
/// The block entity type's registry id, which `minecraft:block_entity_data` tags its payload with
/// (`TypedEntityData.loadInto` only loads data whose `id` names the block entity it is placed as).
const TANK_TYPE_ID: &str = "rftoolsutility:tank";
/// The block's fill-level property (`TankTE.computeLevel` → `tank<level>`).
const KEY_LEVEL: &str = "level";
/// The tank's index in its fluid table (upstream has one tank).
const TANK_INDEX: usize = 0;
/// The tank's one menu slot: the filter (`TankTE.SLOT_FILTER`).
const TANK_FILTER: usize = 0;
/// The tank's menu type, declared in `data/rftoolsutility/horizon/menu/tank.json` and named
/// by the block's declaration and its container.
const TANK_MENU: &str = "rftoolsutility:tank";
/// The vanilla component that moves a block entity's saved data on its item
/// (`BlockEntity.applyComponentsFromItemStack`).
const BLOCK_ENTITY_DATA: &str = "minecraft:block_entity_data";

// ---------------------------------------------------------------------------
// The crafter (slice 3)
// ---------------------------------------------------------------------------

/// The crafter tiers (`CrafterModule.CRAFTER1..3`), one block entity with 2, 4 or 8 recipe
/// slots; the tier's own block id, type id and count live in [`runtime::CrafterTier`].
const CRAFTER_TIERS: [CrafterTier; 3] = CrafterTier::ALL;
/// The one recipe type the crafter matches (`RecipeType.CRAFTING`).
const RECIPE_TYPE: &str = "minecraft:crafting";
/// The crafter's saved keys beside the engine's own (`CrafterContainer`'s item slots are the
/// engine's `Items`, and the energy amount the engine's `energy` int).
const KEY_ENERGY: &str = "energy";
const KEY_RECIPES: &str = "recipes";
const KEY_SPEED: &str = "speed";
const KEY_MODE: &str = "mode";
const KEY_KEEP: &str = "keep";

/// The crafters' items, resolved once in `register` for the same reason as the tank's, one per
/// tier in [`CRAFTER_TIERS`]' order.
static CRAFTER_ITEMS: OnceLock<[ItemKey; 3]> = OnceLock::new();

// ---------------------------------------------------------------------------
// The spawner (slice 4)
// ---------------------------------------------------------------------------

/// The spawner block and its item (`SpawnerModule.SPAWNER`).
const SPAWNER: &str = "rftoolsutility:spawner";
/// The block entity type the port declares for it (`EntityBlock.newBlockEntity`).
const SPAWNER_TYPE: &str = "spawner";
/// The type id a `minecraft:block_entity_data` payload on a spawner's item carries
/// (`TypedEntityData.loadInto`).
const SPAWNER_TYPE_ID: &str = "rftoolsutility:spawner";
/// The recipe type the jar's 70 mob recipes name (`SpawnerModule.SPAWNER_RECIPE_TYPE_ID`).
const SPAWNER_RECIPE_TYPE: &str = "rftoolsutility:spawner";
/// The serializer name this port registers for it; `register_crafting_recipe_serializer` files
/// it under the mod's own namespace (`rftoolsutility:spawner`, the type the files name) and
/// under the `minecraft:crafting` recipe type, which is the only kind the API has.
const SPAWNER_KIND: &str = "spawner";
/// The spawner's saved keys beside the engine's own: the mob it spawns (`SpawnerData.mob`) and
/// the recipe numbers read for it (its `spawnRf` and its three matter amounts), so a tick needs
/// no recipe-table walk. `energy` is the engine's int, as the crafter's is.
const KEY_MOB: &str = "mob";
const KEY_COST: &str = "cost";
const KEY_NEEDS: &str = "needs";
/// The three matter stores (`SpawnerData.matter0..2`), one per ingredient the recipe asks for.
/// Upstream keeps them as three floats in the machine's own data and a matter beamer fills them;
/// this port keeps the same three floats in its saved compound (the shape [`KEY_NEEDS`] already
/// uses) and `/rftoolsutility matter` stands in for a beamer's send.
const KEY_MATTER: &str = "matter";
const KEY_SPAWNED: &str = "spawned";
/// The block's own placement state, which picks the side a spawn appears on
/// (`OrientationTools.getOrientation`).
const KEY_FACING: &str = "facing";

/// A spawner's item, resolved once in `register` for the same reason as the tank's.
static SPAWNER_ITEM: OnceLock<ItemKey> = OnceLock::new();

// ---------------------------------------------------------------------------
// The matter beamer (slice 8)
// ---------------------------------------------------------------------------

/// The beamer block and its item (`SpawnerModule.MATTER_BEAMER`).
const BEAMER: &str = "rftoolsutility:matter_beamer";
/// The block entity type the port declares for it (`EntityBlock.newBlockEntity`).
const BEAMER_TYPE: &str = "matter_beamer";
/// The type id a `minecraft:block_entity_data` payload on a beamer's item carries.
const BEAMER_TYPE_ID: &str = "rftoolsutility:matter_beamer";
/// The beamer's one material slot (`SLOT_MATERIAL`).
const BEAMER_SLOT: usize = 0;
/// The linked spawner's block position (`MatterBeamerTileEntity`'s `destination`).
const KEY_DEST: &str = "dest";
/// The sends the machine has made. Upstream has no such counter; the spawner's `spawned` is the
/// same harness readout, and it is what lets the end-to-end leg say `blocks` without guessing.
const KEY_SENT: &str = "sent";
/// The block's own glow state (`BlockStateProperties.LIT`, which the jar's blockstate keys its
/// two models on).
const KEY_LIT: &str = "lit";
/// The jar's own `living/*` tags: what a recipe's empty `object` yields
/// (`SpawnerRecipes.MobSpawnAmount.match`).
const HIGH_YIELD_TAG: &str = "rftoolsutility:living/highyield";
const AVERAGE_YIELD_TAG: &str = "rftoolsutility:living/averageyield";
const LOW_YIELD_TAG: &str = "rftoolsutility:living/lowyield";

/// A beamer's item, resolved once in `register` for the same reason as the tank's.
static BEAMER_ITEM: OnceLock<ItemKey> = OnceLock::new();

// ---------------------------------------------------------------------------
// The teleporter family (slice 9): matter transmitter / receiver / booster
// ---------------------------------------------------------------------------

/// `TeleporterModule.MATTER_TRANSMITTER`: the player teleporter's block and item.
const TRANSMITTER: &str = "rftoolsutility:matter_transmitter";
const TRANSMITTER_TYPE: &str = "matter_transmitter";
const TRANSMITTER_TYPE_ID: &str = "rftoolsutility:matter_transmitter";
/// `TeleporterModule.MATTER_RECEIVER`: the destination marker's block and item.
const RECEIVER: &str = "rftoolsutility:matter_receiver";
const RECEIVER_TYPE: &str = "matter_receiver";
const RECEIVER_TYPE_ID: &str = "rftoolsutility:matter_receiver";
/// `TeleporterModule.MATTER_BOOSTER`: the adjacent safety marker (a plain block).
const BOOSTER: &str = "rftoolsutility:matter_booster";
/// The dialed destination's dimension id and block coordinate (`MatterTransmitterData.destinationId`
/// is replaced by the direct `TeleportDestination`, upstream's own fallback when the coordinate
/// has no registry id — this port has no dialing-device GUI or global destination registry).
const KEY_DIAL_DIM: &str = "dial_dim";
const KEY_DIAL_POS: &str = "dial_pos";
/// The transmitter's once flag (`MatterTransmitterData.once`): a dial for a single teleport,
/// cleared when the teleport completes.
const KEY_ONCE: &str = "once";
/// The transmitter's in-progress teleport (`MatterTransmitterTileEntity`): the player's UUID, the
/// ticks left, the cooldown, the good/bad/total tick counts and the per-tick RF the start cost was
/// amortized into.
const KEY_TP_PLAYER: &str = "tpPlayer";
const KEY_TP_TIMER: &str = "tpTimer";
const KEY_COOLDOWN: &str = "cooldownTimer";
const KEY_TOTAL: &str = "totalTicks";
const KEY_GOOD: &str = "goodTicks";
const KEY_BAD: &str = "badTicks";
const KEY_RFPT: &str = "rfPerTick";

/// The transmitter's and receiver's items, resolved in `register` for `block_drops` (which has no
/// game host) as the other machines' items are.
static TRANSMITTER_ITEM: OnceLock<ItemKey> = OnceLock::new();
static RECEIVER_ITEM: OnceLock<ItemKey> = OnceLock::new();

// ---------------------------------------------------------------------------
// The dialing family (slice 68): the dialing device, the destination table and the
// simple dialer
// ---------------------------------------------------------------------------

/// `TeleporterModule.DIALING_DEVICE`: the block that dials a nearby transmitter to a
/// registered receiver. Upstream its whole behaviour is its GUI; here the same actions are
/// `/rftoolsutility dialer`, `dialer-dial` and `destinations`.
const DIALER: &str = "rftoolsutility:dialing_device";
const DIALER_TYPE: &str = "dialing_device";
const DIALER_TYPE_ID: &str = "rftoolsutility:dialing_device";
/// `TeleporterModule.SIMPLE_DIALER`: the redstone-triggered dialer.
const SIMPLE_DIALER: &str = "rftoolsutility:simple_dialer";
const SIMPLE_DIALER_TYPE: &str = "simple_dialer";
const SIMPLE_DIALER_TYPE_ID: &str = "rftoolsutility:simple_dialer";
/// The dialing device's saved compound: its energy is the shared `energy` key, and the last
/// dial answer is kept for the readout (upstream's `PARAM_STATUS` result is GUI-transient).
const KEY_DIALER_STATUS: &str = "dialStatus";
/// The simple dialer's saved compound (`SimpleDialerData`): the transmitter's dimension and
/// coordinate, the receiver id, once mode, the last input level and the input side.
const KEY_SD_TX_DIM: &str = "transDim";
const KEY_SD_TX_POS: &str = "transPos";
const KEY_SD_RECEIVER: &str = "receiver";
const KEY_SD_ONCE: &str = "once";
const KEY_SD_PREV_IN: &str = "prevIn";
const KEY_SD_FACING: &str = "sdFacing";
/// The simple dialer's harness observations: the last input level and the last dial answer.
const KEY_SD_POWER: &str = "sdPower";
const KEY_SD_STATUS: &str = "sdStatus";
/// The receiver's registered destination id (`MatterReceiverData.id`, -1 before the table
/// names it) and the position it last registered (`cachedX/Y/Z`).
const KEY_RECEIVER_ID: &str = "id";
const KEY_RECEIVER_CACHED: &str = "cachedPos";
/// `<save>/horizon-mod-data/rftoolsutility/teleport-destinations.tsv`: the world file that
/// persists upstream's `TPDestinations` world data (one table, replaced atomically).
const DESTINATIONS_FILE: &str = "teleport-destinations.tsv";
/// The dialing device's and simple dialer's items, resolved in `register` for `block_drops`.
static DIALER_ITEM: OnceLock<ItemKey> = OnceLock::new();
static SIMPLE_DIALER_ITEM: OnceLock<ItemKey> = OnceLock::new();

// ---------------------------------------------------------------------------
// The charged porter (slice 41)
// ---------------------------------------------------------------------------

/// `TeleporterModule.CHARGED_PORTER`: the energy item that carries a dialed receiver.
const PORTER: &str = "rftoolsutility:charged_porter";
/// `TeleporterModule.ADVANCED_CHARGED_PORTER` (slice 42): the same item at
/// [`ADVANCED_PORTER_CAPACITY`] with the eight-slot target list and the faster countdown.
const ADVANCED_PORTER: &str = "rftoolsutility:advanced_charged_porter";
/// `TeleporterModule.ITEM_CHARGEDPORTER_DATA`: the component the porter's state rides in
/// (upstream's persistent `ChargedPorterData` codec writes `{energy, current, targets,
/// tpTimer}`; this port writes `{energy, dim, pos, timer}` — the direct destination, as the
/// slice-9 dial stores it, because there is no destination-id registry).
const PORTER_COMPONENT: &str = "rftoolsutility:chargedporter_data";
const KEY_PORTER_DIM: &str = "dim";
const KEY_PORTER_POS: &str = "pos";
const KEY_PORTER_TIMER: &str = "timer";
/// The advanced porter's stored-target list in the same component: eight slot compounds
/// (`{dim,pos}` filled, `{}` a hole — upstream's `-1` padding).
const KEY_PORTER_TARGETS: &str = "targets";

/// The porter's item, resolved once in `register`.
static PORTER_ITEM: OnceLock<ItemKey> = OnceLock::new();
/// The advanced porter's item, resolved once in `register`.
static ADVANCED_PORTER_ITEM: OnceLock<ItemKey> = OnceLock::new();

/// `SpawnerModule.SYRINGE` (slice 43): the essence-capture item.
const SYRINGE: &str = "rftoolsutility:syringe";
/// `SpawnerModule.ITEM_SYRINGE_DATA`: the `{mob, level}` component the capture writes.
const SYRINGE_COMPONENT: &str = "rftoolsutility:syringe_data";
const KEY_SYRINGE_MOB: &str = "mob";
const KEY_SYRINGE_LEVEL: &str = "level";

/// `TeleporterModule.TELEPORT_PROBE` (slice 44): the receiver-list probe item.
const PROBE: &str = "rftoolsutility:teleport_probe";
/// The `{dim, pos, status}` component a probe click writes. Upstream's probe
/// carries no component (its list is a GUI over a server registry this port
/// does not have); this is the GUI-less snapshot of one probed transmitter.
const PROBE_COMPONENT: &str = "rftoolsutility:probe_data";
const KEY_PROBE_STATUS: &str = "status";

/// `ScreenModule.SCREEN` (slice 47): the display block. Upstream's
/// horizfacing 3x3 wall of screens (hitblocks, controller) is not ported;
/// this subset carries one block whose eleven module slots hold parsed
/// state (recorded in the slice-47 notes).
const SCREEN: &str = "rftoolsutility:screen";
/// The screen block entity type id (`rftoolsutility:screen`).
const SCREEN_TYPE_ID: &str = "rftoolsutility:screen";
/// The screen's item, resolved once in `register` for `block_drops`.
static SCREEN_ITEM: OnceLock<ItemKey> = OnceLock::new();
/// The saved key holding the screen's module list compound.
const KEY_SCREEN_MODULES: &str = "modules";
/// The saved key holding a screen's powered flag (written by its controller's pass).
const KEY_SCREEN_POWERED: &str = "screen_powered";

/// `ScreenModule.SCREEN_CONTROLLER` (slice 48): the screens' power source.
const SCREEN_CONTROLLER: &str = "rftoolsutility:screen_controller";
/// The screen controller's block entity type id.
const SCREEN_CONTROLLER_TYPE_ID: &str = "rftoolsutility:screen_controller";
/// The controller's item, resolved once in `register` for `block_drops`.
static SCREEN_CONTROLLER_ITEM: OnceLock<ItemKey> = OnceLock::new();
/// The saved key holding the controller's connected-screen position list.
const KEY_CONTROLLER_SCREENS: &str = "screens";

/// `ScreenModule.SCREEN_HITBLOCK` (slice 49): the invisible extension block
/// that forwards attacks to its screen at a stored offset.
const HITBLOCK: &str = "rftoolsutility:screen_hitblock";
/// The hitblock's block entity type id.
const HITBLOCK_TYPE_ID: &str = "rftoolsutility:screen_hitblock";
/// The hitblock's item, resolved once in `register` for `block_drops`.
static HITBLOCK_ITEM: OnceLock<ItemKey> = OnceLock::new();
/// The saved key holding a screen's last forwarded hit record.
const KEY_SCREEN_LASTHIT: &str = "lasthit";

/// `ScreenModule.TABLET_SCREEN` (slice 50): the tablet item that holds a
/// `screen_link` item upstream; here the reference rides the tablet itself
/// (recorded deviation — no nested tablet container in this subset).
const TABLET: &str = "rftoolsutility:tablet_screen";
/// `ScreenModule.SCREEN_LINK` (slice 50): the link item whose click on a
/// screen stores that screen's position on the stack.
const SCREEN_LINK: &str = "rftoolsutility:screen_link";
/// The `{dim, pos}` component a link/tablet stack carries.
const SCREENLINK_COMPONENT: &str = "rftoolsutility:screenlink_data";

/// A porter stack a use still owes its hand: a player-inventory write made inside the click's
/// own transaction is undone when that transaction ends (measured at this pin, slice 2), so the
/// spend/target write waits for the next server tick, like the bucket swap. An entry is dropped
/// when the hand no longer holds the item the use was made with.
struct PendingPorterStack {
    player: u128,
    hand: Hand,
    expected: String,
    stack: ItemStack,
}

static PENDING_PORTER_STACK: Mutex<std::collections::BTreeMap<(u128, u8), PendingPorterStack>> =
    Mutex::new(std::collections::BTreeMap::new());

/// Teleports a finished porter countdown still owes: upstream defers the move out of the
/// entity tick to the world tick (`ForgeEventHandlers.addPlayerToTeleportHere`); this port
/// applies them in `server_tick` for the same reason.
static PENDING_PORTER_TELEPORT: Mutex<Vec<(u128, String, [f64; 3])>> = Mutex::new(Vec::new());

// ---------------------------------------------------------------------------
// The destination analyzer (slice 10)
// ---------------------------------------------------------------------------

/// `TeleporterModule.DESTINATION_ANALYZER`: a **passive** block (`DestinationAnalyzerBlock` extends
/// `Block`, with only a `FACING` property — no block entity and no redstone output). Its whole
/// effect is the adjacency check in `DialingDeviceTileEntity.isDestinationAnalyzerAvailable`,
/// which lets a dialed transmitter check its receiver's status (`checkReceiverStatus`).
const ANALYZER: &str = "rftoolsutility:destination_analyzer";
/// The status a dialed transmitter keeps (`MatterTransmitterTileEntity.status`, the green/red/
/// yellow beam state the jar's lang line describes). The harness reads this through
/// `/rftoolsutility analyzer` as a signal strength; the block itself emits no redstone.
const KEY_STATUS: &str = "status";

// ---------------------------------------------------------------------------
// The sensor (slice 11) — `SensorTileEntity`
// ---------------------------------------------------------------------------

/// `LogicBlockModule.SENSOR`: a block entity whose 10-tick check emits 15 or 0 through the
/// redstone hook. The jar's 24 `logic_facing` slab rotations cannot be expressed by the content
/// schema, so the input side is a saved setting (the analyzer/booster facing deviation).
const SENSOR: &str = "rftoolsutility:sensor";
const SENSOR_TYPE: &str = "sensor";
const SENSOR_TYPE_ID: &str = "rftoolsutility:sensor";
const KEY_SENSOR_KIND: &str = "sensorKind";
const KEY_SENSOR_TARGET: &str = "sensorTarget";
const KEY_SENSOR_FACING: &str = "sensorFacing";
/// The state property that caches the signal for `BlockPart::block_signal` (vanilla asks it very
/// often, from inside the level's update, and the hook must not read the world).
const KEY_SIGNAL: &str = "signal";

/// A sensor's item, resolved once in `register` for `block_drops`.
static SENSOR_ITEM: OnceLock<ItemKey> = OnceLock::new();

// ---------------------------------------------------------------------------
// The sequencer (slice 12) — `SequencerTileEntity`
// ---------------------------------------------------------------------------

/// `LogicBlockModule.SEQUENCER`: the sibling of the sensor, a block entity with a 64-bit pattern,
/// seven modes and a real 15/0 redstone output. The input is a **rising edge**
/// (`pulse = (powerLevel > 0) && !prevIn`), which a vanilla lever on any side expresses through
/// `LevelRef::best_neighbor_signal`.
const SEQUENCER: &str = "rftoolsutility:sequencer";
const SEQUENCER_TYPE: &str = "sequencer";
const SEQUENCER_TYPE_ID: &str = "rftoolsutility:sequencer";
/// `SequencerData`'s five record fields, and the four live fields `SequencerTileEntity` saves
/// beside them (`rs`, `step`, `prevIn`, `timer`).
const KEY_SEQ_BITS: &str = "bits";
const KEY_SEQ_MODE: &str = "sequencerMode";
const KEY_SEQ_DELAY: &str = "delay";
const KEY_SEQ_COUNT: &str = "stepcount";
const KEY_SEQ_ENDSTATE: &str = "endstate";
const KEY_SEQ_STEP: &str = "step";
const KEY_SEQ_PREV: &str = "prevIn";
const KEY_SEQ_TIMER: &str = "timer";
const KEY_SEQ_RS: &str = "rs";
/// The cosmetic input-side setting (the jar's 24 `logic_facing` slab rotations cannot be a
/// content block's states); the engine reads the strongest adjacent signal, so the side is a
/// saved advisory, as the analyzer's and the booster's facing are.
const KEY_SEQ_FACING: &str = "seqFacing";
/// A sequencer's item, resolved once in `register` for `block_drops`.
static SEQUENCER_ITEM: OnceLock<ItemKey> = OnceLock::new();

// ---------------------------------------------------------------------------
// The timer (slice 13) — `TimerTileEntity`
// ---------------------------------------------------------------------------

/// `LogicBlockModule.TIMER`: the sensor's other sibling. Its `delay` and `pauses` are written by
/// the jar's GUI, so this port writes them with `/rftoolsutility timer-set`; the tick rule is the
/// artefact's own. The input side is a saved advisory for the same reason the sensor's is.
const TIMER: &str = "rftoolsutility:timer";
const TIMER_TYPE: &str = "timer";
const TIMER_TYPE_ID: &str = "rftoolsutility:timer";
/// `TimerData`'s two record fields and `TimerTileEntity`'s three live saved fields.
const KEY_TIMER_DELAY: &str = "delay";
const KEY_TIMER_PAUSES: &str = "pauses";
const KEY_TIMER_PREV: &str = "prevIn";
const KEY_TIMER_TIMER: &str = "timer";
const KEY_TIMER_RS: &str = "rs";
const KEY_TIMER_FACING: &str = "timerFacing";
/// Harness-only tick stamps: the game time of the last rising edge and of the last 15 output.
/// Upstream saves no such fields; they let the in-game leg measure the delay in the game's own
/// ticks instead of wall time (the beamer's `sent` counter is the same pattern).
const KEY_TIMER_PULSE_AT: &str = "timerPulseAt";
const KEY_TIMER_FIRED_AT: &str = "timerFiredAt";
/// A latch so the `fired` stamp is the **first** pulse after the last edge, not the latest of the
/// timer's repeating pulses (the leg needs the first one to measure the delay).
const KEY_TIMER_FIRED_LOCK: &str = "timerFiredLock";
/// The vanilla lamp's own `lit` state at the fire tick, read from the game right after the
/// neighbour update. A one-tick pulse is too brief for a polling `ctl block`; this is the lamp's
/// real state at the instant the timer emits 15, and the leg asserts it.
const KEY_TIMER_LAMP: &str = "timerLampLit";
/// A timer's item, resolved once in `register` for `block_drops`.
static TIMER_ITEM: OnceLock<ItemKey> = OnceLock::new();

// ---------------------------------------------------------------------------
// The counter (slice 14) — `CounterTileEntity`, `CounterData`
// ---------------------------------------------------------------------------

/// `LogicBlockModule.COUNTER`: the timer's sibling. Its `counter` (limit) and `current` are written
/// only by the jar's GUI (`GuiCounter`'s `integerfield`s), so this port writes the limit with
/// `/rftoolsutility counter-set`; the tick rule is the artefact's own. The input is a rising edge on
/// the input-side neighbour, read directionally as the sensor/sequencer/timer read theirs.
const COUNTER: &str = "rftoolsutility:counter";
const COUNTER_TYPE: &str = "counter";
const COUNTER_TYPE_ID: &str = "rftoolsutility:counter";
/// `CounterData`'s two fields and the two live fields `CounterTileEntity` saves (`rs`, `prevIn`).
const KEY_COUNTER_LIMIT: &str = "counter";
const KEY_COUNTER_CURRENT: &str = "current";
const KEY_COUNTER_PREV: &str = "prevIn";
const KEY_COUNTER_RS: &str = "rs";
const KEY_COUNTER_FACING: &str = "counterFacing";
/// Harness-only stamps: the game time of the last rising edge and of the fire that reached the
/// limit, plus a latch so `fire` is the *first* fire after a `counter-set`. The lamp stamp is the
/// adjacent vanilla lamp's own `lit` state at the fire instant — a game-time observation the leg
/// asserts instead of wall time or an absence of errors.
const KEY_COUNTER_PULSE_AT: &str = "counterPulseAt";
const KEY_COUNTER_FIRE_AT: &str = "counterFireAt";
const KEY_COUNTER_FIRED_LOCK: &str = "counterFiredLock";
const KEY_COUNTER_LAMP: &str = "counterLampLit";
/// The number of rising edges since the last `counter-set`, so the leg can assert "only on the
/// limit-th pulse" from the reply itself.
const KEY_COUNTER_PULSES: &str = "counterPulses";
/// A counter's item, resolved once in `register` for `block_drops`.
static COUNTER_ITEM: OnceLock<ItemKey> = OnceLock::new();

// ---------------------------------------------------------------------------
// The analog (slice 15) — `AnalogTileEntity`, `AnalogData`
// ---------------------------------------------------------------------------

/// `LogicBlockModule.ANALOG`: the last redstone-output logic sibling. Its six arithmetic settings
/// are `@GuiValue`s upstream only writes from `GuiAnalog`, so this port writes them with
/// `/rftoolsutility analog-set` (the same stand-in the other logic blocks use for their GUIs).
const ANALOG: &str = "rftoolsutility:analog";
const ANALOG_TYPE: &str = "analog";
const ANALOG_TYPE_ID: &str = "rftoolsutility:analog";
/// The six `AnalogData` fields (`mul_eq`, `mul_less`, `mul_greater` are f32; the three `add_*` are
/// ints), stored under their artefact codec names so the saved compound reads like the record.
const KEY_ANALOG_MUL_EQ: &str = "mul_eq";
const KEY_ANALOG_MUL_LESS: &str = "mul_less";
const KEY_ANALOG_MUL_GREATER: &str = "mul_greater";
const KEY_ANALOG_ADD_EQ: &str = "add_eq";
const KEY_ANALOG_ADD_LESS: &str = "add_less";
const KEY_ANALOG_ADD_GREATER: &str = "add_greater";
/// The saved input side (the jar's 24 `logic_facing` slab rotations cannot be content states).
const KEY_ANALOG_FACING: &str = "analogFacing";
/// Harness-only observations saved in the compound: the game time of the last output change, and
/// the three input strengths that produced it. They let the leg assert the artefact's arithmetic
/// from the reply's own numbers, not from a wall-clock wait or an absence of errors.
const KEY_ANALOG_CHANGED_AT: &str = "analogChangedAt";
const KEY_ANALOG_INPUT: &str = "analogInput";
const KEY_ANALOG_A: &str = "analogA";
const KEY_ANALOG_B: &str = "analogB";
/// An analog's item, resolved once in `register` for `block_drops`.
static ANALOG_ITEM: OnceLock<ItemKey> = OnceLock::new();

// ---------------------------------------------------------------------------
// The logic gate (slice 16) — `ThreeLogicTileEntity`, `ThreeLogicData`
// ---------------------------------------------------------------------------

/// `LogicBlockModule.LOGIC`: the three-input truth-table sibling on the same logic row. Its eight
/// cells are `@GuiValue`s upstream only writes from `GuiThreeLogic`, so this port writes them with
/// `/rftoolsutility logic-set` (the same stand-in the other logic blocks use for their GUIs).
const LOGIC: &str = "rftoolsutility:logic";
const LOGIC_TYPE: &str = "logic";
const LOGIC_TYPE_ID: &str = "rftoolsutility:logic";
/// The eight truth-table cells (`ThreeLogicData`'s `l0`…`l7`, each `-1` keep / `0` off / `1` on),
/// stored under their artefact codec names so the saved compound reads like the record.
const KEY_LOGIC_L0: &str = "l0";
const KEY_LOGIC_L1: &str = "l1";
const KEY_LOGIC_L2: &str = "l2";
const KEY_LOGIC_L3: &str = "l3";
const KEY_LOGIC_L4: &str = "l4";
const KEY_LOGIC_L5: &str = "l5";
const KEY_LOGIC_L6: &str = "l6";
const KEY_LOGIC_L7: &str = "l7";
/// The saved input side (the jar's 24 `logic_facing` slab rotations cannot be content states).
const KEY_LOGIC_FACING: &str = "logicFacing";
/// Harness-only observations: the game time of the last output change and the three input bits
/// that produced it. They let the leg assert the truth-table output from the reply's own numbers.
const KEY_LOGIC_CHANGED_AT: &str = "logicChangedAt";
const KEY_LOGIC_LEFT: &str = "logicLeft";
const KEY_LOGIC_INPUT: &str = "logicInput";
const KEY_LOGIC_RIGHT: &str = "logicRight";
/// A logic gate's item, resolved once in `register` for `block_drops`.
static LOGIC_ITEM: OnceLock<ItemKey> = OnceLock::new();

// ---------------------------------------------------------------------------
// The inventory checker (slice 17) — `InvCheckerTileEntity`, `IncCheckerData`
// ---------------------------------------------------------------------------

/// `LogicBlockModule.INVCHECKER`: the inventory-check sibling on the same logic row. Its four
/// matcher fields are `@GuiValue`s upstream only writes from `GuiInvChecker`, so this port writes
/// them with `/rftoolsutility invchecker-set` (the same stand-in every logic sibling uses).
const INVCHECKER: &str = "rftoolsutility:invchecker";
const INVCHECKER_TYPE: &str = "invchecker";
const INVCHECKER_TYPE_ID: &str = "rftoolsutility:invchecker";
/// `IncCheckerData`'s artefact codec names, kept in the saved compound.
const KEY_INV_AMOUNT: &str = "amount";
const KEY_INV_SLOT: &str = "slot";
const KEY_INV_DAMAGE: &str = "useDamage";
const KEY_INV_TAG: &str = "tag";
/// The ghost matcher slot's stand-in: an item id and its damage component. The GUI's ghost slot
/// is a `@GuiValue`-driven container slot the pin cannot express as a content state.
const KEY_INV_MATCH: &str = "matchItem";
const KEY_INV_MATCH_DAMAGE: &str = "matchDamage";
/// The saved input side and `tickServer`'s `checkCounter`.
const KEY_INV_FACING: &str = "invFacing";
const KEY_INV_COUNTER: &str = "checkCounter";
/// Harness-only observations: the neighbour slot the check saw, whether its item passed the tag
/// gate, whether `checkOutput` was satisfied, the neighbour's slot count and the game time of the
/// last strength change. They let the leg assert the artefact's count/threshold from the reply.
const KEY_INV_SEEN_ID: &str = "invSeen";
const KEY_INV_SEEN_COUNT: &str = "invSeenCount";
const KEY_INV_SLOTS: &str = "invSlots";
const KEY_INV_TAG_OK: &str = "invTagOk";
const KEY_INV_MATCHED: &str = "invMatched";
const KEY_INV_CHANGED_AT: &str = "invChangedAt";
/// An inventory checker's item, resolved once in `register` for `block_drops`.
static INVCHECKER_ITEM: OnceLock<ItemKey> = OnceLock::new();

/// `LogicBlockModule.REDSTONE_TRANSMITTER` / `REDSTONE_RECEIVER`: the wireless-channel pair,
/// the last logic-row family. The channel table is world-persistent through the SDK's
/// per-save file service (the artefact's `RedstoneChannels` world data); the GUI-only channel
/// and analog settings are written by `/rftoolsutility redstone-set`.
const RED_TRANSMITTER: &str = "rftoolsutility:redstone_transmitter";
const RED_RECEIVER: &str = "rftoolsutility:redstone_receiver";
const RED_TX_TYPE: &str = "redstone_transmitter";
const RED_RX_TYPE: &str = "redstone_receiver";
const RED_TX_TYPE_ID: &str = "rftoolsutility:redstone_transmitter";
const RED_RX_TYPE_ID: &str = "rftoolsutility:redstone_receiver";
/// `RedstoneChannelData.channel` / `RedstoneReceiverData.analog` / the transmitter's `prevIn`.
const KEY_RED_CHANNEL: &str = "channel";
const KEY_RED_ANALOG: &str = "analog";
const KEY_RED_PREV_IN: &str = "prevIn";
/// Harness observations: the input strength the transmitter read, the channel's table value, the
/// game time of the last output change, and the receiver's chosen input side.
const KEY_RED_POWER: &str = "redPower";
const KEY_RED_VALUE: &str = "redValue";
const KEY_RED_CHANGED_AT: &str = "redChangedAt";
const KEY_RED_FACING: &str = "redFacing";
/// `<save>/horizon-mod-data/rftoolsutility/redstone-channels.tsv`: the world file the port
/// persists instead of upstream's `RfToolsRedstoneChannels` world data. One file, one table;
/// `ConfigFiles::write` replaces it atomically and the save's backup carries it.
const RED_CHANNELS_FILE: &str = "redstone-channels.tsv";
/// The transmitter's and receiver's items, resolved once in `register` for `block_drops`.
static RED_TX_ITEM: OnceLock<ItemKey> = OnceLock::new();
static RED_RX_ITEM: OnceLock<ItemKey> = OnceLock::new();
/// Slice 63: the channel family's item half - `LogicBlockModule.REDSTONE_INFORMATION` and the
/// two item components `RedstoneChannelBlock.useItemOn` writes: the block's own channel
/// (`RedstoneChannelData`, `ITEM_REDSTONECHANNEL_DATA`) and the information item's channel set
/// (`RedstoneInformationData`, `ITEM_REDSTONE_INFORMATION_DATA`).
const RED_INFO: &str = "rftoolsutility:redstone_information";
const RED_CHANNEL_COMPONENT: &str = "rftoolsutility:redstonechannel_data";
const RED_INFO_COMPONENT: &str = "rftoolsutility:redstone_information_data";
/// `RedstoneInformationData.CODEC`'s field: `Codec.INT.listOf().fieldOf("channels")`.
const KEY_RED_CHANNELS: &str = "channels";
static RED_INFO_ITEM: OnceLock<ItemKey> = OnceLock::new();
/// Slice 64: the button module item and its own data component
/// (`ScreenModule.MODULE_BUTTON_DATA`, `ButtonScreenModule { line, channel, toggle, ... }`).
/// The plain block click writes it instead of `redstonechannel_data` because the module -
/// its tooltip, its press - reads only this one (an upstream inconsistency the port fixes;
/// see `notes.md`).
const BUTTON_MODULE: &str = "rftoolsutility:button_module";
const BUTTON_COMPONENT: &str = "rftoolsutility:module_button_data";

/// Slice 19: the wire, the last logic-row sibling. `WireTileEntity.createBlock()` is a
/// `LogicSlabBlock` on McJtyLib's `STANDARD_IRON`; its 24 `logic_facing` rotations are replaced by
/// a four-way input side and the exact cached strength, both carried in the block state because
/// `BlockPart::block_signal` can read state but not the block entity's saved compound.
const WIRE: &str = "rftoolsutility:wire";
const WIRE_TYPE: &str = "wire";
const WIRE_TYPE_ID: &str = "rftoolsutility:wire";
/// The saved input side (`LogicSupport.getFacing(state).getInputSide()`), the cached input power,
/// the game time of the last strength change and the re-entrancy guard's decision.
const KEY_WIRE_FACING: &str = "wireFacing";
const KEY_WIRE_POWER: &str = "wirePower";
const KEY_WIRE_CHANGED_AT: &str = "wireChangedAt";
const KEY_WIRE_PROPAGATE: &str = "wirePropagate";
/// The block-state keys the `BlockPart` reads: the exact 0..15 strength and the input side.
const WIRE_STATE_FACING: &str = "wire_facing";
static WIRE_ITEM: OnceLock<ItemKey> = OnceLock::new();

/// Slice 20: the environmental controller and its first module.
/// `EnvironmentalModule.ENVIRONENTAL_CONTROLLER` — a block entity with a 500,000 FE buffer, a
/// 20,000-a-call fill, a seven-slot module inventory and a server tick that applies its modules'
/// effects over a radius/miny/maxy area. `EnvironmentalRenderer` is a client half dropped as a
/// standing deviation (the machines tier has no renderer).
const ENV_CONTROLLER: &str = "rftoolsutility:environmental_controller";
const ENV_CONTROLLER_TYPE: &str = "environmental_controller";
const ENV_REGEN_MODULE: &str = "rftoolsutility:regeneration_module";
/// Slice 21: `EnvironmentalControllerItem.createRegenerationPlusModule()` — the same
/// `minecraft:regeneration` potion as the first module, amplifier 2, its own 0.0045 FE/tick cost.
const ENV_PLUS_MODULE: &str = "rftoolsutility:regenerationplus_module";
/// Slice 22: `EnvironmentalControllerItem.createHasteModule()` — the distinct
/// `minecraft:haste` potion at amplifier 0 and 0.001 FE/tick/volume.
const ENV_HASTE_MODULE: &str = "rftoolsutility:haste_module";
/// Slice 33: `EnvironmentalControllerItem.createHastePlusModule()` — the same
/// `minecraft:haste` potion as plain haste at amplifier 2 and 0.003 FE/tick/volume. The
/// artefact passes no availability flag. No new effect key: it shares plain haste's
/// `minecraft:haste` slot, and `environmental_effects` collapses the pair strongest-wins.
const ENV_HASTEPLUS_MODULE: &str = "rftoolsutility:hasteplus_module";
/// Slice 23: `EnvironmentalControllerItem.createSpeedModule()` — the distinct
/// `minecraft:speed` potion at amplifier 0 and 0.001 FE/tick/volume.
const ENV_SPEED_MODULE: &str = "rftoolsutility:speed_module";
/// Slice 35: `EnvironmentalControllerItem.createSpeedPlusModule()` — the same
/// `minecraft:speed` potion as plain speed at amplifier 2 and 0.003 FE/tick/volume. The
/// artefact passes no availability flag. No new effect key: it shares plain speed's
/// `minecraft:speed` slot (non-instant at this pin, `fx(0, "speed", 3402751, B)`), and
/// `environmental_effects` collapses the pair strongest-wins.
const ENV_SPEEDPLUS_MODULE: &str = "rftoolsutility:speedplus_module";
/// Slice 24: `EnvironmentalControllerItem.createNightvisionModule()` — the distinct
/// `minecraft:night_vision` potion at amplifier 0 and 0.001 FE/tick/volume.
const ENV_NIGHTVISION_MODULE: &str = "rftoolsutility:nightvision_module";
/// Slice 25: `EnvironmentalControllerItem.createLuckModule()` — the distinct
/// `minecraft:luck` potion at amplifier 0 and 0.002 FE/tick/volume.
const ENV_LUCK_MODULE: &str = "rftoolsutility:luck_module";
/// Slice 26: `EnvironmentalControllerItem.createWaterbreathingModule()` — the distinct
/// `minecraft:water_breathing` potion at amplifier 0 and 0.001 FE/tick/volume.
const ENV_WATERBREATHING_MODULE: &str = "rftoolsutility:waterbreathing_module";
/// Slice 27: `EnvironmentalControllerItem.createPoisonModule()` — the distinct
/// `minecraft:poison` potion at amplifier 1 and 0.02 FE/tick/volume. The artefact's
/// `poisonAvailable` config flag (default false) gates players; the pin has no mod-config
/// surface, so the port bakes the module's functional state (poison applies to players).
const ENV_POISON_MODULE: &str = "rftoolsutility:poison_module";
/// Slice 28: `EnvironmentalControllerItem.createGlowingModule()` — the distinct
/// `minecraft:glowing` potion at amplifier 0 and 0.001 FE/tick/volume. The artefact passes no
/// availability flag; the buff half (`BUFF_GLOWING`) stays `blocked(no-player-buff-oracle)`.
const ENV_GLOWING_MODULE: &str = "rftoolsutility:glowing_module";
/// Slice 29: `EnvironmentalControllerItem.createBlindnessModule()` — the distinct
/// `minecraft:blindness` potion at amplifier 0 and 0.01 FE/tick/volume. The artefact passes an
/// availability flag; the pin has no mod-config surface, so the functional state is baked
/// (blindness applies to players), as for poison.
const ENV_BLINDNESS_MODULE: &str = "rftoolsutility:blindness_module";
/// Slice 30: `EnvironmentalControllerItem.createSaturationModule()` — the distinct
/// `minecraft:saturation` potion at amplifier 0 and 0.001 FE/tick/volume. The artefact passes
/// no availability flag. At this pin saturation is registered `instant = true`, but the mod-API
/// add path stores the instance at the module's duration, so it persists in `effects=`.
const ENV_SATURATION_MODULE: &str = "rftoolsutility:saturation_module";
/// Slice 34: `EnvironmentalControllerItem.createSaturationPlusModule()` — the same
/// `minecraft:saturation` potion as plain saturation at amplifier 2 and 0.003 FE/tick/volume.
/// The artefact passes no availability flag. No new effect key: it shares plain saturation's
/// `minecraft:saturation` slot, and `environmental_effects` collapses the pair strongest-wins.
const ENV_SATURATIONPLUS_MODULE: &str = "rftoolsutility:saturationplus_module";
/// Slice 31: `EnvironmentalControllerItem.createSlownessModule()` — the distinct
/// `minecraft:slowness` potion at amplifier 3 and 0.012 FE/tick/volume. The artefact passes an
/// availability flag (`slownessAvailable`, default false); the pin has no mod-config surface,
/// so the functional state is baked (slowness applies to players), as for poison/blindness.
/// At this pin slowness is registered `fx(1, "slowness", 9154528, H)` — non-instant, so it
/// persists in `effects=` at the module's duration.
const ENV_SLOWNESS_MODULE: &str = "rftoolsutility:slowness_module";
/// Slice 32: `EnvironmentalControllerItem.createWeaknessModule()` — the distinct
/// `minecraft:weakness` potion at amplifier 1 and 0.01 FE/tick/volume. The artefact passes an
/// availability flag (`weaknessAvailable`, default false); the pin has no mod-config surface,
/// so the functional state is baked (weakness applies to players), as for poison/blindness/
/// slowness. At this pin weakness is registered `fx(17, "weakness", 4738376, H)` — non-instant,
/// so it persists in `effects=` at the module's duration.
const ENV_WEAKNESS_MODULE: &str = "rftoolsutility:weakness_module";
/// Slice 36: `EnvironmentalControllerItem.createFeatherfallingModule()` — a `BuffEModule`
/// (not a potion effect) at 0.001 FE/tick/volume, no availability flag. Its sprout is the
/// `living_fall` hook halving a buffed player's fall multiplier; the buff itself is the
/// per-entity countdown in [`FEATHERFALLING_BUFFS`].
const ENV_FEATHERFALLING_MODULE: &str = "rftoolsutility:featherfalling_module";
/// Slice 37: `EnvironmentalControllerItem.createFeatherfallingPlusModule()` — a `BuffEModule`
/// (not a potion effect) at 0.003 FE/tick/volume, no availability flag. Its sprout is the
/// `living_fall` hook cancelling a buffed player's fall; the buff itself is the per-entity
/// countdown in [`FEATHERFALLINGPLUS_BUFFS`].
const ENV_FEATHERFALLINGPLUS_MODULE: &str = "rftoolsutility:featherfallingplus_module";
/// Slice 38: `EnvironmentalControllerItem.createFlightModule()` — a `BuffEModule`
/// (not a potion effect) at 0.004 FE/tick/volume, no availability flag. Its sprout is
/// the `set_abilities` write: `abilities.mayfly = true` while `BUFF_FLIGHT` is carried
/// (`BuffProperties.performBuffs`), restored on expiry; the countdown is
/// [`FLIGHT_BUFFS`].
const ENV_FLIGHT_MODULE: &str = "rftoolsutility:flight_module";
/// Slice 39: `EnvironmentalControllerItem.createNoteleportModule()` — a `BuffEModule`
/// (not a potion effect) at 0.002 FE/tick/volume, no availability flag. Its sprout is
/// `NoTeleportAreaManager.markArea`, called on every active tick by
/// `NoTeleportEModule.tick`, and the cache in [`NOTELEPORT_AREAS`] the two teleport
/// hooks consult.
const ENV_NOTELEPORT_MODULE: &str = "rftoolsutility:noteleport_module";
/// Slice 40: `EnvironmentalControllerItem.createPeacefulModule()` — the last
/// `BuffEModule` (not a potion effect) at the declared 0.001 FE/tick/volume
/// (upstream's `getRfPerTick` defect returns the regen rate; see the runtime).
/// Its sprout is `PeacefulAreaManager.markArea`, called on every active tick by
/// `PeacefulEModule.tick`, and the cache in [`PEACEFUL_AREAS`] the spawn-check
/// hook consults.
const ENV_PEACEFUL_MODULE: &str = "rftoolsutility:peaceful_module";
/// The saved `EnvironmentalData` fields and the tick state the jar keeps beside the energy and
/// items (`EnvironmentalControllerTileEntity.saveAdditional`): radius, bounds, mode, the player
/// blacklist/whitelist, its `active` flag, the power timeout and the module's own cadence.
const KEY_ENV_RADIUS: &str = "envRadius";
const KEY_ENV_MINY: &str = "envMinY";
const KEY_ENV_MAXY: &str = "envMaxY";
const KEY_ENV_MODE: &str = "envMode";
const KEY_ENV_PLAYERS: &str = "envPlayers";
const KEY_ENV_ENABLED: &str = "envEnabled";
const KEY_ENV_ACTIVE: &str = "envActive";
const KEY_ENV_TIMEOUT: &str = "envTimeout";
const KEY_ENV_TICKS: &str = "envTicks";
const KEY_ENV_MODULE_ACTIVE: &str = "envModuleActive";
/// `Registrar::effect_key("minecraft:regeneration")`, requested once at registration: the
/// resolved registry slot every `ActiveEffect` the module applies carries.
static ENV_EFFECT_KEY: OnceLock<EffectKey> = OnceLock::new();
/// Slice 22: the resolved registry slot for the haste module's distinct `minecraft:haste` potion.
static ENV_HASTE_EFFECT_KEY: OnceLock<EffectKey> = OnceLock::new();
/// Slice 23: the resolved registry slot for the speed module's distinct `minecraft:speed` potion.
static ENV_SPEED_EFFECT_KEY: OnceLock<EffectKey> = OnceLock::new();
/// Slice 24: the resolved registry slot for the night vision module's distinct
/// `minecraft:night_vision` potion.
static ENV_NIGHTVISION_EFFECT_KEY: OnceLock<EffectKey> = OnceLock::new();
/// Slice 25: the resolved registry slot for the luck module's distinct `minecraft:luck` potion.
static ENV_LUCK_EFFECT_KEY: OnceLock<EffectKey> = OnceLock::new();
/// Slice 26: the resolved registry slot for the water breathing module's distinct
/// `minecraft:water_breathing` potion.
static ENV_WATERBREATHING_EFFECT_KEY: OnceLock<EffectKey> = OnceLock::new();
/// Slice 27: the resolved registry slot for the poison module's distinct `minecraft:poison` potion.
static ENV_POISON_EFFECT_KEY: OnceLock<EffectKey> = OnceLock::new();
/// Slice 28: the resolved registry slot for the glowing module's distinct
/// `minecraft:glowing` potion (a non-instant vanilla effect, so it persists in `effects=`).
static ENV_GLOWING_EFFECT_KEY: OnceLock<EffectKey> = OnceLock::new();
/// Slice 29: the resolved registry slot for the blindness module's distinct `minecraft:blindness`
/// potion (a non-instant vanilla effect at this pin, `fx(14, "blindness", …)`).
static ENV_BLINDNESS_EFFECT_KEY: OnceLock<EffectKey> = OnceLock::new();
/// Slice 30: the resolved registry slot for the saturation module's distinct
/// `minecraft:saturation` potion (`fx(22, "saturation", …)`, `instant = true` at this pin).
static ENV_SATURATION_EFFECT_KEY: OnceLock<EffectKey> = OnceLock::new();
/// Slice 31: the resolved registry slot for the slowness module's distinct
/// `minecraft:slowness` potion (`fx(1, "slowness", …)`, non-instant at this pin).
static ENV_SLOWNESS_EFFECT_KEY: OnceLock<EffectKey> = OnceLock::new();
/// Slice 32: the resolved registry slot for the weakness module's distinct
/// `minecraft:weakness` potion (`fx(17, "weakness", …)`, non-instant at this pin).
static ENV_WEAKNESS_EFFECT_KEY: OnceLock<EffectKey> = OnceLock::new();

/// Slice 36: the featherfalling buffs, one countdown per player entity id (`EntityRef::id`,
/// the id `living_fall` carries). Upstream keeps this in the player's `BuffProperties`
/// attachment (`addBuffToPlayer(player, BUFF_FEATHERFALLING, MAXTICKS)`, refreshed by every
/// controller application); the port's countdown is decremented once per controller
/// block-entity tick (see `environmental_tick` for why not the server tick).
/// The `living_fall` hook takes no host, so this cache is how it learns who is buffed —
/// the same shape `allthearcanistgear` caches its worn loadouts in.
static FEATHERFALLING_BUFFS: Mutex<std::collections::BTreeMap<u32, i32>> =
    Mutex::new(std::collections::BTreeMap::new());

fn featherfalling_buffed(entity: u32) -> bool {
    FEATHERFALLING_BUFFS
        .lock()
        .expect("the featherfalling buff cache is never poisoned")
        .get(&entity)
        .is_some_and(|ticks| *ticks > 0)
}

fn grant_featherfalling(entity: u32) {
    FEATHERFALLING_BUFFS
        .lock()
        .expect("the featherfalling buff cache is never poisoned")
        .insert(entity, FEATHERFALLING_BUFF_TICKS);
}

fn tick_featherfalling_buffs() {
    let mut buffs = FEATHERFALLING_BUFFS
        .lock()
        .expect("the featherfalling buff cache is never poisoned");
    buffs.retain(|_, ticks| {
        *ticks -= 1;
        *ticks > 0
    });
}

/// Slice 37: the featherfallingplus buff countdowns — the same shape as
/// [`FEATHERFALLING_BUFFS`], decremented by the same controller block-entity tick.
static FEATHERFALLINGPLUS_BUFFS: Mutex<std::collections::BTreeMap<u32, i32>> =
    Mutex::new(std::collections::BTreeMap::new());

fn featherfallingplus_buffed(entity: u32) -> bool {
    FEATHERFALLINGPLUS_BUFFS
        .lock()
        .expect("the featherfallingplus buff cache is never poisoned")
        .get(&entity)
        .is_some_and(|ticks| *ticks > 0)
}

fn grant_featherfallingplus(entity: u32) {
    FEATHERFALLINGPLUS_BUFFS
        .lock()
        .expect("the featherfallingplus buff cache is never poisoned")
        .insert(entity, FEATHERFALLINGPLUS_BUFF_TICKS);
}

fn tick_featherfallingplus_buffs() {
    let mut buffs = FEATHERFALLINGPLUS_BUFFS
        .lock()
        .expect("the featherfallingplus buff cache is never poisoned");
    buffs.retain(|_, ticks| {
        *ticks -= 1;
        *ticks > 0
    });
}

/// Slice 38: the flight buff countdowns — the same shape as [`FEATHERFALLING_BUFFS`],
/// decremented by the same controller block-entity tick. Unlike the featherfalling
/// buffs, expiry has a visible effect on the player: upstream's `performBuffs`
/// restores the `mayfly` value saved at grant (or true for a creative player) and
/// stops flight when it drops, which [`tick_flight_buffs`] hands back for clearing.
static FLIGHT_BUFFS: Mutex<std::collections::BTreeMap<u32, i32>> =
    Mutex::new(std::collections::BTreeMap::new());
/// Slice 38: each flight-buffed player's `may_fly` as it was before the grant
/// (upstream's `oldAllowFlying`, saved when `allowFlying` first turns true), so the
/// expiry in `environmental_tick` can restore it instead of guessing.
static FLIGHT_OLD_ALLOW: Mutex<std::collections::BTreeMap<u32, bool>> =
    Mutex::new(std::collections::BTreeMap::new());

fn flight_buffed(entity: u32) -> bool {
    FLIGHT_BUFFS
        .lock()
        .expect("the flight buff cache is never poisoned")
        .get(&entity)
        .is_some_and(|ticks| *ticks > 0)
}

/// Writes one player's `may_fly` through the stamped server handle, preserving every
/// other ability field; dropping `may_fly` also stops flight, as upstream does.
/// Answers whether the write landed.
fn set_player_may_fly(host: &mut dyn ServerHost, player: PlayerRef, may_fly: bool) -> bool {
    let Some(mut abilities) = player.abilities(&*host) else {
        return false;
    };
    if abilities.may_fly == may_fly {
        return true;
    }
    abilities.may_fly = may_fly;
    if !may_fly {
        abilities.flying = false;
    }
    player.set_abilities(host, abilities)
}

/// Grants the flight buff to one player: on the first grant the player's current
/// `may_fly` is saved (upstream's `oldAllowFlying`), the countdown refreshes, and
/// `may_fly` is written true through `set_abilities`.
fn grant_flight(host: &mut dyn ServerHost, player: PlayerRef) {
    let entity = player.entity().id();
    if !flight_buffed(entity) {
        let old_allow = player.may_fly(&*host).unwrap_or(false);
        FLIGHT_OLD_ALLOW
            .lock()
            .expect("the flight old-allow cache is never poisoned")
            .insert(entity, old_allow);
    }
    FLIGHT_BUFFS
        .lock()
        .expect("the flight buff cache is never poisoned")
        .insert(entity, FLIGHT_BUFF_TICKS);
    if flight_granted_may_fly("minecraft:player", true) {
        let _ = set_player_may_fly(host, player, true);
    }
}

/// One controller tick of the flight countdowns; answers the `(entity, old_allow)`
/// pairs whose buff expired this tick, for `may_fly` to be restored by the caller
/// (which holds the host).
fn tick_flight_buffs() -> Vec<(u32, bool)> {
    let mut expired = Vec::new();
    {
        let mut buffs = FLIGHT_BUFFS
            .lock()
            .expect("the flight buff cache is never poisoned");
        let mut gone = Vec::new();
        for (entity, ticks) in buffs.iter_mut() {
            *ticks -= 1;
            if *ticks <= 0 {
                gone.push(*entity);
            }
        }
        for entity in gone {
            buffs.remove(&entity);
            expired.push(entity);
        }
    }
    let mut old = FLIGHT_OLD_ALLOW
        .lock()
        .expect("the flight old-allow cache is never poisoned");
    expired
        .into_iter()
        .map(|entity| (entity, old.remove(&entity).unwrap_or(false)))
        .collect()
}

/// Slice 39: the marked no-teleport areas (`NoTeleportAreaManager.areas`), one per
/// controller position. Upstream stamps each area with the wall-clock time it was last
/// touched and revalidates a stale (>10 s) entry against the live controller; the port's
/// countdown is that window in ticks (`NOTELEPORT_AREA_GRACE_TICKS`), decremented once
/// per controller block-entity tick and refreshed by `mark_noteleport_area` on every
/// active tick, as `NoTeleportEModule.tick` marks every tick upstream. The key is the
/// controller's block position alone (dimension-blind, like the buff caches above):
/// upstream keys by `GlobalPos`, but the teleport hooks are not told a dimension.
struct MarkedArea {
    area: NoTeleportArea,
    ticks: i32,
}

static NOTELEPORT_AREAS: Mutex<std::collections::BTreeMap<[i32; 3], MarkedArea>> =
    Mutex::new(std::collections::BTreeMap::new());

/// `NoTeleportAreaManager.markArea`: register (or refresh) one controller's area with a
/// full grace countdown.
fn mark_noteleport_area(
    pos: [i32; 3],
    radius: i32,
    miny: i32,
    maxy: i32,
    mode: &str,
    players: &str,
) {
    let area = NoTeleportArea {
        pos,
        radius,
        miny,
        maxy,
        mode: mode.to_owned(),
        players: players
            .split(',')
            .filter(|entry| !entry.is_empty())
            .map(str::to_owned)
            .collect(),
    };
    NOTELEPORT_AREAS
        .lock()
        .expect("the noteleport area cache is never poisoned")
        .insert(
            pos,
            MarkedArea {
                area,
                ticks: NOTELEPORT_AREA_GRACE_TICKS,
            },
        );
}

/// One controller tick of the area countdowns: an area nobody refreshed within the
/// grace window lapses, as upstream's stale-area removal does.
fn tick_noteleport_areas() {
    NOTELEPORT_AREAS
        .lock()
        .expect("the noteleport area cache is never poisoned")
        .retain(|_, marked| {
            marked.ticks -= 1;
            marked.ticks > 0
        });
}

/// `ForgeEventHandlers.checkTeleport` over the marked areas: the pure veto rule
/// (`noteleport_vetoed`) against a snapshot of the cache, for the entity the caller
/// classified. `None` name for a non-player (no host in the entity hook).
fn noteleport_area_veto(
    from: [f64; 3],
    target: [f64; 3],
    is_player: bool,
    is_mob: bool,
    is_enemy: bool,
    player_name: Option<&str>,
) -> bool {
    let areas: Vec<NoTeleportArea> = NOTELEPORT_AREAS
        .lock()
        .expect("the noteleport area cache is never poisoned")
        .values()
        .map(|marked| marked.area.clone())
        .collect();
    noteleport_vetoed(
        &areas,
        from,
        target,
        is_player,
        is_mob,
        is_enemy,
        player_name,
    )
}

/// Slice 40: the marked peaceful areas (`PeacefulAreaManager.areas`), one per
/// controller position — the slice-39 cache cloned for the spawn veto. Upstream
/// stamps each area with the wall-clock time it was last touched and revalidates
/// a stale (>10 s) entry against the live controller; the port's countdown is
/// that window in ticks (`PEACEFUL_AREA_GRACE_TICKS`), decremented once per
/// controller block-entity tick and refreshed by `mark_peaceful_area` on every
/// active tick, as `PeacefulEModule.tick` marks every tick upstream. Keyed by
/// block position alone (dimension-blind, the slice-39 simplification carried
/// over; upstream keys by `GlobalPos` and checks the dimension).
static PEACEFUL_AREAS: Mutex<std::collections::BTreeMap<[i32; 3], MarkedArea>> =
    Mutex::new(std::collections::BTreeMap::new());

/// `PeacefulAreaManager.markArea`: register (or refresh) one controller's area
/// with a full grace countdown. The peaceful rule names no mode or player list,
/// so neither is stored.
fn mark_peaceful_area(pos: [i32; 3], radius: i32, miny: i32, maxy: i32) {
    let area = NoTeleportArea {
        pos,
        radius,
        miny,
        maxy,
        mode: "all".to_owned(),
        players: Vec::new(),
    };
    PEACEFUL_AREAS
        .lock()
        .expect("the peaceful area cache is never poisoned")
        .insert(
            pos,
            MarkedArea {
                area,
                ticks: PEACEFUL_AREA_GRACE_TICKS,
            },
        );
}

/// One controller tick of the peaceful area countdowns (the slice-39 placement).
fn tick_peaceful_areas() {
    PEACEFUL_AREAS
        .lock()
        .expect("the peaceful area cache is never poisoned")
        .retain(|_, marked| {
            marked.ticks -= 1;
            marked.ticks > 0
        });
}

/// `ForgeEventHandlers.onEntitySpawnEvent` over the marked areas: the pure
/// refusal rule (`peaceful_spawn_refused`) against a snapshot of the cache.
fn peaceful_area_refuses(kind: &str, pos: [i32; 3]) -> bool {
    let areas: Vec<NoTeleportArea> = PEACEFUL_AREAS
        .lock()
        .expect("the peaceful area cache is never poisoned")
        .values()
        .map(|marked| marked.area.clone())
        .collect();
    peaceful_spawn_refused(&areas, kind, pos)
}

/// One recipe the crafter was taught (`CrafterData.recipes[i]`): the engine recipe it names
/// and, per grid cell, the item ids that cell accepts. Upstream keeps the ghost grid and asks
/// the engine's recipe manager every operation; the port resolves the ingredient sets once,
/// when the harness teaches the recipe, so a tick needs no recipe-table walk.
struct Taught {
    /// `minecraft:oak_planks`, the recipe the grid matches.
    id: String,
    /// Each of the nine cells: the item ids the cell accepts (empty for a cell the pattern
    /// leaves empty).
    cells: [Vec<String>; 9],
}

/// What a `/rftoolsutility setting` writes.
#[derive(Clone, Copy)]
enum Setting {
    Speed(Speed),
    Mode(CraftMode),
    Keep(bool),
}

/// The tank's item, resolved once in `register`: `block_drops` runs with a read-only level host,
/// which cannot name an item, and a drop is only given the tank's contents when it is the tank.
static TANK_ITEM: OnceLock<ItemKey> = OnceLock::new();

/// The hand swaps a bucket move still owes, one per hand. A player-inventory write made inside the
/// click's own transaction is undone when that transaction ends (measured at this pin), so the
/// swap waits for the next server tick; that is also when the client is sent the slot
/// (`ContainerSetSlot`, vanilla's `broadcastChanges`) — the retired bundle's one-tick resend. An
/// entry is dropped when the hand no longer holds the item the click was made with, so a newer
/// click or a pick-up is never clobbered.
static PENDING_SWAP: Mutex<std::collections::BTreeMap<(u128, u8), PendingSwap>> =
    Mutex::new(std::collections::BTreeMap::new());

/// The tank whose menu an empty-hand click opened for each player. At this pin
/// `remote_open_screen_body` gives a content block's mod menu a stand-in container
/// key `(i32::MIN, 0, 0)` because `BlockEntity::for_block` knows only vanilla
/// templates; `container_click` mirrors menu slot 0 onto the real tank's filter
/// slot at this position (`TankTE.SLOT_FILTER`).
static MENU_TANK: Mutex<std::collections::BTreeMap<u128, [i32; 3]>> =
    Mutex::new(std::collections::BTreeMap::new());

/// A container swap the hand still owes, and the item it expects to find there: a swap whose item
/// the player has already changed by hand is dropped rather than clobbering the newer item.
struct PendingSwap {
    player: u128,
    hand: Hand,
    expected: String,
    result: &'static str,
}

fn hand_key(hand: Hand) -> u8 {
    match hand {
        Hand::Main => 0,
        Hand::Off => 1,
    }
}

// ---------------------------------------------------------------------------
// The tank in the block entity's own compound
// ---------------------------------------------------------------------------

/// A compound's key for `name`. [`Compound`]'s key type is UTF-16 and the API does not export
/// it, so the key is taken from a string tag's own payload: the same conversion a mod's NBT
/// string uses, with no name needed.
fn key_tag(name: &str) -> Tag {
    Tag::String(name.into())
}

fn tag<'a>(nbt: &'a Compound, name: &str) -> Option<&'a Tag> {
    let Tag::String(utf16) = key_tag(name) else {
        return None;
    };
    nbt.get(&utf16)
}

fn put(nbt: &mut Compound, name: &str, value: Tag) {
    if let Tag::String(utf16) = key_tag(name) {
        nbt.insert(utf16, value);
    }
}

/// Drop a saved key (the unlink of a beamer's destination).
fn remove(nbt: &mut Compound, name: &str) {
    if let Tag::String(utf16) = key_tag(name) {
        nbt.remove(&utf16);
    }
}

/// The engine's saved tanks (`read_tanks`: a `fluids` list of `{Fluid, Amount}` compounds,
/// `minecraft:empty` for an empty tank), as the runtime's model of one tank.
fn tank_of(nbt: &Compound) -> Tank {
    let Some(Tag::List(list)) = tag(nbt, "fluids") else {
        return Tank::new();
    };
    let Some(Tag::Compound(entry)) = list.first() else {
        return Tank::new();
    };
    let fluid = match tag(entry, "Fluid") {
        Some(Tag::String(fluid)) if fluid.to_string_lossy() != "minecraft:empty" => {
            Some(fluid.to_string_lossy())
        }
        _ => return Tank::new(),
    };
    let amount = match tag(entry, "Amount") {
        Some(Tag::Int(amount)) => *amount,
        _ => 0,
    };
    Tank { fluid, amount }
}

/// Write the tank back in the engine's `fluids` shape, for `/rftoolsutility tank`.
fn write_tank(nbt: &mut Compound, tank: &Tank) {
    let mut entry = Compound::new();
    put(
        &mut entry,
        "Fluid",
        Tag::String(tank.fluid.as_deref().unwrap_or("minecraft:empty").into()),
    );
    put(&mut entry, "Amount", Tag::Int(tank.amount));
    put(nbt, "fluids", Tag::List(vec![Tag::Compound(entry)]));
}

/// The `minecraft:block_entity_data` payload a broken block's item carries: the block entity's
/// own saved data, tagged with its type id (`TypedEntityData.loadInto` loads a payload only when
/// its `id` names the block entity it is placed as). This is upstream's
/// `collectImplicitComponents` moving a machine's contents onto its item.
fn carried_data(saved: &Compound, type_id: &str) -> Compound {
    let mut payload = saved.clone();
    put(&mut payload, "id", Tag::String(type_id.into()));
    payload
}

/// The component patch that puts `saved` on a dropped machine's item, as `type_id`'s block
/// entity.
fn entity_patch(saved: &Compound, type_id: &str) -> Compound {
    let mut patch = Compound::new();
    put(
        &mut patch,
        BLOCK_ENTITY_DATA,
        Tag::Compound(carried_data(saved, type_id)),
    );
    patch
}

/// Slice 63: put the block's channel on its drop as `redstonechannel_data`
/// (`RedstoneChannelTileEntity.collectImplicitComponents`), so a broken channel block keeps its
/// channel on the item even where the block entity data would not apply.
fn carry_channel(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>, item: ItemKey) {
    let Some(entity) = event.block_entity else {
        return;
    };
    let Some(saved) = level.block_entity_data(entity) else {
        return;
    };
    let mut body = Compound::new();
    write_int(
        &mut body,
        KEY_RED_CHANNEL,
        read_int_or(&saved, KEY_RED_CHANNEL, CHANNEL_UNSET),
    );
    let mut patch = Compound::new();
    put(&mut patch, RED_CHANNEL_COMPONENT, Tag::Compound(body));
    for drop in event.drops.iter_mut() {
        if drop.stack.item() == item {
            let _ = drop.stack.apply_components(&patch);
        }
    }
}

/// Put the broken machine's own saved data on its drop (`collectImplicitComponents`): vanilla's
/// `minecraft:block_entity_data` is what `BlockItem.updateCustomBlockEntityTag` applies on
/// placement, so the head of the machine (a crafter's recipes, a spawner's mob) comes back.
fn carry_machine(
    level: &dyn LevelHost,
    event: &mut BlockDropsEvent<'_>,
    item: ItemKey,
    type_id: &str,
) {
    let Some(entity) = event.block_entity else {
        return;
    };
    let Some(saved) = level.block_entity_data(entity) else {
        return;
    };
    let patch = entity_patch(&saved, type_id);
    for drop in event.drops.iter_mut() {
        if drop.stack.item() == item {
            let _ = drop.stack.apply_components(&patch);
        }
    }
}

/// What `/rftoolsutility info` prints. The shape is the harness's contract
/// (`tools/parse_info.py`), so the end-to-end scenario can parse it.
fn readout(
    pos: [i32; 3],
    tank: &Tank,
    held: Option<(String, u32)>,
    time: i64,
    nonce: Option<&str>,
) -> String {
    let fluid = tank.fluid.as_deref().unwrap_or("empty");
    let held = match held {
        Some((item, count)) => format!("{item} x{count}"),
        None => "empty".to_owned(),
    };
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Tank at {pos:?}: {fluid} {}/{CAPACITY} mB (level {}), held {held}, t={time}{suffix}",
        tank.amount,
        tank.level()
    )
}

/// What a bucket move leaves behind, for the sound and game event: the fluid that moved and
/// whether it came out of the tank (`FluidUtil.triggerSoundAndGameEvent`).
fn moved_fluid(click: Click, tank: &Tank) -> (&'static str, bool) {
    match click {
        Click::Fill { fluid, .. } => (fluid, false),
        Click::Drain { .. } => (
            match tank.fluid.as_deref() {
                Some("minecraft:lava") => "minecraft:lava",
                _ => "minecraft:water",
            },
            true,
        ),
        Click::Refused | Click::NotYours => ("minecraft:water", false),
    }
}

// ---------------------------------------------------------------------------
// The crafter's saved state
// ---------------------------------------------------------------------------

/// Save an int, replacing any value of another kind under the same name.
fn write_int(nbt: &mut Compound, name: &str, value: i32) {
    put(nbt, name, Tag::Int(value));
}

/// The int under `name`, or 0 when absent or of another kind.
fn read_int(nbt: &Compound, name: &str) -> i32 {
    match tag(nbt, name) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

/// Save a string, replacing any value of another kind under the same name.
fn write_text(nbt: &mut Compound, name: &str, value: &str) {
    put(nbt, name, Tag::String(value.into()));
}

/// The text under `name`, or none when absent or of another kind.
fn read_text(nbt: &Compound, name: &str) -> Option<String> {
    match tag(nbt, name) {
        Some(Tag::String(value)) => Some(value.to_string_lossy()),
        _ => None,
    }
}

/// The three float amounts under `name` (`SpawnerData.matter0..2`). NBT carries a float as its
/// bits (`Tag::Float(u32)`), so the round trip is explicit.
fn read_matter(nbt: &Compound, name: &str) -> Option<[f32; 3]> {
    let Some(Tag::List(entries)) = tag(nbt, name) else {
        return None;
    };
    let mut matter = [0.0f32; 3];
    for (slot, entry) in matter.iter_mut().zip(entries) {
        let Tag::Float(bits) = entry else {
            return None;
        };
        *slot = f32::from_bits(*bits);
    }
    Some(matter)
}

/// Save three float amounts, replacing any value of another kind under the same name.
fn write_matter(nbt: &mut Compound, name: &str, matter: [f32; 3]) {
    put(
        nbt,
        name,
        Tag::List(
            matter
                .iter()
                .map(|amount| Tag::Float(amount.to_bits()))
                .collect(),
        ),
    );
}

/// The crafter's taught recipes (`CrafterData.recipes`), in the order they are crafted.
fn read_taught(nbt: &Compound) -> Vec<Taught> {
    let Some(Tag::List(entries)) = tag(nbt, KEY_RECIPES) else {
        return Vec::new();
    };
    let mut taught = Vec::with_capacity(entries.len());
    for entry in entries {
        let Tag::Compound(entry) = entry else {
            continue;
        };
        let Some(id) = read_text(entry, "id") else {
            continue;
        };
        let mut cells: [Vec<String>; 9] = std::array::from_fn(|_| Vec::new());
        if let Some(Tag::List(list)) = tag(entry, "cells") {
            for (cell, entry) in cells.iter_mut().zip(list) {
                if let Tag::List(ids) = entry {
                    cell.extend(ids.iter().filter_map(|id| match id {
                        Tag::String(id) => Some(id.to_string_lossy()),
                        _ => None,
                    }));
                }
            }
        }
        taught.push(Taught { id, cells });
    }
    taught
}

/// Write the crafter's taught recipes back.
fn write_taught(nbt: &mut Compound, taught: &[Taught]) {
    let entries: Vec<Tag> = taught
        .iter()
        .map(|recipe| {
            let cells: Vec<Tag> = recipe
                .cells
                .iter()
                .map(|accepted| {
                    Tag::List(
                        accepted
                            .iter()
                            .map(|id| Tag::String(id.as_str().into()))
                            .collect(),
                    )
                })
                .collect();
            Tag::compound([
                ("id", Tag::String(recipe.id.as_str().into())),
                ("cells", Tag::List(cells)),
            ])
        })
        .collect();
    put(nbt, KEY_RECIPES, Tag::List(entries));
}

// ---------------------------------------------------------------------------
// The crafter: its craft loop, its saved state and its readout
// ---------------------------------------------------------------------------

/// A slot's contents as the runtime's planning sees them.
fn planned(host: &dyn Host, stack: &ItemStack) -> runtime::Stack {
    runtime::Stack {
        item: stack.item().id(host),
        count: stack.count(),
    }
}

/// The buffer slots `range`, as the runtime's planning sees them.
fn planned_range(
    host: &dyn Host,
    items: &[Option<ItemStack>],
    range: std::ops::Range<usize>,
) -> Vec<Option<runtime::Stack>> {
    range
        .map(|slot| {
            items
                .get(slot)
                .and_then(Option::as_ref)
                .map(|s| planned(host, s))
        })
        .collect()
}

/// An item's stack limit (`Item.getMaxStackSize`), 64 for an id the game does not know.
fn max_stack(host: &dyn Host, item: &str) -> u32 {
    Identifier::parse(item)
        .ok()
        .and_then(|id| host.item_key(&id))
        .and_then(|key| host.max_stack_size(key))
        .unwrap_or(64)
}

/// The level a block-entity tick runs in: the level the server ticks now (`LevelRef::in_place`).
/// A tick is told a position, not its level, and a block entity is out of the world while it
/// ticks. Resolving the level by looking for a level that holds *a block like this* at that
/// position picks the first dimension in vanilla order, so with the same machine at the same
/// coordinates in two dimensions the tick acted in the other one: the spawner paid from this
/// block and spawned nothing (a level that is not in place refuses a spawn), and the crafter
/// asked the wrong level's recipe table. The level in place *is* the tick's own dimension,
/// whatever else is loaded and whatever stands at the same coordinates there.
fn ticking_level(host: &dyn ServerHost) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.in_place(host))
}

/// One crafting operation (`CrafterBaseTE.craftOneItem`): take one item per cell of the recipe's
/// grid out of the input buffer, let the engine assemble it, and put the result and the
/// recipe's remainders where the craft mode says. Answers whether the operation happened.
fn craft_one(
    host: &mut dyn ServerHost,
    level: LevelRef,
    items: &mut [Option<ItemStack>],
    taught: &Taught,
    mode: CraftMode,
    keep: bool,
) -> bool {
    let inputs = BUFFER_IN..BUFFER_IN + BUFFER_IN_SLOTS;
    let buffer = planned_range(&*host, items, inputs.clone());
    let Some(takes) = plan(&taught.cells, &buffer, keep) else {
        return false;
    };
    // The work grid holds the item each planned cell takes; the engine matches it against its
    // own recipe table, which is what makes the recipe's tags and remainders work.
    let mut grid: Vec<Option<ItemStack>> = vec![None; 9];
    for take in &takes {
        // `plan` numbers the slots of the buffer slice it was given, not the world.
        let slot = inputs.start + take.slot;
        let Some(stack) = items.get(slot).and_then(Option::as_ref) else {
            return false;
        };
        let mut one = stack.clone();
        if one.set_count(1).is_err() {
            return false;
        }
        grid[take.cell] = Some(one);
    }
    let Ok(kind) = Identifier::parse(RECIPE_TYPE) else {
        return false;
    };
    let input = RecipeInput::Crafting {
        width: 3,
        height: 3,
        slots: grid,
    };
    let Ok(Some(matched)) = level.recipe_for(&*host, &kind, &input) else {
        return false;
    };
    if matched.recipe.to_string() != taught.id {
        return false;
    }
    // What the operation produces, in order: the result, then the recipe's remainders.
    let produced: Vec<ItemStack> = std::iter::once(matched.output.clone())
        .chain(matched.remainders.iter().flatten().cloned())
        .filter(|stack| stack.count() > 0)
        .collect();
    if produced.is_empty() {
        return false;
    }
    let stacks: Vec<runtime::Stack> = produced.iter().map(|s| planned(&*host, s)).collect();
    let out = result_range(mode);
    let room = planned_range(&*host, items, out.clone());
    let limit = |item: &str| max_stack(&*host, item);
    let Some(targets) = placements(&stacks, &room, &limit) else {
        return false;
    };
    // `placements` numbers the slots of `room`; the write is to the buffer's own slots.
    let targets: Vec<usize> = targets.into_iter().map(|slot| out.start + slot).collect();
    // Everything is known to fit: consume, then write.
    let mut after = planned_range(&*host, items, inputs.clone());
    if !runtime::consume(&takes, &mut after, keep) {
        return false;
    }
    for (slot, planned) in inputs.zip(after) {
        match planned {
            None => items[slot] = None,
            Some(planned) => {
                let Some(stack) = items.get_mut(slot).and_then(Option::as_mut) else {
                    return false;
                };
                if stack.set_count(planned.count).is_err() {
                    return false;
                }
            }
        }
    }
    for (stack, slot) in produced.into_iter().zip(targets) {
        match items.get_mut(slot).and_then(Option::as_mut) {
            None => items[slot] = Some(stack),
            Some(held) => {
                if !held.is_stackable_with(&stack) {
                    return false;
                }
                if held.grow(stack.count()).is_err() {
                    return false;
                }
            }
        }
    }
    true
}

/// One server tick of the crafter (`CrafterBaseTE.tickServer`): while the energy pays for an
/// operation, run the taught recipes in order — a result `Int` mode puts in the input buffer is
/// what the next recipe of the same cycle can use (upstream's chained crafting).
fn crafter_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let mut changed = false;
    if event.entity.items.len() < CRAFTER_SLOTS {
        event.entity.items.resize(CRAFTER_SLOTS, None);
        changed = true;
    }
    let taught = read_taught(&event.entity.nbt);
    let energy = read_int(&event.entity.nbt, KEY_ENERGY).clamp(0, CRAFTER_CAPACITY);
    let speed = read_text(&event.entity.nbt, KEY_SPEED)
        .as_deref()
        .and_then(Speed::parse)
        .unwrap_or_default();
    let mode = read_text(&event.entity.nbt, KEY_MODE)
        .as_deref()
        .and_then(CraftMode::parse)
        .unwrap_or_default();
    let keep = read_text(&event.entity.nbt, KEY_KEEP).as_deref() == Some("Keep");
    let mut operations = steps(speed, energy);
    if operations == 0 || taught.is_empty() {
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
        return;
    }
    let Some(level) = ticking_level(&*host) else {
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
        return;
    };
    let mut done = 0;
    'cycles: for _ in 0..operations {
        let mut crafted = false;
        for recipe in &taught {
            if craft_one(host, level, &mut event.entity.items, recipe, mode, keep) {
                crafted = true;
            }
        }
        if !crafted {
            break 'cycles;
        }
        done += 1;
    }
    operations = done;
    if operations > 0 {
        write_int(
            &mut event.entity.nbt,
            KEY_ENERGY,
            energy.saturating_sub(spend(operations)),
        );
        changed = true;
    }
    if !changed {
        *event.reply = BlockEntityTickReply::Unchanged;
    }
}

/// What `/rftoolsutility crafter` prints. The shape is the harness's contract
/// (`tools/parse_crafter.py`), so the end-to-end scenario can parse it.
fn crafter_readout(
    host: &dyn Host,
    pos: [i32; 3],
    items: &[Option<ItemStack>],
    nbt: &Compound,
    nonce: Option<&str>,
) -> String {
    let energy = read_int(nbt, KEY_ENERGY).clamp(0, CRAFTER_CAPACITY);
    let speed = read_text(nbt, KEY_SPEED).unwrap_or_else(|| Speed::default().name().to_owned());
    let mode = read_text(nbt, KEY_MODE).unwrap_or_else(|| CraftMode::default().name().to_owned());
    let keep = read_text(nbt, KEY_KEEP).unwrap_or_else(|| "All".to_owned());
    let taught = read_taught(nbt);
    let recipes = if taught.is_empty() {
        "-".to_owned()
    } else {
        taught
            .iter()
            .map(|recipe| recipe.id.as_str())
            .collect::<Vec<_>>()
            .join("+")
    };
    let slots = |range: std::ops::Range<usize>| {
        let listed: Vec<String> = range
            .filter_map(|slot| {
                let stack = items.get(slot)?.as_ref()?;
                Some(format!(
                    "{slot}={}x{}",
                    stack.item().id(host),
                    stack.count()
                ))
            })
            .collect();
        if listed.is_empty() {
            "-".to_owned()
        } else {
            listed.join(";")
        }
    };
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Crafter at {pos:?}: energy={energy}/{CRAFTER_CAPACITY} speed={speed} mode={mode} \
         keep={keep} recipes={recipes} in={} out={}{suffix}",
        slots(BUFFER_IN..BUFFER_IN + BUFFER_IN_SLOTS),
        slots(BUFFER_OUT..BUFFER_OUT + BUFFER_OUT_SLOTS)
    )
}

/// The crafter's container: 41 slots, the ten ghost slots and the filter module slot outside
/// the automation's reach, the 26 input slots hoppers may fill and the four output slots they
/// may take from (`CrafterContainer.CONTAINER_FACTORY` and its `in()`/`out()` slots).
fn crafter_container() -> ModContainer {
    let inputs: Vec<usize> = (BUFFER_IN..BUFFER_IN + BUFFER_IN_SLOTS).collect();
    let outputs: Vec<usize> = (BUFFER_OUT..BUFFER_OUT + BUFFER_OUT_SLOTS).collect();
    let reachable: Vec<usize> = inputs.iter().chain(&outputs).copied().collect();
    ModContainer {
        slots: CRAFTER_SLOTS,
        faces: std::array::from_fn(|_| reachable.clone()),
        inputs,
        outputs,
        menu: None,
    }
}

/// The crafter's energy domain (`GenericEnergyStorage(this, true, 50,000, 500)`): a fill only,
/// on every face. The amount is the `energy` int in the saved compound.
fn crafter_energy() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: CRAFTER_CAPACITY,
        max_insert: CRAFTER_RECEIVE,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The crafter's Part: its block entity, its tick, and (as `ItemPart`) nothing — a crafter's
/// item carries its saved data as vanilla's `minecraft:block_entity_data` and needs no clamp.
struct CrafterPart;

#[mod_api::horizon_part]
impl BlockPart for CrafterPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for CrafterPart {
    /// The crafter ticks on the server (`EntityBlock.getTicker`).
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick of the craft loop.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        crafter_tick(host, event);
    }
}

// ---------------------------------------------------------------------------
// The spawner: its recipes, its saved state, its tick and its readout
// ---------------------------------------------------------------------------

/// One `rftoolsutility:spawner` recipe as it crosses the API boundary: plain data, so its
/// encoding is a `Wire` value and not a game type.
#[derive(Clone, Debug, PartialEq, mod_api::Wire)]
struct SpawnerValue {
    /// The mob it spawns (`SpawnerRecipe.entity`).
    entity: String,
    /// The recipe's `power`: FE one spawn costs.
    power: i32,
    /// The recipe's `item1..3` amounts.
    matter: [f32; 3],
    /// The recipe's `item1..3.object` sources, which a matter beamer matches a material
    /// against (`SpawnerRecipes.MobSpawnAmount.match`).
    objects: [Vec<WireSource>; 3],
}

impl SpawnerValue {
    /// The machine's own copy of the recipe's rules.
    fn recipe(&self) -> MobRecipe {
        MobRecipe {
            entity: self.entity.clone(),
            power: self.power,
            matter: self.matter,
            objects: std::array::from_fn(|index| {
                self.objects[index].iter().map(WireSource::source).collect()
            }),
        }
    }
}

/// Reads one `rftoolsutility:spawner` recipe file (`SpawnerRecipeSerializer`): the entity it
/// spawns, its `power`, and the three `item1..3` amounts. The engine hands this the object with
/// its `type` removed, so an absent type is accepted and a wrong one refused.
///
/// Only the `amount` of each `item1..3` is read. Their `object` is upstream's matter
/// *ingredient* — an item, a tag, or a list of either — which this port never parses as an
/// ingredient: `machine_recipe_ingredient`'s 1.21.1 forms are the only shape upstream's own
/// codec knows, and turning them into 26.3 ingredients would change what a recipe means.
fn spawner_recipe(json: &mod_api::serde_json::Value) -> Result<SpawnerValue, String> {
    use mod_api::serde_json::Value;
    if let Some(kind) = json.get("type").and_then(Value::as_str)
        && kind != SPAWNER_RECIPE_TYPE
    {
        return Err(format!("{kind} is not a {SPAWNER_RECIPE_TYPE} recipe"));
    }
    let entity = json
        .get("entity")
        .and_then(Value::as_str)
        .filter(|entity| !entity.is_empty())
        .ok_or("a spawner recipe needs an entity")?;
    let power = json
        .get("power")
        .and_then(|power| {
            power
                .as_i64()
                .or_else(|| power.as_f64().map(|power| power as i64))
        })
        .ok_or("a spawner recipe needs a power")?;
    let power =
        i32::try_from(power).map_err(|_| format!("a spawner power of {power} does not fit"))?;
    // A recipe's amount is a float (`SpawnerData` keeps them as `Codec.FLOAT`), so the
    // machine's copy is f32; an amount a pack leaves out is zero, as upstream's codec requires
    // the field and this one is lenient.
    let amount = |index: usize| {
        json.get(format!("item{}", index + 1))
            .and_then(|item| item.get("amount"))
            .and_then(Value::as_f64)
            .map_or(0.0, |amount| amount as f32)
    };
    Ok(SpawnerValue {
        entity: entity.to_owned(),
        power,
        matter: [amount(0), amount(1), amount(2)],
        objects: objects_of(json),
    })
}

/// Writes the value back as the recipe file it came from, for the client's copy of the table.
fn write_spawner(value: &SpawnerValue) -> String {
    mod_api::serde_json::json!({
        "type": SPAWNER_RECIPE_TYPE,
        "entity": value.entity.as_str(),
        "power": value.power,
        "item1": { "amount": value.matter[0], "object": object_json(&value.objects[0]) },
        "item2": { "amount": value.matter[1], "object": object_json(&value.objects[1]) },
        "item3": { "amount": value.matter[2], "object": object_json(&value.objects[2]) },
    })
    .to_string()
}

/// The registered `rftoolsutility:spawner` kind: a data table, not a grid recipe. Upstream's
/// `SpawnerRecipe` answers false to `matches` and `ItemStack.EMPTY` to `assemble`, and the
/// spawner block is what reads the values.
struct SpawnerRecipeKind;

impl CraftingRecipeKind for SpawnerRecipeKind {
    type Value = SpawnerValue;

    fn codec(&self) -> Option<CraftingRecipeCodec<Self::Value>> {
        Some(CraftingRecipeCodec::wire())
    }

    fn decode(&self, json: &str) -> Result<Self::Value, String> {
        let value: mod_api::serde_json::Value =
            mod_api::serde_json::from_str(json).map_err(|error| error.to_string())?;
        spawner_recipe(&value)
    }

    fn write(&self, value: &Self::Value) -> Result<String, String> {
        Ok(write_spawner(value))
    }

    /// A spawner recipe is not craftable in a grid (`SpawnerRecipe.canCraftInDimensions` is
    /// false and `matches` always refuses).
    fn matches(&self, _: &Self::Value, _: CraftingGrid) -> bool {
        false
    }

    /// …and makes nothing (`SpawnerRecipe.assemble` returns `ItemStack.EMPTY`).
    fn assemble(&self, _: &Self::Value, _: CraftingGrid) -> Option<ItemStack> {
        None
    }
}

/// The mob recipes in force (`SpawnerRecipes.loadRecipes`), in table order.
///
/// The files' `type` names this port's kind, which the pin files under `minecraft:crafting`, so
/// they are read from that table; the type's own table is read as well because the API says a
/// file's type field "can differ from the reported recipe kind". A recipe is counted once, by
/// id.
fn spawner_recipes(host: &dyn Host) -> Vec<MobRecipe> {
    let mut found: Vec<(String, MobRecipe)> = Vec::new();
    for kind in [RECIPE_TYPE, SPAWNER_RECIPE_TYPE] {
        for recipe in host.recipes_of_type(kind).iter() {
            if recipe.json.get("type").and_then(|kind| kind.as_str()) != Some(SPAWNER_RECIPE_TYPE) {
                continue;
            }
            if found.iter().any(|(id, _)| *id == recipe.id) {
                continue;
            }
            let Ok(value) = spawner_recipe(&recipe.json) else {
                continue;
            };
            found.push((recipe.id.clone(), value.recipe()));
        }
    }
    found.into_iter().map(|(_, recipe)| recipe).collect()
}

/// The side a spawn appears on: the block's own `facing` state.
fn facing_of(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    let state = level.block_state(host, pos)?;
    let states = host.block_states();
    state
        .property(&states, KEY_FACING)
        .ok()
        .flatten()
        .map(str::to_owned)
}

/// One server tick of the spawner (`SpawnerTileEntity.tickServer`): with a mob set, its recipe's
/// `power` in the buffer **and every one of its three matter amounts in store**, pay both and
/// spawn one mob on the block's facing side.
///
/// Upstream returns early until all three matter amounts are stored (`for (i…)
/// if (data.getMatter(i) < mobData.getItem(i).getAmount()) return;`) and clears them once the
/// mob exists, so the matter is what gates the spawn; the port's stores are filled by
/// `/rftoolsutility matter` (a matter beamer's send, whose block is a later slice).
fn spawner_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let Some(mob) = read_text(&event.entity.nbt, KEY_MOB) else {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    };
    let cost = read_int(&event.entity.nbt, KEY_COST);
    let energy = read_int(&event.entity.nbt, KEY_ENERGY).clamp(0, SPAWNER_CAPACITY);
    let needs = read_matter(&event.entity.nbt, KEY_NEEDS).unwrap_or([0.0; 3]);
    let matter = read_matter(&event.entity.nbt, KEY_MATTER).unwrap_or([0.0; 3]);
    let Some((left, left_matter)) = spawn_cycle(energy, cost, needs, matter) else {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    };
    let Some(level) = ticking_level(&*host) else {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    };
    let Some(facing) = facing_of(&*host, level, pos) else {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    };
    let Some(at) = spawn_at(pos, &facing) else {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    };
    // `EntityType.spawn` with the `SPAWNER` reason: the type makes the mob, finalizes it and
    // adds it to the level. A refusal spawns nothing, and neither the power nor the matter is
    // paid (the slice-4 defect fix: upstream pays before it knows the mob exists).
    if level
        .spawn_mob(host, &mob, at, SpawnReason::Spawner)
        .is_none()
    {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    }
    write_int(&mut event.entity.nbt, KEY_ENERGY, left);
    write_matter(&mut event.entity.nbt, KEY_MATTER, left_matter);
    let spawned = read_int(&event.entity.nbt, KEY_SPAWNED).saturating_add(1);
    write_int(&mut event.entity.nbt, KEY_SPAWNED, spawned);
}

/// Three float amounts as the readout prints them: `a,b,c`, or `-` for an amount the machine
/// does not hold at all.
fn triple(amounts: Option<[f32; 3]>) -> String {
    amounts.map_or_else(
        || "-".to_owned(),
        |amounts| format!("{},{},{}", amounts[0], amounts[1], amounts[2]),
    )
}

/// What `/rftoolsutility spawner` prints. The shape is the harness's contract
/// (`tools/parse_spawner.py`), so the end-to-end scenario can parse it.
fn spawner_readout(pos: [i32; 3], nbt: &Compound, nonce: Option<&str>) -> String {
    let energy = read_int(nbt, KEY_ENERGY).clamp(0, SPAWNER_CAPACITY);
    let mob = read_text(nbt, KEY_MOB).unwrap_or_else(|| "none".to_owned());
    let cost = read_int(nbt, KEY_COST);
    let cost = if cost > 0 {
        cost.to_string()
    } else {
        "-".to_owned()
    };
    let needs = triple(read_matter(nbt, KEY_NEEDS));
    // A store always exists, empty, so it prints its own zeros rather than a dash.
    let matter = triple(Some(read_matter(nbt, KEY_MATTER).unwrap_or([0.0; 3])));
    let spawned = read_int(nbt, KEY_SPAWNED).max(0);
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Spawner at {pos:?}: energy={energy}/{SPAWNER_CAPACITY} mob={mob} cost={cost} \
         needs={needs} matter={matter} spawned={spawned}{suffix}"
    )
}

/// The spawner's energy domain (`GenericEnergyStorage(this, true, 200,000, 2,000)`): a fill
/// only, on every face. The amount is the `energy` int in the saved compound.
fn spawner_energy() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: SPAWNER_CAPACITY,
        max_insert: SPAWNER_RECEIVE,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The spawner's Part: its block entity and its spawn tick. No container and no menu: the mob
/// setting is the syringe slot upstream fills; since slice 43 a filled syringe used on the
/// block writes the setting too (`use_on` below), and `/rftoolsutility mob` remains the
/// harness's direct write.
struct SpawnerPart;

#[mod_api::horizon_part]
impl BlockPart for SpawnerPart {
    /// A filled syringe used on the spawner sets its mob (`testSyringe`'s outcome,
    /// through the block instead of upstream's GUI slot — slice 43's recorded
    /// deviation: this port's spawner has no menu, so the click is the slot).
    /// The syringe is not consumed, as upstream's slot keeps it; an unfilled
    /// syringe, a syringe naming no spawner recipe, or any other item passes.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let stack = click.stack?;
        if stack.item().id(&*host) != SYRINGE {
            return None;
        }
        let data = syringe_data_of(stack)?;
        if !syringe_is_full(&data) {
            return None;
        }
        let mob = data.mob.as_deref()?;
        let player = host.player(click.player)?;
        let level = player.level(&*host)?;
        let answer = set_mob(host, level, click.pos, mob);
        if answer.contains("no spawner recipe") {
            return None;
        }
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for SpawnerPart {
    /// The spawner ticks on the server (`EntityBlock.getTicker`).
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: spawn one mob if the buffer pays for it.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        spawner_tick(host, event);
    }
}

// ---------------------------------------------------------------------------
// The matter beamer: the material match, the destination, the tick and the readout
// ---------------------------------------------------------------------------

/// One `item1..3.object` source as it crosses the API boundary: the recipe's own spelling, a
/// `Wire` value so the recipe can ride the kind's codec, converted to [`MatterSource`] for the
/// match.
#[derive(Clone, Debug, PartialEq, Eq, mod_api::Wire)]
enum WireSource {
    /// `{"item": id}`.
    Material(String),
    /// `{"tag": id}`.
    Tagged(String),
}

impl WireSource {
    /// The runtime's view of this source.
    fn source(&self) -> MatterSource {
        match self {
            WireSource::Material(item) => MatterSource::Material(item.clone()),
            WireSource::Tagged(tag) => MatterSource::Tagged(tag.clone()),
        }
    }
}

/// `item1..3.object` as the beamer reads it (`SpawnerRecipes.MobSpawnAmount.match`): each type
/// is a list of the item and tag ids it accepts, and an empty list is upstream's "living?" form.
fn objects_of(json: &mod_api::serde_json::Value) -> [Vec<WireSource>; 3] {
    std::array::from_fn(|index| {
        let Some(object) = json
            .get(format!("item{}", index + 1))
            .and_then(|item| item.get("object"))
        else {
            return Vec::new();
        };
        let entries: Vec<&mod_api::serde_json::Value> = match object {
            mod_api::serde_json::Value::Array(entries) => entries.iter().collect(),
            entry => vec![entry],
        };
        entries
            .iter()
            .filter_map(|entry| source_of(entry))
            .collect()
    })
}

/// One `{"item": id}` or `{"tag": id}` entry of an `object`, if it is one; a form this port does
/// not know is left out (it matches nothing).
fn source_of(entry: &mod_api::serde_json::Value) -> Option<WireSource> {
    if let Some(item) = entry.get("item").and_then(|item| item.as_str()) {
        return Some(WireSource::Material(item.to_owned()));
    }
    entry
        .get("tag")
        .and_then(|tag| tag.as_str())
        .map(|tag| WireSource::Tagged(tag.trim_start_matches('#').to_owned()))
}

/// One source in the recipe's own 1.21.1 spelling (`{"item": id}` / `{"tag": id}`).
fn source_json(source: &WireSource) -> mod_api::serde_json::Value {
    match source {
        WireSource::Material(item) => mod_api::serde_json::json!({ "item": item }),
        WireSource::Tagged(tag) => mod_api::serde_json::json!({ "tag": tag }),
    }
}

/// One matter type's `object` as the recipe file writes it: a single object, a list of them, or
/// `[]` for the living form (which is how a `write_spawner` round trip keeps the file's shape).
fn object_json(sources: &[WireSource]) -> mod_api::serde_json::Value {
    let mut entries: Vec<mod_api::serde_json::Value> = sources.iter().map(source_json).collect();
    if entries.len() == 1 {
        entries.pop().unwrap_or(mod_api::serde_json::Value::Null)
    } else {
        mod_api::serde_json::Value::Array(entries)
    }
}

/// A saved block position under `name`: the three ints a link writes, so a broken beamer keeps
/// the spawner its item points at.
fn write_pos(nbt: &mut Compound, name: &str, pos: [i32; 3]) {
    put(
        nbt,
        name,
        Tag::List(pos.iter().map(|value| Tag::Int(*value)).collect()),
    );
}

/// The destination saved under `name`, or none for an unlinked beamer or data that is not three
/// ints.
fn read_pos(nbt: &Compound, name: &str) -> Option<[i32; 3]> {
    let Tag::List(values) = tag(nbt, name)? else {
        return None;
    };
    let mut ints = values.iter().filter_map(|value| match value {
        Tag::Int(value) => Some(*value),
        _ => None,
    });
    let pos = [ints.next()?, ints.next()?, ints.next()?];
    ints.next().is_none().then_some(pos)
}

/// The block's `lit` state (`BlockStateProperties.LIT`), which a send turns on and an empty
/// slot, a missing signal or a lost destination turns off.
fn lit_of(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    let Some(state) = level.block_state(host, pos) else {
        return false;
    };
    let states = host.block_states();
    state.property(&states, KEY_LIT).ok().flatten() == Some("true")
}

/// Write the `lit` state (`enableBlockGlow`/`disableBlockGlow`); `set_block_property` writes only
/// when it differs, so a tick that changes nothing touches no chunk.
fn glow(host: &mut dyn ServerHost, pos: [i32; 3], lit: bool) {
    host.set_block_property(pos, KEY_LIT, if lit { "true" } else { "false" });
}

/// Whether the item id `item` is in the item tag `tag` (`TagTools.hasTag`); an unknown tag or
/// item answers false.
fn item_in_tag(host: &dyn Host, item: &str, tag: &str) -> bool {
    let (Ok(item), Ok(tag)) = (Identifier::parse(item), Identifier::parse(tag)) else {
        return false;
    };
    let (Some(item), Some(tag)) = (host.item_key(&item), host.tags().key(&tag)) else {
        return false;
    };
    host.tags().is_in_tag(item, tag).unwrap_or(false)
}

/// The yield a living item carries (`MobSpawnAmount.match`'s empty-object branch), from the
/// jar's own `living/*` tags.
fn living_yield(host: &dyn Host, item: &str) -> f32 {
    if item_in_tag(host, item, HIGH_YIELD_TAG) {
        HIGH_YIELD
    } else if item_in_tag(host, item, AVERAGE_YIELD_TAG) {
        AVERAGE_YIELD
    } else if item_in_tag(host, item, LOW_YIELD_TAG) {
        LOW_YIELD
    } else {
        0.0
    }
}

/// What `/rftoolsutility beamer` prints. The shape is the harness's contract
/// (`tools/parse_beamer.py`), so the end-to-end scenario can parse it.
fn beamer_readout(
    pos: [i32; 3],
    nbt: &Compound,
    slot: Option<(&str, i32)>,
    lit: bool,
    nonce: Option<&str>,
) -> String {
    let energy = read_int(nbt, KEY_ENERGY).clamp(0, BEAMER_CAPACITY);
    let dest =
        read_pos(nbt, KEY_DEST).map_or_else(|| "none".to_owned(), |dest| format!("{dest:?}"));
    let slot = slot.map_or_else(|| "-".to_owned(), |(item, count)| format!("{item}x{count}"));
    let sent = read_int(nbt, KEY_SENT).max(0);
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Beamer at {pos:?}: energy={energy}/{BEAMER_CAPACITY} dest={dest} slot={slot} \
         sent={sent} lit={lit}{suffix}"
    )
}

/// `/rftoolsutility link <pos> <dest>`: what the wrench does upstream — a wrench on the beamer
/// then on the spawner links them (`SpawnerTileEntity.useWrench`), a second wrench on the beamer
/// clears it, a destination farther than `maxBeamDistance` is refused, and so is a block that is
/// not a spawner. The harness's route, because this port carries no wrench item (the parent
/// port's).
fn link_beamer(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    dest: [i32; 3],
) -> String {
    let Some(entity) = machine_at(&*host, level, pos, BEAMER) else {
        return "No matter beamer there.".to_owned();
    };
    let Some(mut data) = entity.data(&*host) else {
        return "No matter beamer there.".to_owned();
    };
    if dest == pos {
        remove(&mut data, KEY_DEST);
        if entity.replace_data(host, data).is_err() {
            return "No matter beamer there.".to_owned();
        }
        glow(host, pos, false);
        return format!("/rftoolsutility: the matter beamer at {pos:?} is unlinked.");
    }
    if !beam_reach(pos, dest) {
        return format!(
            "/rftoolsutility: destination distance is too far! (maxBeamDistance is {} blocks)",
            MAX_BEAM_DISTANCE as i32
        );
    }
    if machine_at(&*host, level, dest, SPAWNER).is_none() {
        return format!("/rftoolsutility: the destination {dest:?} is not a spawner.");
    }
    write_pos(&mut data, KEY_DEST, dest);
    if entity.replace_data(host, data).is_err() {
        return "No matter beamer there.".to_owned();
    }
    glow(host, pos, false);
    format!("/rftoolsutility: the matter beamer at {pos:?} sends to the spawner at {dest:?}.")
}

/// One server tick of the beamer (`MatterBeamerTileEntity.tickServer`): with a redstone signal
/// and a send tick, move the material its linked spawner's recipe takes into the store that
/// material feeds, and pay the FE — one block at a time, and only when the send happened.
fn beamer_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    if event.entity.items.get(BEAMER_SLOT).is_none() {
        event.entity.items.resize(BEAMER_SLOT + 1, None);
    }
    let Some(level) = ticking_level(&*host) else {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    };
    // Every tick, before the send clock: a beamer without a signal is dark.
    if !level.has_neighbor_signal(&*host, pos) {
        glow(host, pos, false);
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    }
    if !level.game_time(&*host).is_some_and(beam_due) {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    }
    let Some(dest) = read_pos(&event.entity.nbt, KEY_DEST) else {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    };
    let Some(spawner) = machine_at(&*host, level, dest, SPAWNER) else {
        // The destination is gone or is not a spawner: upstream's `setDestination(null)`.
        remove(&mut event.entity.nbt, KEY_DEST);
        glow(host, pos, false);
        return;
    };
    let Some(spawner_data) = spawner.data(&*host) else {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    };
    let Some(item) = event.entity.items.get(BEAMER_SLOT).and_then(Option::as_ref) else {
        glow(host, pos, false);
        return;
    };
    let item_id = item.item().id(&*host);
    let count = i32::try_from(item.count()).unwrap_or(i32::MAX);
    let energy = read_int(&event.entity.nbt, KEY_ENERGY).clamp(0, BEAMER_CAPACITY);
    // The mob's recipe is the table's own data (`SpawnerRecipes.getMobData`), read when the
    // send is due rather than cached, so a reloaded recipe table is seen.
    let recipe = read_text(&spawner_data, KEY_MOB)
        .and_then(|mob| recipe_for(&spawner_recipes(&*host), &mob).cloned());
    let send = recipe.and_then(|recipe| {
        beam_send(
            &recipe.objects,
            &item_id,
            count,
            energy,
            |item, tag| item_in_tag(&*host, item, tag),
            |item| living_yield(&*host, item),
        )
    });
    let Some(send) = send else {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    };
    // The store goes on the spawner first: only an answered send pays (upstream consumes the
    // FE before `addMatter` and burns it when the material is refused).
    let mut stores = read_matter(&spawner_data, KEY_MATTER).unwrap_or([0.0; 3]);
    stores[send.index] = add_matter(stores[send.index], send.matter);
    let mut next = spawner_data.clone();
    write_matter(&mut next, KEY_MATTER, stores);
    if spawner.replace_data(host, next).is_err() {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    }
    write_int(&mut event.entity.nbt, KEY_ENERGY, energy - send.rf);
    let left = count - send.blocks;
    if left <= 0 {
        event.entity.items[BEAMER_SLOT] = None;
    } else if let Some(stack) = event.entity.items[BEAMER_SLOT].as_mut() {
        let _ = stack.set_count(left as u32);
    }
    let sent = read_int(&event.entity.nbt, KEY_SENT).saturating_add(1);
    write_int(&mut event.entity.nbt, KEY_SENT, sent);
    glow(host, pos, true);
}

/// The beamer's energy domain (`GenericEnergyStorage(this, true, 200,000, 1,000)`): a fill only,
/// on every face.
fn beamer_energy() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: BEAMER_CAPACITY,
        max_insert: BEAMER_RECEIVE,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The beamer's one material slot (`CONTAINER_FACTORY`'s `generic().in()`): automation inserts
/// into it and takes nothing out.
fn beamer_container() -> ModContainer {
    ModContainer {
        slots: BEAMER_SLOT + 1,
        faces: std::array::from_fn(|_| vec![BEAMER_SLOT]),
        inputs: vec![BEAMER_SLOT],
        outputs: Vec::new(),
        menu: None,
    }
}

/// The beamer's Part: its block entity and its send tick.
struct BeamerPart;

#[mod_api::horizon_part]
impl BlockPart for BeamerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for BeamerPart {
    /// The beamer ticks on the server (`EntityBlock.getTicker`).
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: at most one send, every 20 ticks.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        beamer_tick(host, event);
    }
}

// ---------------------------------------------------------------------------
// The teleporter family (slice 9)
// ---------------------------------------------------------------------------

/// A matter transmitter at `pos`, when the block there is ours.
fn transmitter_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<BlockEntityRef> {
    machine_at(host, level, pos, TRANSMITTER)
}

/// Clear an in-progress teleport and set the cooldown (`MatterTransmitterTileEntity.clearTeleport`).
fn clear_teleport(nbt: &mut Compound, cooldown: i32) {
    remove(nbt, KEY_TP_PLAYER);
    write_int(nbt, KEY_TP_TIMER, 0);
    write_int(nbt, KEY_COOLDOWN, cooldown.max(0));
    write_int(nbt, KEY_GOOD, 0);
    write_int(nbt, KEY_BAD, 0);
    write_int(nbt, KEY_TOTAL, 0);
}

/// Whether a matter booster stands next to `pos` (`DialingDeviceTileEntity.isMatterBoosterAvailable`).
fn booster_adjacent(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    const AROUND: [[i32; 3]; 6] = [
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ];
    AROUND.iter().any(|off| {
        let at = [pos[0] + off[0], pos[1] + off[1], pos[2] + off[2]];
        level.block(host, at).is_some_and(|b| b.id(host) == BOOSTER)
    })
}

/// The level whose dimension id is `dim` (the destination's level may not be the tick's own).
fn level_of(host: &dyn ServerHost, dim: &str) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.dimension().id(&*host).as_deref() == Some(dim))
}

/// A receiver is ready to receive at `pos`: two clear blocks above and enough stored power
/// (`MatterReceiverTileEntity.checkStatus`, via the pure [`runtime::receiver_ready`]).
fn receiver_status(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    let clear = [1, 2].iter().all(|up| {
        level
            .block(host, [pos[0], pos[1] + up, pos[2]])
            .is_some_and(|b| {
                matches!(
                    b.id(host).as_str(),
                    "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
                )
            })
    });
    let energy = host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(host))
        .map_or(0, |data| read_int(&data, KEY_ENERGY));
    receiver_ready(clear, energy)
}

/// Whether a destination analyzer stands next to `pos`
/// (`DialingDeviceTileEntity.isDestinationAnalyzerAvailable`: a six-direction neighbour scan).
fn analyzer_adjacent(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    const AROUND: [[i32; 3]; 6] = [
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ];
    AROUND.iter().any(|off| {
        let at = [pos[0] + off[0], pos[1] + off[1], pos[2] + off[2]];
        level
            .block(host, at)
            .is_some_and(|b| b.id(host) == ANALYZER)
    })
}

/// The dialed receiver's status (`MatterTransmitterTileEntity.checkReceiverStatus`): the
/// destination's level is resolved by dimension id, its block entity is read there (the cross-level
/// lookup slices 6 and 9 established), and the readiness rule is the receiver's own two clear
/// blocks above plus [`RECEIVER_MIN_RF`](runtime::RECEIVER_MIN_RF). An unloaded destination level
/// is the yellow `unknown` state; a missing receiver or a failed readiness check is `warn`.
fn check_receiver_status(
    host: &dyn ServerHost,
    dim: &str,
    dest: [i32; 3],
) -> runtime::AnalyzerStatus {
    let Some(dest_level) = level_of(host, dim) else {
        return analyzer_status(false, None);
    };
    let Some(data) = host
        .block_entity(dest_level, dest)
        .and_then(|entity| entity.data(host))
    else {
        return analyzer_status(true, None);
    };
    let energy = read_int(&data, KEY_ENERGY);
    let clear = [1, 2].iter().all(|up| {
        dest_level
            .block(host, [dest[0], dest[1] + up, dest[2]])
            .is_some_and(|b| {
                matches!(
                    b.id(host).as_str(),
                    "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
                )
            })
    });
    analyzer_status(true, Some(receiver_ready(clear, energy)))
}

/// The receiver's readout: its position, dimension, readiness and buffer.
fn receiver_readout(pos: [i32; 3], data: &Compound, ready: bool, nonce: Option<&str>) -> String {
    let energy = read_int(data, KEY_ENERGY).clamp(0, RECEIVER_CAPACITY);
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "/rftoolsutility: receiver at {pos:?}: energy={energy}/{RECEIVER_CAPACITY} ready={ready}{suffix}"
    )
}

/// The transmitter's readout: its dial, buffer and teleport state.
fn transmitter_readout(pos: [i32; 3], data: &Compound, nonce: Option<&str>) -> String {
    let energy = read_int(data, KEY_ENERGY).clamp(0, TRANSMITTER_CAPACITY);
    let dial = match (read_text(data, KEY_DIAL_DIM), read_pos(data, KEY_DIAL_POS)) {
        (Some(dim), Some(pos)) => format!("{dim}@{pos:?}"),
        _ => "none".to_owned(),
    };
    let state = if read_text(data, KEY_TP_PLAYER).is_some() {
        format!("teleporting timer={}", read_int(data, KEY_TP_TIMER).max(0))
    } else if read_int(data, KEY_COOLDOWN) > 0 {
        "cooldown".to_owned()
    } else {
        "idle".to_owned()
    };
    let status = read_text(data, KEY_STATUS).unwrap_or_else(|| "none".to_owned());
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "/rftoolsutility: transmitter at {pos:?}: energy={energy}/{TRANSMITTER_CAPACITY} dial={dial} state={state} status={status}{suffix}"
    )
}

/// The analyzer's harness line, from the transmitter's stored status and dial.
fn analyzer_line(pos: [i32; 3], status: &str, dial: &str, nonce: Option<&str>) -> String {
    let strength = match status {
        "ok" => 15,
        "unknown" => 7,
        // `warn`, and `none` before the first 20-tick check has run: conservative red.
        _ => 0,
    };
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "/rftoolsutility: analyzer at {pos:?}: signal={strength} status={status} dial={dial}{suffix}"
    )
}

/// The sensor's harness line (`SensorTileEntity.getRedstoneOutput` has no GUI readout upstream, so
/// the port prints the strength it hands the redstone hook beside the block id and its setting).
fn sensor_line(
    pos: [i32; 3],
    signal: i32,
    kind: &str,
    target: &str,
    facing: &str,
    nonce: Option<&str>,
) -> String {
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "/rftoolsutility: sensor at {pos:?}: signal={signal} type={kind} target={target} area=1 group=one facing={facing}{suffix}"
    )
}

/// One property out of a serialized block state (`"rftoolsutility:sensor[signal=1]"`).
fn sensor_state_property<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let inner = text.split_once('[')?.1.rsplit_once(']')?.0;
    inner.split(',').find_map(|part| {
        let (name, value) = part.split_once('=')?;
        (name == key).then_some(value)
    })
}

/// The sensor's saved setting: the type, the matcher (none = the empty ghost slot) and the input
/// side. The GUI that writes these upstream is replaced by `/rftoolsutility sensor-set`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct SensorConfig {
    kind: SensorKind,
    target: Option<String>,
    facing: String,
}

impl SensorConfig {
    fn from_data(data: &Compound) -> Self {
        let kind = read_text(data, KEY_SENSOR_KIND)
            .and_then(|name| SensorKind::from_name(&name))
            .unwrap_or(SensorKind::Blocks);
        let target = read_text(data, KEY_SENSOR_TARGET).filter(|id| id != "none");
        let facing = read_text(data, KEY_SENSOR_FACING)
            .filter(|name| sensor_front([0, 0, 0], name).is_some())
            .unwrap_or_else(|| "north".to_owned());
        Self {
            kind,
            target,
            facing,
        }
    }

    fn write(&self, nbt: &mut Compound) {
        write_text(nbt, KEY_SENSOR_KIND, self.kind.as_str());
        write_text(
            nbt,
            KEY_SENSOR_TARGET,
            self.target.as_deref().unwrap_or("none"),
        );
        write_text(nbt, KEY_SENSOR_FACING, &self.facing);
    }
}

/// The cached signal strength on the block state, which the redstone hook reads without touching
/// the world (`LevelHost::state_string`, the `laserbridges` receiver pattern).
fn cached_signal(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> i32 {
    let Some(state) = level.block_state(host, pos) else {
        return SENSOR_OFF;
    };
    let Some(name) = host.block_state_string(state) else {
        return SENSOR_OFF;
    };
    if sensor_state_property(&name, KEY_SIGNAL) == Some("1") {
        SENSOR_ON
    } else {
        SENSOR_OFF
    }
}

/// `SensorTileEntity.tickServer`: every ten ticks check the block on the input side
/// (`checkSensor`), write the 15/0 strength into the block state and wake the neighbours so a
/// vanilla lamp or wire beside the sensor sees it. The block entity's own payload is untouched.
fn sensor_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let Some(level) = ticking_level(host) else {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    };
    let time = level.game_time(&*host).unwrap_or(0);
    if sensor_due(time) {
        let config = SensorConfig::from_data(&event.entity.nbt);
        let sees = sensor_front(pos, &config.facing).is_some_and(|front| {
            let actual = level.block(&*host, front).map(|block| block.id(&*host));
            // `canOcclude()` is not exposed on every build this package must fit; the stable
            // equivalent is the engine's `replaceable` (air and thin plants are replaceable,
            // stone is not).
            let occludes = level
                .block_state(&*host, front)
                .and_then(|state| {
                    host.block_states()
                        .replaceable(state)
                        .map(|replaceable| !replaceable)
                })
                .unwrap_or(false);
            sensor_sees(
                config.kind,
                config.target.as_deref(),
                actual.as_deref(),
                occludes,
            )
        });
        let wanted = sensor_signal(sees);
        if wanted != cached_signal(&*host, level, pos) {
            host.set_block_property(pos, KEY_SIGNAL, if sees { "1" } else { "0" });
            if let Some(state) = level.block_state(&*host, pos) {
                let _ = level.update_neighbors(host, pos, state, NeighbourUpdate::Neighbours);
            }
        }
    }
    *event.reply = BlockEntityTickReply::Unchanged;
}

/// The sensor's one Part: a block entity with a ten-tick check, and the two redstone methods that
/// make the cached strength a real vanilla signal (`getSignal`, `getDirectSignal` and
/// `isSignalSource`). One struct may implement both parts (the `securitycraft` keypad pattern).
struct SensorPart;

#[mod_api::horizon_part]
impl BlockPart for SensorPart {
    fn is_signal_source(&self, _level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let Some(name) = level.state_string(event.state) else {
            return;
        };
        if sensor_state_property(&name, KEY_SIGNAL) == Some("1") {
            event.signal = SENSOR_ON;
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for SensorPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        sensor_tick(host, event);
    }
}

// ---------------------------------------------------------------------------
// The sequencer's glue (slice 12)
// ---------------------------------------------------------------------------

/// A boolean out of the block entity's compound (upstream writes NBT booleans as bytes).
fn read_flag(nbt: &Compound, name: &str) -> bool {
    matches!(tag(nbt, name), Some(Tag::Byte(value)) if *value != 0)
}

fn write_flag(nbt: &mut Compound, name: &str, value: bool) {
    put(nbt, name, Tag::Byte(i8::from(value)));
}

/// An int with a fallback, for a declared block entity whose compound starts empty: the artefact's
/// `SequencerData.createDefault()` supplies the values a GUI would otherwise have written.
fn read_int_or(nbt: &Compound, name: &str, default: i32) -> i32 {
    match tag(nbt, name) {
        Some(Tag::Int(value)) => *value,
        _ => default,
    }
}

/// `SequencerData` out of the saved compound. A 64-bit pattern is an NBT Long (`Tag::Long`).
fn sequencer_data(nbt: &Compound) -> SequencerData {
    let defaults = SequencerData::default();
    SequencerData {
        bits: match tag(nbt, KEY_SEQ_BITS) {
            Some(Tag::Long(value)) => *value as u64,
            _ => defaults.bits,
        },
        mode: read_text(nbt, KEY_SEQ_MODE)
            .and_then(|name| SequencerMode::from_name(&name))
            .unwrap_or(defaults.mode),
        delay: read_int_or(nbt, KEY_SEQ_DELAY, defaults.delay),
        stepcount: read_int_or(nbt, KEY_SEQ_COUNT, defaults.stepcount),
        endstate: read_flag(nbt, KEY_SEQ_ENDSTATE),
    }
}

/// The live tick state out of the saved compound, using the mode's own starting step and delay
/// when a freshly placed sequencer has no saved fields yet.
fn sequencer_state(nbt: &Compound, data: &SequencerData) -> SequencerState {
    SequencerState {
        step: read_int_or(nbt, KEY_SEQ_STEP, data.mode.initial_step()),
        prev_in: read_flag(nbt, KEY_SEQ_PREV),
        timer: read_int_or(nbt, KEY_SEQ_TIMER, data.delay),
        output: read_flag(nbt, KEY_SEQ_RS),
    }
}

/// Write both halves back. The engine persists a block entity's compound when its tick answers
/// `Changed` (the default) — the same path the crafter's and the spawner's ticks use.
fn write_sequencer(nbt: &mut Compound, data: &SequencerData, state: &SequencerState) {
    put(nbt, KEY_SEQ_BITS, Tag::Long(data.bits as i64));
    write_text(nbt, KEY_SEQ_MODE, data.mode.as_str());
    write_int(nbt, KEY_SEQ_DELAY, data.delay);
    write_int(nbt, KEY_SEQ_COUNT, data.stepcount);
    write_flag(nbt, KEY_SEQ_ENDSTATE, data.endstate);
    write_int(nbt, KEY_SEQ_STEP, state.step);
    write_flag(nbt, KEY_SEQ_PREV, state.prev_in);
    write_int(nbt, KEY_SEQ_TIMER, state.timer);
    write_flag(nbt, KEY_SEQ_RS, state.output);
}

/// `/rftoolsutility sequencer <pos>`: the harness reads the **parsed** step, pattern and 15/0
/// output, not the absence of an error. `bits` is decimal so a 64-bit pattern round-trips exactly.
fn sequencer_line(
    pos: [i32; 3],
    data: &SequencerData,
    state: &SequencerState,
    facing: &str,
    nonce: Option<&str>,
) -> String {
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "/rftoolsutility: sequencer at {pos:?}: step={} bits={} mode={} output={} delay={} count={} endstate={} facing={facing}{suffix}",
        state.step,
        data.bits,
        data.mode.as_str(),
        if state.output { SENSOR_ON } else { SENSOR_OFF },
        data.delay,
        data.stepcount,
        data.endstate,
    )
}

/// The four saved input-side spellings (the jar's 24 `logic_facing` slab rotations are not
/// expressible by a content block's states, so the side is a saved advisory).
fn sequencer_front(facing: &str) -> bool {
    sensor_front([0, 0, 0], facing).is_some()
}

/// The harness's `/rftoolsutility sequencer-set` argument: a 64-bit pattern spelled in decimal or
/// as `0x` hex (the SDK's `word` argument keeps both spellings).
fn parse_bits(text: &str) -> Option<u64> {
    match text.strip_prefix("0x") {
        Some(hex) => u64::from_str_radix(hex, 16).ok(),
        None => text.parse::<u64>().ok(),
    }
}

/// `SequencerTileEntity.tickOnServer`: latch a rising edge of the adjacent redstone power, run the
/// mode's state machine, persist the live fields and mirror the cached 15/0 into the block's
/// `signal` property so a vanilla lamp or wire beside it sees the result. The block entity's own
/// payload carries the state; only the cached strength goes into the block state, as the sensor's
/// tick does.
fn sequencer_block_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let data = sequencer_data(&event.entity.nbt);
    let mut state = sequencer_state(&event.entity.nbt, &data);
    let Some(level) = ticking_level(&*host) else {
        return;
    };
    // Read the *input side* neighbour's own emitted signal (`SignalGetter.getSignal(pos, dir)`),
    // not `getBestNeighborSignal`: the latter includes this block's own 15/0 output (it is a
    // signal source), so a high output would latch a phantom rising edge on the next tick and
    // advance the pattern by itself. A vanilla lever on the configured input side gives a clean
    // 0 → 15 → 0 edge here, so no GUI or chat-driven substitute is invented.
    let facing = read_text(&event.entity.nbt, KEY_SEQ_FACING).unwrap_or_else(|| "north".to_owned());
    let (front, into) = match facing.as_str() {
        "north" => ([pos[0], pos[1], pos[2] - 1], Direction::South),
        "south" => ([pos[0], pos[1], pos[2] + 1], Direction::North),
        "west" => ([pos[0] - 1, pos[1], pos[2]], Direction::East),
        "east" => ([pos[0] + 1, pos[1], pos[2]], Direction::West),
        _ => ([pos[0], pos[1], pos[2] - 1], Direction::South),
    };
    let powered = level.signal(&*host, front, into).unwrap_or(0) > 0;
    run_sequencer_tick(&data, &mut state, powered);
    write_sequencer(&mut event.entity.nbt, &data, &state);
    let wanted = if state.output { SENSOR_ON } else { SENSOR_OFF };
    if wanted != cached_signal(&*host, level, pos) {
        host.set_block_property(pos, KEY_SIGNAL, if state.output { "1" } else { "0" });
        if let Some(block_state) = level.block_state(&*host, pos) {
            let _ = level.update_neighbors(host, pos, block_state, NeighbourUpdate::Neighbours);
        }
    }
}

/// The sequencer's one Part: a block entity with a tick, and the two redstone methods that make
/// its cached 15/0 a real vanilla signal (`getRedstoneOutput`/`isSignalSource` in `LogicSupport`).
struct SequencerPart;

#[mod_api::horizon_part]
impl BlockPart for SequencerPart {
    fn is_signal_source(&self, _level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let Some(name) = level.state_string(event.state) else {
            return;
        };
        if sensor_state_property(&name, KEY_SIGNAL) == Some("1") {
            event.signal = SENSOR_ON;
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for SequencerPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        sequencer_block_tick(host, event);
    }
}

// ---------------------------------------------------------------------------
// The timer's glue (slice 13)
// ---------------------------------------------------------------------------

/// `TimerData` out of the saved compound; a freshly placed block entity's compound is empty, so
/// the artefact's `createDefault()` supplies the two values a GUI would have written.
fn timer_data(nbt: &Compound) -> TimerData {
    let defaults = TimerData::default();
    TimerData {
        delay: read_int_or(nbt, KEY_TIMER_DELAY, defaults.delay),
        redstone_pauses: read_flag(nbt, KEY_TIMER_PAUSES),
    }
}

/// The live fields `TimerTileEntity` saves beside its data (`prevIn`, `timer`, `rs`).
fn timer_state(nbt: &Compound) -> TimerState {
    TimerState {
        prev_in: read_flag(nbt, KEY_TIMER_PREV),
        timer: read_int_or(nbt, KEY_TIMER_TIMER, 0),
        output: read_flag(nbt, KEY_TIMER_RS),
    }
}

/// Write the data and the live fields back. The engine persists the compound when the tick answers
/// `Changed` (the default), as the sequencer's tick does.
fn write_timer(nbt: &mut Compound, data: &TimerData, state: &TimerState) {
    write_int(nbt, KEY_TIMER_DELAY, data.delay);
    write_flag(nbt, KEY_TIMER_PAUSES, data.redstone_pauses);
    write_flag(nbt, KEY_TIMER_PREV, state.prev_in);
    write_int(nbt, KEY_TIMER_TIMER, state.timer);
    write_flag(nbt, KEY_TIMER_RS, state.output);
}

/// The four saved input-side spellings (the jar's 24 `logic_facing` slab rotations cannot be a
/// content block's states, so the side is a saved advisory).
fn timer_front(facing: &str) -> bool {
    sensor_front([0, 0, 0], facing).is_some()
}

/// `/rftoolsutility timer <pos> [nonce]`: the harness reads the **parsed** delay, countdown and
/// 15/0 output. `pulse`/`fired` are game-time stamps and `time` is the readout's own tick, so the
/// leg can say "exactly `delay` ticks" from the replies alone.
#[allow(clippy::too_many_arguments)]
fn timer_line(
    pos: [i32; 3],
    data: &TimerData,
    state: &TimerState,
    pulse: i32,
    fired: i32,
    facing: &str,
    time: i32,
    lamp: &str,
    nonce: Option<&str>,
) -> String {
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "/rftoolsutility: timer at {pos:?}: delay={} pauses={} output={} timer={} pulse={pulse} fired={fired} facing={facing} time={time} lamp={lamp}{suffix}",
        data.delay,
        data.redstone_pauses,
        timer_signal(state.output),
        state.timer,
    )
}

/// `TimerTileEntity.tickOnServer`: latch a rising edge of the input-side neighbour's own signal,
/// run the artefact's countdown, persist the live fields and mirror the cached 15/0 into the
/// block's `signal` property so a vanilla lamp beside it sees the pulse. The neighbour is read
/// **directionally** (`SignalGetter.getSignal(neighbour, into)`), never with
/// `getBestNeighborSignal`: the latter includes this block's own 15 and would latch a phantom
/// edge on the next tick (sequencer, slice 12).
fn timer_block_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let data = timer_data(&event.entity.nbt);
    let mut state = timer_state(&event.entity.nbt);
    let Some(level) = ticking_level(&*host) else {
        return;
    };
    let facing =
        read_text(&event.entity.nbt, KEY_TIMER_FACING).unwrap_or_else(|| "north".to_owned());
    let (front, into) = match facing.as_str() {
        "north" => ([pos[0], pos[1], pos[2] - 1], Direction::South),
        "south" => ([pos[0], pos[1], pos[2] + 1], Direction::North),
        "west" => ([pos[0] - 1, pos[1], pos[2]], Direction::East),
        "east" => ([pos[0] + 1, pos[1], pos[2]], Direction::West),
        _ => ([pos[0], pos[1], pos[2] - 1], Direction::South),
    };
    let powered = level.signal(&*host, front, into).unwrap_or(0) > 0;
    let time = level.game_time(&*host).unwrap_or(0) as i32;
    let was_output = state.output;
    let was_prev = state.prev_in;
    run_timer_tick(&data, &mut state, powered);
    write_timer(&mut event.entity.nbt, &data, &state);
    if rising_edge(powered, was_prev) {
        write_int(&mut event.entity.nbt, KEY_TIMER_PULSE_AT, time);
        write_flag(&mut event.entity.nbt, KEY_TIMER_FIRED_LOCK, false);
    }
    let wanted = timer_signal(state.output);
    if wanted != cached_signal(&*host, level, pos) {
        host.set_block_property(pos, KEY_SIGNAL, if state.output { "1" } else { "0" });
        if let Some(block_state) = level.block_state(&*host, pos) {
            let _ = level.update_neighbors(host, pos, block_state, NeighbourUpdate::Neighbours);
        }
    }
    // Stamp the *first* fire after the edge once, with the lamp's own state at that instant. The
    // one-tick pulse is far too brief for a polling `ctl block`, so this captured stamp is the
    // fail-capable evidence of the lamp flip; it stays until the next edge or a `timer-set`.
    if !was_output && state.output && !read_flag(&event.entity.nbt, KEY_TIMER_FIRED_LOCK) {
        write_int(&mut event.entity.nbt, KEY_TIMER_FIRED_AT, time);
        write_flag(&mut event.entity.nbt, KEY_TIMER_FIRED_LOCK, true);
        let lit = [
            [pos[0], pos[1], pos[2] - 1],
            [pos[0], pos[1], pos[2] + 1],
            [pos[0] - 1, pos[1], pos[2]],
            [pos[0] + 1, pos[1], pos[2]],
        ]
        .iter()
        .any(|&around| {
            level
                .block_state(&*host, around)
                .and_then(|s| host.block_state_string(s))
                .is_some_and(|name| {
                    name.contains("redstone_lamp")
                        && sensor_state_property(&name, "lit") == Some("true")
                })
        });
        write_flag(&mut event.entity.nbt, KEY_TIMER_LAMP, lit);
    }
}

/// The timer's one Part: a block entity with a tick, and the two redstone methods that make its
/// cached 15/0 a real vanilla signal (`LogicSupport.getRedstoneOutput`/`isSignalSource`).
struct TimerPart;

#[mod_api::horizon_part]
impl BlockPart for TimerPart {
    fn is_signal_source(&self, _level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let Some(name) = level.state_string(event.state) else {
            return;
        };
        if sensor_state_property(&name, KEY_SIGNAL) == Some("1") {
            event.signal = SENSOR_ON;
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for TimerPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        timer_block_tick(host, event);
    }
}

// ---------------------------------------------------------------------------
// The counter's glue (slice 14)
// ---------------------------------------------------------------------------

/// `CounterData` out of the saved compound; a freshly placed block entity's compound is empty, so
/// the artefact's `createDefault()` (limit 1, current 0) supplies what a GUI would have written.
fn counter_data(nbt: &Compound) -> CounterData {
    let defaults = CounterData::default();
    CounterData {
        counter: read_int_or(nbt, KEY_COUNTER_LIMIT, defaults.counter),
        current: read_int_or(nbt, KEY_COUNTER_CURRENT, defaults.current),
    }
}

/// The two live fields `CounterTileEntity` saves beside its data (`prevIn`, `rs`).
fn counter_state(nbt: &Compound) -> CounterState {
    CounterState {
        prev_in: read_flag(nbt, KEY_COUNTER_PREV),
        output: read_flag(nbt, KEY_COUNTER_RS),
    }
}

/// Write the data and the live fields back. The engine persists the compound when the tick answers
/// `Changed` (the default), as the sequencer's and the timer's ticks do.
fn write_counter(nbt: &mut Compound, data: &CounterData, state: &CounterState) {
    write_int(nbt, KEY_COUNTER_LIMIT, data.counter);
    write_int(nbt, KEY_COUNTER_CURRENT, data.current);
    write_flag(nbt, KEY_COUNTER_PREV, state.prev_in);
    write_flag(nbt, KEY_COUNTER_RS, state.output);
}

/// The four saved input-side spellings (the jar's 24 `logic_facing` slab rotations cannot be a
/// content block's states, so the side is a saved advisory).
fn counter_front(facing: &str) -> bool {
    sensor_front([0, 0, 0], facing).is_some()
}

/// `/rftoolsutility counter <pos> [nonce]`: the harness reads the **parsed** limit, running count,
/// latched 15/0 output, the number of pulses and the game-time stamp of the fire, so it can say
/// "the lamp lit only on the limit-th pulse" from the reply alone.
#[expect(
    clippy::too_many_arguments,
    reason = "the readout carries every parsed field plus game-time stamps for the harness"
)]
fn counter_line(
    pos: [i32; 3],
    data: &CounterData,
    state: &CounterState,
    pulses: i32,
    pulse: i32,
    fire: i32,
    facing: &str,
    time: i32,
    lamp: &str,
    nonce: Option<&str>,
) -> String {
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "/rftoolsutility: counter at {pos:?}: limit={} current={} output={} pulses={pulses} pulse={pulse} fire={fire} lamp={lamp} facing={facing} time={time}{suffix}",
        data.counter,
        data.current,
        counter_signal(state.output),
    )
}

/// `CounterTileEntity.update()` (from `checkRedstone`): latch a rising edge of the input-side
/// neighbour's own signal, bump the count, fire a level 15 when it reaches the limit (wrapping the
/// count to 0), and mirror the cached 15/0 into the block's `signal` property so a vanilla lamp
/// beside it sees the result. The neighbour is read **directionally** (`SignalGetter.getSignal`),
/// never with `getBestNeighborSignal`, which would see this block's own 15 as a phantom edge
/// (sequencer, slice 12). The fire/lamp/pulse stamps are harness-only evidence, saved in the
/// compound and asserted from the readout.
fn counter_block_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let mut data = counter_data(&event.entity.nbt);
    let mut state = counter_state(&event.entity.nbt);
    let Some(level) = ticking_level(&*host) else {
        return;
    };
    let facing =
        read_text(&event.entity.nbt, KEY_COUNTER_FACING).unwrap_or_else(|| "north".to_owned());
    let (front, into) = match facing.as_str() {
        "north" => ([pos[0], pos[1], pos[2] - 1], Direction::South),
        "south" => ([pos[0], pos[1], pos[2] + 1], Direction::North),
        "west" => ([pos[0] - 1, pos[1], pos[2]], Direction::East),
        "east" => ([pos[0] + 1, pos[1], pos[2]], Direction::West),
        _ => ([pos[0], pos[1], pos[2] - 1], Direction::South),
    };
    let powered = level.signal(&*host, front, into).unwrap_or(0) > 0;
    let was_prev = state.prev_in;
    let time = level.game_time(&*host).unwrap_or(0) as i32;
    let fired = run_counter_tick(&mut data, &mut state, powered);
    write_counter(&mut event.entity.nbt, &data, &state);
    if rising_edge(powered, was_prev) {
        let pulses = read_int_or(&event.entity.nbt, KEY_COUNTER_PULSES, 0) + 1;
        write_int(&mut event.entity.nbt, KEY_COUNTER_PULSE_AT, time);
        write_int(&mut event.entity.nbt, KEY_COUNTER_PULSES, pulses);
    }
    let wanted = counter_signal(state.output);
    if wanted != cached_signal(&*host, level, pos) {
        host.set_block_property(pos, KEY_SIGNAL, if state.output { "1" } else { "0" });
        if let Some(block_state) = level.block_state(&*host, pos) {
            let _ = level.update_neighbors(host, pos, block_state, NeighbourUpdate::Neighbours);
        }
    }
    // Stamp the *first* fire after a counter-set once, with the adjacent lamp's own `lit` state at
    // that instant. Unlike the timer's one-tick pulse, the counter's output is a level latch, but a
    // game-time stamp is still the fail-capable observation the leg asserts (no polling race).
    if fired && !read_flag(&event.entity.nbt, KEY_COUNTER_FIRED_LOCK) {
        write_int(&mut event.entity.nbt, KEY_COUNTER_FIRE_AT, time);
        write_flag(&mut event.entity.nbt, KEY_COUNTER_FIRED_LOCK, true);
        let lit = [
            [pos[0], pos[1], pos[2] - 1],
            [pos[0], pos[1], pos[2] + 1],
            [pos[0] - 1, pos[1], pos[2]],
            [pos[0] + 1, pos[1], pos[2]],
        ]
        .iter()
        .any(|&around| {
            level
                .block_state(&*host, around)
                .and_then(|s| host.block_state_string(s))
                .is_some_and(|name| {
                    name.contains("redstone_lamp")
                        && sensor_state_property(&name, "lit") == Some("true")
                })
        });
        write_flag(&mut event.entity.nbt, KEY_COUNTER_LAMP, lit);
    }
}

/// The counter's one Part: a block entity with a tick, and the two redstone methods that make its
/// cached 15/0 a real vanilla signal (`LogicSupport.getRedstoneOutput`/`isSignalSource`).
struct CounterPart;

#[mod_api::horizon_part]
impl BlockPart for CounterPart {
    fn is_signal_source(&self, _level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let Some(name) = level.state_string(event.state) else {
            return;
        };
        if sensor_state_property(&name, KEY_SIGNAL) == Some("1") {
            event.signal = SENSOR_ON;
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for CounterPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        counter_block_tick(host, event);
    }
}

// ---------------------------------------------------------------------------
// The analog's glue (slice 15) — `AnalogData`, `AnalogTileEntity.checkRedstone`
// ---------------------------------------------------------------------------

/// One f32 under `name` (`Tag::Float` carries the bits), or the artefact's default when absent.
fn read_float_or(nbt: &Compound, name: &str, default: f32) -> f32 {
    match tag(nbt, name) {
        Some(Tag::Float(bits)) => f32::from_bits(*bits),
        _ => default,
    }
}

/// Save an f32 under `name`, replacing any value of another kind.
fn write_float(nbt: &mut Compound, name: &str, value: f32) {
    put(nbt, name, Tag::Float(value.to_bits()));
}

/// `AnalogData` out of the saved compound. A freshly placed block entity has an empty compound,
/// so the artefact's identity `createDefault()` supplies the six GUI fields.
fn analog_data(nbt: &Compound) -> AnalogData {
    let defaults = AnalogData::default();
    AnalogData {
        mul_equal: read_float_or(nbt, KEY_ANALOG_MUL_EQ, defaults.mul_equal),
        mul_less: read_float_or(nbt, KEY_ANALOG_MUL_LESS, defaults.mul_less),
        mul_greater: read_float_or(nbt, KEY_ANALOG_MUL_GREATER, defaults.mul_greater),
        add_equal: read_int_or(nbt, KEY_ANALOG_ADD_EQ, defaults.add_equal),
        add_less: read_int_or(nbt, KEY_ANALOG_ADD_LESS, defaults.add_less),
        add_greater: read_int_or(nbt, KEY_ANALOG_ADD_GREATER, defaults.add_greater),
    }
}

/// Write the six `AnalogData` fields back under their artefact codec names.
fn write_analog(nbt: &mut Compound, data: &AnalogData) {
    write_float(nbt, KEY_ANALOG_MUL_EQ, data.mul_equal);
    write_float(nbt, KEY_ANALOG_MUL_LESS, data.mul_less);
    write_float(nbt, KEY_ANALOG_MUL_GREATER, data.mul_greater);
    write_int(nbt, KEY_ANALOG_ADD_EQ, data.add_equal);
    write_int(nbt, KEY_ANALOG_ADD_LESS, data.add_less);
    write_int(nbt, KEY_ANALOG_ADD_GREATER, data.add_greater);
}

/// Parse the cached `signal` property out of a serialized block state. Unlike the other logic
/// siblings this is a full 0..15 strength, which `BlockPart::block_signal` reports verbatim.
fn analog_signal_from_state(name: &str) -> i32 {
    sensor_state_property(name, KEY_SIGNAL)
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0)
}

/// The strength cached in the game's block state (what the redstone hook reports).
fn analog_cached_signal(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> i32 {
    level
        .block_state(host, pos)
        .and_then(|state| host.block_state_string(state))
        .map_or(0, |name| analog_signal_from_state(&name))
}

/// The direction from each of the three neighbours back into the analog, in the same `[I, A, B]`
/// order as [`analog_neighbours`]. Index 0…3 is north/east/south/west; the opposite side is +2.
fn analog_into_directions(facing: &str) -> [Direction; 3] {
    let index = match facing {
        "east" => 1,
        "south" => 2,
        "west" => 3,
        _ => 0,
    };
    let into = |side: usize| match side % 4 {
        0 => Direction::South,
        1 => Direction::West,
        2 => Direction::North,
        _ => Direction::East,
    };
    [into(index), into(index + 1), into(index + 3)]
}

/// `/rftoolsutility analog <pos> [nonce]`: the harness reads the three input strengths, the chosen
/// branch and the exact 0..15 strength cached in the block state. `changed` is the game time of the
/// last output change and `lamp` is a live read of the adjacent vanilla lamp, so the leg can say
/// "this input produced this strength at this tick" from the reply alone.
#[expect(
    clippy::too_many_arguments,
    reason = "the readout carries the three inputs, the six settings and game-time evidence"
)]
fn analog_line(
    pos: [i32; 3],
    data: &AnalogData,
    input: i32,
    a: i32,
    b: i32,
    output: i32,
    changed: i32,
    facing: &str,
    time: i32,
    lamp: &str,
    nonce: Option<&str>,
) -> String {
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "/rftoolsutility: analog at {pos:?}: input={input} a={a} b={b} branch={} mul={},{},{} add={},{},{} output={output} changed={changed} lamp={lamp} facing={facing} time={time}{suffix}",
        analog_branch(a, b).as_str(),
        data.mul_equal,
        data.mul_less,
        data.mul_greater,
        data.add_equal,
        data.add_less,
        data.add_greater,
    )
}

/// `AnalogTileEntity.checkRedstone`: read the three input-side neighbours' own emitted signals,
/// apply the artefact's branch arithmetic, clamp it to 0..15, mirror the exact strength into the
/// block state and wake the neighbours only when it changes. The neighbours are read
/// **directionally** (`SignalGetter.getSignal`), never with `getBestNeighborSignal`, which would
/// see this block's own output as a phantom input (sequencer, slice 12).
fn analog_block_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let data = analog_data(&event.entity.nbt);
    let Some(level) = ticking_level(&*host) else {
        return;
    };
    let facing =
        read_text(&event.entity.nbt, KEY_ANALOG_FACING).unwrap_or_else(|| "north".to_owned());
    let Some(neighbours) = analog_neighbours(pos, &facing) else {
        return;
    };
    let intos = analog_into_directions(&facing);
    let mut strengths = [0i32; 3];
    for (slot, neighbour) in neighbours.iter().enumerate() {
        strengths[slot] = level.signal(&*host, *neighbour, intos[slot]).unwrap_or(0);
    }
    let [input, a, b] = strengths;
    let output = analog_output(input, a, b, &data);
    write_analog(&mut event.entity.nbt, &data);
    write_text(&mut event.entity.nbt, KEY_ANALOG_FACING, &facing);
    write_int(&mut event.entity.nbt, KEY_ANALOG_INPUT, input);
    write_int(&mut event.entity.nbt, KEY_ANALOG_A, a);
    write_int(&mut event.entity.nbt, KEY_ANALOG_B, b);
    if output != analog_cached_signal(&*host, level, pos) {
        let time = level.game_time(&*host).unwrap_or(0) as i32;
        write_int(&mut event.entity.nbt, KEY_ANALOG_CHANGED_AT, time);
        host.set_block_property(pos, KEY_SIGNAL, &output.to_string());
        if let Some(state) = level.block_state(&*host, pos) {
            let _ = level.update_neighbors(host, pos, state, NeighbourUpdate::Neighbours);
        }
    }
}

/// The analog's one Part: a block entity with a tick, and the two redstone methods that make its
/// cached 0..15 strength a real vanilla signal (`LogicSupport.getRedstoneOutput`/`isSignalSource`).
struct AnalogPart;

#[mod_api::horizon_part]
impl BlockPart for AnalogPart {
    fn is_signal_source(&self, _level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let Some(name) = level.state_string(event.state) else {
            return;
        };
        event.signal = analog_signal_from_state(&name);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for AnalogPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        analog_block_tick(host, event);
    }
}

// ---------------------------------------------------------------------------
// The logic gate's glue (slice 16) — `ThreeLogicTileEntity.checkRedstone`, `ThreeLogicData`
// ---------------------------------------------------------------------------

/// `ThreeLogicData` out of the saved compound. A freshly placed block entity has an empty
/// compound, so the artefact's all-off `createDefault()` supplies the eight GUI cells.
fn logic_table(nbt: &Compound) -> LogicTable {
    LogicTable {
        cells: [
            read_int_or(nbt, KEY_LOGIC_L0, 0),
            read_int_or(nbt, KEY_LOGIC_L1, 0),
            read_int_or(nbt, KEY_LOGIC_L2, 0),
            read_int_or(nbt, KEY_LOGIC_L3, 0),
            read_int_or(nbt, KEY_LOGIC_L4, 0),
            read_int_or(nbt, KEY_LOGIC_L5, 0),
            read_int_or(nbt, KEY_LOGIC_L6, 0),
            read_int_or(nbt, KEY_LOGIC_L7, 0),
        ],
    }
}

/// Write the eight cells back under their artefact codec names (`l0`…`l7`).
fn write_logic_table(nbt: &mut Compound, table: &LogicTable) {
    for (name, cell) in [
        KEY_LOGIC_L0,
        KEY_LOGIC_L1,
        KEY_LOGIC_L2,
        KEY_LOGIC_L3,
        KEY_LOGIC_L4,
        KEY_LOGIC_L5,
        KEY_LOGIC_L6,
        KEY_LOGIC_L7,
    ]
    .into_iter()
    .zip(table.cells)
    {
        write_int(nbt, name, cell);
    }
}

/// The direction from each of the three neighbours back into the logic gate, in the `[I, A, B]`
/// order of [`logic_neighbours`]. Identical to the analog's floor-slab geometry.
fn logic_into_directions(facing: &str) -> [Direction; 3] {
    analog_into_directions(facing)
}

/// `/rftoolsutility logic <pos> [nonce]`: the harness reads the three input bits, the selected
/// table cell and the exact 15/0 strength cached in the block state. `changed` is the game time of
/// the last output change and `lamp` is a live read of the adjacent vanilla lamp, so a leg can say
/// "this input pattern produced this output at this tick" from the reply alone.
#[expect(
    clippy::too_many_arguments,
    reason = "the readout carries the three inputs, the chosen cell and game-time evidence"
)]
fn logic_line(
    pos: [i32; 3],
    index: usize,
    cell: i32,
    output: i32,
    changed: i32,
    facing: &str,
    time: i32,
    lamp: &str,
    nonce: Option<&str>,
) -> String {
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "/rftoolsutility: logic at {pos:?}: mask={index} cell={cell} output={output} changed={changed} lamp={lamp} facing={facing} time={time}{suffix}"
    )
}

/// `ThreeLogicTileEntity.checkRedstone`: read the left, input and right neighbours' own emitted
/// signals (never `getBestNeighborSignal`, which would see this block's own output as a phantom
/// input), build the three-bit index, look up the truth-table cell, and drive 15 for `1`, 0 for
/// `0` or hold the previous strength for `-1`. The cached 15/0 is mirrored into the block state
/// and the neighbours woken only when it changes.
fn logic_block_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let table = logic_table(&event.entity.nbt);
    let Some(level) = ticking_level(&*host) else {
        return;
    };
    let facing =
        read_text(&event.entity.nbt, KEY_LOGIC_FACING).unwrap_or_else(|| "north".to_owned());
    let Some(neighbours) = logic_neighbours(pos, &facing) else {
        return;
    };
    let intos = logic_into_directions(&facing);
    let mut powered = [false; 3];
    for (slot, neighbour) in neighbours.iter().enumerate() {
        powered[slot] = level.signal(&*host, *neighbour, intos[slot]).unwrap_or(0) > 0;
    }
    let inputs = LogicInputs {
        left: powered[1],
        input: powered[0],
        right: powered[2],
    };
    let cell = logic_cell(&table, inputs);
    let output = logic_output(cell, cached_signal(&*host, level, pos));
    write_logic_table(&mut event.entity.nbt, &table);
    write_text(&mut event.entity.nbt, KEY_LOGIC_FACING, &facing);
    write_int(
        &mut event.entity.nbt,
        KEY_LOGIC_INPUT,
        i32::from(powered[0]),
    );
    write_int(&mut event.entity.nbt, KEY_LOGIC_LEFT, i32::from(powered[1]));
    write_int(
        &mut event.entity.nbt,
        KEY_LOGIC_RIGHT,
        i32::from(powered[2]),
    );
    if output != cached_signal(&*host, level, pos) {
        let time = level.game_time(&*host).unwrap_or(0) as i32;
        write_int(&mut event.entity.nbt, KEY_LOGIC_CHANGED_AT, time);
        host.set_block_property(pos, KEY_SIGNAL, if output == SENSOR_ON { "1" } else { "0" });
        if let Some(state) = level.block_state(&*host, pos) {
            let _ = level.update_neighbors(host, pos, state, NeighbourUpdate::Neighbours);
        }
    }
}

/// The logic gate's one Part: a block entity with a tick, and the two redstone methods that make
/// its cached 15/0 a real vanilla signal (`LogicSupport.getRedstoneOutput`/`isSignalSource`).
struct LogicPart;

#[mod_api::horizon_part]
impl BlockPart for LogicPart {
    fn is_signal_source(&self, _level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let Some(name) = level.state_string(event.state) else {
            return;
        };
        if sensor_state_property(&name, KEY_SIGNAL) == Some("1") {
            event.signal = SENSOR_ON;
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for LogicPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        logic_block_tick(host, event);
    }
}

// ---------------------------------------------------------------------------
// The inventory checker's glue (slice 17) — `InvCheckerTileEntity.checkOutput`
// ---------------------------------------------------------------------------

/// `IncCheckerData` out of the saved compound. A freshly placed block entity has an empty
/// compound, so the artefact's `createDefault()` `(1, 0, DMG_IGNORE, null)` supplies the fields.
fn inv_data(nbt: &Compound) -> InvCheckerData {
    InvCheckerData {
        amount: read_int_or(nbt, KEY_INV_AMOUNT, 1),
        slot: read_int_or(nbt, KEY_INV_SLOT, 0),
        use_damage: read_text(nbt, KEY_INV_DAMAGE)
            .and_then(|value| DamageMode::parse(&value))
            .unwrap_or(DamageMode::Ignore),
        tag: read_text(nbt, KEY_INV_TAG).filter(|value| !value.is_empty()),
    }
}

/// Write the four data fields back under their artefact codec names.
fn write_inv_data(nbt: &mut Compound, data: &InvCheckerData) {
    write_int(nbt, KEY_INV_AMOUNT, data.amount);
    write_int(nbt, KEY_INV_SLOT, data.slot);
    write_text(nbt, KEY_INV_DAMAGE, data.use_damage.as_str());
    write_text(nbt, KEY_INV_TAG, data.tag.as_deref().unwrap_or(""));
}

/// The ghost matcher slot's stand-in (the GUI is replaced by `invchecker-set`).
fn inv_matcher(nbt: &Compound) -> Option<CheckStack> {
    let id = read_text(nbt, KEY_INV_MATCH)?;
    (!id.is_empty()).then(|| CheckStack {
        id,
        damage: read_int_or(nbt, KEY_INV_MATCH_DAMAGE, 0) as u32,
        count: 1,
    })
}

fn write_inv_matcher(nbt: &mut Compound, matcher: Option<&CheckStack>) {
    match matcher {
        Some(matcher) => {
            write_text(nbt, KEY_INV_MATCH, &matcher.id);
            write_int(nbt, KEY_INV_MATCH_DAMAGE, matcher.damage as i32);
        }
        None => {
            write_text(nbt, KEY_INV_MATCH, "");
            write_int(nbt, KEY_INV_MATCH_DAMAGE, 0);
        }
    }
}

/// `/rftoolsutility invchecker <pos> [nonce]`: the harness reads the neighbour slot, the
/// configured threshold and matcher, whether `checkOutput` passed, the exact 15/0 strength, and
/// the game time of the last change. `lamp` is a live read of the adjacent vanilla lamp.
#[expect(
    clippy::too_many_arguments,
    reason = "the readout carries the neighbour slot, the matcher, game-time evidence and the lamp"
)]
fn inv_line(
    pos: [i32; 3],
    seen: &str,
    count: i32,
    amount: i32,
    slot: i32,
    damage: &str,
    tag: &str,
    slots: usize,
    matched: bool,
    output: i32,
    changed: i32,
    facing: &str,
    time: i32,
    lamp: &str,
    nonce: Option<&str>,
) -> String {
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "/rftoolsutility: invchecker at {pos:?}: seen={seen} count={count} amount={amount} slot={slot} damage={damage} tag={tag} slots={slots} matched={matched} output={output} changed={changed} facing={facing} time={time} lamp={lamp}{suffix}"
    )
}

/// `InvCheckerTileEntity.tickServer`/`checkOutput`: on the artefact's ten-tick cadence, read the
/// live slots of the input-side neighbour through the game's `ITEMS` capability (no provider of
/// ours needed), apply the matcher and the count/threshold/tag rules, and drive 15 or 0 into the
/// block's `signal` state. Every tick records what it saw so the harness can assert from the reply.
fn inv_block_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let data = inv_data(&event.entity.nbt);
    let matcher = inv_matcher(&event.entity.nbt);
    let facing = read_text(&event.entity.nbt, KEY_INV_FACING).unwrap_or_else(|| "north".to_owned());
    let counter = read_int_or(&event.entity.nbt, KEY_INV_COUNTER, 0);
    let due = invchecker_due(counter);
    write_int(
        &mut event.entity.nbt,
        KEY_INV_COUNTER,
        invchecker_countdown(counter),
    );
    write_inv_data(&mut event.entity.nbt, &data);
    write_text(&mut event.entity.nbt, KEY_INV_FACING, &facing);
    write_inv_matcher(&mut event.entity.nbt, matcher.as_ref());

    let Some(level) = ticking_level(&*host) else {
        return;
    };
    let Some(neighbours) = logic_neighbours(pos, &facing) else {
        return;
    };
    let intos = logic_into_directions(&facing);
    // `getInputSide()` is neighbour I; the side passed to the capability is that neighbour's
    // face back toward the checker, which is the same direction `LevelRef::signal` takes.
    let neighbour = neighbours[0];
    let mut slots: Vec<Option<CheckStack>> = Vec::new();
    if let Some(handler) = level.capability(host, &ITEMS, neighbour, Some(intos[0])) {
        for index in 0..handler.size(host) {
            let stack = handler.resource(host, index).map(|resource| CheckStack {
                id: resource.item().id(&*host),
                damage: resource.as_stack().damage_component().unwrap_or(0),
                count: handler.amount(host, index) as i32,
            });
            slots.push(stack);
        }
    }

    let seen = usize::try_from(data.slot)
        .ok()
        .and_then(|slot| slots.get(slot))
        .and_then(Option::as_ref);
    let (seen_id, seen_count) =
        seen.map_or(("-".to_owned(), 0), |stack| (stack.id.clone(), stack.count));
    let tag_matches = match (data.tag.as_deref(), seen.map(|stack| stack.id.as_str())) {
        (Some(tag), Some(id)) => host
            .registry_entry("minecraft:item", id)
            .and_then(|entry| host.registry_entry_in_tag(&entry, tag))
            .unwrap_or(false),
        _ => false,
    };
    let matched = check_output(&slots, matcher.as_ref(), &data, tag_matches);
    write_text(&mut event.entity.nbt, KEY_INV_SEEN_ID, &seen_id);
    write_int(&mut event.entity.nbt, KEY_INV_SEEN_COUNT, seen_count);
    write_int(&mut event.entity.nbt, KEY_INV_SLOTS, slots.len() as i32);
    write_int(
        &mut event.entity.nbt,
        KEY_INV_TAG_OK,
        i32::from(tag_matches),
    );
    write_int(&mut event.entity.nbt, KEY_INV_MATCHED, i32::from(matched));

    if due {
        let output = invchecker_signal(matched);
        let prior = cached_signal(&*host, level, pos);
        if output != prior {
            write_int(
                &mut event.entity.nbt,
                KEY_INV_CHANGED_AT,
                level.game_time(&*host).unwrap_or(0) as i32,
            );
            host.set_block_property(pos, KEY_SIGNAL, if output == SENSOR_ON { "1" } else { "0" });
            if let Some(state) = level.block_state(&*host, pos) {
                let _ = level.update_neighbors(host, pos, state, NeighbourUpdate::Neighbours);
            }
        }
    }
}

/// The inventory checker's one Part: a block entity with a ten-tick check, and the two redstone
/// methods that make its cached 15/0 a real signal (`LogicSupport.getRedstoneOutput` /
/// `isSignalSource`), identical to its logic siblings.
struct InvCheckerPart;

#[mod_api::horizon_part]
impl BlockPart for InvCheckerPart {
    fn is_signal_source(&self, _level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let Some(name) = level.state_string(event.state) else {
            return;
        };
        if sensor_state_property(&name, KEY_SIGNAL) == Some("1") {
            event.signal = SENSOR_ON;
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for InvCheckerPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        inv_block_tick(host, event);
    }
}

// ---------------------------------------------------------------------------
// The redstone transmitter / receiver glue (slice 18) — `RedstoneChannels` world data,
// the transmitter's input-side write and the receiver's real 0..15 redstone output
// ---------------------------------------------------------------------------

/// Load the world-saved channel table. A missing, unreadable or malformed file is a fresh
/// table (upstream's new-world constructor), never a failed world open — the same shape
/// `solcarrot/src/store.rs` uses for its per-save food history.
fn load_channels(host: &dyn ServerHost) -> RedstoneChannels {
    let Ok(path) = ConfigPath::new(RED_CHANNELS_FILE) else {
        return RedstoneChannels::default();
    };
    match host.world_data_files().read(&path) {
        Ok(bytes) => parse_channels(&String::from_utf8_lossy(&bytes)),
        Err(_) => RedstoneChannels::default(),
    }
}

/// Replace the world-saved channel table. `world_data_files().write` is atomic (a reader never
/// sees half a file) and the save's backup carries it; a refused write (no world any more)
/// loses nothing the transmitter's own `setChanged` did not already put on disk.
fn save_channels(host: &dyn ServerHost, channels: &RedstoneChannels) {
    let Ok(path) = ConfigPath::new(RED_CHANNELS_FILE) else {
        return;
    };
    let _ = host
        .world_data_files()
        .write(&path, format_channels(channels).as_bytes());
}

/// `RedstoneTransmitterTileEntity.update()` from `neighborChanged`: read the input-side
/// neighbour's own emitted strength (`SignalGetter.getSignal`, never `getBestNeighborSignal`,
/// which would see the receiver's own output as a phantom input), compare it with the saved
/// `prevIn`, and on a change write the strength into the world-saved channel table. With channel
/// -1 it does nothing. `prevIn` starts at -1, so the first read always creates the channel.
fn red_transmitter_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let channel = read_int_or(&event.entity.nbt, KEY_RED_CHANNEL, CHANNEL_UNSET);
    let prev_in = read_int_or(&event.entity.nbt, KEY_RED_PREV_IN, CHANNEL_UNSET);
    let facing = read_text(&event.entity.nbt, KEY_RED_FACING).unwrap_or_else(|| "north".to_owned());
    write_text(&mut event.entity.nbt, KEY_RED_FACING, &facing);

    let power = ticking_level(&*host)
        .and_then(|level| {
            let neighbours = logic_neighbours(pos, &facing)?;
            let into = logic_into_directions(&facing)[0];
            level.signal(&*host, neighbours[0], into)
        })
        .unwrap_or(0);
    write_int(&mut event.entity.nbt, KEY_RED_POWER, power);

    let (next_prev, write) = transmitter_update(prev_in, power, channel);
    write_int(&mut event.entity.nbt, KEY_RED_PREV_IN, next_prev);
    if let Some((id, strength)) = write {
        let mut channels = load_channels(&*host);
        channels.set_value(id, strength);
        save_channels(&*host, &channels);
        write_int(&mut event.entity.nbt, KEY_RED_VALUE, strength);
    } else if channel != CHANNEL_UNSET {
        write_int(
            &mut event.entity.nbt,
            KEY_RED_VALUE,
            load_channels(&*host).value(channel).unwrap_or(0),
        );
    }
}

/// `RedstoneReceiverTileEntity.tickServer()`/`checkOutput()`: read the channel's strength from
/// the world-saved table, apply the digital 15/0 or analog 0..15 mapping, mirror the exact
/// strength into the block state (so `BlockPart::block_signal` reports a real vanilla signal),
/// and wake the neighbours on a change. `rs` is saved as upstream's `saveAdditional` does.
fn red_receiver_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let channel = read_int_or(&event.entity.nbt, KEY_RED_CHANNEL, CHANNEL_UNSET);
    let analog = read_flag(&event.entity.nbt, KEY_RED_ANALOG);
    let facing = read_text(&event.entity.nbt, KEY_RED_FACING).unwrap_or_else(|| "north".to_owned());
    let channels = load_channels(&*host);
    let value = channels.value(channel);
    let output = receiver_output(channel, value, analog);
    write_text(&mut event.entity.nbt, KEY_RED_FACING, &facing);
    write_int(&mut event.entity.nbt, KEY_RED_VALUE, value.unwrap_or(0));

    let Some(level) = ticking_level(&*host) else {
        return;
    };
    let prior = analog_cached_signal(&*host, level, pos);
    if output != prior {
        write_int(
            &mut event.entity.nbt,
            KEY_RED_CHANGED_AT,
            level.game_time(&*host).unwrap_or(0) as i32,
        );
        host.set_block_property(pos, KEY_SIGNAL, &output.to_string());
        if let Some(state) = level.block_state(&*host, pos) {
            let _ = level.update_neighbors(host, pos, state, NeighbourUpdate::Neighbours);
        }
    }
}

/// Slice 63: the channel a stack's `redstonechannel_data` component carries
/// (`RedstoneChannelData.channel`), upstream's `-1` default when absent.
fn channel_data_of(stack: &ItemStack) -> i32 {
    let Some(patch) = stack.components().map(|components| components.as_nbt()) else {
        return CHANNEL_UNSET;
    };
    match tag(patch, RED_CHANNEL_COMPONENT) {
        Some(Tag::Compound(body)) => read_int_or(body, KEY_RED_CHANNEL, CHANNEL_UNSET),
        _ => CHANNEL_UNSET,
    }
}

/// Write the channel as the `redstonechannel_data` component patch (`stack.set(...)` upstream).
fn write_channel_data(stack: &mut ItemStack, channel: i32) {
    let mut body = Compound::new();
    write_int(&mut body, KEY_RED_CHANNEL, channel);
    let mut patch = Compound::new();
    put(&mut patch, RED_CHANNEL_COMPONENT, Tag::Compound(body));
    let _ = stack.apply_components(&patch);
}

/// The channel set an information stack's `redstone_information_data` component carries
/// (`RedstoneInformationData`), empty when absent - upstream's `DEFAULT`.
fn information_of(stack: &ItemStack) -> InformationData {
    let mut data = InformationData::default();
    let Some(patch) = stack.components().map(|components| components.as_nbt()) else {
        return data;
    };
    let Some(Tag::Compound(body)) = tag(patch, RED_INFO_COMPONENT) else {
        return data;
    };
    if let Some(Tag::List(channels)) = tag(body, KEY_RED_CHANNELS) {
        for channel in channels {
            if let Tag::Int(channel) = channel {
                data.channels.insert(*channel);
            }
        }
    }
    data
}

/// Write the channel set as the `redstone_information_data` component patch, the sorted list
/// `RedstoneInformationData.CODEC` writes.
fn write_information(stack: &mut ItemStack, data: &InformationData) {
    let mut body = Compound::new();
    let channels: Vec<Tag> = data
        .channels
        .iter()
        .map(|channel| Tag::Int(*channel))
        .collect();
    put(&mut body, KEY_RED_CHANNELS, Tag::List(channels));
    let mut patch = Compound::new();
    put(&mut patch, RED_INFO_COMPONENT, Tag::Compound(body));
    let _ = stack.apply_components(&patch);
}

/// Slice 64: the held button module's own data (`MODULE_BUTTON_DATA` body), `ButtonScreenModule.
/// DEFAULT` when the stack carries none. Only the fields the port models are read back.
fn button_module_of(stack: &ItemStack) -> ScreenModule {
    let Some(patch) = stack.components().map(|components| components.as_nbt()) else {
        return ScreenModule::button();
    };
    match tag(patch, BUTTON_COMPONENT) {
        Some(Tag::Compound(body)) => button_module_from(body),
        _ => ScreenModule::button(),
    }
}

/// Slice 64: one `module_button_data` body as the module data it encodes.
fn button_module_from(body: &Compound) -> ScreenModule {
    ScreenModule {
        channel: read_int_or(body, KEY_RED_CHANNEL, CHANNEL_UNSET),
        toggle: read_flag(body, "toggle"),
        line: read_text(body, "line").unwrap_or_default(),
        ..ScreenModule::button()
    }
}

/// Slice 64: the module data as a `module_button_data` body.
fn button_module_body(module: &ScreenModule) -> Compound {
    let mut body = Compound::new();
    write_int(&mut body, KEY_RED_CHANNEL, module.channel);
    write_flag(&mut body, "toggle", module.toggle);
    write_text(&mut body, "line", &module.line);
    body
}

/// Slice 64: write the button module's data as the `module_button_data` component patch
/// (`stack.set(ScreenModule.MODULE_BUTTON_DATA, data)` upstream), the fields the port models.
fn write_button_module(stack: &mut ItemStack, module: &ScreenModule) {
    let mut patch = Compound::new();
    put(
        &mut patch,
        BUTTON_COMPONENT,
        Tag::Compound(button_module_body(module)),
    );
    let _ = stack.apply_components(&patch);
}

/// The held item's arm of `RedstoneChannelBlock.isRedstoneChannelItem` (all three arms).
fn channel_item_kind(held: &str) -> ChannelItemKind {
    if held == RED_INFO {
        ChannelItemKind::Information
    } else if held == RED_RECEIVER || held == RED_TRANSMITTER {
        ChannelItemKind::ChannelBlock
    } else if held == BUTTON_MODULE {
        ChannelItemKind::Button
    } else {
        ChannelItemKind::Other
    }
}

/// Allocate the next channel id from the world table (`RedstoneChannels.newChannel()` + save),
/// as upstream's `getChannel(true)` does for an unset block or item.
fn allocate_channel(host: &mut dyn ServerHost) -> i32 {
    let mut channels = load_channels(&*host);
    let channel = channels.new_channel();
    save_channels(&*host, &channels);
    channel
}

/// `RedstoneChannelBlock.useItemOn:66-127` on the port's two channel blocks: the held item's
/// arm decides, the block's stored channel is the source or the target, and every write to the
/// **hand** goes through the deferred queue (a write inside the click's transaction is undone);
/// the block entity's own channel is written directly, which survives the click.
fn channel_block_click(
    host: &mut dyn ServerHost,
    event: &mut UseItemOnEvent<'_>,
) -> Option<InteractionResult> {
    let click = event.click;
    let stack = click.stack?;
    let held = stack.item().id(&*host);
    let kind = channel_item_kind(&held);
    if kind == ChannelItemKind::Other {
        return None;
    }
    let player = host.player(click.player)?;
    let level = player.level(&*host)?;
    let entity = machine_at(&*host, level, click.pos, RED_RECEIVER)
        .or_else(|| machine_at(&*host, level, click.pos, RED_TRANSMITTER))?;
    let mut nbt = entity.data(&*host)?;
    let block_channel = read_int_or(&nbt, KEY_RED_CHANNEL, CHANNEL_UNSET);
    let module = button_module_of(stack);
    let item_channel = if kind == ChannelItemKind::Button {
        module.channel
    } else {
        channel_data_of(stack)
    };
    let information = information_of(stack);
    let sneaking = player
        .entity()
        .is_shift_key_down(&*host)
        .unwrap_or_default();
    if kind == ChannelItemKind::Button && sneaking {
        // `ButtonModuleItem.doesSneakBypassUse` is not modelled at this pin: a
        // sneaking use skips the block hook and runs the item's `use_on`, where
        // [`button_module_sneak_set`] runs the same arm.
        return None;
    }
    match channel_click(kind, sneaking, block_channel, item_channel, &information) {
        ChannelClick::Ignored => None,
        ChannelClick::InfoAdded(channel) => {
            let mut next = stack.clone();
            let mut data = information;
            let added = data.add_channel(channel);
            debug_assert!(
                added,
                "the click said added for a channel already in the set"
            );
            write_information(&mut next, &data);
            queue_porter_stack(host, player, click.hand, stack.clone(), next);
            feedback(host, &format!("Added channel {channel}!"));
            Some(InteractionResult::Success)
        }
        ChannelClick::InfoAlready(channel) => {
            feedback(host, &format!("Channel {channel} was already added!"));
            Some(InteractionResult::Success)
        }
        ChannelClick::InfoNoChannel => {
            feedback(host, "Block has no channel yet!");
            Some(InteractionResult::Success)
        }
        ChannelClick::CopyToItem(channel) => {
            let channel = if channel == CHANNEL_UNSET {
                let channel = allocate_channel(host);
                write_int(&mut nbt, KEY_RED_CHANNEL, channel);
                let _ = entity.replace_data(host, nbt);
                channel
            } else {
                channel
            };
            write_click_channel(host, player, click.hand, stack, kind, &module, channel);
            feedback(host, &format!("Channel set to {channel}!"));
            Some(InteractionResult::Success)
        }
        ChannelClick::SetBlock(channel) => {
            // Upstream writes the item only in the allocation branch (`if (channel == -1)`);
            // a set item leaves the block's channel as the only write.
            let channel = if channel == CHANNEL_UNSET {
                let channel = allocate_channel(host);
                write_click_channel(host, player, click.hand, stack, kind, &module, channel);
                channel
            } else {
                channel
            };
            write_int(&mut nbt, KEY_RED_CHANNEL, channel);
            let _ = entity.replace_data(host, nbt);
            feedback(host, &format!("Channel set to {channel}!"));
            Some(InteractionResult::Success)
        }
    }
}

/// Slice 64: write the channel onto the held item's own component - the button module's
/// `module_button_data` (`ButtonScreenModule.withChannel`, keeping its toggle and label), or
/// the channel block item's `redstonechannel_data`. The hand write is deferred like every
/// other click write (a write inside the click's transaction is undone).
fn write_click_channel(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    hand: Hand,
    stack: &ItemStack,
    kind: ChannelItemKind,
    module: &ScreenModule,
    channel: i32,
) {
    let mut next = stack.clone();
    match kind {
        ChannelItemKind::Button => {
            let module = module.with_channel(channel);
            write_button_module(&mut next, &module);
        }
        _ => write_channel_data(&mut next, channel),
    }
    queue_porter_stack(host, player, hand, stack.clone(), next);
}

/// Slice 64: the button module's sneaking arm (`RedstoneChannelBlock.useItemOn:96-104`), on the
/// item's `use_on` because a sneaking use skips the block hook at this pin (the same route the
/// channel block items' sneak click takes). Sets the clicked receiver's/transmitter's channel
/// from the module, allocating one from the table when the module has none.
fn button_module_sneak_set(
    host: &mut dyn ServerHost,
    event: &mut UseOnEvent<'_>,
) -> Option<InteractionResult> {
    let player = host.player(event.player)?;
    if !player
        .entity()
        .is_shift_key_down(&*host)
        .unwrap_or_default()
    {
        return None;
    }
    if event.stack.item().id(&*host) != BUTTON_MODULE {
        return None;
    }
    let level = player.level(&*host)?;
    let entity = machine_at(&*host, level, event.pos, RED_RECEIVER)
        .or_else(|| machine_at(&*host, level, event.pos, RED_TRANSMITTER))?;
    let mut nbt = entity.data(&*host)?;
    let module = button_module_of(event.stack);
    let ChannelClick::SetBlock(channel) = channel_click(
        ChannelItemKind::Button,
        true,
        read_int_or(&nbt, KEY_RED_CHANNEL, CHANNEL_UNSET),
        module.channel,
        &InformationData::default(),
    ) else {
        return None;
    };
    let channel = if channel == CHANNEL_UNSET {
        let channel = allocate_channel(host);
        write_click_channel(
            host,
            player,
            event.hand,
            event.stack,
            ChannelItemKind::Button,
            &module,
            channel,
        );
        channel
    } else {
        channel
    };
    write_int(&mut nbt, KEY_RED_CHANNEL, channel);
    let _ = entity.replace_data(host, nbt);
    feedback(host, &format!("Channel set to {channel}!"));
    Some(InteractionResult::Success)
}

/// Slice 63: `applyImplicitComponents` - a channel block placed from an item carrying
/// `redstonechannel_data` takes that channel.
fn channel_block_placed(
    host: &mut dyn ServerHost,
    event: &mut OnBlockPlacedByEvent<'_>,
    block: &str,
) {
    let channel = channel_data_of(event.stack);
    if channel == CHANNEL_UNSET {
        return;
    }
    let Some(player) = event.placer else {
        return;
    };
    let Some(level) = player.level(&*host) else {
        return;
    };
    let Some(entity) = machine_at(&*host, level, event.pos, block) else {
        return;
    };
    let Some(mut nbt) = entity.data(&*host) else {
        return;
    };
    write_int(&mut nbt, KEY_RED_CHANNEL, channel);
    let _ = entity.replace_data(host, nbt);
}

/// The transmitter's Part: a block entity with a server tick. It is a redstone sink — no
/// `is_signal_source` and no `block_signal`, unlike its receiver and the other logic siblings.
struct RedTransmitterPart;

#[mod_api::horizon_part]
impl BlockPart for RedTransmitterPart {
    /// Slice 63: the channel click upstream puts on `RedstoneChannelBlock`, which the
    /// transmitter block extends.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        channel_block_click(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for RedTransmitterPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        red_transmitter_tick(host, event);
    }
}

/// The receiver's one Part: the two redstone methods that make its cached 0..15 a real signal
/// (`LogicSupport.getRedstoneOutput`/`isSignalSource`), and its server tick. The exact strength
/// is read from the block state as the analog's is (`analog_signal_from_state`).
struct RedReceiverPart;

#[mod_api::horizon_part]
impl BlockPart for RedReceiverPart {
    fn is_signal_source(&self, _level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let Some(name) = level.state_string(event.state) else {
            return;
        };
        event.signal = analog_signal_from_state(&name);
    }

    /// Slice 63: the channel click `RedstoneChannelBlock.useItemOn` runs on the receiver.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        channel_block_click(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for RedReceiverPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        red_receiver_tick(host, event);
    }
}

/// Slice 63: upstream's sneak branch of the channel click (`RedstoneChannelBlock.useItemOn:109-120`)
/// reached through the item's `useOn`. At this pin the block's `use_item_on` is not dispatched
/// while a block item is held and the player sneaks (upstream's own `@todo 1.15` comment admits
/// the same), so placement would win and set nothing. The item part runs before placement and
/// consumes the click instead - a fixed upstream defect, recorded in `notes.md`.
fn channel_block_sneak_set(
    host: &mut dyn ServerHost,
    event: &mut UseOnEvent<'_>,
) -> Option<InteractionResult> {
    let player = host.player(event.player)?;
    if !player
        .entity()
        .is_shift_key_down(&*host)
        .unwrap_or_default()
    {
        return None;
    }
    let level = player.level(&*host)?;
    let entity = machine_at(&*host, level, event.pos, RED_RECEIVER)
        .or_else(|| machine_at(&*host, level, event.pos, RED_TRANSMITTER))?;
    let mut nbt = entity.data(&*host)?;
    let item_channel = channel_data_of(event.stack);
    // Upstream writes the item only in the allocation branch (`if (channel == -1)`).
    let channel = if item_channel == CHANNEL_UNSET {
        let channel = allocate_channel(host);
        let mut next = event.stack.clone();
        write_channel_data(&mut next, channel);
        queue_porter_stack(host, player, event.hand, event.stack.clone(), next);
        channel
    } else {
        item_channel
    };
    write_int(&mut nbt, KEY_RED_CHANNEL, channel);
    let _ = entity.replace_data(host, nbt);
    feedback(host, &format!("Channel set to {channel}!"));
    Some(InteractionResult::Success)
}

/// Slice 63: the channel blocks' item parts - `applyImplicitComponents` on placement
/// (`BlockItemExtension.onBlockPlacedBy`): a placed channel block takes the channel its item
/// carries; and the sneak click the block hook cannot see. One part per item kind, as the
/// tank's item part is separate from its block part.
struct RedTxItemPart;

#[mod_api::horizon_part]
impl ItemPart for RedTxItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        channel_block_placed(host, event, RED_TRANSMITTER);
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        channel_block_sneak_set(host, event)
    }
}

struct RedRxItemPart;

#[mod_api::horizon_part]
impl ItemPart for RedRxItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        channel_block_placed(host, event, RED_RECEIVER);
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        channel_block_sneak_set(host, event)
    }
}

/// Slice 64: the button module item's sneaking arm. It has no placement or implicit-component
/// half (it is not a block item); only the sneak click, which the block hook does not see.
struct ButtonModuleItemPart;

#[mod_api::horizon_part]
impl ItemPart for ButtonModuleItemPart {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        button_module_sneak_set(host, event)
    }
}

// ---------------------------------------------------------------------------
// The wire's glue (slice 19) — `WireTileEntity.getRedstoneOutput`/`checkRedstone`
// ---------------------------------------------------------------------------

/// Translate the SDK's `BlockSignalEvent.face` into the Java `getRedstoneOutput` `side` argument.
/// The two are opposites: the SDK's face is the side of this block facing the consumer asking for
/// power, while vanilla's `getSignal` direction is the side facing away from it ("directions in
/// redstone signal related methods are backwards"). McJtyLib's `getRedstoneOutput` returns power
/// when `side == getInputSide()` — i.e. it emits toward `inputSide.getOpposite()`, the downstream
/// neighbour. Expressed in SDK faces that is `face == inputSide.getOpposite()`, which is what the
/// pure [`runtime::wire_output`] rule is ultimately asked. `Down`/`Up` are never a wire input side
/// (the jar only writes the four horizontal `logic_facing` values), so they emit nothing.
fn wire_java_side(face: Direction) -> &'static str {
    match face {
        Direction::North => "south",
        Direction::South => "north",
        Direction::West => "east",
        Direction::East => "west",
        Direction::Down => "up",
        Direction::Up => "down",
    }
}

/// The direction to hand `LevelRef::signal` when reading the wire's input-side neighbour. The
/// hook's `face` is consumer-facing ("the side that touches the block reading it"), but
/// `getSignal`'s direction is the backwards one, so the two are opposites: a north input side is
/// read with `Direction::North`, which dispatches the neighbour's hook with `face = South`.
fn wire_read_direction(facing: &str) -> Direction {
    match facing {
        "north" => Direction::North,
        "south" => Direction::South,
        "east" => Direction::East,
        "west" => Direction::West,
        _ => Direction::North,
    }
}

/// `WireTileEntity.checkRedstone`: read the input-side neighbour's own emitted strength
/// (`SignalGetter.getSignal`, never `getBestNeighborSignal`, which would see this wire's own output
/// as a phantom input), cache the exact 0..15 in the `signal` block state, and wake the neighbours
/// so the wire on the output side and a lamp at the far end re-read it. The input side is mirrored
/// into a second state property because `block_signal` receives state, not block-entity data.
fn wire_block_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let facing =
        read_text(&event.entity.nbt, KEY_WIRE_FACING).unwrap_or_else(|| "north".to_owned());
    write_text(&mut event.entity.nbt, KEY_WIRE_FACING, &facing);
    let Some(level) = ticking_level(&*host) else {
        return;
    };
    let into = wire_read_direction(&facing);
    let input = wire_source(pos, &facing)
        .and_then(|source| level.signal(&*host, source, into))
        .unwrap_or(0);
    let power = wire_output(input, &facing, &facing);
    write_int(&mut event.entity.nbt, KEY_WIRE_POWER, power);
    // The artefact's `loopDetector` is 0 outside its own synchronous nudge; the SDK schedules
    // neighbour updates instead, so the guard is always satisfied here. Its decision is kept as
    // an observation the harness readout can assert.
    write_flag(
        &mut event.entity.nbt,
        KEY_WIRE_PROPAGATE,
        wire_loop_allows(0),
    );
    let prior = analog_cached_signal(&*host, level, pos);
    let state_facing = level
        .block_state(&*host, pos)
        .and_then(|state| host.block_state_string(state))
        .and_then(|name| sensor_state_property(&name, WIRE_STATE_FACING).map(str::to_owned));
    if power != prior || state_facing.as_deref() != Some(facing.as_str()) {
        write_int(
            &mut event.entity.nbt,
            KEY_WIRE_CHANGED_AT,
            level.game_time(&*host).unwrap_or(0) as i32,
        );
        host.set_block_property(pos, KEY_SIGNAL, &power.to_string());
        host.set_block_property(pos, WIRE_STATE_FACING, &facing);
        if let Some(state) = level.block_state(&*host, pos) {
            // `Neighbours` includes `input_side.getOpposite()`, the output side `checkRedstone`
            // nudges explicitly; waking all six is the SDK's equivalent of that call.
            let _ = level.update_neighbors(host, pos, state, NeighbourUpdate::Neighbours);
        }
    }
}

/// The wire's one Part: a block entity with a server tick, and the two redstone methods that make
/// its cached strength a real vanilla signal only on the input side
/// (`WireTileEntity.getRedstoneOutput`/`LogicSupport.isSignalSource`).
struct WirePart;

#[mod_api::horizon_part]
impl BlockPart for WirePart {
    fn is_signal_source(&self, _level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let Some(name) = level.state_string(event.state) else {
            return;
        };
        let power = analog_signal_from_state(&name);
        let input_side = sensor_state_property(&name, WIRE_STATE_FACING).unwrap_or("north");
        event.signal = wire_output(power, wire_java_side(event.face), input_side);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for WirePart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        wire_block_tick(host, event);
    }
}

/// `/rftoolsutility wire <pos> [nonce]`: the wire's parsed input, cached strength, the exact
/// side it emits on (`forward`, the neighbour `checkRedstone` nudges), the game time of the last
/// change and the adjacent lamp's live state. Every field comes from the game, never wall time.
#[expect(
    clippy::too_many_arguments,
    reason = "the readout carries the parsed strength, forward side and game-time evidence"
)]
fn wire_line(
    pos: [i32; 3],
    input: i32,
    power: i32,
    changed: i32,
    forward: Option<[i32; 3]>,
    lamp: &str,
    facing: &str,
    time: i64,
    nonce: Option<&str>,
) -> String {
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    let forward = forward.map_or_else(|| "-".to_owned(), |pos| format!("{pos:?}"));
    format!(
        "/rftoolsutility: wire at {pos:?}: input={input} power={power} output={power} changed={changed} forward={forward} lamp={lamp} facing={facing} time={time}{suffix}"
    )
}

/// `/rftoolsutility redstone <pos> [nonce]`: a parsed readout of either machine. The
/// transmitter prints its input power, saved `prevIn` and the channel's table value; the
/// receiver prints its channel, analog mode, table value, emitted strength, the lamp's live
/// state and the game time of the last change. Every field comes from the game, never wall time.
#[expect(
    clippy::too_many_arguments,
    reason = "the readout carries the parsed channel/power/value/strength and game-time evidence"
)]
fn red_line(
    pos: [i32; 3],
    role: &str,
    channel: i32,
    detail: String,
    facing: &str,
    time: i64,
    lamp: &str,
    nonce: Option<&str>,
) -> String {
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "/rftoolsutility: redstone {role} at {pos:?}: channel={channel} {detail} lamp={lamp} facing={facing} time={time}{suffix}"
    )
}

/// Whether a vanilla lamp around `pos` is lit, read from the game's own block state.
fn red_lamp(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    [
        [pos[0], pos[1], pos[2] - 1],
        [pos[0], pos[1], pos[2] + 1],
        [pos[0] - 1, pos[1], pos[2]],
        [pos[0] + 1, pos[1], pos[2]],
    ]
    .iter()
    .any(|&around| {
        level
            .block_state(host, around)
            .and_then(|state| host.block_state_string(state))
            .is_some_and(|name| {
                name.contains("redstone_lamp")
                    && sensor_state_property(&name, "lit") == Some("true")
            })
    })
}

/// `/rftoolsutility analyzer <pos> [nonce]`: the harness's readout of the passive analyzer block.
/// It finds the adjacent dialed transmitter and prints the receiver-check status the transmitter
/// keeps (`green=ok` → 15, `yellow=unknown` → 7, `red=warn` → 0). The artefact has no redstone
/// emitter here, so this is the harness's own signal, not a vanilla `ctl block` power level.
fn analyzer_readout(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    nonce: Option<&str>,
) -> String {
    if level
        .block(host, pos)
        .is_none_or(|b| b.id(host) != ANALYZER)
    {
        return format!("/rftoolsutility: no destination analyzer at {pos:?}.");
    }
    let around = [
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ];
    let tx = around.iter().find_map(|off| {
        let at = [pos[0] + off[0], pos[1] + off[1], pos[2] + off[2]];
        transmitter_at(host, level, at)
    });
    let Some(entity) = tx else {
        return format!("/rftoolsutility: no transmitter adjacent to the analyzer at {pos:?}.");
    };
    let Some(data) = entity.data(host) else {
        return format!("/rftoolsutility: no transmitter adjacent to the analyzer at {pos:?}.");
    };
    let status = read_text(&data, KEY_STATUS).unwrap_or_else(|| "none".to_owned());
    let dial = match (
        read_text(&data, KEY_DIAL_DIM),
        read_pos(&data, KEY_DIAL_POS),
    ) {
        (Some(dim), Some(dest)) => format!("{dim}@{dest:?}"),
        _ => "none".to_owned(),
    };
    analyzer_line(pos, &status, &dial, nonce)
}

/// `/rftoolsutility dial <pos> <dim> <x> <y> <z>`: what the dialing device writes into the
/// transmitter's `MatterTransmitterData.destination` (the GUI's job upstream; this port has no
/// GUI). A dimension of `none` - or the `minecraft:none` an `id` argument parses it to - clears
/// the dial.
fn dial_transmitter(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    dim: &str,
    dest: [i32; 3],
) -> String {
    let Some(entity) = transmitter_at(&*host, level, pos) else {
        return "/rftoolsutility: no matter transmitter there.".to_owned();
    };
    let Some(mut data) = entity.data(&*host) else {
        return "/rftoolsutility: no matter transmitter there.".to_owned();
    };
    if dim == "none" || dim == "minecraft:none" {
        remove(&mut data, KEY_DIAL_DIM);
        remove(&mut data, KEY_DIAL_POS);
        clear_teleport(&mut data, 0);
    } else {
        // Upstream resolves a GlobalPos: the destination dimension must be a loaded level.
        if level_of(&*host, dim).is_none() {
            return format!("/rftoolsutility: unknown destination dimension {dim}.");
        }
        write_text(&mut data, KEY_DIAL_DIM, dim);
        write_pos(&mut data, KEY_DIAL_POS, dest);
        clear_teleport(&mut data, 0);
    }
    if entity.replace_data(host, data).is_err() {
        return "/rftoolsutility: no matter transmitter there.".to_owned();
    }
    format!("/rftoolsutility: the transmitter at {pos:?} is dialed to {dim}@{dest:?}.")
}

/// One server tick of the matter transmitter (`MatterTransmitterTileEntity.tickServer`): while
/// dialed, a player standing in the beam is found, charged per tick, and finally moved to the
/// dialed dimension and coordinate. A lost player, a moved player or a power failure interrupts
/// the teleport with a cooldown; everything is paid only when the tick succeeds.
fn transmitter_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let Some(level) = ticking_level(&*host) else {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    };
    let nbt = &mut event.entity.nbt;
    let (Some(dim), Some(dest)) = (read_text(nbt, KEY_DIAL_DIM), read_pos(nbt, KEY_DIAL_POS))
    else {
        remove(nbt, KEY_STATUS);
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    };
    // Slice 10: an adjacent destination analyzer lets a dialed transmitter check its receiver's
    // status every 20 ticks (upstream's `checkReceiverStatusCounter`). Without one upstream forces
    // STATUS_OK — no red beam — so a removed analyzer clears the checked state.
    let analyzer = analyzer_adjacent(&*host, level, pos);
    if analyzer && level.game_time(&*host).is_some_and(analyzer_due) {
        write_text(
            nbt,
            KEY_STATUS,
            check_receiver_status(&*host, &dim, dest).as_str(),
        );
    } else if !analyzer && read_text(nbt, KEY_STATUS).is_some() {
        write_text(nbt, KEY_STATUS, "ok");
    }
    let cooldown = read_int(nbt, KEY_COOLDOWN);
    if cooldown > 0 {
        write_int(nbt, KEY_COOLDOWN, cooldown - 1);
        return;
    }

    if let Some(uuid_text) = read_text(nbt, KEY_TP_PLAYER) {
        let Ok(uuid) = uuid_text.parse::<u128>() else {
            clear_teleport(nbt, 80);
            return;
        };
        let Some(player) = host.player(uuid) else {
            clear_teleport(nbt, 80);
            return;
        };
        let in_beam_now = player
            .entity()
            .position(&*host)
            .is_some_and(|feet| in_beam(pos, feet));
        if !in_beam_now {
            // `isPlayerOutsideBeam`: leaving the beam interrupts the teleport.
            clear_teleport(nbt, 80);
            return;
        }
        let energy = read_int(nbt, KEY_ENERGY).clamp(0, TRANSMITTER_CAPACITY);
        let fee = read_int(nbt, KEY_RFPT).clamp(RF_PER_TICK, i32::MAX);
        let Some(left) = (energy >= fee).then_some(energy - fee) else {
            // `handleEnergyShortage`: a bad tick; too many interrupt.
            let bad = read_int(nbt, KEY_BAD).saturating_add(1);
            let total = read_int(nbt, KEY_TOTAL).max(1);
            write_int(nbt, KEY_BAD, bad);
            if bad * 2 > total {
                clear_teleport(nbt, 200);
            }
            return;
        };
        write_int(nbt, KEY_ENERGY, left);
        write_int(nbt, KEY_GOOD, read_int(nbt, KEY_GOOD).saturating_add(1));
        let timer = read_int(nbt, KEY_TP_TIMER) - 1;
        if timer > 0 {
            write_int(nbt, KEY_TP_TIMER, timer);
            return;
        }
        // `performTeleport`: move the player to the dialed coordinate. A cross-dimension move
        // uses `Entity.teleport` (the SDK's `teleport_to_level`), the same-level one `teleportTo`.
        let player_entity = player.entity();
        let target = [
            f64::from(dest[0]) + 0.5,
            f64::from(dest[1]) + 1.0,
            f64::from(dest[2]) + 0.5,
        ];
        let moved = player_entity.teleport_to_level(host, &dim, target, None);
        // A booster plus 20,000 FE mitigates an unpowered receiver (upstream's `boosted` flag).
        if booster_adjacent(&*host, level, pos) && read_int(nbt, KEY_ENERGY) >= BOOST_RF {
            write_int(nbt, KEY_ENERGY, read_int(nbt, KEY_ENERGY) - BOOST_RF);
        }
        let _ = moved;
        clear_teleport(nbt, 80);
        // A once dial is spent by the teleport it performed (`MatterTransmitterTileEntity`).
        if read_int(nbt, KEY_ONCE) > 0 {
            remove(nbt, KEY_DIAL_DIM);
            remove(nbt, KEY_DIAL_POS);
            remove(nbt, KEY_ONCE);
        }
        return;
    }

    // No player in transit: look for one standing in the beam above this transmitter.
    let Some(players) = level.online_players(&*host) else {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    };
    for player in players {
        let Some(feet) = player.entity().position(&*host) else {
            continue;
        };
        if !in_beam(pos, feet) {
            continue;
        }
        let same_dim = player
            .dimension(&*host)
            .is_some_and(|found| found.to_string() == dim);
        let cost = start_cost(pos, dest, same_dim);
        let time = start_time(pos, dest, same_dim).max(1);
        let energy = read_int(nbt, KEY_ENERGY).clamp(0, TRANSMITTER_CAPACITY);
        if energy < cost {
            // `startTeleportation`: not enough power to begin.
            write_int(nbt, KEY_COOLDOWN, 80);
            return;
        }
        // Upstream amortizes the start cost into the per-tick fee (`rfPerTick`).
        let fee = (cost + RF_PER_TICK * (time + 1)) / (time + 1);
        write_text(nbt, KEY_TP_PLAYER, &player.uuid().to_string());
        write_int(nbt, KEY_TP_TIMER, time);
        write_int(nbt, KEY_TOTAL, time);
        write_int(nbt, KEY_GOOD, 0);
        write_int(nbt, KEY_BAD, 0);
        write_int(nbt, KEY_RFPT, fee);
        return;
    }
}

/// The transmitter's energy domain (`GenericEnergyStorage(this, true, 200,000, 1,000)`): a fill
/// only, on every face.
fn transmitter_energy() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: TRANSMITTER_CAPACITY,
        max_insert: TRANSMITTER_RECEIVE,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The receiver's energy domain (`GenericEnergyStorage(this, true, 100,000, 500)`): a fill only.
fn receiver_energy() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: RECEIVER_CAPACITY,
        max_insert: RECEIVER_RECEIVE,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The transmitter's block entity and its server tick.
struct TransmitterPart;

#[mod_api::horizon_part]
impl BlockPart for TransmitterPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for TransmitterPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        transmitter_tick(host, event);
    }
}

/// The receiver's block entity: it registers itself as a destination on its first tick
/// (`MatterReceiverTileEntity.tickServer`), which for this port is its readiness the harness reads.
struct ReceiverPart;

#[mod_api::horizon_part]
impl BlockPart for ReceiverPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ReceiverPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        receiver_tick(host, event);
    }
}

// ---------------------------------------------------------------------------
// The dialing family (slice 68): the destination table, the dialing device and the
// simple dialer
// ---------------------------------------------------------------------------

/// `MatterReceiverTileEntity.tickServer`: a receiver registers itself in the save's
/// destination table (keeping the id it carries) the first time it ticks and after a move,
/// and the tick writes nothing once it is registered.
fn receiver_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let Some(level) = ticking_level(&*host) else {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    };
    let Some(dimension) = level.dimension().id(&*host) else {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    };
    let pos = event.pos;
    let destination = Destination { dimension, pos };
    let stored_id = read_int_or(&event.entity.nbt, KEY_RECEIVER_ID, -1);
    let mut table = load_destinations(&*host);
    let Some(id) = receiver_registration(&mut table, &destination, stored_id) else {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    };
    save_destinations(&*host, &table);
    write_int(&mut event.entity.nbt, KEY_RECEIVER_ID, id);
    write_pos(&mut event.entity.nbt, KEY_RECEIVER_CACHED, pos);
    *event.reply = BlockEntityTickReply::Changed;
}

/// Load the save's destination table (`TPDestinations` world data). A missing or
/// unreadable file is an empty table, never a failed world open (the channel table's shape).
fn load_destinations(host: &dyn ServerHost) -> DestinationTable {
    let Ok(path) = ConfigPath::new(DESTINATIONS_FILE) else {
        return DestinationTable::default();
    };
    match host.world_data_files().read(&path) {
        Ok(bytes) => DestinationTable::parse(&String::from_utf8_lossy(&bytes)),
        Err(_) => DestinationTable::default(),
    }
}

/// Replace the save's destination table; the write is atomic and the save's backup carries it.
fn save_destinations(host: &dyn ServerHost, table: &DestinationTable) {
    let Ok(path) = ConfigPath::new(DESTINATIONS_FILE) else {
        return;
    };
    let _ = host
        .world_data_files()
        .write(&path, table.format().as_bytes());
}

/// The dialing device's transmitter list (`DialingDeviceTileEntity.searchTransmitters`): the
/// matter transmitters in the config's horizontal/vertical box around it, itself excluded.
fn transmitters_in_range(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Vec<[i32; 3]> {
    let mut found = Vec::new();
    for dy in -DIALER_V_RANGE..=DIALER_V_RANGE {
        for dz in -DIALER_H_RANGE..=DIALER_H_RANGE {
            for dx in -DIALER_H_RANGE..=DIALER_H_RANGE {
                if dx == 0 && dy == 0 && dz == 0 {
                    continue;
                }
                let at = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
                if level
                    .block(host, at)
                    .is_some_and(|block| block.id(host) == TRANSMITTER)
                {
                    found.push(at);
                }
            }
        }
    }
    found
}

/// The nearest transmitter, ties broken by the coordinate so the choice is deterministic
/// (upstream the player picks one in the GUI's list).
fn nearest_transmitter(transmitters: &[[i32; 3]], from: [i32; 3]) -> Option<[i32; 3]> {
    transmitters.iter().copied().min_by_key(|at| {
        let delta = [at[0] - from[0], at[1] - from[1], at[2] - from[2]];
        (
            delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2],
            *at,
        )
    })
}

/// The beam column above a transmitter must be free from y+1 to y+4, everything up to y+2
/// strictly (`TeleportationTools.checkBeam(c, world, 1, 4, 2)`).
fn beam_clear(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    for dy in 1..=4 {
        let at = [pos[0], pos[1] + dy, pos[2]];
        let Some(block) = level.block(host, at) else {
            continue;
        };
        let id = block.id(host);
        let air = matches!(
            id.as_str(),
            "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
        );
        if !air {
            if dy <= 2 {
                return false;
            }
            break;
        }
    }
    true
}

/// `TeleportationTools.dial`: point the transmitter at `transmitter` at the destination a
/// receiver id names, answering one of the [`runtime::DIAL_OK`] masks. Every refused step
/// writes nothing to the transmitter. `dialer_energy` is the dialing device's buffer when a
/// device performs the dial (the simple dialer passes `None`, as upstream passes a null
/// dialing device).
fn dial_to_id(
    host: &mut dyn ServerHost,
    transmitter: [i32; 3],
    transmitter_dim: &str,
    receiver_id: i32,
    once: bool,
    dialer_energy: Option<i32>,
) -> i32 {
    let Some(trans_level) = level_of(host, transmitter_dim) else {
        return runtime::DIAL_INVALID_SOURCE;
    };
    let Some(trans_entity) = machine_at(&*host, trans_level, transmitter, TRANSMITTER) else {
        return runtime::DIAL_INVALID_TRANSMITTER;
    };
    let mut data = trans_entity.data(&*host).unwrap_or_default();
    if receiver_id < 0 {
        // A dial with no coordinate interrupts the connection (`setTeleportDestination(null)`).
        remove(&mut data, KEY_DIAL_DIM);
        remove(&mut data, KEY_DIAL_POS);
        remove(&mut data, KEY_ONCE);
        clear_teleport(&mut data, 0);
        let _ = trans_entity.replace_data(host, data);
        return runtime::DIAL_INTERRUPTED;
    }
    let table = load_destinations(&*host);
    let Some(destination) = table.coordinate_for(receiver_id).cloned() else {
        return runtime::DIAL_INVALID_DESTINATION;
    };
    let Some(dest_level) = level_of(host, &destination.dimension) else {
        return runtime::DIAL_INVALID_DESTINATION;
    };
    if machine_at(&*host, dest_level, destination.pos, RECEIVER).is_none() {
        return runtime::DIAL_INVALID_DESTINATION;
    }
    if !beam_clear(&*host, trans_level, transmitter) {
        return runtime::DIAL_TRANSMITTER_BLOCKED;
    }
    if dialer_energy.is_some_and(|energy| energy < runtime::RF_PER_DIAL) {
        return runtime::DIAL_DIALER_POWER_LOW;
    }
    write_text(&mut data, KEY_DIAL_DIM, &destination.dimension);
    write_pos(&mut data, KEY_DIAL_POS, destination.pos);
    if once {
        write_int(&mut data, KEY_ONCE, 1);
    } else {
        remove(&mut data, KEY_ONCE);
    }
    clear_teleport(&mut data, 0);
    if trans_entity.replace_data(host, data).is_err() {
        return runtime::DIAL_INVALID_TRANSMITTER;
    }
    runtime::DIAL_OK
}

/// `/rftoolsutility dialer <pos> [nonce]`: the dialing device's parsed readout - its buffer,
/// the transmitters it controls, the registered destination count and its last dial answer.
fn dialer_readout(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    data: &Compound,
    nonce: Option<&str>,
) -> String {
    let energy = read_int(data, KEY_ENERGY).clamp(0, DIALER_CAPACITY);
    let transmitters = transmitters_in_range(host, level, pos);
    let nearest = nearest_transmitter(&transmitters, pos)
        .map_or_else(|| "none".to_owned(), |at| format!("{at:?}"));
    let destinations = load_destinations(host).len();
    let status = read_text(data, KEY_DIALER_STATUS).unwrap_or_else(|| "none".to_owned());
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "/rftoolsutility: dialer at {pos:?}: energy={energy}/{DIALER_CAPACITY} transmitters={} nearest={nearest} destinations={destinations} status={status}{suffix}",
        transmitters.len()
    )
}

/// `/rftoolsutility dialer-dial <pos> <receiver> [once]`: the GUI's dial button. The nearest
/// transmitter in range is dialed to the destination the receiver id names; the device pays
/// [`runtime::RF_PER_DIAL`] only when the dial succeeded.
fn dialer_dial(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    receiver_id: i32,
    once: bool,
) -> String {
    let Some(entity) = machine_at(&*host, level, pos, DIALER) else {
        return "/rftoolsutility: no dialing device there.".to_owned();
    };
    let mut data = entity.data(&*host).unwrap_or_default();
    let energy = read_int(&data, KEY_ENERGY).clamp(0, DIALER_CAPACITY);
    let Some(dimension) = level.dimension().id(&*host) else {
        return "/rftoolsutility: the dialing device has no dimension.".to_owned();
    };
    let transmitters = transmitters_in_range(&*host, level, pos);
    let Some(transmitter) = nearest_transmitter(&transmitters, pos) else {
        write_text(&mut data, KEY_DIALER_STATUS, "no transmitter");
        let _ = entity.replace_data(host, data);
        return format!("/rftoolsutility: no matter transmitter in range of {pos:?}.");
    };
    let mask = dial_to_id(
        host,
        transmitter,
        &dimension,
        receiver_id,
        once,
        Some(energy),
    );
    let status = dial_status_text(mask);
    write_text(&mut data, KEY_DIALER_STATUS, status);
    let line = if mask == runtime::DIAL_OK {
        let left = energy - runtime::RF_PER_DIAL;
        write_int(&mut data, KEY_ENERGY, left);
        format!(
            "/rftoolsutility: the dialer at {pos:?} dialed the transmitter at {transmitter:?} to destination {receiver_id} ({left} FE left)."
        )
    } else {
        format!(
            "/rftoolsutility: the dialer at {pos:?} refused destination {receiver_id}: {status}."
        )
    };
    let _ = entity.replace_data(host, data);
    line
}

/// The receiver's own mask at a destination (`MatterReceiverTileEntity.checkStatus`): a
/// missing level or receiver is an invalid destination, otherwise the two clear blocks above
/// and its buffer decide.
fn receiver_check_mask(host: &dyn ServerHost, dimension: &str, pos: [i32; 3]) -> i32 {
    let Some(level) = level_of(host, dimension) else {
        return runtime::DIAL_INVALID_DESTINATION;
    };
    let Some(receiver) = machine_at(host, level, pos, RECEIVER) else {
        return runtime::DIAL_INVALID_DESTINATION;
    };
    let Some(data) = receiver.data(host) else {
        return runtime::DIAL_INVALID_DESTINATION;
    };
    let energy = read_int(&data, KEY_ENERGY);
    let clear = [1, 2].iter().all(|up| {
        level
            .block(host, [pos[0], pos[1] + up, pos[2]])
            .is_some_and(|b| {
                matches!(
                    b.id(host).as_str(),
                    "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
                )
            })
    });
    runtime::receiver_status_mask(clear, energy)
}

/// `/rftoolsutility dialer-check <pos> <receiver>`: the GUI's check button
/// (`DialingDeviceTileEntity.checkStatus`). One check costs [`runtime::RF_PER_CHECK`] from the
/// device's buffer - charged before the destination is read, as upstream charges it - and the
/// answer is the receiver's own mask (`ok`, `receiver blocked`, `receiver power low`).
fn dialer_check(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    receiver_id: i32,
) -> String {
    let Some(entity) = machine_at(&*host, level, pos, DIALER) else {
        return "/rftoolsutility: no dialing device there.".to_owned();
    };
    let mut data = entity.data(&*host).unwrap_or_default();
    let energy = read_int(&data, KEY_ENERGY).clamp(0, DIALER_CAPACITY);
    let (mask, left) = match runtime::charge_check(energy) {
        Some(left) => (check_destination(&*host, receiver_id), left),
        None => (runtime::DIAL_DIALER_POWER_LOW, energy),
    };
    let status = dial_status_text(mask);
    write_text(&mut data, KEY_DIALER_STATUS, status);
    write_int(&mut data, KEY_ENERGY, left);
    let _ = entity.replace_data(host, data);
    format!(
        "/rftoolsutility: the dialer at {pos:?} checked destination {receiver_id}: {status} ({left} FE left)."
    )
}

/// The destination a receiver id names, resolved to its receiver's mask; an unknown id, an
/// unloaded dimension or a missing receiver is [`runtime::DIAL_INVALID_DESTINATION`].
fn check_destination(host: &dyn ServerHost, receiver_id: i32) -> i32 {
    let table = load_destinations(host);
    let Some(destination) = table.coordinate_for(receiver_id) else {
        return runtime::DIAL_INVALID_DESTINATION;
    };
    receiver_check_mask(host, &destination.dimension, destination.pos)
}

/// `/rftoolsutility destinations [nonce]`: the registered receiver table, id by id - the
/// GUI's receiver list without the screen.
fn destinations_readout(host: &dyn ServerHost, nonce: Option<&str>) -> String {
    let table = load_destinations(host);
    let list = if table.is_empty() {
        "-".to_owned()
    } else {
        table
            .entries()
            .map(|(id, destination)| {
                format!("{id}={}@{:?}", destination.dimension, destination.pos)
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "/rftoolsutility: destinations {}: {list}{suffix}",
        table.len()
    )
}

/// `SimpleDialerTileEntity.update()`: read the input side's redstone strength, and on a rising
/// edge dial the stored transmitter to the stored receiver id (a negative id interrupts).
fn simple_dialer_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let Some(level) = ticking_level(&*host) else {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    };
    let facing = read_text(&event.entity.nbt, KEY_SD_FACING).unwrap_or_else(|| "north".to_owned());
    let power = logic_neighbours(pos, &facing)
        .and_then(|neighbours| {
            let into = logic_into_directions(&facing)[0];
            level.signal(&*host, neighbours[0], into)
        })
        .unwrap_or(0);
    let prev_in = read_int(&event.entity.nbt, KEY_SD_PREV_IN) > 0;
    let powered = power > 0;
    // Only a change is written: an `Unchanged` reply discards this Part's payload edits.
    if powered == prev_in {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    }
    write_int(&mut event.entity.nbt, KEY_SD_PREV_IN, i32::from(powered));
    write_int(&mut event.entity.nbt, KEY_SD_POWER, power);
    if !simple_dialer_rising(prev_in, powered) {
        *event.reply = BlockEntityTickReply::Changed;
        return;
    }
    let (Some(transmitter), Some(dimension)) = (
        read_pos(&event.entity.nbt, KEY_SD_TX_POS),
        read_text(&event.entity.nbt, KEY_SD_TX_DIM),
    ) else {
        *event.reply = BlockEntityTickReply::Changed;
        return;
    };
    let receiver_id = read_int_or(&event.entity.nbt, KEY_SD_RECEIVER, -1);
    let once = read_int(&event.entity.nbt, KEY_SD_ONCE) > 0;
    let mask = dial_to_id(host, transmitter, &dimension, receiver_id, once, None);
    write_text(&mut event.entity.nbt, KEY_SD_STATUS, dial_status_text(mask));
    *event.reply = BlockEntityTickReply::Changed;
}

/// The simple dialer's parsed readout: the input level, the edge state, the stored
/// transmitter/receiver, what the table resolves that id to, once mode and the last answer.
fn simple_dialer_readout(
    host: &dyn ServerHost,
    pos: [i32; 3],
    data: &Compound,
    nonce: Option<&str>,
) -> String {
    let power = read_int(data, KEY_SD_POWER);
    let prev = read_int(data, KEY_SD_PREV_IN);
    let transmitter = match (
        read_text(data, KEY_SD_TX_DIM),
        read_pos(data, KEY_SD_TX_POS),
    ) {
        (Some(dimension), Some(pos)) => format!("{dimension}@{pos:?}"),
        _ => "none".to_owned(),
    };
    let receiver = read_int_or(data, KEY_SD_RECEIVER, -1);
    let resolved = if receiver < 0 {
        "-".to_owned()
    } else {
        load_destinations(host)
            .coordinate_for(receiver)
            .map_or_else(
                || "-".to_owned(),
                |destination| format!("{}@{:?}", destination.dimension, destination.pos),
            )
    };
    let once = i32::from(read_int(data, KEY_SD_ONCE) > 0);
    let status = read_text(data, KEY_SD_STATUS).unwrap_or_else(|| "none".to_owned());
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "/rftoolsutility: simple dialer at {pos:?}: power={power} prev={prev} transmitter={transmitter} receiver={receiver} resolved={resolved} once={once} status={status}{suffix}"
    )
}

/// The dialing device: its block entity and its 50,000 FE buffer (upstream has no tick).
struct DialerPart;

#[mod_api::horizon_part]
impl BlockPart for DialerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for DialerPart {}

/// The dialing device's energy domain (`GenericEnergyStorage(this, true, 50,000, 100)`).
fn dialer_energy() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: DIALER_CAPACITY,
        max_insert: DIALER_RECEIVE,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The simple dialer: its block entity and its neighbour-driven redstone tick.
struct SimpleDialerPart;

#[mod_api::horizon_part]
impl BlockPart for SimpleDialerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for SimpleDialerPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        simple_dialer_tick(host, event);
    }
}

// ---------------------------------------------------------------------------
// The charged porter (slice 41): the item's component, its use and its countdown
// ---------------------------------------------------------------------------

/// One stored destination out of a porter compound's `dim`/`pos` pair, when both halves
/// are present.
fn porter_dest_of(data: &Compound) -> Option<Destination> {
    match (
        read_text(data, KEY_PORTER_DIM),
        read_pos(data, KEY_PORTER_POS),
    ) {
        (Some(dimension), Some(pos)) => Some(Destination { dimension, pos }),
        _ => None,
    }
}

/// The porter's saved state out of its `chargedporter_data` compound: the energy (clamped to
/// this tier's buffer, `capacity`), the dialed destination when both halves are present, the
/// stored-target list (absent in slice-41 bodies, which decode as all holes), and the
/// countdown timer.
fn porter_of(data: &Compound, capacity: i32) -> PorterData {
    let mut targets = vec![None; ADVANCED_MAX_TARGETS];
    if let Some(Tag::List(entries)) = tag(data, KEY_PORTER_TARGETS) {
        for (slot, entry) in targets.iter_mut().zip(entries.iter()) {
            if let Tag::Compound(entry) = entry {
                *slot = porter_dest_of(entry);
            }
        }
    }
    PorterData {
        energy: read_int(data, KEY_ENERGY).clamp(0, capacity),
        target: porter_dest_of(data),
        targets,
        timer: read_int_or(data, KEY_PORTER_TIMER, -1),
    }
}

/// The porter state a stack carries, or the fresh default (`ChargedPorterData.createDefault`)
/// when the stack has no `chargedporter_data` component.
fn porter_data_of(stack: &ItemStack, capacity: i32) -> PorterData {
    let Some(patch) = stack.components().map(|components| components.as_nbt()) else {
        return PorterData::default();
    };
    match tag(patch, PORTER_COMPONENT) {
        Some(Tag::Compound(data)) => porter_of(data, capacity),
        _ => PorterData::default(),
    }
}

/// Write one destination as a `{dim,pos}` compound (a target-list slot).
fn porter_dest_body(destination: &Destination) -> Compound {
    let mut body = Compound::new();
    write_text(&mut body, KEY_PORTER_DIM, &destination.dimension);
    write_pos(&mut body, KEY_PORTER_POS, destination.pos);
    body
}

/// The `chargedporter_data` compound `data` writes (the energy clamped to this tier's
/// buffer, the destination when one is dialed, the eight target slots, the countdown).
fn porter_body(data: &PorterData, capacity: i32) -> Compound {
    let mut body = Compound::new();
    write_int(&mut body, KEY_ENERGY, data.energy.clamp(0, capacity));
    if let Some(target) = &data.target {
        write_text(&mut body, KEY_PORTER_DIM, &target.dimension);
        write_pos(&mut body, KEY_PORTER_POS, target.pos);
    }
    let slots: Vec<Tag> = (0..ADVANCED_MAX_TARGETS)
        .map(
            |index| match data.targets.get(index).and_then(|slot| slot.as_ref()) {
                Some(destination) => Tag::Compound(porter_dest_body(destination)),
                None => Tag::Compound(Compound::new()),
            },
        )
        .collect();
    put(&mut body, KEY_PORTER_TARGETS, Tag::List(slots));
    write_int(&mut body, KEY_PORTER_TIMER, data.timer);
    body
}

/// Write `data` onto `stack` as the `chargedporter_data` component patch.
fn write_porter(stack: &mut ItemStack, data: &PorterData, capacity: i32) {
    let mut patch = Compound::new();
    put(
        &mut patch,
        PORTER_COMPONENT,
        Tag::Compound(porter_body(data, capacity)),
    );
    let _ = stack.apply_components(&patch);
}

/// Render one destination the readout spells it (`dim@[x, y, z]` or `none`).
fn porter_dest_text(destination: Option<&Destination>) -> String {
    match destination {
        Some(destination) => format!("{}@{:?}", destination.dimension, destination.pos),
        None => "none".to_owned(),
    }
}

/// The porter's harness readout: the energy over this tier's buffer, the selected target,
/// the countdown, the stored-target list and the selected slot, as one line.
fn porter_readout(data: &PorterData, capacity: i32, nonce: Option<&str>) -> String {
    let slots: Vec<String> = (0..ADVANCED_MAX_TARGETS)
        .map(|index| porter_dest_text(data.targets.get(index).and_then(|slot| slot.as_ref())))
        .collect();
    let selected = match &data.target {
        Some(target) => data
            .targets
            .iter()
            .position(|slot| slot.as_ref() == Some(target))
            .map_or_else(|| "-".to_owned(), |index| index.to_string()),
        None => "-".to_owned(),
    };
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "/rftoolsutility: porter energy={}/{} target={} timer={} targets=[{}] sel={}{suffix}",
        data.energy,
        capacity,
        porter_dest_text(data.target.as_ref()),
        data.timer,
        slots.join(","),
        selected
    )
}

/// Queue the porter's new stack for its hand, to be written next server tick (see
/// [`PENDING_PORTER_STACK`]).
fn queue_porter_stack(
    host: &dyn Host,
    player: PlayerRef,
    hand: Hand,
    expected: ItemStack,
    next: ItemStack,
) {
    let expected_id = expected.item().id(host);
    PENDING_PORTER_STACK
        .lock()
        .expect("the porter stack queue is never poisoned")
        .insert(
            (player.uuid(), hand_key(hand)),
            PendingPorterStack {
                player: player.uuid(),
                hand,
                expected: expected_id,
                stack: next,
            },
        );
}

/// Whether a matter receiver stands at `target` in its own dimension: the resolution the
/// porter's destination id gets upstream (`TeleportDestinations.getCoordinateForId` plus the
/// receiver block entity there), taken on the direct coordinate this port dials.
fn porter_target_resolves(host: &mut dyn ServerHost, target: &Destination) -> bool {
    let Some(level) = level_of(host, &target.dimension) else {
        return false;
    };
    level
        .block(host, target.pos)
        .is_some_and(|block| block.id(host).as_str() == RECEIVER)
}

/// `ChargedPorterItem.startTeleport`, run by a use that is not sneaking: the target must
/// resolve, the buffer must cover the half-again cost, and then the cost is spent and the
/// countdown armed into the write queued for the hand. Answers whether a teleport started.
fn porter_start_teleport(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    hand: Hand,
    stack: &ItemStack,
    capacity: i32,
    speed_bonus: i32,
) -> bool {
    let mut data = porter_data_of(stack, capacity);
    let Some(target) = data.target.clone() else {
        return false;
    };
    if !porter_target_resolves(host, &target) {
        return false;
    }
    let Some(feet) = player.entity().position(&*host) else {
        return false;
    };
    let from = [feet[0] as i32, feet[1] as i32, feet[2] as i32];
    let same_dim = player
        .dimension(&*host)
        .is_some_and(|found| found.to_string() == target.dimension);
    if porter_start_bonus(&mut data, from, same_dim, speed_bonus).is_none() {
        return false;
    }
    let mut next = stack.clone();
    write_porter(&mut next, &data, capacity);
    queue_porter_stack(host, player, hand, stack.clone(), next);
    true
}

/// Whether `player`'s level has a matter receiver at `pos` (the sneak-click dial test).
fn clicked_is_receiver(host: &dyn ServerHost, player: PlayerRef, pos: [i32; 3]) -> bool {
    player
        .level(host)
        .and_then(|level| level.block(host, pos))
        .is_some_and(|block| block.id(host).as_str() == RECEIVER)
}

/// One `inventoryTick` countdown step for either porter tier (`porter_tick` timer write
/// into the held slot, the deferred teleport queued when it fires).
fn porter_inventory_tick(
    host: &mut dyn ServerHost,
    event: &mut InventoryTickEvent<'_>,
    capacity: i32,
) {
    let mut data = porter_data_of(event.stack, capacity);
    if data.timer < 0 {
        return;
    }
    let Some(player) = host.players().acting_player() else {
        return;
    };
    let outcome = porter_tick(&mut data);
    if outcome == PorterTick::Idle {
        return;
    }
    let place = ItemPlace::PlayerSlot {
        player: player.uuid(),
        slot: event.slot,
    };
    let wrote = host
        .transaction(|host, tx: &Transaction| {
            Ok::<bool, ()>(place.edit(host, tx, |stack| {
                write_porter(stack, &data, capacity);
            }))
        })
        .unwrap_or(false);
    if !wrote {
        return;
    }
    if outcome == PorterTick::Ready
        && let Some(target) = data.target.clone()
    {
        PENDING_PORTER_TELEPORT
            .lock()
            .expect("the porter teleport queue is never poisoned")
            .push((
                player.uuid(),
                target.dimension,
                [
                    f64::from(target.pos[0]) + 0.5,
                    f64::from(target.pos[1]) + 1.0,
                    f64::from(target.pos[2]) + 0.5,
                ],
            ));
    }
}

/// The charged porter's ItemPart (`ChargedPorterItem`): `use` starts the teleport (sneaking
/// is the basic porter's empty `selectReceiver`), a sneaking `useOn` sets or clears the target
/// on the clicked block, and `inventoryTick` counts the armed timer down to the deferred move.
/// The chat lines upstream prints on each refusal are not ported (no chat path from an item
/// use at this pin; the inert outcomes are the same refusals).
struct PorterPart;

#[mod_api::horizon_part]
impl ItemPart for PorterPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = host.player(event.player)?;
        if player
            .entity()
            .is_shift_key_down(&*host)
            .unwrap_or_default()
        {
            return None;
        }
        let started =
            porter_start_teleport(host, player, event.hand, event.stack, PORTER_CAPACITY, 1);
        Some(if started {
            InteractionResult::Success
        } else {
            InteractionResult::Pass
        })
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = host.player(event.player)?;
        if player
            .entity()
            .is_shift_key_down(&*host)
            .unwrap_or_default()
        {
            // `setTarget`: a receiver under the click stores its coordinate, anything else
            // clears the target; the energy and a running countdown ride along untouched.
            let mut data = porter_data_of(event.stack, PORTER_CAPACITY);
            data.target = match (
                clicked_is_receiver(&*host, player, event.pos),
                player.dimension(&*host).map(|dim| dim.to_string()),
            ) {
                (true, Some(dimension)) => Some(Destination {
                    dimension,
                    pos: event.pos,
                }),
                _ => None,
            };
            let mut next = event.stack.clone();
            write_porter(&mut next, &data, PORTER_CAPACITY);
            queue_porter_stack(host, player, event.hand, event.stack.clone(), next);
        } else {
            let _ =
                porter_start_teleport(host, player, event.hand, event.stack, PORTER_CAPACITY, 1);
            // Upstream's `useOn` answers SUCCESS even when the start was refused.
        }
        Some(InteractionResult::Success)
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        porter_inventory_tick(host, event, PORTER_CAPACITY);
    }
}

/// The advanced charged porter's ItemPart (`AdvancedChargedPorterItem`, slice 42): the
/// basic porter's surface at the million buffer and speed bonus 4, storing dialed
/// receivers into the eight-slot list instead of replacing the selection. Sneaking
/// `use` is inert — upstream opens `GuiAdvancedPorter` there (`selectReceiver`), a
/// screen this slice does not port (recorded gap); selection cycling rides the wheel
/// hook and `/rftoolsutility porter-cycle` instead, never a block click (measured:
/// a sneak-use cycle branch also fired on sneak block-clicks and moved the selection
/// the store had just left, slice42-e2e-red2-sel.log). A sneaking `useOn` on anything
/// but a receiver likewise leaves the data untouched (upstream's thin-air branch returns
/// it unchanged after opening the GUI).
struct AdvancedPorterPart;

#[mod_api::horizon_part]
impl ItemPart for AdvancedPorterPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = host.player(event.player)?;
        if player
            .entity()
            .is_shift_key_down(&*host)
            .unwrap_or_default()
        {
            return None;
        }
        let started = porter_start_teleport(
            host,
            player,
            event.hand,
            event.stack,
            ADVANCED_PORTER_CAPACITY,
            ADVANCED_PORTER_SPEED_BONUS,
        );
        Some(if started {
            InteractionResult::Success
        } else {
            InteractionResult::Pass
        })
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = host.player(event.player)?;
        if player
            .entity()
            .is_shift_key_down(&*host)
            .unwrap_or_default()
        {
            // `setTarget` → `selectOnReceiver`: a receiver under the click joins the
            // stored list (deduped, first hole, selected when nothing was); anything
            // else leaves the data as it is.
            if clicked_is_receiver(&*host, player, event.pos)
                && let Some(dimension) = player.dimension(&*host).map(|dim| dim.to_string())
            {
                let destination = Destination {
                    dimension,
                    pos: event.pos,
                };
                let mut data = porter_data_of(event.stack, ADVANCED_PORTER_CAPACITY);
                if porter_add_target(&mut data, &destination) != PorterAdd::Full {
                    let mut next = event.stack.clone();
                    write_porter(&mut next, &data, ADVANCED_PORTER_CAPACITY);
                    queue_porter_stack(host, player, event.hand, event.stack.clone(), next);
                }
            }
        } else {
            let _ = porter_start_teleport(
                host,
                player,
                event.hand,
                event.stack,
                ADVANCED_PORTER_CAPACITY,
                ADVANCED_PORTER_SPEED_BONUS,
            );
        }
        Some(InteractionResult::Success)
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        porter_inventory_tick(host, event, ADVANCED_PORTER_CAPACITY);
    }
}

/// The porter's `ITEM_ENERGY` buffer: filled only (upstream's `maxExtract` is 0 and
/// `canExtract` false; the teleport spend is the item's own, not a capability extract). The
/// amount lives in the same `chargedporter_data` component the use reads, so a charger and a
/// teleport never disagree about the charge.
struct PorterEnergy {
    data: ItemComponentHandler,
    capacity: i32,
}

impl PorterEnergy {
    fn new(place: ItemPlace, capacity: i32) -> Self {
        Self {
            data: ItemComponentHandler::new(
                place,
                ComponentId::new(PORTER_COMPONENT)
                    .expect("`rftoolsutility:chargedporter_data` is a namespaced component id"),
            ),
            capacity,
        }
    }

    fn held(&self, host: &mut dyn ServerHost) -> PorterData {
        match self.data.read(host) {
            Some(Tag::Compound(body)) => porter_of(&body, self.capacity),
            _ => PorterData::default(),
        }
    }

    fn rewrite(&self, host: &mut dyn ServerHost, tx: &Transaction, data: &PorterData) -> bool {
        self.data.write(
            host,
            tx,
            Some(Tag::Compound(porter_body(data, self.capacity))),
        )
    }
}

impl EnergyHandler for PorterEnergy {
    fn amount(&self, host: &mut dyn ServerHost) -> u32 {
        u32::try_from(self.held(host).energy).unwrap_or(0)
    }

    fn capacity(&self, _host: &mut dyn ServerHost) -> u32 {
        u32::try_from(self.capacity).unwrap_or(0)
    }

    fn insert(&self, host: &mut dyn ServerHost, tx: &Transaction, amount: u32) -> u32 {
        let mut data = self.held(host);
        let offer = i32::try_from(amount).unwrap_or(i32::MAX);
        let went = porter_receive_tiered(&mut data, offer, self.capacity);
        if went <= 0 {
            return 0;
        }
        match self.rewrite(host, tx, &data) {
            true => u32::try_from(went).unwrap_or(0),
            false => 0,
        }
    }

    fn extract(&self, _host: &mut dyn ServerHost, _tx: &Transaction, _amount: u32) -> u32 {
        0
    }
}

// ---------------------------------------------------------------------------
// The syringe (slice 43): the captured essence on the item, and the spawner it feeds
// ---------------------------------------------------------------------------

/// The syringe state out of its `syringe_data` compound (`SyringeData.CODEC`'s
/// `{mob?, level}`): no `mob` key is a null mob, no `level` key the create-default -1.
fn syringe_of(body: &Compound) -> SyringeData {
    SyringeData {
        mob: read_text(body, KEY_SYRINGE_MOB),
        level: read_int_or(body, KEY_SYRINGE_LEVEL, -1),
    }
}

/// The syringe state a stack carries, or `None` when it has no `syringe_data`
/// component (upstream's null data, which its capture starts from `(null, 0)`).
fn syringe_data_of(stack: &ItemStack) -> Option<SyringeData> {
    let patch = stack.components().map(|components| components.as_nbt())?;
    match tag(patch, SYRINGE_COMPONENT) {
        Some(Tag::Compound(body)) => Some(syringe_of(body)),
        _ => None,
    }
}

/// The `syringe_data` compound `data` writes (the mob only when one is stored).
fn syringe_body(data: &SyringeData) -> Compound {
    let mut body = Compound::new();
    if let Some(mob) = &data.mob {
        write_text(&mut body, KEY_SYRINGE_MOB, mob);
    }
    write_int(&mut body, KEY_SYRINGE_LEVEL, data.level);
    body
}

/// Write `data` onto `stack` as the `syringe_data` component patch.
fn write_syringe(stack: &mut ItemStack, data: &SyringeData) {
    let mut patch = Compound::new();
    put(
        &mut patch,
        SYRINGE_COMPONENT,
        Tag::Compound(syringe_body(data)),
    );
    let _ = stack.apply_components(&patch);
}

/// The syringe's harness readout: the stored mob (or `none`), the injection
/// level and its percent, as one line. An absent component reads the fresh
/// syringe (`none`, level 0, percent 0 — `SyringeItem.getLevel`'s null arm).
fn syringe_readout(data: Option<&SyringeData>, nonce: Option<&str>) -> String {
    let (mob, level) = match data {
        Some(data) => (data.mob.as_deref().unwrap_or("none"), data.level),
        None => ("none", 0),
    };
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "/rftoolsutility: syringe mob={mob} level={level} percent={}{suffix}",
        syringe_percent(level)
    )
}

/// One capture on `entity` of type `kind`, written onto the held syringe through
/// the deferred hand queue (a write inside the click's own transaction is undone
/// at this pin — the slice-2/41 finding). The target must be a living entity
/// (upstream's `instanceof LivingEntity`); anything else, and a capture that
/// changes nothing (already full), answers false. `kind` is the type id the
/// hooks already carry.
fn syringe_try_capture(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    hand: Hand,
    stack: &ItemStack,
    entity: i32,
    kind: &str,
) -> bool {
    let Some(entity_ref) = u32::try_from(entity).ok().and_then(|id| host.entity(id)) else {
        return false;
    };
    if host.living(entity_ref).is_none() {
        return false;
    }
    let mut data = syringe_data_of(stack).unwrap_or(SyringeData {
        mob: None,
        level: 0,
    });
    if !syringe_capture(&mut data, Some(kind)) {
        return false;
    }
    let mut next = stack.clone();
    write_syringe(&mut next, &data);
    queue_porter_stack(host, player, hand, stack.clone(), next);
    true
}

/// The syringe's ItemPart (`SyringeItem`): a right-click on a living mob
/// captures it (`item_interact_mob`), and a left-click blow does the same
/// without being cancelled (upstream's `onLeftClickEntity` returns the
/// super's false, so the blow lands). At this pin the left-click hook is
/// dispatched only to LAN guests (`lan_actions/interaction.rs:580`), never to
/// the world's own player, whose blows run `attack_mob` without it — so the
/// own player's capture rides the right-click interact, the recorded
/// deviation; the left-click arm keeps upstream's shape for guests.
struct SyringePart;

#[mod_api::horizon_part]
impl ItemPart for SyringePart {
    fn item_interact_mob(
        &self,
        host: HostSide,
        event: &mut ItemInteractMobEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = host.players().acting_player()?;
        let captured = syringe_try_capture(
            &mut *host,
            player,
            event.hand,
            event.stack,
            event.entity,
            event.kind,
        );
        Some(if captured {
            InteractionResult::Success
        } else {
            InteractionResult::Pass
        })
    }

    fn on_left_click_entity(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnLeftClickEntityEvent<'_>,
    ) -> Flow {
        let Some(player) = host.player(event.player) else {
            return Flow::Continue;
        };
        let _ = syringe_try_capture(
            host,
            player,
            Hand::Main,
            event.stack,
            event.entity,
            event.kind,
        );
        // Upstream does not cancel the blow: the mob is hurt as ever.
        Flow::Continue
    }
}

// ---------------------------------------------------------------------------
// The teleport probe (slice 44): one dialed transmitter's destination and
// readiness, snapshot onto the probe item
// ---------------------------------------------------------------------------

/// The probe state out of its `probe_data` compound: the destination rides
/// the porter's `{dim, pos}` pair, the readiness status its own key. A body
/// with a destination but no readable status keeps the destination and no
/// status (a doctored stack; the click always writes both together).
fn probe_of(body: &Compound) -> ProbeData {
    let destination = porter_dest_of(body);
    let status = match read_text(body, KEY_PROBE_STATUS).as_deref() {
        Some("ok") => Some(AnalyzerStatus::Ok),
        Some("warn") => Some(AnalyzerStatus::Warn),
        Some("unknown") => Some(AnalyzerStatus::Unknown),
        _ => None,
    };
    ProbeData {
        destination,
        status,
    }
}

/// The probe state a stack carries, or `None` when it has no `probe_data`
/// component (a fresh probe).
fn probe_data_of(stack: &ItemStack) -> Option<ProbeData> {
    let patch = stack.components().map(|components| components.as_nbt())?;
    match tag(patch, PROBE_COMPONENT) {
        Some(Tag::Compound(body)) => Some(probe_of(body)),
        _ => None,
    }
}

/// The `probe_data` compound `data` writes (empty for a fresh probe).
fn probe_body(data: &ProbeData) -> Compound {
    let mut body = Compound::new();
    if let Some(destination) = &data.destination {
        write_text(&mut body, KEY_PORTER_DIM, &destination.dimension);
        write_pos(&mut body, KEY_PORTER_POS, destination.pos);
    }
    if let Some(status) = data.status {
        write_text(&mut body, KEY_PROBE_STATUS, status.as_str());
    }
    body
}

/// Write `data` onto `stack` as the `probe_data` component patch.
fn write_probe(stack: &mut ItemStack, data: &ProbeData) {
    let mut patch = Compound::new();
    put(&mut patch, PROBE_COMPONENT, Tag::Compound(probe_body(data)));
    let _ = stack.apply_components(&patch);
}

/// The probe's harness readout: the probed destination (or `none`) and the
/// readiness snapshot (or `none` before any successful click), as one line.
fn probe_readout(data: Option<&ProbeData>, nonce: Option<&str>) -> String {
    let (dest, status) = match data {
        Some(data) => (
            data.destination.as_ref().map_or_else(
                || "none".to_owned(),
                |d| format!("{}@{:?}", d.dimension, d.pos),
            ),
            data.status
                .map_or("none", AnalyzerStatus::as_str)
                .to_owned(),
        ),
        None => ("none".to_owned(), "none".to_owned()),
    };
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!("/rftoolsutility: probe dest={dest} status={status}{suffix}")
}

/// Slice 45: the force-teleport harness line — the outcome the
/// `/rftoolsutility probe-teleport` command resolved to (the GUI-less
/// double-click), fired with its arrival target or inert with its reason.
fn probe_teleport_readout(outcome: &str, nonce: Option<&str>) -> String {
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!("/rftoolsutility: probe-teleport {outcome}{suffix}")
}

/// Slice 46: the module-craft harness line — the outcome the
/// `/rftoolsutility module-craft` command resolved to.
fn module_craft_readout(outcome: &str, nonce: Option<&str>) -> String {
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!("/rftoolsutility: module-craft {outcome}{suffix}")
}

/// One cell's take from an inventory slot: the grid holds one of the stack,
/// the slot's remaining count and the plan's take count each move by one.
fn module_take(
    remaining: &mut std::collections::BTreeMap<u32, u32>,
    takes: &mut std::collections::BTreeMap<u32, u32>,
    grid: &mut [Option<ItemStack>],
    slot: u32,
    stack: &ItemStack,
    cell: usize,
) {
    let mut one = stack.clone();
    let _ = one.set_count(1);
    grid[cell] = Some(one);
    *takes.entry(slot).or_insert(0) += 1;
    if let Some(left) = remaining.get_mut(&slot) {
        *left = left.saturating_sub(1);
    }
}

/// Slice 46: one grid craft through the engine — the GUI-less equivalent of
/// laying the pattern in a crafting grid (`SyringeBasedRecipe`): the grid is
/// built from the player's inventory stacks, `LevelRef::recipe_for` runs the
/// kind's own matches/assemble (the vanilla table path), one item per cell
/// is consumed (the syringe whole, as upstream), and the assembled result is
/// given back. Every refusal is named and consumes nothing.
fn module_craft(host: &mut dyn ServerHost, player: PlayerRef, result_id: &str) -> String {
    let recipe = host
        .recipes_of_type(RECIPE_TYPE)
        .iter()
        .find(|recipe| {
            recipe.json.get("type").and_then(|t| t.as_str()) == Some("rftoolsutility:syringe")
                && recipe
                    .json
                    .get("result")
                    .and_then(|r| r.get("id"))
                    .and_then(|id| id.as_str())
                    == Some(result_id)
        })
        .cloned();
    let Some(recipe) = recipe else {
        return format!("inert reason=no-recipe result={result_id}");
    };
    let Ok(value) = decode_syringe_value(&recipe.json.to_string()) else {
        return format!("inert reason=bad-recipe result={result_id}");
    };
    if value
        .cells
        .iter()
        .any(|cell| cell.as_deref().is_some_and(|id| id.starts_with("tag:")))
    {
        return "inert reason=tag-cell".to_owned();
    }
    let Some(level) = player.level(&*host) else {
        return "inert reason=no-level".to_owned();
    };
    let slots = player.inventory_slots(&*host).unwrap_or_default();
    let mut remaining: std::collections::BTreeMap<u32, u32> = slots
        .iter()
        .map(|(slot, stack)| (*slot, stack.count()))
        .collect();
    let mut takes: std::collections::BTreeMap<u32, u32> = std::collections::BTreeMap::new();
    let mut grid: Vec<Option<ItemStack>> = vec![None; value.cells.len()];
    // The syringe cell first, so its refusal names the stored mob/percent.
    let syringe_choice = slots.iter().find(|(_, stack)| {
        stack.item().id(&*host) == SYRINGE
            && syringe_data_of(stack)
                .as_ref()
                .is_some_and(|data| syringe_matches_recipe(data, &value.mob))
    });
    match syringe_choice {
        Some((slot, stack)) => {
            let (slot, stack) = (*slot, stack.clone());
            module_take(
                &mut remaining,
                &mut takes,
                &mut grid,
                slot,
                &stack,
                value.syringe_index,
            );
        }
        None => {
            let candidate = slots
                .iter()
                .find(|(_, stack)| stack.item().id(&*host) == SYRINGE)
                .and_then(|(_, stack)| syringe_data_of(stack));
            return match candidate {
                Some(data) if data.mob.as_deref() == Some(value.mob.as_str()) => {
                    format!(
                        "inert reason=syringe-low percent={}",
                        syringe_percent(data.level)
                    )
                }
                Some(data) => format!(
                    "inert reason=syringe-mob mob={}",
                    data.mob.as_deref().unwrap_or("none")
                ),
                None => "inert reason=no-syringe".to_owned(),
            };
        }
    }
    for (cell, want) in value.cells.iter().enumerate() {
        if cell == value.syringe_index {
            continue;
        }
        let Some(want) = want else { continue };
        let found = slots.iter().find(|(slot, stack)| {
            stack.item().id(&*host) == want.as_str()
                && remaining.get(slot).is_some_and(|left| *left > 0)
        });
        match found {
            Some((slot, stack)) => {
                let (slot, stack) = (*slot, stack.clone());
                module_take(&mut remaining, &mut takes, &mut grid, slot, &stack, cell);
            }
            None => return format!("inert reason=missing item={want}"),
        }
    }
    // Room for the result is checked before anything is consumed.
    let merge_at = slots
        .iter()
        .find(|(_, stack)| stack.item().id(&*host) == value.result && stack.count() < 64);
    let empty_at = (0..36u32).find(|slot| !remaining.contains_key(slot));
    if merge_at.is_none() && empty_at.is_none() {
        return "inert reason=inventory-full".to_owned();
    }
    let Ok(kind) = Identifier::parse(RECIPE_TYPE) else {
        return "inert reason=bad-kind".to_owned();
    };
    let height = value.cells.len() / value.width.max(1);
    let input = RecipeInput::Crafting {
        width: u32::try_from(value.width).unwrap_or(0),
        height: u32::try_from(height).unwrap_or(0),
        slots: grid,
    };
    let matched = level.recipe_for(&*host, &kind, &input);
    let Ok(Some(matched)) = matched else {
        return "inert reason=no-match".to_owned();
    };
    let output = matched.output.clone();
    for (slot, count) in takes {
        let Some((_, stack)) = slots.iter().find(|(at, _)| *at == slot) else {
            continue;
        };
        let next = if stack.count() > count {
            let mut shrunk = stack.clone();
            let _ = shrunk.set_count(stack.count() - count);
            Some(shrunk)
        } else {
            None
        };
        let _ = player.set_inventory_slot(host, slot, next);
    }
    match merge_at {
        Some((slot, stack)) => {
            let mut grown = stack.clone();
            let _ = grown.set_count(stack.count() + output.count());
            let _ = player.set_inventory_slot(host, *slot, Some(grown));
        }
        None => {
            if let Some(slot) = empty_at {
                let _ = player.set_inventory_slot(host, slot, Some(output));
            }
        }
    }
    format!(
        "crafted result={}x{} mob={} percent=100",
        value.result, value.count, value.mob
    )
}

/// Slice 47: the screen's module list out of its saved compound (a list of
/// `{slot, line, color, align, large}` compounds; align 0 is left).
fn screen_modules_of(nbt: &Compound) -> Vec<Option<ScreenModule>> {
    let mut modules = vec![None; SCREEN_MODULE_SLOTS];
    if let Some(Tag::List(items)) = tag(nbt, KEY_SCREEN_MODULES) {
        for item in items {
            if let Tag::Compound(body) = item {
                let slot = read_int_or(body, "slot", -1);
                if let Ok(slot) = usize::try_from(slot)
                    && slot < SCREEN_MODULE_SLOTS
                {
                    modules[slot] = Some(ScreenModule {
                        kind: match read_text(body, "kind").as_deref() {
                            Some("redstone") => ScreenModuleKind::Redstone,
                            Some("clock") => ScreenModuleKind::Clock,
                            Some("counter") => ScreenModuleKind::Counter,
                            Some("energy") => ScreenModuleKind::Energy,
                            Some("fluid") => ScreenModuleKind::Fluid,
                            Some("inventory") => ScreenModuleKind::Inventory,
                            Some("machineinfo") => ScreenModuleKind::MachineInfo,
                            Some("button") => ScreenModuleKind::Button,
                            _ => ScreenModuleKind::Text,
                        },
                        line: read_text(body, "line").unwrap_or_default(),
                        color: u32::try_from(read_int_or(body, "color", 0x00ff_ffff))
                            .unwrap_or(0x00ff_ffff),
                        align_left: read_int_or(body, "align", 0) == 0,
                        large: read_flag(body, "large"),
                        channel: read_int_or(body, "channel", REDSTONE_CHANNEL_UNSET),
                        analog: read_flag(body, "analog"),
                        target: match (tag(body, "x"), tag(body, "y"), tag(body, "z")) {
                            (Some(Tag::Int(x)), Some(Tag::Int(y)), Some(Tag::Int(z))) => {
                                Some([*x, *y, *z])
                            }
                            _ => None,
                        },
                        side: ModuleSide::from_index(read_int_or(body, "side", 0))
                            .unwrap_or_default(),
                        slots: [
                            read_int_or(body, "slot1", -1),
                            read_int_or(body, "slot2", -1),
                            read_int_or(body, "slot3", -1),
                            read_int_or(body, "slot4", -1),
                        ],
                        tag: read_int_or(body, "tag", 0),
                        toggle: read_flag(body, "toggle"),
                        held: read_flag(body, "held"),
                        plus: read_flag(body, "plus"),
                    });
                }
            }
        }
    }
    modules
}

/// Slice 47: write the screen's module list into its saved compound.
fn write_screen_modules(nbt: &mut Compound, modules: &[Option<ScreenModule>]) {
    let items: Vec<Tag> = modules
        .iter()
        .enumerate()
        .filter_map(|(slot, module)| {
            module.as_ref().map(|module| {
                let mut body = Compound::new();
                write_int(&mut body, "slot", i32::try_from(slot).unwrap_or(-1));
                write_text(
                    &mut body,
                    "kind",
                    match module.kind {
                        ScreenModuleKind::Text => "text",
                        ScreenModuleKind::Redstone => "redstone",
                        ScreenModuleKind::Clock => "clock",
                        ScreenModuleKind::Counter => "counter",
                        ScreenModuleKind::Energy => "energy",
                        ScreenModuleKind::Fluid => "fluid",
                        ScreenModuleKind::Inventory => "inventory",
                        ScreenModuleKind::MachineInfo => "machineinfo",
                        ScreenModuleKind::Button => "button",
                    },
                );
                write_text(&mut body, "line", &module.line);
                write_int(&mut body, "color", module.color as i32);
                write_int(&mut body, "align", i32::from(!module.align_left));
                write_flag(&mut body, "large", module.large);
                write_int(&mut body, "channel", module.channel);
                write_flag(&mut body, "analog", module.analog);
                if let Some(target) = module.target {
                    write_int(&mut body, "x", target[0]);
                    write_int(&mut body, "y", target[1]);
                    write_int(&mut body, "z", target[2]);
                }
                write_int(&mut body, "side", module.side.index());
                write_flag(&mut body, "plus", module.plus);
                if module.kind == ScreenModuleKind::Inventory {
                    for (index, configured) in module.slots.iter().enumerate() {
                        write_int(
                            &mut body,
                            match index {
                                0 => "slot1",
                                1 => "slot2",
                                2 => "slot3",
                                _ => "slot4",
                            },
                            *configured,
                        );
                    }
                }
                if module.kind == ScreenModuleKind::MachineInfo {
                    write_int(&mut body, "tag", module.tag);
                }
                if module.kind == ScreenModuleKind::Button {
                    write_flag(&mut body, "toggle", module.toggle);
                    write_flag(&mut body, "held", module.held);
                }
                Tag::Compound(body)
            })
        })
        .collect();
    put(nbt, KEY_SCREEN_MODULES, Tag::List(items));
}

/// Slice 47: the screen's harness readout — its module list as parsed text.
/// Slice 51 resolves a redstone module's channel against the world's channel
/// table (`RedstoneChannels.getOrCreateChannel(channel).getValue()`; an
/// unknown channel is a fresh 0 channel) and prints the client's display text.
/// Slice 52 resolves a clock module's time from the level's day time.
/// Slice 53 resolves a counter module's count through `counter_value` (the
/// command's lookup of the referenced counter block; `None` when it is gone).
/// Slice 55 resolves a fluid module's amount and capacity like the energy's:
/// per slot from `resolved_values`.
/// Slice 56: one inventory module's resolved target read - the handler's slot
/// count and the four configured slots' stacks (`InventoryScreenModule.
/// getData`: `IItemHandler.getSlots()` and `getStackInSlot(slotN)`), keyed by
/// module slot in `screen_readout`'s `inventories` list.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct InventoryView {
    slots: usize,
    stacks: [Option<(String, i32)>; 4],
}

#[expect(
    clippy::too_many_arguments,
    reason = "the readout carries the module list plus each resolved world value and the harness nonce"
)]
fn screen_readout(
    pos: [i32; 3],
    modules: &[Option<ScreenModule>],
    channels: &RedstoneChannels,
    day_time: Option<i64>,
    counter_value: impl Fn([i32; 3]) -> Option<i32>,
    resolved_values: &[(usize, [u32; 2])],
    inventories: &[(usize, InventoryView)],
    powered: bool,
    lasthit: Option<&HitRecord>,
    nonce: Option<&str>,
) -> String {
    let mut parts: Vec<String> = Vec::new();
    for (slot, module) in modules.iter().enumerate() {
        if let Some(module) = module {
            parts.push(match module.kind {
                ScreenModuleKind::Text => format!(
                    "[{slot}]=text:\"{}\" color={:06x} align={} large={}",
                    module.line,
                    module.color & 0x00ff_ffff,
                    if module.align_left { "left" } else { "other" },
                    module.large,
                ),
                ScreenModuleKind::Redstone => {
                    if module.channel == REDSTONE_CHANNEL_UNSET {
                        // Slice 65: the block-monitor mode. An unset target
                        // reads as upstream's invalid pos (no data, 0); the
                        // active rule is the 64-block range check.
                        let active = module
                            .target
                            .is_some_and(|target| redstone_monitor_module_active(pos, target));
                        let value = if active {
                            resolved_values
                                .iter()
                                .find(|(resolved_slot, _)| *resolved_slot == slot)
                                .map(|(_, pair)| i32::try_from(pair[0]).unwrap_or(0))
                                .unwrap_or(0)
                        } else {
                            0
                        };
                        let target = match module.target {
                            Some(target) => format!("{},{},{}", target[0], target[1], target[2]),
                            None => "none".to_owned(),
                        };
                        format!(
                            "[{slot}]=redstone:channel={} target={target} side={} active={active} value={value} analog={} text={}",
                            module.channel,
                            module.side.name(),
                            module.analog,
                            redstone_module_text(value, module.analog),
                        )
                    } else {
                        let value = channels.value(module.channel).unwrap_or(0);
                        format!(
                            "[{slot}]=redstone:channel={} value={value} analog={} text={}",
                            module.channel,
                            module.analog,
                            redstone_module_text(value, module.analog),
                        )
                    }
                }
                ScreenModuleKind::Clock => {
                    let time = day_time.map_or_else(|| "none".to_owned(), clock_module_time);
                    format!(
                        "[{slot}]=clock:\"{}\" time={time} text=\"{}\" large={}",
                        module.line,
                        day_time.map_or_else(
                            || "none".to_owned(),
                            |t| clock_module_text(&module.line, t)
                        ),
                        module.large,
                    )
                }
                ScreenModuleKind::Counter => match module.target {
                    None => format!(
                        "[{slot}]=counter:\"{}\" target=none active=false count=invalid",
                        module.line
                    ),
                    Some(target) => {
                        // Slice 61: the plus module is active whatever the
                        // distance (upstream's validate answers withActive(true)
                        // for isPlus before the range check).
                        let active = if module.plus {
                            counterplus_module_active()
                        } else {
                            counter_module_active(pos, target)
                        };
                        let plus = if module.plus { " plus=true" } else { "" };
                        // Upstream's client shows 0 when getData is null
                        // (inactive, unloaded or not a counter) and <invalid>
                        // only for an unset position.
                        let count = if active {
                            counter_value(target).unwrap_or(0).to_string()
                        } else {
                            "0".to_owned()
                        };
                        format!(
                            "[{slot}]=counter:\"{}\" target={},{},{}{plus} active={active} count={count}",
                            module.line, target[0], target[1], target[2]
                        )
                    }
                },
                ScreenModuleKind::Energy => match module.target {
                    None => format!(
                        "[{slot}]=energy:\"{}\" target=none active=false amount=invalid",
                        module.line
                    ),
                    Some(target) => {
                        // Slice 59: the plus module is active whatever the
                        // distance (upstream's validate answers withActive(true)
                        // for isPlus before the range check).
                        let active = if module.plus {
                            energyplus_module_active()
                        } else {
                            energy_module_active(pos, target)
                        };
                        let plus = if module.plus { " plus=true" } else { "" };
                        let resolved = if active {
                            resolved_values
                                .iter()
                                .find(|(resolved_slot, _)| *resolved_slot == slot)
                                .map(|(_, value)| *value)
                        } else {
                            None
                        };
                        // Upstream's client shows 0 when getData is null
                        // (inactive, unloaded or not an energy block) and
                        // <invalid> only for an unset position.
                        match resolved {
                            Some([amount, max]) => format!(
                                "[{slot}]=energy:\"{}\" target={},{},{} side={}{plus} active={active} amount={amount} max={max}",
                                module.line,
                                target[0],
                                target[1],
                                target[2],
                                module.side.name(),
                            ),
                            None => format!(
                                "[{slot}]=energy:\"{}\" target={},{},{} side={}{plus} active={active} amount=0 max=0",
                                module.line,
                                target[0],
                                target[1],
                                target[2],
                                module.side.name(),
                            ),
                        }
                    }
                },
                ScreenModuleKind::Fluid => match module.target {
                    None => format!(
                        "[{slot}]=fluid:\"{}\" target=none active=false amount=invalid",
                        module.line
                    ),
                    Some(target) => {
                        // Slice 60: the plus module is active whatever the
                        // distance (upstream's validate answers withActive(true)
                        // for isPlus before the range check).
                        let active = if module.plus {
                            fluidplus_module_active()
                        } else {
                            fluid_module_active(pos, target)
                        };
                        let plus = if module.plus { " plus=true" } else { "" };
                        let resolved = if active {
                            resolved_values
                                .iter()
                                .find(|(resolved_slot, _)| *resolved_slot == slot)
                                .map(|(_, value)| *value)
                        } else {
                            None
                        };
                        // Upstream's client shows 0 when getData is null
                        // (inactive, unloaded or not a fluid block) and
                        // <invalid> only for an unset position.
                        match resolved {
                            Some([amount, max]) => format!(
                                "[{slot}]=fluid:\"{}\" target={},{},{}{plus} active={active} amount={amount} max={max}",
                                module.line, target[0], target[1], target[2],
                            ),
                            None => format!(
                                "[{slot}]=fluid:\"{}\" target={},{},{}{plus} active={active} amount=0 max=0",
                                module.line, target[0], target[1], target[2],
                            ),
                        }
                    }
                },
                ScreenModuleKind::Inventory => match module.target {
                    None => format!("[{slot}]=inventory:target=none active=false slots=invalid"),
                    Some(target) => {
                        // Slice 62: the plus module is active whatever the
                        // distance (upstream's validate answers withActive(true)
                        // for isPlus before the range check).
                        let active = if module.plus {
                            inventoryplus_module_active()
                        } else {
                            inventory_module_active(pos, target)
                        };
                        let plus = if module.plus { " plus=true" } else { "" };
                        let empty = InventoryView::default();
                        // Upstream's client shows no stacks when getData is
                        // null (inactive, unloaded or not a container).
                        let view = if active {
                            inventories
                                .iter()
                                .find(|(resolved_slot, _)| *resolved_slot == slot)
                                .map_or(&empty, |(_, view)| view)
                        } else {
                            &empty
                        };
                        let mut text = format!(
                            "[{slot}]=inventory:target={},{},{}{plus} active={active} slots={}",
                            target[0], target[1], target[2], view.slots
                        );
                        for (cell, stack) in view.stacks.iter().enumerate() {
                            text.push(' ');
                            text.push_str(&inventory_cell(module.slots[cell], stack.as_ref()));
                        }
                        text
                    }
                },
                ScreenModuleKind::MachineInfo => match module.target {
                    None => format!(
                        "[{slot}]=machineinfo:\"{}\" target=none active=false tag={} value=\"<invalid>\" energy=0 max=0 progress=0",
                        module.line, module.tag
                    ),
                    Some(target) => {
                        let active = machineinfo_module_active(pos, target);
                        let resolved = if active {
                            resolved_values
                                .iter()
                                .find(|(resolved_slot, _)| *resolved_slot == slot)
                                .map(|(_, value)| *value)
                        } else {
                            None
                        };
                        let [amount, max] = resolved.unwrap_or([0, 0]);
                        // Upstream's client shows "<invalid>" when getData is
                        // null (inactive, unloaded or not a machine) and the
                        // tag's own string otherwise ("[BAD TAG]" included).
                        let value = if resolved.is_some() {
                            machineinfo_value(module.tag, amount, max)
                        } else {
                            "<invalid>".to_owned()
                        };
                        format!(
                            "[{slot}]=machineinfo:\"{}\" target={},{},{} active={active} tag={} value=\"{value}\" energy={amount} max={max} progress={}",
                            module.line,
                            target[0],
                            target[1],
                            target[2],
                            module.tag,
                            machineinfo_progress(amount, max),
                        )
                    }
                },
                ScreenModuleKind::Button => {
                    let value = channels.value(module.channel).unwrap_or(0);
                    let state = match button_module_state(channels, module) {
                        Some(true) => "on",
                        Some(false) => "off",
                        None => "none",
                    };
                    format!(
                        "[{slot}]=button:\"{}\" channel={} toggle={} held={} value={value} state={state}",
                        module.line, module.channel, module.toggle, module.held,
                    )
                }
            });
        }
    }
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    let list = parts
        .iter()
        .fold(String::new(), |acc, part| format!("{acc} {part}"));
    let hit = lasthit.map_or_else(String::new, |hit| {
        format!(" lasthit={:?}@{:?} count={}", hit.from, hit.face, hit.count)
    });
    format!(
        "/rftoolsutility: screen at {pos:?}: modules={} powered={powered}{list}{hit}{suffix}",
        parts.len()
    )
}

/// Slice 58/64: write a button module into the screen at `pos` and press it - the GUI-less
/// equivalent of inserting the module into a screen slot and clicking the button. The channel
/// table the press writes is the screen's saved one (slice 18). Shared by `screen-button`
/// (explicit channel/toggle/line) and `screen-button-held` (the held module's own data).
#[expect(
    clippy::too_many_arguments,
    reason = "the command's fields plus the screen position and the readout nonce"
)]
fn press_screen_button(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    slot: i32,
    channel: i32,
    toggle: bool,
    line: &str,
    nonce: Option<&str>,
    command: &str,
) -> Flow {
    let Some(entity) = machine_at(&*host, level, pos, SCREEN) else {
        feedback(host, "No screen there.");
        return Flow::Cancel;
    };
    let Some(mut data) = entity.data(&*host) else {
        feedback(host, "No screen there.");
        return Flow::Cancel;
    };
    let mut modules = screen_modules_of(&data);
    let slot_usize = usize::try_from(slot).unwrap_or(usize::MAX);
    match screen_set_button(&mut modules, slot_usize, channel, toggle, line) {
        Ok(()) => {
            // The GUI-less press: the module's own mouse click on the channel
            // table this screen's save persists (slice 18).
            let mut channels = load_channels(&*host);
            let pressed = match modules.get_mut(slot_usize) {
                Some(Some(module)) => button_press(&mut channels, module),
                _ => Err("no module there".to_owned()),
            };
            if let Err(error) = pressed {
                let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
                feedback(
                    host,
                    &format!("/rftoolsutility: {command} refused: {error}{suffix}"),
                );
                return Flow::Cancel;
            }
            save_channels(&*host, &channels);
            let powered = read_flag(&data, KEY_SCREEN_POWERED);
            let lasthit = screen_lasthit_of(&data);
            let day_time = level.day_time(&*host);
            write_screen_modules(&mut data, &modules);
            let _ = entity.replace_data(host, data);
            let resolved = resolved_modules(host, level, pos, &modules);
            let inventories = resolved_inventories(host, level, pos, &modules);
            let line = screen_readout(
                pos,
                &modules,
                &channels,
                day_time,
                |target| counter_at(&*host, level, target),
                &resolved,
                &inventories,
                powered,
                lasthit.as_ref(),
                nonce,
            );
            feedback(host, &line);
        }
        Err(error) => {
            let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
            feedback(
                host,
                &format!("/rftoolsutility: {command} refused: {error}{suffix}"),
            );
        }
    }
    Flow::Cancel
}

/// Slice 53: the counter count a screen module resolves at `target` - the
/// referenced counter block's running current, or `None` when no counter
/// stands there (upstream's `getData` null, which the client renders as 0).
fn counter_at(host: &dyn Host, level: LevelRef, target: [i32; 3]) -> Option<i32> {
    machine_at(host, level, target, COUNTER)
        .and_then(|entity| entity.data(host))
        .map(|nbt| counter_data(&nbt).current)
}

/// Slice 54: the energy a screen module resolves at `target` through `side` -
/// the target block's `ENERGY` capability (upstream's `EnergyTools.
/// isEnergyTE` then `getEnergyLevelMulti`), as [amount, capacity]; `None` when
/// no provider answers there (upstream's `getData` null, which the client
/// renders as 0).
fn energy_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    target: [i32; 3],
    side: Option<Direction>,
) -> Option<[u32; 2]> {
    let handler = level.capability(host, &ENERGY, target, side)?;
    Some([handler.amount(host), handler.capacity(host)])
}

/// Slice 54: every active energy module's resolved [amount, capacity], keyed
/// by slot. Inactive modules (beyond 64 blocks) are skipped, as upstream's
/// `getData` returns null for them. Slice 57 resolves the machine information
/// modules here too - the same `ENERGY` capability, but with no side, as
/// upstream's machine-info `getData` passes null (the crafter's buffer answers
/// every side).
fn resolved_energy(
    host: &mut dyn ServerHost,
    level: LevelRef,
    screen_pos: [i32; 3],
    modules: &[Option<ScreenModule>],
) -> Vec<(usize, [u32; 2])> {
    let mut values = Vec::new();
    for (slot, module) in modules.iter().enumerate() {
        let Some(module) = module else { continue };
        if !matches!(
            module.kind,
            ScreenModuleKind::Energy | ScreenModuleKind::MachineInfo
        ) {
            continue;
        }
        let Some(target) = module.target else {
            continue;
        };
        let active = match module.kind {
            ScreenModuleKind::MachineInfo => machineinfo_module_active(screen_pos, target),
            // Slice 59: a plus energy module is active whatever the distance.
            ScreenModuleKind::Energy if module.plus => energyplus_module_active(),
            _ => energy_module_active(screen_pos, target),
        };
        if !active {
            continue;
        }
        let side = match module.kind {
            ScreenModuleKind::MachineInfo => None,
            _ => Some(side_direction(module.side)),
        };
        if let Some(value) = energy_at(host, level, target, side) {
            values.push((slot, value));
        }
    }
    values
}

/// Slice 55: the fluid a screen module resolves at `target` - the target
/// block's `FLUIDS` capability, unsided like upstream's
/// `getFluidCapabilitySafe(te)` - as tank 0's [amount, capacity]
/// (`FluidBarScreenModule.getData` reads `getFluidInTank(0)` and
/// `getTankCapacity(0)`); `None` when no provider answers there or it has no
/// tank (upstream's `getData` null, which the client renders as 0).
fn fluid_at(host: &mut dyn ServerHost, level: LevelRef, target: [i32; 3]) -> Option<[u32; 2]> {
    let handler = level.capability(host, &FLUIDS, target, None)?;
    if handler.size(host) == 0 {
        return None;
    }
    let amount = handler.amount(host, 0);
    // The pin asks capacity per resource, so an empty tank (which names none)
    // reads max 0 where upstream's getTankCapacity(0) would still answer the
    // tank's size. Recorded in notes.md.
    let max = handler
        .resource(host, 0)
        .map_or(0, |resource| handler.capacity(host, 0, &resource));
    Some([amount, max])
}

/// Slice 55: every active fluid module's resolved [amount, capacity], keyed
/// by slot. Inactive modules (beyond 64 blocks) are skipped, as upstream's
/// `getData` returns null for them.
fn resolved_fluids(
    host: &mut dyn ServerHost,
    level: LevelRef,
    screen_pos: [i32; 3],
    modules: &[Option<ScreenModule>],
) -> Vec<(usize, [u32; 2])> {
    let mut values = Vec::new();
    for (slot, module) in modules.iter().enumerate() {
        let Some(module) = module else { continue };
        if module.kind != ScreenModuleKind::Fluid {
            continue;
        }
        let Some(target) = module.target else {
            continue;
        };
        // Slice 60: a plus fluid module is active whatever the distance.
        let active = if module.plus {
            fluidplus_module_active()
        } else {
            fluid_module_active(screen_pos, target)
        };
        if !active {
            continue;
        }
        if let Some(value) = fluid_at(host, level, target) {
            values.push((slot, value));
        }
    }
    values
}

/// Slice 55/65: every screen module's world-resolved values by slot - the
/// energy and fluid modules' `[amount, capacity]` pairs and the redstone
/// block-monitor's `[signal, 0]` (a slot holds one module kind, so the kind
/// decides how the pair is read).
fn resolved_modules(
    host: &mut dyn ServerHost,
    level: LevelRef,
    screen_pos: [i32; 3],
    modules: &[Option<ScreenModule>],
) -> Vec<(usize, [u32; 2])> {
    let mut values = resolved_energy(host, level, screen_pos, modules);
    values.extend(resolved_fluids(host, level, screen_pos, modules));
    values.extend(resolved_redstones(host, level, screen_pos, modules));
    values
}

/// Slice 65: every active block-monitor module's signal, keyed by slot
/// (`RedstoneScreenModule.getData` with channel -1: the block beside the target
/// on the module's side, asked for the signal toward the target). The signal
/// rides the first cell of the shared pair; the second stays 0.
fn resolved_redstones(
    host: &mut dyn ServerHost,
    level: LevelRef,
    screen_pos: [i32; 3],
    modules: &[Option<ScreenModule>],
) -> Vec<(usize, [u32; 2])> {
    let mut values = Vec::new();
    for (slot, module) in modules.iter().enumerate() {
        let Some(module) = module else { continue };
        if module.kind != ScreenModuleKind::Redstone || module.channel != REDSTONE_CHANNEL_UNSET {
            continue;
        }
        let Some(target) = module.target else {
            continue;
        };
        if !redstone_monitor_module_active(screen_pos, target) {
            continue;
        }
        let (query_pos, query_side) = redstone_monitor_query(target, module.side);
        let value = level
            .signal(&*host, query_pos, side_direction(query_side))
            .unwrap_or(0);
        values.push((slot, [u32::try_from(value).unwrap_or(0), 0]));
    }
    values
}

/// Slice 56: every active inventory module's resolved container read, keyed by
/// slot. Inactive modules (beyond 64 blocks) are skipped, as upstream's
/// `getData` returns null for them; a target with no item handler is skipped
/// too, which the readout renders as a 0-slot view.
fn resolved_inventories(
    host: &mut dyn ServerHost,
    level: LevelRef,
    screen_pos: [i32; 3],
    modules: &[Option<ScreenModule>],
) -> Vec<(usize, InventoryView)> {
    let mut values = Vec::new();
    for (slot, module) in modules.iter().enumerate() {
        let Some(module) = module else { continue };
        if module.kind != ScreenModuleKind::Inventory {
            continue;
        }
        let Some(target) = module.target else {
            continue;
        };
        // Slice 62: a plus inventory module is active whatever the distance.
        let active = if module.plus {
            inventoryplus_module_active()
        } else {
            inventory_module_active(screen_pos, target)
        };
        if !active {
            continue;
        }
        // Upstream reads the block entity's item capability with no side
        // (`CapabilityTools.getItemCapabilitySafe(te)`); the pin's unsided
        // lookup is the container as one side reaches it, all slots for a mod
        // block's `ModContainer`.
        let Some(handler) = level.capability(host, &ITEMS, target, None) else {
            continue;
        };
        let size = handler.size(host);
        let mut stacks: [Option<(String, i32)>; 4] = Default::default();
        for (cell, configured) in module.slots.iter().enumerate() {
            let Some(index) = inventory_slot_index(*configured, size) else {
                continue;
            };
            if let Some(resource) = handler.resource(host, index) {
                stacks[cell] = Some((
                    resource.item().id(&*host),
                    handler.amount(host, index) as i32,
                ));
            }
        }
        values.push((
            slot,
            InventoryView {
                slots: size,
                stacks,
            },
        ));
    }
    values
}

/// Slice 56: one inventory module cell as the readout prints it - the stack a
/// configured slot shows (`[3]=minecraft:oak_planks x1`) or the empty cell.
fn inventory_cell(index: i32, stack: Option<&(String, i32)>) -> String {
    match stack {
        Some((id, count)) => format!("[{index}]={id} x{count}"),
        None => format!("[{index}]=-"),
    }
}

/// Slice 54: the pin `Direction` a saved module side names (the two enums
/// share the pin's six faces).
fn side_direction(side: ModuleSide) -> Direction {
    match side {
        ModuleSide::Down => Direction::Down,
        ModuleSide::Up => Direction::Up,
        ModuleSide::North => Direction::North,
        ModuleSide::South => Direction::South,
        ModuleSide::West => Direction::West,
        ModuleSide::East => Direction::East,
    }
}

/// Slice 47: the screen's block-entity part. The subset carries no tick and
/// no menu (modules are written by harness command, the buffer precedent);
/// the part exists so the block entity type carries its saved modules.
struct ScreenPart;

#[mod_api::horizon_part]
impl BlockPart for ScreenPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ScreenPart {}

/// Slice 48: the controller's connected-screen list out of its saved
/// compound (a list of `{x, y, z}` compounds; upstream persists parallel
/// screensx/y/z arrays with the same semantics).
fn controller_screens_of(nbt: &Compound) -> Vec<[i32; 3]> {
    let mut screens = Vec::new();
    if let Some(Tag::List(items)) = tag(nbt, KEY_CONTROLLER_SCREENS) {
        for item in items {
            if let Tag::Compound(body) = item {
                screens.push([
                    read_int_or(body, "x", 0),
                    read_int_or(body, "y", 0),
                    read_int_or(body, "z", 0),
                ]);
            }
        }
    }
    screens
}

/// Slice 48: write the controller's connected-screen list into its compound.
fn write_controller_screens(nbt: &mut Compound, screens: &[[i32; 3]]) {
    let items: Vec<Tag> = screens
        .iter()
        .map(|pos| {
            let mut body = Compound::new();
            write_int(&mut body, "x", pos[0]);
            write_int(&mut body, "y", pos[1]);
            write_int(&mut body, "z", pos[2]);
            Tag::Compound(body)
        })
        .collect();
    put(nbt, KEY_CONTROLLER_SCREENS, Tag::List(items));
}

/// Slice 48: the controller's harness readout — stored energy and its list.
fn screen_controller_readout(
    pos: [i32; 3],
    energy: i32,
    screens: &[[i32; 3]],
    nonce: Option<&str>,
) -> String {
    let list = screens
        .iter()
        .fold(String::new(), |acc, screen| format!("{acc} {screen:?}"));
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "/rftoolsutility: screen-controller at {pos:?}: energy={energy}/{CONTROLLER_CAPACITY} screens={}{list}{suffix}",
        screens.len()
    )
}

/// Slice 48: the controller's energy domain (`GenericEnergyStorage(this, true,
/// 60000, 1000)` upstream): fill only, every face, the `energy` int.
fn screen_controller_energy() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: CONTROLLER_CAPACITY,
        max_insert: 1000,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// Slice 48: the controller's 20-tick pass (`tickServer`): resolve each
/// linked screen's module cost, power what fits in link order, consume the
/// total once, prune screens that are gone, and write each screen's
/// powered flag (the beamer's neighbour-BE write precedent).
fn screen_controller_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let Some(level) = ticking_level(&*host) else {
        return;
    };
    let Some(time) = level.game_time(&*host) else {
        return;
    };
    if time.rem_euclid(20) != 0 {
        return;
    }
    let energy = read_int_or(&event.entity.nbt, KEY_ENERGY, 0).clamp(0, CONTROLLER_CAPACITY);
    let linked = controller_screens_of(&event.entity.nbt);
    let mut kept: Vec<[i32; 3]> = Vec::new();
    let mut costs: Vec<i32> = Vec::new();
    let mut entities: Vec<BlockEntityRef> = Vec::new();
    for screen_pos in linked {
        if let Some(entity) = machine_at(&*host, level, screen_pos, SCREEN)
            && let Some(data) = entity.data(&*host)
        {
            costs.push(screen_pass_cost(&screen_modules_of(&data)));
            kept.push(screen_pos);
            entities.push(entity);
        }
    }
    let (remaining, powered) = controller_pass(energy, &costs);
    write_int(&mut event.entity.nbt, KEY_ENERGY, remaining);
    write_controller_screens(&mut event.entity.nbt, &kept);
    for (entity, on) in entities.iter().zip(&powered) {
        if let Some(mut data) = entity.data(&*host) {
            write_flag(&mut data, KEY_SCREEN_POWERED, *on);
            let _ = entity.replace_data(host, data);
        }
    }
}

/// Slice 48: the screen controller's part (ticking; the pass above).
struct ScreenControllerPart;

#[mod_api::horizon_part]
impl BlockPart for ScreenControllerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ScreenControllerPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        screen_controller_tick(host, event);
    }
}

/// Slice 49: one hit forwarded to a screen (`ScreenHitBlock.doAttack`):
/// the hitblock it came from, the face struck, and how many hits landed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct HitRecord {
    from: [i32; 3],
    face: [i32; 3],
    count: i32,
}

/// Slice 49: the screen's last forwarded hit out of its saved compound.
fn screen_lasthit_of(nbt: &Compound) -> Option<HitRecord> {
    let Tag::Compound(body) = tag(nbt, KEY_SCREEN_LASTHIT)? else {
        return None;
    };
    Some(HitRecord {
        from: [
            read_int_or(body, "x", 0),
            read_int_or(body, "y", 0),
            read_int_or(body, "z", 0),
        ],
        face: [
            read_int_or(body, "fx", 0),
            read_int_or(body, "fy", 0),
            read_int_or(body, "fz", 0),
        ],
        count: read_int_or(body, "count", 0),
    })
}

/// Slice 49: write the screen's last forwarded hit into its saved compound.
fn write_screen_lasthit(nbt: &mut Compound, hit: &HitRecord) {
    let mut body = Compound::new();
    write_int(&mut body, "x", hit.from[0]);
    write_int(&mut body, "y", hit.from[1]);
    write_int(&mut body, "z", hit.from[2]);
    write_int(&mut body, "fx", hit.face[0]);
    write_int(&mut body, "fy", hit.face[1]);
    write_int(&mut body, "fz", hit.face[2]);
    write_int(&mut body, "count", hit.count);
    put(nbt, KEY_SCREEN_LASTHIT, Tag::Compound(body));
}

/// Slice 49: the hitblock's stored offset (`dx/dy/dz`, upstream defaults 0).
fn hitblock_offset_of(nbt: &Compound) -> [i32; 3] {
    [
        read_int_or(nbt, "dx", 0),
        read_int_or(nbt, "dy", 0),
        read_int_or(nbt, "dz", 0),
    ]
}

/// Slice 49: the hitblock harness readout — its stored offset and hit count.
fn hitblock_readout(pos: [i32; 3], offset: [i32; 3], hits: i32, nonce: Option<&str>) -> String {
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "/rftoolsutility: hitblock at {pos:?}: dx={} dy={} dz={} hits={hits}{suffix}",
        offset[0], offset[1], offset[2]
    )
}

/// Slice 49: the hitblock's part. No tick and no menu (the offset is written
/// by harness command, the count by the forwarding handler below).
struct HitblockPart;

#[mod_api::horizon_part]
impl BlockPart for HitblockPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for HitblockPart {}

/// Slice 50: the screen reference a link/tablet stack carries, out of its
/// `screenlink_data` compound (`None` when unlinked).
fn tablet_link_of(stack: &ItemStack) -> Option<TabletLink> {
    let patch = stack.components().map(|components| components.as_nbt())?;
    let Tag::Compound(body) = tag(patch, SCREENLINK_COMPONENT)? else {
        return None;
    };
    tablet_link_of_body(body)
}

/// Slice 50: the reference out of its compound body alone.
fn tablet_link_of_body(body: &Compound) -> Option<TabletLink> {
    Some(TabletLink {
        dimension: read_text(body, "dim")?,
        pos: read_pos(body, "pos")?,
    })
}

/// Slice 50: the compound body a link writes (empty when unlinked).
fn tablet_link_body(link: Option<&TabletLink>) -> Compound {
    let mut body = Compound::new();
    if let Some(link) = link {
        write_text(&mut body, "dim", &link.dimension);
        write_pos(&mut body, "pos", link.pos);
    }
    body
}

/// Slice 50: write the screen reference onto a stack as its component patch
/// (an empty body clears it, upstream's `clearPositionInModule`).
fn write_tablet_link(stack: &mut ItemStack, link: Option<&TabletLink>) {
    let mut patch = Compound::new();
    put(
        &mut patch,
        SCREENLINK_COMPONENT,
        Tag::Compound(tablet_link_body(link)),
    );
    let _ = stack.apply_components(&patch);
}

/// Slice 50: the tablet harness readout — the referenced screen and its
/// first text line, or `none` when unlinked.
fn tablet_readout(link: Option<&TabletLink>, line: Option<&str>, nonce: Option<&str>) -> String {
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    match link {
        Some(link) => format!(
            "/rftoolsutility: tablet screen={}@{:?} line={}{suffix}",
            link.dimension,
            link.pos,
            line.unwrap_or("none"),
        ),
        None => format!("/rftoolsutility: tablet screen=none{suffix}"),
    }
}

/// Slice 50: the held tablet or link item (main hand first, then offhand —
/// upstream's tablet contains the link item; here either held item carrying
/// the component resolves, recorded deviation).
fn held_tablet(host: &dyn ServerHost, player: PlayerRef) -> Option<(Hand, ItemStack)> {
    [Hand::Main, Hand::Off].into_iter().find_map(|hand| {
        let held = host
            .living(player.entity())
            .and_then(|living| living.hand_item(host, hand))?;
        let id = held.item().id(host);
        (id == TABLET || id == SCREEN_LINK).then_some((hand, held))
    })
}

/// Slice 50/72/76: the first rendered line of the screen a tablet reference
/// resolves to in its dimension (cross-level read, the analyzer precedent).
/// Slice 72 resolves a redstone module against the world channel table; slice
/// 76 resolves a block-monitor module's level signal exactly as the screen
/// readout does (`resolved_redstones`, the screen's own level).
fn tablet_screen_line(host: &mut dyn ServerHost, link: &TabletLink) -> Option<String> {
    let level = level_of(&*host, &link.dimension)?;
    let entity = machine_at(&*host, level, link.pos, SCREEN)?;
    let data = entity.data(&*host)?;
    let modules = screen_modules_of(&data);
    let channels = load_channels(&*host);
    let monitor_signals: Vec<(usize, i32)> = resolved_redstones(host, level, link.pos, &modules)
        .into_iter()
        .map(|(slot, value)| (slot, i32::try_from(value[0]).unwrap_or(0)))
        .collect();
    tablet_line(&modules, &channels, &monitor_signals)
}

/// Slice 50: the screen-link item's part (`ScreenLinkItem.useOn:140-163`):
/// a click on a screen stores that screen's reference on the stack (through
/// the deferred hand queue, the probe precedent); any other block clears it.
struct ScreenLinkPart;

#[mod_api::horizon_part]
impl ItemPart for ScreenLinkPart {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = host.player(event.player)?;
        let Some(level) = player.level(&*host) else {
            return Some(InteractionResult::Pass);
        };
        let link = if machine_at(&*host, level, event.pos, SCREEN).is_some() {
            level.dimension().id(&*host).map(|dimension| TabletLink {
                dimension,
                pos: event.pos,
            })
        } else {
            None
        };
        let mut next = event.stack.clone();
        write_tablet_link(&mut next, link.as_ref());
        queue_porter_stack(host, player, event.hand, event.stack.clone(), next);
        Some(InteractionResult::Success)
    }
}

/// The teleport probe's ItemPart (`TeleportProbeItem`). Upstream's `use`
/// opens the receiver-list GUI on the client (`GuiTeleportProbe`, fed by
/// `PacketGetAllReceivers` from the destination registry this port does not
/// have); the server side is a no-op. This port's GUI-less shape (the
/// brief's slice-44 gate): a click **on a dialed matter transmitter**
/// snapshots its stored destination and that destination's readiness
/// (`check_receiver_status`, the analyzer's own check) onto the probe,
/// through the deferred hand queue (a write inside the click's own
/// transaction is undone — the slice-2/41 finding). An undialed transmitter
/// and any other block are inert: no write, the prior probe kept. The
/// receiver-list GUI and its force-teleport double-click are not ported
/// (recorded gap in the slice-44 notes).
struct ProbePart;

#[mod_api::horizon_part]
impl ItemPart for ProbePart {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = host.player(event.player)?;
        let Some(level) = player.level(&*host) else {
            return Some(InteractionResult::Pass);
        };
        let entity = transmitter_at(&*host, level, event.pos);
        let is_transmitter = entity.is_some();
        let destination = entity
            .and_then(|entity| entity.data(&*host))
            .and_then(|data| {
                match (
                    read_text(&data, KEY_DIAL_DIM),
                    read_pos(&data, KEY_DIAL_POS),
                ) {
                    (Some(dimension), Some(pos)) => Some(Destination { dimension, pos }),
                    _ => None,
                }
            });
        let status = destination
            .as_ref()
            .map_or(AnalyzerStatus::Unknown, |dest| {
                check_receiver_status(host, &dest.dimension, dest.pos)
            });
        let mut data = probe_data_of(event.stack).unwrap_or_default();
        let probed = probe_click(&mut data, is_transmitter, destination.as_ref(), status);
        if probed {
            let mut next = event.stack.clone();
            write_probe(&mut next, &data);
            queue_porter_stack(host, player, event.hand, event.stack.clone(), next);
        }
        Some(if probed {
            InteractionResult::Success
        } else {
            InteractionResult::Pass
        })
    }
}

// ---------------------------------------------------------------------------
// Reading the world
// ---------------------------------------------------------------------------

/// The tank at `pos`, if the block there is ours, read from its own saved compound: a block
/// entity is out of the world while the command or the tick runs, so the engine's fluid table
/// is not the place to read it.
fn tank_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<Tank> {
    let block = level.block(&*host, pos)?;
    if block.id(&*host) != TANK {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    Some(tank_of(&entity.data(&*host)?))
}

/// The tank block's entity at `pos`, when the block there is ours.
fn tank_entity(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Option<BlockEntityRef> {
    let block = level.block(&*host, pos)?;
    (block.id(&*host) == TANK)
        .then(|| host.block_entity(level, pos))
        .flatten()
}

/// Write the tank's fill level into the block state. `set_block_property` writes only when it
/// differs, so the tick does not dirty a chunk that did not change.
fn mirror_level(host: &mut dyn ServerHost, pos: [i32; 3], tank: &Tank) {
    host.set_block_property(pos, KEY_LEVEL, &fill_level(tank.amount).to_string());
}

/// Replace the tank's contents in its own saved compound (`FluidTank.fill`/`drain`'s write).
fn store_tank(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], tank: &Tank) -> bool {
    let Some(entity) = tank_entity(host, level, pos) else {
        return false;
    };
    let Some(mut data) = entity.data(&*host) else {
        return false;
    };
    write_tank(&mut data, tank);
    if entity.replace_data(host, data).is_err() {
        return false;
    }
    mirror_level(host, pos, tank);
    true
}

/// Put `item` in the player's `hand`, as upstream's `player.setItemInHand` does after a
/// container move. The write is the engine's own inventory write (`/item replace`'s), sent to the
/// client with the tick's inventory sync. It runs from `server_tick`, not from the click: both
/// `ItemPlace::PlayerHand.exchange` and this write are undone when the click's own transaction
/// ends at this pin (measured in game).
fn set_hand(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, item: &str) -> bool {
    let Some(key) = Identifier::parse(item)
        .ok()
        .and_then(|id| host.item_key(&id))
    else {
        return false;
    };
    let slot = match hand {
        Hand::Main => u32::try_from(player.selected_slot(&*host).unwrap_or(0)).ok(),
        Hand::Off => Some(40),
    };
    let Some(slot) = slot else {
        return false;
    };
    player
        .set_inventory_slot(&mut *host, slot, Some(ItemStack::of(key)))
        .is_ok()
}

/// The bucket's fill or empty sound and game event at the tank's centre (`FluidUtil` plays them
/// for the move it makes; the port's own move plays the same ones).
fn pour(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    player: PlayerRef,
    fluid: &str,
    pickup: bool,
) {
    let Some(key) = host.fluid_key(fluid) else {
        return;
    };
    let moved = FluidStack::new(key, u32::try_from(BUCKET).unwrap_or(1_000));
    let at = pos.map(|c| f64::from(c) + 0.5);
    fluid_util::trigger_sound_and_game_event(
        host,
        &FluidResource::of(&moved),
        level,
        at,
        Some(player),
        pickup,
    );
}

/// The tank's own bucket move: the tank takes or gives one whole bucket now, and the hand's new
/// container is queued for the next server tick (`PENDING_SWAP`). A refused tank write leaves the
/// hand untouched.
fn bucket_move(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    decision: Click,
    tank: &Tank,
) -> bool {
    let Some(player) = host.player(click.player) else {
        return false;
    };
    let Some(level) = player.level(&*host) else {
        return false;
    };
    let (next, result) = match decision {
        // `bucket_click` only answers `Fill` when a whole bucket fits, so the fill takes all of it.
        Click::Fill { fluid, result } => {
            let mut next = tank.clone();
            next.insert(fluid, BUCKET);
            (next, result)
        }
        Click::Drain { result } => {
            let mut next = tank.clone();
            next.extract(BUCKET);
            (next, result)
        }
        Click::Refused | Click::NotYours => return false,
    };
    if !store_tank(host, level, click.pos, &next) {
        return false;
    }
    // The container the hand becomes is written on the next tick (see `PENDING_SWAP`).
    let expected = click
        .stack
        .map(|stack| stack.item().id(&*host))
        .unwrap_or_default();
    // One swap per hand: a click delivered twice for one action must not stack two swaps.
    PENDING_SWAP
        .lock()
        .expect("the swap queue is never poisoned")
        .insert(
            (player.uuid(), hand_key(click.hand)),
            PendingSwap {
                player: player.uuid(),
                hand: click.hand,
                expected,
                result,
            },
        );
    let (fluid, pickup) = moved_fluid(decision, tank);
    pour(host, level, click.pos, player, fluid, pickup);
    true
}

/// Whether the player's hand holds a fluid container the engine knows: vanilla's buckets and any
/// a mod registered through the item-fluid capability (`FluidUtil`'s own test).
fn is_fluid_container(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand) -> bool {
    ItemPlace::PlayerHand {
        player: player.uuid(),
        hand,
    }
    .capability(host, &ITEM_FLUIDS)
    .is_some()
}

// ---------------------------------------------------------------------------
// The environmental controller (slice 20): its block entity, its area tick and its readout
// ---------------------------------------------------------------------------

/// The jar's `rftoolsutility:syringe` recipe serializes a module recipe
/// (`SyringeBasedRecipe`, slice 46): a shaped pattern whose syringe cell must
/// hold a syringe of the recipe's mob at percent ≥ 100
/// (`SyringeBasedRecipe.matches:62-80`). The kind used to stay inert because
/// `module_template` was not carried and no grid drive existed; both landed
/// in slice 46 (the drive is `/rftoolsutility module-craft`, below). Tag
/// cells (blindness's `c:dyes/black`) are carried as `tag:<id>` markers the
/// grid ids never equal, so that one recipe cannot match here — `matches`
/// has no host to expand tags (recorded sub-block in the slice-46 gate).
#[derive(Clone, Debug, PartialEq, mod_api::Wire)]
struct SyringeValue {
    mob: String,
    syringe_index: usize,
    result: String,
    count: u32,
    width: usize,
    cells: Vec<Option<String>>,
}

/// Decode one carried `rftoolsutility:syringe` recipe file (the shape
/// `SyringeRecipeSerializer` writes upstream: group/pattern/result/mob/
/// syringe). Shared by the kind and the module-craft command.
fn decode_syringe_value(json: &str) -> Result<SyringeValue, String> {
    use mod_api::serde_json::Value;
    let value: Value = mod_api::serde_json::from_str(json).map_err(|e| e.to_string())?;
    let mob = value
        .get("mob")
        .and_then(Value::as_str)
        .ok_or("a syringe recipe needs its mob")?
        .to_owned();
    let syringe_index = value
        .get("syringe")
        .and_then(Value::as_u64)
        .ok_or("a syringe recipe needs its syringe index")? as usize;
    let result_obj = value
        .get("result")
        .ok_or("a syringe recipe needs its result")?;
    let result = result_obj
        .get("id")
        .and_then(Value::as_str)
        .ok_or("a syringe recipe result needs an id")?
        .to_owned();
    let count = result_obj.get("count").and_then(Value::as_u64).unwrap_or(1) as u32;
    let pattern = value
        .get("pattern")
        .ok_or("a syringe recipe needs its pattern")?;
    let Some(rows) = pattern.get("pattern").and_then(Value::as_array) else {
        return Err("a syringe recipe pattern needs its rows".to_owned());
    };
    let key_obj = pattern
        .get("key")
        .ok_or("a syringe recipe pattern needs its key")?;
    let mut key: std::collections::BTreeMap<char, String> = std::collections::BTreeMap::new();
    if let Some(map) = key_obj.as_object() {
        for (ch, ingredient) in map {
            let id = ingredient
                .get("item")
                .and_then(Value::as_str)
                .map_or_else(
                    || {
                        ingredient
                            .get("tag")
                            .and_then(Value::as_str)
                            .map(|tag| format!("tag:{tag}"))
                    },
                    |item| Some(item.to_owned()),
                )
                .ok_or_else(|| format!("syringe recipe key {ch} names no item or tag"))?;
            let mut chars = ch.chars();
            let symbol = chars.next().ok_or("empty syringe recipe key")?;
            if chars.next().is_some() {
                return Err(format!("syringe recipe key {ch} is not one character"));
            }
            key.insert(symbol, id);
        }
    }
    let width = rows
        .iter()
        .map(|row| row.as_str().map_or(0, |line| line.chars().count()))
        .max()
        .unwrap_or(0);
    let height = rows.len();
    let mut cells: Vec<Option<String>> = Vec::with_capacity(width * height);
    for row in rows {
        let line = row
            .as_str()
            .ok_or("a syringe recipe pattern row is not text")?;
        let mut chars = line.chars();
        for _ in 0..width {
            cells.push(match chars.next() {
                None | Some(' ') => None,
                Some(symbol) => Some(
                    key.get(&symbol)
                        .ok_or_else(|| format!("syringe recipe pattern names no key for {symbol}"))?
                        .clone(),
                ),
            });
        }
    }
    Ok(SyringeValue {
        mob,
        syringe_index,
        result,
        count,
        width,
        cells,
    })
}

/// Every item id a carried syringe recipe can name (pattern cells and
/// results, from the jar's 16 files), resolved to keys at registration —
/// a craft-time match takes no host (the refinedstorage `UpgradeKind`
/// pattern).
const SYRINGE_KIND_ITEMS: &[&str] = &[
    "minecraft:golden_apple",
    "minecraft:redstone",
    "minecraft:feather",
    "minecraft:ender_pearl",
    "minecraft:glowstone",
    "minecraft:quartz",
    "minecraft:poisonous_potato",
    "minecraft:rotten_flesh",
    "minecraft:string",
    "minecraft:powered_rail",
    "minecraft:cactus",
    "minecraft:iron_block",
    "minecraft:prismarine_shard",
    "minecraft:ghast_tear",
    "rftoolsbase:infused_enderpearl",
    "rftoolsutility:syringe",
    "rftoolsutility:module_template",
    "rftoolsutility:moduleplus_template",
    "rftoolsutility:blindness_module",
    "rftoolsutility:featherfalling_module",
    "rftoolsutility:flight_module",
    "rftoolsutility:glowing_module",
    "rftoolsutility:haste_module",
    "rftoolsutility:luck_module",
    "rftoolsutility:nightvision_module",
    "rftoolsutility:noteleport_module",
    "rftoolsutility:peaceful_module",
    "rftoolsutility:poison_module",
    "rftoolsutility:regeneration_module",
    "rftoolsutility:saturation_module",
    "rftoolsutility:slowness_module",
    "rftoolsutility:speed_module",
    "rftoolsutility:waterbreathing_module",
    "rftoolsutility:weakness_module",
];

struct SyringeRecipeKind {
    keys: Vec<(&'static str, ItemKey)>,
}

impl SyringeRecipeKind {
    fn key(&self, id: &str) -> Option<ItemKey> {
        self.keys
            .iter()
            .find(|(name, _)| *name == id)
            .map(|(_, key)| *key)
    }

    fn id_of(&self, key: ItemKey) -> Option<&'static str> {
        self.keys
            .iter()
            .find(|(_, known)| *known == key)
            .map(|(name, _)| *name)
    }

    /// The grid's cells as ids; a cell holding an item the kind does not name
    /// ends the whole answer (an unknown item is never an empty cell).
    fn grid_ids(&self, grid: &CraftingGrid) -> Option<Vec<Option<&'static str>>> {
        let mut ids = Vec::with_capacity(grid.cells.len());
        for cell in &grid.cells {
            match cell {
                None => ids.push(None),
                Some(stack) => ids.push(Some(self.id_of(stack.item())?)),
            }
        }
        Some(ids)
    }
}

impl CraftingRecipeKind for SyringeRecipeKind {
    type Value = SyringeValue;

    fn codec(&self) -> Option<CraftingRecipeCodec<Self::Value>> {
        Some(CraftingRecipeCodec::wire())
    }

    fn decode(&self, json: &str) -> Result<Self::Value, String> {
        decode_syringe_value(json)
    }

    fn write(&self, value: &Self::Value) -> Result<String, String> {
        // Rebuild the file shape (pattern rows + key) from the decoded cells;
        // key letters are assigned in first-use order, tags keep their marker.
        let height = value.cells.len() / value.width.max(1);
        let mut letters: Vec<char> = Vec::new();
        let mut key_ids: Vec<&str> = Vec::new();
        let mut rows: Vec<String> = Vec::with_capacity(height);
        for row in 0..height {
            let mut line = String::new();
            for col in 0..value.width {
                match &value.cells[row * value.width + col] {
                    None => line.push(' '),
                    Some(id) => {
                        let at = key_ids.iter().position(|known| *known == id.as_str());
                        let letter = match at {
                            Some(at) => letters[at],
                            None => {
                                let letter = u32::try_from(letters.len())
                                    .ok()
                                    .and_then(|n| char::from_u32(n + u32::from(b'a')))
                                    .unwrap_or('?');
                                letters.push(letter);
                                key_ids.push(id.as_str());
                                letter
                            }
                        };
                        line.push(letter);
                    }
                }
            }
            rows.push(line);
        }
        let mut key_json = String::new();
        for (letter, id) in letters.iter().zip(&key_ids) {
            if !key_json.is_empty() {
                key_json.push(',');
            }
            if let Some(tag) = id.strip_prefix("tag:") {
                key_json.push_str(&format!("\"{letter}\":{{\"tag\":\"{tag}\"}}"));
            } else {
                key_json.push_str(&format!("\"{letter}\":{{\"item\":\"{id}\"}}"));
            }
        }
        Ok(format!(
            "{{\"type\":\"rftoolsutility:syringe\",\"mob\":\"{}\",\"pattern\":{{\"key\":{{{key_json}}},\"pattern\":[{}]}},\"result\":{{\"id\":\"{}\",\"count\":{}}},\"syringe\":{}}}",
            value.mob,
            rows.iter()
                .map(|row| format!("\"{row}\""))
                .collect::<Vec<_>>()
                .join(","),
            value.result,
            value.count,
            value.syringe_index,
        ))
    }

    fn matches(&self, value: &Self::Value, grid: CraftingGrid) -> bool {
        if grid.cells.len() != value.cells.len() {
            return false;
        }
        let Some(ids) = self.grid_ids(&grid) else {
            return false;
        };
        let syringe = grid
            .cells
            .get(value.syringe_index)
            .and_then(Option::as_ref)
            .and_then(syringe_data_of);
        syringe_recipe_matches(
            &value.cells,
            value.syringe_index,
            &value.mob,
            &ids.iter().map(Option::as_deref).collect::<Vec<_>>(),
            syringe.as_ref(),
        )
    }

    fn assemble(&self, value: &Self::Value, _: CraftingGrid) -> Option<ItemStack> {
        ItemStack::new(self.key(&value.result)?, value.count)
    }
}

/// The controller's container: seven module slots, automation in and out on every face
/// (`EnvironmentalControllerTileEntity.CONTAINER_FACTORY`'s one `box(specific(module))`). The
/// jar's GUI is not carried; `buffer <pos> <slot> <item> <count>` fills a slot instead.
fn environmental_container() -> ModContainer {
    let slots: Vec<usize> = (0..ENVIRONMENTAL_SLOTS_RUNTIME).collect();
    ModContainer {
        slots: ENVIRONMENTAL_SLOTS_RUNTIME,
        faces: std::array::from_fn(|_| slots.clone()),
        inputs: slots.clone(),
        outputs: slots,
        menu: None,
    }
}

/// The number of module slots (`EnvironmentalControllerTileEntity.ENV_MODULES = 7`).
const ENVIRONMENTAL_SLOTS_RUNTIME: usize = 7;

/// The controller's energy domain (`new GenericEnergyStorage(this, true, 500,000, 20,000)`):
/// fill only, every face, the `energy` int in the saved compound.
fn environmental_energy() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: ENVIRONMENTAL_CAPACITY,
        max_insert: ENVIRONMENTAL_RECEIVE,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The artefact's `getEnvironmentModules()`: one entry per installed module item, in slot order.
/// The eight carried modules (regeneration, regeneration+, haste, speed, night vision, luck,
/// water breathing, poison) are recognised; an unknown item in a module slot is inert, as it is
/// upstream (a stack that is not an `EnvModuleProvider` is skipped). The returned strings are the
/// runtime's module-table keys.
fn environmental_module_ids(host: &dyn Host, slots: &[Option<ItemStack>]) -> Vec<&'static str> {
    slots
        .iter()
        .filter_map(|slot| slot.as_ref())
        .filter_map(|stack| {
            let id = stack.item().id(host);
            if id == ENV_REGEN_MODULE {
                Some("regeneration")
            } else if id == ENV_PLUS_MODULE {
                Some("regenerationplus")
            } else if id == ENV_HASTE_MODULE {
                Some("haste")
            } else if id == ENV_HASTEPLUS_MODULE {
                Some("hasteplus")
            } else if id == ENV_SPEED_MODULE {
                Some("speed")
            } else if id == ENV_SPEEDPLUS_MODULE {
                Some("speedplus")
            } else if id == ENV_NIGHTVISION_MODULE {
                Some("nightvision")
            } else if id == ENV_LUCK_MODULE {
                Some("luck")
            } else if id == ENV_WATERBREATHING_MODULE {
                Some("waterbreathing")
            } else if id == ENV_POISON_MODULE {
                Some("poison")
            } else if id == ENV_GLOWING_MODULE {
                Some("glowing")
            } else if id == ENV_BLINDNESS_MODULE {
                Some("blindness")
            } else if id == ENV_SATURATION_MODULE {
                Some("saturation")
            } else if id == ENV_SATURATIONPLUS_MODULE {
                Some("saturationplus")
            } else if id == ENV_SLOWNESS_MODULE {
                Some("slowness")
            } else if id == ENV_WEAKNESS_MODULE {
                Some("weakness")
            } else if id == ENV_FEATHERFALLING_MODULE {
                Some("featherfalling")
            } else if id == ENV_FEATHERFALLINGPLUS_MODULE {
                Some("featherfallingplus")
            } else if id == ENV_FLIGHT_MODULE {
                Some("flight")
            } else if id == ENV_NOTELEPORT_MODULE {
                Some("noteleport")
            } else if id == ENV_PEACEFUL_MODULE {
                Some("peaceful")
            } else {
                None
            }
        })
        .collect()
}

/// The controller's Part: a block entity that ticks on the server and applies its module's
/// effect over the configured area. `EnvironmentalRenderer` is a client half, not ported.
struct EnvironmentalPart;

#[mod_api::horizon_part]
impl BlockPart for EnvironmentalPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for EnvironmentalPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        environmental_tick(host, event);
    }
}

/// `EnvironmentalControllerTileEntity.tickServer`: the power timeout, the energy/module gate,
/// the spend, and (on the potion module's 180-tick cadence) the area effect application.
fn environmental_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    // Slice 36: the featherfalling countdown runs here, once per tick for this
    // controller, NOT in `server_tick`: measured at this pin the server tick
    // fires once per loaded dimension, so a countdown there ran at twice the
    // game rate and the 185-tick buff expired ~92 ticks after its grant, long
    // before the controller's 180-tick re-grant. A block-entity tick is
    // once-per-tick for its own level (the energy spend below proves it).
    tick_featherfalling_buffs();
    tick_featherfallingplus_buffs();
    // Slice 39: the marked-area countdowns run here too, once per controller tick;
    // `mark_noteleport_area` below refreshes a live area's grace every active tick.
    tick_noteleport_areas();
    // Slice 40: the peaceful area countdown likewise (slice-36 placement).
    tick_peaceful_areas();
    // Slice 38: an expired flight buff restores the player's saved `may_fly` (or
    // true for a creative player) here, in the same tick that expired it, through
    // the stamped `set_abilities` handle — upstream's performBuffs expiry branch.
    let expired_flight = tick_flight_buffs();
    if !expired_flight.is_empty()
        && let Some(level) = ticking_level(&*host)
    {
        let players = level.online_players(&*host).unwrap_or_default();
        for (entity, old_allow) in expired_flight {
            let Some(player) = players
                .iter()
                .copied()
                .find(|player| player.entity().id() == entity)
            else {
                continue;
            };
            let instabuild = player
                .abilities(&*host)
                .map(|abilities| abilities.instabuild)
                .unwrap_or(false);
            let restored = flight_restored_may_fly(old_allow, instabuild);
            let _ = set_player_may_fly(host, player, restored);
        }
    }
    let pos = event.pos;
    let timeout = read_int(&event.entity.nbt, KEY_ENV_TIMEOUT);
    if timeout > 0 {
        write_int(&mut event.entity.nbt, KEY_ENV_TIMEOUT, timeout - 1);
        return;
    }
    let energy = read_int_or(&event.entity.nbt, KEY_ENERGY, 0).clamp(0, ENVIRONMENTAL_CAPACITY);
    // Upstream's `isMachineEnabled()` is its redstone mode; this port's GUI-equivalent command
    // writes the same on/off bit. A missing key means enabled, as a fresh tile entity is.
    let enabled = !matches!(tag(&event.entity.nbt, KEY_ENV_ENABLED), Some(Tag::Byte(v)) if *v == 0);
    let available = if enabled { energy } else { 0 };
    let modules = environmental_module_ids(&*host, &event.entity.items);

    // `deactivate()` in the artefact also tells each module to stop and arms a 20-tick timeout so
    // an unpowered controller is not re-evaluated every tick.
    if modules.is_empty() {
        deactivate_environmental(&mut event.entity.nbt);
        return;
    }
    let radius = read_int_or(
        &event.entity.nbt,
        KEY_ENV_RADIUS,
        environmental_default_radius(),
    );
    let miny = read_int_or(
        &event.entity.nbt,
        KEY_ENV_MINY,
        environmental_default_miny(),
    );
    let maxy = read_int_or(
        &event.entity.nbt,
        KEY_ENV_MAXY,
        environmental_default_maxy(),
    );
    let mode = read_text(&event.entity.nbt, KEY_ENV_MODE)
        .unwrap_or_else(|| environmental_default_mode().to_owned());
    let total = environmental_module_total(&modules, environmental_volume(radius, miny, maxy));
    let multiplier = if matches!(mode.as_str(), "all" | "hostile" | "passive" | "mobs") {
        ENVIRONMENTAL_MOB_MULTIPLIER
    } else {
        1.0
    };
    let needed = environmental_rf_needed(total, multiplier, 0.0, false);
    if needed > available {
        deactivate_environmental(&mut event.entity.nbt);
        return;
    }
    write_int(&mut event.entity.nbt, KEY_ENERGY, energy - needed);
    // Slice 39: `NoTeleportEModule.tick` marks its area on every active tick (not only
    // on the 180-tick buff cadence below), so the veto is live between grants too.
    if modules.contains(&"noteleport") {
        let names = read_text(&event.entity.nbt, KEY_ENV_PLAYERS).unwrap_or_default();
        mark_noteleport_area(pos, radius, miny, maxy, &mode, &names);
    }
    // Slice 40: `PeacefulEModule.tick` marks its area on every active tick too, so
    // the spawn refusal is live between the 180-tick buff cadence applications.
    if modules.contains(&"peaceful") {
        mark_peaceful_area(pos, radius, miny, maxy);
    }
    let (ticks, due) = if read_flag(&event.entity.nbt, KEY_ENV_MODULE_ACTIVE) {
        environmental_due(read_int_or(&event.entity.nbt, KEY_ENV_TICKS, 1))
    } else {
        // `activate(true)` resets a module's countdown to 1 so its first powered tick applies.
        (1, true)
    };
    write_int(&mut event.entity.nbt, KEY_ENV_TICKS, ticks);
    write_flag(&mut event.entity.nbt, KEY_ENV_MODULE_ACTIVE, true);
    write_flag(&mut event.entity.nbt, KEY_ENV_ACTIVE, true);
    if !due {
        return;
    }
    let Some(level) = ticking_level(&*host) else {
        return;
    };
    // Upstream's AABB is the cube around the controller; the module then filters to a horizontal
    // sphere and an absolute y band, which `environmental_in_area` applies to each entity.
    let Some(entities) = level.entities_in(
        &*host,
        [
            pos[0] as f64 - radius as f64,
            miny as f64 - 1.0,
            pos[2] as f64 - radius as f64,
        ],
        [
            pos[0] as f64 + radius as f64,
            maxy as f64 + 1.0,
            pos[2] as f64 + radius as f64,
        ],
    ) else {
        return;
    };
    let players = level.online_players(&*host).unwrap_or_default();
    let names = read_text(&event.entity.nbt, KEY_ENV_PLAYERS).unwrap_or_default();
    // Slices 22–25: one effect per distinct potion, at the strongest amplifier of the modules
    // naming it. Regeneration and regeneration+ collapse to one effect; haste, speed, night
    // vision and luck are four further distinct ones.
    let effects = environmental_effects(&modules);
    // Slice 36: `BuffEModule.tick` adds the buff to each affected player (its `apply()`
    // returns false for every other entity, so non-players never gain it).
    let featherfalling = modules.contains(&"featherfalling");
    let featherfallingplus = modules.contains(&"featherfallingplus");
    let flight = modules.contains(&"flight");
    for entity in entities {
        let Some(at) = entity.position(&*host) else {
            continue;
        };
        if !environmental_in_area(at, pos, radius, miny, maxy) {
            continue;
        }
        let player = players.iter().copied().find(|p| p.entity() == entity);
        let is_player = player.is_some();
        let is_mob = host.mob(entity).is_some();
        let is_enemy = entity.classification(&*host) == Some(MobCategory::Monster);
        let listed = player
            .and_then(|p| p.name(&*host))
            .is_some_and(|name| environmental_listed(&names, &name));
        if !environmental_affected(&mode, is_player, is_mob, is_enemy, listed) {
            continue;
        }
        if featherfalling && is_player {
            grant_featherfalling(entity.id());
        }
        if featherfallingplus && is_player {
            grant_featherfallingplus(entity.id());
        }
        if flight
            && is_player
            && let Some(player) = player
        {
            grant_flight(host, player);
        }
        let Some(living) = host.living(entity) else {
            continue;
        };
        // `new MobEffectInstance(potion, MAXTICKS * 3, amplifier, true, false)` — ambient, no
        // particles, the icon shown (vanilla's sixth argument defaults to true). One call per
        // distinct potion, so two ids/amplifiers coexist in the player's own effect store.
        for (potion, amplifier) in &effects {
            let Some(key) = env_effect_key(potion) else {
                continue;
            };
            let effect = ActiveEffect::new(
                key,
                ENVIRONMENTAL_EFFECT_DURATION,
                *amplifier,
                true,
                false,
                true,
            );
            let _ = living.add_effect(host, &effect);
        }
    }
}

/// Slice 22: the resolved registry slot for a carried potion id, read from the two keys requested
/// at registration. An id with no key (before resolution, or an unrecognised one) applies nothing.
fn env_effect_key(potion: &str) -> Option<EffectKey> {
    match potion {
        "minecraft:regeneration" => ENV_EFFECT_KEY.get().copied(),
        "minecraft:haste" => ENV_HASTE_EFFECT_KEY.get().copied(),
        "minecraft:speed" => ENV_SPEED_EFFECT_KEY.get().copied(),
        "minecraft:night_vision" => ENV_NIGHTVISION_EFFECT_KEY.get().copied(),
        "minecraft:luck" => ENV_LUCK_EFFECT_KEY.get().copied(),
        "minecraft:water_breathing" => ENV_WATERBREATHING_EFFECT_KEY.get().copied(),
        "minecraft:poison" => ENV_POISON_EFFECT_KEY.get().copied(),
        "minecraft:glowing" => ENV_GLOWING_EFFECT_KEY.get().copied(),
        "minecraft:blindness" => ENV_BLINDNESS_EFFECT_KEY.get().copied(),
        "minecraft:saturation" => ENV_SATURATION_EFFECT_KEY.get().copied(),
        "minecraft:slowness" => ENV_SLOWNESS_EFFECT_KEY.get().copied(),
        "minecraft:weakness" => ENV_WEAKNESS_EFFECT_KEY.get().copied(),
        _ => None,
    }
}

/// The artefact's `deactivate()`: modules stop, the cached active flag clears, and a failed
/// power check waits 20 ticks before it tries again.
fn deactivate_environmental(nbt: &mut Compound) {
    write_flag(nbt, KEY_ENV_ACTIVE, false);
    write_flag(nbt, KEY_ENV_MODULE_ACTIVE, false);
    write_int(nbt, KEY_ENV_TICKS, 1);
    write_int(nbt, KEY_ENV_TIMEOUT, 20);
}

/// Slice 22: the readout's `effects=` field, one `id@amplifier` per entry of the player's own
/// `LivingRef::effects`, in the game store's order; `none` for an empty list.
fn format_effect_list(effects: &[(String, i32)]) -> String {
    if effects.is_empty() {
        return "none".to_owned();
    }
    effects
        .iter()
        .map(|(id, amplifier)| format!("{id}@{amplifier}"))
        .collect::<Vec<_>>()
        .join(",")
}

/// What `/rftoolsutility environmental` prints. `effect=`/`amplifier=` are read from the player's
/// own `LivingRef::effect` (the pin's `LivingEntity.getEffect`, kept for the earlier legs); the
/// slice-22 `effects=` field is the player's **full** list from the stamped `LivingRef::effects`.
/// Both are the game's own effect store, not a mirror the port writes.
fn environmental_readout(
    host: &dyn Host,
    entity: BlockEntityRef,
    pos: [i32; 3],
    nbt: &Compound,
    source: &CommandSource,
    nonce: Option<&str>,
) -> String {
    let energy = read_int_or(nbt, KEY_ENERGY, 0).clamp(0, ENVIRONMENTAL_CAPACITY);
    let active = read_flag(nbt, KEY_ENV_ACTIVE);
    let radius = read_int_or(nbt, KEY_ENV_RADIUS, environmental_default_radius());
    let miny = read_int_or(nbt, KEY_ENV_MINY, environmental_default_miny());
    let maxy = read_int_or(nbt, KEY_ENV_MAXY, environmental_default_maxy());
    let mode =
        read_text(nbt, KEY_ENV_MODE).unwrap_or_else(|| environmental_default_mode().to_owned());
    let slots: Vec<Option<ItemStack>> = (0..ENVIRONMENTAL_SLOTS_RUNTIME)
        .map(|slot| entity.item_slot(host, slot as u32).ok().flatten())
        .collect();
    let module_ids = environmental_module_ids(host, &slots);
    let modules = module_ids.len();
    let total = environmental_module_total(&module_ids, environmental_volume(radius, miny, maxy));
    let multiplier = if matches!(mode.as_str(), "all" | "hostile" | "passive" | "mobs") {
        ENVIRONMENTAL_MOB_MULTIPLIER
    } else {
        1.0
    };
    let needed = environmental_rf_needed(total, multiplier, 0.0, modules == 0);
    let effect = ENV_EFFECT_KEY.get().copied().and_then(|key| match source {
        CommandSource::Player { player, .. } => host
            .living(player.entity())
            .and_then(|living| living.effect(host, key)),
        _ => None,
    });
    let (id, amplifier) = effect.map_or_else(
        || ("none".to_owned(), "-".to_owned()),
        |effect| (effect.id.id(host), effect.amplifier.to_string()),
    );
    let effects = match source {
        CommandSource::Player { player, .. } => host
            .living(player.entity())
            .and_then(|living| living.effects(host))
            .map(|active| {
                active
                    .iter()
                    .map(|effect| (effect.id.id(host), effect.amplifier))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    let effect_list = format_effect_list(&effects);
    // Slice 71: the saved `EnvironmentalData.players` set the whitelist/blacklist modes read.
    let players = read_text(nbt, KEY_ENV_PLAYERS).unwrap_or_default();
    let players = environmental_players(&players);
    let players = if players.is_empty() {
        "-".to_owned()
    } else {
        players
    };
    // Slice 38: the reading player's own `may_fly` from the stamped
    // `PlayerRef::may_fly` handle — the read-back the flight grant is judged by.
    let may_fly = match source {
        CommandSource::Player { player, .. } => player
            .may_fly(host)
            .map_or_else(|| "none".to_owned(), |value| value.to_string()),
        _ => "none".to_owned(),
    };
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "/rftoolsutility: Environmental controller at {pos:?}: energy={energy}/{ENVIRONMENTAL_CAPACITY} \
         active={active} mode={mode} radius={radius} miny={miny} maxy={maxy} rf={needed} modules={modules} \
         effect={id} amplifier={amplifier} effects={effect_list} may_fly={may_fly} players={players}{suffix}"
    )
}

/// The GUI's area, mode, on/off and player-list fields the harness writes at once.
struct EnvironmentalSettings {
    radius: i32,
    miny: i32,
    maxy: i32,
    mode: String,
    enabled: bool,
    /// Slice 71: the list editor's text (comma-separated names, `-` clears); absent keeps
    /// the saved list.
    players: Option<String>,
}

/// `/rftoolsutility environmental-set`: the GUI's area/mode/enabled fields and its player
/// list, written to the block entity's saved compound. Unknown modes are refused by the
/// caller's own word check.
fn set_environmental(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    settings: EnvironmentalSettings,
) -> String {
    let Some(entity) = machine_at(&*host, level, pos, ENV_CONTROLLER) else {
        return "No environmental controller there.".to_owned();
    };
    let Some(mut data) = entity.data(&*host) else {
        return "No environmental controller there.".to_owned();
    };
    let EnvironmentalSettings {
        radius,
        miny,
        maxy,
        mode,
        enabled,
        players,
    } = settings;
    write_int(&mut data, KEY_ENV_RADIUS, radius.max(0));
    write_int(&mut data, KEY_ENV_MINY, miny);
    write_int(&mut data, KEY_ENV_MAXY, maxy);
    write_text(&mut data, KEY_ENV_MODE, &mode);
    write_flag(&mut data, KEY_ENV_ENABLED, enabled);
    // Slice 71: `EnvironmentalData.players`; no argument leaves the saved list alone.
    let current = read_text(&data, KEY_ENV_PLAYERS).unwrap_or_default();
    let players = environmental_players_update(&current, players.as_deref());
    write_text(&mut data, KEY_ENV_PLAYERS, &players);
    // A setting change re-arms the module so the next powered tick applies the new area at once.
    write_flag(&mut data, KEY_ENV_MODULE_ACTIVE, false);
    write_int(&mut data, KEY_ENV_TICKS, 1);
    write_int(&mut data, KEY_ENV_TIMEOUT, 0);
    if entity.replace_data(host, data).is_err() {
        return "No environmental controller there.".to_owned();
    }
    format!(
        "/rftoolsutility: the environmental controller at {pos:?} now covers radius {radius}, \
         y {miny}..{maxy}, mode {mode}, enabled={enabled}."
    )
}

// ---------------------------------------------------------------------------
// The tank part: its block entity, its tick and its bucket click
// ---------------------------------------------------------------------------

/// The tank's one-slot container (`TankTE.CONTAINER_FACTORY`): the filter slot,
/// which upstream exposes to automation (`in().out()`), under the menu the block
/// opens.
fn tank_container() -> ModContainer {
    let face = vec![TANK_FILTER];
    ModContainer {
        slots: 1,
        faces: [
            face.clone(),
            face.clone(),
            face.clone(),
            face.clone(),
            face.clone(),
            face,
        ],
        inputs: vec![TANK_FILTER],
        outputs: vec![TANK_FILTER],
        menu: Some(TANK_MENU.to_owned()),
    }
}

/// The tank's menu: its filter slot takes fluid containers only
/// (`TankTE.CONTAINER_FACTORY`'s `specific(s -> s.getItem() instanceof BucketItem)`).
struct TankMenuPart;

#[mod_api::horizon_part]
impl MenuPart for TankMenuPart {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.menu != TANK_MENU
            || event.container != MenuContainer::Main
            || event.slot != TANK_FILTER
        {
            return;
        }
        if !holds_filter_item(&event.stack.item().id(host)) {
            event.may_place = false;
        }
    }
}

/// The tank: its block entity (ticking, one 32,000 mB tank) and its click.
struct TankPart;

#[mod_api::horizon_part]
impl BlockPart for TankPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for TankPart {
    /// The tank's block entity ticks on the server (`EntityBlock.getTicker`).
    fn block_entity_ticks(&self, _host: &dyn mod_api::Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: the block's `level` state follows the tank. Upstream did this in the
    /// tank's `onContentsChanged`; the pin's tank is written by pipes and by the hand alike, so
    /// the tick is the one place that sees every write. This part writes nothing into the block
    /// entity's own payload, so it answers `Unchanged` and leaves the chunk alone.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let tank = tank_of(&event.entity.nbt);
        mirror_level(host, event.pos, &tank);
    }

    /// The tank's screen over its menu (`GuiTank`): the filter slot where the jar put it, and
    /// the player inventory below. The window is vanilla's 176x166; the tank's fill is the
    /// block's own `level` state, so no gauge is drawn here.
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        if event.block != TANK {
            return None;
        }
        Some(Screen {
            width: 176.0,
            height: 166.0,
            slots: vec![Some([151.0, 10.0])],
            inventory_x: 8.0,
            inventory_y: 84.0,
            ..Screen::default()
        })
    }
}

#[derive(Default)]
struct Mod;

/// The tank's item: a placed tank takes the contents the item carries
/// (`BlockItemExtension.onBlockPlacedBy`, after vanilla applied the item's
/// `minecraft:block_entity_data`).
struct TankItemPart;

#[mod_api::horizon_part]
impl ItemPart for TankItemPart {
    /// Clamp a placed tank to its capacity, as `FluidTank.setFluid` clamps a loaded amount, and
    /// put the fill level on the block at once. A plain tank item carries nothing and is left as
    /// the game placed it.
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(player) = event.placer else {
            return;
        };
        let Some(level) = player.level(&*host) else {
            return;
        };
        let Some(entity) = tank_entity(host, level, event.pos) else {
            return;
        };
        let Some(data) = entity.data(&*host) else {
            return;
        };
        let tank = tank_of(&data);
        let restored = clamped(&tank);
        if restored != tank {
            store_tank(host, level, event.pos, &restored);
        }
    }
}

/// Slice 53/61: the counter module write (the module item's sneak-click editor
/// writes pos): target and line into a screen slot. `plus` is the
/// `counterplus_module` variant - the same module with the plus flag, always
/// active and charged five times.
fn run_screen_counter_command(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    event: &mut RunModCommandEvent<'_>,
    plus: bool,
) -> Flow {
    let invocation = event.command;
    let Some(entity) = machine_at(&*host, level, pos, SCREEN) else {
        feedback(host, "No screen there.");
        return Flow::Cancel;
    };
    let Some(mut data) = entity.data(&*host) else {
        feedback(host, "No screen there.");
        return Flow::Cancel;
    };
    let nonce = match invocation.argument("nonce") {
        Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
        _ => None,
    };
    let (
        Some(CommandArgumentValue::Integer(slot)),
        Some(CommandArgumentValue::BlockPos(target)),
        Some(CommandArgumentValue::String(line)),
    ) = (
        invocation.argument("slot"),
        invocation.argument("target"),
        invocation.argument("line"),
    )
    else {
        feedback(
            host,
            "Usage: /rftoolsutility screen-counter <pos> <slot> <target> <line>",
        );
        return Flow::Cancel;
    };
    let mut modules = screen_modules_of(&data);
    let slot_usize = usize::try_from(*slot).unwrap_or(usize::MAX);
    let written = if plus {
        screen_set_counterplus(&mut modules, slot_usize, *target, line)
    } else {
        screen_set_counter(&mut modules, slot_usize, *target, line)
    };
    match written {
        Ok(()) => {
            let powered = read_flag(&data, KEY_SCREEN_POWERED);
            let lasthit = screen_lasthit_of(&data);
            let channels = load_channels(&*host);
            let day_time = level.day_time(&*host);
            write_screen_modules(&mut data, &modules);
            let _ = entity.replace_data(host, data);
            let resolved = resolved_modules(host, level, pos, &modules);
            let inventories = resolved_inventories(host, level, pos, &modules);
            let line = screen_readout(
                pos,
                &modules,
                &channels,
                day_time,
                |target| counter_at(&*host, level, target),
                &resolved,
                &inventories,
                powered,
                lasthit.as_ref(),
                nonce,
            );
            feedback(host, &line);
        }
        Err(error) => {
            let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
            let name = if plus {
                "screen-counterplus"
            } else {
                "screen-counter"
            };
            feedback(
                host,
                &format!("/rftoolsutility: {name} refused: {error}{suffix}"),
            );
        }
    }
    Flow::Cancel
}

/// Slice 56/62: the inventory module write (the module item's sneak-click
/// editor edits pos and the four slot indices): target and slot indices into a
/// screen slot. `plus` is the `inventoryplus_module` variant - the same module
/// with the plus flag, always active and charged five times.
fn run_screen_inventory_command(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    event: &mut RunModCommandEvent<'_>,
    plus: bool,
) -> Flow {
    let invocation = event.command;
    let Some(entity) = machine_at(&*host, level, pos, SCREEN) else {
        feedback(host, "No screen there.");
        return Flow::Cancel;
    };
    let Some(mut data) = entity.data(&*host) else {
        feedback(host, "No screen there.");
        return Flow::Cancel;
    };
    let nonce = match invocation.argument("nonce") {
        Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
        _ => None,
    };
    let (
        Some(CommandArgumentValue::Integer(slot)),
        Some(CommandArgumentValue::BlockPos(target)),
        Some(CommandArgumentValue::Integer(s1)),
        Some(CommandArgumentValue::Integer(s2)),
        Some(CommandArgumentValue::Integer(s3)),
        Some(CommandArgumentValue::Integer(s4)),
    ) = (
        invocation.argument("slot"),
        invocation.argument("target"),
        invocation.argument("s1"),
        invocation.argument("s2"),
        invocation.argument("s3"),
        invocation.argument("s4"),
    )
    else {
        feedback(
            host,
            "Usage: /rftoolsutility screen-inventory <pos> <slot> <target> <s1> <s2> <s3> <s4>",
        );
        return Flow::Cancel;
    };
    let mut modules = screen_modules_of(&data);
    let slot_usize = usize::try_from(*slot).unwrap_or(usize::MAX);
    let written = if plus {
        screen_set_inventoryplus(&mut modules, slot_usize, *target, [*s1, *s2, *s3, *s4])
    } else {
        screen_set_inventory(&mut modules, slot_usize, *target, [*s1, *s2, *s3, *s4])
    };
    match written {
        Ok(()) => {
            let powered = read_flag(&data, KEY_SCREEN_POWERED);
            let lasthit = screen_lasthit_of(&data);
            let channels = load_channels(&*host);
            let day_time = level.day_time(&*host);
            write_screen_modules(&mut data, &modules);
            let _ = entity.replace_data(host, data);
            let resolved = resolved_modules(host, level, pos, &modules);
            let inventories = resolved_inventories(host, level, pos, &modules);
            let line = screen_readout(
                pos,
                &modules,
                &channels,
                day_time,
                |target| counter_at(&*host, level, target),
                &resolved,
                &inventories,
                powered,
                lasthit.as_ref(),
                nonce,
            );
            feedback(host, &line);
        }
        Err(error) => {
            let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
            let name = if plus {
                "screen-inventoryplus"
            } else {
                "screen-inventory"
            };
            feedback(
                host,
                &format!("/rftoolsutility: {name} refused: {error}{suffix}"),
            );
        }
    }
    Flow::Cancel
}

/// Slice 65: `/rftoolsutility screen-redstone-monitor` - write the redstone
/// module's block-monitor mode (channel -1) with the referenced block and the
/// face the signal is read through, then print the screen's readout.
fn run_screen_redstone_monitor_command(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    event: &mut RunModCommandEvent<'_>,
) -> Flow {
    let invocation = event.command;
    let Some(entity) = machine_at(&*host, level, pos, SCREEN) else {
        feedback(host, "No screen there.");
        return Flow::Cancel;
    };
    let Some(mut data) = entity.data(&*host) else {
        feedback(host, "No screen there.");
        return Flow::Cancel;
    };
    let nonce = match invocation.argument("nonce") {
        Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
        _ => None,
    };
    let (
        Some(CommandArgumentValue::Integer(slot)),
        Some(CommandArgumentValue::BlockPos(target)),
        Some(CommandArgumentValue::String(side)),
        Some(CommandArgumentValue::String(analog)),
    ) = (
        invocation.argument("slot"),
        invocation.argument("target"),
        invocation.argument("side"),
        invocation.argument("analog"),
    )
    else {
        feedback(
            host,
            "Usage: /rftoolsutility screen-redstone-monitor <pos> <slot> <target> <side> <analog>",
        );
        return Flow::Cancel;
    };
    let Some(side) = ModuleSide::ALL
        .into_iter()
        .find(|candidate| candidate.name() == side.as_str())
    else {
        feedback(host, "unknown side (down|up|north|south|west|east).");
        return Flow::Cancel;
    };
    if !matches!(analog.as_str(), "true" | "false") {
        feedback(host, "unknown analog mode (true|false).");
        return Flow::Cancel;
    }
    let mut modules = screen_modules_of(&data);
    let slot_usize = usize::try_from(*slot).unwrap_or(usize::MAX);
    match screen_set_redstone_monitor(&mut modules, slot_usize, *target, side, analog == "true") {
        Ok(()) => {
            let powered = read_flag(&data, KEY_SCREEN_POWERED);
            let lasthit = screen_lasthit_of(&data);
            let channels = load_channels(&*host);
            let day_time = level.day_time(&*host);
            write_screen_modules(&mut data, &modules);
            let _ = entity.replace_data(host, data);
            let resolved = resolved_modules(host, level, pos, &modules);
            let inventories = resolved_inventories(host, level, pos, &modules);
            let line = screen_readout(
                pos,
                &modules,
                &channels,
                day_time,
                |target| counter_at(&*host, level, target),
                &resolved,
                &inventories,
                powered,
                lasthit.as_ref(),
                nonce,
            );
            feedback(host, &line);
        }
        Err(error) => {
            let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
            feedback(
                host,
                &format!("/rftoolsutility: screen-redstone-monitor refused: {error}{suffix}"),
            );
        }
    }
    Flow::Cancel
}

/// Slice 54/59: the energy module write (the module item's sneak-click editor
/// writes pos, side and monitor): target, side and line into a screen slot.
/// `plus` is the `energyplus_module` variant - the same module with the plus
/// flag, always active and charged five times.
fn run_screen_energy_command(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    event: &mut RunModCommandEvent<'_>,
    plus: bool,
) -> Flow {
    let invocation = event.command;
    let Some(entity) = machine_at(&*host, level, pos, SCREEN) else {
        feedback(host, "No screen there.");
        return Flow::Cancel;
    };
    let Some(mut data) = entity.data(&*host) else {
        feedback(host, "No screen there.");
        return Flow::Cancel;
    };
    let nonce = match invocation.argument("nonce") {
        Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
        _ => None,
    };
    let (
        Some(CommandArgumentValue::Integer(slot)),
        Some(CommandArgumentValue::BlockPos(target)),
        Some(CommandArgumentValue::String(line)),
        Some(CommandArgumentValue::String(side)),
    ) = (
        invocation.argument("slot"),
        invocation.argument("target"),
        invocation.argument("line"),
        invocation.argument("side"),
    )
    else {
        feedback(
            host,
            "Usage: /rftoolsutility screen-energy <pos> <slot> <target> <line> <side>",
        );
        return Flow::Cancel;
    };
    let Some(side) = ModuleSide::ALL
        .into_iter()
        .find(|candidate| candidate.name() == side.as_str())
    else {
        feedback(host, "unknown side (down|up|north|south|west|east).");
        return Flow::Cancel;
    };
    let mut modules = screen_modules_of(&data);
    let slot_usize = usize::try_from(*slot).unwrap_or(usize::MAX);
    let written = if plus {
        screen_set_energyplus(&mut modules, slot_usize, *target, line, side)
    } else {
        screen_set_energy(&mut modules, slot_usize, *target, line, side)
    };
    match written {
        Ok(()) => {
            let powered = read_flag(&data, KEY_SCREEN_POWERED);
            let lasthit = screen_lasthit_of(&data);
            let channels = load_channels(&*host);
            let day_time = level.day_time(&*host);
            write_screen_modules(&mut data, &modules);
            let _ = entity.replace_data(host, data);
            let resolved = resolved_modules(host, level, pos, &modules);
            let inventories = resolved_inventories(host, level, pos, &modules);
            let line = screen_readout(
                pos,
                &modules,
                &channels,
                day_time,
                |target| counter_at(&*host, level, target),
                &resolved,
                &inventories,
                powered,
                lasthit.as_ref(),
                nonce,
            );
            feedback(host, &line);
        }
        Err(error) => {
            let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
            let name = if plus {
                "screen-energyplus"
            } else {
                "screen-energy"
            };
            feedback(
                host,
                &format!("/rftoolsutility: {name} refused: {error}{suffix}"),
            );
        }
    }
    Flow::Cancel
}

/// Slice 55/60: the fluid module write (the module item's sneak-click editor
/// writes pos and monitor): target and line into a screen slot. `plus` is the
/// `fluidplus_module` variant - the same module with the plus flag, always
/// active and charged five times.
fn run_screen_fluid_command(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    event: &mut RunModCommandEvent<'_>,
    plus: bool,
) -> Flow {
    let invocation = event.command;
    let Some(entity) = machine_at(&*host, level, pos, SCREEN) else {
        feedback(host, "No screen there.");
        return Flow::Cancel;
    };
    let Some(mut data) = entity.data(&*host) else {
        feedback(host, "No screen there.");
        return Flow::Cancel;
    };
    let nonce = match invocation.argument("nonce") {
        Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
        _ => None,
    };
    let (
        Some(CommandArgumentValue::Integer(slot)),
        Some(CommandArgumentValue::BlockPos(target)),
        Some(CommandArgumentValue::String(line)),
    ) = (
        invocation.argument("slot"),
        invocation.argument("target"),
        invocation.argument("line"),
    )
    else {
        feedback(
            host,
            "Usage: /rftoolsutility screen-fluid <pos> <slot> <target> <line>",
        );
        return Flow::Cancel;
    };
    let mut modules = screen_modules_of(&data);
    let slot_usize = usize::try_from(*slot).unwrap_or(usize::MAX);
    let written = if plus {
        screen_set_fluidplus(&mut modules, slot_usize, *target, line)
    } else {
        screen_set_fluid(&mut modules, slot_usize, *target, line)
    };
    match written {
        Ok(()) => {
            let powered = read_flag(&data, KEY_SCREEN_POWERED);
            let lasthit = screen_lasthit_of(&data);
            let channels = load_channels(&*host);
            let day_time = level.day_time(&*host);
            write_screen_modules(&mut data, &modules);
            let _ = entity.replace_data(host, data);
            let resolved = resolved_modules(host, level, pos, &modules);
            let inventories = resolved_inventories(host, level, pos, &modules);
            let line = screen_readout(
                pos,
                &modules,
                &channels,
                day_time,
                |target| counter_at(&*host, level, target),
                &resolved,
                &inventories,
                powered,
                lasthit.as_ref(),
                nonce,
            );
            feedback(host, &line);
        }
        Err(error) => {
            let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
            let name = if plus {
                "screen-fluidplus"
            } else {
                "screen-fluid"
            };
            feedback(
                host,
                &format!("/rftoolsutility: {name} refused: {error}{suffix}"),
            );
        }
    }
    Flow::Cancel
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Declare the tank's block entity and its one tank (`EntityBlock.newBlockEntity`,
    /// `Capabilities.Fluid.BLOCK`), and the crafter's block entity, its container and its
    /// energy buffer (`Capabilities.ItemHandler.BLOCK`, `Capabilities.EnergyStorage.BLOCK`).
    fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
        let block = r.block_key(TANK);
        let item = r.item_key(TANK);
        // `block_drops` has no game host, so the one item it may write to is resolved here.
        let _ = TANK_ITEM.set(item);
        r.item_part(item, TankItemPart);
        let kind = r.block_entity_type(TANK_TYPE).blocks(&[TANK]).build();
        // Only our own duplicate declaration can refuse here, and without the part the block
        // would sit inert: refuse the mod's registration rather than load half a tank.
        if let Err(error) = r.block_entity_part(&kind, TankPart) {
            cx.refuse(&format!(
                "rftoolsutility: the tank part was refused: {error}"
            ));
            return;
        }
        let all = vec![TANK_INDEX];
        let mut tanks = ModFluidTanks::default();
        tanks.tanks = vec![CAPACITY];
        tanks.faces = [
            all.clone(),
            all.clone(),
            all.clone(),
            all.clone(),
            all.clone(),
            all,
        ];
        tanks.inputs = vec![TANK_INDEX];
        tanks.outputs = vec![TANK_INDEX];
        r.block_fluids(&block, tanks);
        r.block_container(&block, tank_container());
        // The drop carries the container's stacks in `minecraft:block_entity_data`
        // (`carry_machine`), so the block must not also scatter them.
        r.block_container_keeps_contents(&block);
        r.menu_part(TANK_MENU, TankMenuPart);

        // The three crafter tiers share one block entity, one container and one energy buffer;
        // each has its own block, item, block entity type and `supportedRecipes` count
        // (`CrafterBaseTE.createTier1/2/3`).
        let mut crafter_items: [Option<ItemKey>; 3] = [None; 3];
        for (slot, tier) in crafter_items.iter_mut().zip(CRAFTER_TIERS) {
            let crafter = r.block_key(tier.block());
            let crafter_item = r.item_key(tier.block());
            *slot = Some(crafter_item);
            let crafter_kind = r
                .block_entity_type(tier.kind())
                .blocks(&[tier.block()])
                .build();
            if let Err(error) = r.block_entity_part(&crafter_kind, CrafterPart) {
                cx.refuse(&format!(
                    "rftoolsutility: the {} part was refused: {error}",
                    tier.kind()
                ));
                return;
            }
            r.block_container(&crafter, crafter_container());
            r.block_energy(&crafter, crafter_energy());
        }
        if let [Some(tier1), Some(tier2), Some(tier3)] = crafter_items {
            let _ = CRAFTER_ITEMS.set([tier1, tier2, tier3]);
        }

        let spawner = r.block_key(SPAWNER);
        let spawner_item = r.item_key(SPAWNER);
        let _ = SPAWNER_ITEM.set(spawner_item);
        let spawner_kind = r.block_entity_type(SPAWNER_TYPE).blocks(&[SPAWNER]).build();
        if let Err(error) = r.block_entity_part(&spawner_kind, SpawnerPart) {
            cx.refuse(&format!(
                "rftoolsutility: the spawner part was refused: {error}"
            ));
            return;
        }
        r.block_energy(&spawner, spawner_energy());
        // The 70 `rftoolsutility:spawner` mob recipes are this kind's data
        // (`SpawnerModule.SPAWNER_SERIALIZER`); without it the files are not in force and the
        // spawner would have no mob to spawn.
        r.register_crafting_recipe_serializer(SPAWNER_KIND, SpawnerRecipeKind);

        let beamer = r.block_key(BEAMER);
        let beamer_item = r.item_key(BEAMER);
        let _ = BEAMER_ITEM.set(beamer_item);
        let beamer_kind = r.block_entity_type(BEAMER_TYPE).blocks(&[BEAMER]).build();
        if let Err(error) = r.block_entity_part(&beamer_kind, BeamerPart) {
            cx.refuse(&format!(
                "rftoolsutility: the matter beamer part was refused: {error}"
            ));
            return;
        }
        r.block_container(&beamer, beamer_container());
        r.block_energy(&beamer, beamer_energy());

        // Slice 9: the teleporter family. The transmitter and receiver each carry a block entity
        // and their own energy domain; the booster is a plain adjacent marker (no code).
        let transmitter = r.block_key(TRANSMITTER);
        let transmitter_kind = r
            .block_entity_type(TRANSMITTER_TYPE)
            .blocks(&[TRANSMITTER])
            .build();
        if let Err(error) = r.block_entity_part(&transmitter_kind, TransmitterPart) {
            cx.refuse(&format!(
                "rftoolsutility: the matter transmitter part was refused: {error}"
            ));
            return;
        }
        r.block_energy(&transmitter, transmitter_energy());

        let receiver = r.block_key(RECEIVER);
        let receiver_kind = r
            .block_entity_type(RECEIVER_TYPE)
            .blocks(&[RECEIVER])
            .build();
        if let Err(error) = r.block_entity_part(&receiver_kind, ReceiverPart) {
            cx.refuse(&format!(
                "rftoolsutility: the matter receiver part was refused: {error}"
            ));
            return;
        }
        r.block_energy(&receiver, receiver_energy());
        let _ = TRANSMITTER_ITEM.set(r.item_key(TRANSMITTER));
        let _ = RECEIVER_ITEM.set(r.item_key(RECEIVER));
        r.block_key(BOOSTER);

        // Slice 68: the dialing family. The dialing device keeps a 50,000 FE buffer; the
        // simple dialer is a redstone-driven block entity that dials through the same table.
        let dialer = r.block_key(DIALER);
        let _ = DIALER_ITEM.set(r.item_key(DIALER));
        let dialer_kind = r.block_entity_type(DIALER_TYPE).blocks(&[DIALER]).build();
        if let Err(error) = r.block_entity_part(&dialer_kind, DialerPart) {
            cx.refuse(&format!(
                "rftoolsutility: the dialing device part was refused: {error}"
            ));
            return;
        }
        r.block_energy(&dialer, dialer_energy());
        r.block_key(SIMPLE_DIALER);
        let _ = SIMPLE_DIALER_ITEM.set(r.item_key(SIMPLE_DIALER));
        let simple_kind = r
            .block_entity_type(SIMPLE_DIALER_TYPE)
            .blocks(&[SIMPLE_DIALER])
            .build();
        if let Err(error) = r.block_entity_part(&simple_kind, SimpleDialerPart) {
            cx.refuse(&format!(
                "rftoolsutility: the simple dialer part was refused: {error}"
            ));
        }

        // Slice 11: the sensor's block entity and its redstone Part. The 10-tick check reads the
        // block on the input side and writes the `signal` state the two redstone methods report.
        let _ = SENSOR_ITEM.set(r.item_key(SENSOR));
        let sensor_kind = r.block_entity_type(SENSOR_TYPE).blocks(&[SENSOR]).build();
        if let Err(error) = r.block_entity_part(&sensor_kind, SensorPart) {
            cx.refuse(&format!(
                "rftoolsutility: the sensor part was refused: {error}"
            ));
        }

        // Slice 12: the sequencer's block entity, pattern state machine and redstone Part, on the
        // same iron-block template and `signal` state as its sibling the sensor.
        let _ = SEQUENCER_ITEM.set(r.item_key(SEQUENCER));
        let sequencer_kind = r
            .block_entity_type(SEQUENCER_TYPE)
            .blocks(&[SEQUENCER])
            .build();
        if let Err(error) = r.block_entity_part(&sequencer_kind, SequencerPart) {
            cx.refuse(&format!(
                "rftoolsutility: the sequencer part was refused: {error}"
            ));
        }

        // Slice 13: the timer's block entity, countdown state machine and redstone Part, on the
        // same iron-block template and `signal` state as the sensor and the sequencer.
        let _ = TIMER_ITEM.set(r.item_key(TIMER));
        let timer_kind = r.block_entity_type(TIMER_TYPE).blocks(&[TIMER]).build();
        if let Err(error) = r.block_entity_part(&timer_kind, TimerPart) {
            cx.refuse(&format!(
                "rftoolsutility: the timer part was refused: {error}"
            ));
        }

        // Slice 14: the counter's block entity, rising-edge count and redstone Part, on the same
        // iron-block template and `signal` state as its three logic siblings.
        let _ = COUNTER_ITEM.set(r.item_key(COUNTER));
        let counter_kind = r.block_entity_type(COUNTER_TYPE).blocks(&[COUNTER]).build();
        if let Err(error) = r.block_entity_part(&counter_kind, CounterPart) {
            cx.refuse(&format!(
                "rftoolsutility: the counter part was refused: {error}"
            ));
        }

        // Slice 15: the analog's block entity and redstone Part, on the same iron-block template
        // as its logic siblings, but with a 16-value `signal` state for its exact 0..15 output.
        let _ = ANALOG_ITEM.set(r.item_key(ANALOG));
        let analog_kind = r.block_entity_type(ANALOG_TYPE).blocks(&[ANALOG]).build();
        if let Err(error) = r.block_entity_part(&analog_kind, AnalogPart) {
            cx.refuse(&format!(
                "rftoolsutility: the analog part was refused: {error}"
            ));
        }

        // Slice 16: the logic gate's block entity, three-input tick and redstone Part, on the same
        // iron-block template and `signal` state as its four 15/0 logic siblings.
        let _ = LOGIC_ITEM.set(r.item_key(LOGIC));
        let logic_kind = r.block_entity_type(LOGIC_TYPE).blocks(&[LOGIC]).build();
        if let Err(error) = r.block_entity_part(&logic_kind, LogicPart) {
            cx.refuse(&format!(
                "rftoolsutility: the logic part was refused: {error}"
            ));
        }

        // Slice 17: the inventory checker's block entity, ten-tick neighbour-item check and
        // redstone Part, on the same iron-block template and `signal` state as its five siblings.
        let _ = INVCHECKER_ITEM.set(r.item_key(INVCHECKER));
        let invchecker_kind = r
            .block_entity_type(INVCHECKER_TYPE)
            .blocks(&[INVCHECKER])
            .build();
        if let Err(error) = r.block_entity_part(&invchecker_kind, InvCheckerPart) {
            cx.refuse(&format!(
                "rftoolsutility: the invchecker part was refused: {error}"
            ));
        }

        // Slice 18: the redstone transmitter and receiver. Both are block entities on the
        // iron-block template; the transmitter writes the world-saved channel table from its
        // input-side neighbour, the receiver reads it back as a real 0..15 redstone signal.
        // No menu or renderer is declared — `redstone-set` replaces the two GUIs.
        let tx_item = r.item_key(RED_TRANSMITTER);
        let _ = RED_TX_ITEM.set(tx_item);
        // Slice 63: the channel block item's implicit channel component on placement.
        r.item_part(tx_item, RedTxItemPart);
        // Slice 63: the information item the channel click writes (its GUI is not ported).
        let _ = RED_INFO_ITEM.set(r.item_key(RED_INFO));
        // Slice 64: the button module item's sneak arm (its channel rides its own component).
        let button_item = r.item_key(BUTTON_MODULE);
        r.item_part(button_item, ButtonModuleItemPart);
        let tx_kind = r
            .block_entity_type(RED_TX_TYPE)
            .blocks(&[RED_TRANSMITTER])
            .build();
        if let Err(error) = r.block_entity_part(&tx_kind, RedTransmitterPart) {
            cx.refuse(&format!(
                "rftoolsutility: the redstone transmitter part was refused: {error}"
            ));
        }
        let rx_item = r.item_key(RED_RECEIVER);
        let _ = RED_RX_ITEM.set(rx_item);
        r.item_part(rx_item, RedRxItemPart);
        let rx_kind = r
            .block_entity_type(RED_RX_TYPE)
            .blocks(&[RED_RECEIVER])
            .build();
        if let Err(error) = r.block_entity_part(&rx_kind, RedReceiverPart) {
            cx.refuse(&format!(
                "rftoolsutility: the redstone receiver part was refused: {error}"
            ));
        }

        // Slice 19: the wire's block entity, directional redstone Part and per-tick propagation.
        // Both the strength and the input side live in the block state because the redstone hook
        // reads state, not the block entity's saved compound. No menu or renderer is declared —
        // `wire-set` replaces the GUI that wrote the jar's `logic_facing`.
        let _ = WIRE_ITEM.set(r.item_key(WIRE));
        let wire_kind = r.block_entity_type(WIRE_TYPE).blocks(&[WIRE]).build();
        if let Err(error) = r.block_entity_part(&wire_kind, WirePart) {
            cx.refuse(&format!(
                "rftoolsutility: the wire part was refused: {error}"
            ));
        }

        // Slice 20 + 21 + 22 + 23 + 24: the environmental controller's block entity, seven-slot
        // module container and energy domain, and its four requested effect keys. Regeneration and
        // regeneration+ name `minecraft:regeneration` (amplifiers 0/2, 0.0015/0.0045); the slice-22
        // haste module names a distinct `minecraft:haste` at amplifier 0 / 0.001. The modules' items
        // are carried content. No GUI and no renderer: `environmental-set`/`buffer` replace them.
        let env = r.block_key(ENV_CONTROLLER);
        let env_kind = r
            .block_entity_type(ENV_CONTROLLER_TYPE)
            .blocks(&[ENV_CONTROLLER])
            .build();
        if let Err(error) = r.block_entity_part(&env_kind, EnvironmentalPart) {
            cx.refuse(&format!(
                "rftoolsutility: the environmental controller part was refused: {error}"
            ));
            return;
        }
        r.block_container(&env, environmental_container());
        r.block_energy(&env, environmental_energy());
        let _ = ENV_EFFECT_KEY.set(r.effect_key("minecraft:regeneration"));
        r.item_key(ENV_REGEN_MODULE);
        // Slice 21: the second module declares the same potion at amplifier 2 and its own cost.
        r.item_key(ENV_PLUS_MODULE);
        // Slice 22: the distinct haste potion needs its own resolved registry slot.
        let _ = ENV_HASTE_EFFECT_KEY.set(r.effect_key("minecraft:haste"));
        r.item_key(ENV_HASTE_MODULE);
        // Slice 33: haste+ declares the same `minecraft:haste` potion at amplifier 2; no new
        // effect key is needed (plain haste's slot above serves both).
        r.item_key(ENV_HASTEPLUS_MODULE);
        // Slice 23: the distinct speed potion needs its own resolved registry slot too.
        let _ = ENV_SPEED_EFFECT_KEY.set(r.effect_key("minecraft:speed"));
        r.item_key(ENV_SPEED_MODULE);
        // Slice 35: speed+ declares the same `minecraft:speed` potion at amplifier 2; no new
        // effect key is needed (plain speed's slot above serves both).
        r.item_key(ENV_SPEEDPLUS_MODULE);
        // Slice 24: the distinct night vision potion needs its own resolved registry slot too.
        let _ = ENV_NIGHTVISION_EFFECT_KEY.set(r.effect_key("minecraft:night_vision"));
        r.item_key(ENV_NIGHTVISION_MODULE);
        // Slice 25: the distinct luck potion needs its own resolved registry slot too.
        let _ = ENV_LUCK_EFFECT_KEY.set(r.effect_key("minecraft:luck"));
        r.item_key(ENV_LUCK_MODULE);
        // Slice 26: the distinct water breathing potion needs its own resolved registry slot too.
        let _ = ENV_WATERBREATHING_EFFECT_KEY.set(r.effect_key("minecraft:water_breathing"));
        r.item_key(ENV_WATERBREATHING_MODULE);
        // Slice 27: the distinct poison potion needs its own resolved registry slot too.
        let _ = ENV_POISON_EFFECT_KEY.set(r.effect_key("minecraft:poison"));
        r.item_key(ENV_POISON_MODULE);
        // Slice 28: the artefact has no strength module; glowing is the honest eighth id.
        let _ = ENV_GLOWING_EFFECT_KEY.set(r.effect_key("minecraft:glowing"));
        r.item_key(ENV_GLOWING_MODULE);
        // Slice 29: the distinct blindness potion needs its own resolved registry slot too.
        let _ = ENV_BLINDNESS_EFFECT_KEY.set(r.effect_key("minecraft:blindness"));
        r.item_key(ENV_BLINDNESS_MODULE);
        // Slice 30: the distinct saturation potion needs its own resolved registry slot too.
        let _ = ENV_SATURATION_EFFECT_KEY.set(r.effect_key("minecraft:saturation"));
        r.item_key(ENV_SATURATION_MODULE);
        // Slice 34: saturation+ declares the same `minecraft:saturation` potion at amplifier 2;
        // no new effect key is needed (plain saturation's slot above serves both).
        r.item_key(ENV_SATURATIONPLUS_MODULE);
        // Slice 31: the distinct slowness potion needs its own resolved registry slot too.
        let _ = ENV_SLOWNESS_EFFECT_KEY.set(r.effect_key("minecraft:slowness"));
        r.item_key(ENV_SLOWNESS_MODULE);
        // Slice 32: the distinct weakness potion needs its own resolved registry slot too.
        let _ = ENV_WEAKNESS_EFFECT_KEY.set(r.effect_key("minecraft:weakness"));
        r.item_key(ENV_WEAKNESS_MODULE);
        // Slice 36: featherfalling is a BuffEModule with no potion and no effect key; the
        // `living_fall` hook below is its whole surface.
        r.item_key(ENV_FEATHERFALLING_MODULE);
        // Slice 37: featherfallingplus is likewise a BuffEModule with no potion and no
        // effect key; the `living_fall` hook's cancel branch is its whole surface.
        r.item_key(ENV_FEATHERFALLINGPLUS_MODULE);
        // Slice 39: noteleport is likewise a BuffEModule with no potion and no effect
        // key; the two teleport hooks' cancel branches are its whole surface.
        r.item_key(ENV_NOTELEPORT_MODULE);
        // Slice 40: peaceful is likewise a BuffEModule with no potion and no effect
        // key; the spawn-placement check's Fail branch is its whole surface.
        r.item_key(ENV_PEACEFUL_MODULE);
        // Slice 41: the charged porter — an energy item whose dialed receiver target and
        // countdown ride in its component, answered by the `ITEM_ENERGY` capability.
        let porter_item = r.item_key(PORTER);
        let _ = PORTER_ITEM.set(porter_item);
        r.item_part(porter_item, PorterPart);
        r.item_capability(&mod_api::ITEM_ENERGY, PORTER, |_, place| {
            Some(Box::new(PorterEnergy::new(place.clone(), PORTER_CAPACITY)))
        });
        // Slice 42: the advanced charged porter — the same component and capability at
        // the million buffer, with its own part (the target list and the faster timer).
        let advanced_porter_item = r.item_key(ADVANCED_PORTER);
        let _ = ADVANCED_PORTER_ITEM.set(advanced_porter_item);
        r.item_part(advanced_porter_item, AdvancedPorterPart);
        r.item_capability(&mod_api::ITEM_ENERGY, ADVANCED_PORTER, |_, place| {
            Some(Box::new(PorterEnergy::new(
                place.clone(),
                ADVANCED_PORTER_CAPACITY,
            )))
        });
        // Slice 43: the syringe — its capture rides in the `syringe_data` component
        // (declared in `component_types` below), written by its ItemPart's
        // entity interactions.
        let syringe_item = r.item_key(SYRINGE);
        r.item_part(syringe_item, SyringePart);
        // Slice 44: the teleport probe — its probed destination/readiness
        // snapshot rides in the `probe_data` component (declared below),
        // written by its ItemPart's use on a dialed transmitter.
        let probe_item = r.item_key(PROBE);
        r.item_part(probe_item, ProbePart);
        // Slice 50: the screen-link item — its click on a screen stores the
        // reference on the stack (`ScreenLinkItem.useOn`).
        let screen_link_item = r.item_key(SCREEN_LINK);
        r.item_part(screen_link_item, ScreenLinkPart);
        // Slice 47: the screen block — a block entity carrying its eleven
        // module slots' parsed state (written by `/rftoolsutility screen-set`).
        let _ = SCREEN_ITEM.set(r.item_key(SCREEN));
        let screen_kind = r
            .block_entity_type(SCREEN_TYPE_ID)
            .blocks(&[SCREEN])
            .build();
        if let Err(error) = r.block_entity_part(&screen_kind, ScreenPart) {
            cx.refuse(&format!(
                "rftoolsutility: the screen part was refused: {error}"
            ));
        }
        // Slice 48: the screen controller — its own block entity with the
        // 60,000 FE energy buffer and the ticking power pass.
        let controller_block = r.block_key(SCREEN_CONTROLLER);
        let _ = SCREEN_CONTROLLER_ITEM.set(r.item_key(SCREEN_CONTROLLER));
        let controller_kind = r
            .block_entity_type(SCREEN_CONTROLLER_TYPE_ID)
            .blocks(&[SCREEN_CONTROLLER])
            .build();
        if let Err(error) = r.block_entity_part(&controller_kind, ScreenControllerPart) {
            cx.refuse(&format!(
                "rftoolsutility: the screen controller part was refused: {error}"
            ));
        }
        r.block_energy(&controller_block, screen_controller_energy());
        // Slice 49: the hitblock — an extension block whose saved offset
        // forwards its attacks to a screen (the GUI placer's command here).
        let _ = HITBLOCK_ITEM.set(r.item_key(HITBLOCK));
        let hitblock_kind = r
            .block_entity_type(HITBLOCK_TYPE_ID)
            .blocks(&[HITBLOCK])
            .build();
        if let Err(error) = r.block_entity_part(&hitblock_kind, HitblockPart) {
            cx.refuse(&format!(
                "rftoolsutility: the hitblock part was refused: {error}"
            ));
        }
        // Slice 46: the syringe kind now matches and assembles (the module
        // recipes' grid craft). Its item keys resolve once here; a craft-time
        // match takes no host. Foreign-namespace ids (rftoolsbase) are only
        // requested when the item registry already names them: requesting an
        // absent item refuses the whole load ("requested unknown item
        // rftoolsbase:infused_enderpearl", hosted run 49560227721), and the
        // three recipes naming it simply never match without the parent mod.
        let known_items = cx.registry("minecraft:item").unwrap_or_default();
        let syringe_kind = SyringeRecipeKind {
            keys: SYRINGE_KIND_ITEMS
                .iter()
                .filter(|id| {
                    !id.contains(':')
                        || id.starts_with("minecraft:")
                        || id.starts_with("rftoolsutility:")
                        || known_items.iter().any(|known| known == *id)
                })
                .map(|id| (*id, r.item_key(id)))
                .collect(),
        };
        r.register_crafting_recipe_serializer("rftoolsutility:syringe", syringe_kind);
    }

    /// Before content loads: declare the porter's `chargedporter_data` component
    /// (`TeleporterModule.ITEM_CHARGEDPORTER_DATA`), which the porter item's uses write.
    fn component_types(&self, _context: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        event.types.push(PORTER_COMPONENT.to_owned());
        // Slice 43: the syringe's `{mob, level}` (`SpawnerModule.ITEM_SYRINGE_DATA`).
        event.types.push(SYRINGE_COMPONENT.to_owned());
        // Slice 44: the probe's `{dim, pos, status}` snapshot (no upstream
        // counterpart component — the GUI-less storage, see ProbePart).
        event.types.push(PROBE_COMPONENT.to_owned());
        // Slice 50: the screen link's `{dim, pos}` target reference
        // (`ModuleTools.setPositionInModule` upstream writes it on the stack).
        event.types.push(SCREENLINK_COMPONENT.to_owned());
        // Slice 63: the channel family's two components
        // (`LogicBlockModule.ITEM_REDSTONECHANNEL_DATA` / `ITEM_REDSTONE_INFORMATION_DATA`).
        event.types.push(RED_CHANNEL_COMPONENT.to_owned());
        event.types.push(RED_INFO_COMPONENT.to_owned());
    }

    /// `UseItemOnBlockEvent` at the block phase: the tank's container click, taken before the
    /// block's own use and before the item's `useOn`, so a water bucket does not also empty onto
    /// the ground (the engine runs the item's `useOn` even when a block part answered, measured at
    /// this pin). A click that is not a container is left to vanilla.
    fn use_item_on_block(&self, host: HostSide<'_>, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
        if event.phase != UsePhase::Block {
            return Flow::Continue;
        }
        let host = match host {
            HostSide::Server(host) => host,
            HostSide::Client(client) => {
                // The client predicts nothing for a bucket on the tank: the tank write and the
                // hand swap are the server's, and a prediction here empties the bucket locally
                // (this client's copy of the tank's contents may be stale).
                let Some(stack) = event.click.stack else {
                    return Flow::Continue;
                };
                let held = stack.item().id(client);
                if matches!(
                    bucket_click(&held, &Tank::new()),
                    Click::Fill { .. } | Click::Refused
                ) {
                    *event.cancellation_result = InteractionResult::Success;
                    return Flow::Cancel;
                }
                return Flow::Continue;
            }
        };
        let click = event.click;
        let Some(player) = host.player(click.player) else {
            return Flow::Continue;
        };
        let Some(level) = player.level(&*host) else {
            return Flow::Continue;
        };
        let Some(stack) = click.stack else {
            // An empty hand opens the tank's menu (`TankTE`'s CONTAINER capability,
            // `useWithoutItem`). At this pin `player.open_menu` only reaches a LAN
            // guest's connection: for the world's own player, leaving the click
            // uncancelled lets the engine's own `use_hand.rs` content-menu open
            // (`open_block_effect_menu` -> `open_mod_menu`) install the tank's
            // one-slot container on the integrated screen, where `ctl click-slot`
            // can fill and clear the filter slot. Cancel only when a guest's menu
            // actually opened.
            if tank_at(host, level, click.pos).is_none() {
                return Flow::Continue;
            }
            MENU_TANK
                .lock()
                .expect("the menu tank map is never poisoned")
                .insert(click.player, click.pos);
            if let Some(entity) = tank_entity(host, level, click.pos)
                && matches!(player.open_menu(host, entity), Ok(true))
            {
                *event.cancellation_result = InteractionResult::Success;
                return Flow::Cancel;
            }
            return Flow::Continue;
        };
        let held = stack.item().id(&*host);
        let Some(tank) = tank_at(host, level, click.pos) else {
            return Flow::Continue;
        };
        // The filter slot's stack locks the tank to its fluid (`TankTE.isFluidValid`):
        // the menu's one container slot is the container's slot 0.
        let filter_place = ItemPlace::BlockEntity {
            level,
            pos: click.pos,
            side: None,
            slot: TANK_FILTER,
        };
        let filter = filter_place.stack(host);
        let filter = filter.map(|stack| stack.item().id(&*host));
        let decision = bucket_click_filtered(&held, &tank, filter.as_deref());
        let accepted = match decision {
            Click::NotYours => {
                // A container the engine knows and the runtime does not (a mod's own): the
                // engine's `FluidUtil` moves it, as upstream's `FluidUtil` did.
                if !is_fluid_container(host, player, click.hand) {
                    return Flow::Continue;
                }
                let side = Direction::ALL
                    .into_iter()
                    .find(|direction| direction.normal() == click.hit.face);
                fluid_util::interact_with_fluid_handler(
                    host, player, click.hand, level, click.pos, side,
                )
            }
            // A refused container click is consumed and does nothing: upstream answers `PASS`,
            // which empties the bucket beside the tank (the recorded deviation).
            Click::Refused => true,
            move_it => bucket_move(host, click, move_it, &tank),
        };
        *event.cancellation_result = if accepted {
            InteractionResult::Success
        } else {
            InteractionResult::Fail
        };
        Flow::Cancel
    }

    /// The tank's menu filter slot (`TankTE.SLOT_FILTER`), mirrored from the client's
    /// stand-in container onto the real tank's `ITEMS` slot 0. An integrated
    /// Horizon client's `remote_open_screen_body` cannot match a content block's
    /// `BlockEntity::Mod` to its block (`BlockEntity::for_block` knows only vanilla
    /// templates), so `ctl click-slot` on the menu's slot 300 reaches a stand-in
    /// at `(i32::MIN, 0, 0)`. Cancelling a pickup click here writes the real tank's
    /// filter slot and makes the server resend the real menu contents
    /// (`Slots::Block(pos)`), so the menu shows what the tank actually holds.
    /// Only fluid containers may sit in the slot (`TankTE.CONTAINER_FACTORY`).
    fn container_click(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ContainerClickEvent<'_>,
    ) -> Flow {
        feedback(
            host,
            &format!(
                "[tank-clk] slot={} button={} mode={} player={:x}",
                event.slot, event.button, event.mode, event.player
            ),
        );
        if event.slot != i32::try_from(TANK_FILTER).unwrap_or(0) || event.mode != 0 {
            return Flow::Continue;
        }
        let Some(pos) = MENU_TANK
            .lock()
            .expect("the menu tank map is never poisoned")
            .get(&event.player)
            .copied()
        else {
            feedback(host, "[tank-clk] no MENU_TANK entry");
            return Flow::Continue;
        };
        let Some(player) = host.player(event.player) else {
            feedback(host, "[tank-clk] no player");
            return Flow::Continue;
        };
        let Some(level) = player.level(&*host) else {
            feedback(host, "[tank-clk] no level");
            return Flow::Continue;
        };
        let block_id = level.block(&*host, pos).map(|block| block.id(&*host));
        if block_id.as_deref() != Some(TANK) {
            feedback(
                host,
                &format!("[tank-clk] block at {pos:?} is {block_id:?}"),
            );
            return Flow::Continue;
        }
        let place = ItemPlace::BlockEntity {
            level,
            pos,
            side: None,
            slot: TANK_FILTER,
        };
        let current = place.stack(host);
        let current_id = current
            .as_ref()
            .map(|stack| stack.item().id(&*host).to_owned());
        let held_id = event
            .carried
            .map(|stack| stack.item().id(&*host).to_owned());
        match (held_id.as_deref(), current_id.as_deref()) {
            (Some(held), None) if holds_filter_item(held) => {
                let Some(key) = Identifier::parse(held)
                    .ok()
                    .and_then(|id| host.item_key(&id))
                else {
                    return Flow::Continue;
                };
                let resource = ItemResource::of(&ItemStack::of(key));
                let moved: Result<u32, ()> =
                    host.transaction(|host, tx| Ok(place.insert(host, tx, &resource, 1)));
                let after = place.stack(host).map(|s| s.item().id(&*host).to_owned());
                feedback(
                    host,
                    &format!("[tank-clk] insert {held} moved={moved:?} now={after:?}"),
                );
                if moved == Ok(1) {
                    Flow::Cancel
                } else {
                    Flow::Continue
                }
            }
            (None, Some(current)) if holds_filter_item(current) => {
                let Some(key) = Identifier::parse(current)
                    .ok()
                    .and_then(|id| host.item_key(&id))
                else {
                    return Flow::Continue;
                };
                let resource = ItemResource::of(&ItemStack::of(key));
                let moved: Result<u32, ()> =
                    host.transaction(|host, tx| Ok(place.extract(host, tx, &resource, 1)));
                feedback(
                    host,
                    &format!("[tank-clk] extract {current} moved={moved:?}"),
                );
                if moved == Ok(1) {
                    let _ = player.give_stack(host, ItemStack::of(key));
                    Flow::Cancel
                } else {
                    Flow::Continue
                }
            }
            _ => {
                feedback(
                    host,
                    &format!("[tank-clk] match fail held={held_id:?} current={current_id:?}"),
                );
                Flow::Continue
            }
        }
    }

    /// Apply the hand swaps a bucket move queued (`PENDING_SWAP`).
    fn server_tick(&self, host: &mut dyn ServerHost, _event: &mut ServerTickEvent<'_>) {
        // Slice 36: the featherfalling countdown lives in the controller's
        // block-entity tick, not here (see `environmental_tick`).
        let swaps: Vec<PendingSwap> = std::mem::take(
            &mut *PENDING_SWAP
                .lock()
                .expect("the swap queue is never poisoned"),
        )
        .into_values()
        .collect();
        for swap in swaps {
            let Some(player) = host.player(swap.player) else {
                continue;
            };
            let now = host
                .living(player.entity())
                .and_then(|living| living.hand_item(&*host, swap.hand))
                .map(|stack| stack.item().id(&*host));
            if now.as_deref() != Some(swap.expected.as_str()) {
                continue;
            }
            set_hand(host, player, swap.hand, swap.result);
        }
        // Slice 41: the porter stacks a use queued, and the teleports a finished countdown
        // owes (upstream's deferred `performDelayedTeleports` shape).
        let porter_stacks: Vec<PendingPorterStack> = std::mem::take(
            &mut *PENDING_PORTER_STACK
                .lock()
                .expect("the porter stack queue is never poisoned"),
        )
        .into_values()
        .collect();
        for pending in porter_stacks {
            let Some(player) = host.player(pending.player) else {
                continue;
            };
            let now = host
                .living(player.entity())
                .and_then(|living| living.hand_item(&*host, pending.hand))
                .map(|stack| stack.item().id(&*host));
            if now.as_deref() != Some(pending.expected.as_str()) {
                continue;
            }
            let slot = match pending.hand {
                Hand::Main => player
                    .selected_slot(&*host)
                    .and_then(|slot| u32::try_from(slot).ok()),
                Hand::Off => Some(40),
            };
            if let Some(slot) = slot {
                let _ = player.set_inventory_slot(host, slot, Some(pending.stack));
            }
        }
        let teleports: Vec<(u128, String, [f64; 3])> = std::mem::take(
            &mut *PENDING_PORTER_TELEPORT
                .lock()
                .expect("the porter teleport queue is never poisoned"),
        );
        for (uuid, dim, target) in teleports {
            let Some(player) = host.player(uuid) else {
                continue;
            };
            let _ = player.entity().teleport_to_level(host, &dim, target, None);
        }
    }

    /// Slices 36–37: `ForgeEventHandlers.onLivingFall` — a player carrying the
    /// featherfalling buff falls at half the damage multiplier, and a player carrying
    /// featherfallingplus has the fall cancelled outright (the handler's second `if`;
    /// cancel dominates when both buffs are carried). The hook takes no host, so the
    /// buffed sets are the caches the controller tick fills. The pin honours the cancel
    /// write-back: `landing.rs` returns without damage when `cancel` comes back true.
    fn living_fall(&self, _context: &dyn LoopContext, event: &mut LivingFallEvent<'_>) -> Flow {
        let (multiplier, cancelled) = featherfalling_fall(
            event.kind,
            featherfalling_buffed(event.entity),
            featherfallingplus_buffed(event.entity),
            event.multiplier,
        );
        event.multiplier = multiplier;
        if cancelled {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    /// Slice 38: `player_toggle_flight` — a player starting flight is refused
    /// unless they carry the flight buff or may already fly (creative/spectator
    /// abilities). Vanilla honours a toggle only for a player who may fly, and
    /// the flight module's grant writes exactly that permission, so a buffed
    /// survival player is allowed and an unbuffed one is sent their abilities
    /// back, as vanilla does for what it refuses.
    fn player_toggle_flight(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerToggleFlightEvent<'_>,
    ) -> Flow {
        if !event.flying {
            return Flow::Continue;
        }
        let Some(player) = host.player(event.player) else {
            return Flow::Continue;
        };
        let buffed = flight_buffed(player.entity().id());
        let allowed = player
            .abilities(&*host)
            .is_some_and(|abilities| abilities.instabuild || abilities.may_fly);
        if flight_granted_may_fly("minecraft:player", buffed) || allowed {
            Flow::Continue
        } else {
            event.cancelled = true;
            Flow::Cancel
        }
    }

    /// Slice 39: `ForgeEventHandlers.onPearlTeleport` — an ender pearl whose source or
    /// target lies in a marked no-teleport area (for an entity that area's controller
    /// affects) is cancelled: the pearl is spent, but the owner is not moved, takes no
    /// fall damage and rolls no endermite (the pin's cancel branch). The owner is
    /// classified through the host the hook is handed.
    /// Slice 49: `ScreenHitBlock.attack` (upstream client-side at
    /// `ScreenHitBlock.java:55-79`): a left-click on a hitblock never digs
    /// (upstream's block is unbreakable) and forwards to the screen at its
    /// stored offset when that target is a screen, recording the hit there.
    /// The pin event carries pos/face/state only — no fractional location —
    /// so the forwarded record is the offset-resolved screen, face and count.
    fn left_click_block(&self, host: &mut dyn ServerHost, event: &mut LeftClickBlockEvent) -> Flow {
        if event.state.block().id(&*host) != HITBLOCK {
            return Flow::Continue;
        }
        event.cancelled = true;
        let pos = event.pos;
        let Some(level) = ticking_level(&*host) else {
            return Flow::Cancel;
        };
        let Some(entity) = machine_at(&*host, level, pos, HITBLOCK) else {
            return Flow::Cancel;
        };
        let Some(mut data) = entity.data(&*host) else {
            return Flow::Cancel;
        };
        let offset = hitblock_offset_of(&data);
        let hits = read_int_or(&data, "hits", 0) + 1;
        write_int(&mut data, "hits", hits);
        let _ = entity.replace_data(host, data);
        let is_screen = machine_at(
            &*host,
            level,
            [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]],
            SCREEN,
        )
        .is_some();
        if let Some(forward) = hit_forward(pos, offset, event.face, is_screen)
            && let Some(screen) = machine_at(&*host, level, forward.screen, SCREEN)
            && let Some(mut sdata) = screen.data(&*host)
        {
            let count = screen_lasthit_of(&sdata).map_or(1, |hit| hit.count + 1);
            write_screen_lasthit(
                &mut sdata,
                &HitRecord {
                    from: pos,
                    face: forward.face,
                    count,
                },
            );
            let _ = screen.replace_data(host, sdata);
        }
        Flow::Cancel
    }

    fn ender_pearl_teleport(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EnderPearlTeleportEvent<'_>,
    ) -> Flow {
        let owner = event.owner;
        let player = ticking_level(&*host)
            .and_then(|level| level.online_players(&*host))
            .and_then(|players| players.into_iter().find(|player| player.entity() == owner));
        let name = player.and_then(|player| player.name(&*host));
        let vetoed = noteleport_area_veto(
            event.from,
            *event.target,
            player.is_some(),
            host.mob(owner).is_some(),
            owner.classification(&*host) == Some(MobCategory::Monster),
            name.as_deref(),
        );
        if vetoed {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    /// Slice 39: `ForgeEventHandlers.onEntityTeleport` — an enderman's or shulker's own
    /// teleport is vetoed by the same marked-area rule. The hook is loop-context (no
    /// host) and carries only the entity kind, so the classification is read from it:
    /// both kinds are mobs and enemies upstream.
    fn ender_entity_teleport(
        &self,
        _context: &dyn LoopContext,
        event: &mut EnderEntityTeleportEvent<'_>,
    ) -> Flow {
        let is_enemy = matches!(event.kind, "minecraft:enderman" | "minecraft:shulker");
        if noteleport_area_veto(event.from, *event.target, false, true, is_enemy, None) {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    /// Slice 40: `ForgeEventHandlers.onEntitySpawnEvent` (registered with the
    /// spawn canceler as `ModSetup` does) — an `Enemy` whose spawn position lies
    /// in a marked peaceful area is refused. The pin's placement check honours
    /// the write-back: `Fail` maps to `false` after the hook returns
    /// (`mobs/natural_spawning.rs`), and every `checkSpawnRules` caller drops
    /// the spawn on `false`. The hook carries no classification handle, so the
    /// enemy test is the runtime's kind list.
    fn mob_spawn_placement_check(
        &self,
        _host: &dyn Host,
        event: &mut MobSpawnPlacementCheckEvent<'_>,
    ) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        if peaceful_area_refuses(event.kind, pos) {
            *event.result = SpawnCheck::Fail;
        }
    }

    /// `BlockDropsEvent`: a broken tank's own item carries the tank's contents, so placing the
    /// item puts them back (`TankTE`'s loot table copies `mcjtylib:item_fluids`; the port moves
    /// the same data as the vanilla `minecraft:block_entity_data` component, which vanilla's
    /// placement applies). An empty tank's item carries nothing. A broken crafter's item carries
    /// its own saved state the same way (`CrafterBaseTE.collectImplicitComponents` moves the
    /// inventory, the energy and the taught recipes onto the item).
    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        let block = level.state_block(event.state);
        if let Some(tier) = block.and_then(CrafterTier::from_block) {
            if let Some(item) = CRAFTER_ITEMS
                .get()
                .and_then(|items| items.get(tier.index()))
            {
                carry_machine(level, event, *item, tier.type_id());
            }
            return Flow::Continue;
        }
        if block == Some(SPAWNER) {
            if let Some(item) = SPAWNER_ITEM.get() {
                carry_machine(level, event, *item, SPAWNER_TYPE_ID);
            }
            return Flow::Continue;
        }
        if block == Some(SCREEN) {
            if let Some(item) = SCREEN_ITEM.get() {
                carry_machine(level, event, *item, SCREEN_TYPE_ID);
            }
            return Flow::Continue;
        }
        if block == Some(SCREEN_CONTROLLER) {
            if let Some(item) = SCREEN_CONTROLLER_ITEM.get() {
                carry_machine(level, event, *item, SCREEN_CONTROLLER_TYPE_ID);
            }
            return Flow::Continue;
        }
        if block == Some(HITBLOCK) {
            if let Some(item) = HITBLOCK_ITEM.get() {
                carry_machine(level, event, *item, HITBLOCK_TYPE_ID);
            }
            return Flow::Continue;
        }
        if block == Some(BEAMER) {
            if let Some(item) = BEAMER_ITEM.get() {
                carry_machine(level, event, *item, BEAMER_TYPE_ID);
            }
            return Flow::Continue;
        }
        if block == Some(TRANSMITTER) {
            if let Some(item) = TRANSMITTER_ITEM.get() {
                carry_machine(level, event, *item, TRANSMITTER_TYPE_ID);
            }
            return Flow::Continue;
        }
        if block == Some(DIALER) {
            if let Some(item) = DIALER_ITEM.get() {
                carry_machine(level, event, *item, DIALER_TYPE_ID);
            }
            return Flow::Continue;
        }
        if block == Some(SIMPLE_DIALER) {
            if let Some(item) = SIMPLE_DIALER_ITEM.get() {
                carry_machine(level, event, *item, SIMPLE_DIALER_TYPE_ID);
            }
            return Flow::Continue;
        }
        if block == Some(RECEIVER) {
            if let Some(item) = RECEIVER_ITEM.get() {
                carry_machine(level, event, *item, RECEIVER_TYPE_ID);
            }
            return Flow::Continue;
        }
        if block == Some(SENSOR) {
            if let Some(item) = SENSOR_ITEM.get() {
                carry_machine(level, event, *item, SENSOR_TYPE_ID);
            }
            return Flow::Continue;
        }
        if block == Some(SEQUENCER) {
            if let Some(item) = SEQUENCER_ITEM.get() {
                carry_machine(level, event, *item, SEQUENCER_TYPE_ID);
            }
            return Flow::Continue;
        }
        if block == Some(TIMER) {
            if let Some(item) = TIMER_ITEM.get() {
                carry_machine(level, event, *item, TIMER_TYPE_ID);
            }
            return Flow::Continue;
        }
        if block == Some(COUNTER) {
            if let Some(item) = COUNTER_ITEM.get() {
                carry_machine(level, event, *item, COUNTER_TYPE_ID);
            }
            return Flow::Continue;
        }
        if block == Some(ANALOG) {
            if let Some(item) = ANALOG_ITEM.get() {
                carry_machine(level, event, *item, ANALOG_TYPE_ID);
            }
            return Flow::Continue;
        }
        if block == Some(LOGIC) {
            if let Some(item) = LOGIC_ITEM.get() {
                carry_machine(level, event, *item, LOGIC_TYPE_ID);
            }
            return Flow::Continue;
        }
        if block == Some(INVCHECKER) {
            if let Some(item) = INVCHECKER_ITEM.get() {
                carry_machine(level, event, *item, INVCHECKER_TYPE_ID);
            }
            return Flow::Continue;
        }
        if block == Some(RED_TRANSMITTER) {
            if let Some(item) = RED_TX_ITEM.get() {
                carry_machine(level, event, *item, RED_TX_TYPE_ID);
                carry_channel(level, event, *item);
            }
            return Flow::Continue;
        }
        if block == Some(RED_RECEIVER) {
            if let Some(item) = RED_RX_ITEM.get() {
                carry_machine(level, event, *item, RED_RX_TYPE_ID);
                carry_channel(level, event, *item);
            }
            return Flow::Continue;
        }
        if block == Some(WIRE) {
            if let Some(item) = WIRE_ITEM.get() {
                carry_machine(level, event, *item, WIRE_TYPE_ID);
            }
            return Flow::Continue;
        }
        if block != Some(TANK) {
            return Flow::Continue;
        }
        let Some(entity) = event.block_entity else {
            return Flow::Continue;
        };
        let Some(saved) = level.block_entity_data(entity) else {
            return Flow::Continue;
        };
        if carried(&tank_of(&saved)).is_none() {
            return Flow::Continue;
        }
        let Some(item) = TANK_ITEM.get() else {
            return Flow::Continue;
        };
        let patch = entity_patch(&saved, TANK_TYPE_ID);
        for drop in event.drops.iter_mut() {
            if drop.stack.item() == *item {
                let _ = drop.stack.apply_components(&patch);
            }
        }
        Flow::Continue
    }

    /// `/rftoolsutility info|tank` and the crafter's controls (upstream has no commands: its
    /// controls are the GUI and the filter slot, and this slice has no GUI, so the harness needs
    /// a readout and a way to teach a recipe and stock a machine — the `/rftoolsbase energy`
    /// precedent).
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new(
            "rftoolsutility info <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::op(
            "rftoolsutility tank <pos:block_pos> <fluid:id> <mb:integer>",
            2,
        ));
        event.commands.push(Command::new(
            "rftoolsutility crafter <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::op(
            "rftoolsutility recipe <pos:block_pos> <index:integer> <recipe:id>",
            2,
        ));
        event.commands.push(Command::op(
            "rftoolsutility buffer <pos:block_pos> <slot:integer> <item:id> <count:integer>",
            2,
        ));
        event.commands.push(Command::op(
            "rftoolsutility energy <pos:block_pos> <amount:integer>",
            2,
        ));
        event.commands.push(Command::op(
            "rftoolsutility setting <pos:block_pos> <key:word> <value:word>",
            2,
        ));
        event.commands.push(Command::new(
            "rftoolsutility spawner <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::op(
            "rftoolsutility mob <pos:block_pos> <mob:id>",
            2,
        ));
        event.commands.push(Command::op(
            "rftoolsutility matter <pos:block_pos> <m0:number> <m1:number> <m2:number>",
            2,
        ));
        event.commands.push(Command::new(
            "rftoolsutility beamer <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::op(
            "rftoolsutility link <pos:block_pos> <dest:block_pos>",
            2,
        ));
        // Slice 9: the teleporter family's harness controls (upstream's dialing device and GUIs).
        event.commands.push(Command::op(
            "rftoolsutility dial <pos:block_pos> <dim:id> <x:integer> <y:integer> <z:integer>",
            2,
        ));
        // Slice 68: the dialing family's harness controls - the dialing device's GUI actions and
        // the simple dialer's item/wrench settings, as commands.
        event
            .commands
            .push(Command::new("rftoolsutility destinations [nonce:word]"));
        event.commands.push(Command::new(
            "rftoolsutility dialer <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::op(
            "rftoolsutility dialer-dial <pos:block_pos> <receiver:integer> [once:word]",
            2,
        ));
        event.commands.push(Command::op(
            "rftoolsutility dialer-check <pos:block_pos> <receiver:integer>",
            2,
        ));
        event.commands.push(Command::new(
            "rftoolsutility simpledialer <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::op(
            "rftoolsutility simpledialer-set <pos:block_pos> <transmitter:block_pos> <receiver:integer> <once:word> <side:word>",
            2,
        ));
        event.commands.push(Command::new(
            "rftoolsutility transmitter <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::new(
            "rftoolsutility receiver <pos:block_pos> [nonce:word]",
        ));
        // Slice 41: the charged porter's harness controls — a readout of the held porter's
        // component and the dial/charge a sneak-click and a charger would write.
        event.commands.push(Command::op(
            "rftoolsutility porter-set <dim:id> <x:integer> <y:integer> <z:integer> <energy:integer>",
            2,
        ));
        event
            .commands
            .push(Command::new("rftoolsutility porter [nonce:word]"));
        // Slice 42: the advanced porter's cycle selection — a player command (the wheel
        // sends it as the player's own chat, the buildinggadgets2 shape), moving the
        // selected target one stored slot forward or back.
        event
            .commands
            .push(Command::new("rftoolsutility porter-cycle <dir:word>"));
        // Slice 43: the syringe's harness readout — the held syringe's stored mob, level
        // and percent (upstream shows them in its tooltip and use message).
        event
            .commands
            .push(Command::new("rftoolsutility syringe [nonce:word]"));
        // Slice 44: the probe readout (held item, like `syringe`/`porter`).
        event
            .commands
            .push(Command::new("rftoolsutility probe [nonce:word]"));
        // Slice 45: the probe's force-teleport (the GUI double-click's
        // command equivalent, PorterTools.forceTeleport:43-59).
        event
            .commands
            .push(Command::new("rftoolsutility probe-teleport [nonce:word]"));
        // Slice 46: the module grid craft (the crafting table's command
        // equivalent; the engine still matches and assembles).
        event.commands.push(Command::new(
            "rftoolsutility module-craft <result:id> [nonce:word]",
        ));
        // Slice 47: the screen readout + module write (the screen GUI's
        // command equivalents, buffer/dial precedents).
        event.commands.push(Command::new(
            "rftoolsutility screen <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::new(
            "rftoolsutility screen-set <pos:block_pos> <slot:integer> <kind:word> <text:word> [nonce:word]",
        ));
        // Slice 51: the redstone module's channel + display mode (the module
        // GUI's editor). Two fields do not fit one word, hence its own command.
        event.commands.push(Command::new(
            "rftoolsutility screen-redstone <pos:block_pos> <slot:integer> <channel:integer> <analog:word> [nonce:word]",
        ));
        // Slice 65: the redstone module's block-monitor mode (channel -1): the
        // referenced block and the face the signal is read through.
        event.commands.push(Command::new(
            "rftoolsutility screen-redstone-monitor <pos:block_pos> <slot:integer> <target:block_pos> <side:word> <analog:word> [nonce:word]",
        ));
        // Slice 53: the counter module's target block + label (the module
        // item's sneak-click editor). Three coordinates do not fit one word.
        event.commands.push(Command::new(
            "rftoolsutility screen-counter <pos:block_pos> <slot:integer> <target:block_pos> <line:word> [nonce:word]",
        ));
        // Slice 61: the plus variant of the counter module (`counterplus_module`):
        // the same target/label editor; the module it writes is always active
        // and charged five times.
        event.commands.push(Command::new(
            "rftoolsutility screen-counterplus <pos:block_pos> <slot:integer> <target:block_pos> <line:word> [nonce:word]",
        ));
        // Slice 54: the energy module's target block, face and label (its
        // sneak-click editor writes pos, side and monitor).
        event.commands.push(Command::new(
            "rftoolsutility screen-energy <pos:block_pos> <slot:integer> <target:block_pos> <line:word> <side:word> [nonce:word]",
        ));
        // Slice 59: the plus variant of the energy module (`energyplus_module`):
        // the same target/face/label editor; the module it writes is always
        // active and charged five times.
        event.commands.push(Command::new(
            "rftoolsutility screen-energyplus <pos:block_pos> <slot:integer> <target:block_pos> <line:word> <side:word> [nonce:word]",
        ));
        // Slice 55: the fluid module's target block and label (its sneak-click
        // editor writes pos and monitor; the artefact's module has no side).
        event.commands.push(Command::new(
            "rftoolsutility screen-fluid <pos:block_pos> <slot:integer> <target:block_pos> <line:word> [nonce:word]",
        ));
        // Slice 60: the plus variant of the fluid module (`fluidplus_module`):
        // the same target/label editor; the module it writes is always active
        // and charged five times.
        event.commands.push(Command::new(
            "rftoolsutility screen-fluidplus <pos:block_pos> <slot:integer> <target:block_pos> <line:word> [nonce:word]",
        ));
        // Slice 56: the inventory module's target container and four slot
        // indices (its sneak-click editor writes pos; the GUI edits the slots).
        event.commands.push(Command::new(
            "rftoolsutility screen-inventory <pos:block_pos> <slot:integer> <target:block_pos> <s1:integer> <s2:integer> <s3:integer> <s4:integer> [nonce:word]",
        ));
        // Slice 62: the inventory plus module - the same write with the plus
        // flag (always active, five times the charge).
        event.commands.push(Command::new(
            "rftoolsutility screen-inventoryplus <pos:block_pos> <slot:integer> <target:block_pos> <s1:integer> <s2:integer> <s3:integer> <s4:integer> [nonce:word]",
        ));
        // Slice 57: the machine information module's target machine, tag index
        // and label (its sneak-click editor writes pos; the GUI picks the tag).
        event.commands.push(Command::new(
            "rftoolsutility screen-machineinfo <pos:block_pos> <slot:integer> <target:block_pos> <line:word> <tag:integer> [nonce:word]",
        ));
        // Slice 58: the button module's channel, toggle mode and label; the
        // command is also the GUI-less press (the module's mouse click).
        event.commands.push(Command::new(
            "rftoolsutility screen-button <pos:block_pos> <slot:integer> <channel:integer> <toggle:word> <line:word> [nonce:word]",
        ));
        // Slice 64: the same press with the channel, toggle and label taken from the held
        // button module's own component (the GUI's insert of a module item into a slot).
        event.commands.push(Command::new(
            "rftoolsutility screen-button-held <pos:block_pos> <slot:integer> [nonce:word]",
        ));
        // Slice 48: the controller readout + explicit screen link (the GUI
        // scan/detach commands' equivalents, beamer-link precedent).
        event.commands.push(Command::new(
            "rftoolsutility screen-controller <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::new(
            "rftoolsutility screen-link <pos:block_pos> <screen:block_pos> [nonce:word]",
        ));
        // Slice 49: the hitblock readout + offset link (the placer GUI's
        // command equivalents).
        event.commands.push(Command::new(
            "rftoolsutility hitblock <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::new(
            "rftoolsutility hitblock-link <pos:block_pos> <screen:block_pos> [nonce:word]",
        ));
        // Slice 50: the tablet readout + link write (the held-item GUI's
        // command equivalents; the link item's own click route is its part).
        event
            .commands
            .push(Command::new("rftoolsutility tablet [nonce:word]"));
        event.commands.push(Command::new(
            "rftoolsutility tablet-link <screen:block_pos> [nonce:word]",
        ));
        // Slice 10: the passive destination analyzer's readout (upstream's checks are GUI/beam).
        event.commands.push(Command::new(
            "rftoolsutility analyzer <pos:block_pos> [nonce:word]",
        ));
        // Slice 11: the sensor's GUI is replaced by two harness controls — a readout of the
        // strength it hands the redstone hook, and the setting the GUI would write.
        event.commands.push(Command::new(
            "rftoolsutility sensor <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::op(
            "rftoolsutility sensor-set <pos:block_pos> <kind:word> <target:id> <area:integer> <group:word> <facing:word>",
            2,
        ));
        // Slice 12: the sequencer's GUI-equivalent controls — a readout of its parsed state and a
        // way to write the 64-bit pattern and mode the GUI would teach.
        event.commands.push(Command::new(
            "rftoolsutility sequencer <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::op(
            "rftoolsutility sequencer-set <pos:block_pos> <mode:word> <bits:word> <delay:integer> <count:integer> <endstate:word> <facing:word>",
            2,
        ));
        // Slice 13: the timer's GUI equivalent — a readout of its parsed state and a way to write
        // the delay/pauses settings the jar's integer field and toggle button write.
        event.commands.push(Command::new(
            "rftoolsutility timer <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::op(
            "rftoolsutility timer-set <pos:block_pos> <delay:integer> <pauses:word> <facing:word>",
            2,
        ));
        // Slice 14: the counter's GUI equivalent — a readout of its parsed count/limit/latched
        // output and a way to write the limit (and reset the count) the GUI would set.
        event.commands.push(Command::new(
            "rftoolsutility counter <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::op(
            "rftoolsutility counter-set <pos:block_pos> <limit:integer> <facing:word>",
            2,
        ));
        // Slice 15: the analog's GUI-equivalent controls — a readout of its three inputs and exact
        // output, and a way to write the six arithmetic fields `GuiAnalog` would set.
        event.commands.push(Command::new(
            "rftoolsutility analog <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::op(
            "rftoolsutility analog-set <pos:block_pos> <mul_eq:number> <mul_less:number> <mul_greater:number> <add_eq:integer> <add_less:integer> <add_greater:integer> <facing:word>",
            2,
        ));
        // Slice 16: the logic gate's GUI-equivalent controls — a readout of its three inputs and
        // chosen truth-table cell, and a way to write the eight cells `GuiThreeLogic` would set.
        event.commands.push(Command::new(
            "rftoolsutility logic <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::op(
            "rftoolsutility logic-set <pos:block_pos> <l0:integer> <l1:integer> <l2:integer> <l3:integer> <l4:integer> <l5:integer> <l6:integer> <l7:integer> <facing:word>",
            2,
        ));
        // Slice 17: the inventory checker's GUI-equivalent controls — a readout of the neighbour
        // slot and the count/threshold check, and a way to write the four `IncCheckerData` fields,
        // the ghost matcher and the input side that `GuiInvChecker` would set.
        event.commands.push(Command::new(
            "rftoolsutility invchecker <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::op(
            "rftoolsutility invchecker-set <pos:block_pos> <amount:integer> <slot:integer> <damage:word> <matcher:word> <mdamage:integer> <tag:word> <facing:word>",
            2,
        ));
        // Slice 18: the pair's GUI-equivalent controls — the channel table's readout and the
        // channel/analog/input-side settings the two `GuiRedstone*` screens would write.
        event.commands.push(Command::new(
            "rftoolsutility redstone <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::op(
            "rftoolsutility redstone-set <pos:block_pos> <channel:integer> <analog:word> <facing:word>",
            2,
        ));
        // Slice 63: the channel family's item readout (the components the channel click writes;
        // upstream shows them in the item tooltip and the redstone information GUI).
        event
            .commands
            .push(Command::new("rftoolsutility channel-item [nonce:word]"));
        // Slice 19: the wire's GUI-equivalent controls — a readout of the strength it passes and
        // the neighbour it feeds, and a way to write the input side the jar's GUI set.
        event.commands.push(Command::new(
            "rftoolsutility wire <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::op(
            "rftoolsutility wire-set <pos:block_pos> <facing:word>",
            2,
        ));
        // Slice 20: the environmental controller's GUI-equivalent controls — the readout that
        // includes the player's own effect, and the area/mode/on-off fields the GUI wrote.
        event.commands.push(Command::new(
            "rftoolsutility environmental <pos:block_pos> [nonce:word]",
        ));
        event.commands.push(Command::op(
            "rftoolsutility environmental-set <pos:block_pos> <radius:integer> <miny:integer> <maxy:integer> <mode:word> <enabled:word> [players:text]",
            2,
        ));
        event
            .commands
            .push(Command::new("rftoolsutility recipes [nonce:word]"));
    }

    /// Run the `/rftoolsutility` commands a player types.
    /// A wheel notch in gameplay with the advanced porter in hand: send the cycle as
    /// the player's own chat (`porter-cycle next|prev` by direction), because only the
    /// server writes the stack's component — the buildinggadgets2 shape at this pin.
    /// The notch is taken, so the hotbar does not scroll away from the porter.
    fn mouse_scrolling(&self, host: &mut dyn ClientHost, event: &mut MouseScrollingEvent) -> Flow {
        let steps = event.accumulated[1];
        if steps == 0 {
            return Flow::Continue;
        }
        let Some(player) = host.local_player() else {
            return Flow::Continue;
        };
        let Some(slot) = player
            .selected_slot(host)
            .and_then(|slot| u32::try_from(slot).ok())
        else {
            return Flow::Continue;
        };
        let Some(stack) = player
            .inventory_slots(host)
            .and_then(|slots| slots.into_iter().find(|(at, _)| *at == slot))
            .map(|(_, stack)| stack)
        else {
            return Flow::Continue;
        };
        if stack.item().id(host) != ADVANCED_PORTER {
            return Flow::Continue;
        }
        let dir = if steps > 0 { "next" } else { "prev" };
        let _ = host.send_chat(&format!("/rftoolsutility porter-cycle {dir}"));
        Flow::Cancel
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let invocation = event.command;
        let literals: Vec<&str> = invocation.literals.iter().map(String::as_str).collect();
        let known = matches!(
            literals.as_slice(),
            [
                "rftoolsutility",
                "info"
                    | "tank"
                    | "crafter"
                    | "recipe"
                    | "buffer"
                    | "energy"
                    | "setting"
                    | "spawner"
                    | "mob"
                    | "matter"
                    | "beamer"
                    | "link"
                    | "dial"
                    | "destinations"
                    | "dialer"
                    | "dialer-dial"
                    | "dialer-check"
                    | "simpledialer"
                    | "simpledialer-set"
                    | "transmitter"
                    | "receiver"
                    | "porter"
                    | "porter-set"
                    | "porter-cycle"
                    | "syringe"
                    | "probe"
                    | "probe-teleport"
                    | "module-craft"
                    | "screen"
                    | "screen-set"
                    | "screen-redstone"
                    | "screen-redstone-monitor"
                    | "screen-counter"
                    | "screen-counterplus"
                    | "screen-energy"
                    | "screen-energyplus"
                    | "screen-fluid"
                    | "screen-fluidplus"
                    | "screen-inventory"
                    | "screen-inventoryplus"
                    | "screen-machineinfo"
                    | "screen-button"
                    | "screen-button-held"
                    | "screen-controller"
                    | "screen-link"
                    | "hitblock"
                    | "hitblock-link"
                    | "tablet"
                    | "tablet-link"
                    | "analyzer"
                    | "sensor"
                    | "sensor-set"
                    | "sequencer"
                    | "sequencer-set"
                    | "timer"
                    | "timer-set"
                    | "counter"
                    | "counter-set"
                    | "analog"
                    | "analog-set"
                    | "logic"
                    | "logic-set"
                    | "invchecker"
                    | "invchecker-set"
                    | "redstone"
                    | "redstone-set"
                    | "channel-item"
                    | "wire"
                    | "wire-set"
                    | "environmental"
                    | "environmental-set"
                    | "recipes"
            ]
        );
        if !known {
            return Flow::Continue;
        }
        // `recipes` names no machine: it counts the mob recipes the game loaded, so the
        // harness can prove the carried family is in force (upstream has no such command; its
        // GUI lists them).
        if literals.as_slice() == ["rftoolsutility", "recipes"] {
            let nonce = match invocation.argument("nonce") {
                Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                _ => None,
            };
            let recipes = spawner_recipes(&*host);
            let cost = |mob: &str| {
                recipe_for(&recipes, mob)
                    .map_or_else(|| "none".to_owned(), |recipe| recipe.power.to_string())
            };
            let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
            feedback(
                host,
                &format!(
                    "/rftoolsutility: {} spawner recipes, zombie={} blaze={}{suffix}",
                    recipes.len(),
                    cost("minecraft:zombie"),
                    cost("minecraft:blaze")
                ),
            );
            return Flow::Cancel;
        }
        // Slice 68: `destinations` names no machine either: it lists the save's receiver table
        // by id, the dialing device GUI's receiver list without the screen.
        if literals.as_slice() == ["rftoolsutility", "destinations"] {
            let nonce = match invocation.argument("nonce") {
                Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                _ => None,
            };
            let line = destinations_readout(&*host, nonce);
            feedback(host, &line);
            return Flow::Cancel;
        }
        // `probe` names the held item, like `syringe`: it answers before the `<pos>` gate
        // with the held probe's snapshot destination/readiness (slice 44).
        if literals.as_slice() == ["rftoolsutility", "probe"] {
            let nonce = match invocation.argument("nonce") {
                Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                _ => None,
            };
            let CommandSource::Player { player, .. } = event.source else {
                feedback(host, "No teleport probe in hand.");
                return Flow::Cancel;
            };
            let held = host
                .living(player.entity())
                .and_then(|living| living.hand_item(&*host, Hand::Main));
            match held {
                Some(held) if held.item().id(&*host) == PROBE => {
                    feedback(host, &probe_readout(probe_data_of(&held).as_ref(), nonce));
                }
                _ => feedback(host, "No teleport probe in hand."),
            }
            return Flow::Cancel;
        }
        // `channel-item` (slice 63): the held item's channel components, before the `<pos>`
        // gate like `probe` - the channel click writes the item, not a machine.
        if literals.as_slice() == ["rftoolsutility", "channel-item"] {
            let nonce = match invocation.argument("nonce") {
                Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                _ => None,
            };
            let CommandSource::Player { player, .. } = event.source else {
                feedback(host, "No item in hand.");
                return Flow::Cancel;
            };
            let held = host
                .living(player.entity())
                .and_then(|living| living.hand_item(&*host, Hand::Main));
            let Some(held) = held else {
                feedback(host, "No item in hand.");
                return Flow::Cancel;
            };
            let item = held.item().id(&*host);
            let information = information_of(&held);
            let listed: Vec<i32> = information.channels.iter().copied().collect();
            let channels = if listed.is_empty() {
                "-".to_owned()
            } else {
                format!("{listed:?}")
            };
            let channel = channel_data_of(&held);
            let channel = if channel == CHANNEL_UNSET {
                "-".to_owned()
            } else {
                channel.to_string()
            };
            // Slice 64: the button module's own component, the channel its press reads.
            let module = if item == BUTTON_MODULE {
                let module = button_module_of(&held);
                let channel = if module.channel == CHANNEL_UNSET {
                    "-".to_owned()
                } else {
                    module.channel.to_string()
                };
                format!(
                    " module={channel} toggle={} line=\"{}\"",
                    module.toggle, module.line
                )
            } else {
                String::new()
            };
            let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
            feedback(
                host,
                &format!(
                    "Channel item {item}: channels={channels} channel={channel}{module}{suffix}"
                ),
            );
            return Flow::Cancel;
        }
        // `probe-teleport` (slice 45): the GUI double-click's command
        // equivalent (`PorterTools.forceTeleport:43-59`). Upstream fires
        // only while a probe is in either hand; this port resolves the
        // held probe main hand first, then offhand, and applies the pure
        // `force_teleport` rule (an Ok snapshot only). A fired teleport
        // queues on the porter deferred queue and lands in `server_tick`.
        if literals.as_slice() == ["rftoolsutility", "probe-teleport"] {
            let nonce = match invocation.argument("nonce") {
                Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                _ => None,
            };
            let CommandSource::Player { player, .. } = event.source else {
                feedback(
                    host,
                    &probe_teleport_readout("inert reason=no-player", nonce),
                );
                return Flow::Cancel;
            };
            let held_data = [Hand::Main, Hand::Off].into_iter().find_map(|hand| {
                let held = host
                    .living(player.entity())
                    .and_then(|living| living.hand_item(&*host, hand))?;
                (held.item().id(&*host) == PROBE).then(|| probe_data_of(&held).unwrap_or_default())
            });
            let outcome = match held_data {
                None => "inert reason=no-probe".to_owned(),
                Some(data) => {
                    let current = player
                        .dimension(&*host)
                        .map_or_else(String::new, |dim| dim.to_string());
                    match force_teleport(&data, &current) {
                        Some((dim, target)) => {
                            PENDING_PORTER_TELEPORT
                                .lock()
                                .expect("the porter teleport queue is never poisoned")
                                .push((player.uuid(), dim.clone(), target));
                            format!("fired dim={dim} target={target:?}")
                        }
                        None => {
                            if data.destination.is_none() {
                                "inert reason=no-destination".to_owned()
                            } else {
                                "inert reason=not-ready".to_owned()
                            }
                        }
                    }
                }
            };
            feedback(host, &probe_teleport_readout(&outcome, nonce));
            return Flow::Cancel;
        }
        // `module-craft` (slice 46): one syringe module recipe through the
        // engine from the player's inventory (see `module_craft`).
        if literals.as_slice() == ["rftoolsutility", "module-craft"] {
            let nonce = match invocation.argument("nonce") {
                Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                _ => None,
            };
            let result_id = match invocation.argument("result") {
                Some(CommandArgumentValue::Id(id)) => id.to_string(),
                Some(CommandArgumentValue::String(word)) => word.clone(),
                _ => String::new(),
            };
            let CommandSource::Player { player, .. } = event.source else {
                feedback(host, &module_craft_readout("inert reason=no-player", nonce));
                return Flow::Cancel;
            };
            let outcome = module_craft(host, *player, &result_id);
            feedback(host, &module_craft_readout(&outcome, nonce));
            return Flow::Cancel;
        }
        // `tablet` (slice 50): the held tablet/link item's referenced screen
        // and its first text line (upstream's open-remote-GUI readout).
        if literals.as_slice() == ["rftoolsutility", "tablet"] {
            let nonce = match invocation.argument("nonce") {
                Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                _ => None,
            };
            let CommandSource::Player { player, .. } = event.source else {
                feedback(host, "No tablet in hand.");
                return Flow::Cancel;
            };
            match held_tablet(&*host, *player) {
                Some((_, held)) => {
                    let link = tablet_link_of(&held);
                    let line = link
                        .as_ref()
                        .and_then(|link| tablet_screen_line(&mut *host, link));
                    feedback(host, &tablet_readout(link.as_ref(), line.as_deref(), nonce));
                }
                None => feedback(host, "No tablet in hand."),
            }
            return Flow::Cancel;
        }
        // `tablet-link` (slice 50): write the held tablet/link item's
        // reference (the link item's click route is its ItemPart).
        if literals.as_slice() == ["rftoolsutility", "tablet-link"] {
            let nonce = match invocation.argument("nonce") {
                Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                _ => None,
            };
            let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
            let dest = match invocation.argument("screen") {
                Some(CommandArgumentValue::BlockPos(dest)) => *dest,
                _ => {
                    feedback(
                        host,
                        &format!("/rftoolsutility: tablet-link inert reason=bad-screen{suffix}"),
                    );
                    return Flow::Cancel;
                }
            };
            let CommandSource::Player { player, .. } = event.source else {
                feedback(
                    host,
                    &format!("/rftoolsutility: tablet-link inert reason=no-player{suffix}"),
                );
                return Flow::Cancel;
            };
            let Some(level) = player.level(&*host) else {
                feedback(
                    host,
                    &format!("/rftoolsutility: tablet-link inert reason=no-level{suffix}"),
                );
                return Flow::Cancel;
            };
            let Some((hand, held)) = held_tablet(&*host, *player) else {
                feedback(
                    host,
                    &format!("/rftoolsutility: tablet-link inert reason=no-tablet{suffix}"),
                );
                return Flow::Cancel;
            };
            if machine_at(&*host, level, dest, SCREEN).is_none() {
                feedback(
                    host,
                    &format!(
                        "/rftoolsutility: tablet-link inert reason=not-a-screen pos={dest:?}{suffix}"
                    ),
                );
                return Flow::Cancel;
            }
            let dimension = level.dimension().id(&*host).unwrap_or_default();
            let link = TabletLink {
                dimension,
                pos: dest,
            };
            let mut next = held.clone();
            write_tablet_link(&mut next, Some(&link));
            let slot = match hand {
                Hand::Main => player
                    .selected_slot(&*host)
                    .and_then(|slot| u32::try_from(slot).ok()),
                Hand::Off => Some(40),
            };
            match slot {
                Some(slot) => {
                    let _ = player.set_inventory_slot(host, slot, Some(next));
                }
                None => {
                    feedback(
                        host,
                        &format!("/rftoolsutility: tablet-link inert reason=no-slot{suffix}"),
                    );
                    return Flow::Cancel;
                }
            }
            let line = tablet_screen_line(&mut *host, &link);
            feedback(host, &tablet_readout(Some(&link), line.as_deref(), nonce));
            return Flow::Cancel;
        }
        // `syringe` names the held item, like `porter`: it answers before the `<pos>` gate
        // with the held syringe's stored mob/level/percent (slice 43).
        if literals.as_slice() == ["rftoolsutility", "syringe"] {
            let nonce = match invocation.argument("nonce") {
                Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                _ => None,
            };
            let CommandSource::Player { player, .. } = event.source else {
                feedback(host, "No syringe in hand.");
                return Flow::Cancel;
            };
            let held = host
                .living(player.entity())
                .and_then(|living| living.hand_item(&*host, Hand::Main));
            match held {
                Some(held) if held.item().id(&*host) == SYRINGE => {
                    feedback(
                        host,
                        &syringe_readout(syringe_data_of(&held).as_ref(), nonce),
                    );
                }
                _ => feedback(host, "No syringe in hand."),
            }
            return Flow::Cancel;
        }
        // `porter`/`porter-set` name the held item, not a block: like `recipes` they answer
        // before the `<pos>` gate (slice 41; upstream's controls are the sneak-click and a
        // charger, neither of which a headless leg can drive to a parsed readout).
        if matches!(
            literals.as_slice(),
            ["rftoolsutility", "porter"]
                | ["rftoolsutility", "porter-set"]
                | ["rftoolsutility", "porter-cycle"]
        ) {
            let CommandSource::Player { player, .. } = event.source else {
                feedback(host, "No charged porter in hand.");
                return Flow::Cancel;
            };
            let player = *player;
            let Some(held) = host
                .living(player.entity())
                .and_then(|living| living.hand_item(&*host, Hand::Main))
            else {
                feedback(host, "No charged porter in hand.");
                return Flow::Cancel;
            };
            let held_id = held.item().id(&*host);
            if held_id != PORTER && held_id != ADVANCED_PORTER {
                feedback(host, "No charged porter in hand.");
                return Flow::Cancel;
            }
            let capacity = if held_id == ADVANCED_PORTER {
                ADVANCED_PORTER_CAPACITY
            } else {
                PORTER_CAPACITY
            };
            if literals.as_slice() == ["rftoolsutility", "porter"] {
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                feedback(
                    host,
                    &porter_readout(&porter_data_of(&held, capacity), capacity, nonce),
                );
                return Flow::Cancel;
            }
            if literals.as_slice() == ["rftoolsutility", "porter-cycle"] {
                // The cycle is the advanced porter's alone (upstream's
                // `instanceof AdvancedChargedPorterItem` gate in PorterTools).
                if held_id != ADVANCED_PORTER {
                    feedback(host, "porter-cycle is for the advanced charged porter.");
                    return Flow::Cancel;
                }
                let next = match invocation.argument("dir") {
                    Some(CommandArgumentValue::String(word)) if word == "next" => true,
                    Some(CommandArgumentValue::String(word)) if word == "prev" => false,
                    _ => {
                        feedback(host, "Usage: /rftoolsutility porter-cycle <next|prev>");
                        return Flow::Cancel;
                    }
                };
                let mut data = porter_data_of(&held, capacity);
                let resolvable: Vec<bool> = data
                    .targets
                    .iter()
                    .map(|slot| {
                        slot.as_ref()
                            .is_some_and(|target| porter_target_resolves(host, target))
                    })
                    .collect();
                let _ = porter_cycle(&mut data, next, &resolvable);
                let mut rewritten = held.clone();
                write_porter(&mut rewritten, &data, capacity);
                let slot = player
                    .selected_slot(&*host)
                    .and_then(|slot| u32::try_from(slot).ok());
                match slot {
                    Some(slot) => {
                        let _ = player.set_inventory_slot(host, slot, Some(rewritten));
                    }
                    None => {
                        feedback(host, "No charged porter in hand.");
                        return Flow::Cancel;
                    }
                }
                feedback(host, &porter_readout(&data, capacity, None));
                return Flow::Cancel;
            }
            let dim = match invocation.argument("dim") {
                Some(CommandArgumentValue::String(dim)) => dim.clone(),
                Some(CommandArgumentValue::Id(dim)) => dim.to_string(),
                _ => {
                    feedback(
                        host,
                        "Usage: /rftoolsutility porter-set <dim> <x> <y> <z> <energy>",
                    );
                    return Flow::Cancel;
                }
            };
            let parsed = (
                invocation.argument("x"),
                invocation.argument("y"),
                invocation.argument("z"),
                invocation.argument("energy"),
            );
            let (
                Some(CommandArgumentValue::Integer(x)),
                Some(CommandArgumentValue::Integer(y)),
                Some(CommandArgumentValue::Integer(z)),
                Some(CommandArgumentValue::Integer(energy)),
            ) = parsed
            else {
                feedback(
                    host,
                    "Usage: /rftoolsutility porter-set <dim> <x> <y> <z> <energy>",
                );
                return Flow::Cancel;
            };
            let mut data = porter_data_of(&held, capacity);
            // `<dim:id>` delivers a bare `none` as the id `minecraft:none` (measured in game:
            // the reply named that dimension), so both spellings clear the dial.
            if dim == "none" || dim == "minecraft:none" {
                data.target = None;
            } else if level_of(&*host, &dim).is_none() {
                feedback(host, &format!("unknown destination dimension {dim}."));
                return Flow::Cancel;
            } else {
                let destination = Destination {
                    dimension: dim,
                    pos: [*x, *y, *z],
                };
                data.target = Some(destination.clone());
                // The dressed dial also joins the stored list (the advanced porter's
                // sneak-click store, staged headlessly); the basic porter ignores it.
                let _ = porter_add_target(&mut data, &destination);
                data.target = Some(destination);
            }
            data.energy = (*energy).clamp(0, capacity);
            data.timer = -1;
            let mut next = held.clone();
            write_porter(&mut next, &data, capacity);
            let slot = player
                .selected_slot(&*host)
                .and_then(|slot| u32::try_from(slot).ok());
            match slot {
                Some(slot) => {
                    let _ = player.set_inventory_slot(host, slot, Some(next));
                }
                None => {
                    feedback(host, "No charged porter in hand.");
                    return Flow::Cancel;
                }
            }
            feedback(host, &porter_readout(&data, capacity, None));
            return Flow::Cancel;
        }
        let Some(CommandArgumentValue::BlockPos(pos)) = invocation.argument("pos") else {
            feedback(
                host,
                "Usage: /rftoolsutility info|tank|crafter|recipe|buffer|energy|setting|spawner|mob|matter <pos> …",
            );
            return Flow::Cancel;
        };
        let pos = *pos;
        let Some(level) = host
            .levels()
            .list_levels()
            .into_iter()
            .find(|level| level.dimension() == invocation.dimension)
        else {
            feedback(host, "No machine there.");
            return Flow::Cancel;
        };
        match literals.as_slice() {
            ["rftoolsutility", "info"] => {
                let Some(tank) = tank_at(host, level, pos) else {
                    feedback(host, "No tank there.");
                    return Flow::Cancel;
                };
                // The harness passes a nonce so it can tell its own reply from an older one
                // still in the client's chat.
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let held = held_of(host, event.source);
                let time = level.game_time(&*host).unwrap_or(0);
                feedback(host, &readout(pos, &tank, held, time, nonce));
            }
            ["rftoolsutility", "tank"] => {
                // `<fluid:id>` is a free identifier, which the engine delivers as a `String`
                // (`resource:<registry>` would deliver an `Id`); accept either so the usage and
                // the dispatcher cannot disagree.
                let fluid = match invocation.argument("fluid") {
                    Some(CommandArgumentValue::String(fluid)) => fluid.clone(),
                    Some(CommandArgumentValue::Id(fluid)) => fluid.to_string(),
                    _ => {
                        feedback(host, "Usage: /rftoolsutility tank <pos> <fluid> <mb>");
                        return Flow::Cancel;
                    }
                };
                let Some(CommandArgumentValue::Integer(mb)) = invocation.argument("mb") else {
                    feedback(host, "Usage: /rftoolsutility tank <pos> <fluid> <mb>");
                    return Flow::Cancel;
                };
                let Some(entity) = tank_entity(host, level, pos) else {
                    feedback(host, "No tank there.");
                    return Flow::Cancel;
                };
                let Some(mut data) = entity.data(&*host) else {
                    feedback(host, "No tank there.");
                    return Flow::Cancel;
                };
                // A harness control, not a player action: it replaces the contents, clamped to
                // the capacity, instead of merging with what the tank holds.
                let tank = command_tank(&fluid, *mb);
                write_tank(&mut data, &tank);
                if entity.replace_data(host, data).is_err() {
                    feedback(host, "No tank there.");
                    return Flow::Cancel;
                }
                mirror_level(host, pos, &tank);
                feedback(
                    host,
                    &format!(
                        "Tank at {pos:?}: {} {}/{CAPACITY} mB.",
                        tank.fluid.as_deref().unwrap_or("empty"),
                        tank.amount
                    ),
                );
            }
            ["rftoolsutility", "crafter"] => {
                let Some((entity, _tier)) = crafter_at(host, level, pos) else {
                    feedback(host, "No crafter there.");
                    return Flow::Cancel;
                };
                let Some(data) = entity.data(&*host) else {
                    feedback(host, "No crafter there.");
                    return Flow::Cancel;
                };
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let items = crafter_slots(host, entity);
                let line = crafter_readout(&*host, pos, &items, &data, nonce);
                feedback(host, &line);
            }
            ["rftoolsutility", "recipe"] => {
                let Some(CommandArgumentValue::Integer(index)) = invocation.argument("index")
                else {
                    feedback(host, "Usage: /rftoolsutility recipe <pos> <index> <recipe>");
                    return Flow::Cancel;
                };
                let id = match invocation.argument("recipe") {
                    Some(CommandArgumentValue::String(id)) => id.clone(),
                    Some(CommandArgumentValue::Id(id)) => id.to_string(),
                    _ => {
                        feedback(host, "Usage: /rftoolsutility recipe <pos> <index> <recipe>");
                        return Flow::Cancel;
                    }
                };
                let line = teach(host, level, pos, *index, &id);
                feedback(host, &line);
            }
            ["rftoolsutility", "buffer"] => {
                let (
                    Some(CommandArgumentValue::Integer(slot)),
                    Some(CommandArgumentValue::Integer(count)),
                ) = (invocation.argument("slot"), invocation.argument("count"))
                else {
                    feedback(
                        host,
                        "Usage: /rftoolsutility buffer <pos> <slot> <item> <count>",
                    );
                    return Flow::Cancel;
                };
                let item = match invocation.argument("item") {
                    Some(CommandArgumentValue::String(item)) => item.clone(),
                    Some(CommandArgumentValue::Id(item)) => item.to_string(),
                    _ => {
                        feedback(
                            host,
                            "Usage: /rftoolsutility buffer <pos> <slot> <item> <count>",
                        );
                        return Flow::Cancel;
                    }
                };
                let line = set_slot(host, level, pos, *slot, &item, *count);
                feedback(host, &line);
            }
            ["rftoolsutility", "energy"] => {
                let Some(CommandArgumentValue::Integer(amount)) = invocation.argument("amount")
                else {
                    feedback(host, "Usage: /rftoolsutility energy <pos> <amount>");
                    return Flow::Cancel;
                };
                let line = set_energy(host, level, pos, *amount);
                feedback(host, &line);
            }
            ["rftoolsutility", "setting"] => {
                let (
                    Some(CommandArgumentValue::String(key)),
                    Some(CommandArgumentValue::String(value)),
                ) = (invocation.argument("key"), invocation.argument("value"))
                else {
                    feedback(
                        host,
                        "Usage: /rftoolsutility setting <pos> speed|mode|keep <value>",
                    );
                    return Flow::Cancel;
                };
                let line = set_setting(host, level, pos, key, value);
                feedback(host, &line);
            }
            ["rftoolsutility", "spawner"] => {
                let Some(entity) = machine_at(&*host, level, pos, SPAWNER) else {
                    feedback(host, "No spawner there.");
                    return Flow::Cancel;
                };
                let Some(data) = entity.data(&*host) else {
                    feedback(host, "No spawner there.");
                    return Flow::Cancel;
                };
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let line = spawner_readout(pos, &data, nonce);
                feedback(host, &line);
            }
            ["rftoolsutility", "mob"] => {
                // `<mob:id>` is a free identifier, which the engine delivers as a `String`
                // (the same finding the tank command recorded); accept either form.
                let mob = match invocation.argument("mob") {
                    Some(CommandArgumentValue::String(mob)) => mob.clone(),
                    Some(CommandArgumentValue::Id(mob)) => mob.to_string(),
                    _ => {
                        feedback(host, "Usage: /rftoolsutility mob <pos> <mob>");
                        return Flow::Cancel;
                    }
                };
                let line = set_mob(host, level, pos, &mob);
                feedback(host, &line);
            }
            ["rftoolsutility", "matter"] => {
                // `<m0:number>` arrives as a double (the SDK's `Number`); the machine keeps
                // floats, the same width the recipe's own amounts use.
                let (
                    Some(CommandArgumentValue::Number(m0)),
                    Some(CommandArgumentValue::Number(m1)),
                    Some(CommandArgumentValue::Number(m2)),
                ) = (
                    invocation.argument("m0"),
                    invocation.argument("m1"),
                    invocation.argument("m2"),
                )
                else {
                    feedback(host, "Usage: /rftoolsutility matter <pos> <m0> <m1> <m2>");
                    return Flow::Cancel;
                };
                let line = feed_matter(host, level, pos, [*m0 as f32, *m1 as f32, *m2 as f32]);
                feedback(host, &line);
            }
            ["rftoolsutility", "beamer"] => {
                let Some(entity) = machine_at(&*host, level, pos, BEAMER) else {
                    feedback(host, "No matter beamer there.");
                    return Flow::Cancel;
                };
                let Some(data) = entity.data(&*host) else {
                    feedback(host, "No matter beamer there.");
                    return Flow::Cancel;
                };
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let slot = entity
                    .item_slot(&*host, BEAMER_SLOT as u32)
                    .ok()
                    .flatten()
                    .map(|stack| (stack.item().id(&*host), stack.count() as i32));
                let line = beamer_readout(
                    pos,
                    &data,
                    slot.as_ref().map(|(item, count)| (item.as_str(), *count)),
                    lit_of(&*host, level, pos),
                    nonce,
                );
                feedback(host, &line);
            }
            ["rftoolsutility", "link"] => {
                let Some(CommandArgumentValue::BlockPos(dest)) = invocation.argument("dest") else {
                    feedback(host, "Usage: /rftoolsutility link <pos> <dest>");
                    return Flow::Cancel;
                };
                let line = link_beamer(host, level, pos, *dest);
                feedback(host, &line);
            }
            ["rftoolsutility", "dial"] => {
                let dim = match invocation.argument("dim") {
                    Some(CommandArgumentValue::String(dim)) => dim.clone(),
                    Some(CommandArgumentValue::Id(dim)) => dim.to_string(),
                    _ => {
                        feedback(host, "Usage: /rftoolsutility dial <pos> <dim> <x> <y> <z>");
                        return Flow::Cancel;
                    }
                };
                let (
                    Some(CommandArgumentValue::Integer(x)),
                    Some(CommandArgumentValue::Integer(y)),
                    Some(CommandArgumentValue::Integer(z)),
                ) = (
                    invocation.argument("x"),
                    invocation.argument("y"),
                    invocation.argument("z"),
                )
                else {
                    feedback(host, "Usage: /rftoolsutility dial <pos> <dim> <x> <y> <z>");
                    return Flow::Cancel;
                };
                let line = dial_transmitter(host, level, pos, &dim, [*x, *y, *z]);
                feedback(host, &line);
            }
            ["rftoolsutility", "dialer"] => {
                let Some(entity) = machine_at(&*host, level, pos, DIALER) else {
                    feedback(host, "No dialing device there.");
                    return Flow::Cancel;
                };
                let Some(data) = entity.data(&*host) else {
                    feedback(host, "No dialing device there.");
                    return Flow::Cancel;
                };
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let line = dialer_readout(&*host, level, pos, &data, nonce);
                feedback(host, &line);
            }
            ["rftoolsutility", "dialer-dial"] => {
                let Some(CommandArgumentValue::Integer(receiver)) = invocation.argument("receiver")
                else {
                    feedback(
                        host,
                        "Usage: /rftoolsutility dialer-dial <pos> <receiver> [once]",
                    );
                    return Flow::Cancel;
                };
                let once = matches!(
                    invocation.argument("once"),
                    Some(CommandArgumentValue::String(word)) if word == "true"
                );
                let line = dialer_dial(host, level, pos, *receiver, once);
                feedback(host, &line);
            }
            ["rftoolsutility", "dialer-check"] => {
                let Some(CommandArgumentValue::Integer(receiver)) = invocation.argument("receiver")
                else {
                    feedback(host, "Usage: /rftoolsutility dialer-check <pos> <receiver>");
                    return Flow::Cancel;
                };
                let line = dialer_check(host, level, pos, *receiver);
                feedback(host, &line);
            }
            ["rftoolsutility", "simpledialer"] => {
                let Some(entity) = machine_at(&*host, level, pos, SIMPLE_DIALER) else {
                    feedback(host, "No simple dialer there.");
                    return Flow::Cancel;
                };
                let Some(data) = entity.data(&*host) else {
                    feedback(host, "No simple dialer there.");
                    return Flow::Cancel;
                };
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let line = simple_dialer_readout(&*host, pos, &data, nonce);
                feedback(host, &line);
            }
            ["rftoolsutility", "simpledialer-set"] => {
                let (
                    Some(CommandArgumentValue::BlockPos(transmitter)),
                    Some(CommandArgumentValue::Integer(receiver)),
                    Some(CommandArgumentValue::String(once)),
                    Some(CommandArgumentValue::String(side)),
                ) = (
                    invocation.argument("transmitter"),
                    invocation.argument("receiver"),
                    invocation.argument("once"),
                    invocation.argument("side"),
                )
                else {
                    feedback(
                        host,
                        "Usage: /rftoolsutility simpledialer-set <pos> <transmitter> <receiver> <once> <side>",
                    );
                    return Flow::Cancel;
                };
                let Some(entity) = machine_at(&*host, level, pos, SIMPLE_DIALER) else {
                    feedback(host, "No simple dialer there.");
                    return Flow::Cancel;
                };
                let Some(dimension) = level.dimension().id(&*host) else {
                    feedback(host, "No simple dialer there.");
                    return Flow::Cancel;
                };
                let mut data = entity.data(&*host).unwrap_or_default();
                write_text(&mut data, KEY_SD_TX_DIM, &dimension);
                write_pos(&mut data, KEY_SD_TX_POS, *transmitter);
                write_int(&mut data, KEY_SD_RECEIVER, *receiver);
                write_int(&mut data, KEY_SD_ONCE, i32::from(once == "true"));
                write_text(&mut data, KEY_SD_FACING, side);
                let _ = entity.replace_data(host, data);
                feedback(
                    host,
                    &format!(
                        "/rftoolsutility: the simple dialer at {pos:?} holds transmitter {transmitter:?} receiver {receiver} once={once} side={side}."
                    ),
                );
            }
            ["rftoolsutility", "transmitter"] => {
                let Some(entity) = transmitter_at(&*host, level, pos) else {
                    feedback(host, "No matter transmitter there.");
                    return Flow::Cancel;
                };
                let Some(data) = entity.data(&*host) else {
                    feedback(host, "No matter transmitter there.");
                    return Flow::Cancel;
                };
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                feedback(host, &transmitter_readout(pos, &data, nonce));
            }
            ["rftoolsutility", "receiver"] => {
                let Some(entity) = machine_at(&*host, level, pos, RECEIVER) else {
                    feedback(host, "No matter receiver there.");
                    return Flow::Cancel;
                };
                let Some(data) = entity.data(&*host) else {
                    feedback(host, "No matter receiver there.");
                    return Flow::Cancel;
                };
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let ready = receiver_status(&*host, level, pos);
                feedback(host, &receiver_readout(pos, &data, ready, nonce));
            }
            ["rftoolsutility", "analyzer"] => {
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let line = analyzer_readout(&*host, level, pos, nonce);
                feedback(host, &line);
            }
            ["rftoolsutility", "screen"] => {
                let Some(entity) = machine_at(&*host, level, pos, SCREEN) else {
                    feedback(host, "No screen there.");
                    return Flow::Cancel;
                };
                let Some(data) = entity.data(&*host) else {
                    feedback(host, "No screen there.");
                    return Flow::Cancel;
                };
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let modules = screen_modules_of(&data);
                let channels = load_channels(&*host);
                let day_time = level.day_time(&*host);
                let resolved = resolved_modules(host, level, pos, &modules);
                let inventories = resolved_inventories(host, level, pos, &modules);
                let line = screen_readout(
                    pos,
                    &modules,
                    &channels,
                    day_time,
                    |target| counter_at(&*host, level, target),
                    &resolved,
                    &inventories,
                    read_flag(&data, KEY_SCREEN_POWERED),
                    screen_lasthit_of(&data).as_ref(),
                    nonce,
                );
                feedback(host, &line);
            }
            ["rftoolsutility", "screen-set"] => {
                let Some(entity) = machine_at(&*host, level, pos, SCREEN) else {
                    feedback(host, "No screen there.");
                    return Flow::Cancel;
                };
                let Some(mut data) = entity.data(&*host) else {
                    feedback(host, "No screen there.");
                    return Flow::Cancel;
                };
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let slot = match invocation.argument("slot") {
                    Some(CommandArgumentValue::Integer(value)) => value,
                    _ => {
                        feedback(
                            host,
                            "Usage: /rftoolsutility screen-set <pos> <slot> <kind> <text>",
                        );
                        return Flow::Cancel;
                    }
                };
                let kind = match invocation.argument("kind") {
                    Some(CommandArgumentValue::String(word)) => word.clone(),
                    _ => String::new(),
                };
                let text = match invocation.argument("text") {
                    Some(CommandArgumentValue::String(word)) => word.clone(),
                    _ => String::new(),
                };
                let mut modules = screen_modules_of(&data);
                let slot_usize = usize::try_from(*slot).unwrap_or(usize::MAX);
                match screen_set_module(&mut modules, slot_usize, &kind, &text) {
                    Ok(()) => {
                        let powered = read_flag(&data, KEY_SCREEN_POWERED);
                        let lasthit = screen_lasthit_of(&data);
                        let channels = load_channels(&*host);
                        let day_time = level.day_time(&*host);
                        write_screen_modules(&mut data, &modules);
                        let _ = entity.replace_data(host, data);
                        let resolved = resolved_modules(host, level, pos, &modules);
                        let inventories = resolved_inventories(host, level, pos, &modules);
                        let line = screen_readout(
                            pos,
                            &modules,
                            &channels,
                            day_time,
                            |target| counter_at(&*host, level, target),
                            &resolved,
                            &inventories,
                            powered,
                            lasthit.as_ref(),
                            nonce,
                        );
                        feedback(host, &line);
                    }
                    Err(error) => {
                        let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
                        feedback(
                            host,
                            &format!("/rftoolsutility: screen-set refused: {error}{suffix}"),
                        );
                    }
                }
            }
            ["rftoolsutility", "screen-redstone"] => {
                let Some(entity) = machine_at(&*host, level, pos, SCREEN) else {
                    feedback(host, "No screen there.");
                    return Flow::Cancel;
                };
                let Some(mut data) = entity.data(&*host) else {
                    feedback(host, "No screen there.");
                    return Flow::Cancel;
                };
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let (
                    Some(CommandArgumentValue::Integer(slot)),
                    Some(CommandArgumentValue::Integer(channel)),
                    Some(CommandArgumentValue::String(analog)),
                ) = (
                    invocation.argument("slot"),
                    invocation.argument("channel"),
                    invocation.argument("analog"),
                )
                else {
                    feedback(
                        host,
                        "Usage: /rftoolsutility screen-redstone <pos> <slot> <channel> <analog>",
                    );
                    return Flow::Cancel;
                };
                if !matches!(analog.as_str(), "true" | "false") {
                    feedback(host, "unknown analog mode (true|false).");
                    return Flow::Cancel;
                }
                let mut modules = screen_modules_of(&data);
                let slot_usize = usize::try_from(*slot).unwrap_or(usize::MAX);
                match screen_set_redstone(&mut modules, slot_usize, *channel, analog == "true") {
                    Ok(()) => {
                        let powered = read_flag(&data, KEY_SCREEN_POWERED);
                        let lasthit = screen_lasthit_of(&data);
                        let channels = load_channels(&*host);
                        let day_time = level.day_time(&*host);
                        write_screen_modules(&mut data, &modules);
                        let _ = entity.replace_data(host, data);
                        let resolved = resolved_modules(host, level, pos, &modules);
                        let inventories = resolved_inventories(host, level, pos, &modules);
                        let line = screen_readout(
                            pos,
                            &modules,
                            &channels,
                            day_time,
                            |target| counter_at(&*host, level, target),
                            &resolved,
                            &inventories,
                            powered,
                            lasthit.as_ref(),
                            nonce,
                        );
                        feedback(host, &line);
                    }
                    Err(error) => {
                        let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
                        feedback(
                            host,
                            &format!("/rftoolsutility: screen-redstone refused: {error}{suffix}"),
                        );
                    }
                }
            }
            ["rftoolsutility", "screen-redstone-monitor"] => {
                return run_screen_redstone_monitor_command(host, level, pos, event);
            }
            ["rftoolsutility", "screen-counter"] => {
                return run_screen_counter_command(host, level, pos, event, false);
            }
            ["rftoolsutility", "screen-counterplus"] => {
                return run_screen_counter_command(host, level, pos, event, true);
            }
            ["rftoolsutility", "screen-energy"] => {
                return run_screen_energy_command(host, level, pos, event, false);
            }
            ["rftoolsutility", "screen-energyplus"] => {
                return run_screen_energy_command(host, level, pos, event, true);
            }
            ["rftoolsutility", "screen-fluid"] => {
                return run_screen_fluid_command(host, level, pos, event, false);
            }
            ["rftoolsutility", "screen-fluidplus"] => {
                return run_screen_fluid_command(host, level, pos, event, true);
            }
            ["rftoolsutility", "screen-inventory"] => {
                return run_screen_inventory_command(host, level, pos, event, false);
            }
            ["rftoolsutility", "screen-inventoryplus"] => {
                return run_screen_inventory_command(host, level, pos, event, true);
            }
            ["rftoolsutility", "screen-machineinfo"] => {
                let Some(entity) = machine_at(&*host, level, pos, SCREEN) else {
                    feedback(host, "No screen there.");
                    return Flow::Cancel;
                };
                let Some(mut data) = entity.data(&*host) else {
                    feedback(host, "No screen there.");
                    return Flow::Cancel;
                };
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let (
                    Some(CommandArgumentValue::Integer(slot)),
                    Some(CommandArgumentValue::BlockPos(target)),
                    Some(CommandArgumentValue::String(line)),
                    Some(CommandArgumentValue::Integer(tag)),
                ) = (
                    invocation.argument("slot"),
                    invocation.argument("target"),
                    invocation.argument("line"),
                    invocation.argument("tag"),
                )
                else {
                    feedback(
                        host,
                        "Usage: /rftoolsutility screen-machineinfo <pos> <slot> <target> <line> <tag>",
                    );
                    return Flow::Cancel;
                };
                let mut modules = screen_modules_of(&data);
                let slot_usize = usize::try_from(*slot).unwrap_or(usize::MAX);
                match screen_set_machineinfo(&mut modules, slot_usize, *target, line, *tag) {
                    Ok(()) => {
                        let powered = read_flag(&data, KEY_SCREEN_POWERED);
                        let lasthit = screen_lasthit_of(&data);
                        let channels = load_channels(&*host);
                        let day_time = level.day_time(&*host);
                        write_screen_modules(&mut data, &modules);
                        let _ = entity.replace_data(host, data);
                        let resolved = resolved_modules(host, level, pos, &modules);
                        let inventories = resolved_inventories(host, level, pos, &modules);
                        let line = screen_readout(
                            pos,
                            &modules,
                            &channels,
                            day_time,
                            |target| counter_at(&*host, level, target),
                            &resolved,
                            &inventories,
                            powered,
                            lasthit.as_ref(),
                            nonce,
                        );
                        feedback(host, &line);
                    }
                    Err(error) => {
                        let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
                        feedback(
                            host,
                            &format!(
                                "/rftoolsutility: screen-machineinfo refused: {error}{suffix}"
                            ),
                        );
                    }
                }
            }
            ["rftoolsutility", "screen-button"] => {
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let (
                    Some(CommandArgumentValue::Integer(slot)),
                    Some(CommandArgumentValue::Integer(channel)),
                    Some(CommandArgumentValue::String(toggle)),
                    Some(CommandArgumentValue::String(line)),
                ) = (
                    invocation.argument("slot"),
                    invocation.argument("channel"),
                    invocation.argument("toggle"),
                    invocation.argument("line"),
                )
                else {
                    feedback(
                        host,
                        "Usage: /rftoolsutility screen-button <pos> <slot> <channel> <toggle> <line>",
                    );
                    return Flow::Cancel;
                };
                if !matches!(toggle.as_str(), "true" | "false") {
                    feedback(host, "unknown toggle mode (true|false).");
                    return Flow::Cancel;
                }
                return press_screen_button(
                    host,
                    level,
                    pos,
                    *slot,
                    *channel,
                    toggle == "true",
                    line,
                    nonce,
                    "screen-button",
                );
            }
            // Slice 64: the GUI's "insert the held module into the screen and press it" - the
            // channel, toggle and label come from the held button module's own component, so
            // the press proves what the channel click wrote onto the item.
            ["rftoolsutility", "screen-button-held"] => {
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let Some(CommandArgumentValue::Integer(slot)) = invocation.argument("slot") else {
                    feedback(
                        host,
                        "Usage: /rftoolsutility screen-button-held <pos> <slot> [nonce]",
                    );
                    return Flow::Cancel;
                };
                let CommandSource::Player { player, .. } = event.source else {
                    feedback(host, "No button module in hand.");
                    return Flow::Cancel;
                };
                let held = host
                    .living(player.entity())
                    .and_then(|living| living.hand_item(&*host, Hand::Main));
                let Some(held) = held.filter(|held| held.item().id(&*host) == BUTTON_MODULE) else {
                    feedback(host, "No button module in hand.");
                    return Flow::Cancel;
                };
                let module = button_module_of(&held);
                return press_screen_button(
                    host,
                    level,
                    pos,
                    *slot,
                    module.channel,
                    module.toggle,
                    &module.line,
                    nonce,
                    "screen-button-held",
                );
            }
            ["rftoolsutility", "screen-controller"] => {
                let Some(entity) = machine_at(&*host, level, pos, SCREEN_CONTROLLER) else {
                    feedback(host, "No screen controller there.");
                    return Flow::Cancel;
                };
                let Some(data) = entity.data(&*host) else {
                    feedback(host, "No screen controller there.");
                    return Flow::Cancel;
                };
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let energy = read_int_or(&data, KEY_ENERGY, 0).clamp(0, CONTROLLER_CAPACITY);
                let screens = controller_screens_of(&data);
                feedback(
                    host,
                    &screen_controller_readout(pos, energy, &screens, nonce),
                );
            }
            ["rftoolsutility", "screen-link"] => {
                let Some(entity) = machine_at(&*host, level, pos, SCREEN_CONTROLLER) else {
                    feedback(host, "No screen controller there.");
                    return Flow::Cancel;
                };
                let Some(mut data) = entity.data(&*host) else {
                    feedback(host, "No screen controller there.");
                    return Flow::Cancel;
                };
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let dest = match invocation.argument("screen") {
                    Some(CommandArgumentValue::BlockPos(dest)) => *dest,
                    _ => {
                        feedback(
                            host,
                            "Usage: /rftoolsutility screen-link <pos> <screen> [nonce]",
                        );
                        return Flow::Cancel;
                    }
                };
                let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
                if dest == pos {
                    // Detach (upstream `detach()`): every linked screen loses power.
                    for screen_pos in controller_screens_of(&data) {
                        if let Some(se) = machine_at(&*host, level, screen_pos, SCREEN)
                            && let Some(mut sdata) = se.data(&*host)
                        {
                            write_flag(&mut sdata, KEY_SCREEN_POWERED, false);
                            let _ = se.replace_data(host, sdata);
                        }
                    }
                    write_controller_screens(&mut data, &[]);
                    let _ = entity.replace_data(host, data);
                    feedback(
                        host,
                        &format!("/rftoolsutility: screen-link detached all screens{suffix}"),
                    );
                    return Flow::Cancel;
                }
                if !controller_reach(pos, dest) {
                    feedback(
                        host,
                        &format!(
                            "/rftoolsutility: screen-link refused: {dest:?} is outside the controller's 32-block scan cube{suffix}"
                        ),
                    );
                    return Flow::Cancel;
                }
                if machine_at(&*host, level, dest, SCREEN).is_none() {
                    feedback(
                        host,
                        &format!(
                            "/rftoolsutility: screen-link refused: {dest:?} is not a screen{suffix}"
                        ),
                    );
                    return Flow::Cancel;
                }
                let mut screens = controller_screens_of(&data);
                if !screens.contains(&dest) {
                    screens.push(dest);
                }
                write_controller_screens(&mut data, &screens);
                let _ = entity.replace_data(host, data);
                feedback(
                    host,
                    &format!(
                        "/rftoolsutility: screen-link linked {dest:?} screens={}{suffix}",
                        screens.len()
                    ),
                );
            }
            ["rftoolsutility", "hitblock"] => {
                let Some(entity) = machine_at(&*host, level, pos, HITBLOCK) else {
                    feedback(host, "No hitblock there.");
                    return Flow::Cancel;
                };
                let Some(data) = entity.data(&*host) else {
                    feedback(host, "No hitblock there.");
                    return Flow::Cancel;
                };
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let offset = hitblock_offset_of(&data);
                let hits = read_int_or(&data, "hits", 0);
                feedback(host, &hitblock_readout(pos, offset, hits, nonce));
            }
            ["rftoolsutility", "hitblock-link"] => {
                let Some(entity) = machine_at(&*host, level, pos, HITBLOCK) else {
                    feedback(host, "No hitblock there.");
                    return Flow::Cancel;
                };
                let Some(mut data) = entity.data(&*host) else {
                    feedback(host, "No hitblock there.");
                    return Flow::Cancel;
                };
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let dest = match invocation.argument("screen") {
                    Some(CommandArgumentValue::BlockPos(dest)) => *dest,
                    _ => {
                        feedback(
                            host,
                            "Usage: /rftoolsutility hitblock-link <pos> <screen> [nonce]",
                        );
                        return Flow::Cancel;
                    }
                };
                let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
                if dest == pos {
                    write_int(&mut data, "dx", 0);
                    write_int(&mut data, "dy", 0);
                    write_int(&mut data, "dz", 0);
                    let _ = entity.replace_data(host, data);
                    feedback(
                        host,
                        &format!("/rftoolsutility: hitblock-link unlinked{suffix}"),
                    );
                    return Flow::Cancel;
                }
                if machine_at(&*host, level, dest, SCREEN).is_none() {
                    feedback(
                        host,
                        &format!(
                            "/rftoolsutility: hitblock-link refused: {dest:?} is not a screen{suffix}"
                        ),
                    );
                    return Flow::Cancel;
                }
                write_int(&mut data, "dx", dest[0] - pos[0]);
                write_int(&mut data, "dy", dest[1] - pos[1]);
                write_int(&mut data, "dz", dest[2] - pos[2]);
                let _ = entity.replace_data(host, data);
                feedback(
                    host,
                    &format!(
                        "/rftoolsutility: hitblock-link linked {dest:?} dx={} dy={} dz={}{suffix}",
                        dest[0] - pos[0],
                        dest[1] - pos[1],
                        dest[2] - pos[2]
                    ),
                );
            }
            ["rftoolsutility", "sensor"] => {
                let Some(entity) = machine_at(&*host, level, pos, SENSOR) else {
                    feedback(host, "No sensor there.");
                    return Flow::Cancel;
                };
                let Some(data) = entity.data(&*host) else {
                    feedback(host, "No sensor there.");
                    return Flow::Cancel;
                };
                let config = SensorConfig::from_data(&data);
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let signal = cached_signal(&*host, level, pos);
                feedback(
                    host,
                    &sensor_line(
                        pos,
                        signal,
                        config.kind.as_str(),
                        config.target.as_deref().unwrap_or("none"),
                        &config.facing,
                        nonce,
                    ),
                );
            }
            ["rftoolsutility", "sensor-set"] => {
                let Some(entity) = machine_at(&*host, level, pos, SENSOR) else {
                    feedback(host, "No sensor there.");
                    return Flow::Cancel;
                };
                let kind = match invocation.argument("kind") {
                    Some(CommandArgumentValue::String(name)) => SensorKind::from_name(name),
                    _ => None,
                };
                let Some(kind) = kind else {
                    feedback(host, "unknown sensor type (blocks|any).");
                    return Flow::Cancel;
                };
                let target = match invocation.argument("target") {
                    Some(CommandArgumentValue::Id(id)) => id.to_string(),
                    Some(CommandArgumentValue::String(id)) => id.clone(),
                    _ => {
                        feedback(
                            host,
                            "Usage: /rftoolsutility sensor-set <pos> <kind> <target> <area> <group> <facing>",
                        );
                        return Flow::Cancel;
                    }
                };
                let target = (target != "none").then_some(target);
                if !matches!(
                    invocation.argument("area"),
                    Some(CommandArgumentValue::Integer(1))
                ) {
                    feedback(host, "this sensor has area 1.");
                    return Flow::Cancel;
                }
                if !matches!(
                    invocation.argument("group"),
                    Some(CommandArgumentValue::String(group)) if group == "one"
                ) {
                    feedback(host, "this sensor has group one.");
                    return Flow::Cancel;
                }
                let Some(CommandArgumentValue::String(facing)) = invocation.argument("facing")
                else {
                    feedback(
                        host,
                        "Usage: /rftoolsutility sensor-set <pos> <kind> <target> <area> <group> <facing>",
                    );
                    return Flow::Cancel;
                };
                if sensor_front(pos, facing).is_none() {
                    feedback(host, "unknown sensor facing (north|south|east|west).");
                    return Flow::Cancel;
                }
                let config = SensorConfig {
                    kind,
                    target,
                    facing: facing.clone(),
                };
                let Some(mut data) = entity.data(&*host) else {
                    feedback(host, "No sensor there.");
                    return Flow::Cancel;
                };
                config.write(&mut data);
                if entity.replace_data(host, data).is_err() {
                    feedback(host, "No sensor there.");
                    return Flow::Cancel;
                }
                feedback(
                    host,
                    &format!(
                        "Sensor at {pos:?} checks {} to the {facing} (area 1, group one).",
                        config.target.as_deref().unwrap_or("any occluding block")
                    ),
                );
            }
            ["rftoolsutility", "sequencer"] => {
                let Some(entity) = machine_at(&*host, level, pos, SEQUENCER) else {
                    feedback(host, "No sequencer there.");
                    return Flow::Cancel;
                };
                let Some(nbt) = entity.data(&*host) else {
                    feedback(host, "No sequencer there.");
                    return Flow::Cancel;
                };
                let data = sequencer_data(&nbt);
                let state = sequencer_state(&nbt, &data);
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let facing = read_text(&nbt, KEY_SEQ_FACING).unwrap_or_else(|| "north".to_owned());
                feedback(host, &sequencer_line(pos, &data, &state, &facing, nonce));
            }
            ["rftoolsutility", "sequencer-set"] => {
                let Some(entity) = machine_at(&*host, level, pos, SEQUENCER) else {
                    feedback(host, "No sequencer there.");
                    return Flow::Cancel;
                };
                let usage = "Usage: /rftoolsutility sequencer-set <pos> <mode> <bits> <delay> <count> <endstate> <facing>";
                let Some(CommandArgumentValue::String(mode)) = invocation.argument("mode") else {
                    feedback(host, usage);
                    return Flow::Cancel;
                };
                let Some(mode) = SequencerMode::from_name(mode) else {
                    feedback(
                        host,
                        "unknown sequencer mode (Once1|Once2|Loop1|Loop2|Loop3|Step|Loop4).",
                    );
                    return Flow::Cancel;
                };
                let Some(CommandArgumentValue::String(bits)) = invocation.argument("bits") else {
                    feedback(host, usage);
                    return Flow::Cancel;
                };
                let Some(bits) = parse_bits(bits) else {
                    feedback(
                        host,
                        "the pattern must be a 64-bit decimal or 0x hex number.",
                    );
                    return Flow::Cancel;
                };
                let iarg = |name: &str| match invocation.argument(name) {
                    Some(CommandArgumentValue::Integer(value)) => Some(*value),
                    _ => None,
                };
                let (Some(delay), Some(count)) = (iarg("delay"), iarg("count")) else {
                    feedback(host, usage);
                    return Flow::Cancel;
                };
                if !(1..=64).contains(&delay) || !(1..=64).contains(&count) {
                    feedback(host, "delay and count must be between 1 and 64.");
                    return Flow::Cancel;
                }
                let Some(CommandArgumentValue::String(endstate)) = invocation.argument("endstate")
                else {
                    feedback(host, usage);
                    return Flow::Cancel;
                };
                let endstate = match endstate.as_str() {
                    "true" => true,
                    "false" => false,
                    _ => {
                        feedback(host, "endstate must be true or false.");
                        return Flow::Cancel;
                    }
                };
                let Some(CommandArgumentValue::String(facing)) = invocation.argument("facing")
                else {
                    feedback(host, usage);
                    return Flow::Cancel;
                };
                if !sequencer_front(facing) {
                    feedback(host, "unknown sequencer facing (north|south|east|west).");
                    return Flow::Cancel;
                }
                let data = SequencerData {
                    bits,
                    mode,
                    delay,
                    stepcount: count,
                    endstate,
                };
                let state = SequencerState::for_mode(&data);
                let Some(mut nbt) = entity.data(&*host) else {
                    feedback(host, "No sequencer there.");
                    return Flow::Cancel;
                };
                write_sequencer(&mut nbt, &data, &state);
                write_text(&mut nbt, KEY_SEQ_FACING, facing);
                if entity.replace_data(host, nbt).is_err() {
                    feedback(host, "No sequencer there.");
                    return Flow::Cancel;
                }
                feedback(
                    host,
                    &format!(
                        "Sequencer at {pos:?}: mode {} pattern {bits} over {count} steps, output {}.",
                        mode.as_str(),
                        state.output as i32 * SENSOR_ON
                    ),
                );
            }
            ["rftoolsutility", "timer"] => {
                let Some(entity) = machine_at(&*host, level, pos, TIMER) else {
                    feedback(host, "No timer there.");
                    return Flow::Cancel;
                };
                let Some(nbt) = entity.data(&*host) else {
                    feedback(host, "No timer there.");
                    return Flow::Cancel;
                };
                let data = timer_data(&nbt);
                let state = timer_state(&nbt);
                let pulse = read_int_or(&nbt, KEY_TIMER_PULSE_AT, -1);
                let fired = read_int_or(&nbt, KEY_TIMER_FIRED_AT, -1);
                let facing =
                    read_text(&nbt, KEY_TIMER_FACING).unwrap_or_else(|| "north".to_owned());
                let lamp = if read_flag(&nbt, KEY_TIMER_LAMP) {
                    "lit"
                } else {
                    "dark"
                };
                let time = level.game_time(&*host).unwrap_or(0) as i32;
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                feedback(
                    host,
                    &timer_line(pos, &data, &state, pulse, fired, &facing, time, lamp, nonce),
                );
            }
            ["rftoolsutility", "timer-set"] => {
                let Some(entity) = machine_at(&*host, level, pos, TIMER) else {
                    feedback(host, "No timer there.");
                    return Flow::Cancel;
                };
                let usage = "Usage: /rftoolsutility timer-set <pos> <delay> <pauses> <facing>";
                let delay = match invocation.argument("delay") {
                    Some(CommandArgumentValue::Integer(value)) => *value,
                    _ => {
                        feedback(host, usage);
                        return Flow::Cancel;
                    }
                };
                let pauses = match invocation.argument("pauses") {
                    Some(CommandArgumentValue::String(word)) if word == "true" => true,
                    Some(CommandArgumentValue::String(word)) if word == "false" => false,
                    _ => {
                        feedback(host, "pauses must be true or false.");
                        return Flow::Cancel;
                    }
                };
                let Some(CommandArgumentValue::String(facing)) = invocation.argument("facing")
                else {
                    feedback(host, usage);
                    return Flow::Cancel;
                };
                if !timer_front(facing) {
                    feedback(host, "unknown timer facing (north|south|east|west).");
                    return Flow::Cancel;
                }
                let data = TimerData {
                    delay,
                    redstone_pauses: pauses,
                };
                // The jar writes these through a GUI that also waits out the current countdown;
                // with no menu the harness starts a fresh one, so every phase begins from a known
                // state (recorded as a deviation in notes.md).
                let state = TimerState {
                    prev_in: false,
                    timer: data.delay,
                    output: false,
                };
                let Some(mut nbt) = entity.data(&*host) else {
                    feedback(host, "No timer there.");
                    return Flow::Cancel;
                };
                write_timer(&mut nbt, &data, &state);
                write_int(&mut nbt, KEY_TIMER_PULSE_AT, -1);
                write_int(&mut nbt, KEY_TIMER_FIRED_AT, -1);
                write_flag(&mut nbt, KEY_TIMER_FIRED_LOCK, false);
                write_flag(&mut nbt, KEY_TIMER_LAMP, false);
                write_text(&mut nbt, KEY_TIMER_FACING, facing);
                if entity.replace_data(host, nbt).is_err() {
                    feedback(host, "No timer there.");
                    return Flow::Cancel;
                }
                feedback(
                    host,
                    &format!(
                        "Timer at {pos:?}: delay {delay} ticks, pauses={pauses}, input to the {facing}."
                    ),
                );
            }
            ["rftoolsutility", "counter"] => {
                let Some(entity) = machine_at(&*host, level, pos, COUNTER) else {
                    feedback(host, "No counter there.");
                    return Flow::Cancel;
                };
                let Some(nbt) = entity.data(&*host) else {
                    feedback(host, "No counter there.");
                    return Flow::Cancel;
                };
                let data = counter_data(&nbt);
                let state = counter_state(&nbt);
                let pulses = read_int_or(&nbt, KEY_COUNTER_PULSES, 0);
                let pulse = read_int_or(&nbt, KEY_COUNTER_PULSE_AT, -1);
                let fire = read_int_or(&nbt, KEY_COUNTER_FIRE_AT, -1);
                let facing =
                    read_text(&nbt, KEY_COUNTER_FACING).unwrap_or_else(|| "north".to_owned());
                // A live read of the adjacent vanilla lamp, not the fire-instant stamp: the
                // counter's output is a level latch, so the lamp also goes dark on the *next*
                // pulse that clears it. Reading it here keeps `lamp=` honest in every phase.
                let lamp = if [
                    [pos[0], pos[1], pos[2] - 1],
                    [pos[0], pos[1], pos[2] + 1],
                    [pos[0] - 1, pos[1], pos[2]],
                    [pos[0] + 1, pos[1], pos[2]],
                ]
                .iter()
                .any(|&around| {
                    level
                        .block_state(&*host, around)
                        .and_then(|s| host.block_state_string(s))
                        .is_some_and(|name| {
                            name.contains("redstone_lamp")
                                && sensor_state_property(&name, "lit") == Some("true")
                        })
                }) {
                    "lit"
                } else {
                    "dark"
                };
                let time = level.game_time(&*host).unwrap_or(0) as i32;
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                feedback(
                    host,
                    &counter_line(
                        pos, &data, &state, pulses, pulse, fire, &facing, time, lamp, nonce,
                    ),
                );
            }
            ["rftoolsutility", "counter-set"] => {
                let Some(entity) = machine_at(&*host, level, pos, COUNTER) else {
                    feedback(host, "No counter there.");
                    return Flow::Cancel;
                };
                let usage = "Usage: /rftoolsutility counter-set <pos> <limit> <facing>";
                let limit = match invocation.argument("limit") {
                    Some(CommandArgumentValue::Integer(value)) if *value >= 1 => *value,
                    _ => {
                        feedback(host, "the limit must be a positive integer.");
                        return Flow::Cancel;
                    }
                };
                let Some(CommandArgumentValue::String(facing)) = invocation.argument("facing")
                else {
                    feedback(host, usage);
                    return Flow::Cancel;
                };
                if !counter_front(facing) {
                    feedback(host, "unknown counter facing (north|south|east|west).");
                    return Flow::Cancel;
                }
                // `setCounter` with a changed value resets the running count; with no menu the
                // harness also clears the latched output and its stamps so each phase starts clean
                // (recorded as a deviation in notes.md).
                let data = CounterData {
                    counter: limit,
                    current: 0,
                };
                let state = CounterState::default();
                let Some(mut nbt) = entity.data(&*host) else {
                    feedback(host, "No counter there.");
                    return Flow::Cancel;
                };
                write_counter(&mut nbt, &data, &state);
                write_int(&mut nbt, KEY_COUNTER_PULSE_AT, -1);
                write_int(&mut nbt, KEY_COUNTER_FIRE_AT, -1);
                write_flag(&mut nbt, KEY_COUNTER_FIRED_LOCK, false);
                write_flag(&mut nbt, KEY_COUNTER_LAMP, false);
                write_int(&mut nbt, KEY_COUNTER_PULSES, 0);
                write_text(&mut nbt, KEY_COUNTER_FACING, facing);
                if entity.replace_data(host, nbt).is_err() {
                    feedback(host, "No counter there.");
                    return Flow::Cancel;
                }
                feedback(
                    host,
                    &format!(
                        "Counter at {pos:?}: limit {limit}, input to the {facing}, count reset to 0."
                    ),
                );
            }
            ["rftoolsutility", "analog"] => {
                let Some(entity) = machine_at(&*host, level, pos, ANALOG) else {
                    feedback(host, "No analog there.");
                    return Flow::Cancel;
                };
                let Some(nbt) = entity.data(&*host) else {
                    feedback(host, "No analog there.");
                    return Flow::Cancel;
                };
                let data = analog_data(&nbt);
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let input = read_int_or(&nbt, KEY_ANALOG_INPUT, 0);
                let a = read_int_or(&nbt, KEY_ANALOG_A, 0);
                let b = read_int_or(&nbt, KEY_ANALOG_B, 0);
                let output = analog_cached_signal(&*host, level, pos);
                let changed = read_int_or(&nbt, KEY_ANALOG_CHANGED_AT, -1);
                let facing =
                    read_text(&nbt, KEY_ANALOG_FACING).unwrap_or_else(|| "north".to_owned());
                let time = level.game_time(&*host).unwrap_or(0) as i32;
                // A live read of the adjacent lamp, as the counter's readout does: the fire stamp
                // alone could go stale, and a lamp's own `lit` state is the game-time observation.
                let lamp = [
                    [pos[0], pos[1], pos[2] - 1],
                    [pos[0], pos[1], pos[2] + 1],
                    [pos[0] - 1, pos[1], pos[2]],
                    [pos[0] + 1, pos[1], pos[2]],
                ]
                .iter()
                .any(|&around| {
                    level
                        .block_state(&*host, around)
                        .and_then(|state| host.block_state_string(state))
                        .is_some_and(|name| {
                            name.contains("redstone_lamp")
                                && sensor_state_property(&name, "lit") == Some("true")
                        })
                });
                feedback(
                    host,
                    &analog_line(
                        pos,
                        &data,
                        input,
                        a,
                        b,
                        output,
                        changed,
                        &facing,
                        time,
                        if lamp { "lit" } else { "dark" },
                        nonce,
                    ),
                );
            }
            ["rftoolsutility", "analog-set"] => {
                let Some(entity) = machine_at(&*host, level, pos, ANALOG) else {
                    feedback(host, "No analog there.");
                    return Flow::Cancel;
                };
                let usage = "Usage: /rftoolsutility analog-set <pos> <mul_eq> <mul_less> <mul_greater> <add_eq> <add_less> <add_greater> <facing>";
                let number = |name: &str| match invocation.argument(name) {
                    Some(CommandArgumentValue::Number(value)) => Some(*value as f32),
                    _ => None,
                };
                let (Some(mul_equal), Some(mul_less), Some(mul_greater)) =
                    (number("mul_eq"), number("mul_less"), number("mul_greater"))
                else {
                    feedback(host, usage);
                    return Flow::Cancel;
                };
                let integer = |name: &str| match invocation.argument(name) {
                    Some(CommandArgumentValue::Integer(value)) => Some(*value),
                    _ => None,
                };
                let (Some(add_equal), Some(add_less), Some(add_greater)) = (
                    integer("add_eq"),
                    integer("add_less"),
                    integer("add_greater"),
                ) else {
                    feedback(host, usage);
                    return Flow::Cancel;
                };
                let Some(CommandArgumentValue::String(facing)) = invocation.argument("facing")
                else {
                    feedback(host, usage);
                    return Flow::Cancel;
                };
                if analog_neighbours(pos, facing).is_none() {
                    feedback(host, "unknown analog facing (north|south|east|west).");
                    return Flow::Cancel;
                }
                let data = AnalogData {
                    mul_equal,
                    mul_less,
                    mul_greater,
                    add_equal,
                    add_less,
                    add_greater,
                };
                let Some(mut nbt) = entity.data(&*host) else {
                    feedback(host, "No analog there.");
                    return Flow::Cancel;
                };
                write_analog(&mut nbt, &data);
                write_text(&mut nbt, KEY_ANALOG_FACING, facing);
                if entity.replace_data(host, nbt).is_err() {
                    feedback(host, "No analog there.");
                    return Flow::Cancel;
                }
                feedback(
                    host,
                    &format!(
                        "Analog at {pos:?}: mul={mul_equal},{mul_less},{mul_greater} add={add_equal},{add_less},{add_greater}, input to the {facing}."
                    ),
                );
            }
            ["rftoolsutility", "logic"] => {
                let Some(entity) = machine_at(&*host, level, pos, LOGIC) else {
                    feedback(host, "No logic gate there.");
                    return Flow::Cancel;
                };
                let Some(nbt) = entity.data(&*host) else {
                    feedback(host, "No logic gate there.");
                    return Flow::Cancel;
                };
                let table = logic_table(&nbt);
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let powered = [
                    read_int_or(&nbt, KEY_LOGIC_INPUT, 0) != 0,
                    read_int_or(&nbt, KEY_LOGIC_LEFT, 0) != 0,
                    read_int_or(&nbt, KEY_LOGIC_RIGHT, 0) != 0,
                ];
                let inputs = LogicInputs {
                    left: powered[1],
                    input: powered[0],
                    right: powered[2],
                };
                let index = inputs.index();
                let output = cached_signal(&*host, level, pos);
                let changed = read_int_or(&nbt, KEY_LOGIC_CHANGED_AT, -1);
                let facing =
                    read_text(&nbt, KEY_LOGIC_FACING).unwrap_or_else(|| "north".to_owned());
                let time = level.game_time(&*host).unwrap_or(0) as i32;
                // A live read of the adjacent lamp: the change stamp alone could go stale, and a
                // lamp's own `lit` state is the game-time observation the leg asserts.
                let lamp = [
                    [pos[0], pos[1], pos[2] - 1],
                    [pos[0], pos[1], pos[2] + 1],
                    [pos[0] - 1, pos[1], pos[2]],
                    [pos[0] + 1, pos[1], pos[2]],
                ]
                .iter()
                .any(|&around| {
                    level
                        .block_state(&*host, around)
                        .and_then(|state| host.block_state_string(state))
                        .is_some_and(|name| {
                            name.contains("redstone_lamp")
                                && sensor_state_property(&name, "lit") == Some("true")
                        })
                });
                feedback(
                    host,
                    &logic_line(
                        pos,
                        index,
                        logic_cell(&table, inputs),
                        output,
                        changed,
                        &facing,
                        time,
                        if lamp { "lit" } else { "dark" },
                        nonce,
                    ),
                );
            }
            ["rftoolsutility", "logic-set"] => {
                let Some(entity) = machine_at(&*host, level, pos, LOGIC) else {
                    feedback(host, "No logic gate there.");
                    return Flow::Cancel;
                };
                let usage = "Usage: /rftoolsutility logic-set <pos> <l0> <l1> <l2> <l3> <l4> <l5> <l6> <l7> <facing>";
                let cell = |name: &str| match invocation.argument(name) {
                    Some(CommandArgumentValue::Integer(value)) => Some(*value),
                    _ => None,
                };
                let mut cells = [0i32; 8];
                for (slot, name) in [
                    KEY_LOGIC_L0,
                    KEY_LOGIC_L1,
                    KEY_LOGIC_L2,
                    KEY_LOGIC_L3,
                    KEY_LOGIC_L4,
                    KEY_LOGIC_L5,
                    KEY_LOGIC_L6,
                    KEY_LOGIC_L7,
                ]
                .into_iter()
                .enumerate()
                {
                    // The command argument names are `l0`…`l7`, the same as the saved keys.
                    let Some(value) = cell(name) else {
                        feedback(host, usage);
                        return Flow::Cancel;
                    };
                    cells[slot] = value;
                }
                let table = LogicTable { cells };
                let Some(CommandArgumentValue::String(facing)) = invocation.argument("facing")
                else {
                    feedback(host, usage);
                    return Flow::Cancel;
                };
                if logic_neighbours(pos, facing).is_none() {
                    feedback(host, "unknown logic facing (north|south|east|west).");
                    return Flow::Cancel;
                }
                let Some(mut nbt) = entity.data(&*host) else {
                    feedback(host, "No logic gate there.");
                    return Flow::Cancel;
                };
                write_logic_table(&mut nbt, &table);
                write_text(&mut nbt, KEY_LOGIC_FACING, facing);
                if entity.replace_data(host, nbt).is_err() {
                    feedback(host, "No logic gate there.");
                    return Flow::Cancel;
                }
                feedback(
                    host,
                    &format!(
                        "Logic at {pos:?}: table {:?}, input to the {facing}.",
                        cells
                    ),
                );
            }
            ["rftoolsutility", "invchecker"] => {
                let Some(entity) = machine_at(&*host, level, pos, INVCHECKER) else {
                    feedback(host, "No inventory checker there.");
                    return Flow::Cancel;
                };
                let Some(nbt) = entity.data(&*host) else {
                    feedback(host, "No inventory checker there.");
                    return Flow::Cancel;
                };
                let data = inv_data(&nbt);
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let seen = read_text(&nbt, KEY_INV_SEEN_ID).unwrap_or_else(|| "-".to_owned());
                let count = read_int_or(&nbt, KEY_INV_SEEN_COUNT, 0);
                let slots = read_int_or(&nbt, KEY_INV_SLOTS, 0) as usize;
                let matched = read_int_or(&nbt, KEY_INV_MATCHED, 0) != 0;
                let changed = read_int_or(&nbt, KEY_INV_CHANGED_AT, -1);
                let facing = read_text(&nbt, KEY_INV_FACING).unwrap_or_else(|| "north".to_owned());
                let output = cached_signal(&*host, level, pos);
                let time = level.game_time(&*host).unwrap_or(0) as i32;
                let lamp = [
                    [pos[0], pos[1], pos[2] - 1],
                    [pos[0], pos[1], pos[2] + 1],
                    [pos[0] - 1, pos[1], pos[2]],
                    [pos[0] + 1, pos[1], pos[2]],
                ]
                .iter()
                .any(|&around| {
                    level
                        .block_state(&*host, around)
                        .and_then(|state| host.block_state_string(state))
                        .is_some_and(|name| {
                            name.contains("redstone_lamp")
                                && sensor_state_property(&name, "lit") == Some("true")
                        })
                });
                feedback(
                    host,
                    &inv_line(
                        pos,
                        &seen,
                        count,
                        data.amount,
                        data.slot,
                        data.use_damage.as_str(),
                        data.tag.as_deref().unwrap_or("-"),
                        slots,
                        matched,
                        output,
                        changed,
                        &facing,
                        time,
                        if lamp { "lit" } else { "dark" },
                        nonce,
                    ),
                );
            }
            ["rftoolsutility", "invchecker-set"] => {
                let Some(entity) = machine_at(&*host, level, pos, INVCHECKER) else {
                    feedback(host, "No inventory checker there.");
                    return Flow::Cancel;
                };
                let usage = "Usage: /rftoolsutility invchecker-set <pos> <amount> <slot> <damage> <matcher> <mdamage> <tag> <facing>";
                let int = |name: &str| match invocation.argument(name) {
                    Some(CommandArgumentValue::Integer(value)) => Some(*value),
                    _ => None,
                };
                let word = |name: &str| match invocation.argument(name) {
                    Some(CommandArgumentValue::String(value)) => Some(value.clone()),
                    _ => None,
                };
                let (Some(amount), Some(slot), Some(mdamage)) =
                    (int("amount"), int("slot"), int("mdamage"))
                else {
                    feedback(host, usage);
                    return Flow::Cancel;
                };
                let (Some(damage), Some(matcher), Some(tag), Some(facing)) =
                    (word("damage"), word("matcher"), word("tag"), word("facing"))
                else {
                    feedback(host, usage);
                    return Flow::Cancel;
                };
                let Some(use_damage) = DamageMode::parse(&damage) else {
                    feedback(host, "unknown damage mode (Match|Ignore).");
                    return Flow::Cancel;
                };
                if logic_neighbours(pos, &facing).is_none() {
                    feedback(host, "unknown invchecker facing (north|south|east|west).");
                    return Flow::Cancel;
                }
                let none = |value: &str| value.is_empty() || value == "-";
                // A `word` argument cannot carry a colon, so the harness writes `stone` rather
                // than `minecraft:stone`; qualify unqualified vanilla names here.
                let qualify = |value: &str| {
                    if value.contains(':') {
                        value.to_owned()
                    } else {
                        format!("minecraft:{value}")
                    }
                };
                let data = InvCheckerData {
                    amount,
                    slot,
                    use_damage,
                    tag: (!none(&tag)).then(|| qualify(&tag)),
                };
                let matcher = (!none(&matcher)).then(|| CheckStack {
                    id: qualify(&matcher),
                    damage: mdamage as u32,
                    count: 1,
                });
                let Some(mut nbt) = entity.data(&*host) else {
                    feedback(host, "No inventory checker there.");
                    return Flow::Cancel;
                };
                write_inv_data(&mut nbt, &data);
                write_inv_matcher(&mut nbt, matcher.as_ref());
                write_text(&mut nbt, KEY_INV_FACING, &facing);
                // A fresh data record should check at once, not wait out the old countdown.
                write_int(&mut nbt, KEY_INV_COUNTER, 0);
                if entity.replace_data(host, nbt).is_err() {
                    feedback(host, "No inventory checker there.");
                    return Flow::Cancel;
                }
                feedback(
                    host,
                    &format!(
                        "Inventory checker at {pos:?}: amount={amount} slot={slot} damage={damage} matcher={} tag={} input to the {facing}.",
                        matcher.as_ref().map_or("-".to_owned(), |m| m.id.clone()),
                        data.tag.as_deref().unwrap_or("-")
                    ),
                );
            }
            ["rftoolsutility", "redstone"] => {
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let time = level.game_time(&*host).unwrap_or(0);
                let lamp = if red_lamp(&*host, level, pos) {
                    "lit"
                } else {
                    "dark"
                };
                if let Some(entity) = machine_at(&*host, level, pos, RED_TRANSMITTER) {
                    let Some(nbt) = entity.data(&*host) else {
                        feedback(host, "No redstone transmitter there.");
                        return Flow::Cancel;
                    };
                    let channel = read_int_or(&nbt, KEY_RED_CHANNEL, CHANNEL_UNSET);
                    let power = read_int_or(&nbt, KEY_RED_POWER, 0);
                    let prev = read_int_or(&nbt, KEY_RED_PREV_IN, CHANNEL_UNSET);
                    let value = read_int_or(&nbt, KEY_RED_VALUE, 0);
                    let facing =
                        read_text(&nbt, KEY_RED_FACING).unwrap_or_else(|| "north".to_owned());
                    feedback(
                        host,
                        &red_line(
                            pos,
                            "transmitter",
                            channel,
                            format!("power={power} prev={prev} value={value}"),
                            &facing,
                            time,
                            lamp,
                            nonce,
                        ),
                    );
                    return Flow::Cancel;
                }
                if let Some(entity) = machine_at(&*host, level, pos, RED_RECEIVER) {
                    let Some(nbt) = entity.data(&*host) else {
                        feedback(host, "No redstone receiver there.");
                        return Flow::Cancel;
                    };
                    let channel = read_int_or(&nbt, KEY_RED_CHANNEL, CHANNEL_UNSET);
                    let analog = read_flag(&nbt, KEY_RED_ANALOG);
                    let value = read_int_or(&nbt, KEY_RED_VALUE, 0);
                    let changed = read_int_or(&nbt, KEY_RED_CHANGED_AT, -1);
                    let facing =
                        read_text(&nbt, KEY_RED_FACING).unwrap_or_else(|| "north".to_owned());
                    let output = analog_cached_signal(&*host, level, pos);
                    feedback(
                        host,
                        &red_line(
                            pos,
                            "receiver",
                            channel,
                            format!(
                                "analog={} value={value} output={output} changed={changed}",
                                if analog { "true" } else { "false" }
                            ),
                            &facing,
                            time,
                            lamp,
                            nonce,
                        ),
                    );
                    return Flow::Cancel;
                }
                feedback(host, "No redstone transmitter or receiver there.");
            }
            ["rftoolsutility", "redstone-set"] => {
                let usage = "Usage: /rftoolsutility redstone-set <pos> <channel> <analog> <facing>";
                let Some(CommandArgumentValue::Integer(channel)) = invocation.argument("channel")
                else {
                    feedback(host, usage);
                    return Flow::Cancel;
                };
                let mut channel = *channel;
                let (
                    Some(CommandArgumentValue::String(analog)),
                    Some(CommandArgumentValue::String(facing)),
                ) = (invocation.argument("analog"), invocation.argument("facing"))
                else {
                    feedback(host, usage);
                    return Flow::Cancel;
                };
                if !matches!(analog.as_str(), "true" | "false")
                    || logic_neighbours(pos, facing).is_none()
                {
                    feedback(
                        host,
                        "unknown analog mode (true|false) or facing (north|south|east|west).",
                    );
                    return Flow::Cancel;
                }
                let transmitter = machine_at(&*host, level, pos, RED_TRANSMITTER);
                let receiver = machine_at(&*host, level, pos, RED_RECEIVER);
                let Some(entity) = transmitter.or(receiver) else {
                    feedback(host, "No redstone transmitter or receiver there.");
                    return Flow::Cancel;
                };
                let Some(mut nbt) = entity.data(&*host) else {
                    feedback(host, "No redstone transmitter or receiver there.");
                    return Flow::Cancel;
                };
                // `channel = -1` is upstream's GUI `getChannel(true)`: allocate an id from the
                // world table and keep it on the machine, as a fresh channel is created on link.
                if channel == CHANNEL_UNSET {
                    let mut channels = load_channels(&*host);
                    channel = channels.new_channel();
                    save_channels(&*host, &channels);
                }
                write_int(&mut nbt, KEY_RED_CHANNEL, channel);
                write_flag(&mut nbt, KEY_RED_ANALOG, analog == "true");
                write_text(&mut nbt, KEY_RED_FACING, facing);
                // A fresh setting starts a new observation: the next power read writes its
                // channel, and the change stamp is re-taken from the game clock.
                write_int(&mut nbt, KEY_RED_PREV_IN, CHANNEL_UNSET);
                write_int(&mut nbt, KEY_RED_CHANGED_AT, -1);
                if entity.replace_data(host, nbt).is_err() {
                    feedback(host, "No redstone transmitter or receiver there.");
                    return Flow::Cancel;
                }
                feedback(
                    host,
                    &format!(
                        "Redstone channel set to {channel}, analog={analog}, input to the {facing}."
                    ),
                );
            }
            ["rftoolsutility", "wire"] => {
                let Some(entity) = machine_at(&*host, level, pos, WIRE) else {
                    feedback(host, "No wire there.");
                    return Flow::Cancel;
                };
                let Some(nbt) = entity.data(&*host) else {
                    feedback(host, "No wire there.");
                    return Flow::Cancel;
                };
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let facing = read_text(&nbt, KEY_WIRE_FACING).unwrap_or_else(|| "north".to_owned());
                let into = wire_read_direction(&facing);
                let input = wire_source(pos, &facing)
                    .and_then(|source| level.signal(&*host, source, into))
                    .unwrap_or(0);
                let power = read_int_or(&nbt, KEY_WIRE_POWER, 0);
                let changed = read_int_or(&nbt, KEY_WIRE_CHANGED_AT, -1);
                let time = level.game_time(&*host).unwrap_or(0);
                let lamp = if red_lamp(&*host, level, pos) {
                    "lit"
                } else {
                    "dark"
                };
                feedback(
                    host,
                    &wire_line(
                        pos,
                        input,
                        power,
                        changed,
                        wire_forward(pos, &facing),
                        lamp,
                        &facing,
                        time,
                        nonce,
                    ),
                );
            }
            ["rftoolsutility", "wire-set"] => {
                let usage = "Usage: /rftoolsutility wire-set <pos> <facing>";
                let Some(CommandArgumentValue::String(facing)) = invocation.argument("facing")
                else {
                    feedback(host, usage);
                    return Flow::Cancel;
                };
                if logic_neighbours(pos, facing).is_none() {
                    feedback(host, "unknown facing (north|south|east|west).");
                    return Flow::Cancel;
                }
                let Some(entity) = machine_at(&*host, level, pos, WIRE) else {
                    feedback(host, "No wire there.");
                    return Flow::Cancel;
                };
                let Some(mut nbt) = entity.data(&*host) else {
                    feedback(host, "No wire there.");
                    return Flow::Cancel;
                };
                write_text(&mut nbt, KEY_WIRE_FACING, facing);
                write_int(&mut nbt, KEY_WIRE_CHANGED_AT, -1);
                if entity.replace_data(host, nbt).is_err() {
                    feedback(host, "No wire there.");
                    return Flow::Cancel;
                }
                host.set_block_property(pos, WIRE_STATE_FACING, facing);
                feedback(host, &format!("Wire input set to the {facing}."));
            }
            ["rftoolsutility", "environmental"] => {
                let Some(entity) = machine_at(&*host, level, pos, ENV_CONTROLLER) else {
                    feedback(host, "No environmental controller there.");
                    return Flow::Cancel;
                };
                let Some(nbt) = entity.data(&*host) else {
                    feedback(host, "No environmental controller there.");
                    return Flow::Cancel;
                };
                let nonce = match invocation.argument("nonce") {
                    Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
                    _ => None,
                };
                let line = environmental_readout(&*host, entity, pos, &nbt, event.source, nonce);
                feedback(host, &line);
            }
            ["rftoolsutility", "environmental-set"] => {
                let usage = "Usage: /rftoolsutility environmental-set <pos> <radius> <miny> <maxy> <mode> <enabled> [players]";
                let (
                    Some(CommandArgumentValue::Integer(radius)),
                    Some(CommandArgumentValue::Integer(miny)),
                    Some(CommandArgumentValue::Integer(maxy)),
                ) = (
                    invocation.argument("radius"),
                    invocation.argument("miny"),
                    invocation.argument("maxy"),
                )
                else {
                    feedback(host, usage);
                    return Flow::Cancel;
                };
                let (
                    Some(CommandArgumentValue::String(mode)),
                    Some(CommandArgumentValue::String(enabled)),
                ) = (invocation.argument("mode"), invocation.argument("enabled"))
                else {
                    feedback(host, usage);
                    return Flow::Cancel;
                };
                if !matches!(
                    mode.as_str(),
                    "blacklist" | "whitelist" | "hostile" | "passive" | "mobs" | "all"
                ) {
                    feedback(
                        host,
                        "unknown mode (blacklist|whitelist|hostile|passive|mobs|all).",
                    );
                    return Flow::Cancel;
                }
                let enabled = match enabled.as_str() {
                    "true" => true,
                    "false" => false,
                    _ => {
                        feedback(host, "enabled must be true or false.");
                        return Flow::Cancel;
                    }
                };
                let players = match invocation.argument("players") {
                    Some(CommandArgumentValue::String(players)) => Some(players.clone()),
                    _ => None,
                };
                let line = set_environmental(
                    host,
                    level,
                    pos,
                    EnvironmentalSettings {
                        radius: *radius,
                        miny: *miny,
                        maxy: *maxy,
                        mode: mode.clone(),
                        enabled,
                        players,
                    },
                );
                feedback(host, &line);
            }
            _ => return Flow::Continue,
        }
        Flow::Cancel
    }
}

// ---------------------------------------------------------------------------
// The crafter's harness controls
// ---------------------------------------------------------------------------

/// The machine of `kind` at `pos`, when the block there is that machine.
fn machine_at(
    host: &dyn Host,
    level: LevelRef,
    pos: [i32; 3],
    kind: &str,
) -> Option<BlockEntityRef> {
    let block = level.block(host, pos)?;
    (block.id(host) == kind)
        .then(|| host.block_entity(level, pos))
        .flatten()
}

/// The crafter at `pos` and its tier, when the block there is one of the three crafter tiers.
fn crafter_at(
    host: &dyn Host,
    level: LevelRef,
    pos: [i32; 3],
) -> Option<(BlockEntityRef, CrafterTier)> {
    let block = level.block(host, pos)?;
    let tier = CrafterTier::from_block(&block.id(host))?;
    host.block_entity(level, pos).map(|entity| (entity, tier))
}

/// The crafter's 41 slots, read one by one (`block_entity_item_slot`). A slot the entity cannot
/// answer reads as empty.
fn crafter_slots(host: &dyn ServerHost, entity: BlockEntityRef) -> Vec<Option<ItemStack>> {
    (0..CRAFTER_SLOTS as u32)
        .map(|slot| entity.item_slot(host, slot).ok().flatten())
        .collect()
}

/// The item ids a recipe's cell accepts, sorted so a saved grid loads back the same way; none
/// for an ingredient the engine cannot enumerate (a component predicate).
fn accepted(ingredient: &mod_api::Ingredient) -> Option<Vec<String>> {
    let mut ids: Vec<String> = if ingredient.items.is_empty() {
        ingredient.order.clone()
    } else {
        ingredient.items.iter().cloned().collect()
    };
    ids.sort_unstable();
    ids.dedup();
    (!ids.is_empty()).then_some(ids)
}

/// The nine cells of a crafting recipe's grid. A shaped recipe's pattern is mapped cell by cell
/// (its ingredient list is the pattern's cells row by row, empty cells left out); a shapeless
/// recipe's ingredients go in order. None for a special crafting recipe (no grid) or an
/// ingredient that cannot be enumerated.
fn recipe_cells(recipe: &mod_api::Recipe) -> Option<[Vec<String>; 9]> {
    let mut cells: [Vec<String>; 9] = std::array::from_fn(|_| Vec::new());
    let pattern = recipe.json.get("pattern").and_then(|p| p.as_array());
    match pattern {
        Some(rows) => {
            let mut ingredient = recipe.ingredients.iter();
            for (row, line) in rows.iter().enumerate().take(3) {
                let line = line.as_str()?;
                for (column, cell) in line.chars().enumerate().take(3) {
                    if cell == ' ' {
                        continue;
                    }
                    cells[row * 3 + column] = accepted(ingredient.next()?)?;
                }
            }
        }
        None => {
            for (cell, ingredient) in cells.iter_mut().zip(&recipe.ingredients) {
                *cell = accepted(ingredient)?;
            }
        }
    }
    cells.iter().any(|cell| !cell.is_empty()).then_some(cells)
}

/// The ghost grid a player's GUI would show for a taught recipe: the first item id of each
/// filled cell, none for a cell the pattern leaves empty (`CrafterBaseTE.setSelected` writes the
/// same 3x3 grid into the ghost slots).
fn ghost_grid(cells: &[Vec<String>; 9]) -> [Option<&str>; 9] {
    std::array::from_fn(|cell| cells[cell].first().map(String::as_str))
}

/// Whether the crafter `tier` has a recipe slot for `index`: a slot past its count is refused
/// with that count (`CrafterBaseTE.setRecipe`'s `sel >= supportedRecipes` bound), which is the
/// reply the harness asserts for a crafter2/3.
fn recipe_slot(tier: CrafterTier, index: usize) -> Result<(), String> {
    if index < tier.recipes() {
        return Ok(());
    }
    Err(format!(
        "/rftoolsutility: this crafter has {} recipe slots.",
        tier.recipes()
    ))
}

/// `/rftoolsutility recipe`: teach the crafter slot `index` the crafting recipe `id`, resolving
/// its grid from the engine's recipe table (`CrafterBaseTE`'s GUI writes the same ghost grid).
/// The ghost slots then show the grid, as a player's would.
fn teach(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    index: i32,
    id: &str,
) -> String {
    let Some((entity, tier)) = crafter_at(host, level, pos) else {
        return "No crafter there.".to_owned();
    };
    let index = usize::try_from(index).unwrap_or(usize::MAX);
    if let Err(refusal) = recipe_slot(tier, index) {
        return refusal;
    }
    let recipe = host
        .recipes_of_type(RECIPE_TYPE)
        .iter()
        .find(|recipe| recipe.id == id)
        .cloned();
    let Some(recipe) = recipe else {
        return format!("/rftoolsutility: no crafting recipe {id}.");
    };
    let Some(cells) = recipe_cells(&recipe) else {
        return format!("/rftoolsutility: {id} has no 3x3 grid this crafter can hold.");
    };
    // What a player's ghost grid would hold: one of each cell's items, and the recipe's result.
    let mut grid: Vec<Option<ItemStack>> = vec![None; 9];
    for (cell, id) in ghost_grid(&cells).into_iter().enumerate() {
        let Some(id) = id else {
            continue;
        };
        let Some(key) = Identifier::parse(id).ok().and_then(|id| host.item_key(&id)) else {
            return format!("/rftoolsutility: the game does not know {id}.");
        };
        grid[cell] = Some(ItemStack::of(key));
    }
    // The grid must be exactly the recipe it names: a pattern mapped wrongly is refused here
    // rather than silently crafting something else.
    let Ok(kind) = Identifier::parse(RECIPE_TYPE) else {
        return "/rftoolsutility: the crafting recipe type is unparsable.".to_owned();
    };
    let input = RecipeInput::Crafting {
        width: 3,
        height: 3,
        slots: grid.clone(),
    };
    let matched = level.recipe_for(&*host, &kind, &input);
    match matched {
        Ok(Some(matched)) if matched.recipe.to_string() == id => {}
        _ => return format!("/rftoolsutility: {id}'s grid does not match in this world."),
    }
    let Some(mut data) = entity.data(&*host) else {
        return "No crafter there.".to_owned();
    };
    let mut taught = read_taught(&data);
    while taught.len() <= index {
        taught.push(Taught {
            id: String::new(),
            cells: std::array::from_fn(|_| Vec::new()),
        });
    }
    taught[index] = Taught {
        id: id.to_owned(),
        cells,
    };
    write_taught(&mut data, &taught);
    if entity.replace_data(host, data).is_err() {
        return "No crafter there.".to_owned();
    }
    // The ghost grid follows the first recipe, as the GUI's selected recipe does.
    if index == 0 {
        let result = recipe.results.first().cloned();
        let written = host.transaction(|host, tx| -> Result<bool, ()> {
            for (cell, stack) in grid.into_iter().enumerate() {
                if entity
                    .set_item_slot(host, tx, (GHOST_INPUT + cell) as u32, stack)
                    .is_err()
                {
                    return Ok(false);
                }
            }
            entity
                .set_item_slot(host, tx, GHOST_RESULT as u32, result)
                .map_err(|_| ())
        });
        if !matches!(written, Ok(true)) {
            return "No crafter there.".to_owned();
        }
    }
    format!("/rftoolsutility: slot {index} of the crafter at {pos:?} crafts {id}.")
}

/// `/rftoolsutility buffer`: put `count` of `item` in the crafter's buffer slot `slot` (0 clears
/// it), or in the matter beamer's one material slot. The harness's stand-in for a hopper; a slot
/// outside the machine's own range is refused.
fn set_slot(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    slot: i32,
    item: &str,
    count: i32,
) -> String {
    let (entity, buffers, machine) = if let Some((entity, _tier)) = crafter_at(host, level, pos) {
        (entity, BUFFER_IN..BUFFER_OUT + BUFFER_OUT_SLOTS, "crafter")
    } else if let Some(entity) = machine_at(&*host, level, pos, BEAMER) {
        (entity, BEAMER_SLOT..BEAMER_SLOT + 1, "matter beamer")
    } else if let Some(entity) = machine_at(&*host, level, pos, ENV_CONTROLLER) {
        (
            entity,
            0..ENVIRONMENTAL_SLOTS_RUNTIME,
            "environmental controller",
        )
    } else {
        return "No machine there.".to_owned();
    };
    let slot = usize::try_from(slot).unwrap_or(usize::MAX);
    if !buffers.contains(&slot) {
        return format!(
            "/rftoolsutility: slot {slot} is not one of the {machine}'s slots ({}..{}).",
            buffers.start, buffers.end
        );
    }
    let stack = if count <= 0 {
        None
    } else {
        let Some(key) = Identifier::parse(item)
            .ok()
            .and_then(|id| host.item_key(&id))
        else {
            return format!("/rftoolsutility: the game does not know {item}.");
        };
        let limit = host.max_stack_size(key).unwrap_or(64);
        let count = u32::try_from(count).unwrap_or(u32::MAX).min(limit);
        ItemStack::new(key, count)
    };
    let written = host.transaction(|host, tx| -> Result<bool, ()> {
        entity
            .set_item_slot(host, tx, slot as u32, stack)
            .map_err(|_| ())
    });
    match written {
        Ok(true) => format!(
            "/rftoolsutility: the {machine} at {pos:?} slot {slot} holds {}.",
            match count {
                0 => "nothing".to_owned(),
                count => format!("{item} x{count}"),
            }
        ),
        _ => "No machine there.".to_owned(),
    }
}

/// `/rftoolsutility energy`: set a machine's buffer, clamped to its own capacity. The crafter,
/// the spawner and the matter beamer all keep their FE in the engine's `energy` int, so one
/// command serves them.
fn set_energy(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], amount: i32) -> String {
    let (entity, capacity, name) = if let Some((entity, _tier)) = crafter_at(&*host, level, pos) {
        (entity, CRAFTER_CAPACITY, "crafter")
    } else if let Some(entity) = machine_at(&*host, level, pos, SPAWNER) {
        (entity, SPAWNER_CAPACITY, "spawner")
    } else if let Some(entity) = machine_at(&*host, level, pos, BEAMER) {
        (entity, BEAMER_CAPACITY, "matter beamer")
    } else if let Some(entity) = transmitter_at(&*host, level, pos) {
        (entity, TRANSMITTER_CAPACITY, "matter transmitter")
    } else if let Some(entity) = machine_at(&*host, level, pos, RECEIVER) {
        (entity, RECEIVER_CAPACITY, "matter receiver")
    } else if let Some(entity) = machine_at(&*host, level, pos, DIALER) {
        (entity, DIALER_CAPACITY, "dialing device")
    } else if let Some(entity) = machine_at(&*host, level, pos, ENV_CONTROLLER) {
        (entity, ENVIRONMENTAL_CAPACITY, "environmental controller")
    } else if let Some(entity) = machine_at(&*host, level, pos, SCREEN_CONTROLLER) {
        (entity, CONTROLLER_CAPACITY, "screen controller")
    } else {
        return "No machine there.".to_owned();
    };
    let Some(mut data) = entity.data(&*host) else {
        return "No machine there.".to_owned();
    };
    let amount = amount.clamp(0, capacity);
    write_int(&mut data, KEY_ENERGY, amount);
    if entity.replace_data(host, data).is_err() {
        return "No machine there.".to_owned();
    }
    format!("/rftoolsutility: the {name} at {pos:?} holds {amount}/{capacity} FE.")
}

/// `/rftoolsutility mob`: set the mob the spawner spawns (`SpawnerData.mob`), from the recipe
/// table. The recipe is the machine's own data, so the id it does not name is refused, and the
/// recipe's `power` and matter amounts are kept beside the mob (upstream's `MobData`, read once
/// per table load). A **new** mob clears the matter stores, as upstream's `testSyringe` does
/// ("if the previously seen mob differs, `clearMatter()`"), so a zombie's matter cannot pay for
/// a blaze.
fn set_mob(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], mob: &str) -> String {
    let Some(entity) = machine_at(&*host, level, pos, SPAWNER) else {
        return "No spawner there.".to_owned();
    };
    let recipes = spawner_recipes(&*host);
    let Some(recipe) = recipe_for(&recipes, mob) else {
        return format!(
            "/rftoolsutility: no spawner recipe for {mob} ({} recipes are loaded).",
            recipes.len()
        );
    };
    let Some(mut data) = entity.data(&*host) else {
        return "No spawner there.".to_owned();
    };
    let held = read_matter(&data, KEY_MATTER).unwrap_or([0.0; 3]);
    let matter =
        matter_after_mob_change(read_text(&data, KEY_MOB).as_deref(), &recipe.entity, held);
    write_text(&mut data, KEY_MOB, &recipe.entity);
    write_int(&mut data, KEY_COST, recipe.power);
    write_matter(&mut data, KEY_NEEDS, recipe.matter);
    write_matter(&mut data, KEY_MATTER, matter);
    if entity.replace_data(host, data).is_err() {
        return "No spawner there.".to_owned();
    }
    format!(
        "/rftoolsutility: the spawner at {pos:?} spawns {} for {} FE.",
        recipe.entity, recipe.power
    )
}

/// The matter a spawner keeps when its mob is set to `mob` (`SpawnerTileEntity.testSyringe`:
/// the stores survive a re-set of the same mob and are cleared by a different one).
fn matter_after_mob_change(previous: Option<&str>, mob: &str, held: [f32; 3]) -> [f32; 3] {
    if previous == Some(mob) {
        held
    } else {
        [0.0; 3]
    }
}

/// The stores after a beamer's send, one [`add_matter`] per type: the pure half of
/// `/rftoolsutility matter`.
fn matter_after_send(held: [f32; 3], amounts: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|index| add_matter(held[index], amounts[index]))
}

/// `/rftoolsutility matter`: what a matter beamer's successful send does
/// (`SpawnerTileEntity.addMatter`) — add each amount to its own store, capped at
/// `maxMatterStorage`. A negative amount drains a store, so the harness can empty one between
/// phases; a player never types this (the beamer is the mod's own path, and its block is a later
/// slice).
fn feed_matter(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    amounts: [f32; 3],
) -> String {
    let Some(entity) = machine_at(&*host, level, pos, SPAWNER) else {
        return "No spawner there.".to_owned();
    };
    let Some(mut data) = entity.data(&*host) else {
        return "No spawner there.".to_owned();
    };
    let held = read_matter(&data, KEY_MATTER).unwrap_or([0.0; 3]);
    let matter = matter_after_send(held, amounts);
    write_matter(&mut data, KEY_MATTER, matter);
    if entity.replace_data(host, data).is_err() {
        return "No spawner there.".to_owned();
    }
    format!(
        "/rftoolsutility: the spawner at {pos:?} holds matter {}, {}, {} (of {MATTER_STORAGE} each).",
        matter[0], matter[1], matter[2]
    )
}

/// `/rftoolsutility setting`: the crafter's speed, craft mode or keep mode.
fn set_setting(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    key: &str,
    value: &str,
) -> String {
    let Some((entity, _tier)) = crafter_at(host, level, pos) else {
        return "No crafter there.".to_owned();
    };
    let setting = match key.to_ascii_lowercase().as_str() {
        "speed" => Speed::parse(value).map(Setting::Speed),
        "mode" => CraftMode::parse(value).map(Setting::Mode),
        "keep" => match value.to_ascii_lowercase().as_str() {
            "all" => Some(Setting::Keep(false)),
            "keep" => Some(Setting::Keep(true)),
            _ => None,
        },
        _ => None,
    };
    let Some(setting) = setting else {
        return "/rftoolsutility: settings are speed slow|fast, mode ext|int, keep all|keep."
            .to_owned();
    };
    let Some(mut data) = entity.data(&*host) else {
        return "No crafter there.".to_owned();
    };
    match setting {
        Setting::Speed(speed) => write_text(&mut data, KEY_SPEED, speed.name()),
        Setting::Mode(mode) => write_text(&mut data, KEY_MODE, mode.name()),
        Setting::Keep(keep) => write_text(&mut data, KEY_KEEP, if keep { "Keep" } else { "All" }),
    }
    if entity.replace_data(host, data).is_err() {
        return "No crafter there.".to_owned();
    }
    format!("/rftoolsutility: the crafter at {pos:?} sets {key} to {value}.")
}

/// `/rftoolsutility tank <pos> <fluid> <mb>`'s write: the tank it leaves, clamped to the capacity
/// and empty for a non-positive amount (the command replaces, it does not merge).
fn command_tank(fluid: &str, mb: i32) -> Tank {
    let amount = mb.clamp(0, CAPACITY);
    if amount == 0 {
        Tank::new()
    } else {
        Tank {
            fluid: Some(fluid.to_owned()),
            amount,
        }
    }
}

/// The hand of the command's player, as `item x count` (`Game.held` in the retired bundle).
fn held_of(host: &mut dyn ServerHost, source: &CommandSource) -> Option<(String, u32)> {
    let CommandSource::Player { player, .. } = *source else {
        return None;
    };
    let stack = host
        .living(player.entity())?
        .hand_item(&*host, Hand::Main)?;
    Some((stack.item().id(&*host), stack.count()))
}

/// The command's success feedback, routed to its originating source (the swapped-in player, the
/// console, a command block).
fn feedback(host: &mut dyn ServerHost, line: &str) {
    let _ = host.commands().feedback(Text::literal(line));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn water(amount: i32) -> Tank {
        Tank {
            fluid: Some("minecraft:water".to_owned()),
            amount,
        }
    }

    #[test]
    fn the_engine_s_saved_tank_reads_back() {
        let nbt = Tag::compound([(
            "fluids",
            Tag::List(vec![Tag::compound([
                ("Fluid", Tag::String("minecraft:water".into())),
                ("Amount", Tag::Int(1_000)),
            ])]),
        )]);
        let Tag::Compound(nbt) = nbt else {
            unreachable!("the fixture is a compound")
        };
        assert_eq!(tank_of(&nbt), water(runtime::BUCKET));
    }

    #[test]
    fn an_empty_or_odd_compound_is_an_empty_tank() {
        assert_eq!(tank_of(&Compound::new()), Tank::new());
        let empty = Tag::compound([(
            "fluids",
            Tag::List(vec![Tag::compound([
                ("Fluid", Tag::String("minecraft:empty".into())),
                ("Amount", Tag::Int(0)),
            ])]),
        )]);
        let Tag::Compound(empty) = empty else {
            unreachable!("the fixture is a compound")
        };
        assert_eq!(tank_of(&empty), Tank::new());
        let odd = Tag::compound([("fluids", Tag::Int(3))]);
        let Tag::Compound(odd) = odd else {
            unreachable!("the fixture is a compound")
        };
        assert_eq!(tank_of(&odd), Tank::new());
    }

    #[test]
    fn a_written_tank_reads_back() {
        for tank in [Tank::new(), water(runtime::BUCKET), water(CAPACITY)] {
            let mut nbt = Compound::new();
            write_tank(&mut nbt, &tank);
            assert_eq!(tank_of(&nbt), tank);
        }
    }

    #[test]
    fn the_readout_is_the_line_the_harness_parses() {
        assert_eq!(
            readout(
                [200, 101, 0],
                &water(runtime::BUCKET),
                Some(("minecraft:bucket".to_owned(), 1)),
                264,
                Some("1"),
            ),
            "Tank at [200, 101, 0]: minecraft:water 1000/32000 mB (level 1), \
             held minecraft:bucket x1, t=264 nonce=1"
        );
        assert_eq!(
            readout([1, 2, 3], &Tank::new(), None, 7, None),
            "Tank at [1, 2, 3]: empty 0/32000 mB (level 0), held empty, t=7"
        );
    }

    #[test]
    fn a_non_container_is_not_the_tank_s_click() {
        assert_eq!(
            bucket_click("minecraft:stone", &Tank::new()),
            Click::NotYours
        );
        assert_eq!(
            bucket_click("minecraft:water_bucket", &water(CAPACITY)),
            Click::Refused
        );
        assert_eq!(
            bucket_click("minecraft:bucket", &Tank::new()),
            Click::Refused
        );
    }

    #[test]
    fn a_bucket_that_moves_names_the_container_the_hand_gets() {
        assert_eq!(
            bucket_click("minecraft:water_bucket", &Tank::new()),
            Click::Fill {
                fluid: "minecraft:water",
                result: "minecraft:bucket"
            }
        );
        assert_eq!(
            bucket_click("minecraft:bucket", &water(runtime::BUCKET)),
            Click::Drain {
                result: "minecraft:water_bucket"
            }
        );
    }

    #[test]
    fn the_carried_payload_is_the_vanilla_block_entity_data() {
        let mut nbt = Compound::new();
        write_tank(&mut nbt, &water(5_000));
        let patch = entity_patch(&nbt, TANK_TYPE_ID);
        let Some(Tag::Compound(payload)) = tag(&patch, BLOCK_ENTITY_DATA) else {
            panic!("the patch has no {BLOCK_ENTITY_DATA}");
        };
        assert_eq!(
            tag(payload, "id"),
            Some(&Tag::String(TANK_TYPE_ID.into())),
            "vanilla's TypedEntityData needs the type id"
        );
        assert_eq!(
            tank_of(payload),
            water(5_000),
            "the tank's own saved shape travels unchanged"
        );
    }

    #[test]
    fn the_tank_command_replaces_and_clamps() {
        assert_eq!(
            command_tank("minecraft:water", 40_000),
            water(CAPACITY),
            "a request above the capacity is clamped, not refused"
        );
        assert_eq!(
            command_tank("minecraft:lava", 1_000),
            Tank {
                fluid: Some("minecraft:lava".to_owned()),
                amount: 1_000,
            }
        );
        assert_eq!(command_tank("minecraft:water", 0), Tank::new());
        assert_eq!(command_tank("minecraft:water", -5), Tank::new());
    }

    #[test]
    fn an_empty_tank_has_nothing_to_carry() {
        let mut nbt = Compound::new();
        write_tank(&mut nbt, &Tank::new());
        assert_eq!(carried(&tank_of(&nbt)), None);
        assert_eq!(carried(&tank_of(&Compound::new())), None);
    }

    #[test]
    fn the_level_a_tick_mirrors_covers_every_value() {
        let levels: Vec<String> = [0, 1, 3_999, 4_000, CAPACITY]
            .iter()
            .map(|amount| fill_level(*amount).to_string())
            .collect();
        assert_eq!(levels, vec!["0", "1", "1", "2", "8"]);
    }

    // -- the crafter's glue (slice 3) ------------------------------------------

    #[test]
    fn the_taught_recipes_round_trip() {
        let taught = vec![
            Taught {
                id: "minecraft:oak_planks".to_owned(),
                cells: std::array::from_fn(|cell| {
                    if cell == 0 {
                        vec!["minecraft:oak_log".to_owned()]
                    } else {
                        Vec::new()
                    }
                }),
            },
            Taught {
                id: "minecraft:crafting_table".to_owned(),
                cells: std::array::from_fn(|cell| {
                    if cell < 4 {
                        vec![
                            "minecraft:oak_planks".to_owned(),
                            "minecraft:spruce_planks".to_owned(),
                        ]
                    } else {
                        Vec::new()
                    }
                }),
            },
        ];
        let mut nbt = Compound::new();
        write_taught(&mut nbt, &taught);
        let back = read_taught(&nbt);
        assert_eq!(back.len(), 2);
        assert_eq!(back[0].id, "minecraft:oak_planks");
        assert_eq!(back[0].cells[0], vec!["minecraft:oak_log"]);
        assert!(back[0].cells[1].is_empty());
        assert_eq!(back[1].cells[3].len(), 2, "a tag's ids survive the trip");
        assert_eq!(read_taught(&Compound::new()).len(), 0);
    }

    fn crafting_recipe(pattern: Option<&[&str]>, ingredients: &[&[&str]]) -> mod_api::Recipe {
        let json = match pattern {
            Some(rows) => mod_api::serde_json::json!({ "pattern": rows }),
            None => mod_api::serde_json::json!({}),
        };
        let mut recipe = mod_api::Recipe::new("test:recipe", "minecraft:crafting", json.into());
        recipe.ingredients = ingredients
            .iter()
            .map(|items| mod_api::Ingredient::of(items.iter().map(|id| (*id).to_owned()).collect()))
            .collect();
        recipe
    }

    #[test]
    fn a_shaped_recipe_maps_its_pattern_onto_the_grid() {
        let planks: &[&str] = &["minecraft:oak_planks"];
        let recipe = crafting_recipe(
            Some(&["X X", " X ", "X X"]),
            &[planks, planks, planks, planks, planks],
        );
        let cells = recipe_cells(&recipe).expect("a pattern maps cell by cell");
        assert_eq!(cells[0], vec!["minecraft:oak_planks"]);
        assert_eq!(cells[1], Vec::<String>::new(), "a space is an empty cell");
        assert_eq!(cells[2], vec!["minecraft:oak_planks"]);
        assert_eq!(cells[4], vec!["minecraft:oak_planks"]);
        assert_eq!(cells[6], vec!["minecraft:oak_planks"]);
        assert_eq!(cells[8], vec!["minecraft:oak_planks"]);
        assert_eq!(cells.iter().filter(|cell| cell.is_empty()).count(), 4);
    }

    #[test]
    fn a_shapeless_recipe_takes_its_ingredients_in_order() {
        let recipe = crafting_recipe(None, &[&["minecraft:oak_log"], &["minecraft:oak_log"]]);
        let cells = recipe_cells(&recipe).expect("a shapeless recipe fills its cells");
        assert_eq!(cells[0], vec!["minecraft:oak_log"]);
        assert_eq!(cells[1], vec!["minecraft:oak_log"]);
        assert!(cells[2..].iter().all(Vec::is_empty));
    }

    #[test]
    fn the_ghost_grid_shows_one_item_per_filled_cell() {
        let mut cells: [Vec<String>; 9] = std::array::from_fn(|_| Vec::new());
        cells[0] = vec![
            "minecraft:oak_planks".to_owned(),
            "minecraft:birch_planks".to_owned(),
        ];
        cells[4] = vec!["minecraft:stick".to_owned()];
        let grid = ghost_grid(&cells);
        assert_eq!(
            grid[0],
            Some("minecraft:oak_planks"),
            "the first candidate is shown"
        );
        assert_eq!(grid[4], Some("minecraft:stick"));
        assert_eq!(grid[1], None, "an empty cell stays empty");
        assert_eq!(
            grid.iter().filter(|cell| cell.is_some()).count(),
            2,
            "only the pattern's own cells are written"
        );
    }

    #[test]
    fn an_ingredient_with_no_named_items_cannot_be_taught() {
        let empty = mod_api::Ingredient::of(Vec::new());
        assert_eq!(accepted(&empty), None);
        let mut sorted = mod_api::Ingredient::of(vec![
            "minecraft:spruce_planks".to_owned(),
            "minecraft:birch_planks".to_owned(),
        ]);
        sorted.order = vec![
            "minecraft:spruce_planks".to_owned(),
            "minecraft:birch_planks".to_owned(),
        ];
        assert_eq!(
            accepted(&sorted),
            Some(vec![
                "minecraft:birch_planks".to_owned(),
                "minecraft:spruce_planks".to_owned()
            ]),
            "the ids are sorted so a saved grid reads back the same"
        );
    }

    #[test]
    fn the_crafter_container_keeps_the_ghost_slots_out_of_automation() {
        let container = crafter_container();
        assert_eq!(container.slots, CRAFTER_SLOTS);
        assert!(container.menu.is_none(), "this slice opens no menu");
        assert_eq!(container.inputs.first(), Some(&BUFFER_IN));
        assert_eq!(container.inputs.len(), BUFFER_IN_SLOTS);
        assert_eq!(container.outputs.first(), Some(&BUFFER_OUT));
        assert_eq!(container.outputs.len(), BUFFER_OUT_SLOTS);
        let reachable: Vec<usize> = container
            .inputs
            .iter()
            .chain(&container.outputs)
            .copied()
            .collect();
        assert!(
            container.faces.iter().all(|face| *face == reachable),
            "every face reaches the buffer slots and nothing else"
        );
        assert!(
            !reachable.contains(&GHOST_RESULT) && !reachable.contains(&GHOST_INPUT),
            "hoppers never reach the ghost grid"
        );
        assert_eq!(
            container.slots - 1,
            BUFFER_OUT + BUFFER_OUT_SLOTS,
            "the last slot is the filter module slot"
        );
    }

    #[test]
    fn a_slot_past_the_tiers_count_is_refused_with_that_count() {
        assert_eq!(recipe_slot(CrafterTier::Tier1, 1), Ok(()));
        assert_eq!(
            recipe_slot(CrafterTier::Tier1, 2).unwrap_err(),
            "/rftoolsutility: this crafter has 2 recipe slots."
        );
        assert_eq!(recipe_slot(CrafterTier::Tier2, 3), Ok(()));
        assert_eq!(
            recipe_slot(CrafterTier::Tier2, 4).unwrap_err(),
            "/rftoolsutility: this crafter has 4 recipe slots."
        );
        assert_eq!(recipe_slot(CrafterTier::Tier3, 7), Ok(()));
        assert_eq!(
            recipe_slot(CrafterTier::Tier3, 8).unwrap_err(),
            "/rftoolsutility: this crafter has 8 recipe slots."
        );
        assert_eq!(
            recipe_slot(CrafterTier::Tier3, usize::MAX).unwrap_err(),
            "/rftoolsutility: this crafter has 8 recipe slots.",
            "a negative slot parses to usize::MAX and is refused, not a panic"
        );
    }

    // -- the spawner's glue (slice 4) ------------------------------------------

    /// The jar's `minecraft_zombie.json`, as the engine hands it to the decoder (type removed
    /// by the caller, item1's object in 1.21.1's single form and item2's in its list form).
    fn zombie_recipe() -> mod_api::serde_json::Value {
        mod_api::serde_json::json!({
            "entity": "minecraft:zombie",
            "id": "rftoolsutility:minecraft_zombie",
            "item1": { "amount": 0.1, "object": { "item": "minecraft:rotten_flesh" } },
            "item2": { "amount": 0.2, "object": [
                { "item": "minecraft:dirt" },
                { "item": "minecraft:gravel" },
                { "item": "minecraft:sand" }
            ] },
            "item3": { "amount": 20.0, "object": [] },
            "power": 800
        })
    }

    #[test]
    fn a_spawner_file_reads_its_entity_power_and_matter() {
        let value = spawner_recipe(&zombie_recipe()).expect("the jar's own recipe reads");
        assert_eq!(value.entity, "minecraft:zombie");
        assert_eq!(value.power, 800);
        assert_eq!(value.matter, [0.1, 0.2, 20.0]);
        assert_eq!(
            value.recipe(),
            MobRecipe {
                entity: "minecraft:zombie".to_owned(),
                power: 800,
                matter: [0.1, 0.2, 20.0],
                objects: [
                    vec![MatterSource::Material("minecraft:rotten_flesh".to_owned())],
                    vec![
                        MatterSource::Material("minecraft:dirt".to_owned()),
                        MatterSource::Material("minecraft:gravel".to_owned()),
                        MatterSource::Material("minecraft:sand".to_owned()),
                    ],
                    Vec::new(),
                ],
            }
        );
        // A file the engine has already stripped of its type reads the same as one naming the
        // kind, which is how it arrives (the fixture above is the stripped form).
        let mut typed = zombie_recipe();
        typed["type"] = mod_api::serde_json::json!("rftoolsutility:spawner");
        assert_eq!(spawner_recipe(&typed), Ok(value));
    }

    #[test]
    fn a_spawner_file_without_an_entity_or_power_is_refused() {
        let mut no_entity = zombie_recipe();
        no_entity["entity"] = mod_api::serde_json::json!(null);
        assert_eq!(
            spawner_recipe(&no_entity),
            Err("a spawner recipe needs an entity".to_owned())
        );
        let mut empty = zombie_recipe();
        empty["entity"] = mod_api::serde_json::json!("");
        assert!(spawner_recipe(&empty).is_err());
        let mut no_power = zombie_recipe();
        no_power.as_object_mut().expect("an object").remove("power");
        assert_eq!(
            spawner_recipe(&no_power),
            Err("a spawner recipe needs a power".to_owned())
        );
        let mut other = zombie_recipe();
        other["type"] = mod_api::serde_json::json!("minecraft:crafting_shaped");
        assert!(
            spawner_recipe(&other).is_err(),
            "a file of another type is not this kind's recipe"
        );
    }

    #[test]
    fn a_spawner_value_writes_back_as_the_recipe_it_came_from() {
        let value = spawner_recipe(&zombie_recipe()).expect("the jar's own recipe reads");
        let written = write_spawner(&value);
        let back: mod_api::serde_json::Value =
            mod_api::serde_json::from_str(&written).expect("the write is JSON");
        assert_eq!(
            spawner_recipe(&back),
            Ok(value),
            "the client's copy decodes to the same rules"
        );
    }

    #[test]
    fn the_matter_amounts_round_trip() {
        let mut nbt = Compound::new();
        write_matter(&mut nbt, KEY_NEEDS, [0.1, 0.5, 30.0]);
        assert_eq!(read_matter(&nbt, KEY_NEEDS), Some([0.1, 0.5, 30.0]));
        assert_eq!(read_matter(&nbt, "nothing"), None);
        let mut short = Compound::new();
        put(
            &mut short,
            KEY_NEEDS,
            Tag::List(vec![Tag::Int(1), Tag::Float(2.0f32.to_bits())]),
        );
        assert_eq!(
            read_matter(&short, KEY_NEEDS),
            None,
            "an amount that is not a float is not a recipe's matter"
        );
    }

    #[test]
    fn the_mob_readout_is_the_line_the_harness_parses() {
        let mut nbt = Compound::new();
        write_text(&mut nbt, KEY_MOB, "minecraft:zombie");
        write_int(&mut nbt, KEY_COST, 800);
        write_matter(&mut nbt, KEY_NEEDS, [0.1, 0.2, 20.0]);
        write_matter(&mut nbt, KEY_MATTER, [0.5, 0.5, 0.5]);
        write_int(&mut nbt, KEY_ENERGY, 800);
        write_int(&mut nbt, KEY_SPAWNED, 1);
        assert_eq!(
            spawner_readout([202, 101, 3], &nbt, Some("7")),
            "Spawner at [202, 101, 3]: energy=800/200000 mob=minecraft:zombie cost=800 \
             needs=0.1,0.2,20 matter=0.5,0.5,0.5 spawned=1 nonce=7"
        );
        assert_eq!(
            spawner_readout([1, 2, 3], &Compound::new(), None),
            "Spawner at [1, 2, 3]: energy=0/200000 mob=none cost=- needs=- matter=0,0,0 spawned=0",
            "a fresh spawner knows no mob and no cost, and its stores are empty"
        );
    }

    #[test]
    fn a_new_mob_clears_the_matter_the_previous_one_was_fed() {
        assert_eq!(
            matter_after_mob_change(
                Some("minecraft:zombie"),
                "minecraft:zombie",
                [0.1, 0.2, 20.0]
            ),
            [0.1, 0.2, 20.0],
            "setting the mob it already holds keeps its stores"
        );
        assert_eq!(
            matter_after_mob_change(
                Some("minecraft:zombie"),
                "minecraft:blaze",
                [0.1, 0.2, 20.0]
            ),
            [0.0, 0.0, 0.0],
            "a different mob must not inherit the previous mob's matter"
        );
        assert_eq!(
            matter_after_mob_change(None, "minecraft:zombie", [9.0, 9.0, 9.0]),
            [0.0, 0.0, 0.0],
            "a machine that knew no mob starts empty"
        );
    }

    #[test]
    fn a_beamer_send_adds_to_each_store_and_caps_it() {
        assert_eq!(
            matter_after_send([0.0, 0.0, 0.0], [0.1, 0.2, 20.0]),
            [0.1, 0.2, 20.0],
            "the recipe's own amounts land one per store"
        );
        assert_eq!(
            matter_after_send([0.1, 0.2, 20.0], [0.5, 0.3, 1.0]),
            [0.6, 0.5, 21.0],
            "each store takes its own amount, not the first one"
        );
        assert_eq!(
            matter_after_send([6_300.0, 6_300.0, 6_300.0], [200.0, 200.0, 200.0]),
            [6_400.0, 6_400.0, 6_400.0],
            "maxMatterStorage caps every store"
        );
        assert_eq!(
            matter_after_send([1.0, 1.0, 1.0], [-1.0, -1.0, -1.0]),
            [0.0, 0.0, 0.0],
            "a negative send drains a store, and no further"
        );
    }

    #[test]
    fn a_spawner_takes_energy_on_every_face_and_gives_none_out() {
        let buffer = spawner_energy();
        assert_eq!(buffer.capacity, SPAWNER_CAPACITY);
        assert_eq!(buffer.max_insert, SPAWNER_RECEIVE);
        assert_eq!(buffer.max_extract, 0, "upstream's spawner only consumes");
        assert!(buffer.insert_faces.iter().all(|face| *face));
        assert!(buffer.extract_faces.iter().all(|face| !*face));
    }

    // -- slice 43: the syringe's component and readout ---------------------------

    #[test]
    fn a_syringe_round_trips_through_its_component_compound() {
        let filled = SyringeData {
            mob: Some("minecraft:cow".to_owned()),
            level: runtime::MAX_MOB_INJECTIONS,
        };
        assert_eq!(syringe_of(&syringe_body(&filled)), filled);
        // The create-default (null mob, -1) writes no mob key, as upstream's codec does.
        let mut fresh_body = Compound::new();
        write_int(&mut fresh_body, KEY_SYRINGE_LEVEL, -1);
        assert_eq!(syringe_body(&SyringeData::default()), fresh_body);
        assert_eq!(syringe_of(&fresh_body), SyringeData::default());
        // A body with a mob but no level is the -1 default at that mob.
        let mut half = Compound::new();
        write_text(&mut half, KEY_SYRINGE_MOB, "minecraft:witch");
        assert_eq!(
            syringe_of(&half),
            SyringeData {
                mob: Some("minecraft:witch".to_owned()),
                level: -1,
            }
        );
        assert_eq!(
            syringe_readout(Some(&filled), Some("7")),
            "/rftoolsutility: syringe mob=minecraft:cow level=10 percent=100 nonce=7"
        );
        assert_eq!(
            syringe_readout(None, None),
            "/rftoolsutility: syringe mob=none level=0 percent=0",
            "an absent component is the fresh syringe"
        );
    }

    // -- slice 44: the probe's component and readout ----------------------------

    #[test]
    fn a_probe_round_trips_through_its_component_compound() {
        let probed = ProbeData {
            destination: Some(Destination {
                dimension: "minecraft:the_end".to_owned(),
                pos: [203, 101, 12],
            }),
            status: Some(AnalyzerStatus::Ok),
        };
        assert_eq!(probe_of(&probe_body(&probed)), probed);
        // The fresh probe writes an empty body and reads back fresh.
        assert_eq!(probe_body(&ProbeData::default()), Compound::new());
        assert_eq!(probe_of(&Compound::new()), ProbeData::default());
        // A warn snapshot round-trips its readiness verbatim.
        let warned = ProbeData {
            status: Some(AnalyzerStatus::Warn),
            ..probed.clone()
        };
        assert_eq!(probe_of(&probe_body(&warned)), warned);
        assert_eq!(
            probe_readout(Some(&probed), Some("3")),
            "/rftoolsutility: probe dest=minecraft:the_end@[203, 101, 12] status=ok nonce=3"
        );
        assert_eq!(
            probe_readout(None, None),
            "/rftoolsutility: probe dest=none status=none",
            "an absent component is the fresh probe"
        );
    }

    #[test]
    fn the_force_teleport_readout_is_the_line_the_harness_parses() {
        assert_eq!(
            probe_teleport_readout(
                "fired dim=minecraft:the_end target=[203.5, 102.0, 12.5]",
                Some("7"),
            ),
            "/rftoolsutility: probe-teleport fired dim=minecraft:the_end \
             target=[203.5, 102.0, 12.5] nonce=7"
        );
        assert_eq!(
            probe_teleport_readout("inert reason=not-ready", None),
            "/rftoolsutility: probe-teleport inert reason=not-ready",
            "an inert trigger names its reason and moves nobody"
        );
    }

    #[test]
    fn a_tablet_link_round_trips_through_its_component() {
        let link = TabletLink {
            dimension: "minecraft:the_end".to_owned(),
            pos: [203, 101, 16],
        };
        assert_eq!(
            tablet_link_of_body(&tablet_link_body(Some(&link))),
            Some(link.clone()),
            "the reference round-trips its compound body"
        );
        assert_eq!(
            tablet_link_of_body(&tablet_link_body(None)),
            None,
            "an empty body is unlinked"
        );
        assert_eq!(
            tablet_readout(Some(&link_of(203, 101, 16)), Some("HelloScreen"), Some("3")),
            "/rftoolsutility: tablet screen=minecraft:the_end@[203, 101, 16] \
             line=HelloScreen nonce=3"
        );
        assert_eq!(
            tablet_readout(None, None, None),
            "/rftoolsutility: tablet screen=none"
        );
    }

    fn link_of(x: i32, y: i32, z: i32) -> TabletLink {
        TabletLink {
            dimension: "minecraft:the_end".to_owned(),
            pos: [x, y, z],
        }
    }

    #[test]
    fn a_screen_module_round_trips_through_its_saved_compound() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_module(&mut modules, 2, "text", "HelloScreen"),
            Ok(())
        );
        let mut data = Compound::new();
        write_screen_modules(&mut data, &modules);
        assert_eq!(screen_modules_of(&data), modules);
        let empty_channels = RedstoneChannels::default();
        assert_eq!(
            screen_readout(
                [203, 101, 8],
                &modules,
                &empty_channels,
                None,
                |_| None,
                &[],
                &[],
                true,
                None,
                Some("5")
            ),
            "/rftoolsutility: screen at [203, 101, 8]: modules=1 powered=true \
             [2]=text:\"HelloScreen\" color=ffffff align=left large=false nonce=5"
        );
        assert_eq!(
            screen_readout(
                [203, 101, 8],
                &vec![None; SCREEN_MODULE_SLOTS],
                &empty_channels,
                None,
                |_| None,
                &[],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 8]: modules=0 powered=false"
        );
        // A forwarded hit round-trips and reads back on the screen line.
        let hit = HitRecord {
            from: [203, 101, 18],
            face: [-1, 0, 0],
            count: 2,
        };
        let mut hit_data = Compound::new();
        write_screen_lasthit(&mut hit_data, &hit);
        assert_eq!(screen_lasthit_of(&hit_data), Some(hit));
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &empty_channels,
                None,
                |_| None,
                &[],
                &[],
                true,
                Some(&hit),
                Some("6")
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=true \
             [2]=text:\"HelloScreen\" color=ffffff align=left large=false \
             lasthit=[203, 101, 18]@[-1, 0, 0] count=2 nonce=6"
        );
        assert_eq!(
            hitblock_readout([203, 101, 18], [0, 0, -2], 2, Some("7")),
            "/rftoolsutility: hitblock at [203, 101, 18]: dx=0 dy=0 dz=-2 hits=2 nonce=7"
        );
    }

    #[test]
    fn a_redstone_module_round_trips_and_reads_its_channel_value() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(screen_set_redstone(&mut modules, 1, 5, true), Ok(()));
        let mut data = Compound::new();
        write_screen_modules(&mut data, &modules);
        assert_eq!(screen_modules_of(&data), modules);

        let mut channels = RedstoneChannels::default();
        channels.set_value(5, 9);
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &channels,
                None,
                |_| None,
                &[],
                &[],
                true,
                None,
                Some("7")
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=true \
             [1]=redstone:channel=5 value=9 analog=true text=9 nonce=7"
        );
        // An unknown channel reads as a fresh 0 channel, as upstream's
        // getOrCreateChannel does.
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [1]=redstone:channel=5 value=0 analog=true text=0"
        );
    }

    #[test]
    fn a_redstone_monitor_round_trips_and_reads_the_resolved_signal() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_redstone_monitor(&mut modules, 4, [203, 101, 10], ModuleSide::West, false),
            Ok(())
        );
        let mut data = Compound::new();
        write_screen_modules(&mut data, &modules);
        assert_eq!(screen_modules_of(&data), modules);
        // The resolved signal rides the first cell of the shared per-slot pair.
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[(4, [15, 0])],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [4]=redstone:channel=-1 target=203,101,10 side=west active=true value=15 \
             analog=false text=on"
        );
        // An inactive module (a target past 64 blocks) ignores the list.
        assert_eq!(
            screen_set_redstone_monitor(&mut modules, 5, [203, 101, 90], ModuleSide::West, false),
            Ok(())
        );
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[(4, [15, 0]), (5, [15, 0])],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=2 powered=false \
             [4]=redstone:channel=-1 target=203,101,10 side=west active=true value=15 \
             analog=false text=on [5]=redstone:channel=-1 target=203,101,90 side=west \
             active=false value=0 analog=false text=off"
        );
    }

    #[test]
    fn a_clock_module_round_trips_and_reads_the_level_time() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(screen_set_module(&mut modules, 4, "clock", "Noon"), Ok(()));
        let mut data = Compound::new();
        write_screen_modules(&mut data, &modules);
        assert_eq!(screen_modules_of(&data), modules);
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                Some(6_000),
                |_| None,
                &[],
                &[],
                true,
                None,
                Some("8")
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=true \
             [4]=clock:\"Noon\" time=12:00 text=\"Noon 12:00\" large=false nonce=8"
        );
        // A screen read with no level time still names the module but claims
        // no time.
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [4]=clock:\"Noon\" time=none text=\"none\" large=false"
        );
    }

    #[test]
    fn a_counter_module_round_trips_and_reads_the_counter_count() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_counter(&mut modules, 6, [204, 101, 16], "Count"),
            Ok(())
        );
        let mut data = Compound::new();
        write_screen_modules(&mut data, &modules);
        assert_eq!(screen_modules_of(&data), modules);
        let counter_at = |target: [i32; 3]| (target == [204, 101, 16]).then_some(2);
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                counter_at,
                &[],
                &[],
                false,
                None,
                Some("10")
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [6]=counter:\"Count\" target=204,101,16 active=true count=2 nonce=10"
        );
    }

    #[test]
    fn a_counter_module_reads_its_targets_count() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_counter(&mut modules, 6, [204, 101, 16], "Count"),
            Ok(())
        );
        let counter_at = |target: [i32; 3]| (target == [204, 101, 16]).then_some(2);
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                counter_at,
                &[],
                &[],
                true,
                None,
                Some("9")
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=true \
             [6]=counter:\"Count\" target=204,101,16 active=true count=2 nonce=9"
        );
    }

    #[test]
    fn a_counter_module_beyond_64_blocks_reads_inactive_and_zero() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_counter(&mut modules, 7, [269, 101, 16], "Far"),
            Ok(())
        );
        // The resolver still answers 2 for the far target: the range rule, not
        // the lookup, must zero the count.
        let counter_at = |_: [i32; 3]| Some(2);
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                counter_at,
                &[],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [7]=counter:\"Far\" target=269,101,16 active=false count=0"
        );
    }

    #[test]
    fn a_counter_module_with_no_target_reads_invalid() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        modules[0] = Some(ScreenModule {
            kind: ScreenModuleKind::Counter,
            line: "Orphan".to_owned(),
            ..ScreenModule::default()
        });
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_: [i32; 3]| Some(2),
                &[],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [0]=counter:\"Orphan\" target=none active=false count=invalid"
        );
    }

    #[test]
    fn a_counterplus_module_round_trips_and_reads_the_counters_count() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_counterplus(&mut modules, 0, [269, 101, 16], "Far"),
            Ok(())
        );
        let mut data = Compound::new();
        write_screen_modules(&mut data, &modules);
        assert_eq!(screen_modules_of(&data), modules);
        let counter_at = |target: [i32; 3]| (target == [269, 101, 16]).then_some(2);
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                counter_at,
                &[],
                &[],
                false,
                None,
                Some("11")
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [0]=counter:\"Far\" target=269,101,16 plus=true active=true count=2 nonce=11"
        );
    }

    #[test]
    fn a_counterplus_module_beyond_64_blocks_reads_active_and_the_count() {
        // The differential: the same 65-block target reads inactive for the
        // plain module and active for the plus one.
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_counter(&mut modules, 0, [269, 101, 16], "Far"),
            Ok(())
        );
        let counter_at = |_: [i32; 3]| Some(2);
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                counter_at,
                &[],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [0]=counter:\"Far\" target=269,101,16 active=false count=0"
        );
        assert_eq!(
            screen_set_counterplus(&mut modules, 0, [269, 101, 16], "Far"),
            Ok(())
        );
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                counter_at,
                &[],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [0]=counter:\"Far\" target=269,101,16 plus=true active=true count=2"
        );
    }

    #[test]
    fn a_counterplus_module_on_a_target_without_a_counter_reads_zero() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_counterplus(&mut modules, 0, [203, 101, 16], "NoCounter"),
            Ok(())
        );
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [0]=counter:\"NoCounter\" target=203,101,16 plus=true active=true count=0"
        );
    }

    #[test]
    fn an_energy_module_round_trips_and_reads_the_targets_energy() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_energy(&mut modules, 6, [200, 101, 16], "Power", ModuleSide::Up),
            Ok(())
        );
        let mut data = Compound::new();
        write_screen_modules(&mut data, &modules);
        assert_eq!(screen_modules_of(&data), modules);
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[(6, [5_000, 60_000])],
                &[],
                false,
                None,
                Some("11")
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [6]=energy:\"Power\" target=200,101,16 side=up active=true amount=5000 max=60000 \
             nonce=11"
        );
    }

    #[test]
    fn an_energy_module_beyond_64_blocks_reads_inactive_and_zero() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_energy(&mut modules, 7, [269, 101, 16], "Far", ModuleSide::Down),
            Ok(())
        );
        // The resolver still answers for the far target: the range rule, not
        // the lookup, must zero the amount.
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[(7, [5_000, 60_000])],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [7]=energy:\"Far\" target=269,101,16 side=down active=false amount=0 max=0"
        );
    }

    #[test]
    fn an_energy_module_with_no_target_reads_invalid() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        modules[0] = Some(ScreenModule {
            kind: ScreenModuleKind::Energy,
            line: "Orphan".to_owned(),
            ..ScreenModule::default()
        });
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[(0, [5_000, 60_000])],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [0]=energy:\"Orphan\" target=none active=false amount=invalid"
        );
    }

    #[test]
    fn an_energy_module_on_a_target_without_energy_reads_zero() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_energy(&mut modules, 8, [203, 101, 16], "NoPower", ModuleSide::Down),
            Ok(())
        );
        // No capability at the target: the resolver answers nothing, and the
        // client's null data renders 0.
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [8]=energy:\"NoPower\" target=203,101,16 side=down active=true amount=0 max=0"
        );
    }

    // Slice 59: the energy plus module (the same EnergyBarScreenModule with
    // the plus flag: always active, five times the charge).

    #[test]
    fn an_energyplus_module_round_trips_and_reads_the_controllers_energy() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_energyplus(&mut modules, 6, [200, 101, 16], "Power", ModuleSide::Up),
            Ok(())
        );
        let mut data = Compound::new();
        write_screen_modules(&mut data, &modules);
        assert_eq!(screen_modules_of(&data), modules);
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[(6, [5_000, 60_000])],
                &[],
                false,
                None,
                Some("12")
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [6]=energy:\"Power\" target=200,101,16 side=up plus=true active=true amount=5000 max=60000 \
             nonce=12"
        );
    }

    #[test]
    fn an_energyplus_module_beyond_64_blocks_reads_active_and_the_amount() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_energyplus(&mut modules, 7, [269, 101, 16], "Far", ModuleSide::Down),
            Ok(())
        );
        // 66 blocks away: the plain module reads inactive/0 (its own test),
        // the plus module stays active and shows the resolved target.
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[(7, [5_000, 60_000])],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [7]=energy:\"Far\" target=269,101,16 side=down plus=true active=true amount=5000 max=60000"
        );
    }

    #[test]
    fn an_energyplus_module_on_a_target_without_energy_reads_zero() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_energyplus(&mut modules, 8, [203, 101, 16], "NoPower", ModuleSide::Down),
            Ok(())
        );
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [8]=energy:\"NoPower\" target=203,101,16 side=down plus=true active=true amount=0 max=0"
        );
    }

    // Slice 60: the fluid plus module (the same FluidBarScreenModule with the
    // plus flag: always active, five times the charge).

    #[test]
    fn a_fluidplus_module_round_trips_and_reads_the_tanks_fluid() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_fluidplus(&mut modules, 6, [202, 101, 16], "Mb"),
            Ok(())
        );
        let mut data = Compound::new();
        write_screen_modules(&mut data, &modules);
        assert_eq!(screen_modules_of(&data), modules);
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[(6, [2_000, 32_000])],
                &[],
                false,
                None,
                Some("31")
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [6]=fluid:\"Mb\" target=202,101,16 plus=true active=true amount=2000 max=32000 nonce=31"
        );
    }

    #[test]
    fn a_fluidplus_module_beyond_64_blocks_reads_active_and_the_amount() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_fluidplus(&mut modules, 7, [269, 101, 16], "Far"),
            Ok(())
        );
        // 66 blocks away: the plain module reads inactive/0 (its own test),
        // the plus module stays active and shows the resolved target.
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[(7, [5_000, 32_000])],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [7]=fluid:\"Far\" target=269,101,16 plus=true active=true amount=5000 max=32000"
        );
    }

    #[test]
    fn a_fluidplus_module_on_a_target_without_fluid_reads_zero() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_fluidplus(&mut modules, 8, [203, 101, 16], "NoFluid"),
            Ok(())
        );
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [8]=fluid:\"NoFluid\" target=203,101,16 plus=true active=true amount=0 max=0"
        );
    }

    #[test]
    fn a_fluid_module_round_trips_and_reads_the_tanks_fluid() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_fluid(&mut modules, 6, [202, 101, 16], "Mb"),
            Ok(())
        );
        let mut data = Compound::new();
        write_screen_modules(&mut data, &modules);
        assert_eq!(screen_modules_of(&data), modules);
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[(6, [2_000, 32_000])],
                &[],
                false,
                None,
                Some("21")
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [6]=fluid:\"Mb\" target=202,101,16 active=true amount=2000 max=32000 nonce=21"
        );
    }

    #[test]
    fn a_fluid_module_beyond_64_blocks_reads_inactive_and_zero() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_fluid(&mut modules, 7, [269, 101, 16], "Far"),
            Ok(())
        );
        // The resolver still answers for the far target: the range rule, not
        // the lookup, must zero the amount.
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[(7, [2_000, 32_000])],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [7]=fluid:\"Far\" target=269,101,16 active=false amount=0 max=0"
        );
    }

    #[test]
    fn a_fluid_module_with_no_target_reads_invalid() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        modules[0] = Some(ScreenModule {
            kind: ScreenModuleKind::Fluid,
            line: "Orphan".to_owned(),
            ..ScreenModule::default()
        });
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[(0, [2_000, 32_000])],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [0]=fluid:\"Orphan\" target=none active=false amount=invalid"
        );
    }

    #[test]
    fn a_fluid_module_on_a_target_without_fluid_reads_zero() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_fluid(&mut modules, 8, [203, 101, 16], "NoFluid"),
            Ok(())
        );
        // No capability at the target: the resolver answers nothing, and the
        // client's null data renders 0.
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [8]=fluid:\"NoFluid\" target=203,101,16 active=true amount=0 max=0"
        );
    }

    #[test]
    fn an_inventory_module_round_trips_and_reads_the_containers_slots() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_inventory(&mut modules, 8, [202, 101, 20], [0, 1, 2, 3]),
            Ok(())
        );
        let mut data = Compound::new();
        write_screen_modules(&mut data, &modules);
        assert_eq!(screen_modules_of(&data), modules);
        let view = InventoryView {
            slots: 41,
            stacks: [
                Some(("minecraft:oak_planks".to_owned(), 1)),
                None,
                None,
                None,
            ],
        };
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[],
                &[(8, view)],
                false,
                None,
                Some("22")
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [8]=inventory:target=202,101,20 active=true slots=41 \
             [0]=minecraft:oak_planks x1 [1]=- [2]=- [3]=- nonce=22"
        );
    }

    #[test]
    fn an_inventory_module_beyond_64_blocks_reads_inactive_and_zero() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_inventory(&mut modules, 7, [269, 101, 16], [0, 1, 2, 3]),
            Ok(())
        );
        // The resolver still answers for the far target: the range rule, not
        // the lookup, must zero the read.
        let view = InventoryView {
            slots: 41,
            stacks: [Some(("minecraft:diamond".to_owned(), 2)), None, None, None],
        };
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[],
                &[(7, view)],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [7]=inventory:target=269,101,16 active=false slots=0 [0]=- [1]=- [2]=- [3]=-"
        );
    }

    #[test]
    fn an_inventory_module_with_no_target_reads_invalid() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        modules[0] = Some(ScreenModule {
            kind: ScreenModuleKind::Inventory,
            ..ScreenModule::default()
        });
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[],
                &[(0, InventoryView::default())],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [0]=inventory:target=none active=false slots=invalid"
        );
    }

    #[test]
    fn an_inventory_module_on_a_target_without_items_reads_zero() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_inventory(&mut modules, 8, [203, 101, 16], [0, 1, 2, 3]),
            Ok(())
        );
        // No item capability at the target: the resolver answers nothing, and
        // the client's null data renders no stacks.
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [8]=inventory:target=203,101,16 active=true slots=0 [0]=- [1]=- [2]=- [3]=-"
        );
    }

    #[test]
    fn an_inventoryplus_module_round_trips_and_reads_the_containers_slots() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_inventoryplus(&mut modules, 8, [202, 101, 20], [0, 1, 2, 3]),
            Ok(())
        );
        let mut data = Compound::new();
        write_screen_modules(&mut data, &modules);
        assert_eq!(screen_modules_of(&data), modules);
        let view = InventoryView {
            slots: 41,
            stacks: [
                Some(("minecraft:oak_planks".to_owned(), 1)),
                None,
                None,
                None,
            ],
        };
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[],
                &[(8, view)],
                false,
                None,
                Some("22")
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [8]=inventory:target=202,101,20 plus=true active=true slots=41 \
             [0]=minecraft:oak_planks x1 [1]=- [2]=- [3]=- nonce=22"
        );
    }

    #[test]
    fn an_inventoryplus_module_beyond_64_blocks_reads_active_and_the_slots() {
        // The differential: the same 65-block target reads inactive for the
        // plain module and active for the plus one.
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_inventory(&mut modules, 7, [269, 101, 16], [0, 1, 2, 3]),
            Ok(())
        );
        let view = InventoryView {
            slots: 41,
            stacks: [Some(("minecraft:diamond".to_owned(), 2)), None, None, None],
        };
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[],
                &[(7, view.clone())],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [7]=inventory:target=269,101,16 active=false slots=0 [0]=- [1]=- [2]=- [3]=-"
        );
        assert_eq!(
            screen_set_inventoryplus(&mut modules, 7, [269, 101, 16], [0, 1, 2, 3]),
            Ok(())
        );
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[],
                &[(7, view)],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [7]=inventory:target=269,101,16 plus=true active=true slots=41 \
             [0]=minecraft:diamond x2 [1]=- [2]=- [3]=-"
        );
    }

    #[test]
    fn an_inventoryplus_module_on_a_target_without_items_reads_zero() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_inventoryplus(&mut modules, 8, [203, 101, 16], [0, 1, 2, 3]),
            Ok(())
        );
        // No item capability at the target: the resolver answers nothing, and
        // the client's null data renders no stacks.
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [8]=inventory:target=203,101,16 plus=true active=true slots=0 [0]=- [1]=- [2]=- [3]=-"
        );
    }

    #[test]
    fn a_machineinfo_module_round_trips_and_reads_the_machines_energy() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_machineinfo(&mut modules, 7, [204, 101, 10], "Info", 0),
            Ok(())
        );
        let mut data = Compound::new();
        write_screen_modules(&mut data, &modules);
        assert_eq!(screen_modules_of(&data), modules);
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[(7, [5_000, 50_000])],
                &[],
                false,
                None,
                Some("12")
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [7]=machineinfo:\"Info\" target=204,101,10 active=true tag=0 value=\"5000\" \
             energy=5000 max=50000 progress=10 nonce=12"
        );
    }

    #[test]
    fn a_machineinfo_module_beyond_64_blocks_reads_inactive_and_zero() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_machineinfo(&mut modules, 6, [269, 101, 10], "Far", 0),
            Ok(())
        );
        // The resolver still answers for the far target: the range rule, not
        // the lookup, must zero the amount.
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[(6, [5_000, 50_000])],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [6]=machineinfo:\"Far\" target=269,101,10 active=false tag=0 value=\"<invalid>\" \
             energy=0 max=0 progress=0"
        );
    }

    #[test]
    fn a_machineinfo_module_with_no_target_reads_invalid() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        modules[0] = Some(ScreenModule {
            kind: ScreenModuleKind::MachineInfo,
            line: "Orphan".to_owned(),
            tag: 2,
            ..ScreenModule::default()
        });
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[(0, [5_000, 50_000])],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [0]=machineinfo:\"Orphan\" target=none active=false tag=2 \
             value=\"<invalid>\" energy=0 max=0 progress=0"
        );
    }

    #[test]
    fn a_machineinfo_module_on_a_target_without_energy_reads_zero() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_machineinfo(&mut modules, 9, [203, 101, 16], "NoMachine", 1),
            Ok(())
        );
        // No energy capability at the target: the resolver answers nothing,
        // and the client's null data renders "<invalid>".
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [9]=machineinfo:\"NoMachine\" target=203,101,16 active=true tag=1 \
             value=\"<invalid>\" energy=0 max=0 progress=0"
        );
    }

    #[test]
    fn a_machineinfo_tag_selects_its_field_in_the_readout() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_machineinfo(&mut modules, 7, [204, 101, 10], "Max", 1),
            Ok(())
        );
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[(7, [5_000, 50_000])],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [7]=machineinfo:\"Max\" target=204,101,10 active=true tag=1 value=\"50000\" \
             energy=5000 max=50000 progress=10"
        );
        assert_eq!(
            screen_set_machineinfo(&mut modules, 7, [204, 101, 10], "Bad", 9),
            Ok(())
        );
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[(7, [5_000, 50_000])],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [7]=machineinfo:\"Bad\" target=204,101,10 active=true tag=9 value=\"[BAD TAG]\" \
             energy=5000 max=50000 progress=10"
        );
    }

    #[test]
    fn a_button_module_round_trips_and_reads_its_channel_value() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_button(&mut modules, 4, 31, true, "Press"),
            Ok(())
        );
        let mut data = Compound::new();
        write_screen_modules(&mut data, &modules);
        assert_eq!(screen_modules_of(&data), modules);
        let mut channels = RedstoneChannels::default();
        channels.set_value(31, 15);
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &channels,
                None,
                |_| None,
                &[],
                &[],
                false,
                None,
                Some("20")
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [4]=button:\"Press\" channel=31 toggle=true held=false value=15 state=on nonce=20"
        );
        // An unknown channel reads as a fresh 0 channel, as upstream's
        // getOrCreateChannel does.
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &RedstoneChannels::default(),
                None,
                |_| None,
                &[],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [4]=button:\"Press\" channel=31 toggle=true held=false value=0 state=off"
        );
    }

    #[test]
    fn a_button_press_writes_the_channel_table_and_the_readout_follows() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(
            screen_set_button(&mut modules, 4, 31, true, "Press"),
            Ok(())
        );
        let mut channels = RedstoneChannels::default();
        assert_eq!(
            button_press(&mut channels, modules[4].as_mut().expect("stored")),
            Ok(15)
        );
        assert_eq!(
            screen_readout(
                [203, 101, 16],
                &modules,
                &channels,
                None,
                |_| None,
                &[],
                &[],
                false,
                None,
                None
            ),
            "/rftoolsutility: screen at [203, 101, 16]: modules=1 powered=false \
             [4]=button:\"Press\" channel=31 toggle=true held=false value=15 state=on"
        );
        // The table is what the transmitter/receiver pair reads: the same
        // value answers a receiver's channel.
        assert_eq!(
            receiver_output(31, channels.value(31), false),
            15,
            "the pressed channel drives a digital receiver to 15"
        );
    }

    #[test]
    fn a_button_module_refuses_channel_minus_one_and_keeps_the_slot() {
        let mut modules = vec![None; SCREEN_MODULE_SLOTS];
        assert_eq!(screen_set_button(&mut modules, 4, 31, true, "Keep"), Ok(()));
        assert_eq!(
            screen_set_button(&mut modules, 4, REDSTONE_CHANNEL_UNSET, true, "Nope"),
            Err("Module is not linked to redstone channel!".to_owned())
        );
        assert_eq!(
            modules[4].as_ref().expect("intact").line,
            "Keep",
            "a refused channel changed nothing"
        );
    }

    #[test]
    fn a_button_module_component_round_trips_its_channel_toggle_and_line() {
        let module = ScreenModule {
            channel: 5,
            toggle: true,
            line: "Press".to_owned(),
            ..ScreenModule::button()
        };
        let read = button_module_from(&button_module_body(&module));
        assert_eq!(read.channel, 5);
        assert!(read.toggle);
        assert_eq!(read.line, "Press");
        assert_eq!(read.kind, ScreenModuleKind::Button);
        // An absent body is upstream's DEFAULT: an unset channel, no toggle.
        let empty = button_module_from(&Compound::new());
        assert_eq!(empty.channel, CHANNEL_UNSET);
        assert!(!empty.toggle);
        // The click's write is `withChannel`: only the channel changes.
        let changed = module.with_channel(9);
        assert_eq!(changed.channel, 9);
        assert!(changed.toggle);
        assert_eq!(changed.line, "Press");
    }

    #[test]
    fn a_controller_screen_list_round_trips_through_its_compound() {
        let screens = vec![[203, 101, 16], [200, 101, 8]];
        let mut data = Compound::new();
        write_controller_screens(&mut data, &screens);
        assert_eq!(controller_screens_of(&data), screens);
        assert_eq!(
            screen_controller_readout([200, 101, 16], 5_000, &screens, Some("9")),
            "/rftoolsutility: screen-controller at [200, 101, 16]: energy=5000/60000 \
             screens=2 [203, 101, 16] [200, 101, 8] nonce=9"
        );
    }

    #[test]
    fn the_module_craft_readout_is_the_line_the_harness_parses() {
        assert_eq!(
            module_craft_readout(
                "crafted result=rftoolsutility:regeneration_modulex1 mob=minecraft:witch percent=100",
                Some("4"),
            ),
            "/rftoolsutility: module-craft crafted \
             result=rftoolsutility:regeneration_modulex1 mob=minecraft:witch percent=100 nonce=4"
        );
        assert_eq!(
            module_craft_readout("inert reason=syringe-low percent=50", None),
            "/rftoolsutility: module-craft inert reason=syringe-low percent=50",
            "a refused craft names its reason and consumes nothing"
        );
    }

    // -- the matter beamer's glue (slice 8) --------------------------------------

    #[test]
    fn a_spawner_file_reads_the_material_sources_its_objects_name() {
        assert_eq!(
            objects_of(&zombie_recipe()),
            [
                vec![WireSource::Material("minecraft:rotten_flesh".to_owned())],
                vec![
                    WireSource::Material("minecraft:dirt".to_owned()),
                    WireSource::Material("minecraft:gravel".to_owned()),
                    WireSource::Material("minecraft:sand".to_owned()),
                ],
                Vec::new(),
            ],
            "item1 is one object, item2 a list of them, item3 the empty (living) form"
        );
        // The jar's blaze recipe: item1 is a tag, item2 an item.
        let blaze = mod_api::serde_json::json!({
            "entity": "minecraft:blaze",
            "item1": { "amount": 0.1, "object": { "tag": "c:rods/blaze" } },
            "item2": { "amount": 0.5, "object": { "item": "minecraft:netherrack" } },
            "item3": { "amount": 30.0, "object": [] },
            "power": 1000
        });
        let objects = objects_of(&blaze);
        assert_eq!(
            objects[0],
            vec![WireSource::Tagged("c:rods/blaze".to_owned())],
            "a tag object keeps its id, without the JSON's `#`"
        );
        assert_eq!(
            objects[1],
            vec![WireSource::Material("minecraft:netherrack".to_owned())]
        );
        assert!(objects[2].is_empty());
    }

    #[test]
    fn a_destination_round_trips_through_the_saved_compound() {
        let mut nbt = Compound::new();
        assert_eq!(read_pos(&nbt, KEY_DEST), None, "a fresh beamer is unlinked");
        write_pos(&mut nbt, KEY_DEST, [200, 101, -16]);
        assert_eq!(read_pos(&nbt, KEY_DEST), Some([200, 101, -16]));
        remove(&mut nbt, KEY_DEST);
        assert_eq!(read_pos(&nbt, KEY_DEST), None, "an unlink clears the key");
        let mut short = Compound::new();
        put(
            &mut short,
            KEY_DEST,
            Tag::List(vec![Tag::Int(1), Tag::Int(2)]),
        );
        assert_eq!(
            read_pos(&short, KEY_DEST),
            None,
            "a destination that is not three ints is not a destination"
        );
    }

    #[test]
    fn a_porter_round_trips_through_its_component_compound() {
        let dialed = PorterData {
            energy: 192_320,
            target: Some(Destination {
                dimension: "minecraft:the_end".to_owned(),
                pos: [203, 101, 12],
            }),
            targets: vec![None; 8],
            timer: -1,
        };
        assert_eq!(
            porter_of(&porter_body(&dialed, PORTER_CAPACITY), PORTER_CAPACITY),
            dialed
        );
        assert_eq!(
            porter_of(
                &porter_body(&PorterData::default(), PORTER_CAPACITY),
                PORTER_CAPACITY
            ),
            PorterData::default()
        );
        // A doctored amount clamps to the buffer on the way in, as a receiver would.
        let mut doctored = dialed.clone();
        doctored.energy = 999_999;
        assert_eq!(
            porter_of(&porter_body(&doctored, PORTER_CAPACITY), PORTER_CAPACITY).energy,
            PORTER_CAPACITY
        );
        // A target without its dimension (or the reverse) is no target at all.
        let mut half = Compound::new();
        write_pos(&mut half, KEY_PORTER_POS, [203, 101, 12]);
        assert_eq!(porter_of(&half, PORTER_CAPACITY).target, None);
    }

    // -- slice 42: the advanced porter's component -------------------------------

    #[test]
    fn an_advanced_porter_round_trips_its_target_list_at_a_million() {
        let mut data = PorterData {
            energy: 850_000,
            target: None,
            targets: vec![None; ADVANCED_MAX_TARGETS],
            timer: 12,
        };
        let first = Destination {
            dimension: "minecraft:the_end".to_owned(),
            pos: [203, 101, 12],
        };
        let second = Destination {
            dimension: "minecraft:overworld".to_owned(),
            pos: [300, 101, 12],
        };
        assert_eq!(
            porter_add_target(&mut data, &first),
            PorterAdd::Added { index: 0 }
        );
        assert_eq!(
            porter_add_target(&mut data, &second),
            PorterAdd::Added { index: 1 }
        );
        data.target = Some(second.clone());
        assert_eq!(
            porter_of(
                &porter_body(&data, ADVANCED_PORTER_CAPACITY),
                ADVANCED_PORTER_CAPACITY
            ),
            data,
            "the list, the selection, the charge and the timer all ride the component"
        );
        // The advanced buffer does not clamp to the basic porter's 200,000…
        let mut full = data.clone();
        full.energy = 999_999;
        assert_eq!(
            porter_of(
                &porter_body(&full, ADVANCED_PORTER_CAPACITY),
                ADVANCED_PORTER_CAPACITY
            )
            .energy,
            999_999
        );
        // …but a slice-41 body (no `targets` key) still reads, as a dialed basic porter.
        let mut legacy = Compound::new();
        write_int(&mut legacy, KEY_ENERGY, 192_320);
        write_text(&mut legacy, KEY_PORTER_DIM, "minecraft:the_end");
        write_pos(&mut legacy, KEY_PORTER_POS, [203, 101, 12]);
        write_int(&mut legacy, KEY_PORTER_TIMER, -1);
        let read = porter_of(&legacy, PORTER_CAPACITY);
        assert_eq!(read.energy, 192_320);
        assert_eq!(read.targets, vec![None; ADVANCED_MAX_TARGETS]);
        assert_eq!(read.timer, -1);
    }

    #[test]
    fn the_porter_readout_is_the_line_the_harness_parses() {
        let dialed = PorterData {
            energy: 192_320,
            target: Some(Destination {
                dimension: "minecraft:the_end".to_owned(),
                pos: [203, 101, 12],
            }),
            targets: vec![None; 8],
            timer: -1,
        };
        assert_eq!(
            porter_readout(&dialed, PORTER_CAPACITY, Some("7")),
            "/rftoolsutility: porter energy=192320/200000 target=minecraft:the_end@[203, 101, 12] timer=-1 targets=[none,none,none,none,none,none,none,none] sel=- nonce=7"
        );
        assert_eq!(
            porter_readout(&PorterData::default(), PORTER_CAPACITY, None),
            "/rftoolsutility: porter energy=0/200000 target=none timer=-1 targets=[none,none,none,none,none,none,none,none] sel=-"
        );
        // Slice 42: the advanced readout names the million buffer, the stored list and
        // the selected slot.
        let mut advanced = PorterData {
            energy: ADVANCED_PORTER_CAPACITY,
            target: None,
            targets: vec![None; ADVANCED_MAX_TARGETS],
            timer: -1,
        };
        let dest = Destination {
            dimension: "minecraft:overworld".to_owned(),
            pos: [300, 101, 12],
        };
        assert_eq!(
            porter_add_target(&mut advanced, &dest),
            PorterAdd::Added { index: 0 }
        );
        assert_eq!(
            porter_readout(&advanced, ADVANCED_PORTER_CAPACITY, Some("3")),
            "/rftoolsutility: porter energy=1000000/1000000 target=minecraft:overworld@[300, 101, 12] timer=-1 targets=[minecraft:overworld@[300, 101, 12],none,none,none,none,none,none,none] sel=0 nonce=3"
        );
    }

    #[test]
    fn the_beamer_readout_is_the_line_the_harness_parses() {
        let mut nbt = Compound::new();
        write_int(&mut nbt, KEY_ENERGY, 4_000);
        write_int(&mut nbt, KEY_SENT, 2);
        write_pos(&mut nbt, KEY_DEST, [200, 101, -16]);
        assert_eq!(
            beamer_readout(
                [200, 101, -12],
                &nbt,
                Some(("minecraft:rotten_flesh", 6)),
                true,
                Some("9")
            ),
            "Beamer at [200, 101, -12]: energy=4000/200000 dest=[200, 101, -16] \
             slot=minecraft:rotten_fleshx6 sent=2 lit=true nonce=9"
        );
        assert_eq!(
            beamer_readout([1, 2, 3], &Compound::new(), None, false, None),
            "Beamer at [1, 2, 3]: energy=0/200000 dest=none slot=- sent=0 lit=false",
            "a fresh beamer is unlinked, empty and dark"
        );
    }

    // -- the destination analyzer's harness readout (slice 10) -------------------

    #[test]
    fn the_analyzer_readout_is_the_line_the_harness_parses() {
        assert_eq!(
            analyzer_line(
                [200, 101, 8],
                "warn",
                "minecraft:the_end@[203, 101, 12]",
                Some("31")
            ),
            "/rftoolsutility: analyzer at [200, 101, 8]: signal=0 status=warn dial=minecraft:the_end@[203, 101, 12] nonce=31",
            "an underpowered receiver reads a low signal"
        );
        assert_eq!(
            analyzer_line(
                [200, 101, 8],
                "ok",
                "minecraft:the_end@[203, 101, 12]",
                None
            ),
            "/rftoolsutility: analyzer at [200, 101, 8]: signal=15 status=ok dial=minecraft:the_end@[203, 101, 12]",
            "a ready receiver reads the full signal"
        );
        assert!(
            analyzer_line([200, 101, 8], "unknown", "none", None)
                .contains("signal=7 status=unknown")
        );
    }

    // -- the sensor's harness readout (slice 11) ---------------------------------

    #[test]
    fn the_sensor_readout_is_the_line_the_harness_parses() {
        assert_eq!(
            sensor_line(
                [200, 101, 8],
                15,
                "blocks",
                "minecraft:stone",
                "north",
                Some("7")
            ),
            "/rftoolsutility: sensor at [200, 101, 8]: signal=15 type=blocks target=minecraft:stone area=1 group=one facing=north nonce=7"
        );
        assert_eq!(
            sensor_line([200, 101, 8], 0, "any", "none", "south", None),
            "/rftoolsutility: sensor at [200, 101, 8]: signal=0 type=any target=none area=1 group=one facing=south"
        );
    }

    // -- the sequencer's harness readout and pattern parsing (slice 12) ----------

    #[test]
    fn the_sequencer_readout_is_the_line_the_harness_parses() {
        let data = SequencerData {
            bits: 5,
            mode: SequencerMode::Step,
            delay: 1,
            stepcount: 4,
            endstate: false,
        };
        let state = SequencerState {
            step: 2,
            prev_in: false,
            timer: 1,
            output: true,
        };
        assert_eq!(
            sequencer_line([201, 101, 0], &data, &state, "north", Some("9")),
            "/rftoolsutility: sequencer at [201, 101, 0]: step=2 bits=5 mode=Step output=15 delay=1 count=4 endstate=false facing=north nonce=9"
        );
    }

    #[test]
    fn the_sequencer_pattern_accepts_decimal_and_hex() {
        assert_eq!(parse_bits("5"), Some(5));
        assert_eq!(parse_bits("0x5"), Some(5));
        assert_eq!(parse_bits("0xffffffffffffffff"), Some(u64::MAX));
        assert_eq!(parse_bits("nonsense"), None);
        assert!(sequencer_front("north"));
        assert!(!sequencer_front("up"));
    }

    // -- the timer's harness readout (slice 13) -------------------------------

    #[test]
    fn the_timer_readout_is_the_line_the_harness_parses() {
        let data = TimerData {
            delay: 6,
            redstone_pauses: false,
        };
        let state = TimerState {
            prev_in: false,
            timer: 3,
            output: false,
        };
        assert_eq!(
            timer_line(
                [201, 101, 0],
                &data,
                &state,
                12,
                -1,
                "north",
                18,
                "lit",
                Some("1")
            ),
            "/rftoolsutility: timer at [201, 101, 0]: delay=6 pauses=false output=0 timer=3 pulse=12 fired=-1 facing=north time=18 lamp=lit nonce=1"
        );
    }

    // -- the counter's harness readout (slice 14) -----------------------------

    #[test]
    fn the_counter_readout_is_the_line_the_harness_parses() {
        let data = CounterData {
            counter: 4,
            current: 0,
        };
        let state = CounterState {
            prev_in: false,
            output: true,
        };
        assert_eq!(
            counter_line(
                [201, 101, 0],
                &data,
                &state,
                4,
                312,
                312,
                "north",
                320,
                "lit",
                Some("1")
            ),
            "/rftoolsutility: counter at [201, 101, 0]: limit=4 current=0 output=15 pulses=4 pulse=312 fire=312 lamp=lit facing=north time=320 nonce=1"
        );
        assert!(counter_front("north"));
        assert!(!counter_front("up"));
    }

    // ---- Slice 15: the analog's glue ----

    #[test]
    fn the_analog_readout_is_the_line_the_harness_parses() {
        let data = AnalogData {
            mul_equal: 2.0,
            mul_less: 0.5,
            mul_greater: 3.0,
            add_equal: 1,
            add_less: 2,
            add_greater: 3,
        };
        assert_eq!(
            analog_line(
                [201, 101, 0],
                &data,
                15,
                4,
                4,
                11,
                312,
                "north",
                320,
                "lit",
                Some("1")
            ),
            "/rftoolsutility: analog at [201, 101, 0]: input=15 a=4 b=4 branch=eq mul=2,0.5,3 add=1,2,3 output=11 changed=312 lamp=lit facing=north time=320 nonce=1"
        );
    }

    #[test]
    fn an_analogs_six_settings_round_trip_through_the_saved_compound() {
        let mut nbt = Compound::new();
        let data = AnalogData {
            mul_equal: 0.5,
            mul_less: 1.25,
            mul_greater: 2.0,
            add_equal: -10,
            add_less: 0,
            add_greater: 7,
        };
        write_analog(&mut nbt, &data);
        assert_eq!(analog_data(&nbt), data);
        assert_eq!(analog_data(&Compound::new()), AnalogData::default());
        assert_eq!(
            analog_signal_from_state("rftoolsutility:analog[signal=11]"),
            11
        );
        assert_eq!(
            analog_signal_from_state("rftoolsutility:analog[signal=0]"),
            0
        );
    }

    // ---- Slice 16: the logic gate's glue ----

    #[test]
    fn the_logic_readout_is_the_line_the_harness_parses() {
        let inputs = LogicInputs {
            left: true,
            input: true,
            right: false,
        };
        let table = LogicTable {
            cells: [0, 0, 0, 1, 0, 0, 0, -1],
        };
        assert_eq!(
            logic_line(
                [201, 101, 0],
                inputs.index(),
                logic_cell(&table, inputs),
                15,
                312,
                "north",
                320,
                "lit",
                Some("1")
            ),
            "/rftoolsutility: logic at [201, 101, 0]: mask=3 cell=1 output=15 changed=312 lamp=lit facing=north time=320 nonce=1"
        );
    }

    #[test]
    fn a_logic_tables_eight_cells_round_trip_through_the_saved_compound() {
        let mut nbt = Compound::new();
        let table = LogicTable {
            cells: [0, 1, -1, 0, 1, 1, 0, -1],
        };
        write_logic_table(&mut nbt, &table);
        assert_eq!(logic_table(&nbt), table);
        assert_eq!(logic_table(&Compound::new()), LogicTable::default());
    }

    #[test]
    fn an_invcheckers_four_fields_round_trip_through_the_saved_compound() {
        let data = InvCheckerData {
            amount: 3,
            slot: 4,
            use_damage: DamageMode::Match,
            tag: Some("minecraft:planks".to_owned()),
        };
        let mut nbt = Compound::new();
        write_inv_data(&mut nbt, &data);
        assert_eq!(inv_data(&nbt), data);
        assert_eq!(inv_data(&Compound::new()), InvCheckerData::default());
    }

    #[test]
    fn the_invchecker_ghost_matcher_round_trip() {
        assert_eq!(inv_matcher(&Compound::new()), None);
        let mut nbt = Compound::new();
        write_inv_matcher(&mut nbt, None);
        assert_eq!(inv_matcher(&nbt), None);
        let matcher = CheckStack {
            id: "minecraft:stone".to_owned(),
            damage: 9,
            count: 1,
        };
        write_inv_matcher(&mut nbt, Some(&matcher));
        assert_eq!(inv_matcher(&nbt), Some(matcher));
    }

    #[test]
    fn the_invchecker_countdown_resets_to_the_artefact_interval() {
        let ticks = runtime::INVCHECKER_TICKS;
        assert_eq!(invchecker_countdown(1), ticks);
        assert_eq!(invchecker_countdown(ticks), ticks - 1);
    }

    #[test]
    fn the_invchecker_readout_is_the_line_the_harness_parses() {
        assert_eq!(
            inv_line(
                [201, 101, 0],
                "minecraft:stone",
                1,
                2,
                0,
                "Ignore",
                "-",
                27,
                false,
                0,
                -1,
                "north",
                312,
                "dark",
                Some("7")
            ),
            "/rftoolsutility: invchecker at [201, 101, 0]: seen=minecraft:stone count=1 amount=2 slot=0 damage=Ignore tag=- slots=27 matched=false output=0 changed=-1 facing=north time=312 lamp=dark nonce=7"
        );
    }

    #[test]
    fn the_redstone_readout_is_the_line_the_harness_parses() {
        assert_eq!(
            red_line(
                [200, 101, 0],
                "transmitter",
                3,
                "power=15 prev=15 value=15".to_owned(),
                "north",
                252,
                "lit",
                Some("8")
            ),
            "/rftoolsutility: redstone transmitter at [200, 101, 0]: channel=3 power=15 prev=15 value=15 lamp=lit facing=north time=252 nonce=8"
        );
        assert_eq!(
            red_line(
                [200, 101, 4],
                "receiver",
                3,
                "analog=false value=15 output=15 changed=252".to_owned(),
                "north",
                312,
                "lit",
                None
            ),
            "/rftoolsutility: redstone receiver at [200, 101, 4]: channel=3 analog=false value=15 output=15 changed=252 lamp=lit facing=north time=312"
        );
    }

    #[test]
    fn the_channel_codec_keeps_ids_sorted_and_strengths_in_range() {
        let mut channels = RedstoneChannels {
            last_id: 4,
            ..RedstoneChannels::default()
        };
        channels.set_value(4, 99);
        channels.set_value(1, 7);
        assert_eq!(format_channels(&channels), "lastId=4\n1 7\n4 15\n");
        assert_eq!(parse_channels("lastId=4\n1 7\n4 15\n"), channels);
    }

    // ---- wire (slice 19) ----

    #[test]
    fn the_wire_readout_is_the_line_the_harness_parses() {
        assert_eq!(
            wire_line(
                [201, 101, 0],
                15,
                11,
                410,
                Some([201, 101, 1]),
                "lit",
                "north",
                430,
                Some("wire")
            ),
            "/rftoolsutility: wire at [201, 101, 0]: input=15 power=11 output=11 changed=410 forward=[201, 101, 1] lamp=lit facing=north time=430 nonce=wire"
        );
    }

    #[test]
    fn a_wires_cached_state_is_the_hook_answers_exactly_one_side() {
        let name = "rftoolsutility:wire[signal=11,wire_facing=north]";
        let power = analog_signal_from_state(name);
        let input_side = sensor_state_property(name, WIRE_STATE_FACING).unwrap();
        assert_eq!(power, 11);
        assert_eq!(input_side, "north");
        // A consumer south of the wire is asked about by the SDK with `face = South`, which maps
        // to Java's `side = North = input_side`: it sees 11. The source-facing SDK faces report 0,
        // which is the artefact's exact `getRedstoneOutput` rule once the convention is mapped.
        assert_eq!(
            wire_output(power, wire_java_side(Direction::South), input_side),
            11
        );
        assert_eq!(
            wire_output(power, wire_java_side(Direction::North), input_side),
            0
        );
        assert_eq!(
            wire_output(power, wire_java_side(Direction::East), input_side),
            0
        );
        assert_eq!(
            wire_output(power, wire_java_side(Direction::Down), input_side),
            0
        );
    }

    #[test]
    fn a_wire_reads_its_input_neighbour_and_feeds_the_opposite_side() {
        let pos = [200, 101, 0];
        assert_eq!(wire_source(pos, "north"), Some([200, 101, -1]));
        assert_eq!(wire_forward(pos, "north"), Some([200, 101, 1]));
        assert_eq!(wire_source(pos, "east"), Some([201, 101, 0]));
        assert_eq!(wire_forward(pos, "east"), Some([199, 101, 0]));
    }

    #[test]
    fn the_full_effect_list_prints_each_id_with_its_amplifier() {
        assert_eq!(
            format_effect_list(&[
                ("minecraft:regeneration".to_owned(), 2),
                ("minecraft:haste".to_owned(), 0),
            ]),
            "minecraft:regeneration@2,minecraft:haste@0"
        );
        // Slice 23: a third distinct id joins the same stamped full-effect-list readout.
        assert_eq!(
            format_effect_list(&[
                ("minecraft:regeneration".to_owned(), 2),
                ("minecraft:haste".to_owned(), 0),
                ("minecraft:speed".to_owned(), 0),
            ]),
            "minecraft:regeneration@2,minecraft:haste@0,minecraft:speed@0"
        );
        assert_eq!(format_effect_list(&[]), "none");
    }

    // Slice 68: the dialing family.

    #[test]
    fn the_nearest_transmitter_is_the_closest_and_ties_break_by_coordinate() {
        let from = [0, 0, 0];
        assert_eq!(
            nearest_transmitter(&[[5, 0, 0], [1, 0, 1], [1, 1, 0]], from),
            Some([1, 0, 1]),
            "2 blocks beats 5 and the y=1 tie breaks on the coordinate"
        );
        assert_eq!(nearest_transmitter(&[], from), None);
    }

    #[test]
    fn the_destination_file_is_a_valid_world_data_path() {
        assert!(ConfigPath::new(DESTINATIONS_FILE).is_ok());
        assert_eq!(DESTINATIONS_FILE, "teleport-destinations.tsv");
    }
}
