#!/usr/bin/env python3
"""Assemble the slices' `assets/` and `data/` folders from the pack's RFTools Utility jar.

The jar is the ATM10 file (`ports/_shared/licence-cache/rftoolsutility-1.21-7.0.13.jar`,
SHA-256 `615642b1…d3ff`), kept as the licence and provenance evidence. Nothing
is invented: the tank's nine fill textures, its inventory model, item model,
loot table, recipe, advancement and lang lines come out of that jar; the three
machine base textures come out of the *RFToolsBase* jar (the tank's own models
name `rftoolsbase:block/base/…`, and this port must stand alone), copied into
this namespace and re-pointed. Only spellings 26.3 needs are rewritten: a
recipe ingredient `{"item": X}` becomes `"X"` and `{"tag": T}` becomes `"#T"`,
the item model becomes a 26.3 item definition, and the block model is nine
per-level cubes because the pin has no custom model loader. The crafter tier 2/3
recipes are the jar's `mcjtylib:copy_components` wrapper unwrapped to its inner
shaped recipe (`unwrap_recipe`).

The block/item/creative-tab declarations and the `c:` tags the recipe names are
written here, because a carry has no oracle for a code-registered block and no
convention tags without one.

Rerun it to rebuild `assets/` and `data/` (it deletes its own generated folders first).
The flat SDK package carries them at its root, beside `horizon-mod.toml`; the manifest
itself is hand-maintained, because it is also the code package's identity:

    python3 tools/assemble_content.py
"""

from __future__ import annotations

import hashlib
import json
from pathlib import Path
import shutil
import zipfile

ROOT = Path(__file__).resolve().parents[1]
JAR = ROOT.parent / "_shared/licence-cache/rftoolsutility-1.21-7.0.13.jar"
BASE_JAR = ROOT.parent / "_shared/licence-cache/rftoolsbase-1.21-6.0.11.jar"
CONTENT = ROOT
MOD = "rftoolsutility"
# The parent mod's item namespace. A content mod declares only its own
# namespace, so these ids can never exist in this package; recipes and
# advancements that name them are dead data standalone.
PARENT_NAMESPACE = "rftoolsbase:"
# The pack's jar, as SHA-256 (the licence cache's file).
JAR_SHA256 = "615642b184ba1b9228d7cd942a5d700228a47133419d61a2037b79bae618d3ff"
# RFToolsBase 1.21-6.0.11, whose `block/base` textures the tank's models name.
BASE_JAR_SHA256 = "5195ba530e6cf9ba61c9954a3297679e6d29aa1b6182e27ae14ea43463dd4b00"

