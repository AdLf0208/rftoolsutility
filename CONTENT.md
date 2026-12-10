# RFTools Utility slices 1–14 — the carried content

The `assets/` and `data/` at the package root are generated from the pack jars by
[`tools/assemble_content.py`](tools/assemble_content.py); rerun it to rebuild
(they ship inside the SDK package `rftoolsutility.hmod`, beside `src/` and
`horizon-mod.toml`).
Two jars are read:

- `ports/_shared/licence-cache/rftoolsutility-1.21-7.0.13.jar`, SHA-256
  `615642b1…d3ff` — the mod itself (its fill textures, models, recipe, loot
  table, advancement, lang);
- `ports/_shared/licence-cache/rftoolsbase-1.21-6.0.11.jar`, SHA-256
  `5195ba53…4b00` — the three machine base textures the tank's own models name
  (`rftoolsbase:block/base/…`). The port must stand alone (one `.hmod`, no
  second content package), so they are copied into this namespace and the
  models re-pointed. Both jars are MIT and this campaign's own ports.

Nothing is invented: the nine fill textures, the inventory model, the item
model, the recipe, the loot table, the advancement and the lang lines come out
of the RFTools Utility jar, re-spelled only where 26.3 differs.

## Carried from the jar, byte for byte

| File | Why |
|---|---|
| `assets/rftoolsutility/textures/block/tank0.png` … `tank8.png` | the nine fill-level side textures (`TankBakedModel.getSideTexture`) |
| `assets/rftoolsutility/textures/block/machinecrafter1.png` | the crafter tier 1's front face (`CrafterModule`'s `p.frontBasedModel("crafter1", …)`) |
| `assets/rftoolsutility/models/item/crafter1.json` | the crafter tier 1's item model (`parent: block/crafter1`) |
| `assets/rftoolsutility/textures/block/machinecrafter2.png`, `machinecrafter3.png` | the crafter tiers 2 and 3 front faces (`frontBasedModel("crafter2"/"crafter3", …)`) |
| `assets/rftoolsutility/models/item/crafter2.json`, `crafter3.json` | the tier item models (`parent: block/crafter2`/`crafter3`) |
| `data/rftoolsutility/recipe/crafter2.json`, `crafter3.json` | the **inner** `minecraft:crafting_shaped` of the jar's `mcjtylib:copy_components` wrapper: redstone torch / crafting table + the previous tier + crafting table / redstone torch |
| `data/rftoolsutility/advancement/recipes/misc/crafter2.json`, `crafter3.json` | the tiers' recipe unlocks (the previous tier as the criterion) |
| `data/rftoolsutility/loot_table/blocks/crafter2.json`, `crafter3.json` | the tiers' drops |
| `assets/rftoolsutility/models/item/spawner.json` | the spawner's item model (`parent: block/spawner`) |
| `assets/rftoolsutility/textures/block/machinespawner.png` | the spawner's front face (`SpawnerModule`'s `frontBasedModel("spawner", …)`) |
| `data/rftoolsutility/recipe/spawner.json` | redstone/rotten flesh/ender pearl/blaze rod/bone around a machine frame |
| `data/rftoolsutility/advancement/recipes/misc/spawner.json` | the recipe unlock |
| `data/rftoolsutility/loot_table/blocks/spawner.json` | the block's drop |
| `assets/rftoolsutility/models/block/counter_0.json` … `counter_3.json`, `models/item/counter.json`, `textures/block/logic/machinecountertop.png` | the counter's four slab models, item model and front face (`CounterTileEntity.createBlock` on McJtyLib's `STANDARD_IRON`) |
| `data/rftoolsutility/recipe/counter.json`, `advancement/recipes/misc/counter.json`, `loot_table/blocks/counter.json` | clock / machine base / redstone torch recipe, its unlock and the block's drop |
| `data/rftoolsutility/recipe/minecraft_*.json` (**70**) | the jar's mob recipes, **byte for byte** — their type is the port's own crafting kind; the spawner reads their `entity`, `power` and `item1..3.amount`, and the matter beamer matches its material against their `item1..3.object` (see below) |
| `data/rftoolsutility/tags/item/living/{living,highyield,averageyield,lowyield}.json` | the jar's own yield tags, **byte for byte**: a recipe's empty (`living?`) `object` takes its factor from them (1.5 / 1.0 / 0.5) |
| `assets/rftoolsutility/blockstates/matter_beamer.json` | the jar's two variants, `lit=false` → `block/matter_beamer_off`, `lit=true` → `block/matter_beamer_on` |
| `assets/rftoolsutility/models/block/matter_beamer_off.json`, `_on.json` | the jar's `cube_all` cubes, each drawing its own `machinebeameroff`/`machinebeamer` texture |
| `assets/rftoolsutility/models/item/matter_beamer.json` | the item model (`parent: block/matter_beamer_on`) |
| `assets/rftoolsutility/textures/block/machinebeamer.png`, `machinebeameroff.png` | the beamer's lit and dark faces |
| `data/rftoolsutility/recipe/matter_beamer.json` | redstone/glowstone/redstone around a machine frame |
| `data/rftoolsutility/advancement/recipes/misc/matter_beamer.json` | the recipe unlock |
| `data/rftoolsutility/loot_table/blocks/matter_beamer.json` | the block's drop |
| `assets/rftoolsutility/blockstates/destination_analyzer.json` | the jar's six `facing` rotations (cosmetic; the iron-block template drops them, as the booster's) |
| `assets/rftoolsutility/models/block/destination_analyzer.json`, `models/item/destination_analyzer.json` | the jar's cube and item models; its `rftoolsbase:` machine-base textures are re-pointed into this namespace |
| `assets/rftoolsutility/textures/block/machinedestinationanalyzer.png` | the analyzer's front face |
| `data/rftoolsutility/recipe/destination_analyzer.json` | comparator / `c:ender_pearls` / repeater around a machine frame, with quartz and redstone (the 1.21.1 ingredient objects are upgraded to 26.3 form) |
| `data/rftoolsutility/advancement/recipes/misc/destination_analyzer.json`, `loot_table/blocks/destination_analyzer.json` | the recipe unlock and the block's drop |
| `data/rftoolsutility/recipe/crafter1.json` | redstone torch / crafting table + machine frame + crafting table / redstone torch |
| `data/rftoolsutility/advancement/recipes/misc/crafter1.json` | the recipe unlock |
| `data/rftoolsutility/loot_table/blocks/crafter1.json` | the block's drop |
| `assets/rftoolsutility/models/block/tank_inventory.json` | upstream's datagen inventory cube (front `tank0`, machine sides) |
| `assets/rftoolsutility/models/item/tank.json` | the item model (`parent: rftoolsutility:block/tank_inventory`) |
| `data/rftoolsutility/recipe/tank.json` | 3 glass / bucket + machine frame + bucket / 3 iron ingots |
| `data/rftoolsutility/advancement/recipes/misc/tank.json` | the recipe unlock |
| `data/rftoolsutility/loot_table/blocks/tank.json` | the block's drop |
| `assets/rftoolsutility/lang/en_us.json` (12 keys) | the blocks' names, the tab title, upstream's tooltip lines (including the tiers' "up to 4/8 recipes at once") |

## Patched, because 1.21.1 → 26.3 differs

| File | Patch |
|---|---|
| the recipe | `{"item": X}` → `"X"`, `{"tag": T}` → `"#T"` (26.3's ingredient form; the 1.21.1 object form is an unknown ingredient) |
| `loot_table/blocks/{tank,crafter1,crafter2,crafter3,spawner,matter_beamer}.json` | the entry's `copy_components` function is removed (it names mcjtylib's `item_fluid` components, which this port does not register — see the gap list); `copy_name` stays, and **no** `condition` key is added: the jar's pool has none, and 26.3 reads a pool's condition as singular and drops an absent one unconditionally |
| `tank_inventory.json` | `rftoolsbase:block/base/…` → `rftoolsutility:block/base/…` (the base textures travel in this package) |
| `models/block/crafter1.json`, `crafter2.json`, `crafter3.json`, `models/block/spawner.json` | the same re-point of the jar's own cube models (`rftoolsbase:block/base/…` → `rftoolsutility:block/base/…`) |
| `recipe/crafter2.json`, `crafter3.json` | the `mcjtylib:copy_components` wrapper is **unwrapped** to its inner `minecraft:crafting_shaped` recipe (the component copy needs mcjtylib's recipe type, which this port does not register — see `notes.md` § Slice 5, deviations) |
| the 70 mob recipes | **nothing**: the 1.21.1 `item1..3.object` ingredient forms (an item, a tag, and `item2`'s *list*) are never parsed as ingredients here, so the files travel exactly as the jar ships them |
| the block model | the jar's `block/tank.json` is a custom model loader (`rftoolsutility:tankloader`), which the pin cannot run: it becomes nine cubes (`block/tank0.json` … `tank8.json`), each drawing `tank<level>` on the four sides and the machine top and bottom — the same six faces `TankBakedModel` draws |

## Written by the assembler

| File | What |
|---|---|
| `assets/rftoolsutility/blockstates/tank.json` | nine variants, `level=0` … `level=8` |
| `assets/rftoolsutility/blockstates/{crafter1,crafter2,crafter3}.json`, `blockstates/spawner.json` | the jar's rotations for the four horizontal `facing` values (the front is the model's north face) |
| `assets/rftoolsutility/items/{crafter1,crafter2,crafter3}.json`, `items/spawner.json`, `items/matter_beamer.json` | the 26.3 item definitions (`minecraft:model` → `rftoolsutility:item/<name>`) |
| `assets/rftoolsutility/items/tank.json` | the 26.3 item definition (`minecraft:model` → `rftoolsutility:item/tank`) |
| `data/rftoolsutility/horizon/block/tank.json` | the block: `minecraft:iron_block` template, hardness 2.0 / blast 2.0, correct tool, metal sound, full cube, and the declared `level` state (9 values, default 0) |
| `data/rftoolsutility/horizon/block/{crafter1,crafter2,crafter3}.json` | the blocks: `minecraft:white_glazed_terracotta` template (a full cube whose four-way `facing` placement rule is measured on a content block), hardness 2.0 / blast 2.0, correct tool, metal sound |
| `data/rftoolsutility/horizon/block/spawner.json` | the block: `minecraft:white_glazed_terracotta` template (the crafter's measured four-way `facing`), the same iron properties |
| `assets/rftoolsutility/blockstates/{sensor,sequencer,timer,counter}.json` | the four logic blocks' 24 `logic_facing` jar rotations are replaced by the two `signal` variants the native redstone hook caches |
| `assets/rftoolsutility/items/{sensor,sequencer,timer,counter}.json` | the 26.3 item definitions for the four logic blocks |
| `data/rftoolsutility/horizon/block/{sensor,sequencer,timer,counter}.json` | the four logic blocks: iron-block template, iron properties and the declared `signal` state (0/1, default 0) |
| `data/rftoolsutility/horizon/block/matter_beamer.json` | the block: `minecraft:iron_block` template (upstream's `RotationType.NONE`), the same iron properties, and the declared `lit` state (`false`/`true`, default `false`) the jar's blockstate keys its two models on |
| `data/rftoolsutility/horizon/creative_tab/rftoolsutility.json` | `itemGroup.rftoolsutility`, the tank, the three crafter tiers, the spawner, the matter beamer and the four logic blocks |
| `data/c/tags/item/{ingots/iron,glass_blocks,bones,rods/blaze,ender_pearls}.json` | the convention tags the recipes name (the prepared 26.3 root ships none) |
| `data/minecraft/tags/block/{mineable/pickaxe,needs_iron_tool}.json` | the tank, the three crafter tiers, the spawner, the matter beamer and the four logic blocks (upstream's `ironPickaxeTags()`) |

## What the content cannot do alone

- **The recipes need `rftoolsbase:machine_frame`**, an item the `rftoolsbase`
  port's content registers. A game with only this port has both recipes loaded but
  uncraftable (an unknown ingredient is an empty one), so the e2e gives the tank
  and the crafter instead of crafting them. With both ports installed the recipes
  work as upstream's do.
- **The advancement's `frame` criterion** names the same item; its
  `has_the_recipe` criterion still unlocks the recipe.
- **A tier upgrade does not carry the machine's data.** The jar's `crafter2`/`crafter3` recipes
  are `mcjtylib:copy_components` wrappers that copy the old machine's taught recipes, buffer and
  energy onto the crafted one. This port carries the inner shaped recipe only, so the crafted
  machine starts empty (the gap is mcjtylib's recipe type — see `notes.md` § Slice 5).
- **The 70 mob recipes are not grid recipes.** Their `type` (`rftoolsutility:spawner`) is the
  port's own crafting kind: `matches` is false and `assemble` is empty, as upstream's own
  `SpawnerRecipe` answers, and the spawner block reads their `entity`, `power` and `item1..3`
  amounts (the matter beamer matches its material against their `item1..3.object`). They are in
  force only because `src/lib.rs` registers the kind.
- **The `living/*` tags name `c:` convention tags the prepared 26.3 root does not ship**
  (`c:crops`, `c:foods`, `c:eggs`, `c:mushrooms`, `c:seeds`). Those memberships are the pack's;
  this port declares only the five `c:` tags its own recipes name, so with this port alone a
  living item yields through the tags the vanilla root does ship (`#minecraft:fishes`,
  `#minecraft:leaves`, `#minecraft:saplings`, `#minecraft:flowers`) and the ids the files list
  directly (`minecraft:beef`, `minecraft:apple`, `minecraft:cactus`, …) — which is what the e2e
  proves (`minecraft:beef` → 1.5).
- **The fluid drawn inside the tank's window** is upstream's renderer
  (`TankBakedModel`'s inner quads, tinted by the fluid's still texture). The pin
  has no block-entity renderer in this slice, so the fill is shown by the nine
  side textures only — the level is real, the inner fluid quad is a gap.

## Slice 15 — the analog's carried content

The analog's four slab models (`models/block/analog_0…3.json`), item model, front texture
(`textures/block/logic/machineanalogtop.png`), recipe, advancement and loot table are carried from
the RFTools Utility jar byte for byte (the loot table's `copy_components` function is removed by the
same `upgrade_loot` pass as the other logic blocks). Its model's `rftoolsbase:` machine-base
textures are re-pointed into this namespace. **Not carried:** the `digit` block — its artefact has
no redstone output (`DigitTileEntity` never calls `setRedstoneState` and has no `getRedstoneOutput`)
and its whole behaviour is a client renderer (`DigitRenderer`, `machineoutput_0`…`_f`), so this
slice's lamp assertion cannot prove it; the block is `blocked(no-redstone-output:DigitTileEntity)`.

| File | What |
|---|---|
| `assets/rftoolsutility/blockstates/analog.json` | 16 `signal=0…15` variants (the jar's 24 `logic_facing` slab rotations are not expressible as content states), all pointing at `block/analog_0` |
| `assets/rftoolsutility/items/analog.json` | the 26.3 item definition (`minecraft:model` → `rftoolsutility:item/analog`) |
| `data/rftoolsutility/horizon/block/analog.json` | the block: `minecraft:iron_block` template, hardness 2.0 / blast 2.0, correct tool, metal sound, and the declared 16-value `signal` state (default 0) |
| `data/rftoolsutility/horizon/creative_tab/rftoolsutility.json` | the analog added to the tab |
| `data/minecraft/tags/block/{mineable/pickaxe,needs_iron_tool}.json` | the analog added to both (upstream's `ironPickaxeTags()`) |
| `assets/rftoolsutility/lang/en_us.json` | the two jar lang lines (`block.rftoolsutility.analog`, `message.rftoolsutility.analog.header`) |

The carried recipe needs `rftoolsbase:machine_base`, the parent port's item, so the e2e gives the
block, as every machine slice has.

## Slice 16 — the logic gate (`rftoolsutility:logic`)

The logic gate's four slab models (`models/block/logic_0…3.json`), item model, top texture
(`textures/block/logic/machinelogictop.png`), recipe, advancement and loot table are carried from the
RFTools Utility jar byte for byte (the loot table's `copy_components` function is removed by the same
`upgrade_loot` pass as the other logic blocks). Its model's `rftoolsbase:` machine-base textures are
re-pointed into this namespace. Its jar blockstate is all 24 `logic_facing` slab rotations, which a
content block cannot express, so the native code caches the 15/0 output in a two-value `signal` state
and the blockstate below keys the front-facing slab model on those two values.

| File | What |
|---|---|
| `assets/rftoolsutility/blockstates/logic.json` | 2 `signal=0/1` variants (the jar's 24 `logic_facing` rotations are not expressible as content states), both pointing at `block/logic_0` |
| `assets/rftoolsutility/items/logic.json` | the 26.3 item definition (`minecraft:model` → `rftoolsutility:item/logic`) |
| `data/rftoolsutility/horizon/block/logic.json` | the block: `minecraft:iron_block` template, hardness 2.0 / blast 2.0, correct tool, metal sound, and the declared 2-value `signal` state (default 0) |
| `data/rftoolsutility/horizon/creative_tab/rftoolsutility.json` | the logic gate added to the tab |
| `data/minecraft/tags/block/{mineable/pickaxe,needs_iron_tool}.json` | the logic gate added to both (upstream's `ironPickaxeTags()`) |
| `assets/rftoolsutility/lang/en_us.json` | the two jar lang lines (`block.rftoolsutility.logic`, `message.rftoolsutility.logic.header`) |

The carried recipe needs `rftoolsbase:machine_base`, the parent port's item, so the e2e gives the
block, as every machine slice has.

## Slice 17 — the inventory checker (`rftoolsutility:invchecker`)

The inventory checker's four slab models (`models/block/invchecker_0…3.json`), item model, top
texture (`textures/block/logic/machineinvchecker.png`), recipe, advancement and loot table are carried
from the RFTools Utility jar byte for byte (the loot table's `copy_components` function is removed by
the same `upgrade_loot` pass as the other logic blocks). Its model's `rftoolsbase:` machine-base
textures are re-pointed into this namespace. Its jar blockstate is all 24 `logic_facing` slab
rotations, which a content block cannot express, so the native code caches the 15/0 output in a
two-value `signal` state and the blockstate below keys the front-facing slab model on those values.

| File | What |
|---|---|
| `assets/rftoolsutility/blockstates/invchecker.json` | 2 `signal=0/1` variants (the jar's 24 `logic_facing` rotations are not expressible as content states), both pointing at `block/invchecker_0` |
| `assets/rftoolsutility/items/invchecker.json` | the 26.3 item definition (`minecraft:model` → `rftoolsutility:item/invchecker`) |
| `data/rftoolsutility/horizon/block/invchecker.json` | the block: `minecraft:iron_block` template, hardness 2.0 / blast 2.0, correct tool, metal sound, and the declared 2-value `signal` state (default 0) |
| `data/rftoolsutility/horizon/creative_tab/rftoolsutility.json` | the inventory checker added to the tab |
| `data/c/tags/item/chests.json` | the `c:chests` convention tag its recipe names, with `minecraft:chest` (the prepared 26.3 root ships no `c:` tags) |
| `data/minecraft/tags/block/{mineable/pickaxe,needs_iron_tool}.json` | the inventory checker added to both (upstream's `ironPickaxeTags()`) |
| `assets/rftoolsutility/lang/en_us.json` | the two jar lang lines (`block.rftoolsutility.invchecker`, `message.rftoolsutility.invchecker.header`) |

The recipe's other ingredients are plain ids (comparator, redstone) and `rftoolsbase:machine_base`,
the parent port's item, so the e2e gives the block, as every machine slice has.

## Slice 18 — the redstone transmitter/receiver

`tools/assemble_content.py` regenerates both families from the same artefact jar, deterministically:

| File | What |
|---|---|
| `assets/rftoolsutility/models/block/redstone_{transmitter,receiver}_{0..3}.json` | the jar's four slab models per machine, their `rftoolsbase:` machine-base textures re-pointed into this namespace |
| `assets/rftoolsutility/models/item/redstone_{transmitter,receiver}.json` | the jar's item models |
| `assets/rftoolsutility/textures/block/logic/machineredstone{transmitter,receiver}.png` | the jar's two top textures |
| `assets/rftoolsutility/blockstates/redstone_transmitter.json` | one empty variant — the transmitter is a redstone sink with no cached state |
| `assets/rftoolsutility/blockstates/redstone_receiver.json` | 16 `signal=0..15` variants, all pointing at `block/redstone_receiver_0` (the receiver can preserve an exact strength) |
| `assets/rftoolsutility/items/redstone_{transmitter,receiver}.json` | the 26.3 item definitions (`minecraft:model`) |
| `data/rftoolsutility/horizon/block/redstone_transmitter.json` | the `minecraft:iron_block` template, hardness 2.0 / blast 2.0, correct tool, metal sound, no state properties |
| `data/rftoolsutility/horizon/block/redstone_receiver.json` | the same template with the declared 16-value `signal` state (default 0) |
| `data/rftoolsutility/{recipe,advancement/recipes/misc,loot_table/blocks}/redstone_{transmitter,receiver}.json` | the jar's two recipes, advancements and loot tables (recipes upgraded to 26.3 ingredient form; loot `copy_components` stripped, the port's `block_drops` writes the machine data instead) |
| `data/rftoolsutility/horizon/creative_tab/rftoolsutility.json` | both machines added to the tab |
| `data/minecraft/tags/block/{mineable/pickaxe,needs_iron_tool}.json` | both added to each tag |
| `assets/rftoolsutility/lang/en_us.json` | the four jar lang lines (`block.…` and `message.….header`) |

The jar's 24 `logic_facing` rotations are not a 26.3 content block's state; the saved input side
written by `/rftoolsutility redstone-set` replaces them, as with every logic sibling. The recipes'
middle ingredient is `rftoolsbase:machine_base` (the parent port's item), so the e2e gives both
blocks, as every machine slice has. The deterministic regeneration is part of the package build;
running `python3 tools/assemble_content.py --check`-style comparison against a fresh run produces
the same bytes (the script is the only writer of `assets/` and `data/`).

## Slice 19 — the wire (`rftoolsutility:wire`)

The wire's four slab models, top texture (`textures/block/logic/machinewiretop.png`), item model,
recipe, advancement and loot table are carried from the RFTools Utility jar byte for byte (the loot
table's `copy_components` function is removed by the same `upgrade_loot` pass as the other logic
blocks). Its model's `rftoolsbase:` machine-base textures are re-pointed into this namespace.
Unlike its siblings, the wire needs **two** content states: the exact 0…15 `signal` cache the
redstone hook reads, and the four-way `wire_facing` input side — `BlockPart::block_signal` receives
the block state and cannot read the block entity's saved compound, so the side lives in the state as
well. The jar's 24 `logic_facing` rotations are not expressible as a content block's state.

| File | What |
|---|---|
| `assets/rftoolsutility/blockstates/wire.json` | 64 variants: `signal=0…15` × `wire_facing=north\|south\|east\|west`, all pointing at `block/wire_0` |
| `assets/rftoolsutility/items/wire.json` | the 26.3 item definition (`minecraft:model` → `rftoolsutility:item/wire`) |
| `data/rftoolsutility/horizon/block/wire.json` | the block: `minecraft:iron_block` template, hardness 2.0 / blast 2.0, correct tool, metal sound, and the two declared state properties (defaults `signal=0`, `wire_facing=north`) |
| `data/rftoolsutility/horizon/creative_tab/rftoolsutility.json` | the wire added to the tab |
| `data/minecraft/tags/block/{mineable/pickaxe,needs_iron_tool}.json` | the wire added to both (upstream's `ironPickaxeTags()`) |
| `assets/rftoolsutility/lang/en_us.json` | the two jar lang lines (`block.rftoolsutility.wire`, `message.rftoolsutility.wire.header`) |

The carried recipe's middle ingredient is `rftoolsbase:machine_base`, the parent port's item, so
the e2e gives the block, as every machine slice has. The deterministic regeneration is part of the
package build; `tools/assemble_content.py` is the only writer of `assets/` and `data/`.

## Slice 20 — the environmental controller and the regeneration module (2026-11-24)

Two new carried items, both regenerated deterministically by `tools/assemble_content.py` from the
pack jar (`rftoolsutility-1.21-7.0.13.jar`, SHA-256 `615642b1…d3ff`):

| File | Origin / adaptation |
|---|---|
| `assets/rftoolsutility/blockstates/environmental_controller.json` | the jar's one multipart variant, carried |
| `assets/rftoolsutility/models/block/environmental_controller.json` | the jar's cube, with `rftoolsbase:block/base/…` textures re-pointed into this namespace (`machinebottom`/`machinetop` come from the RFToolsBase jar) |
| `assets/rftoolsutility/textures/block/machineenvironmentalcontroller.png` | jar, byte for byte |
| `assets/rftoolsutility/models/item/{environmental_controller,regeneration_module}.json`, `assets/rftoolsutility/textures/item/envmodules/regenerationmoduleitem.png` | jar, byte for byte |
| `assets/rftoolsutility/items/{environmental_controller,regeneration_module}.json` | generated 26.3 item definitions (`minecraft:model`) |
| `data/rftoolsutility/recipe/{environmental_controller,regeneration_module}.json` | carried; the controller's `c:ender_pearls` ingredient is upgraded, the module's `rftoolsutility:syringe` recipe stays verbatim and its serializer is registered as an inert data kind (the syringe item is not ported) |
| `data/rftoolsutility/advancement/recipes/misc/{environmental_controller,regeneration_module}.json`, `data/rftoolsutility/loot_table/blocks/environmental_controller.json` | carried; the loot table's `copy_components` functions are dropped as for every machine |
| `data/rftoolsutility/horizon/block/environmental_controller.json` | generated: `minecraft:iron_block` template, hardness 2.0 / blast 2.0, correct tool, metal sound, no state properties (`RotationType.NONE`) |
| `data/rftoolsutility/horizon/item/regeneration_module.json` | generated: `{"template": "minecraft:stick"}` — a standalone item needs its own declaration, not just a model |
| `data/rftoolsutility/horizon/creative_tab/rftoolsutility.json`, `data/minecraft/tags/block/{mineable/pickaxe,needs_iron_tool}.json` | both new ids added |
| `assets/rftoolsutility/lang/en_us.json` | the controller's block/header lines and the module's item/header lines, verbatim from the jar |

The controller's carried recipe needs `rftoolsbase:machine_frame`, so the e2e gives the block, as
every machine slice has. The 22 other module items are not carried; their textures exist in the jar
but no effect oracle in this slice is claimed for them.

## Slice 21 — the second environmental module (`regenerationplus_module`)

One more jar item, regenerated deterministically by `tools/assemble_content.py` from the same
pack jar (`rftoolsutility-1.21-7.0.13.jar`, SHA-256 `615642b1…d3ff`). The artefact's
`createRegenerationPlusModule()` is `PotionEffectModule.create("regeneration", 2, …)` at 0.0045
FE/tick/volume; the jar's own lang line calls it "regeneration III".

| File | Origin / adaptation |
|---|---|
| `assets/rftoolsutility/models/item/regenerationplus_module.json` | jar, byte for byte |
| `assets/rftoolsutility/textures/item/envmodules/regenerationplusmoduleitem.png` | jar, byte for byte |
| `assets/rftoolsutility/items/regenerationplus_module.json` | generated 26.3 item definition (`minecraft:model`) |
| `data/rftoolsutility/horizon/item/regenerationplus_module.json` | generated `{"template": "minecraft:stick"}` — a standalone module item needs its own declaration (slice 20's load-time trap) |
| `data/rftoolsutility/recipe/regenerationplus_module.json` | jar, byte for byte: an ordinary `minecraft:crafting_shaped` recipe (unlike the first module's `rftoolsutility:syringe` file), needing `rftoolsbase:moduleplus_template` and `rftoolsbase:infused_diamond`, so the e2e gives the item |
| `data/rftoolsutility/advancement/recipes/misc/regenerationplus_module.json` | jar, byte for byte |
| `data/rftoolsutility/horizon/creative_tab/rftoolsutility.json` | the new module added to the tab |
| `assets/rftoolsutility/lang/en_us.json` | the jar's item name and `message.….header` lines, verbatim |

No texture, model or lang file is invented. The module's effect (amplifier 2 on the *same*
`minecraft:regeneration` potion as the first module) and its 0.0045 FE/tick/volume cost are code,
in `src/runtime.rs`, read from the artefact at `f799314`; the 21 other module items are still not
carried, and the `BuffEModule` half is `blocked(no-player-buff-oracle)` at this pin.

## Slice 22 — the haste module (`haste_module`)

One more jar item, regenerated deterministically by `tools/assemble_content.py` from the same pack
jar (`rftoolsutility-1.21-7.0.13.jar`, SHA-256 `615642b1…d3ff`). The artefact's
`createHasteModule()` is `PotionEffectModule.create("haste", 0, BUFF_HASTE, HASTE_RFPERTICK.get())`
at 0.001 FE/tick/volume — a **distinct** `minecraft:haste` potion, unlike the two regeneration
modules' shared id.

| File | Origin / adaptation |
|---|---|
| `assets/rftoolsutility/models/item/haste_module.json` | jar, byte for byte |
| `assets/rftoolsutility/textures/item/envmodules/hastemoduleitem.png` | jar, byte for byte |
| `assets/rftoolsutility/items/haste_module.json` | generated 26.3 item definition (`minecraft:model`) |
| `data/rftoolsutility/horizon/item/haste_module.json` | generated `{"template": "minecraft:stick"}` — a standalone module item needs its own declaration (slice 20's load-time trap) |
| `data/rftoolsutility/recipe/haste_module.json` | jar, byte for byte: the inert `rftoolsutility:syringe` kind (the syringe item is not ported), so the e2e gives the module |
| `data/rftoolsutility/advancement/recipes/misc/haste_module.json` | jar, byte for byte |
| `data/rftoolsutility/horizon/creative_tab/rftoolsutility.json` | the new module added to the tab |
| `assets/rftoolsutility/lang/en_us.json` | the jar's item name and `message.rftoolsutility.haste_module.header` line, verbatim |

No texture, model or lang file is invented. The module's distinct id, amplifier 0, and its 0.001
FE/tick/volume cost are code in `src/runtime.rs`, read from the artefact at `f799314`; the 20 other
module items are still not carried, and the `BuffEModule` half is `blocked(no-player-buff-oracle)`
at this pin.

## Slice 23 — the speed module (`speed_module`)

One more jar item, regenerated deterministically by `tools/assemble_content.py` from the same pack
jar (`rftoolsutility-1.21-7.0.13.jar`, SHA-256 `615642b1…d3ff`). The artefact's
`createSpeedModule()` is `PotionEffectModule.create("speed", 0, BUFF_SPEED, SPEED_RFPERTICK.get())`
with `speedRFPerTick = 0.001` FE/tick/volume — a **third distinct** `minecraft:speed` potion beside
regeneration and haste.

| File | Origin / adaptation |
|---|---|
| `assets/rftoolsutility/models/item/speed_module.json` | jar, byte for byte |
| `assets/rftoolsutility/textures/item/envmodules/speedmoduleitem.png` | jar, byte for byte |
| `assets/rftoolsutility/items/speed_module.json` | generated 26.3 item definition (`minecraft:model`) |
| `data/rftoolsutility/horizon/item/speed_module.json` | generated `{"template": "minecraft:stick"}` — a standalone module item needs its own declaration (slice 20's load-time trap) |
| `data/rftoolsutility/recipe/speed_module.json` | jar, byte for byte: the inert `rftoolsutility:syringe` kind (the syringe item is not ported), so the e2e gives the module |
| `data/rftoolsutility/advancement/recipes/misc/speed_module.json` | jar, byte for byte |
| `data/rftoolsutility/horizon/creative_tab/rftoolsutility.json` | the new module added to the tab |
| `assets/rftoolsutility/lang/en_us.json` | the jar's item name and `message.rftoolsutility.speed_module.header` line, verbatim |

No texture, model or lang file is invented. The module's distinct id, amplifier 0, and its 0.001
FE/tick/volume cost are code in `src/runtime.rs`, read from the artefact at `f799314`; the 19 other
module items are still not carried, and the `BuffEModule` half is `blocked(no-player-buff-oracle)`
at this pin.

## Slice 24 — the night vision module (`nightvision_module`)

One more jar item, regenerated deterministically by `tools/assemble_content.py` from the same pack
jar (`rftoolsutility-1.21-7.0.13.jar`, SHA-256 `615642b1…d3ff`). The artefact's
`createNightvisionModule()` is `PotionEffectModule.create("night_vision", 0, BUFF_NIGHTVISION,
NIGHTVISION_RFPERTICK.get())` with `nightvisionRFPerTick = 0.001` — a fourth distinct potion beside
regeneration, haste and speed.

| File | Origin / adaptation |
|---|---|
| `assets/rftoolsutility/models/item/nightvision_module.json` | jar, byte for byte |
| `assets/rftoolsutility/textures/item/envmodules/nightvisionmoduleitem.png` | jar, byte for byte |
| `assets/rftoolsutility/items/nightvision_module.json` | generated 26.3 item definition (`minecraft:model`) |
| `data/rftoolsutility/horizon/item/nightvision_module.json` | generated `{"template": "minecraft:stick"}` — a standalone module item needs its own declaration (slice 20's load-time trap) |
| `data/rftoolsutility/recipe/nightvision_module.json` | jar, byte for byte: the inert `rftoolsutility:syringe` kind (the syringe item is not ported), so the e2e gives the module |
| `data/rftoolsutility/advancement/recipes/misc/nightvision_module.json` | jar, byte for byte |
| `data/rftoolsutility/horizon/creative_tab/rftoolsutility.json` | the new module added to the tab |
| `assets/rftoolsutility/lang/en_us.json` | the jar's item name and `message.rftoolsutility.nightvision_module.header` line, verbatim |

No texture, model or lang file is invented. The module's distinct id, amplifier 0, and its 0.001
FE/tick/volume cost are code in `src/runtime.rs`, read from the artefact at `f799314`; the 18 other
module items are still not carried, and the `BuffEModule` half is `blocked(no-player-buff-oracle)`
at this pin. The arithmetic is recomputed in `notes.md` § Slice 24: five modules cost 55 per tick
before the `MODE_ALL` doubling (= 110), not the four-module 49 (= 98).

## Slice 25 — the luck module (0.2.24)

`tools/assemble_content.py` regenerated `assets/` and `data/` deterministically from the jar
(`615642b1…d3ff`, 1,051 entries) and added the artefact's sixth environmental module verbatim:

| file | what changed |
|---|---|
| `assets/rftoolsutility/models/item/luck_module.json` | the jar's `minecraft:item/generated` model with `item/envmodules/luckmoduleitem` |
| `assets/rftoolsutility/textures/item/envmodules/luckmoduleitem.png` | the jar's own texture, byte for byte |
| `data/rftoolsutility/recipe/luck_module.json` | the jar's `rftoolsutility:syringe` recipe (inert data kind; the syringe item is not ported) |
| `data/rftoolsutility/advancement/recipes/misc/luck_module.json` | the jar's advancement, verbatim |
| `assets/rftoolsutility/items/luck_module.json`, `data/rftoolsutility/horizon/item/luck_module.json` | generated item definition and `minecraft:stick` horizon template |
| `assets/rftoolsutility/lang/en_us.json` | the jar's `item.rftoolsutility.luck_module` and `message.rftoolsutility.luck_module.header` lines, verbatim |
| `data/rftoolsutility/horizon/creative_tab/rftoolsutility.json` | the new module added to the tab |

No texture, model or lang file is invented. The module's distinct id (`minecraft:luck`), amplifier 0,
and its 0.002 FE/tick/volume cost are code in `src/runtime.rs`, read from the artefact at `f799314`.
The arithmetic is recomputed in `notes.md` § Slice 25: six modules cost 67 per tick before the
`MODE_ALL` doubling (= 134), a 24 rise from slice 24's five-module 110; the game measured `rf=134`
and a 65x134 buffer drop. The `BuffEModule` half is `blocked(no-player-buff-oracle)` at this pin.

## Slice 26 — the water breathing module (0.2.25)

`tools/assemble_content.py` regenerated `assets/` and `data/` deterministically from the jar
(`615642b1…d3ff`, 1,051 entries) and added the artefact's seventh environmental module verbatim:

| file | what changed |
|---|---|
| `assets/rftoolsutility/models/item/waterbreathing_module.json` | the jar's `minecraft:item/generated` model with `item/envmodules/waterbreathingmoduleitem` |
| `assets/rftoolsutility/textures/item/envmodules/waterbreathingmoduleitem.png` | the jar's own texture, byte for byte |
| `data/rftoolsutility/recipe/waterbreathing_module.json` | the jar's `rftoolsutility:syringe` recipe (inert data kind; the syringe item is not ported) |
| `data/rftoolsutility/advancement/recipes/misc/waterbreathing_module.json` | the jar's advancement, verbatim |
| `assets/rftoolsutility/items/waterbreathing_module.json`, `data/rftoolsutility/horizon/item/waterbreathing_module.json` | generated item definition and `minecraft:stick` horizon template |
| `assets/rftoolsutility/lang/en_us.json` | the jar's `item.rftoolsutility.waterbreathing_module` and `message.rftoolsutility.waterbreathing_module.header` lines, verbatim |
| `data/rftoolsutility/horizon/creative_tab/rftoolsutility.json` | the new module added to the tab |

No texture, model or lang file is invented. The module's distinct id (`minecraft:water_breathing`),
amplifier 0, and its 0.001 FE/tick/volume cost are code in `src/runtime.rs`, read from the
artefact at `f799314` (the artefact spells its config key `watherBreathingRFPerTick`). The
arithmetic is recomputed in `notes.md` § Slice 26: seven modules cost 73 per tick before the
`MODE_ALL` doubling (= 146), a 12 rise from slice 25's six-module 134; the brief's `rf=122` is
stale and was not asserted. The game measured `rf=146` and a 66x146 buffer drop. The
`BuffEModule` half stays `blocked(no-player-buff-oracle)` at this pin.

## Slice 27 — the poison module (`poison_module`, 2026-11-25)

`createPoisonModule()` at `f799314` is
`PotionEffectModule.create("poison", 1, BUFF_POISON, POISON_RFPERTICK.get(), () ->
poisonAvailable.get())` — a distinct `minecraft:poison` potion at amplifier **1** for **0.02**
FE/tick/volume, with a server config flag (`poisonAvailable`, default false) that gates players.

| File | What it is |
|---|---|
| `assets/rftoolsutility/models/item/poison_module.json` | jar, byte for byte |
| `assets/rftoolsutility/textures/item/envmodules/poisonmoduleitem.png` | jar, byte for byte |
| `assets/rftoolsutility/items/poison_module.json` | generated 26.3 item definition (`minecraft:model`) |
| `data/rftoolsutility/horizon/item/poison_module.json` | generated `{"template": "minecraft:stick"}` — a standalone module item needs its own declaration |
| `data/rftoolsutility/recipe/poison_module.json` | jar, byte for byte: the inert `rftoolsutility:syringe` kind (the syringe item is not ported), so the e2e gives the module |
| `data/rftoolsutility/advancement/recipes/misc/poison_module.json` | jar, byte for byte |
| `assets/rftoolsutility/lang/en_us.json` | the jar's item name and `message.rftoolsutility.poison_module.header`, verbatim |
| `data/rftoolsutility/horizon/creative_tab/rftoolsutility.json` | the new module added to the tab |

No texture, model or lang file is invented. The jar's
`message.rftoolsutility.poison_module.warning` ("This module only works on mobs (see config)")
is deliberately **not** carried: the pin has no config surface, so the port bakes the functional
state (poison applies to players) and that tooltip would be false. The artefact's 7-slot ceiling
makes the eighth module installable only by replacing the weaker regeneration module; the e2e
does that and proves the seventh distinct id and the recomputed `rf=378` in game.

## Slice 28 — the glowing module (`glowing_module`, 2026-11-25)

`createGlowingModule()` at `f799314` is
`PotionEffectModule.create("glowing", 0, BUFF_GLOWING, GLOWING_RFPERTICK.get())` — a distinct
`minecraft:glowing` potion at amplifier **0** for **0.001** FE/tick/volume. The artefact passes
**no availability flag** (there is no `glowingAvailable` boolean), so none is invented. The
brief's `strength` proposal has no referent: the artefact has no `createStrengthModule()`, and
`minecraft:strength` is registered at the pin only as a vanilla effect.

| File | What it is |
|---|---|
| `assets/rftoolsutility/models/item/glowing_module.json` | jar, byte for byte |
| `assets/rftoolsutility/textures/item/envmodules/glowingmoduleitem.png` | jar, byte for byte |
| `assets/rftoolsutility/items/glowing_module.json` | generated 26.3 item definition (`minecraft:model`) |
| `data/rftoolsutility/horizon/item/glowing_module.json` | generated `{"template": "minecraft:stick"}` — a standalone module item needs its own declaration |
| `data/rftoolsutility/recipe/glowing_module.json` | jar, byte for byte: the inert `rftoolsutility:syringe` kind (the syringe item is not ported), so the e2e gives the module |
| `data/rftoolsutility/advancement/recipes/misc/glowing_module.json` | jar, byte for byte |
| `assets/rftoolsutility/lang/en_us.json` | the jar's item name and `message.rftoolsutility.glowing_module.header`, verbatim |
| `data/rftoolsutility/horizon/creative_tab/rftoolsutility.json` | the new module added to the tab |

No texture, model or lang file is invented. The artefact's `PlayerBuff.BUFF_GLOWING` half stays
`blocked(no-player-buff-oracle)` (0 buff surfaces at this pin): a user sees the potion effect, not
the mod's internal buff list. The nine-module arithmetic (`(int)(0.001×6283)=6`, sum 204, ×2 =
408) is recorded but **not** asserted in game: `ENV_MODULES` is 7, so the e2e replaces poison with
glowing and proves the achievable `rf=140` (down from the poison baseline's 378) with the eighth
distinct id in the player's own `effects=` readout.
