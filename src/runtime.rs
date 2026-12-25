// Pure RFTools Utility slice-1 arithmetic (standalone crate lib, injected as
// `crate::game::rftoolsutility`). No game access lives here: the tank's
// capacity, its one-fluid-at-a-time rule, its fill level for the block model,
// and what a bucket click does.
//
// Upstream (`TankTE`, `TankConfiguration`, `TankBakedModel`, read from
// RFToolsUtility 1.21-7.0.13) is a 32,000 mB tank (`maxCapacity`'s default, and
// the mod's own manual: "can (by default) hold up to 32 buckets") that holds one
// fluid at a time, fills and drains from a bucket in the player's hand, and maps
// its contents to a 0..8 render level.

use std::collections::{BTreeMap, BTreeSet};

/// `TankConfiguration.MAXCAPACITY`'s default: the tank's size in millibuckets.
pub const CAPACITY: i32 = 32_000;
/// One bucket of fluid: vanilla's bucket holds 1,000 mB.
pub const BUCKET: i32 = 1_000;
/// `TankTE.computeLevel`'s top level, and the number of fill textures the jar
/// ships (`block/tank0.png` … `block/tank8.png`).
pub const MAX_LEVEL: u8 = 8;

/// `TankTE.computeLevel`: the block model's fill level for `amount` mB.
///
/// Upstream: 0 when the tank is empty, else `8 * amount / capacity + 1`, capped
/// at 8. So 1..3,999 mB is level 1 and a full 32,000 mB tank is level 8 (the
/// uncapped arithmetic would say 9).
#[must_use]
pub fn fill_level(amount: i32) -> u8 {
    if amount <= 0 {
        return 0;
    }
    // `8 * amount` in `i64`: the product overflows an `i32` for a tank a mod
    // hands a nonsense amount, and upstream's `int` arithmetic would wrap.
    let steps = 8 * i64::from(amount) / i64::from(CAPACITY) + 1;
    u8::try_from(steps.clamp(1, i64::from(MAX_LEVEL))).unwrap_or(MAX_LEVEL)
}

/// One tank's contents: the fluid it holds (`None` when empty) and how much.
///
/// Upstream keeps this in a NeoForge `FluidTank` (one fluid at a time, fills
/// clamped to the capacity, drains clamped to what it holds).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tank {
    /// `minecraft:water`, `minecraft:lava` or a mod's own fluid; `None` when
    /// the tank is empty.
    pub fluid: Option<String>,
    /// Stored millibuckets, 0..=CAPACITY.
    pub amount: i32,
}

impl Tank {
    /// An empty tank.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The render level the block's state carries (`TankTE.computeLevel`).
    #[must_use]
    pub fn level(&self) -> u8 {
        fill_level(self.amount)
    }

    /// How many millibuckets the tank can still take.
    #[must_use]
    pub fn room(&self) -> i32 {
        (CAPACITY - self.amount).max(0)
    }

    /// Whether the tank would take `fluid`: an empty tank takes any fluid, a
    /// filled one only the fluid it already holds.
    #[must_use]
    pub fn accepts(&self, fluid: &str) -> bool {
        match self.fluid.as_deref() {
            None => true,
            Some(held) => held == fluid,
        }
    }

    /// `FluidTank.fill`: up to `amount` mB of `fluid`, clamped to the room left,
    /// answering what did not fit. A different fluid than the one it holds is
    /// refused whole.
    ///
    /// The engine performs the write (`native_fluid_insert`); this is the model
    /// the tests pin it against, so the game build does not call it.
    #[cfg_attr(
        not(test),
        allow(
            dead_code,
            reason = "the pure model of the engine's fill; the glue writes through native_fluid_insert"
        )
    )]
    pub fn insert(&mut self, fluid: &str, amount: i32) -> i32 {
        if amount <= 0 || !self.accepts(fluid) {
            return amount;
        }
        let taken = amount.min(self.room());
        if taken > 0 {
            self.fluid = Some(fluid.to_owned());
            self.amount += taken;
        }
        amount - taken
    }

    /// `FluidTank.drain`: up to `amount` mB, answering what was taken.
    ///
    /// The engine performs the write (`native_fluid_extract`); this is the model
    /// the tests pin it against, so the game build does not call it.
    #[cfg_attr(
        not(test),
        allow(
            dead_code,
            reason = "the pure model of the engine's drain; the glue writes through native_fluid_extract"
        )
    )]
    pub fn extract(&mut self, amount: i32) -> i32 {
        if amount <= 0 {
            return 0;
        }
        let taken = amount.min(self.amount.max(0));
        self.amount -= taken;
        if self.amount == 0 {
            self.fluid = None;
        }
        taken
    }
}

/// What a right click with `held` does to the tank
/// (`TankTE.onBlockActivated`: `tryEmptyContainerAndStow`, then
/// `tryFillContainerAndStow`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Click {
    /// The held container pours `fluid` in and becomes `result`.
    Fill {
        /// The fluid the held container holds.
        fluid: &'static str,
        /// What the hand holds afterwards: the empty container.
        result: &'static str,
    },
    /// The held container takes a bucket out of the tank and becomes `result`.
    Drain {
        /// What the hand holds afterwards: the filled container.
        result: &'static str,
    },
    /// The tank owns the click but does nothing: it is full, holds another
    /// fluid, or holds less than a whole bucket.
    Refused,
    /// The held item is no fluid container: the click is not the tank's.
    NotYours,
}

/// `minecraft:water_bucket` → `minecraft:water` (the containers
/// `TankTE.CONTAINER_FACTORY` accepts, which `FluidUtil` can empty).
#[must_use]
pub fn held_fluid(held: &str) -> Option<&'static str> {
    match held {
        "minecraft:water_bucket" => Some("minecraft:water"),
        "minecraft:lava_bucket" => Some("minecraft:lava"),
        _ => None,
    }
}

/// `minecraft:water` → `minecraft:water_bucket`: the container a drained
/// bucket fills.
#[must_use]
pub fn fluid_container(fluid: &str) -> Option<&'static str> {
    match fluid {
        "minecraft:water" => Some("minecraft:water_bucket"),
        "minecraft:lava" => Some("minecraft:lava_bucket"),
        _ => None,
    }
}

/// What `held` does to `tank` when a player right-clicks it.
///
/// Upstream empties the held container first and fills it second, so a filled
/// bucket always pours in and an empty one always draws out; a whole bucket is
/// the unit in both directions (`FluidUtil` moves one container's worth).
#[must_use]
pub fn bucket_click(held: &str, tank: &Tank) -> Click {
    if let Some(fluid) = held_fluid(held) {
        return if tank.accepts(fluid) && tank.room() >= BUCKET {
            Click::Fill {
                fluid,
                result: "minecraft:bucket",
            }
        } else {
            Click::Refused
        };
    }
    if held == "minecraft:bucket" {
        return match tank.fluid.as_deref().and_then(fluid_container) {
            Some(result) if tank.amount >= BUCKET => Click::Drain { result },
            _ => Click::Refused,
        };
    }
    Click::NotYours
}

/// Whether the tank's filter slot takes `item`
/// (`TankTE.CONTAINER_FACTORY`'s `specific(s -> s.getItem() instanceof BucketItem)`):
/// a fluid container, whose fluid locks the tank, or an empty bucket, which
/// locks nothing. At this pin only the containers the tank reads are fluids,
/// so a bucket of something the game has no fluid for is refused here (the
/// engine's own `bucket_click` calls it no fluid container either).
#[must_use]
pub fn holds_filter_item(item: &str) -> bool {
    // An empty bucket is a container with no fluid: upstream's `BucketItem`
    // check takes it, and it locks nothing. Every other container this game
    // has a fluid for locks the tank to that fluid.
    item == "minecraft:bucket" || held_fluid(item).is_some()
}

/// What `held` does to `tank` when the filter slot holds `filter`
/// (`TankTE.isFluidValid`): a pour is refused unless the slot is empty or the
/// filter names the poured fluid; draining is never filtered.
#[must_use]
pub fn bucket_click_filtered(held: &str, tank: &Tank, filter: Option<&str>) -> Click {
    let click = bucket_click(held, tank);
    match (click, filter) {
        (Click::Fill { .. }, Some(item)) if !filter_admits(item, held) => Click::Refused,
        _ => click,
    }
}

/// Whether the filter stack `item` lets `held` pour: a filled bucket admits
/// only its own fluid, an empty bucket admits any, and a stack the tank cannot
/// read locks it rather than silently admitting everything.
fn filter_admits(item: &str, held: &str) -> bool {
    match held_fluid(item) {
        Some(locked) => held_fluid(held) == Some(locked),
        None => item == "minecraft:bucket",
    }
}

/// What a broken tank carries on its item: what it holds, or nothing when it is
/// empty (`TankTE.collectImplicitComponents` moves the tank's fluid handler onto
/// the item, and an empty handler carries no fluid).
#[must_use]
pub fn carried(tank: &Tank) -> Option<&Tank> {
    (tank.amount > 0 && tank.fluid.is_some()).then_some(tank)
}

/// The tank an item's carried contents restore: at most the capacity, because
/// `FluidTank.setFluid` clamps a loaded amount, and empty when the item names no
/// fluid (`TankTE.applyImplicitComponents`).
#[must_use]
pub fn clamped(tank: &Tank) -> Tank {
    match tank.fluid.as_deref() {
        Some(fluid) if tank.amount > 0 => Tank {
            fluid: Some(fluid.to_owned()),
            amount: tank.amount.clamp(0, CAPACITY),
        },
        _ => Tank::new(),
    }
}

// ---------------------------------------------------------------------------
// Slice 3: the crafter (`CrafterBaseTE`, `CrafterConfiguration`, `CrafterContainer`)
// ---------------------------------------------------------------------------

/// `CrafterConfiguration.MAXENERGY`'s default (`crafterMaxRF`): the crafter's buffer.
pub const CRAFTER_CAPACITY: i32 = 50_000;
/// `CrafterConfiguration.RECEIVEPERTICK`'s default (`crafterRFPerTick`).
pub const CRAFTER_RECEIVE: i32 = 500;
/// `CrafterConfiguration.rfPerOperation`'s default: what one crafting operation costs.
pub const RF_PER_OPERATION: i32 = 100;
/// `CrafterConfiguration.speedOperations`'s default: operations per tick in fast mode.
pub const FAST_OPERATIONS: i32 = 5;
/// `CrafterContainer.SLOT_CRAFTINPUT`: cell (0,0) of the 3x3 ghost grid.
pub const GHOST_INPUT: usize = 0;
/// `CrafterContainer.SLOT_CRAFTOUTPUT`: the ghost grid's result slot.
pub const GHOST_RESULT: usize = 9;
/// `CrafterContainer.SLOT_BUFFER`: the first of the 26 input buffer slots.
pub const BUFFER_IN: usize = 10;
/// `CrafterContainer.BUFFER_SIZE`: 13 x 2 input buffer slots.
pub const BUFFER_IN_SLOTS: usize = 26;
/// `CrafterContainer.SLOT_BUFFEROUT`: the first of the four output buffer slots.
pub const BUFFER_OUT: usize = 36;
/// `CrafterContainer.BUFFEROUT_SIZE`.
pub const BUFFER_OUT_SLOTS: usize = 4;
/// The crafter's container: 10 ghost slots, 26 buffer slots, 4 output slots and the filter
/// module slot (`CrafterContainer.CONTAINER_FACTORY`'s `10 + 26 + 4 + 1`).
pub const CRAFTER_SLOTS: usize = 41;

/// The crafter's three tiers (`CrafterModule.CRAFTER1..3`): one block entity with 2, 4 or 8
/// recipe slots (`CrafterBaseTE.createTier1/2/3`'s `supportedRecipes`, and the jar's own lang
/// lines "can handle up to 2/4/8 recipes at once").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrafterTier {
    /// `rftoolsutility:crafter1`, two recipes.
    Tier1,
    /// `rftoolsutility:crafter2`, four recipes.
    Tier2,
    /// `rftoolsutility:crafter3`, eight recipes.
    Tier3,
}

impl CrafterTier {
    /// The three tiers, low to high: the order the port registers, drops and lists them in.
    pub const ALL: [CrafterTier; 3] = [Self::Tier1, Self::Tier2, Self::Tier3];

    /// The block and item id of the tier (`CrafterModule.CRAFTER1..3`).
    #[must_use]
    pub fn block(self) -> &'static str {
        match self {
            Self::Tier1 => "rftoolsutility:crafter1",
            Self::Tier2 => "rftoolsutility:crafter2",
            Self::Tier3 => "rftoolsutility:crafter3",
        }
    }

    /// The block entity type name the port declares for the tier; the registry namespaces it
    /// to `<mod>:<kind>`, which is the block id ([`Self::block`]).
    #[must_use]
    pub fn kind(self) -> &'static str {
        match self {
            Self::Tier1 => "crafter1",
            Self::Tier2 => "crafter2",
            Self::Tier3 => "crafter3",
        }
    }

    /// The registry id a `minecraft:block_entity_data` payload on the tier's item carries
    /// (`TypedEntityData.loadInto` only loads data that names the block entity it becomes).
    #[must_use]
    pub fn type_id(self) -> &'static str {
        self.block()
    }

    /// `supportedRecipes`: how many recipes the tier keeps, and the count a slot past it is
    /// refused with.
    #[must_use]
    pub fn recipes(self) -> usize {
        match self {
            Self::Tier1 => 2,
            Self::Tier2 => 4,
            Self::Tier3 => 8,
        }
    }

    /// The tier's slot in [`Self::ALL`], which is also its slot in the port's own tables.
    #[must_use]
    pub fn index(self) -> usize {
        match self {
            Self::Tier1 => 0,
            Self::Tier2 => 1,
            Self::Tier3 => 2,
        }
    }

    /// The tier whose block is `block`, if any: the one lookup a drop, a command or a tick
    /// makes from a block id.
    #[must_use]
    pub fn from_block(block: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tier| tier.block() == block)
    }
}

/// `SpeedMode`: whether the crafter runs one operation a tick or five.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Speed {
    /// One operation per tick, upstream's default (`CrafterData.createDefault`).
    #[default]
    Slow,
    /// `FAST_OPERATIONS` operations per tick.
    Fast,
}

impl Speed {
    /// The name the machine's own setting uses (`SpeedMode.getSerializedName`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Speed::Slow => "Slow",
            Speed::Fast => "Fast",
        }
    }

    /// The speed a name from the harness names, case-insensitive; none for anything else.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text.to_ascii_lowercase().as_str() {
            "slow" => Some(Speed::Slow),
            "fast" => Some(Speed::Fast),
            _ => None,
        }
    }
}

/// A stack as the crafter's planning sees it: the item id and how many. Components are the
/// glue's business; a crafting operation only moves whole items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stack {
    /// `minecraft:oak_log`, `minecraft:oak_planks`, …
    pub item: String,
    /// How many items the slot holds.
    pub count: u32,
}

/// One cell of the operation's work grid and the buffer slot that feeds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Take {
    /// The work grid's cell, row-major, 0..9.
    pub cell: usize,
    /// The buffer slot the item comes out of.
    pub slot: usize,
}

/// `CraftMode`: where a crafted result is put (`CrafterBaseTE.placeResult`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CraftMode {
    /// The four output slots the automation takes from (upstream's `Ext` and `ExtC`).
    #[default]
    Ext,
    /// The input buffer, where the next recipe of the cycle can use it: upstream's chained
    /// crafting ("allows recipes to use the crafting results of previous steps").
    Int,
}

impl CraftMode {
    /// The name the machine's own setting uses (`CraftMode.getSerializedName`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            CraftMode::Ext => "Ext",
            CraftMode::Int => "Int",
        }
    }

    /// The craft mode a name from the harness names, case-insensitive; none for anything else.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text.to_ascii_lowercase().as_str() {
            "ext" => Some(CraftMode::Ext),
            "int" => Some(CraftMode::Int),
            _ => None,
        }
    }
}

/// The buffer slots a crafted result goes to: [`CraftMode::Int`]'s input buffer, which the next
/// recipe of the cycle reads, or [`CraftMode::Ext`]'s four output slots.
#[must_use]
pub fn result_range(mode: CraftMode) -> std::ops::Range<usize> {
    match mode {
        CraftMode::Int => BUFFER_IN..BUFFER_IN + BUFFER_IN_SLOTS,
        CraftMode::Ext => BUFFER_OUT..BUFFER_OUT + BUFFER_OUT_SLOTS,
    }
}

/// How many operations one tick runs: one in slow mode, [`FAST_OPERATIONS`] in fast, and never
/// more than the energy held pays for (`CrafterBaseTE.tickServer`).
#[must_use]
pub fn steps(speed: Speed, energy: i32) -> i32 {
    let wanted = match speed {
        Speed::Slow => 1,
        Speed::Fast => FAST_OPERATIONS,
    };
    wanted.min(energy.max(0) / RF_PER_OPERATION.max(1))
}

/// The plan for one operation: which buffer slot feeds each cell of the 3x3 work grid, in
/// cell order (`CrafterBaseTE.testAndConsume`). A take's `slot` is an index into `buffer` (the
/// caller's input buffer slice), not a world slot. `cells` holds, for each of the nine cells, the
/// item ids the recipe accepts there (an empty list for a cell the recipe leaves empty).
///
/// Upstream splits one item per cell out of the first slot that still holds more than `keep`
/// *after the cells already fed*, so one slot of four planks feeds a recipe that wants four
/// (this is what makes chained crafting work); `keep_one` (`KeepMode.KEEP`) leaves the last item
/// of a slot in place. None when the buffer cannot supply every filled cell.
#[must_use]
pub fn plan(
    cells: &[Vec<String>; 9],
    buffer: &[Option<Stack>],
    keep_one: bool,
) -> Option<Vec<Take>> {
    let keep = u32::from(keep_one);
    let mut left: Vec<u32> = buffer
        .iter()
        .map(|slot| slot.as_ref().map_or(0, |stack| stack.count))
        .collect();
    let mut takes = Vec::new();
    for (cell, accepted) in cells.iter().enumerate() {
        if accepted.is_empty() {
            continue;
        }
        let found = buffer.iter().enumerate().find(|(slot, stack)| {
            let Some(stack) = stack else {
                return false;
            };
            left[*slot] > keep && accepted.contains(&stack.item)
        });
        let (slot, _) = found?;
        left[slot] -= 1;
        takes.push(Take { cell, slot });
    }
    (!takes.is_empty()).then_some(takes)
}

/// Take one item per planned cell out of `buffer` (`testAndConsume`'s `split(1)`), answering
/// whether every planned take happened.
pub fn consume(takes: &[Take], buffer: &mut [Option<Stack>], keep_one: bool) -> bool {
    if takes.is_empty() {
        return false;
    }
    let keep = u32::from(keep_one);
    for take in takes {
        let Some(Some(stack)) = buffer.get_mut(take.slot) else {
            return false;
        };
        if stack.count <= keep {
            return false;
        }
        stack.count -= 1;
        if stack.count == 0 {
            buffer[take.slot] = None;
        }
    }
    true
}

/// The energy a tick's cycles cost: one cycle runs each taught recipe once and costs
/// [`RF_PER_OPERATION`] (`CrafterBaseTE.tickServer`'s `rf * i`, `i` the cycles run).
#[must_use]
pub fn spend(cycles: i32) -> i32 {
    cycles.max(0) * RF_PER_OPERATION
}

/// Where each of `stacks` lands in the output buffer, in order: the index into `out` per stack
/// (the caller adds its own base slot), or none when the buffer has no room for all of them
/// (`InventoryTools.insertItemRanged` over the four output slots). `max_of` is the item's own
/// stack limit.
#[must_use]
pub fn placements(
    stacks: &[Stack],
    out: &[Option<Stack>],
    max_of: &dyn Fn(&str) -> u32,
) -> Option<Vec<usize>> {
    let mut room: Vec<Option<Stack>> = out.to_vec();
    let mut slots = Vec::with_capacity(stacks.len());
    for stack in stacks {
        let limit = max_of(&stack.item).max(1);
        // `InventoryTools.insertItemRanged` merges into a slot that already holds the item
        // first, then takes an empty one; a stack larger than the limit never fits.
        let merge = room.iter().position(|slot| {
            slot.as_ref().is_some_and(|held| {
                held.item == stack.item && held.count.saturating_add(stack.count) <= limit
            })
        });
        let target = match merge {
            Some(slot) => slot,
            None => {
                if stack.count > limit {
                    return None;
                }
                room.iter().position(Option::is_none)?
            }
        };
        match &mut room[target] {
            Some(held) => held.count += stack.count,
            empty @ None => {
                *empty = Some(stack.clone());
            }
        }
        slots.push(target);
    }
    Some(slots)
}

// ---------------------------------------------------------------------------
// Slice 4: the spawner (`SpawnerTileEntity`, `SpawnerConfiguration`, `SpawnerRecipes`)
// ---------------------------------------------------------------------------

/// `SpawnerConfiguration.SPAWNER_MAXENERGY`: the spawner's energy buffer.
pub const SPAWNER_CAPACITY: i32 = 200_000;
/// `SpawnerConfiguration.SPAWNER_RECEIVEPERTICK`: the most one call may fill.
pub const SPAWNER_RECEIVE: i32 = 2_000;

/// One mob's spawner recipe (`SpawnerRecipes.MobData`): the entity it spawns, the RF one
/// spawn costs (`spawnRf`), the three matter amounts it wants (`item1..3.amount`), and the
/// three material sources those types accept (`item1..3.object`, which a matter beamer matches
/// what it sends against).
///
/// Upstream keys its table by entity id (`SpawnerRecipes.mobData`, filled from the
/// `rftoolsutility:spawner` recipe files), so the mob a machine spawns is the recipe's own
/// entity: the setting is which recipe the machine holds.
#[derive(Debug, Clone, PartialEq)]
pub struct MobRecipe {
    /// `minecraft:zombie`, the recipe's `entity`.
    pub entity: String,
    /// The recipe's `power`: FE one spawn costs.
    pub power: i32,
    /// The recipe's `item1..3` amounts: the matter one spawn consumes.
    pub matter: [f32; 3],
    /// The recipe's `item1..3` material sources, one list per matter type; an empty list is
    /// upstream's "living?" form (`SpawnerRecipes.MobSpawnAmount.match`).
    pub objects: [Vec<MatterSource>; 3],
}

/// The recipe that spawns `mob` (`SpawnerRecipes.getMobData`, a lookup by entity id).
#[must_use]
pub fn recipe_for<'a>(recipes: &'a [MobRecipe], mob: &str) -> Option<&'a MobRecipe> {
    recipes.iter().find(|recipe| recipe.entity == mob)
}

/// What one spawn leaves in the buffer (`SpawnerTileEntity.tickServer`: the buffer must
/// cover the recipe's `power`, and the spawn is paid for once).
///
/// None when the machine has no cost to charge — a mob with no recipe, or data a hand-made
/// item wrote — so a machine cannot spawn for free; every carried recipe costs 100 FE or
/// more.
#[must_use]
pub fn spawn_once(energy: i32, cost: i32) -> Option<i32> {
    (cost > 0 && energy >= cost).then(|| energy - cost)
}

/// `SpawnerConfiguration.maxMatterStorage` (`64 * 100`): the most one matter type holds
/// (`addMatter` clamps a beamer's send to it).
pub const MATTER_STORAGE: f32 = 6_400.0;

/// Whether every one of the recipe's three matter amounts is in store
/// (`SpawnerTileEntity.tickServer`: "Not enough material yet" for any type short).
#[must_use]
pub fn matter_ready(needs: [f32; 3], held: [f32; 3]) -> bool {
    needs.iter().zip(held).all(|(need, held)| held >= *need)
}

/// What one spawn leaves in the three stores (`withMatter(i, getMatter(i) - item(i).amount)`).
#[must_use]
pub fn spend_matter(held: [f32; 3], needs: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|index| (held[index] - needs[index]).max(0.0))
}

/// What one spawn leaves in the machine — the energy and the three matter stores — or none
/// when it cannot spawn yet.
///
/// Upstream checks the matter first and the power second, and spends neither until both are
/// there (`SpawnerTileEntity.tickServer`), so a machine with the power but no matter keeps its
/// buffer.
#[must_use]
pub fn spawn_cycle(
    energy: i32,
    cost: i32,
    needs: [f32; 3],
    held: [f32; 3],
) -> Option<(i32, [f32; 3])> {
    if !matter_ready(needs, held) {
        return None;
    }
    let left = spawn_once(energy, cost)?;
    Some((left, spend_matter(held, needs)))
}

/// What a matter beamer's send adds to one store (`SpawnerTileEntity.addMatter`), capped at
/// [`MATTER_STORAGE`]; a negative amount drains the store.
///
/// Upstream adds `units * factor * 3 / (3 - infusion)` — the beamer's item match factor and its
/// own infusing bonus. This port carries no beamer and no infusable path, so the units arrive
/// already scaled: the rule here is the accumulation and the cap.
#[must_use]
pub fn add_matter(held: f32, units: f32) -> f32 {
    (held + units).clamp(0.0, MATTER_STORAGE)
}

/// Where a spawn from `pos` facing `facing` puts the mob: the neighbouring block in that
/// direction, centred on x and z (`SpawnerTileEntity.tickServer`: the `facing` block state's
/// `getNormal()` offset, then `moveTo(sx + 0.5, sy, sz + 0.5)`).
///
/// None for a direction the port's four-way facing does not have.
#[must_use]
pub fn spawn_at(pos: [i32; 3], facing: &str) -> Option<[f64; 3]> {
    let [x, y, z] = pos;
    let (x, z) = match facing {
        "north" => (x, z - 1),
        "south" => (x, z + 1),
        "east" => (x + 1, z),
        "west" => (x - 1, z),
        _ => return None,
    };
    Some([f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5])
}

// ---------------------------------------------------------------------------
// Slice 8: the matter beamer (`MatterBeamerTileEntity`, `SpawnerConfiguration`)
// ---------------------------------------------------------------------------

/// `SpawnerConfiguration.BEAMER_MAXENERGY`: the beamer's energy buffer.
pub const BEAMER_CAPACITY: i32 = 200_000;
/// `SpawnerConfiguration.BEAMER_RECEIVEPERTICK`: the most one call may fill.
pub const BEAMER_RECEIVE: i32 = 1_000;
/// `SpawnerConfiguration.beamRfPerObject`: the FE one beamed item costs.
pub const BEAM_RF_PER_OBJECT: i32 = 2_000;
/// `SpawnerConfiguration.beamBlocksPerSend`: the items one send moves. Upstream multiplies it by
/// its infusing bonus (`(int)(beamBlocksPerSend * (1.01 + infused * 2.0))`); this port carries no
/// infusable path, so the uninfused value (1) is the rule.
pub const BEAM_BLOCKS_PER_SEND: i32 = 1;
/// `SpawnerConfiguration.maxBeamDistance`: the farthest a wrench may link two blocks, in blocks
/// (upstream compares the `Vec3`s of the two block coordinates).
pub const MAX_BEAM_DISTANCE: f64 = 8.0;
/// `MatterBeamerTileEntity.TICKTIME`: the ticks between two sends.
pub const BEAM_TICKTIME: i64 = 20;

/// `SpawnerRecipes.MobSpawnAmount.match`'s factor for a `living/highyield` item.
pub const HIGH_YIELD: f32 = 1.5;
/// …for a `living/averageyield` item.
pub const AVERAGE_YIELD: f32 = 1.0;
/// …for a `living/lowyield` item.
pub const LOW_YIELD: f32 = 0.5;

/// One `item1..3.object` entry: the item or tag a recipe's matter type accepts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatterSource {
    /// `{"item": "minecraft:rotten_flesh"}`.
    Material(String),
    /// `{"tag": "c:rods/blaze"}` (the `#` belongs to the JSON spelling, not to the id).
    Tagged(String),
}

/// What one beamer send does (`MatterBeamerTileEntity.tickServer`): which store the item feeds,
/// how many items move, what it costs, and what that store gains.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BeamSend {
    /// The recipe's matter type the item feeds (`materialType`, 0..3).
    pub index: usize,
    /// The items one send moves (`numblocks`).
    pub blocks: i32,
    /// The FE the send costs (`rf`).
    pub rf: i32,
    /// What the store gains: `blocks * factor` (`m * factor * 3 / (3 - infused)`, infusion 0).
    pub matter: f32,
}

/// The matter type `item` feeds among a recipe's three `item1..3`, and the yield factor it
/// carries (`SpawnerRecipes.MobSpawnAmount.match`), or None when the recipe does not take it.
///
/// A non-empty `object` is an item or a tag and yields 1.0. The empty form is upstream's
/// "living?": the factor comes from the `living/*` tags ([`HIGH_YIELD`], [`AVERAGE_YIELD`],
/// [`LOW_YIELD`]), which the caller reads through `living_yield`. A living item in none of them
/// yields 0.0; upstream accepts it and consumes the item and the FE for no matter, and the port
/// refuses it instead (the upstream defect this slice fixes).
#[must_use]
pub fn matter_for(
    objects: &[Vec<MatterSource>; 3],
    item: &str,
    in_tag: impl Fn(&str, &str) -> bool,
    living_yield: impl Fn(&str) -> f32,
) -> Option<(usize, f32)> {
    for (index, sources) in objects.iter().enumerate() {
        if sources.is_empty() {
            // Upstream's empty `object` is "living?": the yield tag decides the factor, and an
            // item in none of them is the zero-yield refusal above.
            let factor = living_yield(item);
            return (factor > 0.0).then_some((index, factor));
        }
        if sources.iter().any(|source| match source {
            MatterSource::Material(id) => id == item,
            MatterSource::Tagged(tag) => in_tag(item, tag),
        }) {
            return Some((index, 1.0));
        }
    }
    None
}

/// The items one send moves: at most [`BEAM_BLOCKS_PER_SEND`], and never more than the stack
/// holds (`numblocks = Math.min(maxblocks, itemStack.getCount())`).
#[must_use]
pub fn beam_blocks(count: i32) -> i32 {
    count.clamp(0, BEAM_BLOCKS_PER_SEND)
}

/// The FE one send costs (`beamRfPerObject * numblocks`, uninfused).
#[must_use]
pub fn beam_cost(blocks: i32) -> i32 {
    BEAM_RF_PER_OBJECT.saturating_mul(blocks)
}

/// One send, or None when the recipe does not take the item, the slot is empty, or the buffer
/// does not cover its cost.
///
/// The caller writes the store only when this answered. Upstream consumes the FE *before*
/// asking `addMatter` and so burns it when the item is refused; the port spends both or
/// neither (the upstream defect this slice fixes).
#[must_use]
pub fn beam_send(
    objects: &[Vec<MatterSource>; 3],
    item: &str,
    count: i32,
    energy: i32,
    in_tag: impl Fn(&str, &str) -> bool,
    living_yield: impl Fn(&str) -> f32,
) -> Option<BeamSend> {
    let (index, factor) = matter_for(objects, item, in_tag, living_yield)?;
    let blocks = beam_blocks(count);
    if blocks == 0 {
        return None;
    }
    let rf = beam_cost(blocks);
    (energy >= rf).then_some(BeamSend {
        index,
        blocks,
        rf,
        matter: blocks as f32 * factor,
    })
}

/// Whether a wrench may link a beamer at `from` to a destination at `to`
/// (`SpawnerTileEntity.useWrench`: the distance between the two blocks, [`MAX_BEAM_DISTANCE`]).
#[must_use]
pub fn beam_reach(from: [i32; 3], to: [i32; 3]) -> bool {
    let square: f64 = (0..3)
        .map(|axis| {
            let delta = f64::from(to[axis]) - f64::from(from[axis]);
            delta * delta
        })
        .sum();
    square.sqrt() <= MAX_BEAM_DISTANCE
}

/// Whether `game_time` is a send tick (`MatterBeamerTileEntity.TICKTIME`, 20): the tick's own
/// clock instead of a saved counter, so a tick that sends nothing writes nothing.
#[must_use]
pub fn beam_due(game_time: i64) -> bool {
    game_time.rem_euclid(BEAM_TICKTIME) == 0
}

// ---------------------------------------------------------------------------
// Slice 9: the matter transmitter / receiver / booster (the teleporter family)
// ---------------------------------------------------------------------------

/// `TeleportConfiguration.TRANSMITTER_MAXENERGY`: the transmitter's buffer.
pub const TRANSMITTER_CAPACITY: i32 = 200_000;
/// `TeleportConfiguration.TRANSMITTER_RECEIVEPERTICK`: the most a fill call may add.
pub const TRANSMITTER_RECEIVE: i32 = 1_000;
/// `TeleportConfiguration.RECEIVER_MAXENERGY`: the receiver's buffer.
pub const RECEIVER_CAPACITY: i32 = 100_000;
/// `TeleportConfiguration.RECEIVER_RECEIVEPERTICK`.
pub const RECEIVER_RECEIVE: i32 = 500;
/// `rfDialedConnectionPerTick`: what a dialed-but-idle transmitter burns each tick.
pub const DIAL_IDLE_RF: i32 = 10;
/// `rfStartTeleportLocal`: the base start cost of a teleport in one dimension.
pub const START_LOCAL_RF: i32 = 5_000;
/// `rfStartTeleportDim`: the flat start cost of a cross-dimension teleport, and the cap on a
/// local one's distance term.
pub const START_DIM_RF: i32 = 100_000;
/// `rfStartTeleportDist`: the RF per block of a local teleport.
pub const START_DIST_RF: i32 = 10;
/// `rfTeleportPerTick`: what each in-transit tick costs.
pub const RF_PER_TICK: i32 = 500;
/// `rfPerTeleportReceiver`: the power a receiver needs to be ready (`MatterReceiverTileEntity.checkStatus`).
pub const RECEIVER_MIN_RF: i32 = 5_000;
/// `rfBoostedTeleport`: the extra cost of a boosted (adjacent-matter-booster) teleport.
pub const BOOST_RF: i32 = 20_000;
/// `timeTeleportBaseLocal`: base ticks of an in-dimension teleport.
pub const TIME_LOCAL: i32 = 5;
/// `timeTeleportBaseDim`: ticks of a cross-dimension teleport.
pub const TIME_DIM: i32 = 50;
/// `timeTeleportDist`: the divisor of the local distance term (`dist * TIME_DIST / 1000`).
pub const TIME_DIST: i32 = 10;

/// A dialed destination: the dimension id and the receiver block coordinate
/// (`TeleportDestination` — a `GlobalPos` and its name/access data).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Destination {
    pub dimension: String,
    pub pos: [i32; 3],
}

/// The start cost (`TeleportationTools.calculateRFCost`): a flat [`START_DIM_RF`] across
/// dimensions; in one dimension `START_LOCAL_RF + START_DIST_RF * dist`, capped at `START_DIM_RF`.
#[must_use]
pub fn start_cost(from: [i32; 3], to: [i32; 3], same_dim: bool) -> i32 {
    if !same_dim {
        return START_DIM_RF;
    }
    let dist = distance(from, to);
    (START_LOCAL_RF + START_DIST_RF * dist as i32).min(START_DIM_RF)
}

/// `Vec3.distanceTo` of two block coordinates, truncated as upstream casts it to `int`.
fn distance(from: [i32; 3], to: [i32; 3]) -> f64 {
    let square: f64 = (0..3)
        .map(|axis| {
            let delta = f64::from(to[axis]) - f64::from(from[axis]);
            delta * delta
        })
        .sum();
    square.sqrt()
}

/// The teleport duration in ticks (`TeleportationTools.calculateTime`): [`TIME_DIM`] across
/// dimensions; in one dimension `TIME_LOCAL + TIME_DIST * dist / 1000`, capped at `TIME_DIM`.
#[must_use]
pub fn start_time(from: [i32; 3], to: [i32; 3], same_dim: bool) -> i32 {
    if !same_dim {
        return TIME_DIM;
    }
    let dist = distance(from, to) as i32;
    (TIME_LOCAL + TIME_DIST * dist / 1_000).min(TIME_DIM)
}

/// A receiver is ready when the two blocks above it are clear and its buffer holds at least
/// [`RECEIVER_MIN_RF`] (`MatterReceiverTileEntity.checkStatus`).
#[must_use]
pub fn receiver_ready(clear_above: bool, energy: i32) -> bool {
    clear_above && energy >= RECEIVER_MIN_RF
}

/// Whether a player's feet are inside the transmitter's beam
/// (`MatterTransmitterTileEntity.createBeamBox`: x..x+1, y+1..y+3, z..z+1).
#[must_use]
pub fn in_beam(block: [i32; 3], feet: [f64; 3]) -> bool {
    let [x, y, z] = block.map(f64::from);
    feet[0] >= x
        && feet[0] < x + 1.0
        && feet[1] >= y + 1.0
        && feet[1] < y + 3.0
        && feet[2] >= z
        && feet[2] < z + 1.0
}

/// Charge one in-transit tick: `Some(left)` when the buffer covers [`RF_PER_TICK`], `None`
/// when it is short (upstream's `handleEnergyShortage`).
#[must_use]
pub fn charge_tick(energy: i32) -> Option<i32> {
    (energy >= RF_PER_TICK).then_some(energy - RF_PER_TICK)
}

// Slice 41: the charged porter (`ChargedPorterItem`/`ChargedPorterData`). Upstream stores the
// receiver's destination *id*; this port has no destination registry (the slice-9 deviation), so
// the item carries the direct [`Destination`] the slice-9 dial writes — upstream's own fallback
// when a coordinate has no registry id.

/// `TeleportConfiguration.CHARGEDPORTER_MAXENERGY`: the porter's buffer.
pub const PORTER_CAPACITY: i32 = 200_000;
/// `TeleportConfiguration.CHARGEDPORTER_RECEIVEPERTICK`: the most one receive call may add.
pub const PORTER_RECEIVE: i32 = 2_000;
/// `TeleportConfiguration.ADVANCED_CHARGEDPORTER_MAXENERGY`
/// (`advancedChargedPorterMaxRF`, default 1,000,000): the advanced porter's buffer.
pub const ADVANCED_PORTER_CAPACITY: i32 = 1_000_000;
/// `TeleportConfiguration.advancedSpeedBonus` (default 4): the advanced porter's
/// `getSpeedBonus`, the divisor of its `calculateTime` countdown.
pub const ADVANCED_PORTER_SPEED_BONUS: i32 = 4;
/// `AdvancedChargedPorterItem.MAXTARGETS`: slots in the advanced porter's target list.
pub const ADVANCED_MAX_TARGETS: usize = 8;

/// What a charged porter carries on its stack (`ChargedPorterData`): the stored energy, the
/// dialed target and the countdown to the teleport. The fresh porter is `(0, none, -1)`
/// (`ChargedPorterData.createDefault`). Slice 42 adds the advanced variant's stored-target
/// list (`targets`, upstream's `List<Integer>targets`): eight slots, `None` where upstream
/// pads `-1`; the basic porter leaves them holes and only ever reads `target` (the selected
/// destination, upstream's `currentTarget`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PorterData {
    pub energy: i32,
    pub target: Option<Destination>,
    pub targets: Vec<Option<Destination>>,
    pub timer: i32,
}

impl Default for PorterData {
    fn default() -> Self {
        PorterData {
            energy: 0,
            target: None,
            targets: vec![None; ADVANCED_MAX_TARGETS],
            timer: -1,
        }
    }
}

/// One countdown step of `ChargedPorterItem.inventoryTick`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PorterTick {
    /// No teleport is counting down (`tpTimer < 0`): nothing changed.
    Idle,
    /// The countdown is still running; `timer` ticks remain.
    Counting,
    /// The countdown reached zero this tick (the timer is reset to -1): teleport now.
    Ready,
}

/// The porter's start cost: the transmitter's [`start_cost`] marked up by half
/// (`cost *= 1.5f` in `ChargedPorterItem.startTeleport`, truncated as the float assignment
/// truncates).
#[must_use]
pub fn porter_cost(from: [i32; 3], to: [i32; 3], same_dim: bool) -> i32 {
    // Java: `int cost = calculateRFCost(...); cost *= 1.5f;` — the float multiply truncates
    // back to int. Costs are never negative here, so the cast is the truncation.
    ((start_cost(from, to, same_dim) as f32) * 1.5) as i32
}

/// Try to start a teleport (`ChargedPorterItem.startTeleport`): with no target, a countdown
/// already running, or less energy than [`porter_cost`], nothing is spent and `None` answers.
/// Otherwise the cost is spent at once (`extractEnergyNoMax`) and `Some(ticks)` answers with
/// the countdown `calculateTime / 1` (the basic porter's speed bonus is 1).
pub fn porter_start(data: &mut PorterData, from: [i32; 3], same_dim: bool) -> Option<i32> {
    porter_start_bonus(data, from, same_dim, 1)
}

/// One `inventoryTick` countdown step: above -1 the timer drops by one; reaching zero resets
/// it to -1 and answers [`PorterTick::Ready`].
pub fn porter_tick(data: &mut PorterData) -> PorterTick {
    if data.timer < 0 {
        return PorterTick::Idle;
    }
    data.timer -= 1;
    if data.timer <= 0 {
        data.timer = -1;
        PorterTick::Ready
    } else {
        PorterTick::Counting
    }
}

/// Fill the porter (`ChargedPorterItem.receiveEnergyL`): at most [`PORTER_RECEIVE`] and at most
/// the room left, clamped to the buffer; answers what actually went in.
pub fn porter_receive(data: &mut PorterData, amount: i32) -> i32 {
    porter_receive_tiered(data, amount, PORTER_CAPACITY)
}

/// Fill a porter against an explicit buffer ([`ADVANCED_PORTER_CAPACITY`] for the advanced
/// variant): the per-call [`PORTER_RECEIVE`] is shared (`ChargedPorterItem`'s constructor
/// reads the one `CHARGEDPORTER_RECEIVEPERTICK` for both tiers).
#[must_use]
pub fn porter_receive_tiered(data: &mut PorterData, amount: i32, capacity: i32) -> i32 {
    let went = amount
        .clamp(0, PORTER_RECEIVE)
        .min(capacity.saturating_sub(data.energy).max(0));
    data.energy += went;
    went
}

/// Start a teleport at an explicit speed bonus (`ChargedPorterItem.startTeleport` with
/// `getSpeedBonus`): the countdown is `calculateTime / speed_bonus`, integer division.
/// A bonus below 1 counts as 1 (upstream's config range starts at 0, where the Java
/// division would throw; the port refuses the crash).
#[must_use]
pub fn porter_start_bonus(
    data: &mut PorterData,
    from: [i32; 3],
    same_dim: bool,
    speed_bonus: i32,
) -> Option<i32> {
    let target = data.target.as_ref()?;
    if data.timer >= 0 {
        return None;
    }
    let cost = porter_cost(from, target.pos, same_dim);
    if cost > data.energy {
        return None;
    }
    data.energy -= cost.min(data.energy);
    let ticks = start_time(from, target.pos, same_dim) / speed_bonus.max(1);
    data.timer = ticks;
    Some(ticks)
}

/// The outcome of storing a destination on the advanced porter
/// (`AdvancedChargedPorterItem.selectOnReceiver`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PorterAdd {
    /// Stored in the first free slot; answers its index.
    Added { index: usize },
    /// The destination was already stored; nothing changed.
    AlreadyPresent,
    /// All eight slots are filled; nothing changed.
    Full,
}

/// Store a dialed destination in the advanced porter's target list: a duplicate changes
/// nothing, the first hole takes it, and a porter with no selected target selects it.
pub fn porter_add_target(data: &mut PorterData, destination: &Destination) -> PorterAdd {
    if data
        .targets
        .iter()
        .any(|slot| slot.as_ref() == Some(destination))
    {
        return PorterAdd::AlreadyPresent;
    }
    // Slots may have been decoded short; the list is eight wide by construction.
    data.targets.resize(ADVANCED_MAX_TARGETS, None);
    match data.targets.iter().position(|slot| slot.is_none()) {
        Some(index) => {
            data.targets[index] = Some(destination.clone());
            if data.target.is_none() {
                data.target = Some(destination.clone());
            }
            PorterAdd::Added { index }
        }
        None => PorterAdd::Full,
    }
}

/// Cycle the selected target among the stored list (`PorterTools.cycleDestination`):
/// scan the eight slots twice (forward `i % 8`, backward `(16 - i) % 8`), arming when a
/// slot equals the current target and selecting the next slot that is filled and
/// resolvable. Answers whether the selection was (re)written; with no current target
/// nothing is ever armed, so the selection stays empty.
#[must_use]
pub fn porter_cycle(data: &mut PorterData, next: bool, resolvable: &[bool]) -> bool {
    data.targets.resize(ADVANCED_MAX_TARGETS, None);
    // `donext`: 0 = still looking for the current target, 1 = armed by it,
    // 2 = the next resolvable slot after it has been selected.
    let mut donext = 0;
    for i in 0..ADVANCED_MAX_TARGETS * 2 {
        let index = if next {
            i % ADVANCED_MAX_TARGETS
        } else {
            (ADVANCED_MAX_TARGETS * 2 - i) % ADVANCED_MAX_TARGETS
        };
        let Some(slot) = data.targets[index].clone() else {
            continue;
        };
        if !resolvable.get(index).copied().unwrap_or(false) {
            continue;
        }
        if donext == 1 {
            data.target = Some(slot);
            return true;
        }
        if data.target.as_ref() == Some(&slot) {
            donext = 1;
        }
    }
    false
}

// Slice 43: the syringe (`SyringeItem`/`SyringeData`). A left-click on a living entity captures
// its essence: a new mob stores level 1, the same mob increments up to
// `SpawnerConfiguration.maxMobInjections` (default 10). A full syringe (level 10) is what the
// spawner slot and the syringe module recipes accept.

/// `SpawnerConfiguration.maxMobInjections` (default 10): the injections a full extraction takes.
pub const MAX_MOB_INJECTIONS: i32 = 10;

/// What a syringe carries on its stack (`SyringeData`): the captured mob id and the injection
/// level. The fresh default is `(None, -1)` (`SyringeData.createDefault`); a stack with no
/// component at all is the glue's `None`, and capture starts it from `(None, 0)` upstream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyringeData {
    pub mob: Option<String>,
    pub level: i32,
}

impl Default for SyringeData {
    fn default() -> Self {
        SyringeData {
            mob: None,
            level: -1,
        }
    }
}

/// One capture (`SyringeItem.onLeftClickEntity`): `target` is the clicked living entity's type
/// id, `None` for a non-living target. A non-living or empty target changes nothing. A
/// different mob than the stored one stores it at level 1; the same mob increments (a stored
/// -1 counts as 0 first), capped at [`MAX_MOB_INJECTIONS`]. Answers whether the data changed.
pub fn syringe_capture(data: &mut SyringeData, target: Option<&str>) -> bool {
    let Some(target) = target.filter(|target| !target.is_empty()) else {
        return false;
    };
    if data.mob.as_deref() == Some(target) {
        let level = if data.level == -1 { 0 } else { data.level };
        let next = (level + 1).min(MAX_MOB_INJECTIONS);
        if next == data.level {
            return false;
        }
        data.level = next;
    } else {
        data.mob = Some(target.to_owned());
        data.level = 1;
    }
    true
}

/// The essence percent `SyringeItem.getLevel` shows: `level * 100 / maxMobInjections`
/// (integer division; a stored -1 reads -10, as upstream's arithmetic does).
#[must_use]
pub fn syringe_percent(level: i32) -> i32 {
    level * 100 / MAX_MOB_INJECTIONS
}

/// Whether the syringe is full (`SpawnerTileEntity.testSyringe`): a mob is stored at at least
/// [`MAX_MOB_INJECTIONS`].
#[must_use]
pub fn syringe_is_full(data: &SyringeData) -> bool {
    data.mob.is_some() && data.level >= MAX_MOB_INJECTIONS
}

/// Whether the syringe satisfies a syringe module recipe for `mob`
/// (`SyringeBasedRecipe.matches`): the stored mob is the recipe's mob at percent ≥ 100.
#[must_use]
/// Slice 46: a syringe module recipe's grid match (`SyringeBasedRecipe.matches:62-80`):
/// the shaped pattern (item ids per cell, `None` for an empty cell) plus the
/// syringe cell holding a syringe whose mob is the recipe's mob at percent ≥ 100.
/// Tag cells are carried as `tag:<id>` markers the grid ids never equal, so a
/// recipe naming a tag cell (blindness) cannot match here — the precise
/// sub-block recorded in the slice-46 gate.
pub fn syringe_recipe_matches(
    cells: &[Option<String>],
    syringe_index: usize,
    mob: &str,
    grid: &[Option<&str>],
    syringe: Option<&SyringeData>,
) -> bool {
    if cells.len() != grid.len() || syringe_index >= cells.len() {
        return false;
    }
    for (index, (want, got)) in cells.iter().zip(grid.iter()).enumerate() {
        if index == syringe_index {
            if *got != Some("rftoolsutility:syringe") {
                return false;
            }
        } else if want.as_deref() != *got {
            return false;
        }
    }
    match syringe {
        Some(data) => syringe_matches_recipe(data, mob),
        None => false,
    }
}

/// Slice 47/51/52: which screen module kind a slot carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScreenModuleKind {
    /// `TextScreenModule` (slice 47).
    #[default]
    Text,
    /// `RedstoneScreenModule` (slice 51).
    Redstone,
    /// `ClockScreenModule` (slice 52).
    Clock,
    /// `CounterScreenModule` (slice 53).
    Counter,
    /// `EnergyBarScreenModule` (slice 54).
    Energy,
    /// `FluidBarScreenModule` (slice 55).
    Fluid,
    /// `InventoryScreenModule` (slice 56).
    Inventory,
    /// `MachineInformationScreenModule` (slice 57).
    MachineInfo,
    /// `ButtonScreenModule` (slice 58).
    Button,
}

/// Slice 54: the face a screen module reaches its target through
/// (`EnergyBarScreenModule.side`, upstream's `Direction`; its `DEFAULT` is
/// `Direction.DOWN`). The readout and the capability lookup use it as the
/// target block's face.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ModuleSide {
    /// `Direction.DOWN`, upstream's default.
    #[default]
    Down,
    Up,
    North,
    South,
    West,
    East,
}

impl ModuleSide {
    /// The six faces, in the pin `Direction` order (`Down`, `Up`, `North`,
    /// `South`, `West`, `East`), which is also the saved int order.
    pub const ALL: [Self; 6] = [
        Self::Down,
        Self::Up,
        Self::North,
        Self::South,
        Self::West,
        Self::East,
    ];

    /// The side's name in the command and the readout.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Down => "down",
            Self::Up => "up",
            Self::North => "north",
            Self::South => "south",
            Self::West => "west",
            Self::East => "east",
        }
    }

    /// The side a saved int names (`None` for anything outside 0..6, which
    /// reads as the default).
    #[must_use]
    pub fn from_index(index: i32) -> Option<Self> {
        usize::try_from(index)
            .ok()
            .and_then(|index| Self::ALL.get(index).copied())
    }

    /// The saved int (`Direction`'s pin order).
    #[must_use]
    pub fn index(self) -> i32 {
        match self {
            Self::Down => 0,
            Self::Up => 1,
            Self::North => 2,
            Self::South => 3,
            Self::West => 4,
            Self::East => 5,
        }
    }

    /// Slice 65: the face opposite this one (`Direction.getOpposite`).
    #[must_use]
    pub fn opposite(self) -> Self {
        match self {
            Self::Down => Self::Up,
            Self::Up => Self::Down,
            Self::North => Self::South,
            Self::South => Self::North,
            Self::West => Self::East,
            Self::East => Self::West,
        }
    }

    /// Slice 65: the block offset this face names (`Direction`'s normal).
    #[must_use]
    pub fn offset(self) -> [i32; 3] {
        match self {
            Self::Down => [0, -1, 0],
            Self::Up => [0, 1, 0],
            Self::North => [0, 0, -1],
            Self::South => [0, 0, 1],
            Self::West => [-1, 0, 0],
            Self::East => [1, 0, 0],
        }
    }
}

/// Slice 47: the screen's text module (`TextScreenModule`, upstream's
/// `record (line, color, align, large)` with `DEFAULT ("", 0xffffff, LEFT, false)`).
/// Slice 51 adds the redstone module (`RedstoneScreenModule`): a channel
/// reference and its display mode, resolved against the world's channel table
/// when the screen is read. Alignment is stored (`left` here) for readout
/// fidelity; the remaining 27 module kinds are the gap list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScreenModule {
    pub kind: ScreenModuleKind,
    pub line: String,
    pub color: u32,
    pub align_left: bool,
    pub large: bool,
    /// The redstone module's channel (`-1` upstream is the block-monitor mode,
    /// written by [`screen_set_redstone_monitor`]).
    pub channel: i32,
    /// The redstone module's display mode: the exact value instead of on/off.
    pub analog: bool,
    /// Slice 53: the counter module's referenced counter block
    /// (`CounterScreenModule.pos`; `None` is upstream's invalid position).
    pub target: Option<[i32; 3]>,
    /// Slice 54: the energy module's target face
    /// (`EnergyBarScreenModule.side`).
    pub side: ModuleSide,
    /// Slice 56: the inventory module's four configured slot indices
    /// (`InventoryScreenModule.slot1..slot4`; upstream's `DEFAULT` is -1 for
    /// each, the empty cell).
    pub slots: [i32; 4],
    /// Slice 57: the machine information module's selected information tag
    /// (`MachineInformationScreenModule.tag`, an index into the target
    /// machine's own tag list; this port's fixed list is 0 = stored energy,
    /// 1 = buffer capacity, 2 = charge progress).
    pub tag: i32,
    /// Slice 58: the button module's toggle mode
    /// (`ButtonScreenModule.toggle`): a toggle press flips the channel between
    /// 0 and 15, a non-toggle press is 15 while the button is held.
    pub toggle: bool,
    /// Slice 58: the button module's mouse-down state for a non-toggle press
    /// (upstream's client-side `activated`): the first press holds the channel
    /// at 15, the next press is the release that clears it to 0.
    pub held: bool,
    /// Slice 59/60/61: the plus variant of the module (`GenericModuleItem.
    /// isPlusModule`, true for the `energyplus_module`, `fluidplus_module` and
    /// `counterplus_module` items): its `validate` is always active and the
    /// controller charges five times its per-tick cost
    /// (`ScreenTileEntity.java:660-663`).
    pub plus: bool,
}

impl Default for ScreenModule {
    fn default() -> Self {
        Self {
            kind: ScreenModuleKind::Text,
            line: String::new(),
            color: 0x00ff_ffff,
            align_left: true,
            large: false,
            channel: REDSTONE_CHANNEL_UNSET,
            analog: false,
            target: None,
            side: ModuleSide::default(),
            slots: [-1; 4],
            tag: 0,
            toggle: false,
            held: false,
            plus: false,
        }
    }
}

/// The screen's module slots (`ScreenContainer.SCREEN_MODULES`).
pub const SCREEN_MODULE_SLOTS: usize = 11;

/// Slice 64: the button module item's own data (`ButtonScreenModule`, the component
/// `ScreenModule.MODULE_BUTTON_DATA` carries). The renderer fields (button text, two colors,
/// alignment) are not ported; `channel`, `toggle` and `line` are the ones the press reads.
impl ScreenModule {
    /// `ButtonScreenModule.DEFAULT`: an unset channel, no toggle, an empty label.
    #[must_use]
    pub fn button() -> Self {
        Self {
            kind: ScreenModuleKind::Button,
            ..Self::default()
        }
    }

    /// `ButtonScreenModule.withChannel`: the same module data with only its channel changed.
    #[must_use]
    pub fn with_channel(&self, channel: i32) -> Self {
        Self {
            channel,
            ..self.clone()
        }
    }
}

/// The redstone module's unset channel: upstream's `RedstoneScreenModule.DEFAULT`
/// is -1, the block-monitor mode [`screen_set_redstone_monitor`] writes.
pub const REDSTONE_CHANNEL_UNSET: i32 = -1;

/// The redstone module's digital texts (`RedstoneScreenModule.DEFAULT`:
/// `yestext` "on", `notext` "off"); the per-module GUI texts are not carried.
pub const REDSTONE_YES_TEXT: &str = "on";
pub const REDSTONE_NO_TEXT: &str = "off";

/// Write one module into a screen's slot list. The text and clock modules go
/// through here (the redstone module has its own [`screen_set_redstone`],
/// since its two fields do not fit the command's one-word text): any other
/// kind is refused by name and changes nothing, as is a slot outside the
/// screen's eleven. Answers the refusal text, or `Ok(())` with the module
/// stored.
pub fn screen_set_module(
    modules: &mut [Option<ScreenModule>],
    slot: usize,
    kind: &str,
    line: &str,
) -> Result<(), String> {
    if slot >= SCREEN_MODULE_SLOTS || slot >= modules.len() {
        return Err(format!(
            "slot {slot} is outside the screen's {SCREEN_MODULE_SLOTS} module slots"
        ));
    }
    let kind = match kind {
        "text" => ScreenModuleKind::Text,
        "clock" => ScreenModuleKind::Clock,
        other => return Err(format!("unknown module {other}")),
    };
    modules[slot] = Some(ScreenModule {
        kind,
        line: line.to_owned(),
        ..ScreenModule::default()
    });
    Ok(())
}

/// Slice 51: write a redstone module into a screen's slot list
/// (`RedstoneScreenModule`: a channel reference and the analog display mode;
/// the GUI's channel/analog editor is this command). A negative channel is
/// upstream's block-monitor mode, which this channel-mode command refuses
/// (the monitor has its own [`screen_set_redstone_monitor`]), and a slot
/// outside the eleven changes nothing. Answers the refusal text, or `Ok(())`.
pub fn screen_set_redstone(
    modules: &mut [Option<ScreenModule>],
    slot: usize,
    channel: i32,
    analog: bool,
) -> Result<(), String> {
    if slot >= SCREEN_MODULE_SLOTS || slot >= modules.len() {
        return Err(format!(
            "slot {slot} is outside the screen's {SCREEN_MODULE_SLOTS} module slots"
        ));
    }
    if channel < 0 {
        return Err(format!(
            "channel {channel} is the block-monitor mode, not ported"
        ));
    }
    modules[slot] = Some(ScreenModule {
        kind: ScreenModuleKind::Redstone,
        channel,
        analog,
        ..ScreenModule::default()
    });
    Ok(())
}

/// Slice 65: write the redstone module's block-monitor mode
/// (`RedstoneScreenModule` with `channel == -1`): the referenced block, the face
/// it is read through and the analog display flag. Upstream's `getData` reads
/// `world.getSignal(pos.relative(side), side.getOpposite())`, so the module
/// reaches the block on its `side` and asks it for the signal toward the target.
/// A slot outside the eleven changes nothing. Answers the refusal text, or
/// `Ok(())` with the module stored.
pub fn screen_set_redstone_monitor(
    modules: &mut [Option<ScreenModule>],
    slot: usize,
    target: [i32; 3],
    side: ModuleSide,
    analog: bool,
) -> Result<(), String> {
    if slot >= SCREEN_MODULE_SLOTS || slot >= modules.len() {
        return Err(format!(
            "slot {slot} is outside the screen's {SCREEN_MODULE_SLOTS} module slots"
        ));
    }
    modules[slot] = Some(ScreenModule {
        kind: ScreenModuleKind::Redstone,
        channel: REDSTONE_CHANNEL_UNSET,
        target: Some(target),
        side,
        analog,
        ..ScreenModule::default()
    });
    Ok(())
}

/// Slice 65: the block a block-monitor module reads and the face it asks for
/// (`RedstoneScreenModule.getData`: `pos.relative(side), side.getOpposite()`) -
/// the neighbour on the module's side, asked for the signal toward the target.
#[must_use]
pub fn redstone_monitor_query(target: [i32; 3], side: ModuleSide) -> ([i32; 3], ModuleSide) {
    let offset = side.offset();
    (
        [
            target[0] + offset[0],
            target[1] + offset[1],
            target[2] + offset[2],
        ],
        side.opposite(),
    )
}

/// Slice 65: `RedstoneScreenModule.validate`'s active rule for the
/// block-monitor mode: the target is loaded and in the screen's own dimension
/// (by construction here, the counter/energy precedent) and at most 64 blocks
/// away per axis.
#[must_use]
pub fn redstone_monitor_module_active(screen_pos: [i32; 3], target: [i32; 3]) -> bool {
    within_64_blocks(screen_pos, target)
}

/// Slice 48: the screen controller's energy (`ScreenConfiguration`):
/// a 60,000 FE buffer filled at 1,000/tick (`defineInRange("screenControllerMaxRF", 60000…)`
/// and `screenControllerRFPerTick` 1000), drained every 20 ticks by each linked
/// screen's modules at their per-tick cost (`ScreenControllerTileEntity.tickServer`).
pub const CONTROLLER_CAPACITY: i32 = 60_000;

/// Slice 48: the text module's per-tick cost (`TextScreenModule.getRfPerTick`
/// reads `TEXT_RFPERTICK`, whose config default is 0 —
/// `defineInRange("textRFPerTick", 0, 0, …)`), so a text-only screen draws
/// nothing in the pass while still being power-gated by it.
pub const TEXT_RF_PER_TICK: i32 = 0;

/// Slice 51: the redstone module's per-tick cost (`RedstoneScreenModule.
/// getRfPerTick` reads `REDSTONE_RFPERTICK`, config default 4 —
/// `defineInRange("redstoneRFPerTick", 4, 0, …)`).
pub const REDSTONE_RF_PER_TICK: i32 = 4;

/// Slice 52: the clock module's per-tick cost (`ClockScreenModule.getRfPerTick`
/// reads `CLOCK_RFPERTICK`, config default 1 —
/// `defineInRange("clockRFPerTick", 1, 0, …)`).
pub const CLOCK_RF_PER_TICK: i32 = 1;

/// Slice 53: the counter module's per-tick cost (`CounterScreenModule.
/// getRfPerTick` reads `COUNTER_RFPERTICK`, config default 4 —
/// `defineInRange("counterRFPerTick", 4, 0, …)`).
pub const COUNTER_RF_PER_TICK: i32 = 4;

/// Slice 54: the energy module's per-tick cost (`EnergyBarScreenModule.
/// getRfPerTick` reads `ENERGY_RFPERTICK`, config default 4 —
/// `defineInRange("energyRFPerTick", 4, 0, …)`).
pub const ENERGY_RF_PER_TICK: i32 = 4;

/// Slice 59: a plus module's charge multiplier (`ScreenTileEntity.java:663`:
/// `totalRfPerTick += screenModule.getRfPerTick() * (isPlus ? 5 : 1)`), so an
/// `energyplus_module` costs 20 a tick and 400 a 20-tick pass.
pub const PLUS_RF_MULTIPLIER: i32 = 5;

/// Slice 55: the fluid module's per-tick cost (`FluidBarScreenModule.
/// getRfPerTick` reads `FLUID_RFPERTICK`, config default 4 —
/// `defineInRange("fluidRFPerTick", 4, 0, …)`).
pub const FLUID_RF_PER_TICK: i32 = 4;

/// Slice 56: the inventory module's per-tick cost (`InventoryScreenModule.
/// getRfPerTick` reads `ITEMSTACK_RFPERTICK`, config default 4 -
/// `defineInRange("itemstackRFPerTick", 4, 0, …)`).
pub const INVENTORY_RF_PER_TICK: i32 = 4;

/// Slice 57: the machine information module's per-tick cost
/// (`MachineInformationScreenModule.getRfPerTick` reads `MACHINEINFO_RFPERTICK`,
/// config default 4 - `defineInRange("machineInfoRFPerTick", 4, 0, …)`).
pub const MACHINEINFO_RF_PER_TICK: i32 = 4;

/// Slice 58: the button module's per-tick cost (`ButtonScreenModule.
/// getRfPerTick` reads `BUTTON_RFPERTICK`, config default 9 -
/// `defineInRange("buttonRFPerTick", 9, 0, ...)`).
pub const BUTTON_RF_PER_TICK: i32 = 9;

/// One screen's 20-tick pass cost: its modules' per-tick costs summed, times
/// the 20-tick pass (`screen.getTotalRfPerTick() * 20` upstream).
pub fn screen_pass_cost(modules: &[Option<ScreenModule>]) -> i32 {
    modules
        .iter()
        .flatten()
        .map(|module| match module.kind {
            ScreenModuleKind::Text => TEXT_RF_PER_TICK,
            ScreenModuleKind::Redstone => REDSTONE_RF_PER_TICK,
            ScreenModuleKind::Clock => CLOCK_RF_PER_TICK,
            // Slice 61: the counter plus module is charged five times.
            ScreenModuleKind::Counter if module.plus => COUNTER_RF_PER_TICK * PLUS_RF_MULTIPLIER,
            ScreenModuleKind::Counter => COUNTER_RF_PER_TICK,
            // Slice 59: a plus module is charged five times its own cost.
            ScreenModuleKind::Energy if module.plus => ENERGY_RF_PER_TICK * PLUS_RF_MULTIPLIER,
            ScreenModuleKind::Energy => ENERGY_RF_PER_TICK,
            // Slice 60: the fluid plus module is charged the same five times.
            ScreenModuleKind::Fluid if module.plus => FLUID_RF_PER_TICK * PLUS_RF_MULTIPLIER,
            ScreenModuleKind::Fluid => FLUID_RF_PER_TICK,
            // Slice 62: the inventory plus module is charged five times.
            ScreenModuleKind::Inventory if module.plus => {
                INVENTORY_RF_PER_TICK * PLUS_RF_MULTIPLIER
            }
            ScreenModuleKind::Inventory => INVENTORY_RF_PER_TICK,
            ScreenModuleKind::MachineInfo => MACHINEINFO_RF_PER_TICK,
            ScreenModuleKind::Button => BUTTON_RF_PER_TICK,
        })
        .sum::<i32>()
        * 20
}

/// Slice 51: the redstone module's displayed text, upstream's client rule
/// (`RedstoneClientScreenModule.render`): analog mode shows the exact value,
/// digital mode shows the yes text when the value is positive and the no text
/// otherwise.
pub fn redstone_module_text(value: i32, analog: bool) -> String {
    if analog {
        value.to_string()
    } else if value > 0 {
        REDSTONE_YES_TEXT.to_owned()
    } else {
        REDSTONE_NO_TEXT.to_owned()
    }
}

/// Slice 52: the clock module's time of day, upstream's client arithmetic
/// (`ClockClientScreenModule.render`): `hour = (time / 1000 + 6) % 24`,
/// `minute = (time % 1000) * 60 / 1000`, printed `%02d:%02d` (English locale).
/// `day_time` is the level's time of day in ticks.
pub fn clock_module_time(day_time: i64) -> String {
    let hour = (day_time / 1000 + 6).rem_euclid(24);
    let minute = (day_time % 1000) * 60 / 1000;
    format!("{hour:02}:{minute:02}")
}

/// Slice 52: the clock module's rendered line, upstream's
/// `data.getLine() + " " + timeString`.
pub fn clock_module_text(line: &str, day_time: i64) -> String {
    format!("{line} {}", clock_module_time(day_time))
}

/// Slice 53: `CounterScreenModule.validate`'s active rule: the target is active
/// only in the module's own dimension (the command writes it from the screen's
/// level, so the dimension always matches here) and within 64 blocks per axis.
pub fn counter_module_active(screen_pos: [i32; 3], target: [i32; 3]) -> bool {
    within_64_blocks(screen_pos, target)
}

/// The artefact's shared `validate` range rule (`CounterScreenModule.validate`,
/// `EnergyBarScreenModule.validate`, `FluidBarScreenModule.validate`): at most
/// 64 blocks per axis from the screen. The dimension is the screen's by
/// construction.
fn within_64_blocks(screen_pos: [i32; 3], target: [i32; 3]) -> bool {
    (0..3).all(|axis| (target[axis] - screen_pos[axis]).abs() <= 64)
}

/// Slice 61: `CounterScreenModule.validate` for a plus module (`isPlus` true):
/// upstream answers `withActive(true)` before looking at the position, so the
/// 64-block rule does not apply.
pub fn counterplus_module_active() -> bool {
    true
}

/// Slice 54: `EnergyBarScreenModule.validate`'s active rule, the same
/// dimension + 64-blocks-per-axis rule as the counter's.
pub fn energy_module_active(screen_pos: [i32; 3], target: [i32; 3]) -> bool {
    within_64_blocks(screen_pos, target)
}

/// Slice 59: `EnergyBarScreenModule.validate` for a plus module
/// (`isPlus` true): upstream answers `withActive(true)` before looking at the
/// position, so the 64-block rule does not apply.
pub fn energyplus_module_active() -> bool {
    true
}

/// Slice 55: `FluidBarScreenModule.validate`'s active rule, the same
/// dimension + 64-blocks-per-axis rule as the counter's and the energy's.
pub fn fluid_module_active(screen_pos: [i32; 3], target: [i32; 3]) -> bool {
    within_64_blocks(screen_pos, target)
}

/// Slice 60: `FluidBarScreenModule.validate` for a plus module (`isPlus`
/// true): upstream answers `withActive(true)` before looking at the position,
/// so the 64-block rule does not apply.
pub fn fluidplus_module_active() -> bool {
    true
}

/// Slice 55: write a fluid module into a screen's slot list
/// (`FluidBarScreenModule`: the referenced tank position and the label line).
/// A slot outside the eleven changes nothing. Answers the refusal text, or
/// `Ok(())` with the module stored.
pub fn screen_set_fluid(
    modules: &mut [Option<ScreenModule>],
    slot: usize,
    target: [i32; 3],
    line: &str,
) -> Result<(), String> {
    if slot >= SCREEN_MODULE_SLOTS || slot >= modules.len() {
        return Err(format!(
            "slot {slot} is outside the screen's {SCREEN_MODULE_SLOTS} module slots"
        ));
    }
    modules[slot] = Some(ScreenModule {
        kind: ScreenModuleKind::Fluid,
        line: line.to_owned(),
        target: Some(target),
        ..ScreenModule::default()
    });
    Ok(())
}

/// Slice 60: write a fluid plus module into a screen's slot list
/// (`FluidPlusModuleItem`: the same `FluidBarScreenModule` with the plus
/// flag, which makes it always active and five times as expensive). A slot
/// outside the eleven changes nothing. Answers the refusal text, or `Ok(())`
/// with the module stored.
pub fn screen_set_fluidplus(
    modules: &mut [Option<ScreenModule>],
    slot: usize,
    target: [i32; 3],
    line: &str,
) -> Result<(), String> {
    if slot >= SCREEN_MODULE_SLOTS || slot >= modules.len() {
        return Err(format!(
            "slot {slot} is outside the screen's {SCREEN_MODULE_SLOTS} module slots"
        ));
    }
    modules[slot] = Some(ScreenModule {
        kind: ScreenModuleKind::Fluid,
        line: line.to_owned(),
        target: Some(target),
        plus: true,
        ..ScreenModule::default()
    });
    Ok(())
}

/// Slice 53: write a counter module into a screen's slot list
/// (`CounterScreenModule`: the referenced counter position and the label
/// line). A slot outside the eleven changes nothing. Answers the refusal text,
/// or `Ok(())` with the module stored.
pub fn screen_set_counter(
    modules: &mut [Option<ScreenModule>],
    slot: usize,
    target: [i32; 3],
    line: &str,
) -> Result<(), String> {
    if slot >= SCREEN_MODULE_SLOTS || slot >= modules.len() {
        return Err(format!(
            "slot {slot} is outside the screen's {SCREEN_MODULE_SLOTS} module slots"
        ));
    }
    modules[slot] = Some(ScreenModule {
        kind: ScreenModuleKind::Counter,
        line: line.to_owned(),
        target: Some(target),
        ..ScreenModule::default()
    });
    Ok(())
}

/// Slice 61: write a counter plus module into a screen's slot list
/// (`CounterPlusModuleItem`: the same `CounterScreenModule` with the plus
/// flag, which makes it always active and five times as expensive). A slot
/// outside the eleven changes nothing. Answers the refusal text, or `Ok(())`
/// with the module stored.
pub fn screen_set_counterplus(
    modules: &mut [Option<ScreenModule>],
    slot: usize,
    target: [i32; 3],
    line: &str,
) -> Result<(), String> {
    if slot >= SCREEN_MODULE_SLOTS || slot >= modules.len() {
        return Err(format!(
            "slot {slot} is outside the screen's {SCREEN_MODULE_SLOTS} module slots"
        ));
    }
    modules[slot] = Some(ScreenModule {
        kind: ScreenModuleKind::Counter,
        line: line.to_owned(),
        target: Some(target),
        plus: true,
        ..ScreenModule::default()
    });
    Ok(())
}

/// Slice 54: write an energy module into a screen's slot list
/// (`EnergyBarScreenModule`: the referenced block position, the target face and
/// the label line). A slot outside the eleven changes nothing. Answers the
/// refusal text, or `Ok(())` with the module stored.
pub fn screen_set_energy(
    modules: &mut [Option<ScreenModule>],
    slot: usize,
    target: [i32; 3],
    line: &str,
    side: ModuleSide,
) -> Result<(), String> {
    if slot >= SCREEN_MODULE_SLOTS || slot >= modules.len() {
        return Err(format!(
            "slot {slot} is outside the screen's {SCREEN_MODULE_SLOTS} module slots"
        ));
    }
    modules[slot] = Some(ScreenModule {
        kind: ScreenModuleKind::Energy,
        line: line.to_owned(),
        target: Some(target),
        side,
        ..ScreenModule::default()
    });
    Ok(())
}

/// Slice 56: `InventoryScreenModule.validate`'s active rule, the same
/// dimension + 64-blocks-per-axis rule as the counter's, the energy's and the
/// fluid's.
pub fn inventory_module_active(screen_pos: [i32; 3], target: [i32; 3]) -> bool {
    within_64_blocks(screen_pos, target)
}

/// Slice 62: `InventoryScreenModule.validate` for a plus module (`isPlus`
/// true): upstream answers `withActive(true)` before looking at the position,
/// so the 64-block rule does not apply.
pub fn inventoryplus_module_active() -> bool {
    true
}

/// Slice 59: write an energy plus module into a screen's slot list
/// (`EnergyPlusModuleItem`: the same `EnergyBarScreenModule` with the plus
/// flag, which makes it always active and five times as expensive). A slot
/// outside the eleven changes nothing. Answers the refusal text, or `Ok(())`
/// with the module stored.
pub fn screen_set_energyplus(
    modules: &mut [Option<ScreenModule>],
    slot: usize,
    target: [i32; 3],
    line: &str,
    side: ModuleSide,
) -> Result<(), String> {
    if slot >= SCREEN_MODULE_SLOTS || slot >= modules.len() {
        return Err(format!(
            "slot {slot} is outside the screen's {SCREEN_MODULE_SLOTS} module slots"
        ));
    }
    modules[slot] = Some(ScreenModule {
        kind: ScreenModuleKind::Energy,
        line: line.to_owned(),
        target: Some(target),
        side,
        plus: true,
        ..ScreenModule::default()
    });
    Ok(())
}

/// Slice 56: one configured inventory-module slot resolved against the target's
/// item handler (`InventoryScreenModule.getItemStack`): -1 is the empty cell,
/// an index past the handler's size reads empty, otherwise the slot itself.
pub fn inventory_slot_index(index: i32, size: usize) -> Option<usize> {
    usize::try_from(index).ok().filter(|slot| *slot < size)
}

/// Slice 56: write an inventory module into a screen's slot list
/// (`InventoryScreenModule`: the referenced container position and the four
/// slot indices its GUI edits). A slot outside the eleven changes nothing.
/// Answers the refusal text, or `Ok(())` with the module stored.
pub fn screen_set_inventory(
    modules: &mut [Option<ScreenModule>],
    slot: usize,
    target: [i32; 3],
    slots: [i32; 4],
) -> Result<(), String> {
    if slot >= SCREEN_MODULE_SLOTS || slot >= modules.len() {
        return Err(format!(
            "slot {slot} is outside the screen's {SCREEN_MODULE_SLOTS} module slots"
        ));
    }
    modules[slot] = Some(ScreenModule {
        kind: ScreenModuleKind::Inventory,
        target: Some(target),
        slots,
        ..ScreenModule::default()
    });
    Ok(())
}

/// Slice 62: write an inventory plus module into a screen's slot list
/// (`InventoryPlusModuleItem`: the same `InventoryScreenModule` with the plus
/// flag, which makes it always active and five times as expensive). A slot
/// outside the eleven changes nothing. Answers the refusal text, or `Ok(())`
/// with the module stored.
pub fn screen_set_inventoryplus(
    modules: &mut [Option<ScreenModule>],
    slot: usize,
    target: [i32; 3],
    slots: [i32; 4],
) -> Result<(), String> {
    if slot >= SCREEN_MODULE_SLOTS || slot >= modules.len() {
        return Err(format!(
            "slot {slot} is outside the screen's {SCREEN_MODULE_SLOTS} module slots"
        ));
    }
    modules[slot] = Some(ScreenModule {
        kind: ScreenModuleKind::Inventory,
        target: Some(target),
        slots,
        plus: true,
        ..ScreenModule::default()
    });
    Ok(())
}

/// Slice 57: `MachineInformationScreenModule.validate`'s active rule, the
/// same dimension + 64-blocks-per-axis rule as the counter's, the energy's,
/// the fluid's and the inventory's.
pub fn machineinfo_module_active(screen_pos: [i32; 3], target: [i32; 3]) -> bool {
    within_64_blocks(screen_pos, target)
}

/// Slice 57: a machine's charge progress in percent, the readout's derived
/// display of the energy the pin's `ENERGY` capability answers (0 for a
/// buffer of no capacity, where upstream's machine info has no percentage).
pub fn machineinfo_progress(amount: u32, max: u32) -> u32 {
    if max == 0 {
        0
    } else {
        u32::try_from(u64::from(amount) * 100 / u64::from(max)).unwrap_or(u32::MAX)
    }
}

/// Slice 57: the string one machine information tag displays
/// (`MachineInformationScreenModule.getData`): the target's data for a tag
/// inside its count, upstream's exact `[BAD TAG]` for one outside. This
/// port's machine surface is the pin's `ENERGY` block capability, so the
/// tags are 0 = stored energy, 1 = buffer capacity, 2 = charge progress.
pub fn machineinfo_value(tag: i32, amount: u32, max: u32) -> String {
    match tag {
        0 => amount.to_string(),
        1 => max.to_string(),
        2 => machineinfo_progress(amount, max).to_string(),
        _ => "[BAD TAG]".to_owned(),
    }
}

/// Slice 57: write a machine information module into a screen's slot list
/// (`MachineInformationScreenModule`: the referenced machine position, the
/// selected tag and the label line). A slot outside the eleven changes
/// nothing. Answers the refusal text, or `Ok(())` with the module stored.
pub fn screen_set_machineinfo(
    modules: &mut [Option<ScreenModule>],
    slot: usize,
    target: [i32; 3],
    line: &str,
    tag: i32,
) -> Result<(), String> {
    if slot >= SCREEN_MODULE_SLOTS || slot >= modules.len() {
        return Err(format!(
            "slot {slot} is outside the screen's {SCREEN_MODULE_SLOTS} module slots"
        ));
    }
    modules[slot] = Some(ScreenModule {
        kind: ScreenModuleKind::MachineInfo,
        line: line.to_owned(),
        target: Some(target),
        tag,
        ..ScreenModule::default()
    });
    Ok(())
}

/// Slice 58: write a button module into a screen's slot list
/// (`ButtonScreenModule`: the redstone channel it writes, its toggle mode and
/// the label line; it has no target position and its `validate` is always
/// active). Channel -1 is upstream's unlinked module, whose click only prints
/// "Module is not linked to redstone channel!", so this port's click-command
/// refuses it and changes nothing. A slot outside the eleven changes nothing
/// too. A rewrite of the same channel + toggle keeps the mouse-down state, so
/// one command can be the press and the next its release. Answers the refusal
/// text, or `Ok(())` with the module stored.
pub fn screen_set_button(
    modules: &mut [Option<ScreenModule>],
    slot: usize,
    channel: i32,
    toggle: bool,
    line: &str,
) -> Result<(), String> {
    if slot >= SCREEN_MODULE_SLOTS || slot >= modules.len() {
        return Err(format!(
            "slot {slot} is outside the screen's {SCREEN_MODULE_SLOTS} module slots"
        ));
    }
    if channel == REDSTONE_CHANNEL_UNSET {
        return Err("Module is not linked to redstone channel!".to_owned());
    }
    // The GUI's module is rewritten on every press; a press of the same
    // channel + mode must not lose the pending release.
    let held = modules[slot].as_ref().is_some_and(|module| {
        module.kind == ScreenModuleKind::Button
            && module.channel == channel
            && module.toggle == toggle
            && module.held
    });
    modules[slot] = Some(ScreenModule {
        kind: ScreenModuleKind::Button,
        line: line.to_owned(),
        channel,
        toggle,
        held,
        ..ScreenModule::default()
    });
    Ok(())
}

/// Slice 58: one button click (`ButtonScreenModule.mouseClick`): a toggle
/// flips the channel between 15 and 0 (upstream's `getValue() == 0 ? 15 : 0`),
/// a non-toggle press sets 15 and the release that follows clears it to 0.
/// Channel -1 is refused with upstream's own message and writes nothing.
/// Answers the value written.
pub fn button_press(
    channels: &mut RedstoneChannels,
    module: &mut ScreenModule,
) -> Result<i32, String> {
    if module.channel == REDSTONE_CHANNEL_UNSET {
        return Err("Module is not linked to redstone channel!".to_owned());
    }
    let value = if module.toggle {
        let next = if channels.value(module.channel).unwrap_or(0) == 0 {
            MAX_SIGNAL
        } else {
            0
        };
        channels.set_value(module.channel, next);
        next
    } else if module.held {
        module.held = false;
        channels.set_value(module.channel, 0);
        0
    } else {
        module.held = true;
        channels.set_value(module.channel, MAX_SIGNAL);
        MAX_SIGNAL
    };
    Ok(value)
}

/// Slice 58: the button module's display state (`ButtonScreenModule.getData`):
/// a toggle shows whether its channel is on (value > 0); every other mode has
/// no server data (`None`, upstream's null).
pub fn button_module_state(channels: &RedstoneChannels, module: &ScreenModule) -> Option<bool> {
    (module.channel != REDSTONE_CHANNEL_UNSET && module.toggle)
        .then(|| channels.value(module.channel).unwrap_or(0) > 0)
}

/// The controller's 20-tick pass (`tickServer`): in link order, a screen whose
/// pass cost fits the remaining energy is powered and deducted; one whose cost
/// exceeds what is left is unpowered and draws nothing. Answers the energy
/// left and each screen's powered flag.
pub fn controller_pass(energy: i32, costs: &[i32]) -> (i32, Vec<bool>) {
    let mut remaining = energy.max(0);
    let mut powered = Vec::with_capacity(costs.len());
    for cost in costs {
        let cost = (*cost).max(0);
        if cost > remaining {
            powered.push(false);
        } else {
            remaining -= cost;
            powered.push(true);
        }
    }
    (remaining, powered)
}

/// Whether `dest` is inside the controller's scan cube (`scan()` radius 32
/// per axis, before any infusing bonus this port does not carry).
pub fn controller_reach(pos: [i32; 3], dest: [i32; 3]) -> bool {
    (0..3).all(|axis| (dest[axis] - pos[axis]).abs() <= 32)
}

/// Slice 49: one forwarded hitblock attack (`ScreenHitBlock.doAttack:60-79`,
/// `getScreenBlockPos:103-114`): the hitblock's stored offset resolves the
/// screen it forwards to; anything that is not a screen — including an
/// unlinked hitblock, whose zero offset targets itself — forwards nothing.
/// The forwarded record carries the resolved screen position and the hit
/// face; the fractional location upstream forwards has no pin surface
/// (recorded in the slice-49 gate).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HitForward {
    pub screen: [i32; 3],
    pub face: [i32; 3],
}

pub fn hit_forward(
    pos: [i32; 3],
    offset: [i32; 3],
    face: [i32; 3],
    target_is_screen: bool,
) -> Option<HitForward> {
    if !target_is_screen {
        return None;
    }
    Some(HitForward {
        screen: [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]],
        face,
    })
}

/// Slice 50/51/72/76: the line a tablet shows for its referenced screen - the
/// first module in slot order that renders a line, as the screen GUI prints
/// them. A text module renders its stored line; a redstone module renders its
/// channel's value from the world table (the client's exact number in analog
/// mode, else its yes/no text) or, in block-monitor mode (channel -1), the
/// level signal the caller resolved for its slot (`monitor_signals`, the
/// screen readout's own resolved redstones). The other module kinds, and a
/// block-monitor module whose signal could not be read, are skipped. `None`
/// when the screen renders no line this way.
pub fn tablet_line(
    modules: &[Option<ScreenModule>],
    channels: &RedstoneChannels,
    monitor_signals: &[(usize, i32)],
) -> Option<String> {
    modules.iter().enumerate().find_map(|(slot, module)| {
        let module = module.as_ref()?;
        match module.kind {
            ScreenModuleKind::Text => Some(module.line.clone()),
            ScreenModuleKind::Redstone => {
                if module.channel == CHANNEL_UNSET {
                    let (_, signal) = monitor_signals
                        .iter()
                        .find(|(signal_slot, _)| *signal_slot == slot)?;
                    Some(redstone_module_text(*signal, module.analog))
                } else {
                    let value = channels.value(module.channel).unwrap_or(0);
                    Some(redstone_module_text(value, module.analog))
                }
            }
            _ => None,
        }
    })
}

/// Slice 50: the screen reference a tablet/link item carries
/// (`ModuleTools.setPositionInModule`: a dimension id and a block pos).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabletLink {
    pub dimension: String,
    pub pos: [i32; 3],
}

pub fn syringe_matches_recipe(data: &SyringeData, mob: &str) -> bool {
    data.mob.as_deref() == Some(mob) && syringe_percent(data.level) >= 100
}

// Slice 44: the teleport probe (`TeleportProbeItem`). Upstream's probe opens
// a GUI listing every registered receiver (plus one entry per dimension);
// this port has no destination registry and no screen, so a probe click on a
// dialed matter transmitter snapshots that transmitter's stored destination
// and its receiver readiness (`checkReceiverStatus`) onto the probe itself —
// the GUI-less equivalent of one list entry, recorded in the port's notes.

/// What a probe carries after a click on a dialed transmitter: the stored
/// destination and the receiver's readiness at click time. A fresh probe has
/// probed nothing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProbeData {
    pub destination: Option<Destination>,
    pub status: Option<AnalyzerStatus>,
}

/// One probe click: `is_transmitter` is whether the clicked block is a
/// matter transmitter, `destination` its stored dial (`None` when undialed),
/// `status` the readiness that dial resolves to. Only a dialed transmitter
/// changes the probe; anything else is inert and keeps the prior probe.
/// Answers whether the probe changed.
pub fn probe_click(
    data: &mut ProbeData,
    is_transmitter: bool,
    destination: Option<&Destination>,
    status: AnalyzerStatus,
) -> bool {
    if !is_transmitter {
        return false;
    }
    let Some(destination) = destination else {
        return false;
    };
    data.destination = Some(destination.clone());
    data.status = Some(status);
    true
}

/// Slice 45: the probe's force-teleport (`PorterTools.forceTeleport:43-59`).
/// Upstream fires only while a probe is in either hand (the glue resolves
/// that before calling) and has no readiness gate — its GUI list holds only
/// valid destinations. This port's snapshot can carry a warn readiness
/// (the receiver drained after probing), which no upstream list entry can,
/// so only an `Ok` snapshot fires; anything else is inert. The arrival is
/// upstream's exact offset: `x+.5, y+1, z+.5` across dimensions, `y+1.5`
/// within one dimension. Answers the destination dimension and target.
pub fn force_teleport(data: &ProbeData, current_dimension: &str) -> Option<(String, [f64; 3])> {
    let destination = data.destination.as_ref()?;
    if data.status != Some(AnalyzerStatus::Ok) {
        return None;
    }
    let lift = if destination.dimension == current_dimension {
        1.5
    } else {
        1.0
    };
    Some((
        destination.dimension.clone(),
        [
            f64::from(destination.pos[0]) + 0.5,
            f64::from(destination.pos[1]) + lift,
            f64::from(destination.pos[2]) + 0.5,
        ],
    ))
}

// Slice 10: the destination analyzer. Upstream's analyzer block is passive — it has no block
// entity and no redstone output. Its whole effect is to let a dialed transmitter run
// `MatterTransmitterTileEntity.checkReceiverStatus` every 20 ticks: the transmitter's status
// (`TeleportationTools.STATUS_OK/WARN/UNKNOWN`) drives the beam's green/red/yellow colour. The
// harness reads that status and maps it to a signal strength (15 / 0 / 7); nothing here claims a
// vanilla redstone emitter the artefact does not have.

/// The transmitter's receiver-check status (`TeleportationTools.STATUS_OK|WARN|UNKNOWN`), as the
/// jar's lang line spells it: "red is bad, green ok, yellow is unknown".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnalyzerStatus {
    /// Green: the dialed receiver has two clear blocks above and ≥ 5,000 FE.
    Ok,
    /// Red: a missing destination/receiver, a blocked receiver or a low receiver buffer.
    Warn,
    /// Yellow: the destination dimension is not loaded, so the check cannot be made.
    Unknown,
}

impl AnalyzerStatus {
    /// The harness-readable strength of the status: green 15, yellow 7, red 0. These are the
    /// beam's three colours, mapped onto the harness's own readout — the artefact has no redstone
    /// emitter on the analyzer block (recorded in the port's notes).
    #[must_use]
    pub fn signal(self) -> i32 {
        match self {
            Self::Ok => 15,
            Self::Unknown => 7,
            Self::Warn => 0,
        }
    }

    /// The status as the harness readout spells it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warn => "warn",
            Self::Unknown => "unknown",
        }
    }
}

/// `MatterTransmitterTileEntity.checkReceiverStatus`: an unknown destination dimension is
/// UNKNOWN; every other failure (no destination, no receiver block entity, blocked or underpowered)
/// is WARN; only a ready receiver is OK.
#[must_use]
pub fn analyzer_status(level_known: bool, receiver: Option<bool>) -> AnalyzerStatus {
    if !level_known {
        return AnalyzerStatus::Unknown;
    }
    match receiver {
        Some(true) => AnalyzerStatus::Ok,
        Some(false) | None => AnalyzerStatus::Warn,
    }
}

/// The receiver status is re-checked every 20 ticks (`checkReceiverStatusCounter`, seeded at 20).
#[must_use]
pub fn analyzer_due(game_time: i64) -> bool {
    game_time.rem_euclid(20) == 0
}

// ---- slice 11: the sensor (`SensorTileEntity`) ----

/// The `SensorType`s this slice carries. The names deliberately avoid the exact spellings `Block`
/// and `Item`: a local type or variant with either name false-fails `cargo horizon-mod fits`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SensorKind {
    /// `SENSOR_BLOCK`: match the block named by the ghost slot (here, by its block id).
    Blocks,
    /// `SENSOR_BLOCK` with an empty ghost slot: any occluding block matches.
    AnySolid,
}

impl SensorKind {
    /// The spelling the harness command uses.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Blocks => "blocks",
            Self::AnySolid => "any",
        }
    }

    /// Resolve a harness spelling, refusing an unknown one.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "blocks" => Some(Self::Blocks),
            "any" => Some(Self::AnySolid),
            _ => None,
        }
    }
}

/// `SensorTileEntity.tickServer`: `checkCounter = 10` between checks.
pub const SENSOR_TICKS: i64 = 10;
/// `support.setRedstoneState(this, checkSensor() ? 15 : 0)`.
pub const SENSOR_ON: i32 = 15;
pub const SENSOR_OFF: i32 = 0;

/// The block on the sensor's input side: `getBlockPos().relative(facing.getInputSide())`.
#[must_use]
pub fn sensor_front(pos: [i32; 3], facing: &str) -> Option<[i32; 3]> {
    let [x, y, z] = pos;
    match facing {
        "north" => Some([x, y, z - 1]),
        "south" => Some([x, y, z + 1]),
        "west" => Some([x - 1, y, z]),
        "east" => Some([x + 1, y, z]),
        _ => None,
    }
}

/// `SensorTileEntity.checkBlock`: a named matcher compares the block id; an empty matcher (the
/// `any` spelling) asks `state.canOcclude()`.
#[must_use]
pub fn block_matches(target: Option<&str>, actual: Option<&str>, occludes: bool) -> bool {
    match target {
        Some(id) => actual == Some(id),
        None => occludes,
    }
}

/// `checkSensor()` for the carried AREA_1 / GROUP_ONE case.
#[must_use]
pub fn sensor_sees(
    kind: SensorKind,
    target: Option<&str>,
    actual: Option<&str>,
    occludes: bool,
) -> bool {
    match kind {
        SensorKind::Blocks => block_matches(target, actual, occludes),
        SensorKind::AnySolid => occludes,
    }
}

/// The redstone strength a check writes.
#[must_use]
pub fn sensor_signal(sees: bool) -> i32 {
    if sees { SENSOR_ON } else { SENSOR_OFF }
}

/// Whether this game tick is a sensor check tick.
#[must_use]
pub fn sensor_due(game_time: i64) -> bool {
    game_time.rem_euclid(SENSOR_TICKS) == 0
}

// ---- slice 12: the sequencer (`SequencerTileEntity`) ----

/// The seven `SequencerMode`s, in the artefact's own order. `as_str` is the serialized spelling
/// (`SequencerMode.getSerializedName`), which is what the harness writes and reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequencerMode {
    Once1,
    Once2,
    Loop1,
    Loop2,
    Loop3,
    Step,
    Loop4,
}

impl SequencerMode {
    /// `SequencerMode.getSerializedName` — `Once1`, `Step`, …
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Once1 => "Once1",
            Self::Once2 => "Once2",
            Self::Loop1 => "Loop1",
            Self::Loop2 => "Loop2",
            Self::Loop3 => "Loop3",
            Self::Step => "Step",
            Self::Loop4 => "Loop4",
        }
    }

    /// Resolve an artefact spelling, refusing an unknown one.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "Once1" => Some(Self::Once1),
            "Once2" => Some(Self::Once2),
            "Loop1" => Some(Self::Loop1),
            "Loop2" => Some(Self::Loop2),
            "Loop3" => Some(Self::Loop3),
            "Step" => Some(Self::Step),
            "Loop4" => Some(Self::Loop4),
            _ => None,
        }
    }

    /// `setMode`'s `currentStep`: `Once1/Once2/Loop3/Loop4` start at -1, the rest at 0.
    #[must_use]
    pub fn initial_step(self) -> i32 {
        match self {
            Self::Once1 | Self::Once2 | Self::Loop3 | Self::Loop4 => -1,
            Self::Loop1 | Self::Loop2 | Self::Step => 0,
        }
    }
}

/// `SequencerData` (the record the artefact keeps): a 64-step bit pattern, the mode, the delay
/// between checks, the number of steps in a cycle and the output while stopped at step -1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequencerData {
    pub bits: u64,
    pub mode: SequencerMode,
    pub delay: i32,
    pub stepcount: i32,
    pub endstate: bool,
}

impl Default for SequencerData {
    fn default() -> Self {
        // `SequencerData.createDefault()`.
        Self {
            bits: 0,
            mode: SequencerMode::Once1,
            delay: 1,
            stepcount: 64,
            endstate: false,
        }
    }
}

/// The block entity's live tick state: `currentStep`, `prevIn`, `timer` and the cached `rs` output
/// the redstone hook reads — exactly the four fields `SequencerTileEntity` saves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SequencerState {
    pub step: i32,
    pub prev_in: bool,
    pub timer: i32,
    pub output: bool,
}

impl SequencerState {
    /// A freshly set mode's state (`setMode` writes `currentStep` and the data's delay).
    #[must_use]
    pub fn for_mode(data: &SequencerData) -> Self {
        Self {
            step: data.mode.initial_step(),
            prev_in: false,
            timer: data.delay,
            output: false,
        }
    }
}

/// `pulse = (powerLevel > 0) && !prevIn` — a rising edge of the input, not its level.
#[must_use]
pub fn rising_edge(powered: bool, prev_in: bool) -> bool {
    powered && !prev_in
}

/// `(bits >> bit) & 1` — the bit at a step of the 64-step pattern. A stopped (-1) or out-of-range
/// step has no bit, so it reads false rather than panicking on a negative shift.
#[must_use]
pub fn cycle_bit(bits: u64, step: i32) -> bool {
    step >= 0 && step < u64::BITS as i32 && ((bits >> (step as u32)) & 1) == 1
}

/// `checkOutput()`: step -1 reads `endstate`, any other step reads its pattern bit.
#[must_use]
pub fn sequencer_output(data: &SequencerData, step: i32) -> bool {
    if step < 0 {
        data.endstate
    } else {
        cycle_bit(data.bits, step)
    }
}

/// `nextStep()`: advance one step, wrapping to 0 at `stepcount`.
#[must_use]
pub fn next_step(step: i32, stepcount: i32) -> i32 {
    let next = step + 1;
    if next >= stepcount { 0 } else { next }
}

/// `nextStepAndStop()`: advance one step, stopping at -1 at `stepcount`.
#[must_use]
pub fn next_step_and_stop(step: i32, stepcount: i32) -> i32 {
    let next = step + 1;
    if next >= stepcount { -1 } else { next }
}

/// One `tickOnServer()`: latch the input, handle a pulse, then — when `timer--` reaches zero —
/// refresh the cached output and handle the mode's per-tick cycle. The order is the artefact's:
/// `pulse` is computed from the old input, `prevIn` is latched, `handlePulse` runs, then the timer
/// decides whether to re-emit and advance.
pub fn sequencer_tick(data: &SequencerData, state: &mut SequencerState, powered: bool) {
    if rising_edge(powered, state.prev_in) {
        // `handlePulse()`.
        match data.mode {
            SequencerMode::Once1 => {
                if state.step == -1 {
                    state.step = 0;
                }
            }
            SequencerMode::Once2 | SequencerMode::Loop2 => state.step = 0,
            SequencerMode::Loop1 | SequencerMode::Loop3 | SequencerMode::Loop4 => {}
            SequencerMode::Step => state.step = next_step(state.step, data.stepcount),
        }
    }
    state.prev_in = powered;

    state.timer -= 1;
    if state.timer <= 0 {
        state.timer = data.delay;
        // `support.setRedstoneState(this, checkOutput() ? 15 : 0)` then `handleCycle(powered)`.
        state.output = sequencer_output(data, state.step);
        match data.mode {
            SequencerMode::Once1 | SequencerMode::Once2 => {
                if state.step != -1 {
                    state.step = next_step_and_stop(state.step, data.stepcount);
                }
            }
            SequencerMode::Loop1 | SequencerMode::Loop2 => {
                state.step = next_step(state.step, data.stepcount);
            }
            SequencerMode::Loop3 => {
                if powered {
                    state.step = next_step(state.step, data.stepcount);
                }
            }
            SequencerMode::Loop4 => {
                if powered {
                    state.step = next_step(state.step, data.stepcount);
                } else {
                    state.step = -1;
                }
            }
            SequencerMode::Step => {}
        }
    } else if state.timer > data.delay {
        // A lowered delay setting must not leave a stale, longer countdown.
        state.timer = data.delay;
    }
}

// ---- slice 13: the timer (`TimerTileEntity`) ----

/// `TimerData(int delay, boolean redstonePauses)`. Both fields are written by the jar's GUI
/// (`integerfield('delay')` and the `pauses` toggle), so this port writes them with a harness
/// command; the tick's rule below is the artefact's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimerData {
    pub delay: i32,
    pub redstone_pauses: bool,
}

impl Default for TimerData {
    fn default() -> Self {
        // `TimerData.createDefault()`.
        Self {
            delay: 20,
            redstone_pauses: false,
        }
    }
}

/// `TimerTileEntity`'s three live saved fields: `prevIn`, `timer` and the cached `rs` output the
/// redstone hook reads through `LogicSupport`. The derived default is the Java one: an `int`
/// starts at 0 and both `boolean`s at false (which is why a fresh timer fires on its first tick).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TimerState {
    pub prev_in: bool,
    pub timer: i32,
    pub output: bool,
}

/// The redstone strength `support.setRedstoneState(this, newout)` writes for a timer: the same
/// 15/0 as the sensor and the sequencer.
#[must_use]
pub fn timer_signal(output: bool) -> i32 {
    if output { SENSOR_ON } else { SENSOR_OFF }
}

/// One `TimerTileEntity.tickOnServer()`: latch the rising edge, reload the countdown on it, hold
/// the countdown while a pauses-timer's input is high, and emit one 15 tick whenever `timer--`
/// reaches zero (reloading it to `delay`). The order is the artefact's, verbatim.
pub fn timer_tick(data: &TimerData, state: &mut TimerState, powered: bool) {
    let pulse = rising_edge(powered, state.prev_in);
    state.prev_in = powered;
    if pulse {
        state.timer = data.delay;
    }
    if !data.redstone_pauses || !powered {
        state.timer -= 1;
    }
    if state.timer <= 0 {
        state.timer = data.delay;
        state.output = true;
    } else {
        state.output = false;
    }
}

// ---------------------------------------------------------------------------
// The counter (slice 14) — `CounterData`, `CounterTileEntity`
// ---------------------------------------------------------------------------

/// `CounterData(int counter, int current)` — the maximum to count to and the running count.
/// `createDefault()` is `(1, 0)`: with the default limit of one, every pulse fires.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CounterData {
    pub counter: i32,
    pub current: i32,
}

impl Default for CounterData {
    fn default() -> Self {
        // `CounterData.createDefault()`.
        Self {
            counter: 1,
            current: 0,
        }
    }
}

impl CounterData {
    /// `CounterTileEntity.setCounter`: a *changed* limit also resets the running count. Setting
    /// the same value again leaves the current count alone.
    pub fn with_counter(self, counter: i32) -> Self {
        if counter == self.counter {
            self
        } else {
            Self {
                counter,
                current: 0,
            }
        }
    }
}

/// `CounterTileEntity`'s two live saved fields: `prevIn` (edge latch) and the cached `rs` output
/// the redstone hook reads through `LogicSupport`. Both travel in the saved compound.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CounterState {
    pub prev_in: bool,
    pub output: bool,
}

/// The redstone strength `support.setRedstoneState(this, newout)` writes: 15/0, as every logic
/// sibling. The counter's output is a **level latch** — it stays 15 until the next rising edge.
#[must_use]
pub fn counter_signal(output: bool) -> i32 {
    if output { SENSOR_ON } else { SENSOR_OFF }
}

/// One `CounterTileEntity.update()` (called from `checkRedstone`): latch a rising edge, bump the
/// running count, fire a 15 when it reaches the limit and wrap it to 0. Returns whether this edge
/// reached the limit, so the harness can stamp the exact fire tick. With no pulse the method does
/// not call `setRedstoneState`, so the output level is left as it was — the manual's "another
/// redstone pulse will turn off the signal and reset Current to 0".
pub fn counter_tick(data: &mut CounterData, state: &mut CounterState, powered: bool) -> bool {
    let pulse = rising_edge(powered, state.prev_in);
    state.prev_in = powered;
    if !pulse {
        // The artefact calls `setRedstoneState` only inside `if (pulse)`, so the latched output
        // level survives a no-pulse tick (the manual's "another pulse turns the signal off").
        return false;
    }
    let mut current = data.current + 1;
    let mut fired = false;
    if current >= data.counter {
        current = 0;
        state.output = true;
        fired = true;
    } else {
        state.output = false;
    }
    data.current = current;
    fired
}

// ---------------------------------------------------------------------------
// The analog (slice 15) — `AnalogData`, `AnalogTileEntity.checkRedstone`
// ---------------------------------------------------------------------------

/// `AnalogData(mulEqual, mulLess, mulGreater, addEqual, addLess, addGreater)` — the six
/// arithmetic settings the jar writes only from `GuiAnalog`. `createDefault()` is the identity
/// `(1.0, 1.0, 1.0, 0, 0, 0)`: with no side inputs configured, the output follows the input.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnalogData {
    pub mul_equal: f32,
    pub mul_less: f32,
    pub mul_greater: f32,
    pub add_equal: i32,
    pub add_less: i32,
    pub add_greater: i32,
}

impl Default for AnalogData {
    fn default() -> Self {
        // `AnalogData.createDefault()`.
        Self {
            mul_equal: 1.0,
            mul_less: 1.0,
            mul_greater: 1.0,
            add_equal: 0,
            add_less: 0,
            add_greater: 0,
        }
    }
}

/// The comparison of the two side inputs that picks one of the three arithmetic settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnalogBranch {
    Equal,
    Less,
    Greater,
}

impl AnalogBranch {
    /// The harness readout's spelling (`eq`, `less`, `greater`).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Equal => "eq",
            Self::Less => "less",
            Self::Greater => "greater",
        }
    }
}

/// Which of the three settings `AnalogTileEntity.checkRedstone` uses for these side inputs:
/// `A == B` → equal, `A < B` → less, otherwise greater.
#[must_use]
pub fn analog_branch(a: i32, b: i32) -> AnalogBranch {
    if a == b {
        AnalogBranch::Equal
    } else if a < b {
        AnalogBranch::Less
    } else {
        AnalogBranch::Greater
    }
}

/// `AnalogTileEntity.checkRedstone`'s arithmetic: pick the branch by the two side inputs, compute
/// `(int)(input * mul + add)` in f32 (Java's `(int)` truncates toward zero), then clamp `0..=15`.
/// The manual confirms "anything above 15 or below 0 is capped to full strength signal or no
/// signal, respectively".
#[must_use]
pub fn analog_output(input: i32, a: i32, b: i32, data: &AnalogData) -> i32 {
    let (mul, add) = match analog_branch(a, b) {
        AnalogBranch::Equal => (data.mul_equal, data.add_equal),
        AnalogBranch::Less => (data.mul_less, data.add_less),
        AnalogBranch::Greater => (data.mul_greater, data.add_greater),
    };
    // Java's `(int)` on a float truncates toward zero; a Rust `as i32` cast does the same.
    let strength = (input as f32 * mul + add as f32) as i32;
    strength.clamp(0, 15)
}

/// The three neighbours `AnalogTileEntity.checkRedstone` reads, in order: `I` (the input side),
/// `A` (the left side, `LogicSlabBlock.rotateLeft(DOWN, input) = input.getClockWise()`) and `B` (the
/// right side, `rotateRight`). With an input side of north, A is east and B is west. Returns `None`
/// for anything but the four horizontal sides: the jar's 24 `logic_facing` slab rotations cannot be
/// a content block's states, so this port keeps one saved advisory.
#[must_use]
pub fn analog_neighbours(pos: [i32; 3], facing: &str) -> Option<[[i32; 3]; 3]> {
    let [x, y, z] = pos;
    let (i, a, b) = match facing {
        "north" => ([x, y, z - 1], [x + 1, y, z], [x - 1, y, z]),
        "east" => ([x + 1, y, z], [x, y, z + 1], [x, y, z - 1]),
        "south" => ([x, y, z + 1], [x - 1, y, z], [x + 1, y, z]),
        "west" => ([x - 1, y, z], [x, y, z - 1], [x, y, z + 1]),
        _ => return None,
    };
    Some([i, a, b])
}

// ---------------------------------------------------------------------------
// The logic gate (slice 16) — `ThreeLogicTileEntity.checkRedstone`, `ThreeLogicData`
// ---------------------------------------------------------------------------

/// `ThreeLogicData.logicTable`: eight cells, each `-1` (keep), `0` (off) or `1` (on).
/// `createDefault()` is all zeroes, so a freshly placed block keeps driving 0.
// `ThreeLogicData.createDefault()` is eight zero cells — the derived `[i32; 8]` default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LogicTable {
    pub cells: [i32; 8],
}

/// The three side signals `checkRedstone` reads, in artefact order: left (bit 0), input
/// (bit 1), right (bit 2). It adds `1`/`2`/`4` for whichever neighbours are powered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogicInputs {
    pub left: bool,
    pub input: bool,
    pub right: bool,
}

impl LogicInputs {
    /// `powered1 + powered2 + powered3`, the index into the eight-cell logic table.
    #[must_use]
    pub fn index(self) -> usize {
        usize::from(self.left) | (usize::from(self.input) << 1) | (usize::from(self.right) << 2)
    }
}

/// The cell `ThreeLogicTileEntity.checkRedstone` selects for these three side signals.
#[must_use]
pub fn logic_cell(table: &LogicTable, inputs: LogicInputs) -> i32 {
    table.cells[inputs.index()]
}

/// `checkRedstone`'s output: `-1` keeps the previous strength, `1` drives 15, anything
/// else drives 0 (`s == 1 ? 15 : 0` in the artefact).
#[must_use]
pub fn logic_output(cell: i32, prior: i32) -> i32 {
    match cell {
        -1 => prior,
        1 => 15,
        _ => 0,
    }
}

/// The three neighbours a floor slab reads for the given input side: `[I, A(left), B(right)]`.
/// Same geometry as the analog's, since both are `LogicSlabBlock`s on the same artefact.
#[must_use]
pub fn logic_neighbours(pos: [i32; 3], facing: &str) -> Option<[[i32; 3]; 3]> {
    analog_neighbours(pos, facing)
}

// ---------------------------------------------------------------------------
// The inventory checker (slice 17) — `InvCheckerTileEntity.checkOutput`, `IncCheckerData`
// ---------------------------------------------------------------------------

/// `InvCheckerDamageMode`: `DMG_MATCH` compares item id **and** damage (upstream's
/// `ItemStack.isSameItem`), `DMG_IGNORE` compares only the item id. The artefact's default is
/// `DMG_IGNORE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageMode {
    Match,
    Ignore,
}

impl DamageMode {
    /// The artefact's serialized spelling (`InvCheckerDamageMode.getSerializedName`).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Match => "Match",
            Self::Ignore => "Ignore",
        }
    }

    /// Parse the serialized spelling, for the GUI-equivalent command.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "Match" => Some(Self::Match),
            "Ignore" => Some(Self::Ignore),
            _ => None,
        }
    }
}

/// `IncCheckerData(amount, slot, useDamage, tag)`. `createDefault()` is
/// `(1, 0, DMG_IGNORE, null)`: a freshly placed checker asks for one item in slot 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvCheckerData {
    pub amount: i32,
    pub slot: i32,
    pub use_damage: DamageMode,
    pub tag: Option<String>,
}

impl Default for InvCheckerData {
    fn default() -> Self {
        // `IncCheckerData.createDefault()`.
        Self {
            amount: 1,
            slot: 0,
            use_damage: DamageMode::Ignore,
            tag: None,
        }
    }
}

/// The three facts a neighbour slot gives the check: item id, damage component and count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckStack {
    pub id: String,
    pub damage: u32,
    pub count: i32,
}

/// `tickServer`'s check interval: `checkCounter = 10` after every check.
pub const INVCHECKER_TICKS: i32 = 10;

/// `isItemMatching` as a count: the ghost matcher slot empty gives `stack.getCount()`, a matcher
/// present gives that count only when it matches under the selected damage mode.
#[must_use]
pub fn matching_count(matcher: Option<&CheckStack>, stack: &CheckStack, mode: DamageMode) -> i32 {
    match matcher {
        None => stack.count,
        Some(matcher) => {
            let same = match mode {
                // `matcher.getItem() == stack.getItem()` — damage and other components ignored.
                DamageMode::Ignore => matcher.id == stack.id,
                // `ItemStack.isSameItem(matcher, stack)` — item id and damage component.
                DamageMode::Match => matcher.id == stack.id && matcher.damage == stack.damage,
            };
            if same { stack.count } else { 0 }
        }
    }
}

/// `checkOutput`: the neighbour slot named by `data.slot` must hold at least `data.amount` of a
/// matching item, and its id must be in `data.tag` when one is configured.
#[must_use]
pub fn check_output(
    slots: &[Option<CheckStack>],
    matcher: Option<&CheckStack>,
    data: &InvCheckerData,
    tag_matches: bool,
) -> bool {
    // `data.slot() >= 0 && data.slot() < capability.getSlots()`, then `!stack.isEmpty()`.
    let Some(stack) = usize::try_from(data.slot)
        .ok()
        .and_then(|slot| slots.get(slot))
        .and_then(Option::as_ref)
    else {
        return false;
    };
    // `nr = isItemMatching(stack); if (nr >= data.amount()) …`
    matching_count(matcher, stack, data.use_damage) >= data.amount
        // `data.tag() == null || stack.getItem().builtInRegistryHolder().is(data.tag())`.
        && (data.tag.is_none() || tag_matches)
}

/// The strength `tickServer` writes: 15 for a satisfied check, 0 otherwise.
#[must_use]
pub fn invchecker_signal(matched: bool) -> i32 {
    if matched { SENSOR_ON } else { SENSOR_OFF }
}

/// Whether the stored `checkCounter` means "check this tick": upstream decrements first and
/// returns while `checkCounter > 0`, so a stored 1 (or a fresh 0) is due.
#[must_use]
pub fn invchecker_due(counter: i32) -> bool {
    counter <= 1
}

/// The counter stored for the next tick: 10 after a check, else one less.
#[must_use]
pub fn invchecker_countdown(counter: i32) -> i32 {
    if invchecker_due(counter) {
        INVCHECKER_TICKS
    } else {
        counter - 1
    }
}

// ---------------------------------------------------------------------------
// The redstone transmitter/receiver pair (slice 18) — `RedstoneChannels`, the
// world-saved channel table the transmitter writes and the receiver reads
// ---------------------------------------------------------------------------

/// `RedstoneChannelData.createDefault()`'s unset channel. An unset machine is inert until a
/// channel is written (upstream's GUI/button path, this port's `redstone-set`).
pub const CHANNEL_UNSET: i32 = -1;
/// A vanilla redstone strength, the range `powerLevel` can take.
pub const MAX_SIGNAL: i32 = 15;

/// Upstream `RedstoneChannels`: a monotonic id allocator and one strength per channel. The
/// pin persists this through `ServerHost::world_data_files` (see `src/lib.rs`); this type is
/// the pure codec and rules, with no game access. The GUI-only channel `name` is not carried.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RedstoneChannels {
    /// `lastId`: the id the next `newChannel()` hands out (the first is 1).
    pub last_id: i32,
    /// The strength of every channel that has been written; absent channels read as no signal.
    pub values: BTreeMap<i32, i32>,
}

impl RedstoneChannels {
    /// `RedstoneChannels.newChannel()`: bump `lastId` and return the new id. Upstream does not
    /// create an entry here — a channel exists in the table only once a transmitter writes it.
    #[must_use]
    pub fn new_channel(&mut self) -> i32 {
        self.last_id += 1;
        self.last_id
    }

    /// `getOrCreateChannel(id)`: a channel written for the first time starts at strength 0.
    pub fn get_or_create(&mut self, channel: i32) -> &mut i32 {
        self.values.entry(channel).or_insert(0)
    }

    /// `getChannel(id).getValue()`: `None` for an unset or never-written channel.
    #[must_use]
    pub fn value(&self, channel: i32) -> Option<i32> {
        (channel != CHANNEL_UNSET)
            .then(|| {
                self.values
                    .get(&channel)
                    .copied()
                    .map(|v| v.clamp(0, MAX_SIGNAL))
            })
            .flatten()
    }

    /// `getOrCreateChannel(channel).setValue(value)`, clamped to a valid redstone strength.
    pub fn set_value(&mut self, channel: i32, value: i32) {
        *self.get_or_create(channel) = value.clamp(0, MAX_SIGNAL);
    }
}

/// The file's deterministic text codec: `lastId=<n>` then `<id> <strength>` lines in id order.
/// An empty or unreadable file is a fresh table (upstream's new-world constructor).
#[must_use]
pub fn format_channels(channels: &RedstoneChannels) -> String {
    let mut out = format!("lastId={}\n", channels.last_id);
    for (channel, strength) in &channels.values {
        out.push_str(&format!("{channel} {strength}\n"));
    }
    out
}

/// Parse [`format_channels`]' text, ignoring blank lines and malformed ones.
#[must_use]
pub fn parse_channels(text: &str) -> RedstoneChannels {
    let mut channels = RedstoneChannels::default();
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("lastId=") {
            if let Ok(last_id) = rest.parse::<i32>() {
                channels.last_id = last_id;
            }
            continue;
        }
        let mut parts = line.split_whitespace();
        if let (Some(channel), Some(strength)) = (parts.next(), parts.next())
            && let (Ok(channel), Ok(strength)) = (channel.parse::<i32>(), strength.parse::<i32>())
        {
            channels
                .values
                .insert(channel, strength.clamp(0, MAX_SIGNAL));
        }
    }
    channels
}

/// `RedstoneTransmitterTileEntity.update()`: with no channel it does nothing. On a changed
/// input strength it returns the new `prevIn` and the `(channel, strength)` to write into the
/// table; an unchanged strength writes nothing. `prevIn` starts at -1, so the first read writes.
#[must_use]
pub fn transmitter_update(prev_in: i32, power: i32, channel: i32) -> (i32, Option<(i32, i32)>) {
    if channel == CHANNEL_UNSET || power == prev_in {
        return (prev_in, None);
    }
    (power, Some((channel, power.clamp(0, MAX_SIGNAL))))
}

/// `RedstoneReceiverTileEntity.checkOutput()`: no channel or a missing channel is 0; digital
/// mode (`analog = false`) emits 15 for any nonzero strength, analog mode preserves 0..15.
#[must_use]
pub fn receiver_output(channel: i32, value: Option<i32>, analog: bool) -> i32 {
    let Some(strength) = value else {
        return 0;
    };
    if channel == CHANNEL_UNSET {
        return 0;
    }
    let strength = strength.clamp(0, MAX_SIGNAL);
    if !analog && strength > 0 {
        MAX_SIGNAL
    } else {
        strength
    }
}

/// `RedstoneInformationData`: the channel set the redstone information item carries.
/// Upstream stores a `Set<Integer>`; this keeps it sorted so the saved list and the readout
/// are deterministic.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InformationData {
    /// The channels the item knows, ascending.
    pub channels: BTreeSet<i32>,
}

impl InformationData {
    /// `RedstoneInformationData.hasChannel`.
    #[must_use]
    pub fn has_channel(&self, channel: i32) -> bool {
        self.channels.contains(&channel)
    }

    /// `RedstoneInformationData.addChannel`: `false` when the channel was already there
    /// (upstream's "was already added" answer).
    pub fn add_channel(&mut self, channel: i32) -> bool {
        self.channels.insert(channel)
    }

    /// `RedstoneInformationData.removeChannel`.
    pub fn remove_channel(&mut self, channel: i32) {
        self.channels.remove(&channel);
    }
}

/// Which held item a channel-block click carries (`RedstoneChannelBlock.isRedstoneChannelItem`,
/// narrowed to the arms this port implements).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelItemKind {
    /// `RedstoneInformationItem`: the click records the block's channel on the item.
    Information,
    /// The `redstone_receiver`/`redstone_transmitter` block item: the click moves the channel
    /// between the block and the item (`ITEM_REDSTONECHANNEL_DATA`).
    ChannelBlock,
    /// Slice 64: `ButtonModuleItem`: the same both-ways move, but its channel lives in the
    /// button module's own `MODULE_BUTTON_DATA` (`ButtonScreenModule { channel, toggle, line }`).
    Button,
    /// Anything else: upstream falls through to the block's own use.
    Other,
}

/// What one right-click on a channel block does (`RedstoneChannelBlock.useItemOn:66-127`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelClick {
    /// Not a channel item: nothing is written.
    Ignored,
    /// The information item gained the block's channel.
    InfoAdded(i32),
    /// The information item already knew the block's channel.
    InfoAlready(i32),
    /// The block has no channel yet (`getChannel(false) == -1`).
    InfoNoChannel,
    /// Copy the block's channel onto the held item; `-1` asks for a fresh table id
    /// (`getChannel(true)` allocates one and stores it on the block too).
    CopyToItem(i32),
    /// Set the block's channel from the held item; `-1` asks for a fresh table id.
    SetBlock(i32),
}

/// `RedstoneChannelBlock.useItemOn`'s decision, pure: the held item kind, sneaking or not,
/// the block's channel, the item's channel and the information set. The glue allocates from
/// the world table when the answer carries `-1`, writes the components and prints upstream's
/// message.
#[must_use]
pub fn channel_click(
    kind: ChannelItemKind,
    sneaking: bool,
    block_channel: i32,
    item_channel: i32,
    information: &InformationData,
) -> ChannelClick {
    match kind {
        ChannelItemKind::Other => ChannelClick::Ignored,
        ChannelItemKind::Information => {
            if block_channel == CHANNEL_UNSET {
                ChannelClick::InfoNoChannel
            } else if information.has_channel(block_channel) {
                ChannelClick::InfoAlready(block_channel)
            } else {
                ChannelClick::InfoAdded(block_channel)
            }
        }
        // A plain click copies the block's channel to the item (allocating one when the
        // block has none); a sneaking click sets the block's channel from the item
        // (allocating one when the item has none). The button module is the same arm:
        // `RedstoneChannelBlock.useItemOn:88-104` runs `getChannel(true)` on the block
        // for a plain click and `ButtonModuleItem.getChannel` for a sneaking one, only
        // the component it writes differs (the glue's choice).
        ChannelItemKind::ChannelBlock | ChannelItemKind::Button => {
            if sneaking {
                ChannelClick::SetBlock(item_channel)
            } else {
                ChannelClick::CopyToItem(block_channel)
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The wire (slice 19) — `WireTileEntity.getRedstoneOutput` / `checkRedstone`
// ---------------------------------------------------------------------------

/// `WireTileEntity.getRedstoneOutput`: the cached input strength is handed to the redstone hook
/// only on the input side (`LogicSupport.getFacing(state).getInputSide()`); every other side
/// reports 0. Vanilla `getSignal` directions are "backwards", so a consumer on the opposite
/// (output) side queries the wire with `direction = input_side` and sees this strength.
#[must_use]
pub fn wire_output(power: i32, face: &str, input_side: &str) -> i32 {
    if face == input_side {
        power.clamp(0, MAX_SIGNAL)
    } else {
        0
    }
}

/// The input-side neighbour `pos.relative(inputSide)` whose emitted strength the wire reads
/// (`LogicSupport.checkRedstone`), the same directional helper its logic siblings use.
#[must_use]
pub fn wire_source(pos: [i32; 3], input_side: &str) -> Option<[i32; 3]> {
    logic_neighbours(pos, input_side).map(|neighbours| neighbours[0])
}

/// `WireTileEntity.checkRedstone` nudges `pos.relative(inputSide.getOpposite())` — the side the
/// signal actually flows out of — after the cached strength changes.
#[must_use]
pub fn wire_forward(pos: [i32; 3], input_side: &str) -> Option<[i32; 3]> {
    let [x, y, z] = pos;
    match input_side {
        "north" => Some([x, y, z + 1]),
        "south" => Some([x, y, z - 1]),
        "east" => Some([x - 1, y, z]),
        "west" => Some([x + 1, y, z]),
        _ => None,
    }
}

/// `WireTileEntity.loopDetector <= 0`: the neighbour-change nudge is emitted only outside an
/// in-progress propagation, so a wire run cannot re-enter itself indefinitely.
#[must_use]
pub const fn wire_loop_allows(detector: i32) -> bool {
    detector <= 0
}

// ---------------------------------------------------------------------------
// The environmental controller (slice 20)
// ---------------------------------------------------------------------------

/// `EnvironmentalConfiguration.ENVIRONMENTAL_MAXENERGY` (`environmentalMaxRF`).
pub const ENVIRONMENTAL_CAPACITY: i32 = 500_000;
/// `EnvironmentalConfiguration.ENVIRONMENTAL_RECEIVEPERTICK` (`environmentalRFPerTick`).
pub const ENVIRONMENTAL_RECEIVE: i32 = 20_000;
/// `EnvironmentalConfiguration.MIN_USAGE` (`environmentalMinRFUsage`).
pub const ENVIRONMENTAL_MIN_USAGE: i32 = 5;
/// `EnvironmentalConfiguration.mobsPowerMultiplier` — applied in `MODE_HOSTILE`,
/// `MODE_PASSIVE`, `MODE_MOBS` and `MODE_ALL`, not in the two player-list modes.
pub const ENVIRONMENTAL_MOB_MULTIPLIER: f32 = 2.0;
/// `EnvironmentalControllerTileEntity.ENV_MODULES` — the module inventory's size.
pub const ENVIRONMENTAL_SLOTS: usize = 7;
/// `PotionEffectModule.MAXTICKS` — the cadence at which a potion module re-applies its effect.
pub const ENVIRONMENTAL_MAXTICKS: i32 = 180;
/// `new MobEffectInstance(potion, MAXTICKS * 3, amplifier, true, false)` in
/// `PotionEffectModule.processPlayers/processEntities` (the 540-tick duration).
pub const ENVIRONMENTAL_EFFECT_DURATION: i32 = ENVIRONMENTAL_MAXTICKS * 3;
/// `EnvironmentalConfiguration.REGENERATION_RFPERTICK` (`regenerationRFPerTick`):
/// FE per tick per unit of the controller's volume, for one regeneration module.
pub const REGENERATION_RF_PER_TICK: f32 = 0.0015;
/// `EnvironmentalData.createDefault()` — radius 50, miny 30, maxy 70, blacklist, no players.
pub fn environmental_default_radius() -> i32 {
    50
}
/// The lower bound of `EnvironmentalData.createDefault()`.
pub fn environmental_default_miny() -> i32 {
    30
}
/// The upper bound of `EnvironmentalData.createDefault()`.
pub fn environmental_default_maxy() -> i32 {
    70
}
/// The mode of `EnvironmentalData.createDefault()`.
pub fn environmental_default_mode() -> &'static str {
    "blacklist"
}

/// `EnvironmentalControllerTileEntity.getVolume`: `(int)(radius² × π × (maxy − miny + 1))`.
/// Truncation is upstream's own `(int)` cast of the product, not a rounding step.
#[must_use]
pub fn environmental_volume(radius: i32, miny: i32, maxy: i32) -> i32 {
    let height = maxy - miny + 1;
    ((radius as f64) * (radius as f64) * std::f64::consts::PI * (height as f64)) as i32
}

/// `EnvironmentalControllerTileEntity.getTotalRfPerTick`: the modules' summed
/// `rfPerTick × volume`, multiplied by the mode's power multiplier and the (unimplemented
/// here) infusion factor, then clamped up to `MIN_USAGE` while any module is installed.
#[must_use]
pub fn environmental_rf_needed(total: i32, multiplier: f32, factor: f32, empty: bool) -> i32 {
    let rf = (total as f32 * multiplier * (4.0 - factor) / 4.0) as i32;
    if empty {
        rf
    } else {
        rf.max(ENVIRONMENTAL_MIN_USAGE)
    }
}

/// `PotionEffectModule`'s horizontal sphere test (x/z squared distance `< radius²`) and its
/// absolute `miny..=maxy` band. The caller supplies the entity's position.
#[must_use]
pub fn environmental_in_area(
    entity: [f64; 3],
    pos: [i32; 3],
    radius: i32,
    miny: i32,
    maxy: i32,
) -> bool {
    if entity[1] < miny as f64 || entity[1] > maxy as f64 {
        return false;
    }
    let dx = entity[0] - pos[0] as f64;
    let dz = entity[2] - pos[2] as f64;
    dx * dx + dz * dz < (radius as f64) * (radius as f64)
}

/// `EnvironmentalControllerTileEntity.isEntityAffected` for each `EnvironmentalMode`.
/// `listed` is the player's membership in the `EnvironmentalData.players` set; kind flags
/// are the game's own classification of the entity. `MODE_ALL` affects every entity (a
/// player is always affected there), as upstream's switch does.
#[must_use]
pub fn environmental_affected(
    mode: &str,
    is_player: bool,
    is_mob: bool,
    is_enemy: bool,
    listed: bool,
) -> bool {
    match mode {
        "all" => true,
        "blacklist" => is_player && !listed,
        "whitelist" => is_player && listed,
        "hostile" => is_enemy,
        "passive" => is_mob && !is_enemy,
        "mobs" => is_mob,
        _ => false,
    }
}

/// `PotionEffectModule.tick`'s countdown: decrement, and when it reaches zero re-arm at
/// `MAXTICKS` and apply the effect. `activate(true)` seeds `ticks = 1`, so the first active
/// tick applies the effect and the next one is `MAXTICKS` later.
#[must_use]
pub fn environmental_due(ticks: i32) -> (i32, bool) {
    let next = ticks - 1;
    if next > 0 {
        (next, false)
    } else {
        (ENVIRONMENTAL_MAXTICKS, true)
    }
}

/// `EnvironmentalConfiguration.REGENERATIONPLUS_RFPERTICK` (`regenerationPlusRFPerTick`):
/// FE per tick per unit of volume for the regeneration+ module.
pub const REGENERATIONPLUS_RF_PER_TICK: f32 = 0.0045;
/// `EnvironmentalControllerItem.createRegenerationPlusModule()`'s
/// `PotionEffectModule.create("regeneration", 2, …)` — amplifier 2 (regeneration III).
pub const REGENERATIONPLUS_AMPLIFIER: i32 = 2;
/// Slice 22: `EnvironmentalConfiguration.HASTE_RFPERTICK` (`hasteRFPerTick` default) —
/// FE per tick per unit of volume for the haste module.
pub const HASTE_RF_PER_TICK: f32 = 0.001;
/// Slice 22: `EnvironmentalControllerItem.createHasteModule()`'s
/// `PotionEffectModule.create("haste", 0, …)` — amplifier 0 (haste I).
pub const HASTE_AMPLIFIER: i32 = 0;
/// Slice 33: `EnvironmentalConfiguration.HASTEPLUS_RFPERTICK` (`hastePlusRFPerTick` default
/// 0.003) — FE per tick per unit of volume for the haste+ module. The artefact passes no
/// availability flag to `createHastePlusModule()`, so there is no config boolean to bake.
pub const HASTEPLUS_RF_PER_TICK: f32 = 0.003;
/// Slice 33: `EnvironmentalControllerItem.createHastePlusModule()`'s
/// `PotionEffectModule.create("haste", 2, …)` — amplifier 2 (haste III), the same
/// `minecraft:haste` potion as plain haste, so strongest-wins collapses the pair to haste@2.
pub const HASTEPLUS_AMPLIFIER: i32 = 2;
/// Slice 23: `EnvironmentalConfiguration.SPEED_RFPERTICK` (`speedRFPerTick` default) —
/// FE per tick per unit of volume for the speed module.
pub const SPEED_RF_PER_TICK: f32 = 0.001;
/// Slice 23: `EnvironmentalControllerItem.createSpeedModule()`'s
/// `PotionEffectModule.create("speed", 0, …)` — amplifier 0 (speed I).
pub const SPEED_AMPLIFIER: i32 = 0;
/// Slice 35: `EnvironmentalConfiguration.SPEEDPLUS_RFPERTICK` (`speedPlusRFPerTick`
/// default 0.003) — FE per tick per unit of volume for the speed+ module. The artefact
/// passes no availability flag to `createSpeedPlusModule()`, so there is no config boolean to bake.
pub const SPEEDPLUS_RF_PER_TICK: f32 = 0.003;
/// Slice 35: `EnvironmentalControllerItem.createSpeedPlusModule()`'s
/// `PotionEffectModule.create("speed", 2, …)` — amplifier 2 (speed III), the same
/// `minecraft:speed` potion as plain speed, so strongest-wins collapses the pair to speed@2.
pub const SPEEDPLUS_AMPLIFIER: i32 = 2;
/// Slice 24: `EnvironmentalConfiguration.NIGHTVISION_RFPERTICK` (`nightvisionRFPerTick` default) —
/// FE per tick per unit of volume for the night vision module.
pub const NIGHTVISION_RF_PER_TICK: f32 = 0.001;
/// Slice 24: `EnvironmentalControllerItem.createNightvisionModule()`'s
/// `PotionEffectModule.create("night_vision", 0, …)` — amplifier 0 (night vision I).
pub const NIGHTVISION_AMPLIFIER: i32 = 0;
/// Slice 25: `EnvironmentalConfiguration.LUCK_RFPERTICK` (`luckRFPerTick` default) —
/// FE per tick per unit of volume for the luck module.
pub const LUCK_RF_PER_TICK: f32 = 0.002;
/// Slice 25: `EnvironmentalControllerItem.createLuckModule()`'s
/// `PotionEffectModule.create("luck", 0, …)` — amplifier 0 (luck I).
pub const LUCK_AMPLIFIER: i32 = 0;
/// Slice 26: `EnvironmentalConfiguration.WATERBREATHING_RFPERTICK` — the artefact spells the
/// config key `watherBreathingRFPerTick` (f799314) with a default of 0.001 FE per tick per unit
/// of volume for the water breathing module.
pub const WATERBREATHING_RF_PER_TICK: f32 = 0.001;
/// Slice 26: `EnvironmentalControllerItem.createWaterbreathingModule()`'s
/// `PotionEffectModule.create("water_breathing", 0, …)` — amplifier 0 (water breathing I).
pub const WATERBREATHING_AMPLIFIER: i32 = 0;
/// Slice 27: `EnvironmentalConfiguration.POISON_RFPERTICK` (`poisonRFPerTick`, default 0.02) —
/// FE per tick per unit of volume for the poison module.
pub const POISON_RF_PER_TICK: f32 = 0.02;
/// Slice 27: `EnvironmentalControllerItem.createPoisonModule()`'s
/// `PotionEffectModule.create("poison", 1, …)` — amplifier 1 (poison II). The artefact's
/// `poisonAvailable` config flag (default false) gates players; the pin has no mod-config
/// surface, so the port bakes the functional state (poison applies to players) — see notes.md.
pub const POISON_AMPLIFIER: i32 = 1;
/// Slice 28: `EnvironmentalConfiguration.GLOWING_RFPERTICK` (`glowingRFPerTick`, default 0.001) —
/// FE per tick per unit of volume for the glowing module. The artefact passes no availability
/// flag to `createGlowingModule()`, so there is no config boolean to bake.
pub const GLOWING_RF_PER_TICK: f32 = 0.001;
/// Slice 28: `EnvironmentalControllerItem.createGlowingModule()`'s
/// `PotionEffectModule.create("glowing", 0, …)` — amplifier 0 (glowing I). The artefact has no
/// `createStrengthModule()`; glowing is the honest next distinct-id module.
pub const GLOWING_AMPLIFIER: i32 = 0;
/// Slice 29: `EnvironmentalConfiguration.BLINDNESS_RFPERTICK` (`blindnessRFPerTick`, default 0.01)
/// — FE per tick per unit of volume for the blindness module. The artefact passes an availability
/// flag to `createBlindnessModule()`; the pin has no mod-config surface, so the port bakes the
/// module's functional state (blindness applies to players), exactly as it did for poison.
pub const BLINDNESS_RF_PER_TICK: f32 = 0.01;
/// Slice 29: `EnvironmentalControllerItem.createBlindnessModule()`'s
/// `PotionEffectModule.create("blindness", 0, …)` — amplifier 0 (blindness I).
pub const BLINDNESS_AMPLIFIER: i32 = 0;
/// Slice 30: `EnvironmentalConfiguration.SATURATION_RFPERTICK` (`saturationRFPerTick`, default
/// 0.001) — FE per tick per unit of volume for the saturation module. The artefact passes no
/// availability flag to `createSaturationModule()`, so there is no config boolean to bake.
pub const SATURATION_RF_PER_TICK: f32 = 0.001;
/// Slice 30: `EnvironmentalControllerItem.createSaturationModule()`'s
/// `PotionEffectModule.create("saturation", 0, …)` — amplifier 0 (saturation I).
pub const SATURATION_AMPLIFIER: i32 = 0;
/// Slice 31: `EnvironmentalConfiguration.SLOWNESS_RFPERTICK` (`slownessRFPerTick`, default
/// 0.012) — FE per tick per unit of volume for the slowness module. The artefact passes an
/// availability flag (`slownessAvailable`, default false) to `createSlownessModule()`; the
/// pin has no mod-config surface, so the port bakes the module's functional state (slowness
/// applies to players), exactly as it did for poison and blindness.
pub const SLOWNESS_RF_PER_TICK: f32 = 0.012;
/// Slice 31: `EnvironmentalControllerItem.createSlownessModule()`'s
/// `PotionEffectModule.create("slowness", 3, …)` — amplifier 3 (slowness IV).
pub const SLOWNESS_AMPLIFIER: i32 = 3;
/// Slice 32: `EnvironmentalConfiguration.WEAKNESS_RFPERTICK` (`weaknessRFPerTick`, default
/// 0.01) — FE per tick per unit of volume for the weakness module. The artefact passes an
/// availability flag (`weaknessAvailable`, default false) to `createWeaknessModule()`; the
/// pin has no mod-config surface, so the port bakes the module's functional state (weakness
/// applies to players), exactly as it did for poison, blindness and slowness.
pub const WEAKNESS_RF_PER_TICK: f32 = 0.01;
/// Slice 32: `EnvironmentalControllerItem.createWeaknessModule()`'s
/// `PotionEffectModule.create("weakness", 1, …)` — amplifier 1 (weakness II).
pub const WEAKNESS_AMPLIFIER: i32 = 1;
/// Slice 34: `EnvironmentalConfiguration.SATURATIONPLUS_RFPERTICK` (`saturationPlusRFPerTick`
/// default 0.003) — FE per tick per unit of volume for the saturation+ module. The artefact
/// passes no availability flag to `createSaturationPlusModule()`, so there is no config
/// boolean to bake.
pub const SATURATIONPLUS_RF_PER_TICK: f32 = 0.003;
/// Slice 34: `EnvironmentalControllerItem.createSaturationPlusModule()`'s
/// `PotionEffectModule.create("saturation", 2, …)` — amplifier 2 (saturation III), the same
/// `minecraft:saturation` potion as plain saturation, so strongest-wins collapses the pair to
/// saturation@2.
pub const SATURATIONPLUS_AMPLIFIER: i32 = 2;
/// Slice 36: `EnvironmentalConfiguration.FEATHERFALLING_RFPERTICK`
/// (`featherfallingRFPerTick`, default 0.001) — FE per tick per unit of volume for the
/// featherfalling module. The artefact's `createFeatherfallingModule()` passes no
/// availability flag, so there is no config boolean to bake.
pub const FEATHERFALLING_RF_PER_TICK: f32 = 0.001;
/// Slice 36: `BuffEModule.MAXTICKS` (180) plus `BuffProperties.addBuff`'s 5-tick grace —
/// how long the featherfalling buff lasts after one application.
pub const FEATHERFALLING_BUFF_TICKS: i32 = 185;

/// Slice 36: the featherfalling fall rule (`ForgeEventHandlers.onLivingFall`): a player
/// carrying the buff halves the fall damage multiplier; anyone else is unaffected. Plain
/// featherfalling never cancels (only featherfallingplus does, a later slice).
#[must_use]
pub fn featherfalling_multiplier(kind: &str, buffed: bool, multiplier: f32) -> f32 {
    if kind == "minecraft:player" && buffed {
        multiplier / 2.0
    } else {
        multiplier
    }
}

/// Slice 37: `EnvironmentalConfiguration.FEATHERFALLINGPLUS_RFPERTICK`
/// (`featherfallingPlusRFPerTick`, default 0.003) — FE per tick per unit of volume for the
/// featherfallingplus module. The artefact's `createFeatherfallingPlusModule()` passes no
/// availability flag, so there is no config boolean to bake.
pub const FEATHERFALLINGPLUS_RF_PER_TICK: f32 = 0.003;
/// Slice 37: `BuffEModule.MAXTICKS` (180) plus `BuffProperties.addBuff`'s 5-tick grace —
/// the same duration as plain featherfalling, because both are `BuffEModule`s.
pub const FEATHERFALLINGPLUS_BUFF_TICKS: i32 = 185;

/// Slice 37: the combined fall rule (`ForgeEventHandlers.onLivingFall`): two independent
/// `if`s — plain featherfalling halves the multiplier, featherfallingplus then cancels the
/// fall, so cancel dominates when both buffs are carried. Players only (the handler casts
/// the entity to `Player`). Returns `(multiplier, cancelled)`.
#[must_use]
pub fn featherfalling_fall(
    kind: &str,
    featherfalling: bool,
    featherfallingplus: bool,
    multiplier: f32,
) -> (f32, bool) {
    let multiplier = featherfalling_multiplier(kind, featherfalling, multiplier);
    let cancelled = kind == "minecraft:player" && featherfallingplus;
    (multiplier, cancelled)
}

/// Slice 38: `EnvironmentalConfiguration.FLIGHT_RFPERTICK`
/// (`flightRFPerTick`, default 0.004) — FE per tick per unit of volume for the
/// flight module. The artefact's `createFlightModule()` passes no availability
/// flag, so there is no config boolean to bake.
pub const FLIGHT_RF_PER_TICK: f32 = 0.004;
/// Slice 38: `BuffEModule.MAXTICKS` (180) plus `BuffProperties.addBuff`'s 5-tick
/// grace — the same duration as featherfalling, because both are `BuffEModule`s.
pub const FLIGHT_BUFF_TICKS: i32 = 185;

/// Slice 38: the flight grant rule (`BuffProperties.performBuffs`): while the
/// flight buff is carried, a player's `mayfly` is set true (the old value is
/// saved for the expiry restore). Players only (`BuffEModule.apply` returns
/// false for every other entity), so this names the granted `may_fly` value.
#[must_use]
pub fn flight_granted_may_fly(kind: &str, buffed: bool) -> bool {
    kind == "minecraft:player" && buffed
}

/// Slice 38: the flight expiry restore (`BuffProperties.performBuffs`): when the
/// buff lapses, `mayfly` returns to the value saved before the grant, except a
/// creative (`instabuild`) player always may fly.
#[must_use]
pub fn flight_restored_may_fly(old_allow: bool, instabuild: bool) -> bool {
    old_allow || instabuild
}

/// Slice 39: `EnvironmentalConfiguration.NOTELEPORT_RFPERTICK`
/// (`noTeleportRFPerTick`, default 0.002) — FE per tick per unit of volume for the
/// noteleport module. The artefact's `createNoteleportModule()` passes no availability
/// flag, so there is no config boolean to bake.
pub const NOTELEPORT_RF_PER_TICK: f32 = 0.002;
/// Slice 40: `EnvironmentalConfiguration.PEACEFUL_RFPERTICK`
/// (`peacefulRFPerTick`, default 0.001) — FE per tick per unit of volume for the
/// peaceful module, the rate `createPeacefulModule()` declares. Upstream's
/// `PeacefulEModule.getRfPerTick()` instead returns the regeneration rate
/// (0.0015); the port charges the declared peaceful rate (recorded defect).
pub const PEACEFUL_RF_PER_TICK: f32 = 0.001;
/// Slice 40: `PeacefulAreaManager.isPeaceful` discards an area that has not been
/// touched for 10 seconds; the port's area countdown is that window in ticks,
/// refreshed on every active controller tick (`PeacefulEModule.tick`).
pub const PEACEFUL_AREA_GRACE_TICKS: i32 = 200;

/// Slice 40: whether a kind is a vanilla `Enemy` — `ForgeEventHandlers.onEntitySpawnEvent`
/// refuses only `Enemy` entities in a peaceful area. The spawn-check hook carries a
/// kind string and no classification handle, so the vanilla enemy kinds are named
/// here (the pin's not-allowed-in-peaceful table plus piglin and shulker, both
/// `Enemy` upstream).
#[must_use]
pub fn peaceful_is_enemy(kind: &str) -> bool {
    matches!(
        kind,
        "minecraft:blaze"
            | "minecraft:bogged"
            | "minecraft:breeze"
            | "minecraft:cave_spider"
            | "minecraft:creaking"
            | "minecraft:creeper"
            | "minecraft:drowned"
            | "minecraft:elder_guardian"
            | "minecraft:enderman"
            | "minecraft:endermite"
            | "minecraft:evoker"
            | "minecraft:ghast"
            | "minecraft:giant"
            | "minecraft:guardian"
            | "minecraft:hoglin"
            | "minecraft:husk"
            | "minecraft:illusioner"
            | "minecraft:magma_cube"
            | "minecraft:parched"
            | "minecraft:phantom"
            | "minecraft:piglin"
            | "minecraft:piglin_brute"
            | "minecraft:pillager"
            | "minecraft:ravager"
            | "minecraft:shulker"
            | "minecraft:silverfish"
            | "minecraft:skeleton"
            | "minecraft:slime"
            | "minecraft:spider"
            | "minecraft:stray"
            | "minecraft:vex"
            | "minecraft:vindicator"
            | "minecraft:warden"
            | "minecraft:witch"
            | "minecraft:wither"
            | "minecraft:wither_skeleton"
            | "minecraft:zoglin"
            | "minecraft:zombie"
            | "minecraft:zombie_villager"
            | "minecraft:zombified_piglin"
    )
}

/// Slice 40: `onEntitySpawnEvent` over the marked areas: an enemy spawn inside a
/// marked area is refused; anything else stands. Unlike the noteleport veto there
/// is no affected-entity (mode/player) test — `isPeaceful` consults only the area.
#[must_use]
pub fn peaceful_spawn_refused(areas: &[NoTeleportArea], kind: &str, pos: [i32; 3]) -> bool {
    peaceful_is_enemy(kind) && areas.iter().any(|area| peaceful_area_contains(area, pos))
}

/// Slice 40: `PeacefulAreaManager.PeacefulArea.in` on a block position (the hook's
/// `pos` is already integral, where upstream truncates the entity's coordinates):
/// the y must lie in `miny..=maxy` and the horizontal squared distance from the
/// controller's block position strictly below `radius²` — the same test shape as
/// the noteleport area, minus its affected-entity condition.
#[must_use]
pub fn peaceful_area_contains(area: &NoTeleportArea, pos: [i32; 3]) -> bool {
    if pos[1] < area.miny || pos[1] > area.maxy {
        return false;
    }
    let dx = i64::from(pos[0] - area.pos[0]);
    let dz = i64::from(pos[2] - area.pos[2]);
    let radius = i64::from(area.radius);
    dx * dx + dz * dz < radius * radius
}

/// Slice 39: `NoTeleportAreaManager.isTeleportPrevented` discards an area that has not
/// been touched for 10 seconds (`System.currentTimeMillis() - 10000`); the port's area
/// countdown is that window in ticks, refreshed on every active controller tick.
pub const NOTELEPORT_AREA_GRACE_TICKS: i32 = 200;

/// Slice 39: one marked no-teleport area (`NoTeleportAreaManager.NoTeleportArea` plus the
/// fields its controller's `isEntityAffected` reads): the controller's block position, the
/// horizontal radius and absolute y band it marked, its mode, and its player list.
#[derive(Debug, Clone, PartialEq)]
pub struct NoTeleportArea {
    pub pos: [i32; 3],
    pub radius: i32,
    pub miny: i32,
    pub maxy: i32,
    pub mode: String,
    pub players: Vec<String>,
}

/// Slice 39: `NoTeleportArea.in`: the point is first truncated to a block position (the
/// handler's `(int)` casts), its y must lie in `miny..=maxy`, and the horizontal squared
/// distance from the controller's block position must be strictly below `radius²`.
#[must_use]
pub fn noteleport_area_contains(area: &NoTeleportArea, point: [f64; 3]) -> bool {
    let block = [point[0] as i32, point[1] as i32, point[2] as i32];
    if block[1] < area.miny || block[1] > area.maxy {
        return false;
    }
    let dx = i64::from(block[0] - area.pos[0]);
    let dz = i64::from(block[2] - area.pos[2]);
    let radius = i64::from(area.radius);
    dx * dx + dz * dz < radius * radius
}

/// Slice 39: `ForgeEventHandlers.checkTeleport` over the marked areas: the teleport is
/// vetoed when the entity is affected by an area's controller and either the source or
/// the target block position lies in that area.
#[must_use]
pub fn noteleport_vetoed(
    areas: &[NoTeleportArea],
    from: [f64; 3],
    target: [f64; 3],
    is_player: bool,
    is_mob: bool,
    is_enemy: bool,
    player_name: Option<&str>,
) -> bool {
    areas.iter().any(|area| {
        let listed = player_name.is_some_and(|name| area.players.iter().any(|n| n == name));
        environmental_affected(&area.mode, is_player, is_mob, is_enemy, listed)
            && (noteleport_area_contains(area, from) || noteleport_area_contains(area, target))
    })
}

/// The artefact's carried module table: `(amplifier, FE/tick/volume)` per module id, read from
/// `EnvironmentalControllerItem.create*Module()` and `EnvironmentalConfiguration`. Regeneration
/// and regeneration+ name the same potion at amplifiers 0/2; haste, speed, night vision, luck,
/// water breathing, poison and glowing name distinct ones.
#[must_use]
pub fn environmental_module(id: &str) -> Option<(i32, f32)> {
    match id {
        "regeneration" => Some((0, REGENERATION_RF_PER_TICK)),
        "regenerationplus" => Some((REGENERATIONPLUS_AMPLIFIER, REGENERATIONPLUS_RF_PER_TICK)),
        "haste" => Some((HASTE_AMPLIFIER, HASTE_RF_PER_TICK)),
        "hasteplus" => Some((HASTEPLUS_AMPLIFIER, HASTEPLUS_RF_PER_TICK)),
        "speed" => Some((SPEED_AMPLIFIER, SPEED_RF_PER_TICK)),
        "speedplus" => Some((SPEEDPLUS_AMPLIFIER, SPEEDPLUS_RF_PER_TICK)),
        "nightvision" => Some((NIGHTVISION_AMPLIFIER, NIGHTVISION_RF_PER_TICK)),
        "luck" => Some((LUCK_AMPLIFIER, LUCK_RF_PER_TICK)),
        "waterbreathing" => Some((WATERBREATHING_AMPLIFIER, WATERBREATHING_RF_PER_TICK)),
        "poison" => Some((POISON_AMPLIFIER, POISON_RF_PER_TICK)),
        "glowing" => Some((GLOWING_AMPLIFIER, GLOWING_RF_PER_TICK)),
        "blindness" => Some((BLINDNESS_AMPLIFIER, BLINDNESS_RF_PER_TICK)),
        "saturation" => Some((SATURATION_AMPLIFIER, SATURATION_RF_PER_TICK)),
        "saturationplus" => Some((SATURATIONPLUS_AMPLIFIER, SATURATIONPLUS_RF_PER_TICK)),
        "slowness" => Some((SLOWNESS_AMPLIFIER, SLOWNESS_RF_PER_TICK)),
        "weakness" => Some((WEAKNESS_AMPLIFIER, WEAKNESS_RF_PER_TICK)),
        // Slice 36: a BuffEModule, not a potion — the amplifier slot is unused (0) because
        // `environmental_module_potion` names no potion for it; only the cost is read here.
        "featherfalling" => Some((0, FEATHERFALLING_RF_PER_TICK)),
        // Slice 37: the plus twin — same BuffEModule shape, 0.003, no potion named.
        "featherfallingplus" => Some((0, FEATHERFALLINGPLUS_RF_PER_TICK)),
        // Slice 38: flight — same BuffEModule shape, 0.004, no potion named; its
        // effect is the abilities.mayfly write in the glue.
        "flight" => Some((0, FLIGHT_RF_PER_TICK)),
        // Slice 39: noteleport — same BuffEModule shape, 0.002, no potion named; its
        // veto is the marked-area rule the controller tick feeds.
        "noteleport" => Some((0, NOTELEPORT_RF_PER_TICK)),
        // Slice 40: peaceful — a BuffEModule, 0.001 declared, no potion named.
        // (Upstream's `getRfPerTick` returns the regen rate 0.0015 instead; the
        // port charges the declared peaceful rate — see `PEACEFUL_RF_PER_TICK`.)
        "peaceful" => Some((0, PEACEFUL_RF_PER_TICK)),
        _ => None,
    }
}

/// `EnvironmentalControllerTileEntity.getEnvironmentModules`' sum: each module contributes its
/// own `(int)(rfPerTick × volume)`, and those integers are added (the truncation is per module,
/// not of the sum).
#[must_use]
pub fn environmental_module_total(modules: &[&str], volume: i32) -> i32 {
    modules
        .iter()
        .filter_map(|id| environmental_module(id))
        .map(|(_, rf)| (rf * volume as f32) as i32)
        .sum()
}

/// The resolution of two modules that apply the *same* potion id: vanilla's
/// `LivingEntity.addEffect` keeps the stronger amplifier, so the glue applies one deterministic
/// `ActiveEffect` at that amplifier.
#[must_use]
pub fn environmental_strongest_amplifier(modules: &[&str]) -> i32 {
    modules
        .iter()
        .filter_map(|id| environmental_module(id))
        .map(|(amplifier, _)| amplifier)
        .max()
        .unwrap_or(0)
}

/// Slice 22: the potion id each carried module names, as the artefact's
/// `PotionEffectModule.create("<potion>", …)` spells it. Regeneration and regeneration+ share
/// `minecraft:regeneration`; haste, speed, night vision, luck, water breathing and poison name
/// distinct `minecraft:haste`, `minecraft:speed`, `minecraft:night_vision`, `minecraft:luck`,
/// `minecraft:water_breathing`, `minecraft:poison` and `minecraft:glowing`.
#[must_use]
pub fn environmental_module_potion(id: &str) -> Option<&'static str> {
    match id {
        "regeneration" | "regenerationplus" => Some("minecraft:regeneration"),
        "haste" | "hasteplus" => Some("minecraft:haste"),
        "speed" | "speedplus" => Some("minecraft:speed"),
        "nightvision" => Some("minecraft:night_vision"),
        "luck" => Some("minecraft:luck"),
        "waterbreathing" => Some("minecraft:water_breathing"),
        "poison" => Some("minecraft:poison"),
        "glowing" => Some("minecraft:glowing"),
        "blindness" => Some("minecraft:blindness"),
        "saturation" | "saturationplus" => Some("minecraft:saturation"),
        "slowness" => Some("minecraft:slowness"),
        "weakness" => Some("minecraft:weakness"),
        _ => None,
    }
}

/// Slice 22: one entry per *distinct* potion in the installed modules, carrying the strongest
/// amplifier of the modules that name it (vanilla's `addEffect` keeps the stronger), in the order
/// the potions first appear in the module slots. Two modules with the same potion therefore apply
/// one effect, while regeneration and haste coexist as two.
#[must_use]
pub fn environmental_effects(modules: &[&str]) -> Vec<(&'static str, i32)> {
    let mut effects: Vec<(&'static str, i32)> = Vec::new();
    for id in modules {
        let (Some(potion), Some((amplifier, _))) =
            (environmental_module_potion(id), environmental_module(id))
        else {
            continue;
        };
        match effects.iter_mut().find(|(named, _)| *named == potion) {
            Some((_, held)) => *held = (*held).max(amplifier),
            None => effects.push((potion, amplifier)),
        }
    }
    effects
}

/// Slice 71: `EnvironmentalData.players` is a `Set<String>` of player names, edited by the
/// GUI's list (`env.addPlayer`/`env.delPlayer`, saved whole by `env.getPlayers`) and read by
/// `isPlayerAffected`. The port keeps it as one comma-joined string in the block entity's
/// saved compound; this normalises it (entries trimmed, empty ones dropped, duplicates
/// collapsed, sorted) so the saved text and the readout are deterministic.
#[must_use]
pub fn environmental_players(text: &str) -> String {
    let mut names: Vec<&str> = text
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .collect();
    names.sort_unstable();
    names.dedup();
    names.join(",")
}

/// Slice 71: whether `player` is in the `EnvironmentalData.players` set, i.e.
/// `isPlayerAffected`'s `data.players().contains(player.getName().getString())`.
#[must_use]
pub fn environmental_listed(names: &str, player: &str) -> bool {
    names.split(',').any(|entry| entry.trim() == player)
}

/// Slice 71: the list after `/environmental-set`'s optional players argument. Absent keeps
/// the saved list (the GUI's other fields never touch it), `-` clears it, and any other text
/// replaces it with the normalised set.
#[must_use]
pub fn environmental_players_update(current: &str, argument: Option<&str>) -> String {
    match argument {
        None => current.to_owned(),
        Some("-") => String::new(),
        Some(text) => environmental_players(text),
    }
}

// ---------------------------------------------------------------------------
// Slice 68: the dialing family -- `TeleportDestinations`, `DialingDeviceTileEntity`,
// `SimpleDialerTileEntity`
// ---------------------------------------------------------------------------

/// `TeleportConfiguration.DIALER_MAXENERGY`: the dialing device's buffer.
pub const DIALER_CAPACITY: i32 = 50_000;
/// `TeleportConfiguration.DIALER_RECEIVEPERTICK`: the most a fill call may add.
pub const DIALER_RECEIVE: i32 = 100;
/// `TeleportConfiguration.rfPerDial`: what one dial costs the dialing device.
pub const RF_PER_DIAL: i32 = 1_000;
/// `TeleportConfiguration.rfPerCheck`: what one receiver status check costs it.
pub const RF_PER_CHECK: i32 = 5_000;
/// `TeleportConfiguration.horizontalDialerRange`: the box the dialing device scans for
/// transmitters (10 blocks each way).
pub const DIALER_H_RANGE: i32 = 10;
/// `TeleportConfiguration.verticalDialerRange`: the same box vertically (5 blocks).
pub const DIALER_V_RANGE: i32 = 5;

/// `DialingDeviceTileEntity.DIAL_OK`: every step of a dial succeeded.
pub const DIAL_OK: i32 = 0;
/// The receiver's beam is blocked (`DialingDeviceTileEntity.DIAL_RECEIVER_BLOCKED_MASK`).
pub const DIAL_RECEIVER_BLOCKED: i32 = 0x1;
/// The transmitter's beam is blocked (`DIAL_TRANSMITTER_BLOCKED_MASK`).
pub const DIAL_TRANSMITTER_BLOCKED: i32 = 0x2;
/// The destination coordinate is not a registered, loaded receiver (`DIAL_INVALID_DESTINATION_MASK`).
pub const DIAL_INVALID_DESTINATION: i32 = 0x4;
/// The dialing device has less than [`RF_PER_DIAL`] (`DIAL_DIALER_POWER_LOW_MASK`).
pub const DIAL_DIALER_POWER_LOW: i32 = 0x8;
/// The receiving machine has less than [`RECEIVER_MIN_RF`] (`DIAL_RECEIVER_POWER_LOW_MASK`).
pub const DIAL_RECEIVER_POWER_LOW: i32 = 0x10;
/// The player has no access to the transmitter (`DIAL_TRANSMITTER_NOACCESS`).
pub const DIAL_TRANSMITTER_NOACCESS: i32 = 0x20;
/// The player has no access to the receiver (`DIAL_RECEIVER_NOACCESS`).
pub const DIAL_RECEIVER_NOACCESS: i32 = 0x40;
/// The dial was interrupted (a dial with no coordinate clears the transmitter: `DIAL_INTERRUPTED`).
pub const DIAL_INTERRUPTED: i32 = 0x80;
/// The transmitter's dimension is not a loaded level (`DIAL_INVALID_SOURCE_MASK`).
pub const DIAL_INVALID_SOURCE: i32 = 0x100;
/// The destination dimension is short of power (`DIAL_DIMENSION_POWER_LOW_MASK`).
pub const DIAL_DIMENSION_POWER_LOW: i32 = 0x200;
/// No transmitter stands at the named coordinate (`DIAL_INVALID_TRANSMITTER`).
pub const DIAL_INVALID_TRANSMITTER: i32 = 0x400;

/// The message a dial's answer bitmask stands for: `GuiDialingDevice`'s status lines,
/// one name per bit the slice can produce.
#[must_use]
pub fn dial_status_text(mask: i32) -> &'static str {
    match mask {
        DIAL_OK => "ok",
        DIAL_INVALID_DESTINATION => "invalid destination",
        DIAL_DIALER_POWER_LOW => "dialer power low",
        DIAL_INVALID_TRANSMITTER => "no transmitter",
        DIAL_INVALID_SOURCE => "invalid source dimension",
        DIAL_INTERRUPTED => "interrupted",
        DIAL_RECEIVER_BLOCKED => "receiver blocked",
        DIAL_TRANSMITTER_BLOCKED => "transmitter blocked",
        DIAL_RECEIVER_POWER_LOW => "receiver power low",
        _ => "failed",
    }
}

// Slice 69: the dialing device's receiver check (`DialingDeviceTileEntity.checkStatus`).

/// `MatterReceiverTileEntity.checkStatus()` as a mask: the two blocks above it must be clear
/// first ([`DIAL_RECEIVER_BLOCKED`]), then its buffer must hold [`RECEIVER_MIN_RF`]
/// ([`DIAL_RECEIVER_POWER_LOW`]); otherwise [`DIAL_OK`].
#[must_use]
pub fn receiver_status_mask(clear_above: bool, energy: i32) -> i32 {
    if !clear_above {
        DIAL_RECEIVER_BLOCKED
    } else if energy < RECEIVER_MIN_RF {
        DIAL_RECEIVER_POWER_LOW
    } else {
        DIAL_OK
    }
}

/// The dialing device's half of a check (`DialingDeviceTileEntity.checkStatus`): one check
/// costs [`RF_PER_CHECK`] (the infusing discount is not carried), so `Some(left)` when the
/// buffer covers it and `None` when it is short (the answer is then [`DIAL_DIALER_POWER_LOW`]).
#[must_use]
pub fn charge_check(energy: i32) -> Option<i32> {
    (energy >= RF_PER_CHECK).then_some(energy - RF_PER_CHECK)
}

/// `TeleportDestinations` (the save's `TPDestinations` world data): every matter receiver
/// the game knows, by the integer id the dialing device and the simple dialer name it.
///
/// Upstream keeps three maps (coordinate to destination, id to coordinate, coordinate to
/// id) plus `lastId`; here one id-ordered map holds the pair and `last_id` survives a
/// removal, as upstream's does. A destination's name, private access and allowed players
/// are GUI-only fields and are not carried.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DestinationTable {
    destinations: BTreeMap<i32, Destination>,
    last_id: i32,
}

impl DestinationTable {
    /// The id `destination` is registered under, if any (`getIdForCoordinate`).
    #[must_use]
    pub fn id_for(&self, destination: &Destination) -> Option<i32> {
        self.destinations
            .iter()
            .find(|(_, known)| *known == destination)
            .map(|(id, _)| *id)
    }

    /// The destination an id names (`getCoordinateForId`).
    #[must_use]
    pub fn coordinate_for(&self, id: i32) -> Option<&Destination> {
        self.destinations.get(&id)
    }

    /// Register `destination` under `id` (`assignId`, the receiver's saved id after a move).
    pub fn assign(&mut self, destination: &Destination, id: i32) {
        self.destinations.insert(id, destination.clone());
        self.last_id = self.last_id.max(id);
    }

    /// Register `destination`, keeping its id or taking the next one (`getNewId`).
    pub fn new_id(&mut self, destination: &Destination) -> i32 {
        if let Some(id) = self.id_for(destination) {
            return id;
        }
        self.last_id += 1;
        self.destinations.insert(self.last_id, destination.clone());
        self.last_id
    }

    /// Forget `destination` and answer the id it held (`removeDestination`).
    pub fn remove(&mut self, destination: &Destination) -> Option<i32> {
        let id = self.id_for(destination)?;
        self.destinations.remove(&id);
        Some(id)
    }

    /// How many receivers are registered.
    #[must_use]
    pub fn len(&self) -> usize {
        self.destinations.len()
    }

    /// Whether no receiver is registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.destinations.is_empty()
    }

    /// The table in id order.
    pub fn entries(&self) -> impl Iterator<Item = (i32, &Destination)> {
        self.destinations
            .iter()
            .map(|(id, destination)| (*id, destination))
    }

    /// Read the saved table: a `lastId` line, then one `id<TAB>dimension<TAB>x<TAB>y<TAB>z`
    /// line per destination. A malformed line is skipped, as a missing id is in upstream's
    /// NBT decode, and a missing file is an empty table.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        let mut table = Self::default();
        for line in text.lines() {
            let line = line.trim_end();
            if let Some(rest) = line.strip_prefix("lastId\t") {
                table.last_id = rest.parse().unwrap_or(0);
                continue;
            }
            let fields: Vec<&str> = line.split('\t').collect();
            let [id, dimension, x, y, z] = fields.as_slice() else {
                continue;
            };
            let (Ok(id), Ok(x), Ok(y), Ok(z)) = (
                id.parse::<i32>(),
                x.parse::<i32>(),
                y.parse::<i32>(),
                z.parse::<i32>(),
            ) else {
                continue;
            };
            table.destinations.insert(
                id,
                Destination {
                    dimension: (*dimension).to_owned(),
                    pos: [x, y, z],
                },
            );
            table.last_id = table.last_id.max(id);
        }
        table
    }

    /// The saved form [`Self::parse`] reads back.
    #[must_use]
    pub fn format(&self) -> String {
        let mut out = format!("lastId\t{}\n", self.last_id);
        for (id, destination) in &self.destinations {
            out.push_str(&format!(
                "{id}\t{}\t{}\t{}\t{}\n",
                destination.dimension, destination.pos[0], destination.pos[1], destination.pos[2]
            ));
        }
        out
    }
}

/// What a matter receiver's tick does to the table (`MatterReceiverTileEntity.tickServer`):
/// when the saved id does not map to this receiver's own coordinate, register it (keeping a
/// valid saved id, taking the next one otherwise) and answer the id to save. `None` means
/// the receiver is already registered and the tick writes nothing.
pub fn receiver_registration(
    table: &mut DestinationTable,
    destination: &Destination,
    stored_id: i32,
) -> Option<i32> {
    if table.coordinate_for(stored_id) == Some(destination) {
        return None;
    }
    if stored_id >= 0 {
        table.assign(destination, stored_id);
        Some(stored_id)
    } else {
        Some(table.new_id(destination))
    }
}

/// `SimpleDialerTileEntity.update()`: a redstone change dials only on a rising edge. The
/// falling edge records the new level and dials nothing.
#[must_use]
pub fn simple_dialer_rising(prev_in: bool, powered: bool) -> bool {
    powered && !prev_in
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tank(fluid: &str, amount: i32) -> Tank {
        Tank {
            fluid: Some(fluid.to_owned()),
            amount,
        }
    }

    #[test]
    fn an_empty_tank_is_level_zero_and_a_full_one_level_eight() {
        assert_eq!(fill_level(0), 0);
        assert_eq!(fill_level(-1), 0);
        assert_eq!(fill_level(CAPACITY), 8);
        assert_eq!(fill_level(CAPACITY * 2), 8, "the level is capped at 8");
    }

    #[test]
    fn the_level_rises_one_step_per_four_thousand_millibuckets() {
        assert_eq!(fill_level(1), 1);
        assert_eq!(fill_level(3_999), 1);
        assert_eq!(fill_level(4_000), 2);
        assert_eq!(fill_level(8_000), 3);
        assert_eq!(fill_level(12_000), 4);
        assert_eq!(fill_level(31_999), 8);
    }

    #[test]
    fn a_new_tank_is_empty() {
        let tank = Tank::new();
        assert_eq!(tank.amount, 0);
        assert_eq!(tank.fluid, None);
        assert_eq!(tank.level(), 0);
        assert_eq!(tank.room(), CAPACITY);
    }

    #[test]
    fn a_tank_takes_one_fluid_at_a_time() {
        let mut tank = Tank::new();
        assert!(tank.accepts("minecraft:water"));
        assert_eq!(tank.insert("minecraft:water", BUCKET), 0);
        assert_eq!(tank.fluid.as_deref(), Some("minecraft:water"));
        assert_eq!(tank.amount, BUCKET);
        assert!(tank.accepts("minecraft:water"));
        assert!(!tank.accepts("minecraft:lava"));
        assert_eq!(
            tank.insert("minecraft:lava", BUCKET),
            BUCKET,
            "a different fluid is refused whole"
        );
        assert_eq!(tank.amount, BUCKET);
        assert_eq!(tank.fluid.as_deref(), Some("minecraft:water"));
    }

    #[test]
    fn a_fill_is_clamped_to_the_room_left() {
        let mut tank = tank("minecraft:water", 31_500);
        assert_eq!(tank.room(), 500);
        assert_eq!(tank.insert("minecraft:water", BUCKET), 500);
        assert_eq!(tank.amount, CAPACITY);
        assert_eq!(tank.level(), 8);
        assert_eq!(tank.insert("minecraft:water", BUCKET), BUCKET);
        assert_eq!(tank.amount, CAPACITY);
    }

    #[test]
    fn a_fill_of_nothing_changes_nothing() {
        let mut tank = Tank::new();
        assert_eq!(tank.insert("minecraft:water", 0), 0);
        assert_eq!(tank.amount, 0);
        assert_eq!(tank.fluid, None, "a zero fill does not choose a fluid");
        assert_eq!(tank.insert("minecraft:water", -5), -5);
        assert_eq!(tank.amount, 0);
    }

    #[test]
    fn a_drain_gives_what_was_asked_up_to_what_is_held() {
        let mut tank = tank("minecraft:water", 1_500);
        assert_eq!(tank.extract(400), 400);
        assert_eq!(tank.amount, 1_100);
        assert_eq!(tank.extract(5_000), 1_100);
        assert_eq!(tank.amount, 0);
        assert_eq!(tank.fluid, None, "an emptied tank holds no fluid");
        assert_eq!(tank.extract(BUCKET), 0);
    }

    #[test]
    fn a_water_bucket_fills_an_empty_tank() {
        let tank = Tank::new();
        assert_eq!(
            bucket_click("minecraft:water_bucket", &tank),
            Click::Fill {
                fluid: "minecraft:water",
                result: "minecraft:bucket"
            }
        );
    }

    #[test]
    fn a_lava_bucket_fills_an_empty_tank() {
        let tank = Tank::new();
        assert_eq!(
            bucket_click("minecraft:lava_bucket", &tank),
            Click::Fill {
                fluid: "minecraft:lava",
                result: "minecraft:bucket"
            }
        );
    }

    #[test]
    fn an_empty_bucket_drains_one_whole_bucket() {
        let tank = tank("minecraft:water", BUCKET);
        assert_eq!(
            bucket_click("minecraft:bucket", &tank),
            Click::Drain {
                result: "minecraft:water_bucket"
            }
        );
    }

    #[test]
    fn a_tank_holding_lava_drains_a_lava_bucket() {
        let tank = tank("minecraft:lava", 5_000);
        assert_eq!(
            bucket_click("minecraft:bucket", &tank),
            Click::Drain {
                result: "minecraft:lava_bucket"
            }
        );
    }

    #[test]
    fn an_empty_bucket_on_an_empty_tank_does_nothing() {
        assert_eq!(
            bucket_click("minecraft:bucket", &Tank::new()),
            Click::Refused
        );
    }

    #[test]
    fn less_than_a_whole_bucket_cannot_fill_a_bucket() {
        let tank = tank("minecraft:water", BUCKET - 1);
        assert_eq!(bucket_click("minecraft:bucket", &tank), Click::Refused);
    }

    #[test]
    fn a_bucket_that_does_not_fit_is_refused() {
        let tank = tank("minecraft:water", CAPACITY - 500);
        assert_eq!(
            bucket_click("minecraft:water_bucket", &tank),
            Click::Refused
        );
    }

    #[test]
    fn a_bucket_of_another_fluid_is_refused() {
        let tank = tank("minecraft:water", BUCKET);
        assert_eq!(bucket_click("minecraft:lava_bucket", &tank), Click::Refused);
    }

    #[test]
    fn a_full_water_tank_takes_no_more_water() {
        let tank = tank("minecraft:water", CAPACITY);
        assert_eq!(
            bucket_click("minecraft:water_bucket", &tank),
            Click::Refused
        );
    }

    #[test]
    fn a_non_container_is_not_the_tanks_click() {
        assert_eq!(
            bucket_click("minecraft:stone", &Tank::new()),
            Click::NotYours
        );
        assert_eq!(
            bucket_click("minecraft:milk_bucket", &Tank::new()),
            Click::NotYours,
            "milk is no fluid in this game, so its bucket is no fluid container"
        );
        assert_eq!(
            bucket_click("rftoolsutility:tank", &Tank::new()),
            Click::NotYours
        );
    }

    #[test]
    fn a_water_filter_refuses_lava_and_admits_water() {
        let tank = Tank::new();
        assert_eq!(
            bucket_click_filtered(
                "minecraft:lava_bucket",
                &tank,
                Some("minecraft:water_bucket")
            ),
            Click::Refused,
            "the filter locks the tank to water"
        );
        assert_eq!(
            bucket_click_filtered(
                "minecraft:water_bucket",
                &tank,
                Some("minecraft:water_bucket")
            ),
            Click::Fill {
                fluid: "minecraft:water",
                result: "minecraft:bucket"
            }
        );
    }

    #[test]
    fn a_cleared_filter_admits_lava() {
        let tank = Tank::new();
        let lava = Click::Fill {
            fluid: "minecraft:lava",
            result: "minecraft:bucket",
        };
        assert_eq!(
            bucket_click_filtered("minecraft:lava_bucket", &tank, None),
            lava
        );
        assert_eq!(
            bucket_click_filtered("minecraft:lava_bucket", &tank, Some("minecraft:bucket")),
            lava,
            "an empty bucket in the filter locks nothing"
        );
    }

    #[test]
    fn a_filter_never_blocks_draining() {
        let tank = tank("minecraft:water", BUCKET);
        assert_eq!(
            bucket_click_filtered("minecraft:bucket", &tank, Some("minecraft:lava_bucket")),
            Click::Drain {
                result: "minecraft:water_bucket"
            },
            "isFluidValid gates a fill, not a drain"
        );
    }

    #[test]
    fn the_filter_slot_takes_only_fluid_containers() {
        assert!(holds_filter_item("minecraft:water_bucket"));
        assert!(holds_filter_item("minecraft:lava_bucket"));
        assert!(holds_filter_item("minecraft:bucket"));
        assert!(!holds_filter_item("minecraft:stone"));
        assert!(!holds_filter_item("minecraft:diamond"));
    }

    #[test]
    fn an_unreadable_filter_locks_the_tank() {
        let tank = Tank::new();
        assert_eq!(
            bucket_click_filtered("minecraft:water_bucket", &tank, Some("minecraft:stone")),
            Click::Refused,
            "a filter the runtime cannot read locks rather than admits everything"
        );
    }

    #[test]
    fn a_non_container_is_not_the_tanks_click_whatever_the_filter() {
        assert_eq!(
            bucket_click_filtered(
                "minecraft:stone",
                &Tank::new(),
                Some("minecraft:water_bucket")
            ),
            Click::NotYours
        );
    }

    #[test]
    fn a_fill_then_a_drain_leaves_the_tank_as_it_was() {
        let mut tank = Tank::new();
        let Click::Fill { fluid, .. } = bucket_click("minecraft:water_bucket", &tank) else {
            panic!("a water bucket must fill an empty tank");
        };
        assert_eq!(tank.insert(fluid, BUCKET), 0);
        assert_eq!(tank.level(), 1);
        assert_eq!(
            bucket_click("minecraft:bucket", &tank),
            Click::Drain {
                result: "minecraft:water_bucket"
            }
        );
        assert_eq!(tank.extract(BUCKET), BUCKET);
        assert_eq!(tank, Tank::new());
    }

    #[test]
    fn an_empty_tank_carries_nothing_on_its_item() {
        assert_eq!(carried(&Tank::new()), None);
        assert_eq!(
            carried(&Tank {
                fluid: None,
                amount: 4_000
            }),
            None,
            "an amount without a fluid carries nothing"
        );
    }

    #[test]
    fn a_broken_tank_carries_exactly_what_it_holds() {
        let held = tank("minecraft:water", 5_000);
        assert_eq!(carried(&held), Some(&held));
        let full = tank("minecraft:lava", CAPACITY);
        assert_eq!(carried(&full), Some(&full));
        let one = tank("minecraft:water", 1);
        assert_eq!(carried(&one), Some(&one), "a single millibucket travels");
    }

    #[test]
    fn a_carried_tank_is_restored_at_most_the_capacity() {
        assert_eq!(
            clamped(&tank("minecraft:water", 99_999)),
            tank("minecraft:water", CAPACITY),
            "a doctored item is clamped, as FluidTank.setFluid clamps it"
        );
        assert_eq!(
            clamped(&tank("minecraft:water", CAPACITY * 2)),
            tank("minecraft:water", CAPACITY)
        );
        assert_eq!(clamped(&tank("minecraft:water", -5)), Tank::new());
        assert_eq!(
            clamped(&Tank {
                fluid: None,
                amount: 1_000
            }),
            Tank::new(),
            "an amount without a fluid restores empty"
        );
        let held = tank("minecraft:lava", 5_000);
        assert_eq!(clamped(&held), held, "a carried tank comes back unchanged");
    }

    // -- the crafter (slice 3) -------------------------------------------------

    fn stack(item: &str, count: u32) -> Option<Stack> {
        Some(Stack {
            item: item.to_owned(),
            count,
        })
    }

    fn ids(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    fn grid(cells: [Vec<String>; 9]) -> [Vec<String>; 9] {
        cells
    }

    #[test]
    fn each_crafter_tier_keeps_its_own_number_of_recipes() {
        assert_eq!(
            CrafterTier::Tier1.recipes(),
            2,
            "the jar's \"up to 2 recipes\""
        );
        assert_eq!(
            CrafterTier::Tier2.recipes(),
            4,
            "the jar's \"up to 4 recipes\""
        );
        assert_eq!(
            CrafterTier::Tier3.recipes(),
            8,
            "the jar's \"up to 8 recipes\""
        );
    }

    #[test]
    fn a_crafter_tier_is_found_by_its_own_block() {
        assert_eq!(
            CrafterTier::from_block("rftoolsutility:crafter1"),
            Some(CrafterTier::Tier1)
        );
        assert_eq!(
            CrafterTier::from_block("rftoolsutility:crafter2"),
            Some(CrafterTier::Tier2)
        );
        assert_eq!(
            CrafterTier::from_block("rftoolsutility:crafter3"),
            Some(CrafterTier::Tier3)
        );
        assert_eq!(CrafterTier::from_block("rftoolsutility:crafter4"), None);
        assert_eq!(
            CrafterTier::from_block("rftoolsutility:tank"),
            None,
            "another machine is not a crafter"
        );
        assert_eq!(CrafterTier::from_block(""), None);
    }

    #[test]
    fn every_crafter_tier_has_its_own_identity_and_slot() {
        for (slot, tier) in CrafterTier::ALL.iter().enumerate() {
            assert_eq!(tier.index(), slot, "{tier:?} is not in its own table slot");
            assert_eq!(
                tier.block(),
                tier.type_id(),
                "{tier:?}: the carried block_entity_data names the block entity"
            );
            assert_eq!(tier.block(), format!("rftoolsutility:{}", tier.kind()));
            assert_eq!(CrafterTier::from_block(tier.block()), Some(*tier));
        }
        let kinds: Vec<&str> = CrafterTier::ALL.iter().map(|tier| tier.kind()).collect();
        assert_eq!(kinds, ["crafter1", "crafter2", "crafter3"]);
    }

    #[test]
    fn a_crafter_burns_one_operation_in_slow_mode_and_five_in_fast() {
        assert_eq!(steps(Speed::Slow, CRAFTER_CAPACITY), 1);
        assert_eq!(steps(Speed::Fast, CRAFTER_CAPACITY), FAST_OPERATIONS);
    }

    #[test]
    fn energy_pays_for_no_more_operations_than_it_covers() {
        assert_eq!(
            steps(Speed::Fast, 250),
            2,
            "250 RF pays for two 100 RF operations"
        );
        assert_eq!(
            steps(Speed::Fast, 99),
            0,
            "less than one operation runs none"
        );
        assert_eq!(steps(Speed::Slow, 0), 0);
        assert_eq!(steps(Speed::Fast, -500), 0, "a nonsense amount runs none");
        assert_eq!(spend(3), 3 * RF_PER_OPERATION);
        assert_eq!(spend(0), 0);
    }

    #[test]
    fn one_log_crafts_from_the_buffer() {
        // `minecraft:oak_planks` is shapeless: one log, one filled cell.
        let cells = grid([
            ids(&["minecraft:oak_log"]),
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
        ]);
        let mut buffer = vec![None; BUFFER_IN_SLOTS];
        buffer[0] = stack("minecraft:oak_log", 3);
        let takes = plan(&cells, &buffer, false).expect("one log feeds the one cell");
        assert_eq!(takes, vec![Take { cell: 0, slot: 0 }]);
        assert!(consume(&takes, &mut buffer, false));
        assert_eq!(buffer[0], stack("minecraft:oak_log", 2));
    }

    #[test]
    fn a_cell_accepts_any_item_of_its_ingredient() {
        // A `#minecraft:planks` cell: four ids, the buffer holds the third.
        let cells = grid([
            ids(&[
                "minecraft:oak_planks",
                "minecraft:birch_planks",
                "minecraft:spruce_planks",
            ]),
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
        ]);
        let mut buffer = vec![None; BUFFER_IN_SLOTS];
        buffer[7] = stack("minecraft:spruce_planks", 1);
        let takes = plan(&cells, &buffer, false).expect("spruce is a plank");
        assert_eq!(takes, vec![Take { cell: 0, slot: 7 }]);
    }

    #[test]
    fn one_slot_can_feed_several_cells() {
        // Upstream splits one item per cell out of the same slot while it still holds more than
        // `keep`; two cells of one ingredient are fed by one slot of two.
        let cells = grid([
            ids(&["minecraft:oak_log"]),
            ids(&["minecraft:oak_log"]),
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
        ]);
        let mut two = vec![None; BUFFER_IN_SLOTS];
        two[0] = stack("minecraft:oak_log", 2);
        let takes = plan(&cells, &two, false).expect("one slot of two feeds two cells");
        assert_eq!(
            takes,
            vec![Take { cell: 0, slot: 0 }, Take { cell: 1, slot: 0 }]
        );
        assert!(consume(&takes, &mut two, false));
        assert_eq!(two[0], None, "both logs left the slot");
        // One item cannot feed two cells, and keep-one leaves the last one behind.
        let mut one = vec![None; BUFFER_IN_SLOTS];
        one[0] = stack("minecraft:oak_log", 1);
        assert_eq!(plan(&cells, &one, false), None);
        let mut kept = vec![None; BUFFER_IN_SLOTS];
        kept[0] = stack("minecraft:oak_log", 2);
        assert_eq!(
            plan(&cells, &kept, true),
            None,
            "keep-one needs a spare item"
        );
        kept[0] = stack("minecraft:oak_log", 3);
        assert_eq!(plan(&cells, &kept, true).map(|takes| takes.len()), Some(2));
        // A second slot is not needed either way.
        let mut spread = vec![None; BUFFER_IN_SLOTS];
        spread[0] = stack("minecraft:oak_log", 1);
        spread[3] = stack("minecraft:oak_log", 1);
        let takes = plan(&cells, &spread, false).expect("two slots feed two cells");
        assert_eq!(
            takes,
            vec![Take { cell: 0, slot: 0 }, Take { cell: 1, slot: 3 }]
        );
    }

    #[test]
    fn keeping_one_leaves_the_last_item_behind() {
        let cells = grid([
            ids(&["minecraft:oak_log"]),
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
        ]);
        let mut one = vec![None; BUFFER_IN_SLOTS];
        one[3] = stack("minecraft:oak_log", 1);
        assert_eq!(
            plan(&cells, &one, true),
            None,
            "keep-one needs more than one item to take one"
        );
        let mut two = vec![None; BUFFER_IN_SLOTS];
        two[3] = stack("minecraft:oak_log", 2);
        let takes = plan(&cells, &two, true).expect("the second log is spare");
        assert!(consume(&takes, &mut two, true));
        assert_eq!(two[3], stack("minecraft:oak_log", 1), "one log is kept");
    }

    #[test]
    fn an_empty_grid_has_no_operation() {
        let cells = grid([
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
        ]);
        let mut buffer = vec![None; BUFFER_IN_SLOTS];
        buffer[0] = stack("minecraft:oak_log", 5);
        assert_eq!(plan(&cells, &buffer, false), None);
        assert!(!consume(&[], &mut buffer, false), "an empty take consumes");
        assert_eq!(buffer[0], stack("minecraft:oak_log", 5));
    }

    #[test]
    fn the_output_merges_up_to_the_stack_limit() {
        let out = vec![None, stack("minecraft:oak_planks", 60), None, None];
        let four = Stack {
            item: "minecraft:oak_planks".to_owned(),
            count: 4,
        };
        let slots =
            placements(std::slice::from_ref(&four), &out, &|_| 64).expect("60 + 4 fits a 64 stack");
        assert_eq!(
            slots,
            vec![1],
            "it merges into the slot that already holds planks"
        );
        let pickaxe = Stack {
            item: "minecraft:wooden_pickaxe".to_owned(),
            count: 1,
        };
        let two = vec![pickaxe.clone(), pickaxe];
        assert_eq!(
            placements(&two, &[None, None, None, None], &|_| 1),
            Some(vec![0, 1]),
            "unstackable results take a slot each"
        );
    }

    #[test]
    fn a_full_output_buffer_refuses_the_operation() {
        let out = vec![
            stack("minecraft:wooden_pickaxe", 1),
            stack("minecraft:wooden_sword", 1),
            stack("minecraft:wooden_shovel", 1),
            stack("minecraft:wooden_axe", 1),
        ];
        let hoe = Stack {
            item: "minecraft:wooden_hoe".to_owned(),
            count: 1,
        };
        assert_eq!(placements(&[hoe], &out, &|_| 1), None);
    }

    #[test]
    fn an_internal_result_lands_in_the_input_buffer_where_the_next_recipe_reads_it() {
        let range = result_range(CraftMode::Int);
        assert_eq!(range, BUFFER_IN..BUFFER_IN + BUFFER_IN_SLOTS);
        assert_eq!(
            CraftMode::default(),
            CraftMode::Ext,
            "upstream's CraftingRecipe defaults to Ext"
        );
        assert_eq!(CraftMode::Int.name(), "Int");
        assert_eq!(CraftMode::parse("ext"), Some(CraftMode::Ext));
        assert_eq!(CraftMode::parse("INT"), Some(CraftMode::Int));
        assert_eq!(CraftMode::parse("chain"), None);
    }

    #[test]
    fn an_external_result_lands_in_the_output_slots() {
        assert_eq!(
            result_range(CraftMode::Ext),
            BUFFER_OUT..BUFFER_OUT + BUFFER_OUT_SLOTS
        );
    }

    // -- the spawner (slice 4) -------------------------------------------------

    fn mob(entity: &str, power: i32) -> MobRecipe {
        MobRecipe {
            entity: entity.to_owned(),
            power,
            matter: [0.1, 0.2, 20.0],
            objects: [Vec::new(), Vec::new(), Vec::new()],
        }
    }

    #[test]
    fn a_recipe_is_found_by_the_mob_it_spawns() {
        let zombie = mob("minecraft:zombie", 800);
        let blaze = MobRecipe {
            entity: "minecraft:blaze".to_owned(),
            power: 1_000,
            matter: [0.1, 0.5, 30.0],
            objects: [Vec::new(), Vec::new(), Vec::new()],
        };
        let recipes = [zombie, blaze];
        assert_eq!(
            recipe_for(&recipes, "minecraft:blaze").map(|recipe| recipe.power),
            Some(1_000),
            "the table is keyed by entity id, not by file name"
        );
        assert_eq!(recipe_for(&recipes, "minecraft:zombie"), Some(&recipes[0]));
        assert_eq!(
            recipe_for(&recipes, "minecraft:not_a_mob"),
            None,
            "a mob no recipe names cannot be spawned"
        );
        assert_eq!(recipe_for(&[], "minecraft:zombie"), None);
    }

    #[test]
    fn a_spawn_costs_the_recipes_own_power_once() {
        assert_eq!(spawn_once(800, 800), Some(0), "exact pay is a spawn");
        assert_eq!(spawn_once(5_000, 800), Some(4_200));
        assert_eq!(
            spawn_once(799, 800),
            None,
            "one FE short is no spawn, and nothing is spent"
        );
        assert_eq!(spawn_once(0, 800), None);
        assert_eq!(
            spawn_once(1_000, 1_000),
            Some(0),
            "a blaze costs its own 1,000"
        );
    }

    #[test]
    fn a_machine_with_no_known_cost_spawns_nothing() {
        assert_eq!(
            spawn_once(200_000, 0),
            None,
            "a machine with no recipe cost must not spawn for free"
        );
        assert_eq!(spawn_once(200_000, -1), None);
        assert_eq!(
            spawn_once(0, 0),
            None,
            "an empty buffer with no cost is still no spawn"
        );
    }

    #[test]
    fn a_spawn_lands_on_the_neighbour_the_facing_names() {
        assert_eq!(
            spawn_at([200, 101, 0], "north"),
            Some([200.5, 101.0, -0.5]),
            "north is -z, and x/z are centred as `moveTo` centres them"
        );
        assert_eq!(spawn_at([200, 101, 0], "south"), Some([200.5, 101.0, 1.5]));
        assert_eq!(spawn_at([200, 101, 0], "east"), Some([201.5, 101.0, 0.5]));
        assert_eq!(spawn_at([200, 101, 0], "west"), Some([199.5, 101.0, 0.5]));
        assert_eq!(
            spawn_at([200, 101, 0], "up"),
            None,
            "the port's four-way facing has no up: the block cannot be turned up"
        );
        assert_eq!(spawn_at([200, 101, 0], ""), None);
    }

    #[test]
    fn a_spawn_needs_every_matter_type_the_recipe_names() {
        let needs = [0.1, 0.2, 20.0];
        assert!(
            !matter_ready(needs, [0.1, 0.2, 19.9]),
            "one matter type one unit short is not enough"
        );
        assert!(
            !matter_ready(needs, [0.0, 0.0, 0.0]),
            "an empty store is not enough"
        );
        assert!(matter_ready(needs, needs), "exactly the amounts is enough");
        assert!(
            matter_ready(needs, [0.1, 0.2, 20.0]),
            "the recipe's own floats are the bound"
        );
        assert!(
            matter_ready(needs, [1.0, 1.0, 6_400.0]),
            "a full store is enough"
        );
        assert!(
            matter_ready([0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
            "a recipe that asks for no matter needs none"
        );
    }

    #[test]
    fn a_spawn_spends_each_matter_type_by_its_own_amount() {
        let needs = [0.5, 0.25, 20.0];
        assert_eq!(
            spend_matter([0.5, 0.25, 20.0], needs),
            [0.0, 0.0, 0.0],
            "exactly the amounts leaves nothing"
        );
        assert_eq!(
            spend_matter([1.0, 1.0, 24.0], needs),
            [0.5, 0.75, 4.0],
            "each store is short by its own amount, not by one of them"
        );
        assert_eq!(
            spend_matter([0.1, 0.2, 20.0], [0.1, 0.2, 20.0]),
            [0.0, 0.0, 0.0],
            "the recipe's own floats cancel exactly"
        );
    }

    #[test]
    fn a_spawn_with_power_but_no_matter_keeps_its_buffer() {
        let needs = [0.1, 0.2, 20.0];
        assert_eq!(
            spawn_cycle(800, 800, needs, [0.0, 0.0, 0.0]),
            None,
            "800 FE and no matter must not spend the FE"
        );
        assert_eq!(
            spawn_cycle(800, 800, needs, [0.1, 0.2, 19.9]),
            None,
            "one type one unit short must not spend anything"
        );
    }

    #[test]
    fn a_spawn_pays_the_recipe_once_the_matter_is_there() {
        let needs = [0.1, 0.2, 20.0];
        assert_eq!(
            spawn_cycle(800, 800, needs, needs),
            Some((0, [0.0, 0.0, 0.0])),
            "exactly the power and exactly the matter is one spawn"
        );
        assert_eq!(
            spawn_cycle(1_000, 800, needs, [0.6, 0.7, 20.5]),
            Some((200, [0.5, 0.5, 0.5])),
            "the buffer keeps its change and each store is short by its own amount"
        );
        assert_eq!(
            spawn_cycle(799, 800, needs, needs),
            None,
            "one FE short is no spawn, and the matter is not spent"
        );
        assert_eq!(
            spawn_cycle(800, 0, needs, needs),
            None,
            "a machine with no recipe cost does not spawn for free"
        );
    }

    #[test]
    fn matter_accumulates_up_to_the_spawners_storage() {
        assert_eq!(
            add_matter(0.0, 0.1),
            0.1,
            "a beamer's send adds to the store"
        );
        assert_eq!(add_matter(0.1, 0.1), 0.2);
        assert_eq!(
            add_matter(6_300.0, 200.0),
            MATTER_STORAGE,
            "maxMatterStorage caps one store"
        );
        assert_eq!(add_matter(MATTER_STORAGE, 1.0), MATTER_STORAGE);
        assert_eq!(
            add_matter(0.5, -1.0),
            0.0,
            "a harness drain stops at an empty store"
        );
    }

    // -- the matter beamer (slice 8) -------------------------------------------

    /// The jar's `minecraft_zombie.json` sources: rotten flesh, a list of three blocks, and the
    /// empty (living) form.
    fn zombie_objects() -> [Vec<MatterSource>; 3] {
        [
            vec![MatterSource::Material("minecraft:rotten_flesh".to_owned())],
            vec![
                MatterSource::Material("minecraft:dirt".to_owned()),
                MatterSource::Material("minecraft:gravel".to_owned()),
                MatterSource::Material("minecraft:sand".to_owned()),
            ],
            vec![],
        ]
    }

    /// The jar's `living/*` yield tags, as far as the tests need them.
    fn living(item: &str) -> f32 {
        match item {
            "minecraft:beef" => HIGH_YIELD,
            "minecraft:apple" => AVERAGE_YIELD,
            "minecraft:cactus" => LOW_YIELD,
            _ => 0.0,
        }
    }

    /// The jar's `minecraft_blaze.json` item1: a tag, not an item.
    fn in_tag(item: &str, tag: &str) -> bool {
        (item, tag) == ("minecraft:blaze_rod", "c:rods/blaze")
    }

    #[test]
    fn a_material_feeds_the_type_its_object_names() {
        let objects = zombie_objects();
        assert_eq!(
            matter_for(&objects, "minecraft:rotten_flesh", in_tag, living),
            Some((0, 1.0)),
            "item1 is a single item"
        );
        assert_eq!(
            matter_for(&objects, "minecraft:gravel", in_tag, living),
            Some((1, 1.0)),
            "item2 is a list, and its second entry feeds the same type"
        );
        assert_eq!(
            matter_for(&objects, "minecraft:apple", in_tag, living),
            Some((2, 1.0)),
            "item3 is the empty (living) form, and apple is an average yield"
        );
        assert_eq!(
            matter_for(&objects, "minecraft:cobblestone", in_tag, living),
            None,
            "an item no object names feeds nothing"
        );
    }

    #[test]
    fn a_tag_object_matches_a_member_and_refuses_another() {
        let objects = [
            vec![MatterSource::Tagged("c:rods/blaze".to_owned())],
            Vec::new(),
            Vec::new(),
        ];
        assert_eq!(
            matter_for(&objects, "minecraft:blaze_rod", in_tag, living),
            Some((0, 1.0)),
            "a tag object takes its members"
        );
        assert_eq!(
            matter_for(&objects, "minecraft:stick", in_tag, living),
            None,
            "a tag object refuses a non-member (and the living form after it yields nothing)"
        );
    }

    #[test]
    fn the_living_form_takes_its_yield_tags_factor() {
        let objects = zombie_objects();
        assert_eq!(
            matter_for(&objects, "minecraft:beef", in_tag, living),
            Some((2, HIGH_YIELD)),
            "a highyield item is worth 1.5 blocks"
        );
        assert_eq!(
            matter_for(&objects, "minecraft:apple", in_tag, living),
            Some((2, AVERAGE_YIELD))
        );
        assert_eq!(
            matter_for(&objects, "minecraft:cactus", in_tag, living),
            Some((2, LOW_YIELD))
        );
        assert_eq!(
            matter_for(&objects, "minecraft:stone", in_tag, living),
            None,
            "a living item in no yield tag adds nothing, so the port refuses it instead of \
             consuming it for zero matter (the upstream defect)"
        );
    }

    #[test]
    fn a_send_moves_one_block_for_two_thousand_fe() {
        let send = beam_send(
            &zombie_objects(),
            "minecraft:rotten_flesh",
            8,
            4_000,
            in_tag,
            living,
        )
        .expect("8 blocks, 4,000 FE and a matching item is a send");
        assert_eq!(
            (send.index, send.blocks, send.rf),
            (0, 1, 2_000),
            "one block per send at 2,000 FE, as beamBlocksPerSend and beamRfPerObject say"
        );
        assert_eq!(send.matter, 1.0, "an item object yields one unit a block");
        assert_eq!(beam_blocks(0), 0, "an empty slot moves nothing");
        assert_eq!(beam_blocks(8), BEAM_BLOCKS_PER_SEND);
        assert_eq!(beam_cost(BEAM_BLOCKS_PER_SEND), BEAM_RF_PER_OBJECT);
    }

    #[test]
    fn a_send_without_the_power_moves_nothing() {
        assert_eq!(
            beam_send(
                &zombie_objects(),
                "minecraft:rotten_flesh",
                8,
                1_999,
                in_tag,
                living
            ),
            None,
            "one FE short of the cost is no send"
        );
        assert_eq!(
            beam_send(
                &zombie_objects(),
                "minecraft:rotten_flesh",
                0,
                4_000,
                in_tag,
                living
            ),
            None,
            "an empty slot is no send, and costs nothing"
        );
        assert_eq!(
            beam_send(
                &zombie_objects(),
                "minecraft:cobblestone",
                8,
                4_000,
                in_tag,
                living
            ),
            None,
            "an item the recipe does not take is refused instead of burning the FE"
        );
    }

    #[test]
    fn a_send_adds_the_blocks_times_the_factor() {
        let send = beam_send(
            &zombie_objects(),
            "minecraft:beef",
            8,
            4_000,
            in_tag,
            living,
        )
        .expect("beef is a living item of the zombie recipe");
        assert_eq!(send.matter, HIGH_YIELD, "a highyield block is 1.5 units");
        assert_eq!(
            add_matter(2.0, send.matter),
            3.5,
            "the store takes the send's matter"
        );
        assert_eq!(
            add_matter(MATTER_STORAGE, send.matter),
            MATTER_STORAGE,
            "the spawner's 6,400 cap still applies"
        );
    }

    #[test]
    fn a_link_reaches_eight_blocks_and_no_further() {
        assert!(
            beam_reach([200, 101, -12], [200, 101, -16]),
            "4 blocks away"
        );
        assert!(
            beam_reach([200, 101, -12], [202, 101, -16]),
            "4.47 blocks away, the arena's own layout"
        );
        assert!(
            !beam_reach([200, 101, -12], [202, 101, 0]),
            "12.17 blocks away is past maxBeamDistance"
        );
        assert_eq!(MAX_BEAM_DISTANCE, 8.0);
    }

    #[test]
    fn a_send_is_due_every_twenty_ticks() {
        assert!(beam_due(0));
        assert!(beam_due(BEAM_TICKTIME));
        assert!(beam_due(2 * BEAM_TICKTIME));
        assert!(!beam_due(BEAM_TICKTIME - 1));
        assert!(!beam_due(BEAM_TICKTIME + 1));
        assert_eq!(BEAM_TICKTIME, 20, "MatterBeamerTileEntity.TICKTIME");
    }

    // ---- slice 9: the teleporter family ----

    #[test]
    fn a_cross_dimension_dial_costs_one_hundred_thousand_and_fifty_ticks() {
        let from = [200, 101, -12];
        let to = [200, 64, 8];
        assert_eq!(start_cost(from, to, false), 100_000, "rfStartTeleportDim");
        assert_eq!(start_time(from, to, false), 50, "timeTeleportBaseDim");
        // The distance must be ignored across dimensions.
        assert_eq!(
            start_cost(from, [0, 0, 0], false),
            start_cost(from, to, false)
        );
    }

    #[test]
    fn a_local_dial_costs_distance_and_is_capped() {
        let from = [0, 0, 0];
        // dist 10 -> 5000 + 10*10 = 5100 RF, 5 + 10*10/1000 = 5 ticks.
        assert_eq!(start_cost(from, [10, 0, 0], true), 5_100);
        assert_eq!(start_time(from, [10, 0, 0], true), 5);
        // A far local dial is capped at the cross-dimension values.
        assert_eq!(start_cost(from, [20_000, 0, 0], true), START_DIM_RF);
        assert_eq!(start_time(from, [20_000, 0, 0], true), TIME_DIM);
        // A diagonal uses the euclidean distance ( Vec3.distanceTo ).
        assert_eq!(start_cost([0, 0, 0], [3, 4, 0], true), 5_050);
    }

    #[test]
    fn a_receiver_needs_clear_space_and_power() {
        assert!(receiver_ready(true, 5_000));
        assert!(receiver_ready(true, 50_000));
        assert!(
            !receiver_ready(false, 50_000),
            "a blocked receiver is not ready"
        );
        assert!(!receiver_ready(true, 4_999), "one FE short is not ready");
        assert_eq!(RECEIVER_MIN_RF, 5_000);
    }

    #[test]
    fn the_beam_covers_the_two_blocks_above_the_transmitter() {
        let block = [200, 101, -12];
        // Feet inside the box (x in 200..201, y in 102..104, z in -12..-11).
        assert!(in_beam(block, [200.5, 102.0, -11.5]));
        assert!(in_beam(block, [200.5, 103.5, -11.5]));
        // Above and beside the box are outside.
        assert!(!in_beam(block, [200.5, 104.5, -11.5]));
        assert!(!in_beam(block, [201.5, 102.5, -11.5]));
        assert!(!in_beam(block, [200.5, 101.0, -11.5]));
    }

    #[test]
    fn charging_pays_the_fee_and_refuses_when_short() {
        assert_eq!(charge_tick(1_000), Some(500));
        assert_eq!(charge_tick(500), Some(0));
        assert_eq!(charge_tick(499), None, "one FE short does not pay");
        assert_eq!(RF_PER_TICK, 500);
    }

    // ---- slice 41: the charged porter ----

    fn porter_to(pos: [i32; 3]) -> PorterData {
        PorterData {
            energy: PORTER_CAPACITY,
            target: Some(Destination {
                dimension: "minecraft:the_end".to_owned(),
                pos,
            }),
            targets: vec![None; ADVANCED_MAX_TARGETS],
            timer: -1,
        }
    }

    fn dest(pos: [i32; 3]) -> Destination {
        Destination {
            dimension: "minecraft:the_end".to_owned(),
            pos,
        }
    }

    #[test]
    fn a_charged_porter_spends_half_again_and_starts_the_countdown() {
        // Cross-dimension: 100,000 * 1.5 = 150,000 FE and 50 ticks.
        let mut data = porter_to([203, 101, 12]);
        assert_eq!(porter_cost([200, 101, 0], [203, 101, 12], false), 150_000);
        assert_eq!(porter_start(&mut data, [200, 101, 0], false), Some(50));
        assert_eq!(data.energy, 50_000, "the cost is spent at the start");
        assert_eq!(data.timer, 50);
        // Local: (5,000 + 10*12) * 1.5 = 7,680 FE over 5 ticks (dist truncates sqrt(153) to 12).
        let mut local = porter_to([203, 101, 12]);
        assert_eq!(porter_cost([200, 101, 0], [203, 101, 12], true), 7_680);
        assert_eq!(porter_start(&mut local, [200, 101, 0], true), Some(5));
        assert_eq!(local.energy, PORTER_CAPACITY - 7_680);
        assert_eq!(local.timer, 5);
    }

    #[test]
    fn an_uncharged_or_targetless_porter_is_inert() {
        let mut poor = porter_to([203, 101, 12]);
        poor.energy = 7_679;
        assert_eq!(porter_start(&mut poor, [200, 101, 0], true), None);
        assert_eq!(poor.energy, 7_679, "a refused start spends nothing");
        assert_eq!(poor.timer, -1);
        let mut bare = PorterData {
            energy: PORTER_CAPACITY,
            ..Default::default()
        };
        assert_eq!(porter_start(&mut bare, [200, 101, 0], true), None);
        assert_eq!(bare.energy, PORTER_CAPACITY);
        assert_eq!(bare.timer, -1);
        assert_eq!(
            PorterData::default().timer,
            -1,
            "ChargedPorterData.createDefault"
        );
    }

    #[test]
    fn a_porter_already_teleporting_does_not_restart_or_respend() {
        let mut data = porter_to([203, 101, 12]);
        data.timer = 3;
        assert_eq!(porter_start(&mut data, [200, 101, 0], true), None);
        assert_eq!(data.energy, PORTER_CAPACITY);
        assert_eq!(data.timer, 3);
    }

    #[test]
    fn the_porter_countdown_fires_once_at_zero() {
        let mut data = porter_to([203, 101, 12]);
        data.timer = 2;
        assert_eq!(porter_tick(&mut data), PorterTick::Counting);
        assert_eq!(data.timer, 1);
        assert_eq!(porter_tick(&mut data), PorterTick::Ready);
        assert_eq!(data.timer, -1, "firing resets the timer");
        assert_eq!(porter_tick(&mut data), PorterTick::Idle);
        assert_eq!(data.timer, -1);
    }

    #[test]
    fn the_porter_receive_is_capped_per_call_and_by_room() {
        let mut data = PorterData::default();
        assert_eq!(porter_receive(&mut data, 5_000), PORTER_RECEIVE);
        assert_eq!(data.energy, PORTER_RECEIVE);
        data.energy = PORTER_CAPACITY - 500;
        assert_eq!(porter_receive(&mut data, 5_000), 500);
        assert_eq!(data.energy, PORTER_CAPACITY);
        assert_eq!(
            porter_receive(&mut data, -1),
            0,
            "a negative offer moves nothing"
        );
        assert_eq!(PORTER_CAPACITY, 200_000, "chargedPorterMaxRF");
        assert_eq!(PORTER_RECEIVE, 2_000, "chargedPorterRFPerTick");
    }

    // ---- slice 42: the advanced charged porter ----

    #[test]
    fn the_advanced_porter_receive_is_capped_at_a_million_by_room_and_per_call() {
        let mut data = PorterData::default();
        assert_eq!(
            porter_receive_tiered(&mut data, 5_000, ADVANCED_PORTER_CAPACITY),
            PORTER_RECEIVE,
            "one receive call still moves at most chargedPorterRFPerTick"
        );
        data.energy = ADVANCED_PORTER_CAPACITY - 500;
        assert_eq!(
            porter_receive_tiered(&mut data, 5_000, ADVANCED_PORTER_CAPACITY),
            500
        );
        assert_eq!(data.energy, ADVANCED_PORTER_CAPACITY);
        assert_eq!(
            porter_receive_tiered(&mut data, -1, ADVANCED_PORTER_CAPACITY),
            0,
            "a negative offer moves nothing"
        );
        assert_eq!(
            ADVANCED_PORTER_CAPACITY, 1_000_000,
            "advancedChargedPorterMaxRF"
        );
        assert_eq!(ADVANCED_PORTER_SPEED_BONUS, 4, "advancedSpeedBonus");
        assert_eq!(
            ADVANCED_MAX_TARGETS, 8,
            "AdvancedChargedPorterItem.MAXTARGETS"
        );
    }

    #[test]
    fn the_advanced_porter_spends_half_again_and_divides_the_countdown_by_four() {
        // Cross-dimension: 100,000 * 1.5 = 150,000 FE spent at once, 50 / 4 = 12 ticks.
        let mut cross = porter_to([203, 101, 12]);
        cross.energy = ADVANCED_PORTER_CAPACITY;
        assert_eq!(
            porter_start_bonus(
                &mut cross,
                [200, 101, 0],
                false,
                ADVANCED_PORTER_SPEED_BONUS
            ),
            Some(12)
        );
        assert_eq!(cross.energy, 850_000);
        assert_eq!(cross.timer, 12);
        // Local dist-12: (5,000 + 120) * 1.5 = 7,680 FE over 5 / 4 = 1 tick.
        let mut local = porter_to([203, 101, 12]);
        local.energy = ADVANCED_PORTER_CAPACITY;
        assert_eq!(
            porter_start_bonus(&mut local, [200, 101, 0], true, ADVANCED_PORTER_SPEED_BONUS),
            Some(1)
        );
        assert_eq!(local.energy, ADVANCED_PORTER_CAPACITY - 7_680);
        assert_eq!(local.timer, 1);
    }

    #[test]
    fn an_advanced_porter_with_targets_but_no_selection_is_inert() {
        // The list is filled but `currentTarget` is -1: startTeleport refuses before
        // any cost is computed (ChargedPorterItem.java:225), speed bonus or not.
        let mut data = PorterData {
            energy: ADVANCED_PORTER_CAPACITY,
            ..Default::default()
        };
        data.targets[0] = Some(dest([203, 101, 12]));
        assert_eq!(
            porter_start_bonus(&mut data, [200, 101, 0], true, ADVANCED_PORTER_SPEED_BONUS),
            None
        );
        assert_eq!(data.energy, ADVANCED_PORTER_CAPACITY, "nothing is spent");
        assert_eq!(data.timer, -1);
        // And an uncharged selected porter stays inert at any speed.
        let mut poor = porter_to([203, 101, 12]);
        poor.energy = 7_679;
        assert_eq!(
            porter_start_bonus(&mut poor, [200, 101, 0], true, ADVANCED_PORTER_SPEED_BONUS),
            None
        );
        assert_eq!(poor.energy, 7_679);
    }

    #[test]
    fn the_advanced_porter_adds_dedupes_and_refuses_the_ninth_target() {
        let mut data = PorterData::default();
        let a = dest([203, 101, 12]);
        let b = dest([206, 101, 12]);
        assert_eq!(
            porter_add_target(&mut data, &a),
            PorterAdd::Added { index: 0 }
        );
        assert_eq!(
            data.target.as_ref(),
            Some(&a),
            "the first stored target becomes the selection"
        );
        assert_eq!(
            porter_add_target(&mut data, &b),
            PorterAdd::Added { index: 1 }
        );
        assert_eq!(
            data.target.as_ref(),
            Some(&a),
            "later stores do not move the selection"
        );
        assert_eq!(porter_add_target(&mut data, &a), PorterAdd::AlreadyPresent);
        assert_eq!(data.targets[2], None, "a duplicate takes no slot");
        for slot in 2..ADVANCED_MAX_TARGETS {
            let extra = dest([300 + slot as i32, 101, 12]);
            assert_eq!(
                porter_add_target(&mut data, &extra),
                PorterAdd::Added { index: slot }
            );
        }
        assert_eq!(
            porter_add_target(&mut data, &dest([400, 101, 12])),
            PorterAdd::Full,
            "the ninth stored target is refused"
        );
        assert_eq!(data.target.as_ref(), Some(&a), "a refusal changes nothing");
    }

    #[test]
    fn the_advanced_porter_cycle_wraps_skips_unresolvable_and_needs_a_current() {
        let (a, b, c) = (
            dest([203, 101, 12]),
            dest([206, 101, 12]),
            dest([209, 101, 12]),
        );
        let mut data = PorterData::default();
        assert_eq!(
            porter_add_target(&mut data, &a),
            PorterAdd::Added { index: 0 }
        );
        assert_eq!(
            porter_add_target(&mut data, &b),
            PorterAdd::Added { index: 1 }
        );
        assert_eq!(
            porter_add_target(&mut data, &c),
            PorterAdd::Added { index: 2 }
        );
        let all = [true; ADVANCED_MAX_TARGETS];
        assert!(porter_cycle(&mut data, true, &all));
        assert_eq!(data.target.as_ref(), Some(&b));
        assert!(porter_cycle(&mut data, true, &all));
        assert_eq!(data.target.as_ref(), Some(&c));
        assert!(porter_cycle(&mut data, true, &all));
        assert_eq!(data.target.as_ref(), Some(&a), "the cycle wraps");
        assert!(porter_cycle(&mut data, false, &all));
        assert_eq!(
            data.target.as_ref(),
            Some(&c),
            "backward wraps the other way"
        );
        // An unresolvable slot is skipped, never selected (PorterTools.checkTarget).
        let mut broken = all;
        broken[1] = false;
        data.target = Some(a.clone());
        assert!(porter_cycle(&mut data, true, &broken));
        assert_eq!(
            data.target.as_ref(),
            Some(&c),
            "b does not resolve, so c wins"
        );
        // With a single stored target the cycle lands back on it.
        let mut single = PorterData::default();
        assert_eq!(
            porter_add_target(&mut single, &a),
            PorterAdd::Added { index: 0 }
        );
        assert!(porter_cycle(&mut single, true, &all));
        assert_eq!(single.target.as_ref(), Some(&a));
        // No current target: the scan never arms, so nothing is selected.
        let mut none = PorterData::default();
        assert_eq!(
            porter_add_target(&mut none, &a),
            PorterAdd::Added { index: 0 }
        );
        none.target = None;
        assert!(!porter_cycle(&mut none, true, &all));
        assert_eq!(none.target, None);
    }

    // Slice 43: the syringe's capture, percent and recipe rules.

    #[test]
    fn a_fresh_syringe_captures_a_living_mob_at_level_one() {
        // No component yet: upstream starts from (null, 0) and stores the mob at level 1.
        let mut data = SyringeData {
            mob: None,
            level: 0,
        };
        assert!(syringe_capture(&mut data, Some("minecraft:cow")));
        assert_eq!(data.mob.as_deref(), Some("minecraft:cow"));
        assert_eq!(data.level, 1);
    }

    #[test]
    fn repeated_captures_of_the_same_mob_fill_to_ten_and_cap() {
        // A stored -1 counts as 0 first, so the createDefault syringe's first
        // same-mob capture (a doctored stack) also lands on 1.
        let mut data = SyringeData {
            mob: Some("minecraft:cow".to_owned()),
            ..Default::default()
        };
        assert!(syringe_capture(&mut data, Some("minecraft:cow")));
        assert_eq!(data.level, 1);
        for expected in 2..=MAX_MOB_INJECTIONS {
            assert!(syringe_capture(&mut data, Some("minecraft:cow")));
            assert_eq!(data.level, expected);
        }
        // The eleventh injection is capped: nothing changes.
        assert!(!syringe_capture(&mut data, Some("minecraft:cow")));
        assert_eq!(data.level, MAX_MOB_INJECTIONS);
    }

    #[test]
    fn capturing_a_different_mob_resets_the_level_to_one() {
        let mut data = SyringeData {
            mob: Some("minecraft:cow".to_owned()),
            level: 7,
        };
        assert!(syringe_capture(&mut data, Some("minecraft:witch")));
        assert_eq!(data.mob.as_deref(), Some("minecraft:witch"));
        assert_eq!(data.level, 1);
    }

    #[test]
    fn a_non_living_target_leaves_the_syringe_untouched() {
        let mut data = SyringeData {
            mob: Some("minecraft:cow".to_owned()),
            level: 3,
        };
        assert!(!syringe_capture(&mut data, None));
        assert_eq!(
            data,
            SyringeData {
                mob: Some("minecraft:cow".to_owned()),
                level: 3,
            }
        );
        let mut fresh = SyringeData::default();
        assert!(!syringe_capture(&mut fresh, None));
        assert_eq!(fresh, SyringeData::default());
    }

    #[test]
    fn the_syringe_percent_and_fullness_follow_the_injection_count() {
        assert_eq!(syringe_percent(0), 0);
        assert_eq!(syringe_percent(1), 10);
        assert_eq!(syringe_percent(9), 90);
        assert_eq!(syringe_percent(MAX_MOB_INJECTIONS), 100);
        assert_eq!(syringe_percent(-1), -10, "upstream's integer arithmetic");
        let at = |level: i32| SyringeData {
            mob: Some("minecraft:witch".to_owned()),
            level,
        };
        assert!(!syringe_is_full(&at(9)));
        assert!(syringe_is_full(&at(MAX_MOB_INJECTIONS)));
        assert!(!syringe_is_full(&SyringeData {
            mob: None,
            level: MAX_MOB_INJECTIONS,
        }));
    }

    // Slice 46: the syringe module recipe's grid match (regeneration pattern
    // fSf/fPf/fff over golden apples, the template centre, syringe at index 1).

    fn regeneration_cells() -> Vec<Option<String>> {
        let apple = || Some("minecraft:golden_apple".to_owned());
        vec![
            apple(),
            Some("rftoolsutility:syringe".to_owned()),
            apple(),
            apple(),
            Some("rftoolsutility:module_template".to_owned()),
            apple(),
            apple(),
            apple(),
            apple(),
        ]
    }

    fn regeneration_grid() -> Vec<Option<&'static str>> {
        let apple = Some("minecraft:golden_apple");
        vec![
            apple,
            Some("rftoolsutility:syringe"),
            apple,
            apple,
            Some("rftoolsutility:module_template"),
            apple,
            apple,
            apple,
            apple,
        ]
    }

    fn witch_syringe(level: i32) -> SyringeData {
        SyringeData {
            mob: Some("minecraft:witch".to_owned()),
            level,
        }
    }

    #[test]
    fn a_full_witch_syringe_matches_the_regeneration_grid() {
        assert!(syringe_recipe_matches(
            &regeneration_cells(),
            1,
            "minecraft:witch",
            &regeneration_grid(),
            Some(&witch_syringe(MAX_MOB_INJECTIONS)),
        ));
    }

    #[test]
    fn a_below_full_syringe_never_matches_a_module_grid() {
        assert!(!syringe_recipe_matches(
            &regeneration_cells(),
            1,
            "minecraft:witch",
            &regeneration_grid(),
            Some(&witch_syringe(9)),
        ));
        assert!(!syringe_recipe_matches(
            &regeneration_cells(),
            1,
            "minecraft:witch",
            &regeneration_grid(),
            Some(&witch_syringe(0)),
        ));
    }

    #[test]
    fn a_wrong_mob_or_missing_syringe_never_matches_a_module_grid() {
        let cow = SyringeData {
            mob: Some("minecraft:cow".to_owned()),
            level: MAX_MOB_INJECTIONS,
        };
        assert!(!syringe_recipe_matches(
            &regeneration_cells(),
            1,
            "minecraft:witch",
            &regeneration_grid(),
            Some(&cow),
        ));
        assert!(!syringe_recipe_matches(
            &regeneration_cells(),
            1,
            "minecraft:witch",
            &regeneration_grid(),
            None,
        ));
    }

    #[test]
    fn a_wrong_cell_item_never_matches_a_module_grid() {
        let mut grid = regeneration_grid();
        grid[4] = Some("minecraft:apple");
        assert!(!syringe_recipe_matches(
            &regeneration_cells(),
            1,
            "minecraft:witch",
            &grid,
            Some(&witch_syringe(MAX_MOB_INJECTIONS)),
        ));
        let mut grid = regeneration_grid();
        grid[1] = Some("rftoolsutility:module_template");
        assert!(!syringe_recipe_matches(
            &regeneration_cells(),
            1,
            "minecraft:witch",
            &grid,
            Some(&witch_syringe(MAX_MOB_INJECTIONS)),
        ));
    }

    // Slice 47: the screen's text module slots.

    fn blank_screen() -> Vec<Option<ScreenModule>> {
        vec![None; SCREEN_MODULE_SLOTS]
    }

    #[test]
    fn a_text_module_writes_its_line_into_a_screen_slot() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_module(&mut modules, 0, "text", "Hello screen"),
            Ok(())
        );
        assert_eq!(
            modules[0],
            Some(ScreenModule {
                line: "Hello screen".to_owned(),
                ..ScreenModule::default()
            })
        );
        assert_eq!(modules[1], None);
    }

    #[test]
    fn an_unknown_screen_module_is_refused_and_changes_nothing() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_module(&mut modules, 0, "counter", "12:00"),
            Err("unknown module counter".to_owned())
        );
        assert_eq!(modules, blank_screen());
    }

    #[test]
    fn a_slot_past_the_eleven_is_refused_and_changes_nothing() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_module(&mut modules, SCREEN_MODULE_SLOTS, "text", "Hello"),
            Err("slot 11 is outside the screen's 11 module slots".to_owned())
        );
        assert_eq!(modules, blank_screen());
    }

    #[test]
    fn rewriting_a_slot_replaces_its_line() {
        let mut modules = blank_screen();
        assert_eq!(screen_set_module(&mut modules, 3, "text", "First"), Ok(()));
        assert_eq!(screen_set_module(&mut modules, 3, "text", "Second"), Ok(()));
        assert_eq!(
            modules[3].as_ref().map(|module| module.line.as_str()),
            Some("Second")
        );
    }

    // Slice 48: the screen controller's 20-tick power pass.

    #[test]
    fn a_text_screen_costs_nothing_and_is_powered_at_any_charge() {
        let modules = vec![Some(ScreenModule {
            line: "Hello".to_owned(),
            ..ScreenModule::default()
        })];
        assert_eq!(screen_pass_cost(&modules), 0);
        assert_eq!(
            controller_pass(5_000, &[screen_pass_cost(&modules)]),
            (5_000, vec![true])
        );
        assert_eq!(controller_pass(0, &[0]), (0, vec![true]));
    }

    #[test]
    fn a_screen_whose_cost_exceeds_the_remaining_energy_is_unpowered() {
        assert_eq!(controller_pass(100, &[180]), (100, vec![false]));
    }

    #[test]
    fn the_pass_powers_in_link_order_until_the_energy_runs_out() {
        assert_eq!(controller_pass(250, &[180, 180]), (70, vec![true, false]));
        assert_eq!(controller_pass(600, &[]), (600, vec![]));
    }

    #[test]
    fn the_controller_links_only_inside_its_scan_cube() {
        assert!(controller_reach([0, 64, 0], [32, 96, -32]));
        assert!(!controller_reach([0, 64, 0], [33, 64, 0]));
        assert!(!controller_reach([0, 64, 0], [0, 31, 0]));
    }

    // Slice 49: hitblock attack forwarding.

    #[test]
    fn a_linked_hitblock_forwards_to_its_screen_with_the_hit_face() {
        assert_eq!(
            hit_forward([203, 101, 18], [0, 0, -2], [-1, 0, 0], true),
            Some(HitForward {
                screen: [203, 101, 16],
                face: [-1, 0, 0],
            })
        );
        assert_eq!(
            hit_forward([200, 64, 200], [2, -1, -3], [0, 1, 0], true),
            Some(HitForward {
                screen: [202, 63, 197],
                face: [0, 1, 0],
            })
        );
    }

    #[test]
    fn an_unlinked_hitblock_forwards_nothing() {
        assert_eq!(
            hit_forward([203, 101, 18], [0, 0, 0], [-1, 0, 0], false),
            None
        );
    }

    #[test]
    fn a_hitblock_pointing_at_a_non_screen_forwards_nothing() {
        assert_eq!(
            hit_forward([203, 101, 18], [0, 0, -2], [-1, 0, 0], false),
            None
        );
    }

    // Slice 50: the tablet's first text line.

    /// The tablet line for a screen with no channel values and no resolved
    /// monitor signals (the text-rule tests).
    fn tablet_line_text(modules: &[Option<ScreenModule>]) -> Option<String> {
        tablet_line(modules, &RedstoneChannels::default(), &[])
    }

    #[test]
    fn the_tablet_line_is_the_first_text_module_in_slot_order() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_module(&mut modules, 2, "text", "HelloScreen"),
            Ok(())
        );
        assert_eq!(screen_set_module(&mut modules, 5, "text", "Second"), Ok(()));
        assert_eq!(tablet_line_text(&modules), Some("HelloScreen".to_owned()));
    }

    #[test]
    fn a_screen_without_modules_has_no_tablet_line() {
        assert_eq!(tablet_line_text(&blank_screen()), None);
    }

    #[test]
    fn an_empty_text_module_still_reads_as_a_line() {
        let mut modules = blank_screen();
        assert_eq!(screen_set_module(&mut modules, 0, "text", ""), Ok(()));
        assert_eq!(tablet_line_text(&modules), Some(String::new()));
    }

    // Slice 51: the screen's redstone module (`RedstoneScreenModule`).

    #[test]
    fn a_redstone_module_is_accepted_into_a_screen_slot() {
        let mut modules = blank_screen();
        assert_eq!(screen_set_redstone(&mut modules, 1, 5, false), Ok(()));
        let module = modules[1].as_ref().expect("the redstone module was stored");
        assert_eq!(module.kind, ScreenModuleKind::Redstone);
        assert_eq!(module.channel, 5);
        assert!(!module.analog);
        assert_eq!(modules[0], None);
    }

    #[test]
    fn a_redstone_module_keeps_its_analog_mode() {
        let mut modules = blank_screen();
        assert_eq!(screen_set_redstone(&mut modules, 0, 7, true), Ok(()));
        let module = modules[0].as_ref().expect("the redstone module was stored");
        assert_eq!(module.channel, 7);
        assert!(module.analog);
    }

    #[test]
    fn a_redstone_module_costs_four_per_tick() {
        let mut modules = blank_screen();
        assert_eq!(screen_set_redstone(&mut modules, 0, 5, false), Ok(()));
        assert_eq!(screen_pass_cost(&modules), 80);
        // A text module beside it stays free: the cost is per module kind.
        assert_eq!(screen_set_module(&mut modules, 1, "text", "Hi"), Ok(()));
        assert_eq!(screen_pass_cost(&modules), 80);
    }

    #[test]
    fn a_redstone_module_refuses_the_block_monitor_mode_and_a_bad_slot() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_redstone(&mut modules, 0, -1, false),
            Err("channel -1 is the block-monitor mode, not ported".to_owned())
        );
        assert_eq!(
            screen_set_redstone(&mut modules, SCREEN_MODULE_SLOTS, 5, false),
            Err("slot 11 is outside the screen's 11 module slots".to_owned())
        );
        assert_eq!(modules, blank_screen());
    }

    #[test]
    fn a_redstone_module_shows_its_value_in_each_mode() {
        assert_eq!(redstone_module_text(15, false), "on");
        assert_eq!(redstone_module_text(0, false), "off");
        assert_eq!(redstone_module_text(9, true), "9");
        assert_eq!(redstone_module_text(0, true), "0");
    }

    // Slice 72: the tablet resolves a redstone module on its linked screen.

    #[test]
    fn a_tablet_line_reads_a_redstone_module_from_its_channel() {
        let mut modules = blank_screen();
        assert_eq!(screen_set_redstone(&mut modules, 0, 9, true), Ok(()));
        let mut channels = RedstoneChannels::default();
        channels.set_value(9, 7);
        assert_eq!(
            tablet_line(&modules, &channels, &[]),
            Some("7".to_owned()),
            "an analog module prints the channel's exact value"
        );
        channels.set_value(9, 0);
        assert_eq!(tablet_line(&modules, &channels, &[]), Some("0".to_owned()));
    }

    #[test]
    fn a_tablet_line_shows_a_digital_redstone_module_as_on_or_off() {
        let mut modules = blank_screen();
        assert_eq!(screen_set_redstone(&mut modules, 0, 9, false), Ok(()));
        let mut channels = RedstoneChannels::default();
        channels.set_value(9, 7);
        assert_eq!(
            tablet_line(&modules, &channels, &[]),
            Some("on".to_owned()),
            "a digital module prints its yes text for a positive value"
        );
        channels.set_value(9, 0);
        assert_eq!(
            tablet_line(&modules, &channels, &[]),
            Some("off".to_owned())
        );
    }

    #[test]
    fn a_tablet_line_reads_an_unknown_channel_as_zero() {
        // The screen readout's rule: an unknown channel is a fresh 0 channel.
        let mut modules = blank_screen();
        assert_eq!(screen_set_redstone(&mut modules, 0, 99, true), Ok(()));
        assert_eq!(tablet_line_text(&modules), Some("0".to_owned()));
    }

    // Slice 76: the tablet renders a block-monitor module's resolved level signal.

    #[test]
    fn a_tablet_line_reads_a_block_monitor_from_its_resolved_signal() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_redstone_monitor(&mut modules, 0, [203, 101, 10], ModuleSide::West, true),
            Ok(())
        );
        assert_eq!(
            tablet_line(&modules, &RedstoneChannels::default(), &[(0, 15)]),
            Some("15".to_owned()),
            "an analog monitor prints the resolved signal's exact value"
        );
        assert_eq!(
            tablet_line(&modules, &RedstoneChannels::default(), &[(0, 0)]),
            Some("0".to_owned())
        );
    }

    #[test]
    fn a_tablet_line_shows_a_block_monitor_as_on_or_off() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_redstone_monitor(&mut modules, 0, [203, 101, 10], ModuleSide::West, false),
            Ok(())
        );
        assert_eq!(
            tablet_line(&modules, &RedstoneChannels::default(), &[(0, 15)]),
            Some("on".to_owned()),
            "a digital monitor prints its yes text for a positive signal"
        );
        assert_eq!(
            tablet_line(&modules, &RedstoneChannels::default(), &[(0, 0)]),
            Some("off".to_owned())
        );
    }

    #[test]
    fn a_tablet_line_skips_a_block_monitor_without_a_resolved_signal() {
        // An inactive target, an unloaded one, or a level that is not the one
        // in place resolves no signal: the module renders no line (upstream's
        // client would print <invalid> - recorded deviation) and a later text
        // module wins.
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_redstone_monitor(&mut modules, 0, [203, 101, 10], ModuleSide::West, false),
            Ok(())
        );
        assert_eq!(tablet_line_text(&modules), None);
        assert_eq!(
            tablet_line(&modules, &RedstoneChannels::default(), &[(1, 15)]),
            None,
            "a signal resolved for another slot does not leak into slot 0"
        );
        assert_eq!(screen_set_module(&mut modules, 1, "text", "Hello"), Ok(()));
        assert_eq!(tablet_line_text(&modules), Some("Hello".to_owned()));
    }

    // Slice 65: the redstone module's block-monitor mode (`channel == -1`).

    #[test]
    fn a_redstone_monitor_module_writes_its_target_and_side() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_redstone_monitor(&mut modules, 4, [203, 101, 10], ModuleSide::West, true),
            Ok(())
        );
        let module = modules[4].as_ref().expect("the monitor module was stored");
        assert_eq!(module.kind, ScreenModuleKind::Redstone);
        assert_eq!(module.channel, REDSTONE_CHANNEL_UNSET);
        assert_eq!(module.target, Some([203, 101, 10]));
        assert_eq!(module.side, ModuleSide::West);
        assert!(module.analog);
        assert_eq!(modules[3], None);
        // Upstream's validate range rule still only needs the target.
        assert_eq!(
            screen_set_redstone_monitor(
                &mut modules,
                SCREEN_MODULE_SLOTS,
                [0, 0, 0],
                ModuleSide::Down,
                false,
            ),
            Err("slot 11 is outside the screen's 11 module slots".to_owned())
        );
        assert_eq!(
            modules[4].as_ref().map(|module| module.side),
            Some(ModuleSide::West)
        );
    }

    #[test]
    fn a_redstone_monitor_queries_the_block_beside_its_target() {
        // The monitor reaches the block on its configured side and asks it for
        // the signal toward the target (upstream `pos.relative(side),
        // side.getOpposite()`).
        assert_eq!(
            redstone_monitor_query([203, 101, 10], ModuleSide::West),
            ([202, 101, 10], ModuleSide::East)
        );
        assert_eq!(
            redstone_monitor_query([203, 101, 10], ModuleSide::Up),
            ([203, 102, 10], ModuleSide::Down)
        );
        assert_eq!(
            redstone_monitor_query([203, 101, 10], ModuleSide::North),
            ([203, 101, 9], ModuleSide::South)
        );
        assert_eq!(
            redstone_monitor_query([203, 101, 10], ModuleSide::Down),
            ([203, 100, 10], ModuleSide::Up)
        );
        assert_eq!(
            redstone_monitor_query([203, 101, 10], ModuleSide::East),
            ([204, 101, 10], ModuleSide::West)
        );
        assert_eq!(
            redstone_monitor_query([203, 101, 10], ModuleSide::South),
            ([203, 101, 11], ModuleSide::North)
        );
    }

    #[test]
    fn a_redstone_monitor_module_is_active_within_64_blocks() {
        let screen = [203, 101, 16];
        assert!(redstone_monitor_module_active(screen, [203, 101, 10]));
        // The bound is inclusive per axis (upstream's dx/dy/dz <= 64).
        assert!(redstone_monitor_module_active(screen, [203, 101, 16 + 64]));
        assert!(!redstone_monitor_module_active(screen, [203, 101, 16 + 65]));
        assert!(!redstone_monitor_module_active(screen, [203 - 65, 101, 16]));
        assert!(!redstone_monitor_module_active(screen, [203, 101 + 65, 16]));
    }

    // Slice 52: the screen's clock module (`ClockScreenModule`).

    #[test]
    fn a_clock_module_writes_its_label_into_a_screen_slot() {
        let mut modules = blank_screen();
        assert_eq!(screen_set_module(&mut modules, 4, "clock", "Noon"), Ok(()));
        let module = modules[4].as_ref().expect("the clock module was stored");
        assert_eq!(module.kind, ScreenModuleKind::Clock);
        assert_eq!(module.line, "Noon");
        assert_eq!(modules[5], None);
    }

    #[test]
    fn a_clock_module_reads_the_time_of_day() {
        assert_eq!(clock_module_time(0), "06:00");
        assert_eq!(clock_module_time(1_000), "07:00");
        assert_eq!(clock_module_time(6_000), "12:00");
        assert_eq!(clock_module_time(13_000), "19:00");
        assert_eq!(clock_module_time(18_000), "00:00");
        // The day time counts past 24000: the clock wraps at the day.
        assert_eq!(clock_module_time(25_000), "07:00");
        // The minute is the fraction of the hour.
        assert_eq!(clock_module_time(1_500), "07:30");
    }

    #[test]
    fn a_clock_module_renders_its_label_and_time() {
        assert_eq!(clock_module_text("Noon", 6_000), "Noon 12:00");
        assert_eq!(clock_module_text("", 6_000), " 12:00");
    }

    #[test]
    fn a_clock_module_costs_one_per_tick() {
        let mut modules = blank_screen();
        assert_eq!(screen_set_module(&mut modules, 0, "clock", "Noon"), Ok(()));
        assert_eq!(screen_pass_cost(&modules), 20);
        // A text module beside it stays free: the cost is per module kind.
        assert_eq!(screen_set_module(&mut modules, 1, "text", "Hi"), Ok(()));
        assert_eq!(screen_pass_cost(&modules), 20);
    }

    #[test]
    fn the_tablet_line_skips_a_clock_module() {
        let mut modules = blank_screen();
        assert_eq!(screen_set_module(&mut modules, 0, "clock", "Noon"), Ok(()));
        assert_eq!(tablet_line_text(&modules), None);
        assert_eq!(screen_set_module(&mut modules, 3, "text", "Hello"), Ok(()));
        assert_eq!(tablet_line_text(&modules), Some("Hello".to_owned()));
    }

    // Slice 53: the screen's counter module (`CounterScreenModule`).

    #[test]
    fn a_counter_module_writes_its_target_and_line_into_a_screen_slot() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_counter(&mut modules, 6, [204, 101, 16], "Count"),
            Ok(())
        );
        let module = modules[6].as_ref().expect("the counter module was stored");
        assert_eq!(module.kind, ScreenModuleKind::Counter);
        assert_eq!(module.target, Some([204, 101, 16]));
        assert_eq!(module.line, "Count");
        assert_eq!(modules[5], None);
    }

    #[test]
    fn a_counter_module_is_active_only_inside_64_blocks_per_axis() {
        assert!(counter_module_active([203, 101, 16], [204, 101, 16]));
        assert!(counter_module_active(
            [203, 101, 16],
            [203 + 64, 101 - 64, 16 + 64]
        ));
        assert!(!counter_module_active([203, 101, 16], [203 + 65, 101, 16]));
        assert!(!counter_module_active([203, 101, 16], [203, 101, 16 - 65]));
    }

    #[test]
    fn a_counter_module_costs_four_per_tick() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_counter(&mut modules, 0, [204, 101, 16], ""),
            Ok(())
        );
        assert_eq!(screen_pass_cost(&modules), 80);
        // A text module beside it stays free: the cost is per module kind.
        assert_eq!(screen_set_module(&mut modules, 1, "text", "Hi"), Ok(()));
        assert_eq!(screen_pass_cost(&modules), 80);
    }

    #[test]
    fn a_counter_module_refuses_a_slot_past_the_eleven() {
        assert_eq!(
            screen_set_counter(&mut blank_screen(), SCREEN_MODULE_SLOTS, [0, 0, 0], ""),
            Err("slot 11 is outside the screen's 11 module slots".to_owned())
        );
    }

    #[test]
    fn the_tablet_line_skips_a_counter_module() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_counter(&mut modules, 0, [204, 101, 16], "Count"),
            Ok(())
        );
        assert_eq!(tablet_line_text(&modules), None);
        assert_eq!(screen_set_module(&mut modules, 3, "text", "Hello"), Ok(()));
        assert_eq!(tablet_line_text(&modules), Some("Hello".to_owned()));
    }

    // Slice 61: the counter plus module (`CounterPlusModuleItem`: the same
    // CounterScreenModule with `isPlusModule() = true`, so `validate`
    // answers active unconditionally and the controller charges 5x).

    #[test]
    fn a_counterplus_module_writes_its_target_and_line_into_a_screen_slot() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_counterplus(&mut modules, 6, [204, 101, 16], "Count"),
            Ok(())
        );
        let module = modules[6]
            .as_ref()
            .expect("the counterplus module was stored");
        assert_eq!(module.kind, ScreenModuleKind::Counter);
        assert!(module.plus);
        assert_eq!(module.target, Some([204, 101, 16]));
        assert_eq!(module.line, "Count");
        assert_eq!(modules[5], None);
    }

    #[test]
    fn a_counterplus_module_is_active_beyond_64_blocks() {
        // The artefact (`CounterScreenModule.validate`): a plus module is
        // `withActive(true)` before the position is looked at, while the
        // plain module refuses at 65 blocks.
        assert!(counterplus_module_active());
        assert!(!counter_module_active([203, 101, 16], [203 + 65, 101, 16]));
    }

    #[test]
    fn a_counterplus_module_costs_five_times_the_plain_one() {
        // `ScreenTileEntity.java:663`: totalRfPerTick += rf * (isPlus ? 5 : 1),
        // so one pass is 80 plain and 400 plus.
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_counter(&mut modules, 0, [204, 101, 16], "Count"),
            Ok(())
        );
        assert_eq!(screen_pass_cost(&modules), 80);
        assert_eq!(
            screen_set_counterplus(&mut modules, 0, [204, 101, 16], "Count"),
            Ok(())
        );
        assert_eq!(screen_pass_cost(&modules), 400);
    }

    #[test]
    fn a_counterplus_module_refuses_a_slot_past_the_eleven() {
        assert_eq!(
            screen_set_counterplus(&mut blank_screen(), SCREEN_MODULE_SLOTS, [0, 0, 0], ""),
            Err("slot 11 is outside the screen's 11 module slots".to_owned())
        );
    }

    #[test]
    fn the_tablet_line_skips_a_counterplus_module() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_counterplus(&mut modules, 0, [204, 101, 16], "Count"),
            Ok(())
        );
        assert_eq!(tablet_line_text(&modules), None);
        assert_eq!(screen_set_module(&mut modules, 3, "text", "Hello"), Ok(()));
        assert_eq!(tablet_line_text(&modules), Some("Hello".to_owned()));
    }

    // Slice 54: the screen's energy module (`EnergyBarScreenModule`).

    #[test]
    fn an_energy_module_writes_its_target_side_and_line_into_a_screen_slot() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_energy(&mut modules, 6, [200, 101, 16], "Power", ModuleSide::Up),
            Ok(())
        );
        let module = modules[6].as_ref().expect("the energy module was stored");
        assert_eq!(module.kind, ScreenModuleKind::Energy);
        assert_eq!(module.target, Some([200, 101, 16]));
        assert_eq!(module.side, ModuleSide::Up);
        assert_eq!(module.line, "Power");
        assert_eq!(modules[5], None);
    }

    #[test]
    fn an_energy_module_is_active_only_inside_64_blocks_per_axis() {
        assert!(energy_module_active([203, 101, 16], [200, 101, 16]));
        assert!(energy_module_active(
            [203, 101, 16],
            [203 + 64, 101 - 64, 16 + 64]
        ));
        assert!(!energy_module_active([203, 101, 16], [203 + 65, 101, 16]));
        assert!(!energy_module_active([203, 101, 16], [203, 101, 16 - 65]));
    }

    #[test]
    fn an_energy_module_costs_four_per_tick() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_energy(&mut modules, 0, [200, 101, 16], "", ModuleSide::Down),
            Ok(())
        );
        assert_eq!(screen_pass_cost(&modules), 80);
        // A text module beside it stays free: the cost is per module kind.
        assert_eq!(screen_set_module(&mut modules, 1, "text", "Hi"), Ok(()));
        assert_eq!(screen_pass_cost(&modules), 80);
    }

    #[test]
    fn an_energy_module_refuses_a_slot_past_the_eleven() {
        assert_eq!(
            screen_set_energy(
                &mut blank_screen(),
                SCREEN_MODULE_SLOTS,
                [0, 0, 0],
                "",
                ModuleSide::Down
            ),
            Err("slot 11 is outside the screen's 11 module slots".to_owned())
        );
    }

    #[test]
    fn the_tablet_line_skips_an_energy_module() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_energy(&mut modules, 0, [200, 101, 16], "Power", ModuleSide::Up),
            Ok(())
        );
        assert_eq!(tablet_line_text(&modules), None);
        assert_eq!(screen_set_module(&mut modules, 3, "text", "Hello"), Ok(()));
        assert_eq!(tablet_line_text(&modules), Some("Hello".to_owned()));
    }

    // Slice 59: the energy plus module (`EnergyPlusModuleItem`: the same
    // EnergyBarScreenModule with `isPlusModule() = true`, so `validate`
    // answers active unconditionally and the controller charges 5x).

    #[test]
    fn an_energyplus_module_writes_its_target_side_and_line_into_a_screen_slot() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_energyplus(&mut modules, 6, [200, 101, 16], "Power", ModuleSide::Up),
            Ok(())
        );
        let module = modules[6]
            .as_ref()
            .expect("the energyplus module was stored");
        assert_eq!(module.kind, ScreenModuleKind::Energy);
        assert_eq!(module.target, Some([200, 101, 16]));
        assert_eq!(module.side, ModuleSide::Up);
        assert_eq!(module.line, "Power");
        assert_eq!(modules[5], None);
    }

    #[test]
    fn an_energyplus_module_is_active_beyond_64_blocks() {
        // The artefact (`EnergyBarScreenModule.validate`): a plus module is
        // `withActive(true)` before the position is looked at, while the
        // plain module refuses at 65 blocks.
        assert!(energyplus_module_active());
        assert!(!energy_module_active([203, 101, 16], [203 + 65, 101, 16]));
    }

    #[test]
    fn an_energyplus_module_costs_five_times_the_plain_one() {
        // `ScreenTileEntity.java:663`: totalRfPerTick += rf * (isPlus ? 5 : 1),
        // so one pass is 80 plain and 400 plus.
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_energy(&mut modules, 0, [200, 101, 16], "", ModuleSide::Down),
            Ok(())
        );
        assert_eq!(screen_pass_cost(&modules), 80);
        assert_eq!(
            screen_set_energyplus(&mut modules, 0, [200, 101, 16], "", ModuleSide::Down),
            Ok(())
        );
        assert_eq!(screen_pass_cost(&modules), 400);
    }

    #[test]
    fn an_energyplus_module_refuses_a_slot_past_the_eleven() {
        assert_eq!(
            screen_set_energyplus(
                &mut blank_screen(),
                SCREEN_MODULE_SLOTS,
                [0, 0, 0],
                "",
                ModuleSide::Down
            ),
            Err("slot 11 is outside the screen's 11 module slots".to_owned())
        );
    }

    // Slice 55: the screen's fluid module (`FluidBarScreenModule`).

    #[test]
    fn a_fluid_module_writes_its_target_and_line_into_a_screen_slot() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_fluid(&mut modules, 6, [202, 101, 16], "Mb"),
            Ok(())
        );
        let module = modules[6].as_ref().expect("the fluid module was stored");
        assert_eq!(module.kind, ScreenModuleKind::Fluid);
        assert_eq!(module.target, Some([202, 101, 16]));
        assert_eq!(module.line, "Mb");
        assert_eq!(modules[5], None);
    }

    #[test]
    fn a_fluid_module_is_active_only_inside_64_blocks_per_axis() {
        assert!(fluid_module_active([203, 101, 16], [202, 101, 16]));
        assert!(fluid_module_active(
            [203, 101, 16],
            [203 + 64, 101 - 64, 16 + 64]
        ));
        assert!(!fluid_module_active([203, 101, 16], [203 + 65, 101, 16]));
        assert!(!fluid_module_active([203, 101, 16], [203, 101, 16 - 65]));
    }

    #[test]
    fn a_fluid_module_costs_four_per_tick() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_fluid(&mut modules, 0, [202, 101, 16], ""),
            Ok(())
        );
        assert_eq!(screen_pass_cost(&modules), 80);
        // A text module beside it stays free: the cost is per module kind.
        assert_eq!(screen_set_module(&mut modules, 1, "text", "Hi"), Ok(()));
        assert_eq!(screen_pass_cost(&modules), 80);
    }

    #[test]
    fn a_fluid_module_refuses_a_slot_past_the_eleven() {
        assert_eq!(
            screen_set_fluid(&mut blank_screen(), SCREEN_MODULE_SLOTS, [0, 0, 0], ""),
            Err("slot 11 is outside the screen's 11 module slots".to_owned())
        );
    }

    #[test]
    fn the_tablet_line_skips_a_fluid_module() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_fluid(&mut modules, 0, [202, 101, 16], "Mb"),
            Ok(())
        );
        assert_eq!(tablet_line_text(&modules), None);
        assert_eq!(screen_set_module(&mut modules, 3, "text", "Hello"), Ok(()));
        assert_eq!(tablet_line_text(&modules), Some("Hello".to_owned()));
    }

    // Slice 60: the fluid plus module (`FluidPlusModuleItem`: the same
    // FluidBarScreenModule with `isPlusModule() = true`, so `validate`
    // answers active unconditionally and the controller charges 5x).

    #[test]
    fn a_fluidplus_module_writes_its_target_and_line_into_a_screen_slot() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_fluidplus(&mut modules, 6, [202, 101, 16], "Mb"),
            Ok(())
        );
        let module = modules[6]
            .as_ref()
            .expect("the fluidplus module was stored");
        assert_eq!(module.kind, ScreenModuleKind::Fluid);
        assert_eq!(module.target, Some([202, 101, 16]));
        assert_eq!(module.line, "Mb");
        assert!(module.plus);
        assert_eq!(modules[5], None);
    }

    #[test]
    fn a_fluidplus_module_is_active_beyond_64_blocks() {
        // The artefact (`FluidBarScreenModule.validate`): a plus module is
        // `withActive(true)` before the position is looked at, while the
        // plain module refuses at 65 blocks.
        assert!(fluidplus_module_active());
        assert!(!fluid_module_active([203, 101, 16], [203 + 65, 101, 16]));
    }

    #[test]
    fn a_fluidplus_module_costs_five_times_the_plain_one() {
        // `ScreenTileEntity.java:663`: totalRfPerTick += rf * (isPlus ? 5 : 1),
        // so one pass is 80 plain and 400 plus.
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_fluid(&mut modules, 0, [202, 101, 16], ""),
            Ok(())
        );
        assert_eq!(screen_pass_cost(&modules), 80);
        assert_eq!(
            screen_set_fluidplus(&mut modules, 0, [202, 101, 16], ""),
            Ok(())
        );
        assert_eq!(screen_pass_cost(&modules), 400);
    }

    #[test]
    fn a_fluidplus_module_refuses_a_slot_past_the_eleven() {
        assert_eq!(
            screen_set_fluidplus(&mut blank_screen(), SCREEN_MODULE_SLOTS, [0, 0, 0], ""),
            Err("slot 11 is outside the screen's 11 module slots".to_owned())
        );
    }

    #[test]
    fn an_inventory_module_writes_its_target_and_slots_into_a_screen_slot() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_inventory(&mut modules, 8, [202, 101, 20], [0, 1, 2, 3]),
            Ok(())
        );
        let module = modules[8]
            .as_ref()
            .expect("the inventory module was stored");
        assert_eq!(module.kind, ScreenModuleKind::Inventory);
        assert_eq!(module.target, Some([202, 101, 20]));
        assert_eq!(module.slots, [0, 1, 2, 3]);
        assert_eq!(modules[7], None);
    }

    #[test]
    fn an_inventory_module_is_active_only_inside_64_blocks_per_axis() {
        assert!(inventory_module_active([203, 101, 16], [202, 101, 16]));
        assert!(inventory_module_active(
            [203, 101, 16],
            [203 + 64, 101 - 64, 16 + 64]
        ));
        assert!(!inventory_module_active(
            [203, 101, 16],
            [203 + 65, 101, 16]
        ));
        assert!(!inventory_module_active(
            [203, 101, 16],
            [203, 101, 16 - 65]
        ));
    }

    #[test]
    fn an_inventory_module_costs_four_per_tick() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_inventory(&mut modules, 0, [202, 101, 20], [0, 1, 2, 3]),
            Ok(())
        );
        assert_eq!(screen_pass_cost(&modules), 80);
        // A text module beside it stays free: the cost is per module kind.
        assert_eq!(screen_set_module(&mut modules, 1, "text", "Hi"), Ok(()));
        assert_eq!(screen_pass_cost(&modules), 80);
    }

    #[test]
    fn an_inventory_module_refuses_a_slot_past_the_eleven() {
        assert_eq!(
            screen_set_inventory(&mut blank_screen(), SCREEN_MODULE_SLOTS, [0, 0, 0], [-1; 4]),
            Err("slot 11 is outside the screen's 11 module slots".to_owned())
        );
    }

    #[test]
    fn the_tablet_line_skips_an_inventory_module() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_inventory(&mut modules, 0, [202, 101, 20], [0, 1, 2, 3]),
            Ok(())
        );
        assert_eq!(tablet_line_text(&modules), None);
        assert_eq!(screen_set_module(&mut modules, 3, "text", "Hello"), Ok(()));
        assert_eq!(tablet_line_text(&modules), Some("Hello".to_owned()));
    }

    #[test]
    fn an_inventory_modules_slot_index_is_empty_past_the_handler() {
        // Upstream `InventoryScreenModule.getItemStack`: -1 is EMPTY, a slot
        // past the handler's size is EMPTY, otherwise the slot itself.
        assert_eq!(inventory_slot_index(-1, 41), None);
        assert_eq!(inventory_slot_index(0, 41), Some(0));
        assert_eq!(inventory_slot_index(40, 41), Some(40));
        assert_eq!(inventory_slot_index(41, 41), None);
    }

    // Slice 62: the inventory plus module (`InventoryPlusModuleItem`).

    #[test]
    fn an_inventoryplus_module_writes_its_target_and_slots_into_a_screen_slot() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_inventoryplus(&mut modules, 8, [202, 101, 20], [0, 1, 2, 3]),
            Ok(())
        );
        let module = modules[8]
            .as_ref()
            .expect("the inventoryplus module was stored");
        assert_eq!(module.kind, ScreenModuleKind::Inventory);
        assert!(module.plus);
        assert_eq!(module.target, Some([202, 101, 20]));
        assert_eq!(module.slots, [0, 1, 2, 3]);
        assert_eq!(modules[7], None);
    }

    #[test]
    fn an_inventoryplus_module_is_active_beyond_64_blocks() {
        // The artefact (`InventoryScreenModule.validate`): a plus module is
        // `withActive(true)` before the position is looked at, while the
        // plain module refuses at 65 blocks.
        assert!(inventoryplus_module_active());
        assert!(!inventory_module_active(
            [203, 101, 16],
            [203 + 65, 101, 16]
        ));
    }

    #[test]
    fn an_inventoryplus_module_costs_five_times_the_plain_one() {
        // `ScreenTileEntity.java:663`: totalRfPerTick += rf * (isPlus ? 5 : 1),
        // so one pass is 80 plain and 400 plus.
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_inventory(&mut modules, 0, [202, 101, 20], [0, 1, 2, 3]),
            Ok(())
        );
        assert_eq!(screen_pass_cost(&modules), 80);
        assert_eq!(
            screen_set_inventoryplus(&mut modules, 0, [202, 101, 20], [0, 1, 2, 3]),
            Ok(())
        );
        assert_eq!(screen_pass_cost(&modules), 400);
    }

    #[test]
    fn an_inventoryplus_module_refuses_a_slot_past_the_eleven() {
        assert_eq!(
            screen_set_inventoryplus(&mut blank_screen(), SCREEN_MODULE_SLOTS, [0, 0, 0], [-1; 4]),
            Err("slot 11 is outside the screen's 11 module slots".to_owned())
        );
    }

    #[test]
    fn the_tablet_line_skips_an_inventoryplus_module() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_inventoryplus(&mut modules, 0, [202, 101, 20], [0, 1, 2, 3]),
            Ok(())
        );
        assert_eq!(tablet_line_text(&modules), None);
        assert_eq!(screen_set_module(&mut modules, 3, "text", "Hello"), Ok(()));
        assert_eq!(tablet_line_text(&modules), Some("Hello".to_owned()));
    }

    // Slice 57: the screen's machine information module
    // (`MachineInformationScreenModule`).

    #[test]
    fn a_machineinfo_module_writes_its_target_tag_and_line_into_a_screen_slot() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_machineinfo(&mut modules, 7, [204, 101, 10], "Info", 2),
            Ok(())
        );
        let module = modules[7]
            .as_ref()
            .expect("the machineinfo module was stored");
        assert_eq!(module.kind, ScreenModuleKind::MachineInfo);
        assert_eq!(module.target, Some([204, 101, 10]));
        assert_eq!(module.tag, 2);
        assert_eq!(module.line, "Info");
        assert_eq!(modules[6], None);
    }

    #[test]
    fn a_machineinfo_module_is_active_only_inside_64_blocks_per_axis() {
        assert!(machineinfo_module_active([203, 101, 16], [204, 101, 10]));
        assert!(machineinfo_module_active(
            [203, 101, 16],
            [203 + 64, 101 - 64, 16 + 64]
        ));
        assert!(!machineinfo_module_active(
            [203, 101, 16],
            [203 + 65, 101, 16]
        ));
        assert!(!machineinfo_module_active(
            [203, 101, 16],
            [203, 101, 16 - 65]
        ));
    }

    #[test]
    fn a_machineinfo_module_costs_four_per_tick() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_machineinfo(&mut modules, 0, [204, 101, 10], "", 0),
            Ok(())
        );
        assert_eq!(screen_pass_cost(&modules), 80);
        // A text module beside it stays free: the cost is per module kind.
        assert_eq!(screen_set_module(&mut modules, 1, "text", "Hi"), Ok(()));
        assert_eq!(screen_pass_cost(&modules), 80);
    }

    #[test]
    fn a_machineinfo_module_refuses_a_slot_past_the_eleven() {
        assert_eq!(
            screen_set_machineinfo(&mut blank_screen(), SCREEN_MODULE_SLOTS, [0, 0, 0], "", 0),
            Err("slot 11 is outside the screen's 11 module slots".to_owned())
        );
    }

    #[test]
    fn the_tablet_line_skips_a_machineinfo_module() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_machineinfo(&mut modules, 0, [204, 101, 10], "Info", 0),
            Ok(())
        );
        assert_eq!(tablet_line_text(&modules), None);
        assert_eq!(screen_set_module(&mut modules, 3, "text", "Hello"), Ok(()));
        assert_eq!(tablet_line_text(&modules), Some("Hello".to_owned()));
    }

    #[test]
    fn a_machineinfo_tag_selects_the_machine_field_and_a_bad_tag_reads_bad() {
        assert_eq!(machineinfo_value(0, 5_000, 50_000), "5000");
        assert_eq!(machineinfo_value(1, 5_000, 50_000), "50000");
        assert_eq!(machineinfo_value(2, 5_000, 50_000), "10");
        // Upstream's exact out-of-range text
        // (`MachineInformationScreenModule.getData`: "[BAD TAG]").
        assert_eq!(machineinfo_value(9, 5_000, 50_000), "[BAD TAG]");
        assert_eq!(machineinfo_value(-1, 5_000, 50_000), "[BAD TAG]");
    }

    #[test]
    fn a_machineinfo_progress_is_the_percent_of_the_capacity() {
        assert_eq!(machineinfo_progress(5_000, 50_000), 10);
        assert_eq!(machineinfo_progress(1_000, 50_000), 2);
        assert_eq!(machineinfo_progress(0, 50_000), 0);
        // A capacity of 0 (an empty handler) reads no progress, not a division.
        assert_eq!(machineinfo_progress(0, 0), 0);
        assert_eq!(machineinfo_progress(5, 0), 0);
    }

    // Slice 58: the screen's button module (`ButtonScreenModule`).

    #[test]
    fn a_button_module_writes_channel_toggle_and_line_into_a_screen_slot() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_button(&mut modules, 4, 31, true, "Press"),
            Ok(())
        );
        let module = modules[4].as_ref().expect("the button module was stored");
        assert_eq!(module.kind, ScreenModuleKind::Button);
        assert_eq!(module.channel, 31);
        assert!(module.toggle);
        assert!(!module.held);
        assert_eq!(module.line, "Press");
        assert_eq!(modules[3], None);
    }

    #[test]
    fn a_button_module_refuses_channel_minus_one_and_a_slot_past_the_eleven() {
        let mut modules = blank_screen();
        assert_eq!(screen_set_button(&mut modules, 4, 31, true, "Keep"), Ok(()));
        assert_eq!(
            screen_set_button(&mut modules, 4, REDSTONE_CHANNEL_UNSET, true, "Nope"),
            Err("Module is not linked to redstone channel!".to_owned())
        );
        assert_eq!(
            screen_set_button(&mut modules, SCREEN_MODULE_SLOTS, 31, true, "Over"),
            Err("slot 11 is outside the screen's 11 module slots".to_owned())
        );
        // Both refusals changed nothing.
        let module = modules[4].as_ref().expect("the button module is intact");
        assert_eq!(module.channel, 31);
        assert_eq!(module.line, "Keep");
    }

    #[test]
    fn a_toggle_button_flips_its_channel_between_fifteen_and_zero() {
        let mut channels = RedstoneChannels::default();
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_button(&mut modules, 4, 31, true, "Press"),
            Ok(())
        );
        let module = modules[4].as_mut().expect("the button module was stored");
        assert_eq!(button_press(&mut channels, module), Ok(15));
        assert_eq!(channels.value(31), Some(15));
        assert_eq!(button_press(&mut channels, module), Ok(0));
        assert_eq!(channels.value(31), Some(0));
        // A toggle press is a click, never a hold.
        assert!(!module.held);
    }

    #[test]
    fn a_non_toggle_button_presses_and_releases() {
        let mut channels = RedstoneChannels::default();
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_button(&mut modules, 4, 32, false, "Pulse"),
            Ok(())
        );
        let module = modules[4].as_mut().expect("the button module was stored");
        assert_eq!(button_press(&mut channels, module), Ok(15));
        assert!(module.held);
        assert_eq!(channels.value(32), Some(15));
        assert_eq!(button_press(&mut channels, module), Ok(0));
        assert!(!module.held);
        assert_eq!(channels.value(32), Some(0));
        // A rewrite of the same channel + toggle keeps a pending press; a
        // rewrite of another channel starts a fresh click.
        assert_eq!(button_press(&mut channels, module), Ok(15));
        assert!(module.held);
        assert_eq!(
            screen_set_button(&mut modules, 4, 32, false, "Pulse"),
            Ok(())
        );
        assert!(modules[4].as_ref().expect("stored").held);
        assert_eq!(
            screen_set_button(&mut modules, 4, 33, false, "Other"),
            Ok(())
        );
        assert!(!modules[4].as_ref().expect("stored").held);
    }

    #[test]
    fn a_button_press_on_an_unset_channel_is_refused() {
        let mut channels = RedstoneChannels::default();
        let mut module = ScreenModule {
            kind: ScreenModuleKind::Button,
            ..ScreenModule::default()
        };
        assert_eq!(
            button_press(&mut channels, &mut module),
            Err("Module is not linked to redstone channel!".to_owned())
        );
        assert_eq!(channels, RedstoneChannels::default());
    }

    #[test]
    fn a_button_module_costs_nine_per_tick() {
        let mut modules = blank_screen();
        assert_eq!(
            screen_set_button(&mut modules, 0, 31, true, "Press"),
            Ok(())
        );
        assert_eq!(screen_pass_cost(&modules), 180);
        // A text module beside it stays free: the cost is per module kind.
        assert_eq!(screen_set_module(&mut modules, 1, "text", "Hi"), Ok(()));
        assert_eq!(screen_pass_cost(&modules), 180);
    }

    #[test]
    fn a_button_modules_state_is_its_toggle_channels_on_off() {
        let mut channels = RedstoneChannels::default();
        let mut modules = blank_screen();
        channels.set_value(31, 15);
        assert_eq!(
            screen_set_button(&mut modules, 4, 31, true, "Press"),
            Ok(())
        );
        let toggle = modules[4].as_ref().expect("stored");
        assert_eq!(button_module_state(&channels, toggle), Some(true));
        channels.set_value(31, 0);
        assert_eq!(button_module_state(&channels, toggle), Some(false));
        // A non-toggle module has no server data, as upstream's getData is null.
        assert_eq!(
            screen_set_button(&mut modules, 5, 32, false, "Pulse"),
            Ok(())
        );
        assert_eq!(
            button_module_state(&channels, modules[5].as_ref().expect("stored")),
            None
        );
        // An unlinked module reads no state either.
        let unlinked = ScreenModule {
            kind: ScreenModuleKind::Button,
            ..ScreenModule::default()
        };
        assert_eq!(button_module_state(&channels, &unlinked), None);
    }

    #[test]
    fn a_filled_syringe_matches_only_its_recipe_at_full() {
        let full_witch = SyringeData {
            mob: Some("minecraft:witch".to_owned()),
            level: MAX_MOB_INJECTIONS,
        };
        assert!(syringe_matches_recipe(&full_witch, "minecraft:witch"));
        assert!(
            !syringe_matches_recipe(
                &SyringeData {
                    level: 9,
                    ..full_witch.clone()
                },
                "minecraft:witch",
            ),
            "percent 90 is not a full syringe"
        );
        assert!(!syringe_matches_recipe(&full_witch, "minecraft:pillager"));
        assert!(!syringe_matches_recipe(
            &SyringeData::default(),
            "minecraft:witch"
        ));
    }

    // Slice 44: the teleport probe's click rules.

    fn probed_dest() -> Destination {
        Destination {
            dimension: "minecraft:the_end".to_owned(),
            pos: [203, 101, 12],
        }
    }

    #[test]
    fn a_probe_on_a_dialed_transmitter_stores_destination_and_readiness() {
        let mut data = ProbeData::default();
        assert!(probe_click(
            &mut data,
            true,
            Some(&probed_dest()),
            AnalyzerStatus::Ok
        ));
        assert_eq!(data.destination, Some(probed_dest()));
        assert_eq!(data.status, Some(AnalyzerStatus::Ok));
    }

    #[test]
    fn a_probe_on_an_undialed_transmitter_is_inert() {
        let mut fresh = ProbeData::default();
        assert!(!probe_click(
            &mut fresh,
            true,
            None,
            AnalyzerStatus::Unknown
        ));
        assert_eq!(fresh, ProbeData::default());
        // A prior probe survives an undialed click: inert never clears.
        let mut probed = ProbeData {
            destination: Some(probed_dest()),
            status: Some(AnalyzerStatus::Ok),
        };
        assert!(!probe_click(
            &mut probed,
            true,
            None,
            AnalyzerStatus::Unknown
        ));
        assert_eq!(probed.destination, Some(probed_dest()));
        assert_eq!(probed.status, Some(AnalyzerStatus::Ok));
    }

    #[test]
    fn a_probe_on_a_wrong_block_is_inert_even_when_dialed() {
        let mut data = ProbeData::default();
        assert!(!probe_click(
            &mut data,
            false,
            Some(&probed_dest()),
            AnalyzerStatus::Ok
        ));
        assert_eq!(data, ProbeData::default());
    }

    #[test]
    fn the_readiness_is_stored_not_assumed_and_a_reprobe_overwrites() {
        let mut data = ProbeData::default();
        assert!(probe_click(
            &mut data,
            true,
            Some(&probed_dest()),
            AnalyzerStatus::Warn
        ));
        assert_eq!(data.status, Some(AnalyzerStatus::Warn));
        assert!(probe_click(
            &mut data,
            true,
            Some(&probed_dest()),
            AnalyzerStatus::Ok
        ));
        assert_eq!(data.status, Some(AnalyzerStatus::Ok));
    }

    // Slice 45: force-teleport by probe (PorterTools.forceTeleport:43-59).

    fn ok_probe() -> ProbeData {
        ProbeData {
            destination: Some(probed_dest()),
            status: Some(AnalyzerStatus::Ok),
        }
    }

    #[test]
    fn a_ready_probe_force_teleports_across_dimensions_at_y_plus_one() {
        assert_eq!(
            force_teleport(&ok_probe(), "minecraft:overworld"),
            Some(("minecraft:the_end".to_owned(), [203.5, 102.0, 12.5]))
        );
    }

    #[test]
    fn a_ready_probe_force_teleports_within_a_dimension_at_y_plus_one_and_a_half() {
        assert_eq!(
            force_teleport(&ok_probe(), "minecraft:the_end"),
            Some(("minecraft:the_end".to_owned(), [203.5, 102.5, 12.5]))
        );
    }

    #[test]
    fn a_fresh_probe_force_teleports_nowhere() {
        assert_eq!(
            force_teleport(&ProbeData::default(), "minecraft:overworld"),
            None
        );
        assert_eq!(
            force_teleport(&ProbeData::default(), "minecraft:the_end"),
            None
        );
    }

    #[test]
    fn a_warn_probe_is_inert_even_with_a_destination() {
        let data = ProbeData {
            destination: Some(probed_dest()),
            status: Some(AnalyzerStatus::Warn),
        };
        assert_eq!(force_teleport(&data, "minecraft:overworld"), None);
        assert_eq!(force_teleport(&data, "minecraft:the_end"), None);
    }

    #[test]
    fn an_unknown_or_unrecorded_readiness_is_inert() {
        let unknown = ProbeData {
            destination: Some(probed_dest()),
            status: Some(AnalyzerStatus::Unknown),
        };
        assert_eq!(force_teleport(&unknown, "minecraft:overworld"), None);
        let unrecorded = ProbeData {
            destination: Some(probed_dest()),
            status: None,
        };
        assert_eq!(force_teleport(&unrecorded, "minecraft:overworld"), None);
    }

    // Slice 10: the destination analyzer's status, signal and 20-tick re-check.

    #[test]
    fn a_ready_receiver_reads_the_full_signal() {
        let status = analyzer_status(true, Some(true));
        assert_eq!(status, AnalyzerStatus::Ok);
        assert_eq!(status.signal(), 15);
        assert_eq!(status.as_str(), "ok");
    }

    #[test]
    fn an_underpowered_or_blocked_receiver_reads_no_signal() {
        let underpowered = analyzer_status(true, Some(false));
        assert_eq!(underpowered, AnalyzerStatus::Warn);
        assert_eq!(underpowered.signal(), 0);
        assert_eq!(underpowered.as_str(), "warn");
        // A blocked receiver is the same `receiver_ready(false, …)` failure.
        assert_eq!(
            analyzer_status(true, Some(receiver_ready(false, 50_000))),
            AnalyzerStatus::Warn
        );
    }

    #[test]
    fn an_unloaded_destination_dimension_reads_the_unknown_signal() {
        let status = analyzer_status(false, Some(true));
        assert_eq!(status, AnalyzerStatus::Unknown);
        assert_eq!(status.signal(), 7);
        assert_eq!(status.as_str(), "unknown");
    }

    #[test]
    fn a_missing_receiver_is_a_warn_not_an_unknown() {
        assert_eq!(analyzer_status(true, None), AnalyzerStatus::Warn);
    }

    #[test]
    fn the_analyzer_rechecks_every_twenty_ticks() {
        for time in [0, 20, 40, 100] {
            assert!(analyzer_due(time), "tick {time} is a check tick");
        }
        for time in [1, 7, 19, 21, 39] {
            assert!(!analyzer_due(time), "tick {time} is not a check tick");
        }
    }

    // Slice 11: the sensor.

    #[test]
    fn a_sensor_checks_every_ten_ticks() {
        assert_eq!(SENSOR_TICKS, 10, "SensorTileEntity.tickServer checkCounter");
        for time in [0, 10, 40, 100] {
            assert!(sensor_due(time), "tick {time} is a sensor check");
        }
        for time in [1, 7, 9, 11, 39] {
            assert!(!sensor_due(time), "tick {time} is not a sensor check");
        }
    }

    #[test]
    fn a_sensor_looks_at_the_block_on_its_input_side() {
        assert_eq!(sensor_front([200, 101, 8], "north"), Some([200, 101, 7]));
        assert_eq!(sensor_front([200, 101, 8], "south"), Some([200, 101, 9]));
        assert_eq!(sensor_front([200, 101, 8], "west"), Some([199, 101, 8]));
        assert_eq!(sensor_front([200, 101, 8], "east"), Some([201, 101, 8]));
        assert_eq!(
            sensor_front([200, 101, 8], "up"),
            None,
            "an unknown facing is refused"
        );
    }

    #[test]
    fn a_named_matcher_only_accepts_its_own_block() {
        assert!(block_matches(
            Some("minecraft:stone"),
            Some("minecraft:stone"),
            true
        ));
        assert!(!block_matches(
            Some("minecraft:stone"),
            Some("minecraft:dirt"),
            true
        ));
        assert!(!block_matches(Some("minecraft:stone"), None, true));
    }

    #[test]
    fn an_empty_matcher_accepts_any_occluding_block() {
        assert!(block_matches(None, Some("minecraft:dirt"), true));
        assert!(!block_matches(None, Some("minecraft:torch"), false));
        assert!(sensor_sees(
            SensorKind::AnySolid,
            None,
            Some("minecraft:stone"),
            true
        ));
        assert!(!sensor_sees(
            SensorKind::AnySolid,
            None,
            Some("minecraft:air"),
            false
        ));
    }

    #[test]
    fn a_sensor_signal_is_fifteen_or_zero() {
        assert_eq!(sensor_signal(true), SENSOR_ON);
        assert_eq!(sensor_signal(false), SENSOR_OFF);
        assert_eq!(SENSOR_ON, 15, "setRedstoneState(this, 15)");
    }

    #[test]
    fn an_unknown_sensor_kind_is_refused() {
        assert_eq!(SensorKind::from_name("blocks"), Some(SensorKind::Blocks));
        assert_eq!(SensorKind::from_name("any"), Some(SensorKind::AnySolid));
        assert_eq!(SensorKind::from_name("fluid"), None);
        assert_eq!(SensorKind::Blocks.as_str(), "blocks");
        assert_eq!(SensorKind::AnySolid.as_str(), "any");
        assert!(sensor_sees(
            SensorKind::Blocks,
            Some("minecraft:stone"),
            Some("minecraft:stone"),
            true
        ));
    }

    // Slice 12: the sequencer.

    #[test]
    fn the_artefacts_default_sequencer_data_is_once1_delay_one_stepcount_64() {
        let data = SequencerData::default();
        assert_eq!(data.mode, SequencerMode::Once1);
        assert_eq!(data.delay, 1);
        assert_eq!(data.stepcount, 64);
        assert_eq!(data.bits, 0);
        assert!(!data.endstate);
    }

    #[test]
    fn every_sequencer_mode_round_trips_its_artefact_spelling() {
        for mode in [
            SequencerMode::Once1,
            SequencerMode::Once2,
            SequencerMode::Loop1,
            SequencerMode::Loop2,
            SequencerMode::Loop3,
            SequencerMode::Step,
            SequencerMode::Loop4,
        ] {
            assert_eq!(SequencerMode::from_name(mode.as_str()), Some(mode));
        }
        assert_eq!(SequencerMode::from_name("Step"), Some(SequencerMode::Step));
        assert_eq!(SequencerMode::from_name("step"), None);
        assert_eq!(SequencerMode::from_name("Once3"), None);
    }

    #[test]
    fn set_mode_starts_once_and_loop3_at_minus_one_and_the_rest_at_zero() {
        for mode in [
            SequencerMode::Once1,
            SequencerMode::Once2,
            SequencerMode::Loop3,
            SequencerMode::Loop4,
        ] {
            assert_eq!(mode.initial_step(), -1, "{mode:?} starts stopped");
        }
        for mode in [
            SequencerMode::Loop1,
            SequencerMode::Loop2,
            SequencerMode::Step,
        ] {
            assert_eq!(mode.initial_step(), 0, "{mode:?} starts at the first step");
        }
    }

    #[test]
    fn a_rising_edge_is_a_high_input_after_a_low_one() {
        assert!(rising_edge(true, false));
        assert!(!rising_edge(false, false));
        assert!(!rising_edge(true, true));
        assert!(!rising_edge(false, true));
    }

    #[test]
    fn a_pattern_bit_is_read_at_its_own_step() {
        let bits = (1u64 << 0) | (1u64 << 2) | (1u64 << 63);
        assert!(cycle_bit(bits, 0));
        assert!(!cycle_bit(bits, 1));
        assert!(cycle_bit(bits, 2));
        assert!(cycle_bit(bits, 63));
        assert!(!cycle_bit(bits, 64), "a step past the 64 bits is zero");
        assert!(!cycle_bit(bits, -1), "a stopped sequencer has no step bit");
    }

    #[test]
    fn a_stopped_sequencer_outputs_its_endstate() {
        let mut data = SequencerData::default();
        assert!(!sequencer_output(&data, -1));
        data.endstate = true;
        assert!(sequencer_output(&data, -1));
        assert!(
            !sequencer_output(&data, 0),
            "bit 0 of a zero pattern is zero"
        );
    }

    #[test]
    fn step_advances_one_step_per_pulse_and_a_held_input_does_not() {
        let data = SequencerData {
            mode: SequencerMode::Step,
            stepcount: 4,
            ..SequencerData::default()
        };
        let mut state = SequencerState::for_mode(&data);
        assert_eq!(state.step, 0);
        sequencer_tick(&data, &mut state, true);
        assert_eq!(state.step, 1, "the rising edge advances one step");
        sequencer_tick(&data, &mut state, true);
        assert_eq!(state.step, 1, "a held input is not a new pulse");
        sequencer_tick(&data, &mut state, false);
        sequencer_tick(&data, &mut state, true);
        assert_eq!(state.step, 2, "the next rising edge advances again");
    }

    #[test]
    fn the_step_output_follows_successive_bits() {
        let data = SequencerData {
            mode: SequencerMode::Step,
            bits: 0b101, // bit 0 and bit 2
            stepcount: 4,
            ..SequencerData::default()
        };
        let mut state = SequencerState::for_mode(&data);
        sequencer_tick(&data, &mut state, false);
        assert_eq!(state.step, 0);
        assert!(state.output, "step 0's bit is set");
        for expected in [false, true, false, true] {
            sequencer_tick(&data, &mut state, true);
            sequencer_tick(&data, &mut state, false);
            assert_eq!(state.output, expected, "step {} bit", state.step);
        }
    }

    #[test]
    fn an_all_zero_pattern_never_lights_the_output() {
        let data = SequencerData {
            mode: SequencerMode::Step,
            bits: 0,
            ..SequencerData::default()
        };
        let mut state = SequencerState::for_mode(&data);
        for _ in 0..8 {
            sequencer_tick(&data, &mut state, false);
            assert!(!state.output);
            sequencer_tick(&data, &mut state, true);
            sequencer_tick(&data, &mut state, false);
            assert!(!state.output);
        }
    }

    #[test]
    fn once1_runs_one_cycle_then_stops_at_the_endstate() {
        let data = SequencerData {
            mode: SequencerMode::Once1,
            stepcount: 3,
            bits: 0b111,
            endstate: false,
            ..SequencerData::default()
        };
        let mut state = SequencerState::for_mode(&data);
        assert_eq!(state.step, -1);
        for _ in 0..5 {
            sequencer_tick(&data, &mut state, false);
        }
        assert_eq!(state.step, -1, "no pulse, no cycle");
        sequencer_tick(&data, &mut state, true);
        assert_eq!(
            state.step, 1,
            "the pulse starts the cycle and this due tick advances it"
        );
        for step in 2..3 {
            sequencer_tick(&data, &mut state, false);
            assert_eq!(state.step, step);
        }
        sequencer_tick(&data, &mut state, false);
        assert_eq!(state.step, -1, "nextStepAndStop stops at stepcount");
        sequencer_tick(&data, &mut state, false);
        assert!(
            !state.output,
            "the next due tick emits the stopped endstate"
        );
        sequencer_tick(&data, &mut state, true);
        sequencer_tick(&data, &mut state, false);
        assert_eq!(
            state.step, 2,
            "a new pulse restarts and advances after the cycle ended"
        );
    }

    #[test]
    fn once2_restarts_the_cycle_on_a_new_pulse() {
        let data = SequencerData {
            mode: SequencerMode::Once2,
            stepcount: 4,
            ..SequencerData::default()
        };
        let mut state = SequencerState::for_mode(&data);
        sequencer_tick(&data, &mut state, true);
        sequencer_tick(&data, &mut state, false);
        assert_eq!(state.step, 2);
        sequencer_tick(&data, &mut state, true);
        assert_eq!(
            state.step, 1,
            "Once2 restarts instead of ignoring the pulse"
        );
    }

    #[test]
    fn loop1_cycles_forever_without_any_input() {
        let data = SequencerData {
            mode: SequencerMode::Loop1,
            stepcount: 3,
            ..SequencerData::default()
        };
        let mut state = SequencerState::for_mode(&data);
        assert_eq!(state.step, 0);
        for step in [1, 2, 0, 1] {
            sequencer_tick(&data, &mut state, false);
            assert_eq!(state.step, step);
        }
        sequencer_tick(&data, &mut state, true);
        assert_eq!(
            state.step, 2,
            "Loop1 ignores redstone pulses: the high tick only advances its own cycle step"
        );
    }

    #[test]
    fn loop2_advances_forever_but_a_pulse_resets_it() {
        let data = SequencerData {
            mode: SequencerMode::Loop2,
            stepcount: 4,
            ..SequencerData::default()
        };
        let mut state = SequencerState::for_mode(&data);
        sequencer_tick(&data, &mut state, false);
        sequencer_tick(&data, &mut state, false);
        assert_eq!(state.step, 2);
        sequencer_tick(&data, &mut state, true);
        assert_eq!(
            state.step, 1,
            "Loop2's pulse resets to the start and this due tick advances"
        );
    }

    #[test]
    fn loop3_advances_only_while_the_input_is_high() {
        let data = SequencerData {
            mode: SequencerMode::Loop3,
            stepcount: 4,
            ..SequencerData::default()
        };
        let mut state = SequencerState::for_mode(&data);
        assert_eq!(state.step, -1);
        sequencer_tick(&data, &mut state, true);
        assert_eq!(state.step, 0, "Loop3's first high step starts");
        sequencer_tick(&data, &mut state, true);
        assert_eq!(state.step, 1);
        sequencer_tick(&data, &mut state, false);
        assert_eq!(state.step, 1, "Loop3 holds its step when the signal ends");
        sequencer_tick(&data, &mut state, true);
        assert_eq!(state.step, 2, "Loop3 ignores pulses and follows the level");
    }

    #[test]
    fn loop4_stops_at_minus_one_when_the_input_ends() {
        let data = SequencerData {
            mode: SequencerMode::Loop4,
            stepcount: 4,
            ..SequencerData::default()
        };
        let mut state = SequencerState::for_mode(&data);
        sequencer_tick(&data, &mut state, true);
        assert_eq!(state.step, 0);
        sequencer_tick(&data, &mut state, true);
        assert_eq!(state.step, 1);
        sequencer_tick(&data, &mut state, false);
        assert_eq!(state.step, -1, "Loop4 resets when power ends");
    }

    #[test]
    fn a_delay_longer_than_one_defers_the_output_refresh() {
        let data = SequencerData {
            mode: SequencerMode::Step,
            bits: 0b10,
            delay: 3,
            ..SequencerData::default()
        };
        let mut state = SequencerState::for_mode(&data);
        sequencer_tick(&data, &mut state, true);
        assert_eq!(state.step, 1);
        assert!(!state.output, "the due tick has not arrived yet");
        sequencer_tick(&data, &mut state, false);
        assert!(!state.output);
        sequencer_tick(&data, &mut state, false);
        assert!(state.output, "the third tick refreshes the new bit");
    }

    // -- slice 13: the timer --------------------------------------------------

    #[test]
    fn the_artefacts_default_timer_data_is_delay_twenty_and_no_pause() {
        let data = TimerData::default();
        assert_eq!(data.delay, 20, "TimerData.createDefault()");
        assert!(!data.redstone_pauses);
    }

    #[test]
    fn the_output_is_fifteen_only_while_the_timer_is_high() {
        assert_eq!(timer_signal(true), SENSOR_ON);
        assert_eq!(timer_signal(false), SENSOR_OFF);
    }

    #[test]
    fn a_fresh_java_timer_fires_on_its_first_tick() {
        // The Java field starts at 0, so `timer--` makes it negative on the very first tick.
        let data = TimerData {
            delay: 6,
            redstone_pauses: false,
        };
        let mut state = TimerState::default();
        timer_tick(&data, &mut state, false);
        assert!(
            state.output,
            "timer 0 decrements past zero and fires at once"
        );
        assert_eq!(state.timer, 6, "the countdown reloads after the fire");
    }

    #[test]
    fn a_rising_edge_reloads_the_delay_and_the_first_output_is_after_that_delay() {
        let data = TimerData {
            delay: 4,
            redstone_pauses: false,
        };
        let mut state = TimerState {
            timer: 4,
            ..TimerState::default()
        };
        timer_tick(&data, &mut state, false);
        assert_eq!(state.timer, 3);
        assert!(!state.output);
        timer_tick(&data, &mut state, true);
        assert!(state.prev_in, "the input is latched");
        assert_eq!(
            state.timer, 3,
            "the edge reloads 4, then this tick decrements"
        );
        assert!(!state.output);
        timer_tick(&data, &mut state, true);
        assert_eq!(state.timer, 2);
        assert!(!state.output);
        timer_tick(&data, &mut state, true);
        assert_eq!(state.timer, 1);
        assert!(!state.output);
        timer_tick(&data, &mut state, true);
        assert_eq!(state.timer, 4, "the fire reloads the countdown");
        assert!(
            state.output,
            "the fourth tick of the delay is the one-tick pulse"
        );
        timer_tick(&data, &mut state, true);
        assert!(!state.output, "a timer pulse lasts exactly one tick");
    }

    #[test]
    fn a_new_edge_restarts_the_countdown_and_the_output_repeats_every_delay_ticks() {
        let data = TimerData {
            delay: 4,
            redstone_pauses: false,
        };
        let mut state = TimerState {
            timer: 4,
            ..TimerState::default()
        };
        timer_tick(&data, &mut state, true); // edge at tick 1
        timer_tick(&data, &mut state, false);
        timer_tick(&data, &mut state, false);
        timer_tick(&data, &mut state, false); // tick 4: fire
        assert!(state.output);
        for _ in 0..3 {
            timer_tick(&data, &mut state, false);
            assert!(!state.output, "the timer is dark between its pulses");
        }
        timer_tick(&data, &mut state, false); // tick 8: free-running fire
        assert!(state.output, "the timer repeats every delay ticks");
        timer_tick(&data, &mut state, false);
        timer_tick(&data, &mut state, true); // a second edge at tick 10 restarts it
        assert_eq!(state.timer, 3, "the new edge reloads the countdown");
        for _ in 0..2 {
            timer_tick(&data, &mut state, false);
            assert!(!state.output, "the old due tick was cancelled by the edge");
        }
        timer_tick(&data, &mut state, false);
        assert!(
            state.output,
            "the restarted countdown fires at edge + delay - 1"
        );
    }

    #[test]
    fn pauses_holds_the_countdown_while_the_input_is_high_and_fires_when_it_ends() {
        let data = TimerData {
            delay: 4,
            redstone_pauses: true,
        };
        let mut state = TimerState {
            timer: 4,
            ..TimerState::default()
        };
        timer_tick(&data, &mut state, true); // the edge loads the delay
        assert_eq!(
            state.timer, 4,
            "a pauses timer does not decrement while powered"
        );
        for _ in 0..6 {
            timer_tick(&data, &mut state, true);
            assert_eq!(state.timer, 4);
            assert!(!state.output, "timely input keeps the overdue timer dark");
        }
        timer_tick(&data, &mut state, false); // the countdown resumes
        assert_eq!(state.timer, 3);
        for _ in 0..2 {
            timer_tick(&data, &mut state, false);
            assert!(!state.output);
        }
        timer_tick(&data, &mut state, false);
        assert!(
            state.output,
            "the pulse comes delay - 1 ticks after the input ends"
        );
    }

    #[test]
    fn a_fresh_counter_defaults_to_a_limit_of_one_and_an_empty_count() {
        let data = CounterData::default();
        assert_eq!(data.counter, 1);
        assert_eq!(data.current, 0);
        assert_eq!(counter_signal(false), SENSOR_OFF);
        assert_eq!(counter_signal(true), SENSOR_ON);
    }

    #[test]
    fn a_counter_only_counts_a_rising_edge_not_a_held_input() {
        let mut data = CounterData {
            counter: 3,
            current: 0,
        };
        let mut state = CounterState::default();
        counter_tick(&mut data, &mut state, true); // edge 1
        assert_eq!(data.current, 1);
        assert!(!state.output);
        for _ in 0..5 {
            assert!(!counter_tick(&mut data, &mut state, true)); // held: no more edges
        }
        assert_eq!(data.current, 1, "a held high input is counted only once");
    }

    #[test]
    fn a_counter_fires_only_on_the_limit_th_pulse_and_wraps_to_zero() {
        let mut data = CounterData {
            counter: 3,
            current: 0,
        };
        let mut state = CounterState::default();
        // three clean edges: high, low, high, low, high
        counter_tick(&mut data, &mut state, true);
        assert_eq!(data.current, 1);
        assert!(!state.output);
        counter_tick(&mut data, &mut state, false);
        counter_tick(&mut data, &mut state, true);
        assert_eq!(data.current, 2);
        assert!(!state.output);
        counter_tick(&mut data, &mut state, false);
        assert!(
            counter_tick(&mut data, &mut state, true),
            "pulse 3 reaches the limit"
        );
        assert!(state.output, "the limit-th pulse latches 15");
        assert_eq!(data.current, 0, "the running count wraps to zero on a fire");
    }

    #[test]
    fn a_counters_next_pulse_clears_the_latched_output() {
        let mut data = CounterData {
            counter: 3,
            current: 0,
        };
        let mut state = CounterState::default();
        for _ in 0..3 {
            counter_tick(&mut data, &mut state, true);
            counter_tick(&mut data, &mut state, false);
        }
        assert!(state.output, "the third pulse lit the output");
        // the next pulse starts a new count and turns the signal off
        assert!(!counter_tick(&mut data, &mut state, true));
        assert!(
            !state.output,
            "the next rising edge clears the latched signal"
        );
        assert_eq!(data.current, 1, "and the new count has started");
    }

    #[test]
    fn a_counter_with_no_pulse_leaves_the_output_untouched() {
        let mut data = CounterData {
            counter: 2,
            current: 0,
        };
        let mut state = CounterState {
            output: true,
            ..CounterState::default()
        };
        assert!(!counter_tick(&mut data, &mut state, false));
        assert!(state.output, "no pulse means no setRedstoneState call");
        assert_eq!(data.current, 0);
    }

    #[test]
    fn a_counter_limit_change_resets_the_count_and_output() {
        let data = CounterData {
            counter: 3,
            current: 2,
        };
        let changed = data.with_counter(5);
        assert_eq!(changed.counter, 5);
        assert_eq!(changed.current, 0, "setCounter resets Current");
        let same = changed.with_counter(5);
        assert_eq!(same.current, 0);
        // a setCounter to the same value keeps a live count
        let live = changed.with_counter(5);
        assert_eq!(live.with_counter(5).current, 0);
    }

    // ---- Slice 15: the analog's arithmetic (all from `AnalogTileEntity.checkRedstone`) ----

    #[test]
    fn an_analog_default_passes_the_input_through() {
        let data = AnalogData::default();
        assert_eq!(data.mul_equal, 1.0);
        assert_eq!(data.add_equal, 0);
        assert_eq!(analog_output(7, 3, 3, &data), 7);
        assert_eq!(
            analog_output(15, 0, 15, &data),
            15,
            "each branch is the identity"
        );
    }

    #[test]
    fn an_analog_uses_the_equal_branch_when_the_sides_match() {
        let data = AnalogData {
            mul_equal: 2.0,
            add_equal: 1,
            mul_less: 9.0,
            add_less: 9,
            mul_greater: 8.0,
            add_greater: 8,
        };
        assert_eq!(analog_branch(4, 4), AnalogBranch::Equal);
        assert_eq!(analog_output(5, 4, 4, &data), 11);
    }

    #[test]
    fn an_analog_uses_the_less_branch_when_a_is_below_b() {
        let data = AnalogData {
            mul_equal: 9.0,
            add_equal: 9,
            mul_less: 0.5,
            add_less: 1,
            mul_greater: 8.0,
            add_greater: 8,
        };
        assert_eq!(analog_branch(1, 9), AnalogBranch::Less);
        assert_eq!(analog_output(5, 1, 9, &data), 3, "(int)(5 * 0.5 + 1) = 3");
    }

    #[test]
    fn an_analog_uses_the_greater_branch_when_a_is_above_b() {
        let data = AnalogData {
            mul_equal: 9.0,
            add_equal: 9,
            mul_less: 8.0,
            add_less: 8,
            mul_greater: 3.0,
            add_greater: -2,
        };
        assert_eq!(analog_branch(9, 1), AnalogBranch::Greater);
        assert_eq!(analog_output(4, 9, 1, &data), 10, "(int)(4 * 3 - 2) = 10");
    }

    #[test]
    fn an_analog_truncates_the_product_before_it_is_clamped() {
        let data = AnalogData {
            mul_equal: 0.5,
            ..AnalogData::default()
        };
        assert_eq!(
            analog_output(5, 0, 0, &data),
            2,
            "Java's (int) truncates 2.5"
        );
        assert_eq!(analog_output(9, 0, 0, &data), 4);
    }

    #[test]
    fn an_analog_clamps_to_full_strength_and_no_signal() {
        let high = AnalogData {
            mul_equal: 2.0,
            add_equal: 10,
            ..AnalogData::default()
        };
        assert_eq!(analog_output(15, 0, 0, &high), 15, "40 is capped to 15");
        let low = AnalogData {
            mul_equal: 1.0,
            add_equal: -10,
            ..AnalogData::default()
        };
        assert_eq!(analog_output(5, 0, 0, &low), 0, "-5 is capped to 0");
    }

    #[test]
    fn an_analog_reads_the_input_and_its_clockwise_and_counterclockwise_sides() {
        let [input, a, b] = analog_neighbours([200, 101, 0], "north").unwrap();
        assert_eq!(input, [200, 101, -1]);
        assert_eq!(a, [201, 101, 0], "A is the left (east) side");
        assert_eq!(b, [199, 101, 0], "B is the right (west) side");
        let [input, a, b] = analog_neighbours([200, 101, 0], "east").unwrap();
        assert_eq!(input, [201, 101, 0]);
        assert_eq!(a, [200, 101, 1]);
        assert_eq!(b, [200, 101, -1]);
        assert!(analog_neighbours([200, 101, 0], "up").is_none());
    }

    // ---- Slice 16: the logic gate (all from `ThreeLogicTileEntity.checkRedstone`) ----

    fn inputs(left: bool, input: bool, right: bool) -> LogicInputs {
        LogicInputs { left, input, right }
    }

    #[test]
    fn a_logic_table_starts_with_every_cell_off() {
        let table = LogicTable::default();
        assert_eq!(table.cells, [0; 8], "ThreeLogicData.createDefault()");
        for bits in 0..8 {
            let selected = inputs(bits & 1 != 0, bits & 2 != 0, bits & 4 != 0);
            assert_eq!(logic_cell(&table, selected), 0);
            assert_eq!(logic_output(logic_cell(&table, selected), 15), 0);
        }
    }

    #[test]
    fn a_logic_index_is_left_bit_input_bit_right_bit() {
        assert_eq!(inputs(false, false, false).index(), 0);
        assert_eq!(inputs(true, false, false).index(), 1);
        assert_eq!(inputs(false, true, false).index(), 2);
        assert_eq!(inputs(false, false, true).index(), 4);
        assert_eq!(inputs(true, true, true).index(), 7);
    }

    #[test]
    fn a_logic_selects_the_cell_named_by_the_input_mask() {
        let table = LogicTable {
            cells: [0, 1, 0, 1, 0, 1, 0, -1],
        };
        assert_eq!(logic_cell(&table, inputs(true, true, false)), 1, "index 3");
        assert_eq!(logic_cell(&table, inputs(true, false, true)), 1, "index 5");
        assert_eq!(logic_cell(&table, inputs(true, true, true)), -1, "index 7");
    }

    #[test]
    fn a_logic_on_cell_drives_full_strength() {
        assert_eq!(logic_output(1, 0), 15, "s == 1 drives full strength");
    }

    #[test]
    fn a_logic_off_cell_drives_no_signal() {
        assert_eq!(logic_output(0, 15), 0, "s == 0 drives no signal");
        assert_eq!(
            logic_output(2, 15),
            0,
            "a value other than 1 or -1 drives 0"
        );
    }

    #[test]
    fn a_logic_keep_cell_holds_the_previous_strength() {
        assert_eq!(logic_output(-1, 15), 15, "s == -1 keeps a lit output");
        assert_eq!(logic_output(-1, 0), 0, "s == -1 keeps a dark output");
    }

    #[test]
    fn a_logic_reads_the_input_and_its_two_side_neighbours() {
        let [input, a, b] = logic_neighbours([200, 101, 0], "north").unwrap();
        assert_eq!(input, [200, 101, -1]);
        assert_eq!(a, [201, 101, 0], "A is the left (east) side");
        assert_eq!(b, [199, 101, 0], "B is the right (west) side");
        let [input, a, b] = logic_neighbours([200, 101, 0], "south").unwrap();
        assert_eq!(input, [200, 101, 1]);
        assert_eq!(a, [199, 101, 0]);
        assert_eq!(b, [201, 101, 0]);
        assert!(logic_neighbours([200, 101, 0], "up").is_none());
    }

    // ---- slice 17: the inventory checker ----

    fn check_stack(id: &str, damage: u32, count: i32) -> CheckStack {
        CheckStack {
            id: id.to_owned(),
            damage,
            count,
        }
    }

    #[test]
    fn an_invchecker_starts_at_amount_one_slot_zero_damage_ignore_no_tag() {
        let data = InvCheckerData::default();
        assert_eq!(data.amount, 1, "IncCheckerData.createDefault().amount");
        assert_eq!(data.slot, 0, "IncCheckerData.createDefault().slot");
        assert_eq!(data.use_damage, DamageMode::Ignore, "DMG_IGNORE");
        assert_eq!(data.tag, None);
        assert_eq!(DamageMode::Match.as_str(), "Match");
        assert_eq!(DamageMode::parse("Ignore"), Some(DamageMode::Ignore));
        assert_eq!(DamageMode::parse("broken"), None);
    }

    #[test]
    fn an_empty_ghost_matcher_accepts_the_stack_count() {
        assert_eq!(
            matching_count(
                None,
                &check_stack("minecraft:stone", 0, 7),
                DamageMode::Ignore
            ),
            7
        );
        assert_eq!(
            matching_count(
                None,
                &check_stack("minecraft:stone", 0, 7),
                DamageMode::Match
            ),
            7
        );
    }

    #[test]
    fn dmg_ignore_matches_by_item_id_only() {
        let matcher = check_stack("minecraft:stone", 0, 1);
        assert_eq!(
            matching_count(
                Some(&matcher),
                &check_stack("minecraft:stone", 9, 7),
                DamageMode::Ignore
            ),
            7,
            "a different damage does not matter in DMG_IGNORE"
        );
        assert_eq!(
            matching_count(
                Some(&matcher),
                &check_stack("minecraft:dirt", 0, 7),
                DamageMode::Ignore
            ),
            0
        );
    }

    #[test]
    fn dmg_match_refuses_a_different_damage() {
        let matcher = check_stack("minecraft:stone", 0, 1);
        assert_eq!(
            matching_count(
                Some(&matcher),
                &check_stack("minecraft:stone", 0, 7),
                DamageMode::Match
            ),
            7
        );
        assert_eq!(
            matching_count(
                Some(&matcher),
                &check_stack("minecraft:stone", 9, 7),
                DamageMode::Match
            ),
            0,
            "ItemStack.isSameItem compares damage too"
        );
    }

    #[test]
    fn check_output_needs_count_at_least_amount() {
        let data = InvCheckerData::default();
        let slots = [Some(check_stack("minecraft:stone", 0, 1))];
        assert!(check_output(&slots, None, &data, false), "1 >= 1");
        let data2 = InvCheckerData {
            amount: 2,
            ..InvCheckerData::default()
        };
        assert!(
            !check_output(&slots, None, &data2, false),
            "a single stack against amount 2 is the differential"
        );
        let big = [Some(check_stack("minecraft:stone", 0, 2))];
        assert!(check_output(&big, None, &data2, false), "2 >= 2");
    }

    #[test]
    fn check_output_refuses_out_of_range_or_empty_slots() {
        let slots = [Some(check_stack("minecraft:stone", 0, 3)), None];
        for slot in [-1, 2, 99] {
            let data = InvCheckerData {
                slot,
                ..InvCheckerData::default()
            };
            assert!(
                !check_output(&slots, None, &data, false),
                "slot {slot} is out of range"
            );
        }
        let data = InvCheckerData {
            slot: 1,
            ..InvCheckerData::default()
        };
        assert!(!check_output(&slots, None, &data, false), "slot 1 is empty");
    }

    #[test]
    fn check_output_honors_the_tag_gate() {
        let slots = [Some(check_stack("minecraft:stone", 0, 3))];
        let tagged = InvCheckerData {
            tag: Some("minecraft:stone_tag".to_owned()),
            ..InvCheckerData::default()
        };
        assert!(
            !check_output(&slots, None, &tagged, false),
            "the item is not in the tag"
        );
        assert!(
            check_output(&slots, None, &tagged, true),
            "the item is in the tag"
        );
        assert!(
            check_output(&slots, None, &InvCheckerData::default(), false),
            "no tag means no gate"
        );
    }

    #[test]
    fn the_invchecker_writes_full_or_no_strength() {
        assert_eq!(invchecker_signal(true), SENSOR_ON);
        assert_eq!(invchecker_signal(false), SENSOR_OFF);
    }

    #[test]
    fn the_invchecker_checks_every_ten_ticks() {
        assert!(invchecker_due(0), "a fresh counter checks at once");
        assert!(invchecker_due(1));
        assert_eq!(invchecker_countdown(1), INVCHECKER_TICKS);
        assert!(!invchecker_due(INVCHECKER_TICKS));
        assert_eq!(invchecker_countdown(INVCHECKER_TICKS), INVCHECKER_TICKS - 1);
        // From a reset 10, nine skipped ticks precede the next check.
        let mut counter = INVCHECKER_TICKS;
        let mut ticks_until_due = 0;
        while !invchecker_due(counter) {
            counter = invchecker_countdown(counter);
            ticks_until_due += 1;
        }
        assert_eq!(ticks_until_due, 9);
    }

    #[test]
    fn a_fresh_channel_table_hands_out_one_then_two() {
        let mut channels = RedstoneChannels::default();
        assert_eq!(channels.new_channel(), 1);
        assert_eq!(channels.new_channel(), 2);
        assert_eq!(channels.last_id, 2);
        assert_eq!(
            channels.value(1),
            None,
            "a new id is not in the table until written"
        );
    }

    #[test]
    fn a_channel_is_created_when_a_transmitter_first_writes_it() {
        let mut channels = RedstoneChannels::default();
        channels.set_value(3, 9);
        assert_eq!(channels.value(3), Some(9));
        assert_eq!(channels.get_or_create(4), &0);
        assert_eq!(channels.value(4), Some(0));
    }

    #[test]
    fn a_written_strength_is_clamped_to_the_redstone_range() {
        let mut channels = RedstoneChannels::default();
        channels.set_value(1, 99);
        assert_eq!(channels.value(1), Some(MAX_SIGNAL));
        channels.set_value(1, -3);
        assert_eq!(channels.value(1), Some(0));
    }

    #[test]
    fn the_channel_table_round_trips_through_its_text_codec() {
        let mut channels = RedstoneChannels {
            last_id: 5,
            ..RedstoneChannels::default()
        };
        channels.set_value(1, 15);
        channels.set_value(4, 7);
        let text = format_channels(&channels);
        assert_eq!(text, "lastId=5\n1 15\n4 7\n");
        assert_eq!(parse_channels(&text), channels);
        assert_eq!(parse_channels(""), RedstoneChannels::default());
        assert_eq!(parse_channels("garbage\n1 x\n2 3"), {
            let mut expected = RedstoneChannels::default();
            expected.set_value(2, 3);
            expected
        });
    }

    #[test]
    fn a_transmitter_with_no_channel_writes_nothing() {
        assert_eq!(transmitter_update(-1, 15, CHANNEL_UNSET), (-1, None));
    }

    #[test]
    fn a_transmitter_writes_only_when_the_input_strength_changes() {
        assert_eq!(transmitter_update(-1, 15, 2), (15, Some((2, 15))));
        assert_eq!(transmitter_update(15, 15, 2), (15, None));
        assert_eq!(transmitter_update(15, 0, 2), (0, Some((2, 0))));
        assert_eq!(transmitter_update(0, 0, 2), (0, None));
    }

    #[test]
    fn a_receiver_on_an_unset_or_missing_channel_stays_dark() {
        assert_eq!(receiver_output(CHANNEL_UNSET, Some(15), false), 0);
        assert_eq!(receiver_output(2, None, false), 0);
        assert_eq!(receiver_output(2, None, true), 0);
    }

    #[test]
    fn a_digital_receiver_emits_full_strength_for_any_signal() {
        assert_eq!(receiver_output(1, Some(1), false), MAX_SIGNAL);
        assert_eq!(receiver_output(1, Some(15), false), MAX_SIGNAL);
        assert_eq!(receiver_output(1, Some(0), false), 0);
    }

    #[test]
    fn an_analog_receiver_preserves_the_exact_strength() {
        assert_eq!(receiver_output(1, Some(7), true), 7);
        assert_eq!(receiver_output(1, Some(15), true), MAX_SIGNAL);
        assert_eq!(receiver_output(1, Some(0), true), 0);
    }

    // ---- wire (slice 19) ----

    #[test]
    fn a_wire_emits_only_on_its_input_side() {
        assert_eq!(wire_output(11, "north", "north"), 11);
        assert_eq!(wire_output(11, "south", "north"), 0);
        assert_eq!(wire_output(11, "east", "north"), 0);
        assert_eq!(wire_output(0, "north", "north"), 0);
    }

    #[test]
    fn a_wire_clamps_the_strength_it_emits() {
        assert_eq!(wire_output(20, "west", "west"), MAX_SIGNAL);
        assert_eq!(wire_output(-3, "west", "west"), 0);
    }

    #[test]
    fn a_wire_reads_the_neighbour_on_its_input_side() {
        assert_eq!(wire_source([200, 101, 0], "north"), Some([200, 101, -1]));
        assert_eq!(wire_source([200, 101, 0], "east"), Some([201, 101, 0]));
        assert_eq!(wire_source([200, 101, 0], "up"), None);
    }

    #[test]
    fn a_wire_propagates_to_the_side_opposite_its_input() {
        assert_eq!(wire_forward([200, 101, 0], "north"), Some([200, 101, 1]));
        assert_eq!(wire_forward([200, 101, 0], "south"), Some([200, 101, -1]));
        assert_eq!(wire_forward([200, 101, 0], "east"), Some([199, 101, 0]));
        assert_eq!(wire_forward([200, 101, 0], "west"), Some([201, 101, 0]));
        assert_eq!(wire_forward([200, 101, 0], "up"), None);
    }

    #[test]
    fn a_wires_loop_guard_stops_reentrant_propagation() {
        assert!(wire_loop_allows(0));
        assert!(wire_loop_allows(-1));
        assert!(!wire_loop_allows(1));
    }

    // Slice 20: the environmental controller's first (regeneration) module.

    #[test]
    fn an_environmental_volume_is_pi_times_radius_squared_times_height() {
        // 8² × π × 3 = 603.18…, truncated as the artefact's `(int)` cast does.
        assert_eq!(environmental_volume(8, 100, 102), 603);
        // The jar's default bounds: 50² × π × 41 = 322,013.18…, truncated.
        assert_eq!(environmental_volume(50, 30, 70), 322_013);
        assert_eq!(environmental_volume(4, 100, 100), 50);
    }

    #[test]
    fn one_regeneration_module_costs_the_minimum_usage_when_its_volume_is_small() {
        // (int)(0.0015 × 603) = 0 for one module at radius 8, so the min-usage floor wins.
        let total = (REGENERATION_RF_PER_TICK * environmental_volume(8, 100, 102) as f32) as i32;
        assert_eq!(total, 0);
        assert_eq!(
            environmental_rf_needed(total, ENVIRONMENTAL_MOB_MULTIPLIER, 0.0, false),
            ENVIRONMENTAL_MIN_USAGE
        );
    }

    #[test]
    fn environmental_power_scales_with_volume_and_the_mode_multiplier() {
        // At radius 20 the volume is 6283: (int)(0.0015 × 6283) = 9, doubled in MODE_ALL.
        let total = (REGENERATION_RF_PER_TICK * environmental_volume(20, 100, 104) as f32) as i32;
        assert_eq!(total, 9);
        assert_eq!(environmental_rf_needed(total, 2.0, 0.0, false), 18);
        // A fully infused controller divides the cost by four, back to the floor.
        assert_eq!(
            environmental_rf_needed(total, 2.0, 4.0, false),
            ENVIRONMENTAL_MIN_USAGE
        );
        // With no modules upstream returns the raw figure (zero), and the tick deactivates.
        assert_eq!(environmental_rf_needed(total, 2.0, 0.0, true), 18);
        assert_eq!(environmental_rf_needed(0, 2.0, 0.0, true), 0);
    }

    #[test]
    fn the_artefacts_default_environmental_data_is_radius_50_bounds_30_70_blacklist() {
        assert_eq!(environmental_default_radius(), 50);
        assert_eq!(environmental_default_miny(), 30);
        assert_eq!(environmental_default_maxy(), 70);
        assert_eq!(environmental_default_mode(), "blacklist");
    }

    #[test]
    fn the_environmental_area_is_a_horizontal_sphere_inside_a_y_band() {
        let pos = [200, 101, 0];
        assert!(environmental_in_area([207.0, 101.0, 0.0], pos, 8, 100, 102));
        assert!(environmental_in_area([200.0, 102.0, 0.0], pos, 8, 100, 102));
        // x² + z² must be strictly below radius², and y outside the band is refused.
        assert!(!environmental_in_area(
            [208.0, 101.0, 0.0],
            pos,
            8,
            100,
            102
        ));
        assert!(!environmental_in_area([200.0, 99.0, 0.0], pos, 8, 100, 102));
        assert!(!environmental_in_area(
            [205.0, 101.0, 205.0],
            pos,
            8,
            100,
            102
        ));
    }

    #[test]
    fn mode_all_affects_players_and_every_other_entity() {
        assert!(environmental_affected("all", true, false, false, false));
        assert!(environmental_affected("all", false, true, false, false));
        assert!(environmental_affected("all", false, true, true, false));
    }

    #[test]
    fn the_player_list_modes_only_affect_players_and_blacklist_excludes_listed() {
        assert!(environmental_affected(
            "blacklist",
            true,
            false,
            false,
            false
        ));
        assert!(!environmental_affected(
            "blacklist",
            true,
            false,
            false,
            true
        ));
        assert!(!environmental_affected(
            "blacklist",
            false,
            true,
            true,
            false
        ));
        assert!(environmental_affected(
            "whitelist",
            true,
            false,
            false,
            true
        ));
        assert!(!environmental_affected(
            "whitelist",
            true,
            false,
            false,
            false
        ));
    }

    #[test]
    fn the_mob_modes_select_by_entity_kind() {
        assert!(environmental_affected("hostile", false, true, true, false));
        assert!(!environmental_affected(
            "hostile", false, true, false, false
        ));
        assert!(environmental_affected("passive", false, true, false, false));
        assert!(!environmental_affected("passive", false, true, true, false));
        assert!(environmental_affected("mobs", false, true, true, false));
        assert!(environmental_affected("mobs", false, true, false, false));
        assert!(!environmental_affected("mobs", false, false, false, false));
    }

    #[test]
    fn an_unknown_mode_affects_nothing() {
        assert!(!environmental_affected("nonesuch", true, true, true, false));
    }

    #[test]
    fn the_environmental_player_list_is_a_trimmed_deduplicated_set() {
        assert_eq!(environmental_players(""), "");
        assert_eq!(environmental_players("Alice"), "Alice");
        assert_eq!(
            environmental_players(" Bob , Alice,Bob,, Alice "),
            "Alice,Bob"
        );
    }

    #[test]
    fn a_player_is_listed_by_exact_name() {
        assert!(environmental_listed("Alice,Bob", "Bob"));
        assert!(environmental_listed(" Alice , Bob ", "Alice"));
        assert!(!environmental_listed("Alice,Bob", "bob"));
        assert!(!environmental_listed("", "Alice"));
    }

    #[test]
    fn an_absent_players_argument_keeps_the_list_and_a_dash_clears_it() {
        assert_eq!(environmental_players_update("Alice", None), "Alice");
        assert_eq!(environmental_players_update("Alice", Some("-")), "");
        assert_eq!(
            environmental_players_update("Alice", Some("Bob, Bob")),
            "Bob"
        );
    }

    #[test]
    fn the_effect_is_due_on_the_first_active_tick_and_every_maxicks_after() {
        assert_eq!(environmental_due(1), (ENVIRONMENTAL_MAXTICKS, true));
        assert_eq!(environmental_due(180), (179, false));
        assert_eq!(environmental_due(2), (1, false));
        assert_eq!(environmental_due(1).0, ENVIRONMENTAL_MAXTICKS);
    }

    #[test]
    fn the_effect_duration_is_three_module_cadences() {
        assert_eq!(ENVIRONMENTAL_EFFECT_DURATION, 540);
    }

    #[test]
    fn the_regenerationplus_module_carries_amplifier_two_and_its_own_cost() {
        assert_eq!(environmental_module("regeneration"), Some((0, 0.0015)));
        assert_eq!(
            environmental_module("regenerationplus"),
            Some((REGENERATIONPLUS_AMPLIFIER, REGENERATIONPLUS_RF_PER_TICK))
        );
        assert_eq!(REGENERATIONPLUS_AMPLIFIER, 2);
        assert_eq!(REGENERATIONPLUS_RF_PER_TICK, 0.0045);
        assert_eq!(environmental_module("rftoolsutility:not_a_module"), None);
    }

    #[test]
    fn each_module_contributes_its_own_truncated_cost_to_the_total() {
        // Volume 6283 = (int)(20² × π × 5): regeneration 9, regeneration+ 28, summed = 37.
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6_283);
        assert_eq!(environmental_module_total(&["regeneration"], volume), 9);
        assert_eq!(
            environmental_module_total(&["regenerationplus"], volume),
            28
        );
        assert_eq!(
            environmental_module_total(&["regeneration", "regenerationplus"], volume),
            37
        );
        // At radius 8 both truncate to 0 and 2 — the plus module's cost is still its own.
        let small = environmental_volume(8, 100, 102);
        assert_eq!(environmental_module_total(&["regeneration"], small), 0);
        assert_eq!(environmental_module_total(&["regenerationplus"], small), 2);
    }

    #[test]
    fn a_stronger_module_replaces_the_weaker_one_on_the_same_potion() {
        assert_eq!(environmental_strongest_amplifier(&["regeneration"]), 0);
        assert_eq!(environmental_strongest_amplifier(&["regenerationplus"]), 2);
        assert_eq!(
            environmental_strongest_amplifier(&["regeneration", "regenerationplus"]),
            2
        );
        assert_eq!(
            environmental_strongest_amplifier(&["regenerationplus", "regeneration"]),
            2
        );
        assert_eq!(environmental_strongest_amplifier(&[]), 0);
    }

    #[test]
    fn the_haste_module_names_minecraft_haste_at_amplifier_zero_and_its_own_cost() {
        assert_eq!(environmental_module("haste"), Some((0, 0.001)));
        assert_eq!(
            environmental_module_potion("haste"),
            Some("minecraft:haste")
        );
        assert_eq!(
            environmental_module_potion("regeneration"),
            Some("minecraft:regeneration")
        );
        assert_eq!(
            environmental_module_potion("regenerationplus"),
            Some("minecraft:regeneration")
        );
        assert_eq!(environmental_module_potion("not_a_module"), None);
    }

    #[test]
    fn three_distinct_id_modules_each_pay_their_own_truncated_cost() {
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6283);
        assert_eq!(environmental_module_total(&["regeneration"], volume), 9);
        assert_eq!(
            environmental_module_total(&["regenerationplus"], volume),
            28
        );
        assert_eq!(environmental_module_total(&["haste"], volume), 6);
        assert_eq!(
            environmental_module_total(&["regeneration", "regenerationplus", "haste"], volume),
            43
        );
    }

    #[test]
    fn distinct_potions_keep_their_own_amplifiers_in_slot_order() {
        assert_eq!(
            environmental_effects(&["regeneration", "regenerationplus", "haste"]),
            vec![("minecraft:regeneration", 2), ("minecraft:haste", 0)]
        );
        assert_eq!(
            environmental_effects(&["haste", "regenerationplus", "regeneration"]),
            vec![("minecraft:haste", 0), ("minecraft:regeneration", 2)]
        );
        assert_eq!(
            environmental_effects(&["regeneration", "haste", "regenerationplus"]),
            vec![("minecraft:regeneration", 2), ("minecraft:haste", 0)]
        );
        assert_eq!(environmental_effects(&[]), Vec::new());
    }

    // Slice 23: the fourth, distinct-id potion module. The artefact's
    // createSpeedModule() = PotionEffectModule.create("speed", 0, BUFF_SPEED,
    // SPEED_RFPERTICK.get()) with speedRFPerTick = 0.001 (f799314).
    #[test]
    fn the_speed_module_names_minecraft_speed_at_amplifier_zero_and_its_own_cost() {
        assert_eq!(environmental_module("speed"), Some((0, 0.001)));
        assert_eq!(
            environmental_module_potion("speed"),
            Some("minecraft:speed")
        );
    }

    #[test]
    fn four_distinct_id_modules_each_pay_their_own_truncated_cost() {
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6283);
        assert_eq!(environmental_module_total(&["speed"], volume), 6);
        assert_eq!(
            environmental_module_total(
                &["regeneration", "regenerationplus", "haste", "speed"],
                volume
            ),
            49
        );
        // MODE_ALL doubles it: 49 x 2 = 98 FE/tick, a 12 rise from 86 (slice 22's three).
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(
                    &["regeneration", "regenerationplus", "haste", "speed"],
                    volume
                ),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            98
        );
    }

    #[test]
    fn speed_is_a_third_distinct_potion_in_slot_order() {
        assert_eq!(
            environmental_effects(&["regeneration", "regenerationplus", "haste", "speed"]),
            vec![
                ("minecraft:regeneration", 2),
                ("minecraft:haste", 0),
                ("minecraft:speed", 0),
            ]
        );
    }

    // Slice 24: the fifth, distinct-id potion module. The artefact's
    // createNightvisionModule() = PotionEffectModule.create("night_vision", 0,
    // BUFF_NIGHTVISION, NIGHTVISION_RFPERTICK.get()) with nightvisionRFPerTick = 0.001
    // (f799314, EnvironmentalControllerItem.java:117 / EnvironmentalConfiguration.java).
    #[test]
    fn the_nightvision_module_names_minecraft_night_vision_at_amplifier_zero_and_its_own_cost() {
        assert_eq!(environmental_module("nightvision"), Some((0, 0.001)));
        assert_eq!(
            environmental_module_potion("nightvision"),
            Some("minecraft:night_vision")
        );
    }

    #[test]
    fn five_modules_each_pay_their_own_truncated_cost() {
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6283);
        assert_eq!(environmental_module_total(&["nightvision"], volume), 6);
        // 9 (regen) + 28 (regen+) + 6 (haste) + 6 (speed) + 6 (night vision) = 55.
        assert_eq!(
            environmental_module_total(
                &[
                    "regeneration",
                    "regenerationplus",
                    "haste",
                    "speed",
                    "nightvision",
                ],
                volume
            ),
            55
        );
        // MODE_ALL doubles it: 55 x 2 = 110 FE/tick, a 12 rise from slice 23's 98.
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(
                    &[
                        "regeneration",
                        "regenerationplus",
                        "haste",
                        "speed",
                        "nightvision",
                    ],
                    volume
                ),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            110
        );
    }

    #[test]
    fn night_vision_is_a_fourth_distinct_potion_in_slot_order() {
        assert_eq!(
            environmental_effects(&[
                "regeneration",
                "regenerationplus",
                "haste",
                "speed",
                "nightvision",
            ]),
            vec![
                ("minecraft:regeneration", 2),
                ("minecraft:haste", 0),
                ("minecraft:speed", 0),
                ("minecraft:night_vision", 0),
            ]
        );
    }

    // Slice 25: the sixth, distinct-id potion module. The artefact's
    // createLuckModule() = PotionEffectModule.create("luck", 0, BUFF_LUCK,
    // LUCK_RFPERTICK.get()) with luckRFPerTick = 0.002 (f799314,
    // EnvironmentalControllerItem.java:111 / EnvironmentalConfiguration.java:107).
    #[test]
    fn the_luck_module_names_minecraft_luck_at_amplifier_zero_and_its_own_cost() {
        assert_eq!(environmental_module("luck"), Some((0, 0.002)));
        assert_eq!(environmental_module_potion("luck"), Some("minecraft:luck"));
    }

    #[test]
    fn six_modules_each_pay_their_own_truncated_cost() {
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6283);
        assert_eq!(environmental_module_total(&["luck"], volume), 12);
        // 9 (regen) + 28 (regen+) + 6 (haste) + 6 (speed) + 6 (night vision) +
        // 12 (luck) = 67.
        let six = [
            "regeneration",
            "regenerationplus",
            "haste",
            "speed",
            "nightvision",
            "luck",
        ];
        assert_eq!(environmental_module_total(&six, volume), 67);
        // MODE_ALL doubles it: 67 x 2 = 134 FE/tick, a 24 rise from slice 24's 110.
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&six, volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            134
        );
    }

    #[test]
    fn luck_is_a_fifth_distinct_potion_in_slot_order() {
        assert_eq!(
            environmental_effects(&[
                "regeneration",
                "regenerationplus",
                "haste",
                "speed",
                "nightvision",
                "luck",
            ]),
            vec![
                ("minecraft:regeneration", 2),
                ("minecraft:haste", 0),
                ("minecraft:speed", 0),
                ("minecraft:night_vision", 0),
                ("minecraft:luck", 0),
            ]
        );
    }

    // Slice 26: the seventh, distinct-id potion module. The artefact's
    // createWaterbreathingModule() = PotionEffectModule.create("water_breathing", 0,
    // BUFF_WATERBREATHING, WATERBREATHING_RFPERTICK.get()); the config key is spelled
    // "watherBreathingRFPerTick" with default 0.001 (f799314,
    // EnvironmentalControllerItem.java:185 / EnvironmentalConfiguration.java:102).
    #[test]
    fn the_waterbreathing_module_names_minecraft_water_breathing_at_amplifier_zero_and_its_own_cost()
     {
        assert_eq!(environmental_module("waterbreathing"), Some((0, 0.001)));
        assert_eq!(
            environmental_module_potion("waterbreathing"),
            Some("minecraft:water_breathing")
        );
    }

    #[test]
    fn seven_modules_each_pay_their_own_truncated_cost() {
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6283);
        assert_eq!(environmental_module_total(&["waterbreathing"], volume), 6);
        // 9 (regen) + 28 (regen+) + 6 (haste) + 6 (speed) + 6 (night vision) +
        // 12 (luck) + 6 (water breathing) = 73.
        let seven = [
            "regeneration",
            "regenerationplus",
            "haste",
            "speed",
            "nightvision",
            "luck",
            "waterbreathing",
        ];
        assert_eq!(environmental_module_total(&seven, volume), 73);
        // MODE_ALL doubles it: 73 x 2 = 146 FE/tick, a 12 rise from slice 25's 134.
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&seven, volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            146
        );
    }

    #[test]
    fn waterbreathing_is_a_sixth_distinct_potion_in_slot_order() {
        assert_eq!(
            environmental_effects(&[
                "regeneration",
                "regenerationplus",
                "haste",
                "speed",
                "nightvision",
                "luck",
                "waterbreathing",
            ]),
            vec![
                ("minecraft:regeneration", 2),
                ("minecraft:haste", 0),
                ("minecraft:speed", 0),
                ("minecraft:night_vision", 0),
                ("minecraft:luck", 0),
                ("minecraft:water_breathing", 0),
            ]
        );
    }

    // Slice 27: `createPoisonModule()` at f799314 is
    //   PotionEffectModule.create("poison", 1, BUFF_POISON, POISON_RFPERTICK.get(),
    //                             () -> poisonAvailable.get())
    // with `poisonRFPerTick` default 0.02 (EnvironmentalConfiguration.java:124-126).
    #[test]
    fn the_poison_module_names_minecraft_poison_at_amplifier_one_and_its_own_cost() {
        assert_eq!(environmental_module("poison"), Some((1, 0.02)));
        assert_eq!(
            environmental_module_potion("poison"),
            Some("minecraft:poison")
        );
    }

    #[test]
    fn eight_modules_poison_pays_its_own_truncated_cost() {
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6283);
        // (int)(0.02 x 6283) = 125, then MODE_ALL doubles it to 250.
        assert_eq!(environmental_module_total(&["poison"], volume), 125);
        let eight = [
            "regeneration",
            "regenerationplus",
            "haste",
            "speed",
            "nightvision",
            "luck",
            "waterbreathing",
            "poison",
        ];
        // 9 + 28 + 6 + 6 + 6 + 12 + 6 + 125 = 198, doubled = 396 (a 250 rise from 146).
        // This is the pure truncation rule over eight modules; the artefact's
        // EnvironmentalControllerTileEntity.ENV_MODULES is 7, so the game leg installs
        // poison in place of the weaker regeneration module (amplifier 0, 9 FE/tick) and
        // keeps regeneration+ at amplifier 2. The achievable seven-slot sum is
        // 28 + 6 + 6 + 6 + 12 + 6 + 125 = 189, doubled = 378.
        assert_eq!(environmental_module_total(&eight, volume), 198);
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&eight, volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            396
        );
        let seven_with_poison = [
            "regenerationplus",
            "haste",
            "speed",
            "nightvision",
            "luck",
            "waterbreathing",
            "poison",
        ];
        assert_eq!(environmental_module_total(&seven_with_poison, volume), 189);
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&seven_with_poison, volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            378
        );
    }

    #[test]
    fn poison_is_a_seventh_distinct_potion_in_slot_order() {
        assert_eq!(
            environmental_effects(&[
                "regeneration",
                "regenerationplus",
                "haste",
                "speed",
                "nightvision",
                "luck",
                "waterbreathing",
                "poison",
            ]),
            vec![
                ("minecraft:regeneration", 2),
                ("minecraft:haste", 0),
                ("minecraft:speed", 0),
                ("minecraft:night_vision", 0),
                ("minecraft:luck", 0),
                ("minecraft:water_breathing", 0),
                ("minecraft:poison", 1),
            ]
        );
    }

    // Slice 28: `createGlowingModule()` at f799314 is
    //   PotionEffectModule.create("glowing", 0, BUFF_GLOWING, GLOWING_RFPERTICK.get())
    // with `glowingRFPerTick` default 0.001 (EnvironmentalConfiguration.java) and NO
    // availability flag. The artefact has no strength module: do not invent one.
    #[test]
    fn the_glowing_module_names_minecraft_glowing_at_amplifier_zero_and_its_own_cost() {
        assert_eq!(environmental_module("glowing"), Some((0, 0.001)));
        assert_eq!(
            environmental_module_potion("glowing"),
            Some("minecraft:glowing")
        );
    }

    #[test]
    fn glowing_pays_its_own_truncated_cost_and_the_installable_seven_slot_rate() {
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6283);
        // (int)(0.001 x 6283) = 6; this is the module's own truncated contribution.
        assert_eq!(environmental_module_total(&["glowing"], volume), 6);
        let nine = [
            "regeneration",
            "regenerationplus",
            "haste",
            "speed",
            "nightvision",
            "luck",
            "waterbreathing",
            "poison",
            "glowing",
        ];
        // 9 + 28 + 6 + 6 + 6 + 12 + 6 + 125 + 6 = 204, doubled = 408. Valid pure
        // arithmetic, but ENV_MODULES is 7 so this is not an installable state.
        assert_eq!(environmental_module_total(&nine, volume), 204);
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&nine, volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            408
        );
        // The installable seven-slot set with glowing replacing poison:
        // 28 + 6 + 6 + 6 + 12 + 6 + 6 = 70, doubled = 140.
        let seven_with_glowing = [
            "regenerationplus",
            "haste",
            "speed",
            "nightvision",
            "luck",
            "waterbreathing",
            "glowing",
        ];
        assert_eq!(environmental_module_total(&seven_with_glowing, volume), 70);
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&seven_with_glowing, volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            140
        );
    }

    // Slice 29: `createBlindnessModule()` at f799314 is
    //   PotionEffectModule.create("blindness", 0, BLINDNESS_RFPERTICK.get())
    // with `blindnessRFPerTick` default 0.01 (EnvironmentalConfiguration.java) and an
    // availability flag. `minecraft:blindness` is fx(14, "blindness", 2039587, H) at this pin:
    // registered, distinct, and non-instant, so it persists in the player's `effects=`.
    #[test]
    fn the_blindness_module_names_minecraft_blindness_at_amplifier_zero_and_its_own_cost() {
        assert_eq!(environmental_module("blindness"), Some((0, 0.01)));
        assert_eq!(
            environmental_module_potion("blindness"),
            Some("minecraft:blindness")
        );
    }

    #[test]
    fn blindness_pays_its_own_truncated_cost_and_the_installable_seven_slot_rate() {
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6283);
        // (int)(0.01 x 6283) = 62; this is the module's own truncated contribution.
        assert_eq!(environmental_module_total(&["blindness"], volume), 62);
        // The installable seven-slot set with blindness replacing poison:
        // 28 + 6 + 6 + 6 + 12 + 6 + 62 = 126, doubled = 252.
        let seven_with_blindness = [
            "regenerationplus",
            "haste",
            "speed",
            "nightvision",
            "luck",
            "waterbreathing",
            "blindness",
        ];
        assert_eq!(
            environmental_module_total(&seven_with_blindness, volume),
            126
        );
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&seven_with_blindness, volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            252
        );
    }

    #[test]
    fn blindness_is_a_ninth_distinct_potion_in_slot_order() {
        assert_eq!(
            environmental_effects(&[
                "blindness",
                "regenerationplus",
                "haste",
                "speed",
                "nightvision",
                "luck",
                "waterbreathing",
                "poison",
            ]),
            vec![
                ("minecraft:blindness", 0),
                ("minecraft:regeneration", 2),
                ("minecraft:haste", 0),
                ("minecraft:speed", 0),
                ("minecraft:night_vision", 0),
                ("minecraft:luck", 0),
                ("minecraft:water_breathing", 0),
                ("minecraft:poison", 1),
            ]
        );
    }

    // Slice 30: `createSaturationModule()` at f799314 is
    //   PotionEffectModule.create("saturation", 0, SATURATION_RFPERTICK.get())
    // with `saturationRFPerTick` default 0.001 (EnvironmentalConfiguration.java) and no
    // availability flag. `minecraft:saturation` is fx(22, "saturation", 16262179, B) with
    // `instant = true` at this pin (potions.rs:89-92), but the mod-API add path
    // (`add_player_effect_by`, potions.rs:1439) stores the instance at the module's
    // 540-tick duration, so it persists in the player's `effects=` like the nine earlier ids.
    #[test]
    fn the_saturation_module_names_minecraft_saturation_at_amplifier_zero_and_its_own_cost() {
        assert_eq!(environmental_module("saturation"), Some((0, 0.001)));
        assert_eq!(
            environmental_module_potion("saturation"),
            Some("minecraft:saturation")
        );
    }

    #[test]
    fn saturation_pays_its_own_truncated_cost_and_the_installable_seven_slot_rate() {
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6283);
        // (int)(0.001 x 6283) = 6; this is the module's own truncated contribution.
        assert_eq!(environmental_module_total(&["saturation"], volume), 6);
        // The installable seven-slot set with saturation replacing poison:
        // 28 + 6 + 6 + 6 + 12 + 6 + 6 = 70, doubled = 140.
        let seven_with_saturation = [
            "regenerationplus",
            "haste",
            "speed",
            "nightvision",
            "luck",
            "waterbreathing",
            "saturation",
        ];
        assert_eq!(
            environmental_module_total(&seven_with_saturation, volume),
            70
        );
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&seven_with_saturation, volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            140
        );
    }

    #[test]
    fn saturation_is_a_tenth_distinct_potion_in_slot_order() {
        assert_eq!(
            environmental_effects(&[
                "saturation",
                "regenerationplus",
                "haste",
                "speed",
                "nightvision",
                "luck",
                "waterbreathing",
                "poison",
            ]),
            vec![
                ("minecraft:saturation", 0),
                ("minecraft:regeneration", 2),
                ("minecraft:haste", 0),
                ("minecraft:speed", 0),
                ("minecraft:night_vision", 0),
                ("minecraft:luck", 0),
                ("minecraft:water_breathing", 0),
                ("minecraft:poison", 1),
            ]
        );
    }

    // Slice 31: `createSlownessModule()` at f799314 is
    //   PotionEffectModule.create("slowness", 3, BUFF_SLOWNESS, SLOWNESS_RFPERTICK.get(),
    //                             () -> slownessAvailable.get())
    // with `slownessRFPerTick` default 0.012 (EnvironmentalConfiguration.java:130-135) and an
    // availability flag (default false); the pin has no mod-config surface, so the port bakes
    // the functional state (slowness applies to players), exactly as for poison/blindness.
    // `minecraft:slowness` is fx(1, "slowness", 9154528, H) at this pin (potions.rs:62):
    // registered, distinct, and non-instant, so it persists in the player's `effects=`.
    #[test]
    fn the_slowness_module_names_minecraft_slowness_at_amplifier_three_and_its_own_cost() {
        assert_eq!(environmental_module("slowness"), Some((3, 0.012)));
        assert_eq!(
            environmental_module_potion("slowness"),
            Some("minecraft:slowness")
        );
    }

    #[test]
    fn slowness_pays_its_own_truncated_cost_and_the_installable_seven_slot_rate() {
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6283);
        // (int)(0.012 x 6283) = 75; this is the module's own truncated contribution.
        assert_eq!(environmental_module_total(&["slowness"], volume), 75);
        // The installable seven-slot set with slowness replacing poison:
        // 28 + 6 + 6 + 6 + 12 + 6 + 75 = 139, doubled = 278. (Slice 30's `## Next slice`
        // provisional `145`/`290` double-counted 6; the measured sum here is 139.)
        let seven_with_slowness = [
            "regenerationplus",
            "haste",
            "speed",
            "nightvision",
            "luck",
            "waterbreathing",
            "slowness",
        ];
        assert_eq!(
            environmental_module_total(&seven_with_slowness, volume),
            139
        );
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&seven_with_slowness, volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            278
        );
    }

    #[test]
    fn slowness_is_an_eleventh_distinct_potion_in_slot_order() {
        assert_eq!(
            environmental_effects(&[
                "slowness",
                "regenerationplus",
                "haste",
                "speed",
                "nightvision",
                "luck",
                "waterbreathing",
                "poison",
            ]),
            vec![
                ("minecraft:slowness", 3),
                ("minecraft:regeneration", 2),
                ("minecraft:haste", 0),
                ("minecraft:speed", 0),
                ("minecraft:night_vision", 0),
                ("minecraft:luck", 0),
                ("minecraft:water_breathing", 0),
                ("minecraft:poison", 1),
            ]
        );
    }

    // Slice 32: `createWeaknessModule()` at f799314 is
    //   PotionEffectModule.create("weakness", 1, PlayerBuff.BUFF_WEAKNESS,
    //                             WEAKNESS_RFPERTICK.get(), () -> weaknessAvailable.get())
    // with `weaknessRFPerTick` default 0.01 (EnvironmentalConfiguration.java:118-123) and an
    // availability flag (default false); the pin has no mod-config surface, so the port bakes
    // the functional state (weakness applies to players), exactly as for poison/blindness.
    // `minecraft:weakness` is fx(17, "weakness", 4738376, H) at this pin (potions.rs:84):
    // registered, distinct, and non-instant, so it persists in the player's `effects=`.
    #[test]
    fn the_weakness_module_names_minecraft_weakness_at_amplifier_one_and_its_own_cost() {
        assert_eq!(environmental_module("weakness"), Some((1, 0.01)));
        assert_eq!(
            environmental_module_potion("weakness"),
            Some("minecraft:weakness")
        );
    }

    #[test]
    fn weakness_pays_its_own_truncated_cost_and_the_installable_seven_slot_rate() {
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6283);
        // (int)(0.01 x 6283) = 62; this is the module's own truncated contribution.
        assert_eq!(environmental_module_total(&["weakness"], volume), 62);
        // The installable seven-slot set with weakness replacing poison:
        // 28 + 6 + 6 + 6 + 12 + 6 + 62 = 126, doubled = 252.
        let seven_with_weakness = [
            "regenerationplus",
            "haste",
            "speed",
            "nightvision",
            "luck",
            "waterbreathing",
            "weakness",
        ];
        assert_eq!(
            environmental_module_total(&seven_with_weakness, volume),
            126
        );
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&seven_with_weakness, volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            252
        );
    }

    #[test]
    fn weakness_is_a_twelfth_distinct_potion_in_slot_order() {
        assert_eq!(
            environmental_effects(&[
                "weakness",
                "regenerationplus",
                "haste",
                "speed",
                "nightvision",
                "luck",
                "waterbreathing",
                "poison",
            ]),
            vec![
                ("minecraft:weakness", 1),
                ("minecraft:regeneration", 2),
                ("minecraft:haste", 0),
                ("minecraft:speed", 0),
                ("minecraft:night_vision", 0),
                ("minecraft:luck", 0),
                ("minecraft:water_breathing", 0),
                ("minecraft:poison", 1),
            ]
        );
    }

    // Slice 33: `createHastePlusModule()` at f799314 is
    //   PotionEffectModule.create("haste", 2, PlayerBuff.BUFF_HASTEPLUS,
    //                             HASTEPLUS_RFPERTICK.get())
    // with `hastePlusRFPerTick` default 0.003 (EnvironmentalConfiguration.java:75-77) and no
    // availability flag (the four-argument create, so players are always allowed). It names the
    // same `minecraft:haste` potion as plain haste at amplifier 2 (`fx(2, "haste", 14270531, B)`
    // at this pin, non-instant), so strongest-wins collapses both modules to one haste@2 effect
    // while both still pay their own truncated cost.
    #[test]
    fn the_hasteplus_module_names_minecraft_haste_at_amplifier_two_and_its_own_cost() {
        assert_eq!(environmental_module("hasteplus"), Some((2, 0.003)));
        assert_eq!(
            environmental_module_potion("hasteplus"),
            Some("minecraft:haste")
        );
    }

    #[test]
    fn hasteplus_pays_its_own_truncated_cost_and_the_installable_seven_slot_rate() {
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6283);
        // (int)(0.003 x 6283) = 18; plain haste pays (int)(0.001 x 6283) = 6, and both pay.
        assert_eq!(environmental_module_total(&["hasteplus"], volume), 18);
        assert_eq!(
            environmental_module_total(&["haste", "hasteplus"], volume),
            24
        );
        // The installable seven-slot set with hasteplus replacing poison and plain haste still
        // installed beside it: 18 + 28 + 6 + 6 + 6 + 12 + 6 = 82, doubled = 164.
        let seven_with_hasteplus = [
            "hasteplus",
            "regenerationplus",
            "haste",
            "speed",
            "nightvision",
            "luck",
            "waterbreathing",
        ];
        assert_eq!(
            environmental_module_total(&seven_with_hasteplus, volume),
            82
        );
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&seven_with_hasteplus, volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            164
        );
    }

    #[test]
    fn hasteplus_wins_over_plain_haste_at_every_slot_order() {
        // Strongest-wins: whichever of plain haste / hasteplus sits first, the single collapsed
        // minecraft:haste entry carries amplifier 2.
        assert_eq!(
            environmental_effects(&["hasteplus", "haste", "speed"]),
            vec![("minecraft:haste", 2), ("minecraft:speed", 0)]
        );
        assert_eq!(
            environmental_effects(&["haste", "hasteplus", "speed"]),
            vec![("minecraft:haste", 2), ("minecraft:speed", 0)]
        );
        assert_eq!(
            environmental_effects(&["haste"]),
            vec![("minecraft:haste", 0)]
        );
    }

    // Slice 34: `createSaturationPlusModule()` at f799314 is
    //   PotionEffectModule.create("saturation", 2, PlayerBuff.BUFF_SATURATIONPLUS,
    //                             SATURATIONPLUS_RFPERTICK.get())
    // with `saturationPlusRFPerTick` default 0.003 (EnvironmentalConfiguration.java:93-95) and
    // no availability flag (the four-argument create, so players are always allowed). It names
    // the same `minecraft:saturation` potion as plain saturation at amplifier 2. At this pin
    // saturation is registered instant (`fx(22, "saturation", 16262179, B)`, potions.rs:91),
    // but slice 30 proved the mod-API add path stores the instance at the module's duration,
    // so it persists in `effects=`; strongest-wins collapses both modules to one
    // saturation@2 effect while both still pay their own truncated cost.
    #[test]
    fn the_saturationplus_module_names_minecraft_saturation_at_amplifier_two_and_its_own_cost() {
        assert_eq!(environmental_module("saturationplus"), Some((2, 0.003)));
        assert_eq!(
            environmental_module_potion("saturationplus"),
            Some("minecraft:saturation")
        );
    }

    #[test]
    fn saturationplus_pays_its_own_truncated_cost_and_the_installable_seven_slot_rate() {
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6283);
        // (int)(0.003 x 6283) = 18; plain saturation pays (int)(0.001 x 6283) = 6, and both pay.
        assert_eq!(environmental_module_total(&["saturationplus"], volume), 18);
        assert_eq!(
            environmental_module_total(&["saturation", "saturationplus"], volume),
            24
        );
        // The installable seven-slot set with saturationplus replacing poison and plain
        // saturation still installed beside it: 18 + 28 + 6 + 6 + 6 + 12 + 6 = 82, doubled = 164.
        let seven_with_saturationplus = [
            "saturationplus",
            "regenerationplus",
            "haste",
            "speed",
            "nightvision",
            "luck",
            "saturation",
        ];
        assert_eq!(
            environmental_module_total(&seven_with_saturationplus, volume),
            82
        );
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&seven_with_saturationplus, volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            164
        );
    }

    #[test]
    fn saturationplus_wins_over_plain_saturation_at_every_slot_order() {
        // Strongest-wins: whichever of plain saturation / saturationplus sits first, the single
        // collapsed minecraft:saturation entry carries amplifier 2.
        assert_eq!(
            environmental_effects(&["saturationplus", "saturation", "speed"]),
            vec![("minecraft:saturation", 2), ("minecraft:speed", 0)]
        );
        assert_eq!(
            environmental_effects(&["saturation", "saturationplus", "speed"]),
            vec![("minecraft:saturation", 2), ("minecraft:speed", 0)]
        );
        assert_eq!(
            environmental_effects(&["saturation"]),
            vec![("minecraft:saturation", 0)]
        );
    }

    // Slice 35: `createSpeedPlusModule()` at f799314 is
    //   PotionEffectModule.create("speed", 2, PlayerBuff.BUFF_SPEEDPLUS,
    //                             SPEEDPLUS_RFPERTICK.get())
    // with `speedPlusRFPerTick` default 0.003 (EnvironmentalConfiguration.java:99-101) and no
    // availability flag (the four-argument create, so players are always allowed). It names the
    // same `minecraft:speed` potion as plain speed at amplifier 2. At this pin speed is
    // registered non-instant (`fx(0, "speed", 3402751, B)`, potions.rs:61), so strongest-wins
    // collapses both modules to one speed@2 effect while both still pay their own truncated cost.
    #[test]
    fn the_speedplus_module_names_minecraft_speed_at_amplifier_two_and_its_own_cost() {
        assert_eq!(environmental_module("speedplus"), Some((2, 0.003)));
        assert_eq!(
            environmental_module_potion("speedplus"),
            Some("minecraft:speed")
        );
    }

    #[test]
    fn speedplus_pays_its_own_truncated_cost_and_the_installable_seven_slot_rate() {
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6283);
        // (int)(0.003 x 6283) = 18; plain speed pays (int)(0.001 x 6283) = 6, and both pay.
        assert_eq!(environmental_module_total(&["speedplus"], volume), 18);
        assert_eq!(
            environmental_module_total(&["speed", "speedplus"], volume),
            24
        );
        // The installable seven-slot set with speedplus replacing poison and plain speed still
        // installed beside it: 18 + 28 + 6 + 6 + 6 + 12 + 6 = 82, doubled = 164.
        let seven_with_speedplus = [
            "speedplus",
            "regenerationplus",
            "haste",
            "speed",
            "nightvision",
            "luck",
            "waterbreathing",
        ];
        assert_eq!(
            environmental_module_total(&seven_with_speedplus, volume),
            82
        );
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&seven_with_speedplus, volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            164
        );
    }

    #[test]
    fn speedplus_wins_over_plain_speed_at_every_slot_order() {
        // Strongest-wins: whichever of plain speed / speedplus sits first, the single collapsed
        // minecraft:speed entry carries amplifier 2.
        assert_eq!(
            environmental_effects(&["speedplus", "speed", "haste"]),
            vec![("minecraft:speed", 2), ("minecraft:haste", 0)]
        );
        assert_eq!(
            environmental_effects(&["speed", "speedplus", "haste"]),
            vec![("minecraft:speed", 2), ("minecraft:haste", 0)]
        );
        assert_eq!(
            environmental_effects(&["speed"]),
            vec![("minecraft:speed", 0)]
        );
    }

    // Slice 36: featherfalling is a BuffEModule, not a potion effect. Its row carries the
    // artefact's 0.001 FE/tick/volume (EnvironmentalConfiguration.java:60-62, no
    // availability flag on createFeatherfallingModule) and names NO potion, so
    // environmental_effects never applies one for it; its effect is the halved fall
    // multiplier in ForgeEventHandlers.onLivingFall (lines 201-203), players only.
    #[test]
    fn the_featherfalling_module_pays_its_cost_and_names_no_potion() {
        assert_eq!(FEATHERFALLING_RF_PER_TICK, 0.001);
        assert_eq!(
            environmental_module("featherfalling"),
            Some((0, FEATHERFALLING_RF_PER_TICK))
        );
        assert_eq!(environmental_module_potion("featherfalling"), None);
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6283);
        assert_eq!(
            environmental_module_total(&["featherfalling"], volume),
            6,
            "(int)(0.001 x 6283) = 6"
        );
        // The installable seven-slot set with featherfalling replacing poison:
        // 6 + 28 + 6 + 6 + 6 + 12 + 6 = 70, doubled = 140.
        let seven = [
            "featherfalling",
            "regenerationplus",
            "haste",
            "speed",
            "nightvision",
            "luck",
            "waterbreathing",
        ];
        assert_eq!(environmental_module_total(&seven, volume), 70);
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&seven, volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            140
        );
    }

    #[test]
    fn featherfalling_halves_a_buffed_players_fall_multiplier_only() {
        assert_eq!(
            featherfalling_multiplier("minecraft:player", true, 1.0),
            0.5
        );
        assert_eq!(
            featherfalling_multiplier("minecraft:player", true, 0.8),
            0.4
        );
        assert_eq!(
            featherfalling_multiplier("minecraft:player", false, 1.0),
            1.0
        );
        assert_eq!(
            featherfalling_multiplier("minecraft:zombie", true, 1.0),
            1.0,
            "BuffEModule applies to players only (apply() returns false otherwise)"
        );
    }

    // Slice 37: featherfallingplus is a BuffEModule, not a potion effect. Its row carries
    // the artefact's 0.003 FE/tick/volume (EnvironmentalConfiguration.java:63-65, no
    // availability flag on createFeatherfallingPlusModule) and names NO potion.
    #[test]
    fn the_featherfallingplus_module_pays_its_cost_and_names_no_potion() {
        assert_eq!(FEATHERFALLINGPLUS_RF_PER_TICK, 0.003);
        assert_eq!(
            environmental_module("featherfallingplus"),
            Some((0, FEATHERFALLINGPLUS_RF_PER_TICK))
        );
        assert_eq!(environmental_module_potion("featherfallingplus"), None);
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6283);
        assert_eq!(
            environmental_module_total(&["featherfallingplus"], volume),
            18,
            "(int)(0.003 x 6283) = 18"
        );
        // The installable seven-slot set with featherfallingplus replacing poison:
        // 18 + 28 + 6 + 6 + 6 + 12 + 6 = 82, doubled = 164; alone 18 x 2 = 36.
        let seven = [
            "featherfallingplus",
            "regenerationplus",
            "haste",
            "speed",
            "nightvision",
            "luck",
            "waterbreathing",
        ];
        assert_eq!(environmental_module_total(&seven, volume), 82);
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&seven, volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            164
        );
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&["featherfallingplus"], volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            36
        );
    }

    #[test]
    fn featherfallingplus_cancels_a_buffed_players_fall_only() {
        // Cancel dominates: upstream's two independent `if`s halve first, then
        // `setCanceled(true)` — both buffs carried means a cancelled fall.
        assert!(featherfalling_fall("minecraft:player", false, true, 1.0).1);
        assert_eq!(
            featherfalling_fall("minecraft:player", true, true, 1.0),
            (0.5, true),
            "plain halves, plus cancels: the cancel dominates"
        );
        assert_eq!(
            featherfalling_fall("minecraft:player", true, false, 1.0),
            (0.5, false)
        );
        assert_eq!(
            featherfalling_fall("minecraft:player", false, false, 1.0),
            (1.0, false)
        );
        assert_eq!(
            featherfalling_fall("minecraft:zombie", true, true, 1.0),
            (1.0, false),
            "the handler casts to Player; BuffEModule applies to players only"
        );
    }

    #[test]
    fn featherfallingplus_adds_no_potion_effect() {
        assert_eq!(
            environmental_effects(&["featherfallingplus", "haste"]),
            vec![("minecraft:haste", 0)]
        );
        assert_eq!(
            environmental_effects(&["featherfallingplus"]),
            Vec::<(&str, i32)>::new()
        );
    }

    // Slice 38: flight is a BuffEModule, not a potion effect. Its row carries
    // the artefact's 0.004 FE/tick/volume (EnvironmentalConfiguration.java:66-68,
    // no availability flag on createFlightModule, EnvironmentalControllerItem.java:87-92)
    // and names NO potion; its effect is abilities.mayfly=true while BUFF_FLIGHT
    // is carried (BuffProperties.java:103-118), players only.
    #[test]
    fn the_flight_module_pays_its_cost_and_names_no_potion() {
        assert_eq!(FLIGHT_RF_PER_TICK, 0.004);
        assert_eq!(
            environmental_module("flight"),
            Some((0, FLIGHT_RF_PER_TICK))
        );
        assert_eq!(environmental_module_potion("flight"), None);
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6283);
        assert_eq!(
            environmental_module_total(&["flight"], volume),
            25,
            "(int)(0.004 x 6283) = 25"
        );
        // The installable seven-slot set with flight replacing poison:
        // 25 + 28 + 6 + 6 + 6 + 12 + 6 = 89, doubled = 178; alone 25 x 2 = 50.
        let seven = [
            "flight",
            "regenerationplus",
            "haste",
            "speed",
            "nightvision",
            "luck",
            "waterbreathing",
        ];
        assert_eq!(environmental_module_total(&seven, volume), 89);
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&seven, volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            178
        );
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&["flight"], volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            50
        );
    }

    #[test]
    fn flight_grants_may_fly_to_a_buffed_player_only_and_restores_on_expiry() {
        assert!(flight_granted_may_fly("minecraft:player", true));
        assert!(!flight_granted_may_fly("minecraft:player", false));
        assert!(
            !flight_granted_may_fly("minecraft:zombie", true),
            "BuffEModule applies to players only (apply() returns false otherwise)"
        );
        // Expiry restore: the saved value wins, except creative always may fly.
        assert!(!flight_restored_may_fly(false, false));
        assert!(flight_restored_may_fly(true, false));
        assert!(flight_restored_may_fly(false, true));
        assert!(flight_restored_may_fly(true, true));
    }

    #[test]
    fn flight_adds_no_potion_effect() {
        assert_eq!(
            environmental_effects(&["flight", "haste"]),
            vec![("minecraft:haste", 0)]
        );
        assert_eq!(
            environmental_effects(&["flight"]),
            Vec::<(&str, i32)>::new()
        );
    }

    // Slice 39: noteleport is a BuffEModule, not a potion effect. Its row carries the
    // artefact's 0.002 FE/tick/volume (EnvironmentalConfiguration.java:108-110, no
    // availability flag on createNoteleportModule, EnvironmentalControllerItem.java:123-126)
    // and names NO potion; its veto is the marked-area rule below.
    #[test]
    fn the_noteleport_module_pays_its_cost_and_names_no_potion() {
        assert_eq!(NOTELEPORT_RF_PER_TICK, 0.002);
        assert_eq!(
            environmental_module("noteleport"),
            Some((0, NOTELEPORT_RF_PER_TICK))
        );
        assert_eq!(environmental_module_potion("noteleport"), None);
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6283);
        assert_eq!(
            environmental_module_total(&["noteleport"], volume),
            12,
            "(int)(0.002 x 6283) = 12"
        );
        // The installable seven-slot set with noteleport replacing poison:
        // 12 + 28 + 6 + 6 + 6 + 12 + 6 = 76, doubled = 152; alone 12 x 2 = 24.
        // (Slice 38's provisional "82/164" was a mis-add of this row; the recomputed
        // 76/152 is what the game below is judged against.)
        let seven = [
            "noteleport",
            "regenerationplus",
            "haste",
            "speed",
            "nightvision",
            "luck",
            "waterbreathing",
        ];
        assert_eq!(environmental_module_total(&seven, volume), 76);
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&seven, volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            152
        );
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&["noteleport"], volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            24
        );
    }

    #[test]
    fn noteleport_vetoes_a_teleport_from_or_into_a_marked_area_only_for_affected_entities() {
        let area = NoTeleportArea {
            pos: [200, 101, 0],
            radius: 20,
            miny: 100,
            maxy: 104,
            mode: "all".to_owned(),
            players: Vec::new(),
        };
        let inside = [202.5, 101.0, 0.5];
        let far_inside = [245.5, 101.0, 0.5];
        let outside = [230.5, 101.0, 0.5];
        // Source inside: vetoed although the pearl lands outside; target inside: vetoed
        // although the source is outside (checkTeleport's two checks, in that order).
        assert!(noteleport_vetoed(
            std::slice::from_ref(&area),
            inside,
            far_inside,
            true,
            false,
            false,
            Some("Steve")
        ));
        assert!(noteleport_vetoed(
            std::slice::from_ref(&area),
            outside,
            inside,
            true,
            false,
            false,
            Some("Steve")
        ));
        assert!(!noteleport_vetoed(
            std::slice::from_ref(&area),
            outside,
            far_inside,
            true,
            false,
            false,
            Some("Steve")
        ));
        assert!(!noteleport_vetoed(
            &[],
            inside,
            far_inside,
            true,
            false,
            false,
            Some("Steve")
        ));
        // The y band is inclusive at both ends on the truncated block y.
        assert!(noteleport_area_contains(&area, [202.5, 104.9, 0.5]));
        assert!(!noteleport_area_contains(&area, [202.5, 105.0, 0.5]));
        assert!(!noteleport_area_contains(&area, [202.5, 99.9, 0.5]));
        // Strict horizontal bound: exactly radius away is outside (`sqdist < sqradius`).
        assert!(!noteleport_area_contains(&area, [220.0, 101.0, 0.0]));
        assert!(noteleport_area_contains(&area, [219.9, 101.0, 0.0]));
        // Truncation toward zero, as the handler's (int) casts: -0.9 lands in block 0.
        let origin = NoTeleportArea {
            pos: [0, 101, 0],
            radius: 20,
            miny: 100,
            maxy: 104,
            mode: "all".to_owned(),
            players: Vec::new(),
        };
        assert!(noteleport_area_contains(&origin, [-0.9, 101.0, 0.0]));
        assert!(!noteleport_area_contains(&origin, [-20.5, 101.0, 0.0]));
        // Affected only: a hostile-mode area does not veto a player, but does an enderman;
        // a whitelist-mode area vetoes only a listed player.
        let hostile = NoTeleportArea {
            mode: "hostile".to_owned(),
            ..area.clone()
        };
        assert!(!noteleport_vetoed(
            std::slice::from_ref(&hostile),
            inside,
            far_inside,
            true,
            false,
            false,
            Some("Steve")
        ));
        assert!(noteleport_vetoed(
            &[hostile],
            inside,
            far_inside,
            false,
            true,
            true,
            None
        ));
        let whitelist = NoTeleportArea {
            mode: "whitelist".to_owned(),
            players: vec!["Steve".to_owned()],
            ..area
        };
        assert!(noteleport_vetoed(
            std::slice::from_ref(&whitelist),
            inside,
            far_inside,
            true,
            false,
            false,
            Some("Steve")
        ));
        assert!(!noteleport_vetoed(
            &[whitelist],
            inside,
            far_inside,
            true,
            false,
            false,
            Some("Alex")
        ));
    }

    #[test]
    fn noteleport_adds_no_potion_effect() {
        assert_eq!(
            environmental_effects(&["noteleport", "haste"]),
            vec![("minecraft:haste", 0)]
        );
        assert_eq!(
            environmental_effects(&["noteleport"]),
            Vec::<(&str, i32)>::new()
        );
    }

    // Slice 40: peaceful is the last BuffEModule. Its declared rate is the
    // peaceful 0.001 (EnvironmentalConfiguration.java:81-83, passed by
    // createPeacefulModule, EnvironmentalControllerItem.java:128-130); upstream's
    // PeacefulEModule.getRfPerTick returns the regeneration rate instead
    // (PeacefulEModule.java:19) — the defect this port fixes, not adopts.
    #[test]
    fn the_peaceful_module_pays_its_declared_cost_and_names_no_potion() {
        assert_eq!(PEACEFUL_RF_PER_TICK, 0.001);
        assert_eq!(
            environmental_module("peaceful"),
            Some((0, PEACEFUL_RF_PER_TICK))
        );
        assert_eq!(environmental_module_potion("peaceful"), None);
        let volume = environmental_volume(20, 100, 104);
        assert_eq!(volume, 6283);
        assert_eq!(
            environmental_module_total(&["peaceful"], volume),
            6,
            "(int)(0.001 x 6283) = 6, not the defective (int)(0.0015 x 6283) = 9"
        );
        // The installable seven-slot set with peaceful replacing poison:
        // 6 + 28 + 6 + 6 + 6 + 12 + 6 = 70, doubled = 140; alone 6 x 2 = 12.
        let seven = [
            "peaceful",
            "regenerationplus",
            "haste",
            "speed",
            "nightvision",
            "luck",
            "waterbreathing",
        ];
        assert_eq!(environmental_module_total(&seven, volume), 70);
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&seven, volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            140
        );
        assert_eq!(
            environmental_rf_needed(
                environmental_module_total(&["peaceful"], volume),
                ENVIRONMENTAL_MOB_MULTIPLIER,
                0.0,
                false,
            ),
            12
        );
    }

    #[test]
    fn peaceful_refuses_only_enemy_spawns_inside_a_marked_area() {
        let area = NoTeleportArea {
            pos: [200, 101, 0],
            radius: 20,
            miny: 100,
            maxy: 104,
            mode: "all".to_owned(),
            players: Vec::new(),
        };
        let inside = [202, 101, 0];
        let outside = [230, 101, 0];
        // An enemy inside is refused; the same enemy outside stands.
        assert!(peaceful_spawn_refused(
            std::slice::from_ref(&area),
            "minecraft:zombie",
            inside
        ));
        assert!(!peaceful_spawn_refused(
            std::slice::from_ref(&area),
            "minecraft:zombie",
            outside
        ));
        assert!(!peaceful_spawn_refused(&[], "minecraft:zombie", inside));
        // A non-enemy inside is untouched (upstream cancels only `Enemy`).
        assert!(!peaceful_spawn_refused(
            std::slice::from_ref(&area),
            "minecraft:cow",
            inside
        ));
        assert!(peaceful_is_enemy("minecraft:shulker"));
        assert!(peaceful_is_enemy("minecraft:piglin"));
        assert!(!peaceful_is_enemy("minecraft:player"));
        // No affected-entity test: a hostile-mode area still refuses the zombie
        // (isPeaceful consults only the marked area, unlike the teleport veto).
        let hostile = NoTeleportArea {
            mode: "hostile".to_owned(),
            ..area.clone()
        };
        assert!(peaceful_spawn_refused(
            std::slice::from_ref(&hostile),
            "minecraft:zombie",
            inside
        ));
        // The y band is inclusive at both ends; the horizontal bound is strict.
        assert!(peaceful_spawn_refused(
            std::slice::from_ref(&area),
            "minecraft:zombie",
            [202, 104, 0]
        ));
        assert!(!peaceful_spawn_refused(
            std::slice::from_ref(&area),
            "minecraft:zombie",
            [202, 105, 0]
        ));
        assert!(!peaceful_spawn_refused(
            std::slice::from_ref(&area),
            "minecraft:zombie",
            [220, 101, 0]
        ));
        assert!(peaceful_spawn_refused(
            std::slice::from_ref(&area),
            "minecraft:zombie",
            [219, 101, 0]
        ));
    }

    #[test]
    fn peaceful_adds_no_potion_effect() {
        assert_eq!(
            environmental_effects(&["peaceful", "haste"]),
            vec![("minecraft:haste", 0)]
        );
        assert_eq!(
            environmental_effects(&["peaceful"]),
            Vec::<(&str, i32)>::new()
        );
    }

    #[test]
    fn featherfalling_adds_no_potion_effect() {
        assert_eq!(
            environmental_effects(&["featherfalling", "haste"]),
            vec![("minecraft:haste", 0)]
        );
        assert_eq!(
            environmental_effects(&["featherfalling"]),
            Vec::<(&str, i32)>::new()
        );
    }

    #[test]
    fn glowing_is_an_eighth_distinct_potion_in_slot_order() {
        assert_eq!(
            environmental_effects(&[
                "glowing",
                "regenerationplus",
                "haste",
                "speed",
                "nightvision",
                "luck",
                "waterbreathing",
                "poison",
            ]),
            vec![
                ("minecraft:glowing", 0),
                ("minecraft:regeneration", 2),
                ("minecraft:haste", 0),
                ("minecraft:speed", 0),
                ("minecraft:night_vision", 0),
                ("minecraft:luck", 0),
                ("minecraft:water_breathing", 0),
                ("minecraft:poison", 1),
            ]
        );
    }

    #[test]
    fn an_information_item_collects_each_channel_once() {
        let mut data = InformationData::default();
        assert!(data.add_channel(5));
        assert!(
            !data.add_channel(5),
            "the second add is upstream's already-added answer"
        );
        assert!(data.has_channel(5));
        assert_eq!(data.channels.iter().copied().collect::<Vec<_>>(), vec![5]);
        data.add_channel(2);
        assert_eq!(
            data.channels.iter().copied().collect::<Vec<_>>(),
            vec![2, 5],
            "the set is kept sorted"
        );
        data.remove_channel(5);
        assert!(!data.has_channel(5));
    }

    #[test]
    fn a_channel_click_with_an_information_item_reads_the_blocks_channel() {
        let mut info = InformationData::default();
        assert_eq!(
            channel_click(ChannelItemKind::Information, false, 5, CHANNEL_UNSET, &info),
            ChannelClick::InfoAdded(5)
        );
        info.add_channel(5);
        assert_eq!(
            channel_click(ChannelItemKind::Information, false, 5, CHANNEL_UNSET, &info),
            ChannelClick::InfoAlready(5)
        );
        assert_eq!(
            channel_click(
                ChannelItemKind::Information,
                false,
                CHANNEL_UNSET,
                CHANNEL_UNSET,
                &info
            ),
            ChannelClick::InfoNoChannel
        );
    }

    #[test]
    fn a_channel_block_item_moves_the_channel_both_ways() {
        let info = InformationData::default();
        assert_eq!(
            channel_click(
                ChannelItemKind::ChannelBlock,
                false,
                5,
                CHANNEL_UNSET,
                &info
            ),
            ChannelClick::CopyToItem(5),
            "a plain click copies the block's channel to the item"
        );
        assert_eq!(
            channel_click(
                ChannelItemKind::ChannelBlock,
                false,
                CHANNEL_UNSET,
                CHANNEL_UNSET,
                &info
            ),
            ChannelClick::CopyToItem(CHANNEL_UNSET),
            "an unset block asks for an allocation"
        );
        assert_eq!(
            channel_click(ChannelItemKind::ChannelBlock, true, 5, 9, &info),
            ChannelClick::SetBlock(9),
            "a sneaking click sets the block from the item"
        );
        assert_eq!(
            channel_click(ChannelItemKind::ChannelBlock, true, 5, CHANNEL_UNSET, &info),
            ChannelClick::SetBlock(CHANNEL_UNSET),
            "an unset item asks for an allocation"
        );
    }

    #[test]
    fn a_button_module_click_moves_the_channel_both_ways() {
        let info = InformationData::default();
        assert_eq!(
            channel_click(ChannelItemKind::Button, false, 5, CHANNEL_UNSET, &info),
            ChannelClick::CopyToItem(5),
            "a plain click copies the block's channel onto the held module"
        );
        assert_eq!(
            channel_click(
                ChannelItemKind::Button,
                false,
                CHANNEL_UNSET,
                CHANNEL_UNSET,
                &info
            ),
            ChannelClick::CopyToItem(CHANNEL_UNSET),
            "an unset block asks for an allocation written to both"
        );
        assert_eq!(
            channel_click(ChannelItemKind::Button, true, 9, 5, &info),
            ChannelClick::SetBlock(5),
            "a sneaking click sets the block from the module's channel"
        );
        assert_eq!(
            channel_click(ChannelItemKind::Button, true, 9, CHANNEL_UNSET, &info),
            ChannelClick::SetBlock(CHANNEL_UNSET),
            "an unset module asks for an allocation written to the module"
        );
        // The module's own data is the channel carrier: changing the channel
        // keeps its toggle and label (`ButtonScreenModule.withChannel`).
        let module = ScreenModule {
            toggle: true,
            line: "Press".to_owned(),
            ..ScreenModule::button()
        };
        let changed = module.with_channel(5);
        assert_eq!(changed.channel, 5);
        assert!(changed.toggle);
        assert_eq!(changed.line, "Press");
        assert_eq!(changed.kind, ScreenModuleKind::Button);
    }

    #[test]
    fn a_plain_item_is_ignored_by_the_channel_block() {
        assert_eq!(
            channel_click(
                ChannelItemKind::Other,
                false,
                5,
                7,
                &InformationData::default()
            ),
            ChannelClick::Ignored
        );
        assert_eq!(
            channel_click(
                ChannelItemKind::Other,
                true,
                5,
                7,
                &InformationData::default()
            ),
            ChannelClick::Ignored
        );
    }
}

#[cfg(test)]
mod dialing_tests {
    use super::*;

    fn dest(x: i32, z: i32) -> Destination {
        Destination {
            dimension: "minecraft:the_end".to_owned(),
            pos: [x, 101, z],
        }
    }

    #[test]
    fn the_destination_table_numbers_receivers_in_order_and_keeps_last_id() {
        let mut table = DestinationTable::default();
        assert_eq!(table.new_id(&dest(0, 1)), 1);
        assert_eq!(table.new_id(&dest(0, 2)), 2);
        assert_eq!(
            table.new_id(&dest(0, 1)),
            1,
            "a known coordinate keeps its id"
        );
        assert_eq!(table.remove(&dest(0, 2)), Some(2));
        assert_eq!(
            table.new_id(&dest(0, 3)),
            3,
            "lastId is not reused after a removal"
        );
        assert_eq!(table.len(), 2);
    }

    #[test]
    fn the_destination_table_round_trips_through_its_saved_form() {
        let mut table = DestinationTable::default();
        let id = table.new_id(&dest(0, 12));
        let text = table.format();
        assert_eq!(DestinationTable::parse(&text), table);
        assert_eq!(
            DestinationTable::parse(&text).coordinate_for(id),
            Some(&dest(0, 12))
        );
        assert_eq!(
            DestinationTable::parse("lastId\t7\nnot a record\n2\tminecraft:the_end\t1\t2\t3\n"),
            DestinationTable {
                destinations: BTreeMap::from([(
                    2,
                    Destination {
                        dimension: "minecraft:the_end".to_owned(),
                        pos: [1, 2, 3],
                    },
                )]),
                last_id: 7,
            }
        );
    }

    #[test]
    fn a_receiver_registers_once_and_keeps_a_valid_saved_id() {
        let mut table = DestinationTable::default();
        assert_eq!(receiver_registration(&mut table, &dest(0, 12), -1), Some(1));
        assert_eq!(receiver_registration(&mut table, &dest(0, 12), 1), None);
        // A receiver moved (same saved id, another coordinate) takes that id back.
        assert_eq!(receiver_registration(&mut table, &dest(0, 13), 1), Some(1));
        assert_eq!(table.coordinate_for(1), Some(&dest(0, 13)));
    }

    #[test]
    fn the_simple_dialer_dials_only_on_a_rising_edge() {
        assert!(simple_dialer_rising(false, true));
        assert!(
            !simple_dialer_rising(true, true),
            "a held signal dials once"
        );
        assert!(
            !simple_dialer_rising(true, false),
            "the falling edge dials nothing"
        );
        assert!(!simple_dialer_rising(false, false));
    }

    #[test]
    fn a_dial_answer_names_its_bits() {
        assert_eq!(dial_status_text(DIAL_OK), "ok");
        assert_eq!(dial_status_text(DIAL_DIALER_POWER_LOW), "dialer power low");
        assert_eq!(
            dial_status_text(DIAL_INVALID_DESTINATION),
            "invalid destination"
        );
    }

    #[test]
    fn a_receiver_check_names_blocked_before_power() {
        assert_eq!(receiver_status_mask(true, RECEIVER_MIN_RF), DIAL_OK);
        assert_eq!(
            receiver_status_mask(true, RECEIVER_MIN_RF - 1),
            DIAL_RECEIVER_POWER_LOW
        );
        assert_eq!(
            receiver_status_mask(false, RECEIVER_CAPACITY),
            DIAL_RECEIVER_BLOCKED,
            "a blocked beam is reported before the power"
        );
    }

    #[test]
    fn a_check_costs_rf_per_check_only_when_the_buffer_covers_it() {
        assert_eq!(charge_check(RF_PER_CHECK), Some(0));
        assert_eq!(
            charge_check(RF_PER_CHECK - 1),
            None,
            "a short buffer is not charged"
        );
        assert_eq!(
            charge_check(DIALER_CAPACITY),
            Some(DIALER_CAPACITY - RF_PER_CHECK)
        );
    }
}