# Carried byte-for-byte from the RFTools Utility jar.
CARRIED_ASSETS = [
    "assets/rftoolsutility/models/item/tank.json",
    "assets/rftoolsutility/textures/block/tank0.png",
    "assets/rftoolsutility/textures/block/tank1.png",
    "assets/rftoolsutility/textures/block/tank2.png",
    "assets/rftoolsutility/textures/block/tank3.png",
    "assets/rftoolsutility/textures/block/tank4.png",
    "assets/rftoolsutility/textures/block/tank5.png",
    "assets/rftoolsutility/textures/block/tank6.png",
    "assets/rftoolsutility/textures/block/tank7.png",
    "assets/rftoolsutility/textures/block/tank8.png",
    "data/rftoolsutility/advancement/recipes/misc/tank.json",
    "data/rftoolsutility/recipe/tank.json",
    "data/rftoolsutility/loot_table/blocks/tank.json",
    # Slice 3: the crafter tier 1 (its own front texture, item model, recipe, advancement,
    # loot table and block model).
    "assets/rftoolsutility/models/item/crafter1.json",
    "assets/rftoolsutility/textures/block/machinecrafter1.png",
    "data/rftoolsutility/advancement/recipes/misc/crafter1.json",
    "data/rftoolsutility/recipe/crafter1.json",
    "data/rftoolsutility/loot_table/blocks/crafter1.json",
    # Slice 5: the crafter tiers 2 and 3, the same block entity with four and eight recipe
    # slots. Their recipes are the jar's `mcjtylib:copy_components` wrapper around a plain
    # `minecraft:crafting_shaped`; the wrapper is unwrapped below (see `unwrap_recipe`).
    "assets/rftoolsutility/models/item/crafter2.json",
    "assets/rftoolsutility/models/item/crafter3.json",
    "assets/rftoolsutility/textures/block/machinecrafter2.png",
    "assets/rftoolsutility/textures/block/machinecrafter3.png",
    "data/rftoolsutility/advancement/recipes/misc/crafter2.json",
    "data/rftoolsutility/advancement/recipes/misc/crafter3.json",
    "data/rftoolsutility/recipe/crafter2.json",
    "data/rftoolsutility/recipe/crafter3.json",
    "data/rftoolsutility/loot_table/blocks/crafter2.json",
    "data/rftoolsutility/loot_table/blocks/crafter3.json",
    # Slice 4: the spawner (its front texture, item model, recipe, advancement and loot table;
    # its block model is re-pointed below, like the crafter's).
    "assets/rftoolsutility/models/item/spawner.json",
    "assets/rftoolsutility/textures/block/machinespawner.png",
    "data/rftoolsutility/advancement/recipes/misc/spawner.json",
    "data/rftoolsutility/recipe/spawner.json",
    "data/rftoolsutility/loot_table/blocks/spawner.json",
    # Slice 8: the matter beamer. Its blockstate keys the jar's two models on `lit`, its models
    # are the jar's own `cube_all` cubes, and its item model points at the lit cube.
    "assets/rftoolsutility/blockstates/matter_beamer.json",
    "assets/rftoolsutility/models/block/matter_beamer_off.json",
    "assets/rftoolsutility/models/block/matter_beamer_on.json",
    "assets/rftoolsutility/models/item/matter_beamer.json",
    "assets/rftoolsutility/textures/block/machinebeamer.png",
    "assets/rftoolsutility/textures/block/machinebeameroff.png",
    "data/rftoolsutility/advancement/recipes/misc/matter_beamer.json",
    "data/rftoolsutility/recipe/matter_beamer.json",
    "data/rftoolsutility/loot_table/blocks/matter_beamer.json",
    # Slice 9: the teleporter family — matter transmitter, receiver and booster. Their
    # blockstates/models are the jar's own; the transmitter/receiver block models name
    # `rftoolsbase:` base textures, re-pointed below like the crafter's.
    "assets/rftoolsutility/blockstates/matter_transmitter.json",
    "assets/rftoolsutility/blockstates/matter_receiver.json",
    "assets/rftoolsutility/blockstates/matter_booster.json",
    "assets/rftoolsutility/models/block/matter_transmitter.json",
    "assets/rftoolsutility/models/block/matter_receiver.json",
    "assets/rftoolsutility/models/block/matter_booster.json",
    "assets/rftoolsutility/models/item/matter_transmitter.json",
    "assets/rftoolsutility/models/item/matter_receiver.json",
    "assets/rftoolsutility/models/item/matter_booster.json",
    "assets/rftoolsutility/textures/block/machinetransmitter.png",
    "assets/rftoolsutility/textures/block/machinereceiver.png",
    "assets/rftoolsutility/textures/block/machinematterbooster.png",
    "data/rftoolsutility/advancement/recipes/misc/matter_transmitter.json",
    "data/rftoolsutility/advancement/recipes/misc/matter_receiver.json",
    "data/rftoolsutility/advancement/recipes/misc/matter_booster.json",
    "data/rftoolsutility/recipe/matter_transmitter.json",
    "data/rftoolsutility/recipe/matter_receiver.json",
    "data/rftoolsutility/recipe/matter_booster.json",
    "data/rftoolsutility/loot_table/blocks/matter_transmitter.json",
    "data/rftoolsutility/loot_table/blocks/matter_receiver.json",
    "data/rftoolsutility/loot_table/blocks/matter_booster.json",
    # Slice 10: the destination analyzer — a passive block. Its blockstate's six `facing`
    # rotations are cosmetic (the effect is adjacency), so the iron-block template drops them
    # as the booster's does. The recipe's `c:ender_pearls` tag and 1.21.1 item objects are
    # upgraded to 26.3's ingredient form below.
    "assets/rftoolsutility/blockstates/destination_analyzer.json",
    "assets/rftoolsutility/models/block/destination_analyzer.json",
    "assets/rftoolsutility/models/item/destination_analyzer.json",
    "assets/rftoolsutility/textures/block/machinedestinationanalyzer.png",
    "data/rftoolsutility/advancement/recipes/misc/destination_analyzer.json",
    "data/rftoolsutility/recipe/destination_analyzer.json",
    "data/rftoolsutility/loot_table/blocks/destination_analyzer.json",
    # Slice 68: the dialing family - the dialing device and the simple dialer. Their blockstates
    # are generated below (the jar keys them on six-way `facing` / 24 `logic_facing` rotations,
    # which a content block without those states cannot bind); the models, textures, item models,
    # loot tables, recipes and advancements are the jar's own.
    "assets/rftoolsutility/models/item/dialing_device.json",
    "assets/rftoolsutility/models/item/simple_dialer.json",
    "assets/rftoolsutility/textures/block/machinedialingdevice.png",
    "assets/rftoolsutility/textures/block/machinesimpledialer.png",
    "data/rftoolsutility/advancement/recipes/misc/dialing_device.json",
    "data/rftoolsutility/advancement/recipes/misc/simple_dialer.json",
    "data/rftoolsutility/recipe/dialing_device.json",
    "data/rftoolsutility/recipe/simple_dialer.json",
    "data/rftoolsutility/loot_table/blocks/dialing_device.json",
    "data/rftoolsutility/loot_table/blocks/simple_dialer.json",
    # Slice 11: the sensor. Its four models and its face texture are the jar's own; the jar's
    # 24 `logic_facing` slab rotations cannot be a content block's states, so the blockstate the
    # pin reads is generated below with the `signal` property the native code caches, exactly as
    # the tank's nine-level blockstate is generated.
    "assets/rftoolsutility/models/block/sensor_0.json",
    "assets/rftoolsutility/models/block/sensor_1.json",
    "assets/rftoolsutility/models/block/sensor_2.json",
    "assets/rftoolsutility/models/block/sensor_3.json",
    "assets/rftoolsutility/models/item/sensor.json",
    "assets/rftoolsutility/textures/block/logic/machinesensor.png",
    "data/rftoolsutility/advancement/recipes/misc/sensor.json",
    "data/rftoolsutility/recipe/sensor.json",
    "data/rftoolsutility/loot_table/blocks/sensor.json",
    # Slice 12: the sequencer, the sensor's sibling on the same logic row. Its four slab models,
    # face texture, item model, recipe, advancement and loot table are the jar's own; like the
    # sensor, the jar's 24 `logic_facing` rotations are replaced below by the `signal` variants the
    # native redstone hook caches.
    "assets/rftoolsutility/models/block/sequencer_0.json",
    "assets/rftoolsutility/models/block/sequencer_1.json",
    "assets/rftoolsutility/models/block/sequencer_2.json",
    "assets/rftoolsutility/models/block/sequencer_3.json",
    "assets/rftoolsutility/models/item/sequencer.json",
    "assets/rftoolsutility/textures/block/logic/machinesequencertop.png",
    "data/rftoolsutility/advancement/recipes/misc/sequencer.json",
    "data/rftoolsutility/recipe/sequencer.json",
    "data/rftoolsutility/loot_table/blocks/sequencer.json",
    # Slice 13: the timer, the sensor's other logic sibling. Its four slab models, face texture,
    # item model, recipe, advancement and loot table are the jar's own; the 24 `logic_facing`
    # rotations are replaced below by the `signal` variants the native redstone hook caches.
    "assets/rftoolsutility/models/block/timer_0.json",
    "assets/rftoolsutility/models/block/timer_1.json",
    "assets/rftoolsutility/models/block/timer_2.json",
    "assets/rftoolsutility/models/block/timer_3.json",
    "assets/rftoolsutility/models/item/timer.json",
    "assets/rftoolsutility/textures/block/logic/machinetimertop.png",
    "data/rftoolsutility/advancement/recipes/misc/timer.json",
    "data/rftoolsutility/recipe/timer.json",
    "data/rftoolsutility/loot_table/blocks/timer.json",
    # Slice 14: the counter, the timer's sibling on the logic row. Its four slab models, front
    # texture, item model, recipe, advancement and loot table are the jar's own; the 24
    # `logic_facing` rotations are replaced below by the `signal` variants the redstone hook caches.
    "assets/rftoolsutility/models/block/counter_0.json",
    "assets/rftoolsutility/models/block/counter_1.json",
    "assets/rftoolsutility/models/block/counter_2.json",
    "assets/rftoolsutility/models/block/counter_3.json",
    "assets/rftoolsutility/models/item/counter.json",
    "assets/rftoolsutility/textures/block/logic/machinecountertop.png",
    "data/rftoolsutility/advancement/recipes/misc/counter.json",
    "data/rftoolsutility/recipe/counter.json",
    "data/rftoolsutility/loot_table/blocks/counter.json",
    # Slice 15: the analog, the last redstone-output logic sibling. Its four slab models, front
    # texture, item model, recipe, advancement and loot table are the jar's own; the 24
    # `logic_facing` rotations are replaced below by the 16 `signal` strengths the redstone hook
    # caches (the other logic siblings cache only 15/0 — the analog emits an arbitrary strength).
    "assets/rftoolsutility/models/block/analog_0.json",
    "assets/rftoolsutility/models/block/analog_1.json",
    "assets/rftoolsutility/models/block/analog_2.json",
    "assets/rftoolsutility/models/block/analog_3.json",
    "assets/rftoolsutility/models/item/analog.json",
    "assets/rftoolsutility/textures/block/logic/machineanalogtop.png",
    "data/rftoolsutility/advancement/recipes/misc/analog.json",
    "data/rftoolsutility/recipe/analog.json",
    "data/rftoolsutility/loot_table/blocks/analog.json",
    # Slice 16: the three-input logic gate, the last redstone-output logic sibling. Its four slab
    # models, top texture, item model, recipe, advancement and loot table are the jar's own; the 24
    # `logic_facing` rotations are replaced below by the `signal` variants the redstone hook caches.
    "assets/rftoolsutility/models/block/logic_0.json",
    "assets/rftoolsutility/models/block/logic_1.json",
    "assets/rftoolsutility/models/block/logic_2.json",
    "assets/rftoolsutility/models/block/logic_3.json",
    "assets/rftoolsutility/models/item/logic.json",
    "assets/rftoolsutility/textures/block/logic/machinelogictop.png",
    "data/rftoolsutility/advancement/recipes/misc/logic.json",
    "data/rftoolsutility/recipe/logic.json",
    "data/rftoolsutility/loot_table/blocks/logic.json",
    # Slice 17: the inventory checker, the last logic-row sibling. Its four slab models, top
    # texture, item model, recipe, advancement and loot table are the jar's own; the 24
    # `logic_facing` rotations are replaced below by the `signal` variants the redstone hook caches.
    "assets/rftoolsutility/models/block/invchecker_0.json",
    "assets/rftoolsutility/models/block/invchecker_1.json",
    "assets/rftoolsutility/models/block/invchecker_2.json",
    "assets/rftoolsutility/models/block/invchecker_3.json",
    "assets/rftoolsutility/models/item/invchecker.json",
    "assets/rftoolsutility/textures/block/logic/machineinvchecker.png",
    "data/rftoolsutility/advancement/recipes/misc/invchecker.json",
    "data/rftoolsutility/recipe/invchecker.json",
    "data/rftoolsutility/loot_table/blocks/invchecker.json",
    # Slice 18: the redstone transmitter/receiver, the last logic-row family. Their four slab
    # models, top texture, item models, recipes, advancements and loot tables are the jar's own;
    # the 24 `logic_facing` rotations are replaced below by the `signal` variants the native
    # redstone hook caches (the receiver emits an exact 0..15, the transmitter is a sink).
    "assets/rftoolsutility/models/block/redstone_transmitter_0.json",
    "assets/rftoolsutility/models/block/redstone_transmitter_1.json",
    "assets/rftoolsutility/models/block/redstone_transmitter_2.json",
    "assets/rftoolsutility/models/block/redstone_transmitter_3.json",
    "assets/rftoolsutility/models/item/redstone_transmitter.json",
    "assets/rftoolsutility/textures/block/logic/machineredstonetransmitter.png",
    "assets/rftoolsutility/models/block/redstone_receiver_0.json",
    "assets/rftoolsutility/models/block/redstone_receiver_1.json",
    "assets/rftoolsutility/models/block/redstone_receiver_2.json",
    "assets/rftoolsutility/models/block/redstone_receiver_3.json",
    "assets/rftoolsutility/models/item/redstone_receiver.json",
    "assets/rftoolsutility/textures/block/logic/machineredstonereceiver.png",
    "data/rftoolsutility/advancement/recipes/misc/redstone_transmitter.json",
    "data/rftoolsutility/recipe/redstone_transmitter.json",
    "data/rftoolsutility/loot_table/blocks/redstone_transmitter.json",
    "data/rftoolsutility/advancement/recipes/misc/redstone_receiver.json",
    "data/rftoolsutility/recipe/redstone_receiver.json",
    "data/rftoolsutility/loot_table/blocks/redstone_receiver.json",
    # Slice 19: the wire, the last logic-row sibling. Its four slab models, top texture, item
    # model, recipe, advancement and loot table are the jar's own; the 24 `logic_facing` rotations
    # are replaced below by the exact cached strength and the four-way input side the redstone hook
    # reads out of the block state.
    "assets/rftoolsutility/models/block/wire_0.json",
    "assets/rftoolsutility/models/block/wire_1.json",
    "assets/rftoolsutility/models/block/wire_2.json",
    "assets/rftoolsutility/models/block/wire_3.json",
    "assets/rftoolsutility/models/item/wire.json",
    "assets/rftoolsutility/textures/block/logic/machinewiretop.png",
    "data/rftoolsutility/advancement/recipes/misc/wire.json",
    "data/rftoolsutility/recipe/wire.json",
    "data/rftoolsutility/loot_table/blocks/wire.json",
    # Slice 20: the environmental controller (the only unported machines family left) and its
    # first module, the regeneration module. The controller's cube model names `rftoolsbase:`
    # base textures and is re-pointed below like the other machines'; the module's recipe is the
    # jar's `rftoolsutility:syringe` recipe, carried verbatim (the syringe type is not registered
    # here, so the file is inert — the harness gives the module instead of crafting it).
    "assets/rftoolsutility/blockstates/environmental_controller.json",
    "assets/rftoolsutility/models/block/environmental_controller.json",
    "assets/rftoolsutility/models/item/environmental_controller.json",
    "assets/rftoolsutility/models/item/regeneration_module.json",
    "assets/rftoolsutility/textures/block/machineenvironmentalcontroller.png",
    "assets/rftoolsutility/textures/item/envmodules/regenerationmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/environmental_controller.json",
    "data/rftoolsutility/advancement/recipes/misc/regeneration_module.json",
    "data/rftoolsutility/recipe/environmental_controller.json",
    "data/rftoolsutility/recipe/regeneration_module.json",
    "data/rftoolsutility/loot_table/blocks/environmental_controller.json",
    # Slice 21: the second environmental module. The artefact's
    # `createRegenerationPlusModule()` is the same `minecraft:regeneration` potion at amplifier 2
    # and 0.0045 FE/tick/volume; its jar files are carried exactly as the first module's are.
    "assets/rftoolsutility/models/item/regenerationplus_module.json",
    "assets/rftoolsutility/textures/item/envmodules/regenerationplusmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/regenerationplus_module.json",
    "data/rftoolsutility/recipe/regenerationplus_module.json",
    # Slice 22: the third environmental module. The artefact's
    # `createHasteModule()` is `PotionEffectModule.create("haste", 0, BUFF_HASTE,
    # HASTE_RFPERTICK.get())` — a distinct minecraft:haste potion at 0.001 FE/tick/volume.
    # Its jar files are carried exactly as the first two modules' are (the syringe recipe is
    # an inert data kind, as with regeneration).
    "assets/rftoolsutility/models/item/haste_module.json",
    "assets/rftoolsutility/textures/item/envmodules/hastemoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/haste_module.json",
    "data/rftoolsutility/recipe/haste_module.json",
    # Slice 33: the haste+ module. The artefact's createHastePlusModule() is
    # PotionEffectModule.create("haste", 2, BUFF_HASTEPLUS, HASTEPLUS_RFPERTICK.get()) — the
    # same minecraft:haste potion as plain haste at amplifier 2 and 0.003 FE/tick/volume, with
    # no availability flag. Its jar files are carried exactly as regeneration+'s are (its recipe
    # is a plain crafting_shaped over the moduleplus template, not the syringe kind).
    "assets/rftoolsutility/models/item/hasteplus_module.json",
    "assets/rftoolsutility/textures/item/envmodules/hasteplusmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/hasteplus_module.json",
    "data/rftoolsutility/recipe/hasteplus_module.json",
    # Slice 23: the fourth environmental module. The artefact's
    # `createSpeedModule()` is `PotionEffectModule.create("speed", 0, BUFF_SPEED,
    # SPEED_RFPERTICK.get())` — a distinct minecraft:speed potion at 0.001 FE/tick/volume.
    # Its jar files are carried exactly as the first three modules' are (the syringe recipe
    # is an inert data kind, as with regeneration and haste).
    "assets/rftoolsutility/models/item/speed_module.json",
    "assets/rftoolsutility/textures/item/envmodules/speedmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/speed_module.json",
    "data/rftoolsutility/recipe/speed_module.json",
    # Slice 35: the speed+ module. The artefact's createSpeedPlusModule() is
    # PotionEffectModule.create("speed", 2, BUFF_SPEEDPLUS,
    # SPEEDPLUS_RFPERTICK.get()) — the same minecraft:speed potion as plain speed at
    # amplifier 2 and 0.003 FE/tick/volume, with no availability flag. Its jar files
    # are carried exactly as saturation+'s are (its recipe is a plain crafting_shaped
    # over the moduleplus template + rftoolsbase:infused_enderpearl + powered_rail +
    # plain speed module, not the syringe kind).
    "assets/rftoolsutility/models/item/speedplus_module.json",
    "assets/rftoolsutility/textures/item/envmodules/speedplusmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/speedplus_module.json",
    "data/rftoolsutility/recipe/speedplus_module.json",
    # Slice 24: the fifth environmental module. The artefact's
    # `createNightvisionModule()` is `PotionEffectModule.create("night_vision", 0,
    # BUFF_NIGHTVISION, NIGHTVISION_RFPERTICK.get())` — a distinct minecraft:night_vision
    # potion at 0.001 FE/tick/volume. Its jar files are carried exactly as the others'
    # are (the syringe recipe is an inert data kind, as with regeneration/haste/speed).
    "assets/rftoolsutility/models/item/nightvision_module.json",
    "assets/rftoolsutility/textures/item/envmodules/nightvisionmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/nightvision_module.json",
    "data/rftoolsutility/recipe/nightvision_module.json",
    # Slice 25: the sixth environmental module. The artefact's
    # `createLuckModule()` is `PotionEffectModule.create("luck", 0, BUFF_LUCK,
    # LUCK_RFPERTICK.get())` — a distinct minecraft:luck potion at 0.002 FE/tick/volume.
    # Its jar files are carried exactly as the others' are (the syringe recipe is an
    # inert data kind, as with regeneration/haste/speed/night vision).
    "assets/rftoolsutility/models/item/luck_module.json",
    "assets/rftoolsutility/textures/item/envmodules/luckmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/luck_module.json",
    "data/rftoolsutility/recipe/luck_module.json",
    # Slice 26: the seventh environmental module. The artefact's
    # `createWaterbreathingModule()` is `PotionEffectModule.create("water_breathing", 0,
    # BUFF_WATERBREATHING, WATERBREATHING_RFPERTICK.get())` — a distinct
    # minecraft:water_breathing potion at 0.001 FE/tick/volume (the artefact spells the config
    # key "watherBreathingRFPerTick"). Its jar files are carried exactly as the others' are.
    "assets/rftoolsutility/models/item/waterbreathing_module.json",
    "assets/rftoolsutility/textures/item/envmodules/waterbreathingmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/waterbreathing_module.json",
    "data/rftoolsutility/recipe/waterbreathing_module.json",
    # Slice 27: the eighth environmental module. The artefact's
    # `createPoisonModule()` is `PotionEffectModule.create("poison", 1, BUFF_POISON,
    # POISON_RFPERTICK.get(), () -> poisonAvailable.get())` — a distinct
    # minecraft:poison potion at amplifier 1 and 0.02 FE/tick/volume. Its jar files are
    # carried exactly as the others' are; the syringe recipe is an inert data kind.
    "assets/rftoolsutility/models/item/poison_module.json",
    "assets/rftoolsutility/textures/item/envmodules/poisonmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/poison_module.json",
    "data/rftoolsutility/recipe/poison_module.json",
    # Slice 28: the ninth environmental module. The artefact's createGlowingModule() is
    # PotionEffectModule.create("glowing", 0, BUFF_GLOWING, GLOWING_RFPERTICK.get()) — a
    # distinct minecraft:glowing potion at 0.001 FE/tick/volume, with no availability flag.
    # The artefact has no strength module, so none is carried. Its jar files are carried
    # exactly as the other modules' are (the syringe recipe is an inert data kind).
    "assets/rftoolsutility/models/item/glowing_module.json",
    "assets/rftoolsutility/textures/item/envmodules/glowingmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/glowing_module.json",
    "data/rftoolsutility/recipe/glowing_module.json",
    # Slice 29: the tenth environmental module. The artefact's createBlindnessModule() is
    # PotionEffectModule.create("blindness", 0, BLINDNESS_RFPERTICK.get()) — a distinct
    # minecraft:blindness potion at 0.01 FE/tick/volume with an availability flag. Its jar
    # files are carried exactly as the other modules' are (the syringe recipe is an inert kind).
    "assets/rftoolsutility/models/item/blindness_module.json",
    "assets/rftoolsutility/textures/item/envmodules/blindnessmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/blindness_module.json",
    "data/rftoolsutility/recipe/blindness_module.json",
    # Slice 30: the eleventh environmental module. The artefact's createSaturationModule() is
    # PotionEffectModule.create("saturation", 0, SATURATION_RFPERTICK.get()) — a distinct
    # minecraft:saturation potion at 0.001 FE/tick/volume, with no availability flag. Its jar
    # files are carried exactly as the other modules' are (the syringe recipe is inert data).
    "assets/rftoolsutility/models/item/saturation_module.json",
    "assets/rftoolsutility/textures/item/envmodules/saturationmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/saturation_module.json",
    "data/rftoolsutility/recipe/saturation_module.json",
    # Slice 34: the saturation+ module. The artefact's createSaturationPlusModule() is
    # PotionEffectModule.create("saturation", 2, BUFF_SATURATIONPLUS,
    # SATURATIONPLUS_RFPERTICK.get()) — the same minecraft:saturation potion as plain
    # saturation at amplifier 2 and 0.003 FE/tick/volume, with no availability flag. Its
    # jar files are carried exactly as haste+'s are (its recipe is a plain crafting_shaped
    # over the moduleplus template, not the syringe kind).
    "assets/rftoolsutility/models/item/saturationplus_module.json",
    "assets/rftoolsutility/textures/item/envmodules/saturationplusmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/saturationplus_module.json",
    "data/rftoolsutility/recipe/saturationplus_module.json",
    # Slice 31: the twelfth environmental module. The artefact's createSlownessModule() is
    # PotionEffectModule.create("slowness", 3, BUFF_SLOWNESS, SLOWNESS_RFPERTICK.get(),
    # () -> slownessAvailable.get()) — a distinct minecraft:slowness potion at amplifier 3
    # and 0.012 FE/tick/volume with an availability flag. Its jar files are carried exactly
    # as the other modules' are (the syringe recipe is an inert data kind).
    "assets/rftoolsutility/models/item/slowness_module.json",
    "assets/rftoolsutility/textures/item/envmodules/slownessmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/slowness_module.json",
    "data/rftoolsutility/recipe/slowness_module.json",
    # Slice 32: the thirteenth environmental module. The artefact's createWeaknessModule() is
    # PotionEffectModule.create("weakness", 1, BUFF_WEAKNESS, WEAKNESS_RFPERTICK.get(),
    # () -> weaknessAvailable.get()) — a distinct minecraft:weakness potion at amplifier 1
    # and 0.01 FE/tick/volume with an availability flag. Its jar files are carried exactly
    # as the other modules' are (the syringe recipe is an inert data kind).
    "assets/rftoolsutility/models/item/weakness_module.json",
    "assets/rftoolsutility/textures/item/envmodules/weaknessmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/weakness_module.json",
    "data/rftoolsutility/recipe/weakness_module.json",
    # Slice 36: the featherfalling module. The artefact's createFeatherfallingModule() is
    # BuffEModule.create(BUFF_FEATHERFALLING, FEATHERFALLING_RFPERTICK.get()) — a player
    # buff, not a potion effect, at 0.001 FE/tick/volume with no availability flag. Its jar
    # files are carried exactly as the other modules' are (the syringe recipe is inert data).
    "assets/rftoolsutility/models/item/featherfalling_module.json",
    "assets/rftoolsutility/textures/item/envmodules/featherfallingmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/featherfalling_module.json",
    "data/rftoolsutility/recipe/featherfalling_module.json",
    # Slice 37: the featherfallingplus module. The artefact's
    # createFeatherfallingPlusModule() is BuffEModule.create(BUFF_FEATHERFALLINGPLUS,
    # FEATHERFALLINGPLUS_RFPERTICK.get()) — a player buff, not a potion effect, at
    # 0.003 FE/tick/volume with no availability flag. Its jar files are carried exactly
    # as featherfalling's are (the crafting_shaped recipe is inert data).
    "assets/rftoolsutility/models/item/featherfallingplus_module.json",
    "assets/rftoolsutility/textures/item/envmodules/featherfallingplusmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/featherfallingplus_module.json",
    "data/rftoolsutility/recipe/featherfallingplus_module.json",
    # Slice 38: the flight module. The artefact's createFlightModule() is
    # BuffEModule.create(BUFF_FLIGHT, FLIGHT_RFPERTICK.get()) — a player buff, not a
    # potion effect, at 0.004 FE/tick/volume with no availability flag. Its jar
    # files are carried exactly as the other modules' are (the syringe recipe over
    # a ghast syringe is inert data).
    "assets/rftoolsutility/models/item/flight_module.json",
    "assets/rftoolsutility/textures/item/envmodules/flightmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/flight_module.json",
    "data/rftoolsutility/recipe/flight_module.json",
    # Slice 39: the noteleport module. The artefact's createNoteleportModule() is
    # BuffEModule-style NoTeleportEModule at 0.002 FE/tick/volume with no availability
    # flag. Its jar files are carried exactly as the other modules' are (the syringe
    # recipe over an enderman syringe is inert data).
    "assets/rftoolsutility/models/item/noteleport_module.json",
    "assets/rftoolsutility/textures/item/envmodules/noteleportmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/noteleport_module.json",
    "data/rftoolsutility/recipe/noteleport_module.json",
    # Slice 40: the peaceful module (the last BuffEModule). The artefact's
    # createPeacefulModule() is PeacefulEModule at the declared 0.001
    # FE/tick/volume. Its jar files are carried exactly as the other modules'
    # are (the syringe recipe over an iron-golem syringe is inert data).
    "assets/rftoolsutility/models/item/peaceful_module.json",
    "assets/rftoolsutility/textures/item/envmodules/peacefulmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/peaceful_module.json",
    "data/rftoolsutility/recipe/peaceful_module.json",
    # Slice 41: the charged porter. Its jar item model keys nine frames on the
    # `rftoolsutility:charge` item property (a client override); the port carries
    # the base texture and generates a plain handheld model below (the overrides
    # are dropped — recorded deviation). The recipe's `c:ender_pearls` tag and
    # 1.21.1 item objects are upgraded to 26.3's ingredient form below.
    "assets/rftoolsutility/textures/item/chargedporteriteml0.png",
    "data/rftoolsutility/advancement/recipes/misc/charged_porter.json",
    "data/rftoolsutility/recipe/charged_porter.json",
    # Slice 42: the advanced charged porter. Same shape as its basic sibling: the jar
    # model keys nine frames on the charge property (dropped, recorded deviation), the
    # base texture is carried, and the recipe's `mcjtylib:copy_components` wrapper is
    # unwrapped to its inner shaped recipe below (the component copy is not carried —
    # recorded deviation).
    "assets/rftoolsutility/textures/item/advchargedporteriteml0.png",
    "data/rftoolsutility/advancement/recipes/misc/advanced_charged_porter.json",
    "data/rftoolsutility/recipe/advanced_charged_porter.json",
    # Slice 43: the syringe. The jar's item model keys six frames on the
    # `rftoolsutility:level` item property (a client override); the port carries
    # the base texture and generates a plain handheld model below (the overrides
    # are dropped — recorded deviation). Its recipe's `c:ingots/iron` tag is
    # upgraded to 26.3's ingredient form below.
    "assets/rftoolsutility/textures/item/syringeitem0.png",
    "data/rftoolsutility/advancement/recipes/misc/syringe.json",
    "data/rftoolsutility/recipe/syringe.json",
    # Slice 44: the teleport probe. The jar ships its texture and handheld
    # model but no recipe, advancement or lang key (upstream it is
    # uncraftable); the model is generated below in the jar's own shape and
    # the lang line is set from the GUI title (recorded adaptation).
    "assets/rftoolsutility/textures/item/teleportprobeitem.png",
    # Slice 47: the screen block and its text module. The screen's cube model
    # names rftoolsbase base textures (re-pointed below like the analyzer's);
    # its horizfacing blockstate is carried as the analyzer's is (the
    # iron-block template drops the states, recorded deviation).
    "assets/rftoolsutility/blockstates/screen.json",
    "assets/rftoolsutility/models/block/screen.json",
    "assets/rftoolsutility/models/item/screen.json",
    "assets/rftoolsutility/textures/block/screenframe_icon.png",
    "data/rftoolsutility/advancement/recipes/misc/screen.json",
    "data/rftoolsutility/recipe/screen.json",
    "data/rftoolsutility/loot_table/blocks/screen.json",
    "assets/rftoolsutility/models/item/text_module.json",
    "assets/rftoolsutility/textures/item/modules/textmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/text_module.json",
    "data/rftoolsutility/recipe/text_module.json",
    # Slice 48: the screen controller block (its cube names the same
    # rftoolsbase base textures, re-pointed below).
    "assets/rftoolsutility/blockstates/screen_controller.json",
    "assets/rftoolsutility/models/block/screen_controller.json",
    "assets/rftoolsutility/models/item/screen_controller.json",
    "assets/rftoolsutility/textures/block/machinescreencontroller.png",
    "data/rftoolsutility/advancement/recipes/misc/screen_controller.json",
    "data/rftoolsutility/recipe/screen_controller.json",
    "data/rftoolsutility/loot_table/blocks/screen_controller.json",
    # Slice 49: the hitblock's blockstate (it reuses the screen model); the
    # jar ships no item model, recipe or lang key for it.
    "assets/rftoolsutility/blockstates/screen_hitblock.json",
    # Slice 50: the screen link item and the tablet screen item. The link
    # item's recipe is carried; the tablet has no recipe upstream (it is
    # assembled around a tablet base) — carried model/texture/lang only.
    "assets/rftoolsutility/models/item/screen_link.json",
    "assets/rftoolsutility/models/item/tablet_screen.json",
    "assets/rftoolsutility/textures/item/screen_link.png",
    "assets/rftoolsutility/textures/item/tablet_screen.png",
    "data/rftoolsutility/advancement/recipes/misc/screen_link.json",
    "data/rftoolsutility/recipe/screen_link.json",
    # Slice 51: the redstone screen module (its model, texture, recipe and advancement;
    # the screen item definitions are generated below as every item's are).
    "assets/rftoolsutility/models/item/redstone_module.json",
    "assets/rftoolsutility/textures/item/modules/redstonemoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/redstone_module.json",
    "data/rftoolsutility/recipe/redstone_module.json",
    # Slice 52: the clock screen module (its model, texture, recipe and advancement;
    # the screen item definitions are generated below as every item's are).
    "assets/rftoolsutility/models/item/clock_module.json",
    "assets/rftoolsutility/textures/item/modules/clockmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/clock_module.json",
    "data/rftoolsutility/recipe/clock_module.json",
    # Slice 53: the counter screen module (its model, texture, recipe and advancement;
    # the screen item definitions are generated below as every item's are).
    "assets/rftoolsutility/models/item/counter_module.json",
    "assets/rftoolsutility/textures/item/modules/countermoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/counter_module.json",
    "data/rftoolsutility/recipe/counter_module.json",
    # Slice 61: the counter plus screen module (the same module with the plus flag:
    # always active, five times the charge). Its model, texture, recipe and
    # advancement, as the counter module's.
    "assets/rftoolsutility/models/item/counterplus_module.json",
    "assets/rftoolsutility/textures/item/modules/counterplusmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/counterplus_module.json",
    "data/rftoolsutility/recipe/counterplus_module.json",
    # Slice 54: the energy screen module (its model, texture, recipe and advancement;
    # the screen item definitions are generated below as every item's are).
    "assets/rftoolsutility/models/item/energy_module.json",
    "assets/rftoolsutility/textures/item/modules/energymoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/energy_module.json",
    "data/rftoolsutility/recipe/energy_module.json",
    # Slice 59: the energy plus screen module (the same module with the plus flag:
    # always active, five times the charge). Its model, texture, recipe and
    # advancement, as the energy module's.
    "assets/rftoolsutility/models/item/energyplus_module.json",
    "assets/rftoolsutility/textures/item/modules/energyplusmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/energyplus_module.json",
    "data/rftoolsutility/recipe/energyplus_module.json",
    # Slice 55: the fluid screen module (its model, texture, recipe and advancement;
    # the screen item definitions are generated below as every item's are).
    "assets/rftoolsutility/models/item/fluid_module.json",
    "assets/rftoolsutility/textures/item/modules/fluidmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/fluid_module.json",
    "data/rftoolsutility/recipe/fluid_module.json",
    # Slice 60: the fluid plus screen module (the same module with the plus flag:
    # always active, five times the charge). Its model, texture, recipe and
    # advancement, as the fluid module's.
    "assets/rftoolsutility/models/item/fluidplus_module.json",
    "assets/rftoolsutility/textures/item/modules/fluidplusmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/fluidplus_module.json",
    "data/rftoolsutility/recipe/fluidplus_module.json",
    # Slice 56: the inventory screen module (its model, texture, recipe and advancement;
    # the screen item definitions are generated below as every item's are).
    "assets/rftoolsutility/models/item/inventory_module.json",
    "assets/rftoolsutility/textures/item/modules/inventorymoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/inventory_module.json",
    "data/rftoolsutility/recipe/inventory_module.json",
    # Slice 62: the inventory plus screen module (the same module with the plus
    # flag: always active, five times the charge). Its model, texture, recipe
    # and advancement, as the inventory module's.
    "assets/rftoolsutility/models/item/inventoryplus_module.json",
    "assets/rftoolsutility/textures/item/modules/inventoryplusmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/inventoryplus_module.json",
    "data/rftoolsutility/recipe/inventoryplus_module.json",
    # Slice 57: the machine information screen module (its model, texture, recipe and
    # advancement; the screen item definitions are generated below as every item's are).
    "assets/rftoolsutility/models/item/machineinformation_module.json",
    "assets/rftoolsutility/textures/item/modules/machineinformationmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/machineinformation_module.json",
    "data/rftoolsutility/recipe/machineinformation_module.json",
    # Slice 58: the button screen module (its model, texture, recipe and advancement;
    # the screen item definitions are generated below as every item's are).
    "assets/rftoolsutility/models/item/button_module.json",
    "assets/rftoolsutility/textures/item/modules/buttonmoduleitem.png",
    "data/rftoolsutility/advancement/recipes/misc/button_module.json",
    "data/rftoolsutility/recipe/button_module.json",
    # Slice 46: the module templates the syringe module recipes consume
    # (`module_template` plain, `moduleplus_template` for the plus modules).
    # Their own shaped recipes need rftoolsbase items the parent port's items
    # provide incompletely here (the machine_frame precedent); the items,
    # models and textures are carried, the crafts stay uncraftable in a
    # standalone game and the harness gives the template.
    "assets/rftoolsutility/textures/item/envmodules/moduletemplate.png",
    "assets/rftoolsutility/textures/item/envmodules/moduletemplateplus.png",
    "data/rftoolsutility/advancement/recipes/misc/module_template.json",
    "data/rftoolsutility/advancement/recipes/misc/moduleplus_template.json",
    "data/rftoolsutility/recipe/module_template.json",
    "data/rftoolsutility/recipe/moduleplus_template.json",
    # Slice 63: the redstone information item, the channel click's item half. Its model
    # and texture; the item definition is generated below as every item's is. Its recipe
    # is carried only if an in-game craft proves it (the crafter leg, see notes.md).
    "assets/rftoolsutility/models/item/redstone_information.json",
    "assets/rftoolsutility/textures/item/redstone_information.png",
]
# Slice 8: the jar's `living/*` item tags, byte for byte. A spawner recipe's empty `object` is
# upstream's "living?" form, and these tags are the yield a living item carries
# (`SpawnerRecipes.MobSpawnAmount.match`); the beamer reads them through the game's tag table.
CARRIED_TAGS = [
    "data/rftoolsutility/tags/item/living/living.json",
    "data/rftoolsutility/tags/item/living/highyield.json",
    "data/rftoolsutility/tags/item/living/averageyield.json",
    "data/rftoolsutility/tags/item/living/lowyield.json",
]
# Slice 4: the jar's mob recipes (`SpawnerModule`'s datagen), carried **byte for byte**. Their
# `type` is `rftoolsutility:spawner`, a type the port's own crafting kind reads; the 1.21.1
# `item1..3.object` forms are upstream's matter *ingredients* and are never parsed as
# ingredients here (only the `amount` of each is read), so 26.3's ingredient form does not apply
# and rewriting them would change the file the licence evidence points at.
MOB_RECIPE_PREFIX = "data/rftoolsutility/recipe/minecraft_"
# The tank's own block models name RFToolsBase's machine base textures; the port
# ships them under its own namespace so the one `.hnmod` needs no other content.
BASE_TEXTURES = [
    "assets/rftoolsbase/textures/block/base/machinebottom.png",
    "assets/rftoolsbase/textures/block/base/machineside.png",
    "assets/rftoolsbase/textures/block/base/machinetop.png",
]
# The jar's inventory model, re-pointed at this namespace's copy of the base
# textures (it names `rftoolsbase:block/base/…`).
INVENTORY_MODEL = "assets/rftoolsutility/models/block/tank_inventory.json"
# The crafter's own cube models, re-pointed the same way (one per tier).
CRAFTER_MODELS = [
    "assets/rftoolsutility/models/block/crafter1.json",
    "assets/rftoolsutility/models/block/crafter2.json",
    "assets/rftoolsutility/models/block/crafter3.json",
]
# The spawner's own cube model, re-pointed the same way.
SPAWNER_MODEL = "assets/rftoolsutility/models/block/spawner.json"
# Slice 9: the transmitter's and receiver's cube models name `rftoolsbase:` base textures.
TELEPORTER_MODELS = [
    "assets/rftoolsutility/models/block/matter_transmitter.json",
    "assets/rftoolsutility/models/block/matter_receiver.json",
    "assets/rftoolsutility/models/block/matter_booster.json",
    # Slice 10: the analyzer's cube names `rftoolsbase:` machine base textures.
    "assets/rftoolsutility/models/block/destination_analyzer.json",
    # Slice 47: the screen's cube names the same base textures.
    "assets/rftoolsutility/models/block/screen.json",
    # Slice 48: the controller's cube likewise.
    "assets/rftoolsutility/models/block/screen_controller.json",
    # Slice 11: the four sensor cube models name `rftoolsbase:` machine base textures.
    "assets/rftoolsutility/models/block/sensor_0.json",
    "assets/rftoolsutility/models/block/sensor_1.json",
    "assets/rftoolsutility/models/block/sensor_2.json",
    "assets/rftoolsutility/models/block/sensor_3.json",
    # Slice 12: the four sequencer slab models name the same `rftoolsbase:` base textures.
    "assets/rftoolsutility/models/block/sequencer_0.json",
    "assets/rftoolsutility/models/block/sequencer_1.json",
    "assets/rftoolsutility/models/block/sequencer_2.json",
    "assets/rftoolsutility/models/block/sequencer_3.json",
    # Slice 13: the four timer slab models name the same `rftoolsbase:` base textures.
    "assets/rftoolsutility/models/block/timer_0.json",
    "assets/rftoolsutility/models/block/timer_1.json",
    "assets/rftoolsutility/models/block/timer_2.json",
    "assets/rftoolsutility/models/block/timer_3.json",
    # Slice 14: the four counter slab models name the same `rftoolsbase:` base textures.
    "assets/rftoolsutility/models/block/counter_0.json",
    "assets/rftoolsutility/models/block/counter_1.json",
    "assets/rftoolsutility/models/block/counter_2.json",
    "assets/rftoolsutility/models/block/counter_3.json",
    # Slice 15: the four analog slab models name the same `rftoolsbase:` base textures.
    "assets/rftoolsutility/models/block/analog_0.json",
    "assets/rftoolsutility/models/block/analog_1.json",
    "assets/rftoolsutility/models/block/analog_2.json",
    "assets/rftoolsutility/models/block/analog_3.json",
    # Slice 16: the four logic slab models name the same `rftoolsbase:` base textures.
    "assets/rftoolsutility/models/block/logic_0.json",
    "assets/rftoolsutility/models/block/logic_1.json",
    "assets/rftoolsutility/models/block/logic_2.json",
    "assets/rftoolsutility/models/block/logic_3.json",
    # Slice 17: the four inventory-checker slab models name the same base textures.
    "assets/rftoolsutility/models/block/invchecker_0.json",
    "assets/rftoolsutility/models/block/invchecker_1.json",
    "assets/rftoolsutility/models/block/invchecker_2.json",
    "assets/rftoolsutility/models/block/invchecker_3.json",
    # Slice 18: the eight redstone pair slab models name the same base textures.
    "assets/rftoolsutility/models/block/redstone_transmitter_0.json",
    "assets/rftoolsutility/models/block/redstone_transmitter_1.json",
    "assets/rftoolsutility/models/block/redstone_transmitter_2.json",
    "assets/rftoolsutility/models/block/redstone_transmitter_3.json",
    "assets/rftoolsutility/models/block/redstone_receiver_0.json",
    "assets/rftoolsutility/models/block/redstone_receiver_1.json",
    "assets/rftoolsutility/models/block/redstone_receiver_2.json",
    "assets/rftoolsutility/models/block/redstone_receiver_3.json",
    # Slice 19: the four wire slab models name the same base textures.
    "assets/rftoolsutility/models/block/wire_0.json",
    "assets/rftoolsutility/models/block/wire_1.json",
    "assets/rftoolsutility/models/block/wire_2.json",
    "assets/rftoolsutility/models/block/wire_3.json",
    # Slice 20: the controller's multipart cube names `rftoolsbase:` machine base textures.
    "assets/rftoolsutility/models/block/environmental_controller.json",
    # Slice 68: the dialing device's cube and the simple dialer's four slab models name the
    # same `rftoolsbase:` machine base textures.
    "assets/rftoolsutility/models/block/dialing_device.json",
    "assets/rftoolsutility/models/block/simple_dialer_0.json",
    "assets/rftoolsutility/models/block/simple_dialer_1.json",
    "assets/rftoolsutility/models/block/simple_dialer_2.json",
    "assets/rftoolsutility/models/block/simple_dialer_3.json",
]
# The teleporter family's three blocks (McJtyLib `STANDARD_IRON`; the booster is
# `.strength(2, 6)`). The transmitter and receiver carry a block entity; the booster is a plain
# facing marker (its six-way `facing` is cosmetic — the effect is adjacency — so the full-cube
# iron-block template drops the rotation).
TELEPORTER_BLOCK = {
    "template": "minecraft:iron_block",
    "properties": {
        "hardness": 2.0,
        "explosion_resistance": 2.0,
        "requires_tool": True,
        "sounds": "minecraft:iron_block",
        "occludes": True,
    },
    "item": True,
}

# `TankTE.createBlock` on McJtyLib's `BlockBuilder.STANDARD_IRON`: strength 2.0,
# correct tool for drops, metal sound. `minecraft:iron_block` is a full cube
# with no state of its own; the tank adds the fill level the jar's model loader
# read from the block entity. Since API 129 a mod block entity needs no
# block-entity template.
BLOCK = {
    "template": "minecraft:iron_block",
    "menu": f"{MOD}:tank",
    "properties": {
        "hardness": 2.0,
        "explosion_resistance": 2.0,
        "requires_tool": True,
        "sounds": "minecraft:iron_block",
        "occludes": True,
    },
    "state_properties": {
        "level": {"type": "enum", "values": [str(level) for level in range(9)]}
    },
    "default_state": {"level": "0"},
}

# Upstream's own item group (`itemGroup.rftoolsutility`), this slice's items.
TAB = {
    "title": "itemGroup.rftoolsutility",
    "icon": f"{MOD}:tank",
    "items": [
        f"{MOD}:tank",
        f"{MOD}:crafter1",
        f"{MOD}:crafter2",
        f"{MOD}:crafter3",
        f"{MOD}:spawner",
        f"{MOD}:matter_beamer",
        f"{MOD}:matter_transmitter",
        f"{MOD}:matter_receiver",
        f"{MOD}:matter_booster",
        f"{MOD}:destination_analyzer",
        f"{MOD}:dialing_device",
        f"{MOD}:simple_dialer",
        f"{MOD}:sensor",
        f"{MOD}:sequencer",
        f"{MOD}:timer",
        f"{MOD}:counter",
        f"{MOD}:analog",
        f"{MOD}:logic",
        f"{MOD}:invchecker",
        f"{MOD}:redstone_transmitter",
        f"{MOD}:redstone_receiver",
        f"{MOD}:wire",
        f"{MOD}:environmental_controller",
        f"{MOD}:regeneration_module",
        f"{MOD}:regenerationplus_module",
        f"{MOD}:haste_module",
        f"{MOD}:hasteplus_module",
        f"{MOD}:speed_module",
        f"{MOD}:speedplus_module",
        f"{MOD}:nightvision_module",
        f"{MOD}:luck_module",
        f"{MOD}:waterbreathing_module",
        f"{MOD}:poison_module",
        f"{MOD}:glowing_module",
        f"{MOD}:blindness_module",
        f"{MOD}:saturation_module",
        f"{MOD}:saturationplus_module",
        f"{MOD}:slowness_module",
        f"{MOD}:weakness_module",
        f"{MOD}:featherfalling_module",
        f"{MOD}:featherfallingplus_module",
        f"{MOD}:flight_module",
        f"{MOD}:noteleport_module",
        f"{MOD}:peaceful_module",
        f"{MOD}:charged_porter",
        f"{MOD}:advanced_charged_porter",
        f"{MOD}:syringe",
        f"{MOD}:teleport_probe",
        f"{MOD}:module_template",
        f"{MOD}:moduleplus_template",
        f"{MOD}:screen",
        f"{MOD}:text_module",
        f"{MOD}:screen_controller",
        f"{MOD}:screen_hitblock",
        f"{MOD}:screen_link",
        f"{MOD}:tablet_screen",
        f"{MOD}:redstone_module",
        f"{MOD}:clock_module",
        f"{MOD}:counter_module",
        f"{MOD}:counterplus_module",
        f"{MOD}:energy_module",
        f"{MOD}:energyplus_module",
        f"{MOD}:fluid_module",
        f"{MOD}:fluidplus_module",
        f"{MOD}:inventory_module",
        f"{MOD}:inventoryplus_module",
        f"{MOD}:machineinformation_module",
        f"{MOD}:button_module",
        f"{MOD}:redstone_information",
    ],
}

# The crafter's three tiers (`CrafterModule.CRAFTER1..3`): the same block, container and block
# entity with 2, 4 or 8 recipe slots. The jar's lang lines say the count ("can handle up to
# 2/4/8 recipes at once"), which is where `runtime::CrafterTier::recipes` reads it from.
CRAFTER_TIERS = ["crafter1", "crafter2", "crafter3"]

# `CrafterBlock` on McJtyLib's `BlockBuilder.STANDARD_IRON` with `ironPickaxeTags()`: strength
# 2.0, correct tool for drops, metal sound. Upstream orients the block in six directions
# (`orientedBlock`); the content schema takes a block's states and placement rule from its
# vanilla template, and the full-cube, block-entity-free, no-menu template whose horizontal
# `facing` placement is measured on a content block is `minecraft:white_glazed_terracotta`
# (`bibliocraft`'s four blocks), so the crafter faces the four horizontal directions. The
# jar's own blockstate keeps its rotations for those four.
CRAFTER_BLOCK = {
    "template": "minecraft:white_glazed_terracotta",
    "properties": {
        "hardness": 2.0,
        "explosion_resistance": 2.0,
        "requires_tool": True,
        "sounds": "minecraft:iron_block",
        "occludes": True,
    },
    "item": True,
}

# The jar's blockstate rotations for the four horizontal facings (its `orientedBlock`): the
# front is the model's north face.
CRAFTER_FACINGS = {
    "north": {},
    "east": {"y": 90},
    "south": {"y": 180},
    "west": {"y": 270},
}

# `SpawnerTileEntity.createBlock` on McJtyLib's `BlockBuilder.STANDARD_IRON`: the tank's and the
# crafter's own properties. Upstream orients the block in six directions
# (`orientedBlock`), and the content schema takes a block's states and placement rule from its
# vanilla template, so the spawner borrows the crafter's measured full-cube, no-block-entity,
# no-menu template with a four-way horizontal `facing`.
SPAWNER_BLOCK = {
    "template": "minecraft:white_glazed_terracotta",
    "properties": {
        "hardness": 2.0,
        "explosion_resistance": 2.0,
        "requires_tool": True,
        "sounds": "minecraft:iron_block",
        "occludes": True,
    },
    "item": True,
}

# The jar's own blockstate rotations (`spawner.json`), kept for the four horizontal facings.
SPAWNER_FACINGS = CRAFTER_FACINGS

# `MatterBeamerBlock` on McJtyLib's `BlockBuilder.STANDARD_IRON` with `.infusable()`: the same
# properties every machine carries, no rotation (`RotationType.NONE`) and the one state upstream
# adds, `BlockStateProperties.LIT` — the jar's blockstate keys its two models on it. The template
# is the tank's full cube; a mod block entity needs no block-entity template since API 129.
BEAMER_BLOCK = {
    "template": "minecraft:iron_block",
    "properties": {
        "hardness": 2.0,
        "explosion_resistance": 2.0,
        "requires_tool": True,
        "sounds": "minecraft:iron_block",
        "occludes": True,
    },
    "state_properties": {
        "lit": {"type": "enum", "values": ["false", "true"]}
    },
    "default_state": {"lit": "false"},
    "item": True,
}

# `SensorTileEntity.createBlock` on McJtyLib's `BlockBuilder.STANDARD_IRON`. The jar's slab has 24
# `logic_facing` states, which the content schema cannot take from a vanilla template; like the
# analyzer's cosmetic facing, the input side is a saved setting written by the harness command.
# The one state the port needs is `signal`, the cache the redstone hook reads (`BlockPart::
# block_signal` asks very often and must not read the world).
SENSOR_BLOCK = {
    "template": "minecraft:iron_block",
    "properties": {
        "hardness": 2.0,
        "explosion_resistance": 2.0,
        "requires_tool": True,
        "sounds": "minecraft:iron_block",
        "occludes": True,
    },
    "state_properties": {
        "signal": {"type": "enum", "values": ["0", "1"]}
    },
    "default_state": {"signal": "0"},
    "item": True,
}

# `SequencerTileEntity.createBlock` on the same McJtyLib `STANDARD_IRON` builder as the sensor's,
# so the full-cube iron-block template and the generated `signal` state are identical. The 24
# `logic_facing` slab rotations and the GUI that wrote the mode/pattern are replaced by the saved
# setting and `/rftoolsutility sequencer-set`.
SEQUENCER_BLOCK = {
    "template": "minecraft:iron_block",
    "properties": {
        "hardness": 2.0,
        "explosion_resistance": 2.0,
        "requires_tool": True,
        "sounds": "minecraft:iron_block",
        "occludes": True,
    },
    "state_properties": {
        "signal": {"type": "enum", "values": ["0", "1"]}
    },
    "default_state": {"signal": "0"},
    "item": True,
}

# `TimerTileEntity.createBlock` uses the same McJtyLib `STANDARD_IRON` builder as the sensor's,
# so the full-cube iron-block template and the generated `signal` state are identical. The jar's
# 24 `logic_facing` slab rotations and the delay/pauses GUI are replaced by the saved input side
# and `/rftoolsutility timer-set`.
TIMER_BLOCK = {
    "template": "minecraft:iron_block",
    "properties": {
        "hardness": 2.0,
        "explosion_resistance": 2.0,
        "requires_tool": True,
        "sounds": "minecraft:iron_block",
        "occludes": True,
    },
    "state_properties": {
        "signal": {"type": "enum", "values": ["0", "1"]}
    },
    "default_state": {"signal": "0"},
    "item": True,
}

# `CounterTileEntity.createBlock` uses the same McJtyLib `STANDARD_IRON` builder as its three
# logic siblings, so the full-cube iron-block template and the generated `signal` state are
# identical. The jar's 24 `logic_facing` slab rotations and the limit GUI are replaced by the
# saved input side and `/rftoolsutility counter-set`.
COUNTER_BLOCK = {
    "template": "minecraft:iron_block",
    "properties": {
        "hardness": 2.0,
        "explosion_resistance": 2.0,
        "requires_tool": True,
        "sounds": "minecraft:iron_block",
        "occludes": True,
    },
    "state_properties": {
        "signal": {"type": "enum", "values": ["0", "1"]}
    },
    "default_state": {"signal": "0"},
    "item": True,
}

# `AnalogTileEntity.createBlock` uses the same McJtyLib `STANDARD_IRON` builder as its logic
# siblings, so the full-cube iron-block template is identical. Unlike them, its computed output is
# an arbitrary 0..15 strength (not a 15/0 latch), so the cached `signal` state has 16 values and the
# redstone hook reports that exact number. The jar's 24 `logic_facing` rotations and the GUI that
# wrote the six arithmetic fields are replaced by the saved input side and `/rftoolsutility
# analog-set`.
ANALOG_BLOCK = {
    "template": "minecraft:iron_block",
    "properties": {
        "hardness": 2.0,
        "explosion_resistance": 2.0,
        "requires_tool": True,
        "sounds": "minecraft:iron_block",
        "occludes": True,
    },
    "state_properties": {
        "signal": {"type": "enum", "values": [str(level) for level in range(16)]}
    },
    "default_state": {"signal": "0"},
    "item": True,
}

# `ThreeLogicTileEntity.createBlock` uses the same McJtyLib `STANDARD_IRON` builder as its logic
# siblings, so the full-cube iron-block template and the generated `signal` state are identical.
# Its output is a 15/0 latch chosen from the eight-cell truth table, so the cache has two values,
# like the sensor's and the counter's. The jar's 24 `logic_facing` rotations and the truth-table
# editor GUI are replaced by the saved input side and `/rftoolsutility logic-set`.
LOGIC_BLOCK = {
    "template": "minecraft:iron_block",
    "properties": {
        "hardness": 2.0,
        "explosion_resistance": 2.0,
        "requires_tool": True,
        "sounds": "minecraft:iron_block",
        "occludes": True,
    },
    "state_properties": {
        "signal": {"type": "enum", "values": ["0", "1"]}
    },
    "default_state": {"signal": "0"},
    "item": True,
}

# `InvCheckerTileEntity.createBlock` is another `LogicSlabBlock` on McJtyLib's `STANDARD_IRON`,
# so the full-cube iron-block template and the generated 15/0 `signal` state are the same as its
# logic siblings'. The jar's 24 `logic_facing` slab rotations and `GuiInvChecker` are replaced by
# the saved input side and `/rftoolsutility invchecker-set`.
INVCHECKER_BLOCK = {
    "template": "minecraft:iron_block",
    "properties": {
        "hardness": 2.0,
        "explosion_resistance": 2.0,
        "requires_tool": True,
        "sounds": "minecraft:iron_block",
        "occludes": True,
    },
    "state_properties": {
        "signal": {"type": "enum", "values": ["0", "1"]}
    },
    "default_state": {"signal": "0"},
    "item": True,
}

# `RedstoneTransmitterTileEntity` is a LogicSlabBlock on McJtyLib's `STANDARD_IRON`, but it is a
# redstone sink — it has no `setRedstoneState`, so no `signal` state is needed. The jar's 24
# `logic_facing` rotations are replaced by the saved input side `/rftoolsutility redstone-set`.
RED_TX_BLOCK = {
    "template": "minecraft:iron_block",
    "properties": {
        "hardness": 2.0,
        "explosion_resistance": 2.0,
        "requires_tool": True,
        "sounds": "minecraft:iron_block",
        "occludes": True,
    },
    "item": True,
}

# `RedstoneReceiverTileEntity.tickServer` hands `checkOutput()` to `setRedstoneState`: digital
# mode emits 15 and analog mode preserves the transmitter's exact 0..15 strength, so the cached
# state has all sixteen values, like the analog's (unlike its 15/0 logic siblings).
RED_RX_BLOCK = {
    "template": "minecraft:iron_block",
    "properties": {
        "hardness": 2.0,
        "explosion_resistance": 2.0,
        "requires_tool": True,
        "sounds": "minecraft:iron_block",
        "occludes": True,
    },
    "state_properties": {
        "signal": {"type": "enum", "values": [str(level) for level in range(16)]}
    },
    "default_state": {"signal": "0"},
    "item": True,
}

# `WireTileEntity.createBlock` is a LogicSlabBlock on the same `STANDARD_IRON` builder. The wire
# passes an exact 0..15 strength, so the cache has sixteen values like the analog's; unlike its
# siblings it also needs its input side in the *state* (not only the saved compound), because
# `BlockPart::block_signal` gets the block state and cannot read block-entity data. The jar's 24
# `logic_facing` rotations are replaced by four horizontal `wire_facing` values, written by
# `/rftoolsutility wire-set` in place of the GUI.
WIRE_BLOCK = {
    "template": "minecraft:iron_block",
    "properties": {
        "hardness": 2.0,
        "explosion_resistance": 2.0,
        "requires_tool": True,
        "sounds": "minecraft:iron_block",
        "occludes": True,
    },
    "state_properties": {
        "signal": {"type": "enum", "values": [str(level) for level in range(16)]},
        "wire_facing": {"type": "enum", "values": ["north", "south", "east", "west"]},
    },
    "default_state": {"signal": "0", "wire_facing": "north"},
    "item": True,
}

# The jar's recipes name `c:` convention tags the prepared 26.3 root does not
# ship (it ships `minecraft` tags only), and an unknown tag is an empty
# ingredient. These are the smallest honest memberships, the same ones this
# campaign's `rftoolsbase` port declares for the same two tags.
CONVENTION_TAGS = {
    "ingots/iron": ["minecraft:iron_ingot"],
    "glass_blocks": ["minecraft:glass", "minecraft:tinted_glass"],
    # Slice 4, the spawner's own recipe (`data/rftoolsutility/recipe/spawner.json`).
    "bones": ["minecraft:bone"],
    "rods/blaze": ["minecraft:blaze_rod"],
    "ender_pearls": ["minecraft:ender_pearl"],
    # Slice 11, the sensor's own recipe (`data/rftoolsutility/recipe/sensor.json`).
    "gems/quartz": ["minecraft:quartz"],
    # Slice 17, the inventory checker's own recipe (`c:chests`).
    "chests": ["minecraft:chest"],
    # Slice 51, the redstone screen module's own recipe (`c:dyes/black`).
    "dyes/black": ["minecraft:black_dye"],
    # Slice 54 found it missing: the screen link item's recipe (`c:glass_panes`)
    # is loaded at server start and an unresolved tag logs "invalid ingredient"
    # (and drops the recipe set it belongs with). The 26.3 root ships no c:
    # tags, so the smallest honest membership is the vanilla pane.
    "glass_panes": ["minecraft:glass_pane"],
    # Slice 59, the energy plus module's own recipe (`c:ingots/gold`): the same
    # smallest honest membership the iron ingot tag carries.
    "ingots/gold": ["minecraft:gold_ingot"],
}

# The jar's lang lines for the tank, the crafter tiers, the spawner and the matter beamer,
# verbatim.
LANG_KEYS = [
    "itemGroup.rftoolsutility",
    "block.rftoolsutility.tank",
    "block.rftoolsutility.crafter1",
    "block.rftoolsutility.crafter2",
    "block.rftoolsutility.crafter3",
    "block.rftoolsutility.spawner",
    "block.rftoolsutility.matter_beamer",
    "block.rftoolsutility.matter_transmitter",
    "block.rftoolsutility.matter_receiver",
    "block.rftoolsutility.matter_booster",
    "block.rftoolsutility.destination_analyzer",
    "block.rftoolsutility.dialing_device",
    "message.rftoolsutility.dialing_device.header",
    "message.rftoolsutility.dialing_device.gold",
    "block.rftoolsutility.simple_dialer",
    "message.rftoolsutility.simple_dialer.header",
    "message.rftoolsutility.simple_dialer.transmitter",
    "message.rftoolsutility.simple_dialer.receiver",
    "message.rftoolsutility.simple_dialer.once",
    "block.rftoolsutility.sensor",
    "message.rftoolsutility.sensor.header",
    "block.rftoolsutility.sequencer",
    "message.rftoolsutility.sequencer.header",
    "block.rftoolsutility.timer",
    "message.rftoolsutility.timer.header",
    "block.rftoolsutility.counter",
    "message.rftoolsutility.counter.header",
    "block.rftoolsutility.analog",
    "message.rftoolsutility.analog.header",
    "block.rftoolsutility.logic",
    "message.rftoolsutility.logic.header",
    "block.rftoolsutility.invchecker",
    "message.rftoolsutility.invchecker.header",
    "block.rftoolsutility.redstone_transmitter",
    "message.rftoolsutility.redstone_transmitter.header",
    "block.rftoolsutility.redstone_receiver",
    "message.rftoolsutility.redstone_receiver.header",
    "block.rftoolsutility.wire",
    "message.rftoolsutility.wire.header",
    "block.rftoolsutility.environmental_controller",
    "item.rftoolsutility.regeneration_module",
    "item.rftoolsutility.regenerationplus_module",
    "item.rftoolsutility.haste_module",
    "item.rftoolsutility.hasteplus_module",
    "item.rftoolsutility.speed_module",
    "item.rftoolsutility.speedplus_module",
    "item.rftoolsutility.nightvision_module",
    "item.rftoolsutility.luck_module",
    "item.rftoolsutility.waterbreathing_module",
    "item.rftoolsutility.poison_module",
    "item.rftoolsutility.glowing_module",
    "item.rftoolsutility.blindness_module",
    "item.rftoolsutility.saturation_module",
    "item.rftoolsutility.saturationplus_module",
    "item.rftoolsutility.slowness_module",
    "item.rftoolsutility.weakness_module",
    "item.rftoolsutility.featherfalling_module",
    "item.rftoolsutility.featherfallingplus_module",
    "item.rftoolsutility.flight_module",
    "item.rftoolsutility.noteleport_module",
    "item.rftoolsutility.peaceful_module",
    "item.rftoolsutility.charged_porter",
    "item.rftoolsutility.advanced_charged_porter",
    "item.rftoolsutility.syringe",
    "item.rftoolsutility.teleport_probe",
    "item.rftoolsutility.module_template",
    "item.rftoolsutility.moduleplus_template",
    "block.rftoolsutility.screen",
    "item.rftoolsutility.text_module",
    "block.rftoolsutility.screen_controller",
    "block.rftoolsutility.screen_hitblock",
    "item.rftoolsutility.screen_link",
    "item.rftoolsutility.tablet_screen",
    "item.rftoolsutility.redstone_module",
    "message.rftoolsutility.redstone_module.header",
    "message.rftoolsutility.redstone_module.gold",
    "message.rftoolsutility.redstone_module.uses",
    "message.rftoolsutility.redstone_module.info",
    "item.rftoolsutility.clock_module",
    "message.rftoolsutility.clock_module.header",
    "message.rftoolsutility.clock_module.uses",
    "item.rftoolsutility.counter_module",
    "message.rftoolsutility.counter_module.header",
    "message.rftoolsutility.counter_module.gold",
    "message.rftoolsutility.counter_module.uses",
    "message.rftoolsutility.counter_module.info",
    "item.rftoolsutility.counterplus_module",
    "message.rftoolsutility.counterplus_module.header",
    "message.rftoolsutility.counterplus_module.gold",
    "message.rftoolsutility.counterplus_module.uses",
    "message.rftoolsutility.counterplus_module.info",
    "item.rftoolsutility.energy_module",
    "message.rftoolsutility.energy_module.header",
    "message.rftoolsutility.energy_module.gold",
    "message.rftoolsutility.energy_module.uses",
    "message.rftoolsutility.energy_module.info",
    "item.rftoolsutility.energyplus_module",
    "message.rftoolsutility.energyplus_module.header",
    "message.rftoolsutility.energyplus_module.gold",
    "message.rftoolsutility.energyplus_module.uses",
    "message.rftoolsutility.energyplus_module.info",
    "item.rftoolsutility.fluid_module",
    "message.rftoolsutility.fluid_module.header",
    "message.rftoolsutility.fluid_module.gold",
    "message.rftoolsutility.fluid_module.uses",
    "message.rftoolsutility.fluid_module.info",
    "item.rftoolsutility.fluidplus_module",
    "message.rftoolsutility.fluidplus_module.header",
    "message.rftoolsutility.fluidplus_module.gold",
    "message.rftoolsutility.fluidplus_module.uses",
    "message.rftoolsutility.fluidplus_module.info",
    "item.rftoolsutility.inventory_module",
    "message.rftoolsutility.inventory_module.header",
    "message.rftoolsutility.inventory_module.gold",
    "message.rftoolsutility.inventory_module.uses",
    "message.rftoolsutility.inventory_module.info",
    "item.rftoolsutility.inventoryplus_module",
    "message.rftoolsutility.inventoryplus_module.header",
    "message.rftoolsutility.inventoryplus_module.gold",
    "message.rftoolsutility.inventoryplus_module.uses",
    "message.rftoolsutility.inventoryplus_module.info",
    "item.rftoolsutility.machineinformation_module",
    "message.rftoolsutility.machineinformation_module.header",
    "message.rftoolsutility.machineinformation_module.gold",
    "message.rftoolsutility.machineinformation_module.uses",
    "message.rftoolsutility.machineinformation_module.info",
    "item.rftoolsutility.button_module",
    # Slice 63: the redstone information item's own lines (its tooltip describes the
    # channel click this slice ports; the item GUI stays blocked).
    "item.rftoolsutility.redstone_information",
    "message.rftoolsutility.redstone_information.header",
    "message.rftoolsutility.redstone_information.gold",
    "message.rftoolsutility.redstone_information.channels",
    "message.rftoolsutility.environmental_controller.header",
    "message.rftoolsutility.regeneration_module.header",
    "message.rftoolsutility.regenerationplus_module.header",
    "message.rftoolsutility.haste_module.header",
    "message.rftoolsutility.hasteplus_module.header",
    "message.rftoolsutility.speed_module.header",
    "message.rftoolsutility.speedplus_module.header",
    "message.rftoolsutility.nightvision_module.header",
    "message.rftoolsutility.luck_module.header",
    "message.rftoolsutility.waterbreathing_module.header",
    "message.rftoolsutility.poison_module.header",
    "message.rftoolsutility.glowing_module.header",
    "message.rftoolsutility.blindness_module.header",
    "message.rftoolsutility.saturation_module.header",
    "message.rftoolsutility.saturationplus_module.header",
    "message.rftoolsutility.slowness_module.header",
    "message.rftoolsutility.weakness_module.header",
    "message.rftoolsutility.featherfalling_module.header",
    "message.rftoolsutility.featherfallingplus_module.header",
    "message.rftoolsutility.flight_module.header",
    "message.rftoolsutility.noteleport_module.header",
    "message.rftoolsutility.peaceful_module.header",
    "message.rftoolsutility.charged_porter.header",
    "message.rftoolsutility.advanced_charged_porter.header",
    "message.rftoolsutility.syringe.header",
    "message.rftoolsutility.syringe.level",
    "message.rftoolsutility.syringe.mob",
    "message.rftoolsutility.shiftmessage",
    "message.rftoolsutility.tank.header",
    "message.rftoolsutility.tank.contents",
    "message.rftoolsutility.crafter1.header",
    "message.rftoolsutility.crafter2.header",
    "message.rftoolsutility.crafter3.header",
    "message.rftoolsutility.spawner.header",
    "message.rftoolsutility.spawner.gold",
    "message.rftoolsutility.matter_beamer.header",
    "message.rftoolsutility.matter_beamer.gold",
    "message.rftoolsutility.matter_transmitter.header",
    "message.rftoolsutility.matter_transmitter.gold",
    "message.rftoolsutility.matter_receiver.header",
    "message.rftoolsutility.matter_receiver.gold",
]



def upgrade_recipe(recipe: dict) -> dict:
    """The carry pipeline's 1.21.1 → 26.3 ingredient upgrade."""
    for key, value in list(recipe.get("key", {}).items()):
        if isinstance(value, dict) and "tag" in value:
            recipe["key"][key] = f"#{value['tag']}"
        elif isinstance(value, dict) and "item" in value:
            recipe["key"][key] = value["item"]
    return recipe


def unwrap_recipe(recipe: dict) -> dict:
    """The recipe a carried one becomes.

    The jar's `crafter2`/`crafter3` recipes are `mcjtylib:copy_components`: a wrapper whose inner
    `recipe` is the plain `minecraft:crafting_shaped` one and whose component copy (the tier-1
    machine's taught recipes, buffer and energy travelling onto the upgraded machine) needs
    mcjtylib's recipe type, which this port does not register. The wrapper is unwrapped to the
    inner recipe — the same grid, the same result, the same unlock — so a crafted tier-2/3
    machine starts empty (recorded as a deviation in `notes.md`).
    """
    if recipe.get("type") == "mcjtylib:copy_components":
        return recipe["recipe"]
    return recipe


def upgrade_loot(loot: dict) -> dict:
    """The 26.3 loot table: one pool, and no `condition` key at all.

    The jar's own table carries no conditions, and 26.3 reads a pool's condition
    as singular (`pool["condition"]`) and drops the pool unconditionally when it
    is absent — the same behaviour as the 1.21.1 file. The `copy_components`
    function names mcjtylib's `item_fluids`, a component this port does not
    register (the tank's contents on the item is a recorded gap), so it is
    dropped; `copy_name` stays.
    """
    for pool in loot.get("pools", []):
        pool.pop("conditions", None)
        for entry in pool.get("entries", []):
            functions = [
                function
                for function in entry.get("functions", [])
                if function.get("function") != "minecraft:copy_components"
            ]
            if functions:
                entry["functions"] = functions
            else:
                entry.pop("functions", None)
    return loot


def block_model(level: int) -> dict:
    """One of the nine cubes: `TankBakedModel` draws `tank<level>` on the four
    sides and the machine base top and bottom."""
    side = f"{MOD}:block/tank{level}"
    return {
        "parent": "block/cube",
        "textures": {
            "particle": side,
            "down": f"{MOD}:block/base/machinebottom",
            "up": f"{MOD}:block/base/machinetop",
            "north": side,
            "south": side,
            "east": side,
            "west": side,
        },
    }


def dump(path: Path, value: dict | list) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n")


def main() -> None:
    data = JAR.read_bytes()
    assert hashlib.sha256(data).hexdigest() == JAR_SHA256, "the jar is not the pack's file"

    assets = CONTENT / "assets" / MOD
    data_dir = CONTENT / "data" / MOD
    for folder in (assets, data_dir, CONTENT / "data" / "c", CONTENT / "data" / "minecraft"):
        shutil.rmtree(folder, ignore_errors=True)

    with zipfile.ZipFile(JAR) as jar:
        lang = json.loads(jar.read(f"assets/{MOD}/lang/en_us.json"))
        # Slice 44: the jar ships no lang key for the probe; its GUI title is
        # "Teleport Probe" (`GuiTeleportProbe.java:51`), which is the name a
        # user sees. Recorded adaptation, set only when absent.
        lang.setdefault("item.rftoolsutility.teleport_probe", "Teleport Probe")
        # Slice 49: the jar ships no lang key for the hitblock either.
        lang.setdefault("block.rftoolsutility.screen_hitblock", "Screen Hitblock")
        parent_only: list[str] = []
        for name in CARRIED_ASSETS:
            target = CONTENT / name
            target.parent.mkdir(parents=True, exist_ok=True)
            raw = jar.read(name)
            if "/recipe/" in name and name.endswith(".json"):
                raw = (
                    json.dumps(
                        upgrade_recipe(unwrap_recipe(json.loads(raw))),
                        indent=2,
                        sort_keys=True,
                    )
                    + "\n"
                ).encode()
            elif "loot_table/blocks/" in name:
                raw = (json.dumps(upgrade_loot(json.loads(raw)), indent=2, sort_keys=True) + "\n").encode()
            # Slice 76 (pin c666da0): the content loader refuses a recipe whose
            # ingredient is an unknown item - the game crashes at load with
            # `recipe <path>: <key>: unknown item rftoolsbase:...` - and the
            # parent's items cannot be declared here. These entries are dead
            # data standalone (a recipe that can never match), so they are not
            # packaged; notes.md records the set. Re-enable by carrying them
            # again once the parent is in the registry and loadable beside us.
            if ("/recipe/" in name or "/advancement/" in name) and PARENT_NAMESPACE in raw.decode():
                parent_only.append(name)
                continue
            target.write_bytes(raw)
        if parent_only:
            print(f"not carried: {len(parent_only)} parent-only entries ({PARENT_NAMESPACE} items)")
            for name in parent_only:
                print(f"  {name}")
        inventory = json.loads(jar.read(INVENTORY_MODEL))
        crafter_models = [(name, json.loads(jar.read(name))) for name in CRAFTER_MODELS]
        spawner_model = json.loads(jar.read(SPAWNER_MODEL))
        teleporter_models = [(name, json.loads(jar.read(name))) for name in TELEPORTER_MODELS]
        # Slice 4: the 70 mob recipes, byte for byte (see `MOB_RECIPE_PREFIX`).
        mob_recipes = [
            name for name in jar.namelist() if name.startswith(MOB_RECIPE_PREFIX) and name.endswith(".json")
        ]
        for name in sorted(mob_recipes):
            target = CONTENT / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(jar.read(name))
        # Slice 8: the `living/*` tags, byte for byte.
        for name in CARRIED_TAGS:
            target = CONTENT / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(jar.read(name))
    inventory["textures"] = {
        key: value.replace("rftoolsbase:", f"{MOD}:")
        for key, value in inventory["textures"].items()
    }
    dump(assets / "models" / "block" / "tank_inventory.json", inventory)
    for name, model in crafter_models:
        model["textures"] = {
            key: value.replace("rftoolsbase:", f"{MOD}:")
            for key, value in model["textures"].items()
        }
        dump(CONTENT / name, model)
    spawner_model["textures"] = {
        key: value.replace("rftoolsbase:", f"{MOD}:")
        for key, value in spawner_model["textures"].items()
    }
    dump(assets / "models" / "block" / "spawner.json", spawner_model)
    for name, model in teleporter_models:
        model["textures"] = {
            key: value.replace("rftoolsbase:", f"{MOD}:")
            for key, value in model["textures"].items()
        }
        dump(CONTENT / name, model)

    with zipfile.ZipFile(BASE_JAR) as base:
        base_data = BASE_JAR.read_bytes()
        assert hashlib.sha256(base_data).hexdigest() == BASE_JAR_SHA256, "the base jar is not the pack's file"
        for name in BASE_TEXTURES:
            target = assets / "textures" / "block" / "base" / Path(name).name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(base.read(name))

    for level in range(9):
        dump(assets / "models" / "block" / f"tank{level}.json", block_model(level))
    dump(
        assets / "blockstates" / "tank.json",
        {"variants": {f"level={level}": {"model": f"{MOD}:block/tank{level}"} for level in range(9)}},
    )
    dump(
        assets / "items" / "tank.json",
        {"model": {"type": "minecraft:model", "model": f"{MOD}:item/tank"}},
    )
    for tier in CRAFTER_TIERS:
        dump(
            assets / "items" / f"{tier}.json",
            {"model": {"type": "minecraft:model", "model": f"{MOD}:item/{tier}"}},
        )
        dump(
            assets / "blockstates" / f"{tier}.json",
            {
                "variants": {
                    f"facing={facing}": {"model": f"{MOD}:block/{tier}", **rotation}
                    for facing, rotation in CRAFTER_FACINGS.items()
                }
            },
        )
    dump(
        assets / "items" / "spawner.json",
        {"model": {"type": "minecraft:model", "model": f"{MOD}:item/spawner"}},
    )
    dump(
        assets / "blockstates" / "spawner.json",
        {
            "variants": {
                f"facing={facing}": {"model": f"{MOD}:block/spawner", **rotation}
                for facing, rotation in SPAWNER_FACINGS.items()
            }
        },
    )
    # Slice 8: the beamer's item definition (its blockstate and models are the jar's own).
    dump(
        assets / "items" / "matter_beamer.json",
        {"model": {"type": "minecraft:model", "model": f"{MOD}:item/matter_beamer"}},
    )
    # Slice 9/10: the teleporter family's item definitions (their blockstates/models are the jar's).
    for name in ("matter_transmitter", "matter_receiver", "matter_booster", "destination_analyzer"):
        dump(
            assets / "items" / f"{name}.json",
            {"model": {"type": "minecraft:model", "model": f"{MOD}:item/{name}"}},
        )
    # Slice 68: the dialing family's item definitions, and one bound blockstate each: the jar's
    # are keyed on six-way `facing` (dialing device) and 24 `logic_facing` rotations (simple
    # dialer), states the iron-block template does not carry.
    for name in ("dialing_device", "simple_dialer"):
        dump(
            assets / "items" / f"{name}.json",
            {"model": {"type": "minecraft:model", "model": f"{MOD}:item/{name}"}},
        )
    dump(
        assets / "blockstates" / "dialing_device.json",
        {"variants": {"": {"model": f"{MOD}:block/dialing_device"}}},
    )
    dump(
        assets / "blockstates" / "simple_dialer.json",
        {"variants": {"": {"model": f"{MOD}:block/simple_dialer_0"}}},
    )
    # Slice 11: the sensor's jar blockstate is all 24 `logic_facing` slab rotations, which this
    # content block cannot express; the pin reads the generated `signal` variants instead. The
    # four jar models are carried (the front-facing one shows on both strengths).
    dump(
        assets / "items" / "sensor.json",
        {"model": {"type": "minecraft:model", "model": f"{MOD}:item/sensor"}},
    )
    dump(
        assets / "blockstates" / "sensor.json",
        {"variants": {f"signal={value}": {"model": f"{MOD}:block/sensor_0"} for value in ("0", "1")}},
    )
    # Slice 12: the sequencer's 24 jar rotations are replaced by the cached `signal` variants;
    # the front-facing slab model shows on both strengths, as the sensor's does.
    dump(
        assets / "items" / "sequencer.json",
        {"model": {"type": "minecraft:model", "model": f"{MOD}:item/sequencer"}},
    )
    dump(
        assets / "blockstates" / "sequencer.json",
        {"variants": {f"signal={value}": {"model": f"{MOD}:block/sequencer_0"} for value in ("0", "1")}},
    )
    # Slice 13: the timer's 24 jar rotations are replaced by the cached `signal` variants, as the
    # sensor's and the sequencer's are; the front-facing slab model shows on both strengths.
    dump(
        assets / "items" / "timer.json",
        {"model": {"type": "minecraft:model", "model": f"{MOD}:item/timer"}},
    )
    dump(
        assets / "blockstates" / "timer.json",
        {"variants": {f"signal={value}": {"model": f"{MOD}:block/timer_0"} for value in ("0", "1")}},
    )
    # Slice 14: the counter's 24 jar rotations are replaced by the cached `signal` variants, as
    # its three logic siblings are; the front-facing slab model shows on both strengths.
    dump(
        assets / "items" / "counter.json",
        {"model": {"type": "minecraft:model", "model": f"{MOD}:item/counter"}},
    )
    dump(
        assets / "blockstates" / "counter.json",
        {"variants": {f"signal={value}": {"model": f"{MOD}:block/counter_0"} for value in ("0", "1")}},
    )
    # Slice 15: the analog's 24 jar rotations are replaced by the 16 cached `signal` strengths;
    # the front-facing slab model shows on every strength, as its logic siblings do.
    dump(
        assets / "items" / "analog.json",
        {"model": {"type": "minecraft:model", "model": f"{MOD}:item/analog"}},
    )
    dump(
        assets / "blockstates" / "analog.json",
        {
            "variants": {
                f"signal={strength}": {"model": f"{MOD}:block/analog_0"}
                for strength in range(16)
            }
        },
    )
    # Slice 16: the logic gate's 24 jar rotations are replaced by the cached `signal` variants,
    # as its four 15/0 logic siblings are; the front-facing slab model shows on both strengths.
    dump(
        assets / "items" / "logic.json",
        {"model": {"type": "minecraft:model", "model": f"{MOD}:item/logic"}},
    )
    dump(
        assets / "blockstates" / "logic.json",
        {"variants": {f"signal={value}": {"model": f"{MOD}:block/logic_0"} for value in ("0", "1")}},
    )
    # Slice 17: the inventory checker's 24 jar rotations are replaced by the cached `signal`
    # variants, as its five 15/0 logic siblings are.
    dump(
        assets / "items" / "invchecker.json",
        {"model": {"type": "minecraft:model", "model": f"{MOD}:item/invchecker"}},
    )
    dump(
        assets / "blockstates" / "invchecker.json",
        {"variants": {f"signal={value}": {"model": f"{MOD}:block/invchecker_0"} for value in ("0", "1")}},
    )
    # Slice 18: the transmitter is a sink with no cached strength, so its blockstate has the one
    # empty variant; the receiver caches the exact 0..15 like the analog's.
    dump(
        assets / "items" / "redstone_transmitter.json",
        {"model": {"type": "minecraft:model", "model": f"{MOD}:item/redstone_transmitter"}},
    )
    dump(
        assets / "blockstates" / "redstone_transmitter.json",
        {"variants": {"": {"model": f"{MOD}:block/redstone_transmitter_0"}}},
    )
    dump(
        assets / "items" / "redstone_receiver.json",
        {"model": {"type": "minecraft:model", "model": f"{MOD}:item/redstone_receiver"}},
    )
    dump(
        assets / "blockstates" / "redstone_receiver.json",
        {
            "variants": {
                f"signal={strength}": {"model": f"{MOD}:block/redstone_receiver_0"}
                for strength in range(16)
            }
        },
    )
    # Slice 19: the wire caches the exact 0..15 strength in `signal` and its input side in
    # `wire_facing`; both are read straight out of the block state by `BlockPart::block_signal`.
    # The jar's 24 `logic_facing` rotations are not expressible as a content block's state.
    dump(
        assets / "items" / "wire.json",
        {"model": {"type": "minecraft:model", "model": f"{MOD}:item/wire"}},
    )
    dump(
        assets / "blockstates" / "wire.json",
        {
            "variants": {
                f"signal={strength},wire_facing={facing}": {"model": f"{MOD}:block/wire_0"}
                for strength in range(16)
                for facing in ("north", "south", "east", "west")
            }
        },
    )
    # Slice 20: the controller's blockstate and block model are the jar's own (re-pointed above);
    # its item definition and the module's item definition are generated as every machine's are.
    for name in (
        "environmental_controller",
        "regeneration_module",
        "regenerationplus_module",
        "haste_module",
        "hasteplus_module",
        "speed_module",
        "speedplus_module",
        "nightvision_module",
        "luck_module",
        "waterbreathing_module",
        "poison_module",
        "glowing_module",
        "blindness_module",
        "saturation_module",
        "saturationplus_module",
        "slowness_module",
        "weakness_module",
        "featherfalling_module",
        "featherfallingplus_module",
        "flight_module",
        "noteleport_module",
        "peaceful_module",
        "charged_porter",
        "advanced_charged_porter",
        "syringe",
        "teleport_probe",
        "module_template",
        "moduleplus_template",
        "text_module",
        "redstone_module",
        "clock_module",
        "counter_module",
        "counterplus_module",
        "energy_module",
        "energyplus_module",
        "fluid_module",
        "fluidplus_module",
        "inventory_module",
        "inventoryplus_module",
        "machineinformation_module",
        "button_module",
        "screen_link",
        "tablet_screen",
        "redstone_information",
    ):
        dump(
            assets / "items" / f"{name}.json",
            {"model": {"type": "minecraft:model", "model": f"{MOD}:item/{name}"}},
        )
    # Slice 41: the charged porter's own item model. The jar's keys nine frames on the
    # `rftoolsutility:charge` item property; the port carries the base frame only (recorded
    # deviation — the charge-level overrides are a client property with no headless proof).
    dump(
        assets / "models" / "item" / "charged_porter.json",
        {
            "parent": "minecraft:item/handheld",
            "textures": {"layer0": f"{MOD}:item/chargedporteriteml0"},
        },
    )
    # Slice 42: the advanced porter's model, same shape (base frame only).
    dump(
        assets / "models" / "item" / "advanced_charged_porter.json",
        {
            "parent": "minecraft:item/handheld",
            "textures": {"layer0": f"{MOD}:item/advchargedporteriteml0"},
        },
    )
    # Slice 43: the syringe's model, same shape (base frame only; the jar's six
    # level-keyed frames are dropped — recorded deviation).
    dump(
        assets / "models" / "item" / "syringe.json",
        {
            "parent": "minecraft:item/handheld",
            "textures": {"layer0": f"{MOD}:item/syringeitem0"},
        },
    )
    # Slice 44: the probe's model, the jar's own handheld shape (its texture
    # is carried above); generated like the porter's/syringe's so the jar's
    # model file itself stays unpacked evidence only.
    dump(
        assets / "models" / "item" / "teleport_probe.json",
        {
            "parent": "minecraft:item/handheld",
            "textures": {"layer0": f"{MOD}:item/teleportprobeitem"},
        },
    )
    # Slice 46: the module templates' models, the jar's own generated shape.
    dump(
        assets / "models" / "item" / "module_template.json",
        {
            "parent": "minecraft:item/generated",
            "textures": {"layer0": f"{MOD}:item/envmodules/moduletemplate"},
        },
    )
    dump(
        assets / "models" / "item" / "moduleplus_template.json",
        {
            "parent": "minecraft:item/generated",
            "textures": {"layer0": f"{MOD}:item/envmodules/moduletemplateplus"},
        },
    )
    dump(assets / "lang" / "en_us.json", {key: lang[key] for key in LANG_KEYS})

    dump(data_dir / "horizon" / "block" / "tank.json", BLOCK)
    # The tank's one-slot menu (`TankContainer`): the filter slot, no data slots.
    dump(
        data_dir / "horizon" / "menu" / "tank.json",
        {"slots": 1, "data_slots": 0, "results": []},
    )
    for tier in CRAFTER_TIERS:
        dump(data_dir / "horizon" / "block" / f"{tier}.json", CRAFTER_BLOCK)
    dump(data_dir / "horizon" / "block" / "spawner.json", SPAWNER_BLOCK)
    dump(data_dir / "horizon" / "block" / "matter_beamer.json", BEAMER_BLOCK)
    for name in ("matter_transmitter", "matter_receiver", "matter_booster", "destination_analyzer", "screen", "screen_controller", "screen_hitblock"):
        dump(data_dir / "horizon" / "block" / f"{name}.json", TELEPORTER_BLOCK)
    # Slice 68: the dialing family on the same full-cube iron template (the simple dialer's jar
    # shape is a slab and the dialing device's jar block has a facing; both are recorded
    # deviations, the analyzer/booster precedent).
    for name in ("dialing_device", "simple_dialer"):
        dump(data_dir / "horizon" / "block" / f"{name}.json", TELEPORTER_BLOCK)
    dump(data_dir / "horizon" / "block" / "sensor.json", SENSOR_BLOCK)
    dump(data_dir / "horizon" / "block" / "sequencer.json", SEQUENCER_BLOCK)
    dump(data_dir / "horizon" / "block" / "timer.json", TIMER_BLOCK)
    dump(data_dir / "horizon" / "block" / "counter.json", COUNTER_BLOCK)
    dump(data_dir / "horizon" / "block" / "analog.json", ANALOG_BLOCK)
    dump(data_dir / "horizon" / "block" / "logic.json", LOGIC_BLOCK)
    dump(data_dir / "horizon" / "block" / "invchecker.json", INVCHECKER_BLOCK)
    dump(data_dir / "horizon" / "block" / "redstone_transmitter.json", RED_TX_BLOCK)
    dump(data_dir / "horizon" / "block" / "redstone_receiver.json", RED_RX_BLOCK)
    dump(data_dir / "horizon" / "block" / "wire.json", WIRE_BLOCK)
    # Slice 20: `EnvironmentalControllerTileEntity.createBlock` is `RotationType.NONE` on
    # McJtyLib's STANDARD_IRON builder — the same full-cube iron-block template the teleporter
    # family uses, with no state property (the area is a saved setting, not a block state).
    dump(data_dir / "horizon" / "block" / "environmental_controller.json", TELEPORTER_BLOCK)
    # The module is a standalone item, not a block item: the pin needs its own item declaration,
    # otherwise `mod.requested unknown item rftoolsutility:regeneration_module` crashes the game.
    for name in (
        "regeneration_module",
        "regenerationplus_module",
        "haste_module",
        "hasteplus_module",
        "speed_module",
        "speedplus_module",
        "nightvision_module",
        "luck_module",
        "waterbreathing_module",
        "poison_module",
        "glowing_module",
        "blindness_module",
        "saturation_module",
        "saturationplus_module",
        "slowness_module",
        "weakness_module",
        "featherfalling_module",
        "featherfallingplus_module",
        "flight_module",
        "noteleport_module",
        "peaceful_module",
        "charged_porter",
        "advanced_charged_porter",
        "syringe",
        "teleport_probe",
        "module_template",
        "moduleplus_template",
        "text_module",
        "redstone_module",
        "clock_module",
        "counter_module",
        "counterplus_module",
        "energy_module",
        "energyplus_module",
        "fluid_module",
        "fluidplus_module",
        "inventory_module",
        "inventoryplus_module",
        "machineinformation_module",
        "button_module",
        "screen_link",
        "tablet_screen",
        "redstone_information",
    ):
        dump(data_dir / "horizon" / "item" / f"{name}.json", {"template": "minecraft:stick"})
    dump(data_dir / "horizon" / "creative_tab" / f"{MOD}.json", TAB)
    for tag, values in CONVENTION_TAGS.items():
        dump(CONTENT / "data" / "c" / "tags" / "item" / f"{tag}.json", {"values": values})
    dump(
        CONTENT / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {
            "values": [
                f"{MOD}:tank",
                *[f"{MOD}:{tier}" for tier in CRAFTER_TIERS],
                f"{MOD}:spawner",
                f"{MOD}:matter_beamer",
                f"{MOD}:matter_transmitter",
                f"{MOD}:matter_receiver",
                f"{MOD}:matter_booster",
                f"{MOD}:destination_analyzer",
                f"{MOD}:dialing_device",
                f"{MOD}:simple_dialer",
                f"{MOD}:sensor",
                f"{MOD}:sequencer",
                f"{MOD}:timer",
                f"{MOD}:counter",
                f"{MOD}:analog",
                f"{MOD}:logic",
                f"{MOD}:invchecker",
                f"{MOD}:redstone_transmitter",
                f"{MOD}:redstone_receiver",
                f"{MOD}:wire",
                f"{MOD}:environmental_controller",
                f"{MOD}:screen",
                f"{MOD}:screen_controller",
                f"{MOD}:screen_hitblock",
            ]
        },
    )
    dump(
        CONTENT / "data" / "minecraft" / "tags" / "block" / "needs_iron_tool.json",
        {
            "values": [
                f"{MOD}:tank",
                *[f"{MOD}:{tier}" for tier in CRAFTER_TIERS],
                f"{MOD}:spawner",
                f"{MOD}:matter_beamer",
                f"{MOD}:matter_transmitter",
                f"{MOD}:matter_receiver",
                f"{MOD}:matter_booster",
                f"{MOD}:destination_analyzer",
                f"{MOD}:dialing_device",
                f"{MOD}:simple_dialer",
                f"{MOD}:sensor",
                f"{MOD}:sequencer",
                f"{MOD}:timer",
                f"{MOD}:counter",
                f"{MOD}:analog",
                f"{MOD}:logic",
                f"{MOD}:invchecker",
                f"{MOD}:redstone_transmitter",
                f"{MOD}:redstone_receiver",
                f"{MOD}:wire",
                f"{MOD}:environmental_controller",
                f"{MOD}:screen",
                f"{MOD}:screen_controller",
                f"{MOD}:screen_hitblock",
            ]
        },
    )

    print(
        f"assembled assets/ and data/ under {CONTENT} from {JAR.name} "
        f"({len(mob_recipes)} mob recipes)"
    )


if __name__ == "__main__":
    main()
