# Eldiron v0.96.2

## New Features

- Added an **AI** tab to Creator. Connect ChatGPT to the open project through Creator's built-in Scepter API. The assistant can inspect rendered map previews and edit maps, Behavior and Entity Nodes, screens, and prefabs. Edits appear in the editor and use normal Undo.
- Added copy and paste for complete MaterialZ material and mesh recipes in the **Recipe** tab. Copy a recipe to another project with the geometry, textures, and image data it uses.

## Bug Fixes

- Fixed bottom-row tiles moving when clicked in the Tile Picker. Clicking selects the tile, and reordering starts when you drag it.

---

# Eldiron v0.96.1

## New Features

- Added Scepter's `project.save` command so automation can save the active Creator project to disk.
- Added **Show above recipient** to the **Message** node. The same private message appears over the recipient and in their message log.
- Added a **Grant Spell** node so behavior graphs can teach ruleset spells as quest rewards.

## Bug Fixes

- Fixed a Windows Play startup failure in Wayfarer’s Rest and other 2D Iso projects that rebake MaterialZ tiles. Material bundles now load across platforms regardless of line endings.
- Fixed 2D Iso draw order for overlapping opaque meshes. Per-pixel depth keeps nearby details visible even when the meshes' anchor points sort in the opposite order.
- Improved zooming out on large 2D Iso maps. Creator draws fewer editor guides at wide zoom, uses a terrain overview for distant views, and bounds shadow geometry to fit GPU limits.
- Fixed mouse drag and drop from inventory and equipment slots in the standalone Player.
- Preserved the art palette when loading older projects. Hideout’s wooden arrow icons now keep their intended brown colors.
- Updated Hideout’s character preview with a front view and correct proportions. Equipped clothing and weapons update immediately as items are equipped or removed.
- Improved top-down character readability with wider humanoid sprites and clearer side-facing poses. Both Hideout versions also use a larger player sprite.
- Fixed quick direction taps after selecting **Basic Attack** in top-down play. The game now tells you when there’s no target within weapon range in that direction.
- Weapon attacks now use the equipped weapon’s range across map sectors. Blocked cross-sector shots show a warning and leave ammunition untouched.
- Made in-game action tooltips compact so they cover less of the map. The Actions panel still shows the full details.
- Fixed opening corpses and other ground containers in top-down play. One-shot actions also clear the targeting cursor when used with a direction key.

---

# Eldiron v0.96.0

## New Features

### Rendering

- **GPU rendering** moves scene and interface drawing onto the GPU in Creator
  and the graphical player, including the WebGPU builds.

### MaterialZ

- **Integrated procedural materials:** Create and edit MaterialZ materials directly in Creator with a live preview. Combine shapes, noise, palette colors, and imported images to produce color, roughness, metallic, opacity, and emission textures.
- **Material composition:** Layer materials with Rect tool compositions for paths, ground details, and transitions. Adjust blending and edge shapes, then save reusable results to the Tile Picker.
- **Procedural mesh recipes:** Build scenery and props from editable recipes, with published controls for dimensions, colors, and other parameters. Formulas let related dimensions update together.
- **Recipe footprints:** Define collision and walkable support separately from a mesh's visible silhouette, including multiple regions and holes. Follow recipe shape keeps isometric placements in sync when a recipe changes.
- **Connector snapping:** Assemble compatible recipe parts using matching connectors. Linked parts follow changes to their parent recipe's dimensions, making fences, walls, and other modular structures easier to adjust.

### 2D Iso

- **Isometric editing and gameplay:** Build and play isometric worlds with a dedicated grid, directional characters, and depth sorting. Use existing 2D iso tilesets, procedural MaterialZ artwork, or a mixture of both in the same region.
- **Isometric asset importing:** Import sprite sheets or separate images, define the ground diamond and placement anchor, and organize tiles into collections. Conventional direction and animation filenames can be grouped during import.
- **Isometric lighting:** Combine sunlight, ambient light, and local lights with soft shadows. Keep imported sprites' original colors or tint them with world lighting, while MaterialZ artwork uses its generated surfaces.
- **Playable isometric starter:** Start with a ready-to-play 2D Iso project, including the Kenney Isometric Dungeon example, to explore placement, movement, and interaction before building your own world.
- **Faster 2D iso rendering** reuses GPU terrain chunks and streams binary tile
  bakes as needed. Live lighting stays active as you work and play.
- **Wayfarer’s Rest** joins Browse Examples as a playable village. Follow the
  [walkthrough](docs/docs/creator/wayfarers_rest.md) to explore its routines, crafting, trade, and crypt.

### Terrain and Painting

- **Terrain sculpting across views:** Raise, lower, and smooth terrain with adjustable brush size and strength in 2D, 2D Iso, and 3D. Ground artwork and painted details follow the shaped landscape.
- **Geometry-driven terrain:** Turn editable lines into graded corridors and sectors into hills or plateaus. Control heights, widths, and blend distances, then reshape the terrain by moving the guide geometry.
- **Terrain material guides:** Bind MaterialZ sources to paths and areas, with verges, insets, and soft or noisy edges. Material coverage follows the guides as you edit them.
- **Painting in 2D Iso:** Add painted details and stamps such as grass, flowers, and rubble directly to isometric regions. Painting supports picking, erasing, selection, filling, and undo, and remains visible during gameplay.
- **Move buildings in 2D iso** by dragging their sector footprints together
  with attached content. The move is recorded as one undo step.

### Characters and Items

- **MaterialZ appearance recipes:** Author shared character bodies, clothing, and equipment as procedural artwork. The same rigged recipes provide directional sprites in 2D and posed meshes in 3D, including Human, Orc, and Skeleton bodies.
- **Appearance workspace:** Preview characters and items in 2D or 3D, turn them around, and inspect animation frames. Edit item icons, world models, worn models, materials, and on/off states from one place.
- **Rigging and animation:** Edit joints, body profiles, poses, motion tracks, and attachments in the main viewport. Use grips and sockets to attach equipment to the character rig.
- **Pixel-style controls:** Set character and map-item sprite resolution and 3D pixel size in Game Settings. These controls let you tune procedural artwork's pixelated appearance independently of world materials and inventory icons.
- **Character customization** adds individual builds, heights, faces, hairstyles,
  hair colors, and outfits through Entity Configuration nodes.
- **Placed animals** use dedicated Animal nodes with species, shared appearances,
  and behavior graphs for uses such as woodland wildlife and farm animals.

### Shared RPG Ruleset

- **Shared ruleset content** gives projects the same item, class, and recipe
  definitions. Choose what to place or expose in your game.
- **World-sourced materials** come from placed resources and creatures, including
  wood from trees, water from rivers and wells, and bone or hide from remains.
- **Crafting & Knowledge** shows recipe requirements, permanent lessons, repair,
  and compatible enchantment targets. Bone and leather armor demonstrate the chain.

### Creator and Text Play

- **Unified project palette:** Materials, character artwork, and other palette-based content now share one 256-slot project palette. Import local or Lospec palettes, preview color matching, and undo palette changes.
- **Behavior Overview** opens a scrollable summary when you click a character or
  item with the Entity tool. It lists schedules and interactions during editing or Play.
- **Perform Intent nodes** let NPCs use custom intents on placed items. In the
  village, they light lanterns and the gate bonfire and use their beds at night.
- **New Project chooser:** Create playable 2D, 2D Iso, or 3D projects with a player, region, input setup, and responsive screen already connected. Browse examples separately when you want a more developed starting point.
- **Reworked Tile Picker:** Browse project assets, MaterialZ materials, and local collections, and create procedural assets with Make Proc. Import and export collections to reuse artwork between projects.
- **Expanded Scepter editing:** Local automation can author maps, entities, MaterialZ materials, and compositions through Creator, with undo and validation. Renderer previews and the built-in Lorebook help scripts inspect results and discover commands.
- **Optional AI interpretation for text play:** Accept natural-language input and translate it into the game's authored intents. This is opt-in; existing terminal commands remain available.

### Multiplayer Preview

- **Dedicated multiplayer** adds a standalone server for shared worlds, with
  persistent characters and world state and native and browser player support.

## Compatibility and Fixes

- Removed the legacy Builder and procedural-recipe authoring systems, along with the unused tilegraph and organicgraph crates. MaterialZ recipes and direct geometry editing are the current authoring workflows.
- Fixed NPC teleports changing the game view to the NPC's destination region; the view now stays with the player.

---

# Eldiron v0.95.6

## Improvements

### Game and Rendering

- Reduced CPU use while standing still by reusing indirect lighting when lights and opaque geometry are unchanged; particle animation no longer triggers a full lighting solve or redundant grid upload.
- Reduced CPU use while moving by caching occlusion geometry and individual light contributions, recalculating only changed lights. Opening gates and editing geometry still refresh lighting immediately.
- Reduced HUD rendering overhead with faster panel blending, a direct clear for empty screen backgrounds, and cached placeholder parsing, preserving existing pixel and alpha behavior.

### Stonefall Starter

- Rebuilt the dungeon with editable brush geometry: raised and lowered rooms, connecting ramps, a ribbed vaulted hall, timber beams, an ossuary, and a gated sanctum.
- Preserved the dark atmosphere with existing project textures, warm torches, sparse cool lighting, and distinct stone ceilings and wooden beams in the entry and armory. Set the project to 60 FPS and refreshed its starter preview.
- Completed the beacon quest: Alden explains the route, the Warden drops the Bone Key, the prefab gate requires that key, and restoring the beacon updates quest status, feedback, and lighting. Added the missing Use control.

## Bug Fixes

### Game

- Fixed picking geometry-bound items so their meshes can receive interaction intents directly.
- Added authoritative key checks for prefab Door components, with authored locked feedback and persistent unlock state per instance/component; unlocking preserves the key and opening updates collision.

---

# Eldiron v0.95.5

## Bug Fixes

### Creator

- Reduced Game tool startup and restart memory for projects with many regions by sharing runtime assets and excluding unrelated world maps from region snapshots; repeated Play runs no longer copy the entire world into every region.

---

# Eldiron v0.95.4

## Bug Fixes

### Creator

- Fixed Game tool startup failing when an imported region’s internal map name differs from its visible region name; loading and playback now use the visible region name consistently.
- Fixed Play freezing on large tile maps by indexing collision edge searches and avoiding repeated mesh collision scans for maps without 3D collision sources.

---

# Eldiron v0.95.3

## Improvements

### Creator

- Sped up loading very large maps by rebuilding line/sector links in a single pass.
- Improved 2D canvas responsiveness by caching property fingerprints and avoiding repeated effect checks and graph parsing; property edits and removals still refresh effects immediately.
- Sped up tile painting by removing discarded full-map copies for each painted cell and temporary sector vertex lists, while preserving undo for each stroke.
- Minimap navigation now preserves cached effects when moving the camera.
- Fixed long UI stalls on large tile maps when hovering with geometry tools by checking rectangle membership in one pass, skipping hidden tile sectors before sorting, and picking only the geometry needed by the active tool; these stalls could also delay minimap navigation and closing the app.

---

# Eldiron v0.95.2

## Improvements

### Creator

- Improved large-map 2D editing with indexed geometry lookups, cached triangulation and outlines, viewport filtering, and cached runtime effects without copying tile textures every redraw.
- Boosted Creator refresh to 60 FPS during canvas interaction, returning to the configured frame rate when idle; stopped repainting unchanged project trees, accelerated render-view composition with row copies and reused scaled rows, and replaced editor lookup maps with FxHashMap.

### Game

- Improved 2D game playback by keeping static chunks on the GPU, moving the camera through shader uniforms, and reusing buffers that upload only moving objects between chunk changes.
- Reduced CPU use in native rendering by waiting for GPU frame readback without busy polling.

## Bug Fixes

### Creator

- Fixed new character Entity nodes missing race, class, and level selectors when those values are inherited; existing character templates also gain the missing controls.

---

# Eldiron v0.95.1

## Improvements

### Creator

- Started **Prefab Nodes** with independent part branches, geometry links, pivot transforms and door settings; added reusable particle authoring modules.

### Rules

- Replaced **Game / Rules** TOML editing with a dedicated node dock. Search and select individual definition branches instead of displaying the entire ruleset at once.
- Added typed **Definition**, **Table**, **List**, and **Set Attribute** nodes with a separate connection terminal for each key. Add, remove, or disable races, classes, professions, actions, items, and other definitions, or **Start Empty** for a standalone ruleset.
- Added project-owned rules with a preserved original, **Checkpoint**, **Restore Branch**, **Restore All**, and **Recover**, alongside Undo/Redo.
- Made valid rules edits refresh running and paused Creator games and interactive Help. Invalid drafts remain editable and savable while running games retain their last valid rules.
- Added visible, replaceable ruleset icons through the tile picker.
- Converted ruleset particle presets to reusable particle nodes with emission, motion, lifetime, size, color, direction, spawn area, and lifetime curves, plus an animated preview.
- Added conversion and recovery tests against the previous rules, including particle preset equivalence.

## Bug Fixes

### Game

- Fixed 2D hit particles being hidden beneath character sprites; raster particles now use their authored tint and opacity.
- Fixed first-person mouse look in the Mac Xcode client and Creator C ABI views.
- Fixed surface paint missing in web games because browser and desktop computed different surface IDs.

### Creator

- Fixed update checks recommending older releases, such as v0.6.5 over v0.95.0; the updater selects the newest valid version and rejects downgrade downloads.
- Fixed Linux/Wayland touchpad scroll handling and Ctrl + scroll zoom in editor and node canvases, including precise scrolling in 3D and profile views. Native Linux pinch gestures remain unsupported by the current winit backend; use Ctrl + two-finger scroll to zoom.
- Renamed **On Event** to **Custom Event** and clarified its hover help to distinguish it from the built-in Event picker.
- Fixed **Set Tile** picker text, thumbnails and padding scaling incorrectly when zooming nodes.

---

# Eldiron v0.95.0

## Improvements

### Nodes

- Added event-driven **Behavior Nodes** for characters, items, areas, regions and the world.
- Added **Entity Nodes** for race, class, attributes, appearance, inventory, lights and input mappings.
- Added independent **template and instance graphs**, with template startup running first.
- Added **Routine**, **Time Range**, **Random Walk** and **Go To** nodes for schedules and movement.
- Added ruleset-driven **Lookout** and **Engage**, with adjustable detection and escape distances.
- Added **Prompt** conversation branches for talk interactions, with per-answer outputs and visibility guards.
- Added **Quest State**, **Set Quest** and **Quest Guard** nodes.
- Added **Add Item**, **Drop Items** and inventory checks for loot and item interactions.
- Added **party nodes** for recruiting companions and responding to party events.
- Added live **execution highlighting**, event values and graph updates without restarting the game.
- Added a contextual, color-coded **Node List** with drag-and-drop and global undo/redo.
- Added **Enable/Disable Branch** toggles for behavior graphs.
- Added Shift-drag gestures to cut node connections.
- Fixed behavior branch isolation for node insertion and Undo/Redo.
- Converted **Hideout2D**, **Gate**, **Cellar** and **Stonefall Dungeon** to nodes.

### Game

- Routed UI and keyboard **ruleset actions** through the shared action pipeline.
- Separated character **life state and presence** from optional visibility.
- Added opt-in **3D areas** for named destinations and area events.
- Added **firstp_mouse** camera mode with automatic mouse look, pitch, sensitivity and inverted-Y settings.
- Hid the player's own avatar in **first-person views** while preserving entity lights.
- Converted **Stonefall Dungeon** walls to native Wall Tool geometry; removed its old floor and ceiling meshes for rebuilding with Wall Tool surfaces.
- Removed the source-project compiler.

### Creator

- Made console command suggestions **clickable to execute**.
- Added **Cellar** as a starter project.
- Added an editor **Skip Character Setup** toggle for testing with Entity Node defaults.
- Added separate **Floor** and **Ceiling** surfaces with editor-only visibility controls.
- Added shared **Construction branches** for walls and floor/ceiling surfaces, with modular Pattern geometry and material nodes, branch assignment, visual material selection and subdivision.
- Added free floor and ceiling rectangle creation to the Wall Tool.
- Added previewed bulk floor and ceiling creation from enclosed wall areas, with assigned editable starter branches.
- Added seamless **Value/Voronoi Noise** fields and **Gradient** material mapping, with gray defaults for new floors and ceilings.

## Bug Fixes

### Game

- Fixed grid movement triggering pathfinding and stalls at blocked passages.
- Fixed prefab particle effects missing in the standalone client.
- Matched particle simulation to the original editor speed across editor and client views, independently of update rate.
- Fixed inferred ceiling heights and closed gaps above shorter boundary walls and between adjoining ceilings.
- Fixed masonry junctions leaving gaps where walls of different heights and styles meet.
- Repaired Stonefall’s disconnected wall layout with continuous room and passage boundaries.

### Creator

- Fixed graph edits resetting manual layouts; automatic tidying now runs only on first branch opening, with new construction graphs arranged at creation.
- Fixed Authoring activation and Text Play dialogue choices, Entity Node input mappings, and basic interaction in scenes without sectors.
- Fixed 2D Object mode to hide geometry overlays while preserving stopped-game character and item symbols.

- Fixed combat effects displaying chest markers in editor play views.
- Fixed game input routing losing effect after stopping and restarting play.

---

# Eldiron v0.94.0

## Improvements

- Added a configurable `action_bar` screen widget for modern responsive HUDs, including grouped ruleset commands, ten-slot quick bars, responsive placement, separators, gradients, and scalable artwork. Toolbar-configured Inventory, Equipment, Spellbook, Actions, and Preferences panels provide ruleset-owned gear slots, a live equipped avatar, fitted tabs, structured scrolling details, reusable choices, tooltips, and drag-and-drop. Generated controls use embedded Roboto plus independently replaceable ruleset and navigation icons.

### Creator

- Changed **.eldiron** projects to compressed, versioned ZIP containers containing `manifest.json`, `project.json`, and a shared `binaries/` hierarchy. Background bakes and customized item icon frames use the same validated binary writer/reader instead of embedding large arrays in JSON. New bake entries live under `binaries/bakes/`, item icons under `binaries/items/<item-id>/icons/`, and older raw-JSON or early `bakes/` paths remain readable. Creator saves atomically and upgrades older storage layouts on their next save.
- Added per-screen **Settings** TOML and responsive screen layouts. Responsive screens follow the resizable client window, existing game widgets fill the available area, UI widgets can anchor to window edges or the center, and UI-only screens remain supported. Fixed screens retain their existing layout behavior.
- The Creator now starts with the **Object** tool selected instead of the Face tool.
- Added **Create Unit Box**, which places a fixed 1 × 1 × 1 modeling primitive centered on the selected surface without fitting its dimensions to that surface.
- Added **Revolve** profile editing with presets, snapping, whole-profile scaling, and editable mesh output.
- Added a connected masonry **Wall Tool** with editable graph nodes, Shift multi-selection, curved spans, openings, block surrounds, material variation, and damage controls.
- Added a one-shot Wall **Ring** gesture for wells, towers, and other closed round masonry.
- Added compact Wall **Surface** mode for live fitted, 0.25-step height-adjustable solids inside the selected bounded straight or curved wall region without altering wall-mounted Prefabs.
- Added walkable automatic Wall floors for open or closed authored areas, including concave layouts and later Floor-toggle creation.
- Added parametric **Rounded Box** and **Cylinder** primitives that remain adjustable before conversion to ordinary geometry.
- Added **Edge Bevel** with adjustable width, segments, and roundness for selected editable mesh edges.
- Added persistent **Face Emission** for real-time light from any selected 3D face, including regenerated Wall surfaces, with area-weighted placement on irregular geometry and normal Apply/Automatic behavior.
- Added face-authored smoke particles distributed across selected geometry, including regenerated Wall surfaces, with optionally palette-linked color ramps.
- Added particle performance diagnostics and an 8,192-billboard safety budget per rendered scene layer.
- Made procedural Wall masonry a continuous 3D Paint target across bricks, mortar, bevels, spans, and bonded corners, using one screen-sized brush footprint instead of treating each generated face separately.
- Added surface-projected rectangular 3D Paint selections with smooth parent-wall targeting, grid-snapped creation and movement, an outline-only preview, constrained draw and erase, brush-aware fill, clear, and undo.
- Kept version-23 3D Paint bakes compatible and stopped temporary render copies from rebuilding them while loading or navigating painted projects.
- Added a persistent XZ construction grid with major lines and colored axes to every 3D editor camera.
- **Create Fitted Geometry** now builds centered custom-depth solid or barred inserts with single or split leaves directly from selected rectangular or arched Wall openings without requiring connected brick edges, while keeping scaled or rotated planar materials seamless across triangulated faces.
- Added a shared, camera-synchronized **Orbit ViewCube** to the region and Prefab editors; clicking a visible face aligns the camera to that axis.
- Refined 3D navigation with explicit **B: Box Select** in Orbit mode and always-available **WASD** movement in a focused First Person viewport; right mouse and Space now control looking without enabling panning.
- Added the new black-and-blue Creator theme and made it the default, replacing legacy image-based widget chrome with theme-driven rendering and extensible action-group colors. The UI pass also adds delayed localized hover help, compact sidebar and camera navigation, a taller menu-bar timeline option, contextual editor shortcut guidance, and clearer flat status surfaces.
- Consolidated the Creator sidebar into **Project**, **Actions**, **Console**, **Debug**, and **Help** pages. Runtime diagnostics now live in the dedicated Debug page, `Tab` / `Shift+Tab` cycle all pages, and direct sidebar shortcuts are available from the **Game > Show** menu.
- Added the complete **Prefab workflow**: dedicated geometry, 3D Paint, Tile Picker, hierarchical part/component, material-slot, particle, light, naming, and duplication authoring; categorized responsive browsing of editable bundled furniture, decorations, and lighting; grid-aware placement and resizing; and linked instances with shared authored content but independent materials and runtime state. Placed Prefabs move as complete units and support rotate, flip, detach, and reattach operations, smooth wall mounting, contextual single or split Swing/Slide Door interactions, and face-backed support surfaces with snapping, capacity and item rules, persistent surface-local item or decoration placement, robust tiled-surface hit fallback, compact grouped settings, and contextual help.
- Added **Clear Surface Detail** to remove all surface-line guides from every face of selected Geometry Objects in Object mode, from selected faces in Face mode, or from the host faces identified by selected guides in Edge mode, while preserving paint, materials, and generated geometry.
- Added **C: Select Contour** in the 3D Edge Tool to expand a selected rim edge into its closed coplanar boundary, including irregular and arched openings.
- Removed the obsolete **Surface Noise** action and its dedicated face data and renderer path; persistent surface detail now belongs to **3D Paint**.
- Removed **Create Pattern**; surface patterns are authored through **3D Paint** instead of a specialized geometry action.
- Removed **Cut Profile** to keep mesh editing centered on universal geometry operations rather than one-off shape actions.

### Rules

- Made the official `assets/icons/<id>/<state>/<frame>.png` files authoritative, artist-editable RGBA artwork. Every item has separate **Off** and **On** editor rows with independent animation frames; ordinary single-state artwork lives under On while Off remains empty. The torch's former tile files are now reconstructed from its one-frame Off and four-frame On icon bundle, providing one binary art source for UI and world rendering. Item `active` changes automatically select an available `on_tile_id` or `off_tile_id`, removing raw tile UUIDs from the torch script. Mapped state tiles also provide Creator icon defaults: painting stores an independent item icon, while **Load Default** reloads the current tile frames. Action states preserve normal artwork, gray disabled icons, and highlight selected icons without outlines. Palette-driven generation remains only as a missing-art fallback, while the ruleset palette continues to drive avatars.

## Bug Fixes

### Game

- Fixed `ui.spellbook` and `ui.actions` appearing to do nothing when the active character had no matching entries; configured panels now open with an explicit empty state.

### Creator

- Fixed dropdown and palette popups selecting entries below the pointer when they were shifted to stay inside the window.
- Replaced the obsolete, locking **Toggle Editing Geometry** action with a localized **Toggle Grid** action for 2D and 3D construction-grid visibility.
- Fixed the Screen editor losing—or rendering almost invisibly—its 2D grid when the shared editing-geometry overlay was disabled, rebuilt, or composited over black. Screen grids and widget bounds now remain clearly visible as part of the screen-authoring canvas.
- Fixed **Edit Tile Meta Data** dropping `gameplay_tags` when its TOML attribute list was applied. Gameplay tags now round-trip as a string array, remain visible as `gameplay_tags = []` when empty, and are clearly distinguished from the visual tile alias in inline comments and documentation.
- Fixed project-edited item icons only updating in the Creator tree. Painted On/Off frames now refresh the live runtime immediately and override ordinary item artwork in game UI, 2D previews, and 3D world billboards, including state-tiled and non-ruleset items.
- Fixed animated project item icons collapsing to a static billboard after editing one frame; viewport rendering now retains and cycles the complete frame sequence.
- Fixed **Load Default** resolving the already-edited project icon instead of the underlying tile, bundled ruleset artwork, texture, or generated fallback.
- Fixed the Pixel Editor initially fitting images to its pre-maximized size before snapping to the available canvas after the first stroke. Escape now closes any open full-screen editor in addition to the existing Command/Ctrl + ] shortcut.
- Fixed **L: Edge Loop** treating selection expansion as a topology edit and unnecessarily rebuilding the scene.
- Fixed hover help sizing and truncation, added direct shortcuts to sidebar-tab help, made help available while hovering the selected action, clarified the Debug icon, and corrected semantic Debug output colors across wrapped lines while hiding redundant severity labels.

---

# Eldiron v0.93.0

## Improvements

### 2D Gameplay

- Added gameplay tags to **Edit Tile Meta Data** and new `entered_tile` / `left_tile` character events, allowing painted tiles such as chairs, water, lava, and traps to carry their interaction triggers without separate synchronized sectors.

### Procedural Recipes

- Added `.recipe` files for procedural materials and tiles. Materials are reusable, can work in global or pattern-local space, and can produce color, surface data, and normal height from noise and simple math. The examples include stone, mortar, metal, wood, marble, bricks, and planks, and the CLI can render previews or watch a recipe while it is being edited.
- Tile recipes can now describe geometry as well as the surface. The first use is a configurable wall niche whose opening, interior, and border material all come from the tile, so a Source map only has to place that tile.

### Rules

- Rulesets are now proper project-selectable packages made from ordinary TOML files. A game can extend the official ruleset, replace parts of it, or ship a completely different classless or level-less ruleset without fighting hardcoded RPG assumptions.
- The action runtime is now shared by combat, spells, conditions, gathering, crafting, item use, and sandbox-style skills. Rulesets own their attributes, formulas, costs, targets, ranges, cooldowns, equipment rules, and progression.
- The official ruleset now has a complete level 1–10 path for Warrior, Cleric, and Ranger, along with the Skeleton race, timed conditions, new spells and abilities, more equipment, spell reagents, collectibles, resource nodes, and a much larger crafting loop.
- Added Words of Power as an optional way to invoke normal ruleset actions. Games can use words, runes, icons, buttons, or text input without needing separate spell implementations.
- Added the reusable Actions panel and assignable command slots. It shows the full class catalogue while the quick bar stays small, and actions can be dragged or assigned to slots.
- Rules-aware tooltips, cooldowns, requirements, locked actions, icon fallbacks, and effect particles now work across the action, spell, inventory, and equipment UI. Validation and terminal inspection were expanded alongside this work.

### Examples

- Hideout2D is now the main ruleset test game. It uses the new package model, has a proper northern dungeon and Skeleton enemies, and replaces the old demo NPC loop with the multi-stage **The Bell Below** quest.
- Stonefall is growing into Eldiron's Dungeon Master-style example. It now opens with a recipe-backed character screen for choosing a name and starter class, then uses that class's real ruleset stats, equipment, inventory, abilities, and spells. Companions can join dynamically during play, starting with Alden, a Cleric who brings his own equipment, reagents, and healing spell. The dungeon also uses the shared Words of Power system, official Orc and Skeleton avatars, ruleset loot, a small encounter path, and a Bone Key objective.
- Eldiron Source gained the dungeon controls Stonefall needed: varied ceiling heights, wall profiles, tile-owned niches, wall features, collision-aware openings, and active item lights. The player now starts with a real ruleset torch instead of a light faked onto the character.

### Documentation

- Reworked the ruleset documentation around authoring and extension, and brought the official reference up to date with progression, actions, spells and their power words, races, conditions, items, resources, and crafting.

## Bug Fixes

### Procedural Recipes

- Fixed sparse palettes flattening procedural material ramps into a single color.

### Game

- Fixed two large UI slowdowns: fallback fonts were being reparsed for every label, and the Actions panel was repeatedly rebuilding rules data. Stonefall now runs smoothly with the panel open.
- Fixed sticky actions and cooldown feedback. Attack stays selected between uses, but its button is visibly unavailable while cooling down, and clicking the player profile still opens the inventory.
- Fixed Stonefall enemies giving up permanently after the player escaped. They return to patrol, re-engage later, retaliate when hit, and ranged enemies stop at weapon range.
- Fixed player death leaving the character beside the enemy that killed them. The player now returns to the authored entrance with restored health.
- Fixed corpse looting so opening a container also makes its contents reachable. Items can be dragged straight onto a character profile to place them in the first free inventory slot.
- Fixed long conversations and choice lists fighting over the small Messages widget. Choices now scroll with the conversation and provide a compact way back when they move off-screen.
- Fixed Hideout's Use, Look, Attack, and Take shortcuts, along with unresolved starting ability and spell names on the class-selection screen.
- Fixed several early Stonefall environment problems, including broken tile seams, flat materials, fake character lighting, and wall “insets” that were not real recesses.

### Creator

- Fixed project-tab switching occasionally restoring stale scene and editor state, especially with cloned projects.
- Fixed text copy/paste fighting with Eldiron's separate object and image clipboard.
- Fixed 2D Rect painting so painted tiles preview during a stroke, commits and undo/redo update only the touched scene chunks instead of visibly rebuilding the whole project, and unchanged cells no longer create empty undo entries.
- Fixed Rect painting on Source-built geometry with continuous procedural recipe UVs. Sparse cell overrides now use the face's stable paint coordinates while preserving its original seamless material UVs.

---

# Eldiron v0.92.1

## Improvements

### Creator

- Improved **3D Paint** attachment with persistent logical surface identities and object-local paint coordinates, so paint and stamps follow Geometry Objects when they are moved, rotated, or scaled.
- Preserved painted surfaces through common continued-modeling operations where the surface correspondence is clear, including face extrusion, inset, subdivision, triangulation, and common face/edge splits; destructive topology rebuilds remain best-effort.
- Reduced **3D Paint** undo/redo memory use by storing only the paint state before and after strokes and Clear All instead of cloning the complete Region.

## Bug Fixes

### Creator

- Fixed severe editor lag and excessive GPU activity while moving the mouse, especially in 2D projects on Linux/Wayland, by capping pointer-driven redraws and coalescing redundant 2D hover events.

### Renderer

- Fixed Raster 3D pipeline creation failing on GPUs with the minimum 16 vertex-attribute limit after adding persistent paint attachment data.
- Fixed 3D Paint stamps remaining at their original world position after their attached geometry was transformed.

---

# Eldiron v0.92.0

## Improvements

### Creator

- Added the first **3D Paint** system for painting directly onto 3D region surfaces, including persistent per-region/chunk surface-space paint layers, camera-independent strokes, depth-tested surface stamps, Surface/No Clip painting, undoable clear-all, editor/game rendering paths, material-aware Coat/Replace modes, and a dock workflow for visibility, draw/erase/pick, brush presets, brush shapes, materials, finishes, palette slots, generated tile/brick/arch patterns, and stamps such as grass, rubble, leaves, flowers, vines, roots, bushes, trees, candles, footprints, mud, puddles, and dirt/color touchup.
- Reworked project palette ownership into a fixed **Ruleset Palette** for rules-owned gameplay visuals plus an editable 256-entry **Art Palette** for tiles, drawing, 3D Paint, palette picking, and artist-facing color work; the Art Palette defaults to the Endesga 64 colors and restored palette loading/editing for art workflows.
- Moved material rendering toward material-family IDs and the shared material library so tiles and 3D Paint can select abstract material/finish combinations such as stone, dirt, foliage, water, glass, mirror, emissive, skin, bone, and wax instead of carrying unrelated per-tile PBR sliders through the authoring UI.
- Replaced the older optional render-style paths with the Nomad-style material renderer direction for 3D views, including material-aware lighting/post treatment used by both iso and first-person rendering.
- Added copy, cut, and paste support for selected 3D Geometry Objects, including fresh object IDs, undoable pastes, selection of the newly pasted objects, and placement at the current 3D mouse hover/hit point.
- Added the first block-driven 3D building workflow with a **Blocks** dock and Lego icon, 3D-rendered block previews, practical dungeon stamps such as floor+wall, floor+wall+ceiling, corner, doorway+floor, stairs, 1x1 and 2x2 solids, click/drag line and rectangle stamping, Place/Replace/Erase modes that operate on whole block instances, a dedicated block grid with active-plane placement/preview, stack levels, 90-degree rotation, and component-aware height/width shortcuts where walls, posts, columns, ceilings, and lintels resize intelligently, floors ignore height changes, and widened doorways grow the opening without thickening the side posts; the older Builder Tool is hidden while this workflow takes over.

## Bug Fixes

### Creator

- Fixed generated inventory and equipment icons so rules-owned item color indices use the Ruleset Palette, matching the equipped avatar rendered in the game world.
- Fixed isometric gameplay preview rendering so sky-colored outdoor fill and post/bloom treatment no longer wash out tile contrast when switching from editor iso view into game mode.

### Windows

- Fixed the WiX MSI installer so Eldiron Creator installs per-user under `%LOCALAPPDATA%\Programs\EldironCreator` and updates the user `PATH`, avoiding administrator rights for the installed executable.
- Fixed right-mouse isometric camera panning in the Creator on Windows so raw mouse-motion deltas keep their fractional precision instead of feeling slower than Ctrl+left drag panning.

---

# Eldiron v0.91.0

## Improvements

### Creator

- Added the first official Eldiron Ruleset documentation and ruleset direction, covering the move toward unified race, class, item, combat, progression, and visual defaults for v0.91.
- Added 8-direction Avatar perspective support and PNG Avatar Atlas import/export so artists can edit character frames outside the embedded JSON data.
- Improved **Edit Geometry** action parameters by grouping metadata and transform values into separate TOML sections for easier editing.
- Improved scripted 3D Geometry Object areas so `set_attr("visible", ...)` updates the backing object visibility, while `set_attr("blocking", ...)` updates object solidity and rebuilds runtime collision/navigation.
- Improved hidden 3D Geometry Object handling so hidden objects are still available to the scene and can be revealed later through script.
- Fixed rotated **Create Pattern** repeats so the pattern fills the selected face in rotated pattern space instead of collapsing into a small central area.
- Fixed **Create Pattern** guide mode and minimap previews on vertical/transformed faces, including clipped tile guide lines on triangular/sloped face boundaries and shared pattern fitting across coplanar subdivided faces.
- Fixed 3D face texture offset and rotation controls so arrow-key nudging and the **Edit Texture** action follow each face's UV winding instead of moving mirrored faces in the wrong direction.
- Reintroduced the **Builder Tool** as an instant click-to-bake workflow that turns Builder Graph box and cylinder primitives into editable 3D Geometry Objects instead of procedural scene-time host data.
- Reworked **Surface Noise** to blend materials in the 3D shader from stable world-space noise instead of adding render tessellation or UV-dependent distortion.

### Game

- Added Messages widget options for press-to-continue overflow pauses, explicit script pauses, timed pauses, input blocking during pauses, and mouse-wheel scrollback.
- Improved mesh collision for direct 3D Geometry Object cutouts so actors can move through wall openings without colliding against stale hidden geometry.
- Improved mesh floor movement on narrow bridges and stepped geometry by sampling reachable floor support across the actor radius instead of relying only on the center point.
- Improved mesh `goto` movement on stairs by trying stair-aware direct floor stepping before falling back to navgrid pathing.
- Improved first-person stair traversal by smoothing the visual camera height while keeping collision and actor position tied to the real floor height.
- Fixed dynamic entity collision so actors on different vertical levels no longer block each other in XZ when their height ranges do not overlap.

### Rules

- Added headless rules interaction tests covering scripted character attacks, `damaged` event payloads, NPC retaliation, and attack cooldown blocking.
- Added headless death and loot regression coverage for lethal attacks, `death` / `kill` event delivery, item drops, and dead-target attack blocking.
- Added headless spell regression coverage for ruleset spell damage, `damaged` payloads, MP costs, spell cooldowns, and healing caps.
- Added negative spell regressions for invalid targets, not enough MP, and lethal spell casts firing `death` / `kill` once.
- Added official ruleset regressions for Warrior defaults/loadout, Cleric spell unlocks, Human/Orc hostility, official weapon damage, and official spell costs/cooldowns.
- Added terminal ruleset validation and summary commands for the bundled official ruleset and resolved project rules overrides.
- Added a terminal character rules inspector that resolves race, class, level, attributes, unlocks, loadout, spell details, and combat rolls from the official ruleset.
- Added a terminal item rules inspector for weapons, armor, and clothing, including damage rolls, attributes, category rules, and visual/avatar metadata.
- Added a reusable official torch item template with script source, lit/unlit state text, tile switching, light emission, a bundled off tile, a bundled four-frame lit animation tile, and rules-owned burn durability.
- Added the official ruleset economy with copper, silver, and gold denominations, compact wallet formatting, and monetary coin items.
- Added the first Ranger ruleset slice with bow-based DEX damage, a hunting bow, wooden arrows, ranged range validation, and terminal/rules regressions.
- Added an official training spear and first-class stackable inventory support for ammunition, including stack merge, quantity decrement, text display, and slot badges.
- Made bow ammunition quantities rules-owned and updated generic action item costs to count and consume stack quantities, preparing the same path for spell reagents and crafting materials.
- Added the first official spell reagent, `blessed_herb`, and made `minor_heal` consume it through the shared action resource path.
- Added the `Citizen` civilian class and initial profession definitions for merchants, blacksmiths, tailors, herbalists, fletchers, innkeepers, and trainers.
- Added the first official materials and recipes, including arrow fletching and blessed herb preparation with stack-consuming recipe tests.
- Added open profession growth with skill-gated recipes, including the first `fletching` and `herbalism` recipe gates.
- Changed `blessed_herb` into a Cleric restoration recipe that consumes gathered `wild_herb` and requires `minor_heal`.
- Added the first official resource node, `wild_herb_node`, with gather output and respawn behavior.
- Added `gather herbs` as a text command that resolves to the ruleset `gather_herbs` action.
- Added `craft <recipe>` text commands for ruleset recipes such as `craft blessed herb`.
- Added action skill gates and a first `green_wood_node` / `gather_wood` loop for woodworking materials.
- Added `bird_nest_node` / `gather_feathers` and a headless gather-to-craft-to-bow regression for wooden arrows.
- Added the first command-slot input model for screen buttons and key mappings, with `control.*`, `intent.*`, `rules.*`, and `ui.*` command namespaces plus legacy button migration.
- Added the first rules-aware UI description/state pass: inventory/equipment/world-item and command button tooltips, plus visual cooldown overlays for rules command buttons.
- Updated official item visuals with a wooden training sword, palette-driven axe, mace, spear, bow, shield, and arrow masks, and item descriptions for look/text paths.
- Made attack intent range rules-owned so the same attack icon uses melee range for melee weapons and bow range for Rangers, even in projects with old character intent-distance data.
- Fixed 2D directional attack targeting so ranged weapons scan along the chosen direction to weapon range instead of only checking the adjacent tile.
- Fixed hostility resolution for placed race-named character templates, so attacking an Orc instance can use Orc/Human race relations even if the instance has no explicit race override.

---

# Eldiron v0.9.12

## Improvements

### Creator

- Added a Geometry Object minimap path for 3D region editing, drawing a top-down XZ wire projection with selection highlights for objects, faces, edges, vertices, and surface-detail lines.
- Extended 3D Geometry Objects with area metadata so named objects can act as gameplay areas for sector-style script destinations such as `goto`, `teleport`, and `random_walk_in_sector`, spawn object-linked items, and fade with **Hide in Iso**.
- Improved **Create Box** in 3D edge mode so a selected floor edge can attach a wall box to the face below it, with wall thickness taken from the current grid step.
- Added **Cut Profile** for selected 3D Geometry Objects, starting with centered crenellation/battlement cuts across the full object.
- Added **Cut Stairs** for selected 3D Geometry Object faces, deriving a stair profile from one top face and one adjacent side face while keeping the result as a single object.
- Added **Game / Shortcuts** for overriding editor shortcut bindings by stable action ID, with the 3D Object, Vertex, Edge, and Face tools defaulting to `O` / `V` / `E` / `F` while preserving in-tool commands such as vertex fill, edge-loop selection, object rotation, and tile application.
- Restored the surface-detail drawing workflow so switching from a selected face to the Linedef / Edge Tool enters detail mode and lets clicks add surface points on that face.
- Added **Create Pattern** for selected 3D faces, with guide mode for editable surface-line stamps and relief mode for generated raised pattern geometry. Patterns include discs, triangles, quads, lines, regular or interleaved tile grids, irregular rounded cobbles, and alternating comma-separated sequences, with **PATTERN** and **BACKGROUND** HUD material slots for relief generation.
- Improved action parameter editing so current Create Pattern TOML values are preserved across undo/refresh cycles, and added a modular minimap preview overlay hook used by Create Pattern to show the current pattern outline before applying.
- Added **Create Face** for closed 3D surface-detail loops, creating a new selectable coplanar face without cutting through the host object so drawn footprints can be extruded into new geometry.
- Added a rounded profile option to **Create Ridge** and **Create Groove** for softer surface-line details such as vines, roots, cables, and organic wall carving.
- Added arrow-key texture editing for selected textured 3D faces: arrows adjust offset, Shift+Left/Right rotates, and Ctrl/Cmd+arrows scales.
- Fixed surface-detail `L` expansion so selecting one point or segment of a stamped or drawn guide loop can select the whole connected surface-detail component.
- Fixed leaving surface-detail mode so switching back to Face, Vertex, or Object mode returns to normal geometry selection instead of keeping detail-mode picking active.
- Replaced the old Organic paint tool path with a **Surface Noise** action for selected 3D faces; the action exposes a `NOISE` HUD material slot for tile/color assignment and clearing, and noise is stored per face/evaluated from object/world-space coordinates so adjoining noisy faces can stay continuous around corners.

## Bug Fixes

### Game

- Fixed the isometric game camera follow target so climbing stairs or elevated geometry keeps the player centered instead of drifting with height changes.

---

# Eldiron v0.9.11

## Improvements

### Creator

- Improved 3D grid snapping to use power-of-two edit subdivisions from `1` through `1/32`, matching practical mapping increments for precise mesh work.
- Updated the 3D grid HUD and shortcut slots so `1` through `6` select `1`, `1/2`, `1/4`, `1/8`, `1/16`, and `1/32` snap steps.
- Changed the 3D `,` / `.` shortcuts to step through edit snap subdivisions instead of changing the 2D pixel-grid zoom.
- Improved 2D grid-subdivision button and fallback shortcut handling so the same `1` through `6` snap slots are used consistently across Vertex, Linedef, and Sector tools.
- Improved 3D vertex dragging so moved vertices snap onto absolute grid positions instead of preserving their previous off-grid offset.
- Improved 3D vertex/edge auto-merge so it also runs after gizmo-based vertex movement.
- Improved 3D edge splitting so splitting a selected edge on quad geometry performs a connected quad loop-cut instead of leaving larger unsplit faces.
- Improved 3D edge splitting on triangle and odd-polygon faces so selected-edge splits divide the touched face instead of only inserting an extra midpoint into the same polygon.
- Improved 3D Face Subdivide so neighboring faces share the new boundary midpoint vertices, preventing detached T-junctions around subdivided faces.
- Improved 3D cutouts on split faces so surface-detail loops that span multiple coplanar face pieces rebuild the full coplanar surface instead of cutting only the small host quad.
- Improved 3D gizmo and vertex/surface marker sizing so handles scale from camera distance instead of selected object size, keeping handles closer to large objects and less overwhelming on tiny details.
- Improved the 3D HUD coordinate readout to show three decimal places normally, four decimal places at `1/16`, and five decimal places only at the `1/32` grid step.
- Improved the 3D HUD coordinate readout so selected Geometry Object, face, edge, vertex, and surface-detail positions stay locked while hovering or dragging over other 3D objects.
- Improved 3D Object Tool multi-selection movement so dragging a selected object or its move gizmo moves the selected objects together.
- Improved 3D geometry dragging on small grid steps so free vertex, edge, face, and object movement uses a stable drag plane, and gizmo movement can skip across multiple snap points to keep up with the cursor.
- Improved 3D Object Tool rotation so `R` rotates selected Geometry Objects around Y, while `Shift+R` rotates around Z for standing objects on end.
- Added a 3D-only HUD length readout for selected Geometry Object edges, selected surface-detail segments, and the active surface-line drawing segment.
- Added 3D rectangle selection for Geometry Objects, faces, edges, and vertices, with Shift adding to the selection and Alt/Option removing from it.
- Improved 3D character and item placement so entity drops and moves can choose and render on the floor below overhead Geometry Object roofs instead of snapping onto the highest overlapping surface.
- Improved mesh character movement so tiny seams between adjacent walkable Geometry Object floors do not block traversal in either direction.
- Improved 2D/isometric movement input so simultaneous cardinal keys stay cardinal-only, using the most recently pressed direction instead of emitting diagonal movement actions.
- Improved 3D Edit Face Texture selection handling so explicit face selections edit only those faces, while object selections still edit all faces when no individual faces are selected.
- Improved 3D Edit Face Texture live updates so UV offset, scale, and rotation changes refresh the editor scene immediately without needing to start or stop the game server.
- Improved 3D face painting so applying or clearing tile and palette sources respects explicit face selections before falling back to whole-object application.
- Extended Edit Vertex to single selected 3D Geometry Object vertices, allowing exact world-coordinate edits for precise vertex placement.
- Added editor-only 3D preview actions for toggling post-processing and lighting while editing without changing project render settings.

## Bug Fixes

### Creator

- Fixed object-mode `R` / `Shift+R` rotation being intercepted by the Rect Tool shortcut before selected Geometry Objects could rotate.
- Fixed the grid-subdivision HUD buttons painting over the bottom HUD separator line.
- Fixed duplicated Geometry Object selections so duplication is undoable and leaves only the duplicated objects selected at object level, giving multi-object duplicates one group-move selection instead of stale sub-object selections.

### Renderer

- Fixed transparent water/glass volumes hiding opaque geometry inside or behind them, such as bridge elements disappearing inside water areas.

---

# Eldiron v0.9.10

## Improvements

### Creator

- Changed the Game Tool shortcut from `A` to `K` so right-mouse 3D camera movement no longer conflicts with `WASD` navigation.
- Improved right-mouse 3D camera movement by grabbing the cursor and feeding raw mouse-motion deltas into the editing cameras while dragging.
- Extended the same captured right-mouse camera movement path to the Xcode / macOS FFI build.
- Improved direct 3D Create Box behavior so newly-created boxes switch to the Object Tool immediately and remain selected for object-level editing.
- Improved 3D tool switching so stale object, face, edge, vertex, and surface-detail selections no longer keep driving shortcuts after changing tools.
- Improved 3D tool switching so selected objects convert into all faces, edges, or vertices when switching to the Face, Edge, or Vertex tools, and selected faces convert into editable vertices when switching to Vertex.
- Improved 3D Face Fill so selected vertices are ordered around their plane before creating the face, avoiding twisted faces from unlucky selection order.
- Improved 3D Edge Tool feedback so newly-created split vertices are visible immediately after splitting selected edges.
- Improved 3D vertex `X` splitting so two selected non-neighboring vertices on one face split that face along the diagonal instead of leaving an invalid polygon.
- Added 3D vertex/edge `M` merging so selected geometry vertices or edges collapse to their center and affected faces are rebuilt.
- Added 3D vertex/edge auto-merge while dragging, so moved vertices collapse into existing vertices when they land on the same grid position.
- Improved 3D topology cleanup after edge split, merge, fill, drag, and vertex delete operations by dropping degenerate faces, triangulating concave/non-planar faces, and refreshing affected UVs.
- Improved 3D grid HUD feedback by keeping the compact `1` ... `0` shortcut slots and showing the active snap step beside them.
- Improved the 3D grid overlay so visible subdivision lines now match the active `1` ... `0` snap step used by geometry movement, resizing, extrusion, duplication, and surface-detail editing.
- Improved 3D Face Subdivide so all newly-created child faces stay selected, making repeated subdivision work immediately.
- Shortened the 3D object-selection status text so the footer focuses on hidden HUD mode shortcuts instead of repeating visible action shortcuts.
- Fixed the 3D `,` / `.` grid-size shortcuts so they redraw immediately and stay clamped to valid grid sizes.
- Fixed camera shortcuts such as `Cmd/Ctrl+3` so they no longer also trigger the plain grid snap shortcuts.
- Improved the 3D HUD coordinate readout so selected geometry continues to show a useful position even when the cursor is no longer hovering the object.
- Improved the 3D HUD coordinate readout so it falls back to the ground plane when no object is hovered.
- Improved 3D object gizmo sizing so handles stay closer to large selected objects instead of scaling far off-screen.
- Added object-mode `R` / `Shift+R` rotation for 90-degree vertical-axis turns on selected Geometry Objects.
- Added object-wide `T` tile/color application for selected Geometry Objects, matching the face-level material shortcut while applying the current tile source to every face.
- Added per-face 3D texture placement controls for selected faces or selected Geometry Objects, including UV offset, scale, and rotation.
- Improved 3D face texture editing so offset, scale, and rotation parameter changes update the viewport immediately.
- Added direct Geometry Object visibility, solidity, and group-label properties as the foundation for helper geometry, trigger/water volumes, and grouped level pieces.
- Improved mesh collision for direct 3D geometry so walkable faces sample their actual face plane instead of an averaged height, with more robust floor lookup around chunk boundaries.
- Removed legacy terrain/procedural parameter groups from Edit Vertex, Edit Linedef, and Edit Sector; these 2D actions now expose only current map-edit metadata.

## Bug Fixes

### Creator

- Fixed the 3D HUD position readout so the displayed `Y` value uses the actual hovered surface height instead of snapping to the edit grid, avoiding flicker between floor levels.
- Fixed mesh collision movement so actors can step onto low raised Geometry Object floor edges within the allowed step height instead of being blocked by the cap's vertical side.

### Server

- Fixed character lifecycle ordering so the `startup` event is sent before the initial `entered` event for loaded and spawned characters.

---

# Eldiron v0.9.9

## New Features

### Creator

- Added the new direct 3D geometry editing path for Regions, centered on editable **Geometry Objects** instead of the older generated/procedural 3D authoring workflow.
- New projects and newly-created Regions now start with a centered starter box so 3D editing has an immediate object to select, resize, subdivide, paint, and cut.
- Added 3D object, face, edge, and vertex editing through the existing tool vocabulary:
  - **Object Tool** selects and moves whole Geometry Objects.
  - **Sector / Face Tool** selects and edits geometry faces.
  - **Linedef / Edge Tool** selects geometry edges and draws face-local surface lines.
  - **Vertex Tool** selects and edits geometry vertices.
- Added direct 3D face actions for creating and editing blockout geometry, including Create Box, Face Extrude, Face Subdivide, Face Inset, Face Merge, Face Delete, and Cut Opening.
- Added face-local surface detail drawing with persistent point/segment data, including line previews, Escape-to-finish behavior, cube-style point handles, selectable segments, and closed-loop support.
- Added **Create Ridge** and **Create Groove** actions that convert selected surface lines into persistent raised or recessed geometry, with box and triangle stroke profiles and inherited host-surface material sources.
- Added polygon cutouts from closed surface-line loops, allowing window/door-style openings through Geometry Objects without relying on hardcoded arch/window actions.
- Added direct 3D tile and color application for Geometry Objects, including object-wide material assignment, face material assignment, Rect Tool face painting, palette-color sources, and support for tile/color/tilegraph/nodegraph sources through the same tile-source path.
- Added 3D Rect Tool hover previews and live painting on geometry faces, with nudged render geometry to avoid z-fighting against the host surface.
- Added 3D editing HUD updates for the current selection, including localized status text that shows the available object, face, edge, vertex, and surface-detail shortcuts.
- Added dedicated 3D HUD slots for object **MOVE / SIZE** modes instead of reusing tile/material icon slots.
- Added 3D camera shortcut and control cleanup for Iso, Orbit, and FirstP editing views, including arrow-key target panning in 3D editing cameras.
- Added FirstP fly navigation for the Creator: `Space` toggles fly mode, pointer position controls looking/turning, `WASD` moves through the level, and `Escape` exits back to normal editing.
- Added live Rect Tool painting previews in 2D and the new direct 3D path so tile/color strokes appear while dragging instead of only after mouse release.
- Added mesh-collision feeding from direct 3D Geometry Objects, so edited floors, walls, and cutouts participate in 3D movement collision instead of relying on the old procedural 3D path.
<!--- Added the first 2D procedural dungeon builder via the new **Build Procedural** action and `[procedural]` region settings, starting with the `connected_rooms` generator.-->
- Added procedural tile metadata in **Edit Tile Meta**, allowing tiles to be tagged by style, kind, and weight for generated maps.
- Added procedural generation support for entrance/exit marker tiles, weighted item spawns such as doors, and weighted character spawns such as dungeon monsters.
- Added support for endless 2D roguelike-style procedural loops, where scripts can scale `region.procedural.*` settings, rebuild the current dungeon, and place the player at the regenerated entrance.

### Scripting

- Added `world_event(event, value)`, allowing characters, items, and region scripts to delegate orchestration to the World script's `event(event, value)` handler.
- Added `teleport_entity(entity_id, sector, region)` so World scripts can move a player or NPC passed in through a world event.
- Added `build_procedural(seed)` so World scripts can regenerate 2D `connected_rooms` procedural regions during play.
- Added script access to live region procedural settings through context variables such as `region.procedural.room_count` and `region.procedural.characters.skeleton.percentage`, enabling roguelike difficulty scaling before regeneration.

## Optimizations

### Creator

- Improved direct 3D editor responsiveness by coalescing redundant hover/drag events, processing only the newest queued geometry drag, and throttling expensive overlay refreshes.
- Improved Rect Tool responsiveness by using dirty chunk updates and avoiding full geometry overlay rebuilds during common paint drags.
- Improved tile-paint commits so tile-only strokes dirty affected scene chunks instead of forcing a full scene-manager rebuild.

### Client

- Improved wgpu client UI sharpness by switching the RGBA overlay sampler to nearest filtering.

## Documentation

- Rewrote the 3D editing documentation around the new direct Geometry Object workflow, including object, face, edge, vertex, surface-line, ridge/groove, cutout, Rect painting, camera, and shortcut behavior.
- Renamed the 3D-facing tool documentation to match the new shared terminology, including **Sector / Face Tool** and **Linedef / Edge Tool**.
- Added documentation for the new 2D procedural dungeon workflow, including **Build Procedural**, `[procedural]` region settings, procedural tile metadata, door/item generation, character generation, and regeneration behavior.

## Bug Fixes

### Creator

- Fixed Rect Tool previews so they remain visible when editing geometry is hidden, without forcing the rest of the editing geometry overlay back on.
- Fixed the direct 3D Rect Tool paint preview so the preview rectangle follows drag painting again while still using throttled overlay updates.
- Fixed 3D Rect Tool side-face painting so painted tiles are visible without z-fighting against the selected Geometry Object face.
- Fixed face editing so moving and resizing faces preserves visible UV/checker material feedback after the edit commits.
- Fixed direct 3D selection transitions so switching into face editing with no selected face no longer leaves a stale broken gizmo/object-move state.
- Fixed cutout generation so closed surface-line loops create real through-openings instead of capped recesses.
- Fixed renamed/older 3D starter projects with Rect-painted geometry faces failing to load by accepting both legacy face tile-cell maps and the new vectorized tuple-key format.
- Fixed 3D entity and item editor previews so dragged or placed instances snap to edited geometry floor height instead of flickering between world zero and the floor.

---

# Eldiron v0.9.8

## New Features

### Creator

- Restored Creator self-update support for Windows and Linux release builds, matching the GitHub release asset names generated by the release workflow.
- Added macOS update detection that shows the same `Update to v...` button when a newer GitHub release exists, opening the Eldiron releases page instead of trying to replace the signed app bundle in place.

### Client

- Added `--render-debug` timing output for the wgpu client and SceneVM renderer to diagnose adapter/backend selection, frame preparation, draw, overlay, and raster-stage timings.

## Bug Fixes

### Creator

- Fixed self-update release detection so newer versions are compared in the correct direction and the latest release is selected reliably.

### Renderer

- Fixed severe SceneVM Raster 3D CPU spikes in dense scenes with dynamic billboards and particles by caching static geometry separately and updating only dynamic tails instead of rebuilding the full mesh every frame.
- Fixed SceneVM Raster 2D dynamic billboard rendering so static 2D geometry is cached separately and no longer rebuilt every frame when avatars, items, or particles are present.
- Reduced Raster 3D CPU usage by caching static visible / opaque / transparent / particle index splits and reprocessing only dynamic geometry when the camera and static visibility are unchanged.
- Improved 3D hover-picking performance by using cached transformed raster geometry with per-triangle GeoId metadata instead of re-walking and transforming chunk polygons during mouse movement.

---

# Eldiron v0.9.7

## New Features

### Creator

- Added the new brush-based **Organic Tool** workflow for painting surface detail directly onto map surfaces, replacing the older graph-driven organic authoring direction.
- Added a dedicated Organic dock with a live brush preview, visual brush-shape presets, and compact controls for `Base`, `Border`, `Noise`, `Brush Size`, `Border Size`, `Noise Amount`, and `Opacity`.
- Added Organic toolbar controls for `Free / Locked`, `Clear`, and `Active / Deactive`, plus a 3D brush-footprint preview for organic painting in place of the generic hover marker.
- Added renderer style and post-processing controls for a less shiny retro RPG look, including `style = "clean" | "retro" | "grimy"` and post controls for `grit`, `posterize`, `palette_bias`, `shadow_lift`, and `edge_soften`.
- Applied the stylized post-processing controls to Raster 2D as well as Raster 3D, so 2D and 3D views can share the same authored color treatment.

### Server

- Added the `ensure_active` NPC sequence step so scripted routes can enforce stateful interactions such as opening a door only if needed and closing it again afterward.
- Added `hold_speed` for grid-based held movement, so characters can use a fast first-tile `speed` while keeping sustained held movement smooth and continuous.
- Added configurable `[game]` simulation pacing with `simulation_mode = "realtime" | "turn_based" | "hybrid"` and `turn_timeout_ms`, so projects can choose between continuous simulation, fully player-driven turns, or Ultima-style idle turn stepping.
- Added `multiple_choice(entity, prompt, choice_attribute)` for script-defined choice menus using labels authored as character attributes. Selecting an option sends both `{choice_attribute}` and `{choice_attribute}:{index}` back to the offering character.
- Added the new `dialog(entity, node)` system for TOML-authored nested dialogs, including node transitions, continue-style choices, choice events, simple `if` / `unless` conditions, localization/substitution support, and script integration.

### Documentation

- Added Organic Tool documentation covering the new brush-based workflow, dock layout, toolbar controls, and 3D brush preview behavior.
- Added configuration docs for the new renderer style and stylized post-processing settings, including their runtime `world.post.*` / `region.post.*` override fields.
- Clarified the `say(...)` command documentation to show both the default one-argument form and the optional category-color form.
- Moved new `say(...)` presentation documentation from global game config to game widget `[say]` settings.
- Added documentation for script-defined multiple-choice menus and TOML-authored nested dialogs, including localization-key usage and message-widget filtering.

## Bug Fixes

### Creator

- Fixed Organic tool undo / redo and related dock-state restore behavior so brush painting no longer bounces the UI back into the tile picker workflow during restore.
- Improved Organic brush editing so presets are shape-only, thumbnails reuse the current brush colors, and noise is exposed as an actual adjustable paint contribution instead of only a preview accent.
- Fixed project render settings sync so loading a project and editing project settings now apply the same renderer/post/daylight defaults instead of changing the visible sun-shadow state after the first settings edit.

### Renderer

- Softened Raster 3D sun-shadow sampling and increased default shadow biasing in the shader to reduce hard shadow acne seams.
- Fixed two-sided 3D lighting so sun shadows and direct lights use light-facing normals instead of camera-facing normals, preventing surfaces from changing lit state when the iso camera moves.
- Added exact compile-time layout checks for the Raster 3D uniform block to guard against backend-sensitive WGSL/Rust alignment mismatches.

### Server

- Fixed grid-based player movement so the character `speed` attribute now actually affects direct tile stepping, instead of being hardcoded to `1.0`.
- Fixed Eldrin compilation of `say("Text")` so the optional category parameter is truly optional, matching the runtime handler and documentation.

### Client

- Fixed 2D game widgets so `say(...)` speech bubbles render above characters and items like they already do in 3D views.
- Game widgets now prefer their own `[say]` section for speech bubble duration, text colors, and background styling, with legacy global `[say]` config kept as a fallback.
- Messages widgets can now use `handles = [...]` to split regular messages, dialogs, script multiple-choice menus, and inventory offers across different widget placements.
- Messages widgets can optionally draw sender portraits from `portrait_tile_id` with `portrait = true`, `portrait_size`, and `portrait_gap`.
- Fixed bottom-up Messages widget rendering for very long wrapped messages so the newest/lower lines remain visible instead of the message being culled when its first lines overflow above the widget.

---

# Eldiron v0.9.6

## New Features

### Server

- Added the first NPC sequence system for character background workflows, with TOML-authored `behavior.sequences` and step-based `goto`, `use`, and `wait` actions.
- Added sequence runtime script commands `run_sequence(...)`, `pause_sequence()`, `resume_sequence()`, and `cancel_sequence()` so event handlers can coordinate background behavior with reactive NPC logic such as talk, combat, and time-based routines.
- Added timeout- and distance-aware `offer_inventory()` sessions for vendors, driven by the seller `timeout` attribute and `[intent_distance]` setup, with automatic `goodbye` closeout when the buyer leaves range or the session expires.

## Bug Fixes

- Reduced 3D mouse-hover sampling in the Creator and graphical clients to 5 times per second and accelerated static geometry hover picking with `rayon`, improving dense-scene mouse-move performance on projects like `Village3D`.
- Improved the screen Messages widget layout by adding explicit spacing between wrapped message blocks, making consecutive messages easier to distinguish.
- Fixed Messages widget multiple-choice / `offer_inventory()` layout so item names and prices are rendered as separate left/right columns again instead of collapsing into one inline text run.
- Fixed `offer_inventory()` session handling so shop interactions now end with `goodbye` when the buyer times out or moves too far away, instead of allowing stale purchases from an invalid distance.
- Fixed `random_walk()` in 2D so it now uses the same tile-centered pathing behavior as `random_walk_in_sector()`, keeping characters aligned to `.5 / .5` tile centers instead of drifting toward tile boundaries.
- Fixed 2D `random_walk()` / pathfinding hangs by rejecting blocked destination tiles before running unbounded A* searches.
- Fixed 2D `random_walk()` target picking in tight spaces so NPCs prefer nearby walkable tile centers before falling back to continuous random points.
- Fixed 2D blocked-tile movement so actors spawned inside blocking content can step out of their starting tile instead of getting trapped permanently.
- Fixed `goto()` in 2D so low-speed movement no longer stalls from overly aggressive straight-line progress checks while routing around blockers.
- Fixed high-speed 2D `goto()` / path-following so reaching an intermediate path tile no longer incorrectly marks the full destination as arrived.
- Fixed `goto()` so blocking items and entities now stop movement instead of being ignored by the runtime path step.
- Fixed grid-aligned 2D `goto()` so NPCs now stay grid-aligned when blocked by dynamic obstacles such as closed doors.
- Fixed grid `goto()` so temporary blocking by another actor no longer cancels the route permanently and NPCs resume once the blocker moves away.

---

# Eldiron v0.9.5

## New Features

### Creator

- Added tile aliases for single-tile sources via **Edit Tile Meta**, with alias-aware tile lookup across Creator inputs and runtime tile-source usage such as `tile_id` and `set_tile()`.
- Added `Alt/Opt` tile picking to the **Rect Tool**, so clicked 2D/3D rect sources can be sampled from the map and revealed in the tile picker.

### Documentation

- Updated the docs to consistently describe tile sources as supporting UUIDs, tile aliases, and palette indices, including `tile_id` usage, `set_tile()`, and the **Edit Tile Meta** alias workflow.

### Bug Fixes

- Fixed debug-mode Play startup so existing Eldrin `source_debug` scripts are no longer silently regenerated from visual scripts unless the debug source is actually empty.
- Fixed `set_tile()` for entity scripts so player / character tile changes now update through the active server host path and propagate as appearance changes to clients.
- Fixed standalone client palette-index geometry so clients now initialize `rusterix` with the project palette and palette materials before building runtime tiles, matching Creator behavior.
- Fixed 2D movement collision so unnamed internal rect-tool seams no longer behave like blocking walls, while arbitrary sector shapes and real boundary linedefs still block correctly.
- Fixed 2D pathing so tile-based movement targets tile centers instead of tile corners, preventing NPCs from drifting onto `.0` tile boundaries instead of `.5` centers.
- Fixed 2D direct movement so blocked tiles are still respected even when collision comes from tile occupancy rather than linedef walls.
- Fixed `2d_grid` step movement from off-center start positions so forward / backward movement recenters onto the grid instead of falsely treating lateral correction as blocked movement.
- Fixed sector `left` events so leaving a sector no longer routes through the wrong internal event name and is now delivered correctly to Eldrin scripts.
- Fixed Windows mouse-move stutter in dense 3D scenes like `Village3D` by throttling expensive 3D hover-picking in both the Creator and the graphical clients to the game’s 30 FPS cadence instead of recomputing picks on every raw cursor event.

---

# Eldiron v0.9.4

## New Features

### Creator

### Framework

- Added the new `pixels` Winit backend as the default accelerated path, including wasm/Chrome surface-format negotiation and an explicit `softbuffer` fallback feature for platforms or builds that need it.

### Bug Fixes

- Fixed standalone client game-widget mouse release handling so 3D item click intents and world-item drag-and-drop into inventory/equipment slots are no longer dropped on `touch_up()`.

---

# Eldiron v0.9.3

## New Features

### Creator

- Improved the **Remap Tile** action with `remap_all` support, multiple remap modes, and better palette-reduction handling for aggressive color-count changes.
- Added configurable 2D viewport and screen background colors via `background_color_2d` and `screen_background`.
- Improved 2D avatar rendering stability and added `size_2d` for character avatars, allowing 2D-only avatar scaling without affecting the 3D `size` billboard scale.
- Added **World** and **Region** scripting entries to the project tree, plus runtime `world.*` / `region.*` render and post overrides for palette remap, fog, background, and related visual settings.
- Added automatic item drag-and-drop between world, inventory/equipment slots, and terrain in both 2D and 3D game views.
- Added the first expandable party-bound UI layer for screens, including `party` widget bindings, portrait button support via `portrait_tile_id`, and party-aware inventory/equipment slot interaction without breaking existing player-bound screens.
- Added configurable 2D visibility / LOS masking via `visibility_range_2d` and `visibility_alpha_2d`, including runtime `world.render.*` / `region.render.*` control and tile-blocked sight using `MapMini`.
- Added optional click-based 2D intents via `click_intents_2d`, optional 2D terrain auto-walk via `auto_walk_2d`, and optional 2D target highlighting via `target_rect_color`.

### Bug Fixes

- Fixed Entity Tool delete handling so character/item deletion no longer hangs from the keyboard path.
- Fixed tile metadata blocking changes so tile status, live tile caches, and runtime blocking update immediately without requiring a save/restart.
- Inverted 2D editor arrow-key panning on Windows and Linux so the cursor keys move the view in the expected direction, while keeping macOS behavior unchanged.
- Added `Home` / `End` keyboard support to text editing widgets, including line start/end navigation and `Shift` selection in both single-line and multi-line editors.
- Fixed `Extrude Linedef` so it no longer duplicates the base vertices / bottom edge of the source linedef during extrusion.
- Fixed Messages widget word wrapping so wrapped lines no longer intermittently show `...` from the text truncation path.
- Fixed Creator Debug Log auto-opening so general scripting warnings/errors, including runtime setup script failures, are surfaced more reliably instead of only some startup cases.
- Fixed 2D `random_walk_in_sector` target picking so NPCs no longer jitter against sector borders from repeatedly choosing borderline-invalid walk destinations.
- Added the Eldiron Creator version number to the window title bar.

### Documentation

- Added docs for `background_color_2d`, `screen_background`, and the new `size_2d` character attribute.
- Added docs for the new world/region scripting tree items and the `world.render.*`, `region.render.*`, `world.post.*`, and `region.post.*` runtime override paths.
- Added docs for party-bound screen widgets, portrait buttons, and the new `party_index`, `party_role`, and `portrait_tile_id` character attributes.
- Added docs for `click_intents_2d`, `auto_walk_2d`, `target_rect_color`, and 2D intent cursor support on screen widgets.

---

# Eldiron v0.9.2

## New Features

### Server

- Added a new high-level `attack()` combat command that uses progression-based base damage, weapon damage kinds, and the shared combat rules pipeline.
- Expanded combat rules to support both `outgoing_damage` and `incoming_damage`, allowing attacks to be shaped before and after defense.
- Added a new progression rules layer with configurable `level` / `experience` attribute names from Game Settings.
- Added `progression.damage` so combat base damage can be derived from progression formulas instead of being hardcoded in scripts.
- Added `gain_xp(...)`, automatic kill XP via `progression.xp.kill`, and `level_up` events when XP thresholds are crossed.
- Added rules-driven progression messages for XP gain and leveling up, localized through the locale system.
- Added `race` and `class` character metadata, including rule-layer support through `races.<race>` and `classes.<class>` for progression and combat formulas.

### Creator

- Added the first release of the new text-based **Builder Graph** workflow, including a script editor with live preview and reusable Builder assets.
- Added Builder presets such as **Table**, **Wall Torch**, **Wall Lantern**, and **Campfire**, plus improved Builder picker previews and undo-aware deletion from the Builder board.
- Added stable 3D wall and floor point placement for vertex-hosted Builder props, including inside/outside wall placement for wall-mounted assets like torches and lanterns.
- Reworked the Tile Node Graph FX workflow with explicit **Particle Spawn**, **Particle Motion**, **Particle Render**, and **Light Emitter** nodes, plus a one-click **Particle Template** starter setup.
- Added live particle minimap previews, particle/light tile thumbnails, ramp-based particle coloring, optional **Flame Base**, and runtime propagation of Tile Graph particle updates into the 3D editor preview.
- Exposed `attack` and `gain_xp` to scripting.
- Added config-aware `PLAYER.LEVEL`, `PLAYER.EXP`, and `PLAYER.EXPERIENCE` support for text widgets and localized text.
- Added config-aware `PLAYER.FUNDS` support and a configurable `stats` text command driven from **Game / Authoring**.
- Added tab-stop support for text widgets via `\\t` and `tab_width`, making aligned HUD/status layouts easier to build.
- Added a persistent Authoring mode and dock for entering room, connection, entity, and item metadata as TOML, including starter templates and undo / redo support.
- Added a new **Palette Tool** mode with its own **Palette** dock, dock-only palette board editing, `Apply Color`, minimap color picking, and per-entry material properties for roughness, metallic, opacity, and emissive.
- Added **Game / Authoring** for global startup text, exit presentation, terminal behavior, and text-style color configuration.
- Added embedded text-style play directly inside the Creator Game Tool, including colored transcript output, command input, inventory display, and shared text-session behavior with the terminal client.
- Added a starter project browser for new projects, driven by a repo manifest and offering built-in 2D and 3D starter templates.
- Creator now persists and restores the region camera mode used for editing, so saved 3D projects reopen in their 3D view.
- Added a new **Filter Geometry** editor action with `All` / `Dungeon` modes plus `Dungeon No Ceiling`, making it easier to texture Dungeon Tool geometry in crowded 3D regions by hiding terrain, non-dungeon generated features, and unrelated 3D editing overlays.
- Added `GEOM / DETAIL` modes to the 3D editor HUD, separating world-geometry editing from direct surface-profile editing.
- `Vertex`, `Linedef`, and `Sector` now support direct 3D detail editing on clicked wall, floor, and ceiling surfaces without switching into a separate editing-surface mode.
- Removed the old `Set Editing Surface` workflow in favor of staying in the normal 3D view while editing profiles.
- Added **Build Room** for generating room floor, wall, ceiling, and optional front-lip geometry from a selected wall sector.
- Moved `Apply Tile` / `Clear Tile` from the action list into the **Tile Picker** dock as dedicated buttons.
- Added action-aware tile assignment in Region geometry, so Tile Picker apply/clear can target HUD material slots exposed by actions such as **Build Room**.
- Improved `TheTextView` and `TheListItem` with richer text/styling support used by the new text-play and starter-browser UI.

### Documentation

- Added Builder Tool documentation for the new `.buildergraph` workflow, including a full **Wall Torch** example and host-target guidance.
- Added Palette Tool documentation covering Palette mode, the Palette dock workflow, minimap color picking, and palette material assignment.
- Updated the Tile Node Graph docs to cover the new particle/light authoring workflow, particle template setup, output connections, and **Flame Base**.
- Expanded the Rules docs with progression, leveling flow, automatic kill XP, and progression message examples.
- Updated command, event, widget, and localization docs to cover `attack()`, `gain_xp()`, `level_up`, XP/level placeholders, and text-widget tab alignment.
- Added new documentation pages for **Features**, **Eldiron Architecture**, and **Authoring**, plus a stronger top-level **Getting Started** guide.

### Text-Style Play

- Added a first text-style terminal client that can load and play `.eldiron` projects without graphical assets.
- Added authored room titles, descriptions, exits, entities, items, and corpse presentation to the terminal client.
- Added terminal command aliases, realtime ticking, text exit navigation, and configured player-intent commands like `attack orc`.
- Added text targeting by character `name`, `race`, and `class`, plus a configurable `stats` command for inspecting player attributes in text gameplay.
- Added terminal presentation controls through **Game / Authoring**, including exit styles, message colors, character color rules, and auto-attack behavior.
- Added shared text session/gameplay logic used by both the terminal client and the embedded Creator text-play mode.
- Added text inventory display, nearby-attacker handling, corpse/item room fallback near sector boundaries, and drop/fall cues for newly dropped items.

---

# Eldiron v0.9.1

## New Features

### Creator

- Added a new **Game / Rules** TOML document with its own project tree item, data editor, and undo / redo integration.
- Added a new **Game / Locales** TOML document for project localization, separated from game settings.
- Added a new **Game / Audio FX** TOML document for generated sound effects, including in-editor preview via the `Play` button.
- Extended the `Game` tree so **Settings**, **Rules**, **Locales**, and **Audio FX** are distinct TOML entries, while **Debug Log** and **Console** remain separate runtime/output items.
- Added a new **Game / Console** dock for inspecting and navigating live runtime state, including root, character, and item focus plus interactive console commands.
- Improved script debugging with live execution feedback.
- Added persistent last result / error feedback so one-shot calls remain visible after execution.
- Added `if` condition feedback, including `True` / `False` values and a muted not-taken highlight.
- Added inline variable value mirroring so assignment targets show their current value after execution.
- Added 3D editor billboard previews for region entities and items, so placed instances are visible in 3D even without full runtime geometry.
- Improved 3D Sector tool selection so sectors without direct geometry can still be selected from the world hit position.

### Server

- Added project-wide combat rules with per-kind overrides for incoming damage.
- Added the `damaged` event for ruleset damage reactions. It receives final incoming damage after rules are applied, while the server commits damage automatically after the event returns.
- Integrated damage kinds across combat, including physical, spell, and custom kinds such as fire.
- Added automatic combat messages driven by rules and localized through the new locale system.
- Added automatic combat audio driven by rules, including per-kind overrides and support for generated Audio FX.
- Added per-weapon and per-spell audio overrides via item attributes such as `attack_fx` and `hit_fx`.
- Added configurable combat message categories in rules.
- Added `locale = "auto"` support to resolve the active language from the system locale.
- Added support for localized custom `message(...)` strings with named parameters and shortcut resolvers like `self.*`, `attacker.*`, and `target.*`.
- Added world time resolver keys for text and messages: `WORLD.HOUR`, `WORLD.MINUTE`, `WORLD.TIME`, `WORLD.TIME_12`, and `WORLD.TIME_24`.
- Deprecated legacy `took_damage` while keeping runtime compatibility for older content.

### Audio

- Added generated built-in Audio FX definitions such as `attack`, `hit`, `door_open`, `fire_cast`, and other reusable small effects.
- Made generated Audio FX available through the normal audio playback path, so `play_audio(...)` works for both assets and generated effects.
- Added rules-driven combat audio that can trigger generated effects like `attack` and `hit` automatically.

### Documentation

- Added dedicated documentation for **Rules** and **Localization**.
- Updated scripting docs to cover realtime debugging, persistent values, and condition feedback.
- Updated audio docs to cover `Game / Audio FX`, combat audio integration, and Audio FX parameters.
- Updated scripting and event docs to reflect the new `damaged` event, damage kinds, and `source_item_id`.

---

# Eldiron v0.9.0

## New Features

### Creator

- New **Avatar** based character *skinning system*.
- New *Duplicate* tool for vertices, lines, sectors.
- New paint tools: *Selection, Paint Bucket, Eraser, Picker*.
- New 3D and 2D renderer using rasterization for faster performance.
- Better terrain creation tools.
- Switched action parameters to be TOML based.
- Procedural geometry actions: *Create Fence*, *Create Palisade, Create Stairs, Create Campfire*.
- First procedural geometry props using the *Create Props* action.
- Terrain and avatars are now drawn in both 3D and 2D.
- Added audio support to Eldion (WAV + OGG) and added the corresponding host scripting commands ("play_audio", "clear_audio", set_audio_bus_volume").
- Support for spells!
- Added patrol (walks along linedefs).
- Eldiron Creator now supports multiple projects.
- New `say()` script command which shows messages above the emitting entity.
- New `time` event which reports full in-game hours.

---

# Eldiron v0.8.100

## New Features

### Creator

- New terrain system:
  - Region settings turn terrain on / off and set a default tile_id.
  - Vertices control height and terrain smoothness and can be associated with a billboard tile (of configurable size).
  - Sectors can either exclude (cut out) terrain (for houses etc) or create ridges of varying height, width and steepness.
  - Rect tool now paints on terrain.

- "Edit Sector" action can now apply tags to sectors.
- Geometry can now be made visible / invisible without rebuilding the BVH. This lays the foundation to be able to hide roofs and other geometry in-game on the fly.
- 'Shift' + Click in the vertex tool now adds vertices in both 2D and 3D.
- Rectangle selection mode now works with all 3D cameras (previously only worked in 2D).
- New 3D Gizmo for moving vertices / linedefs and sectors along the current plane in 3D camera modes (previously only worked in 2D).
- "Automatic" mode for Actions. Apply actions automatically when clicked (or a parameter changes).
- New Azimuth / Elevation settings for the Isometric camera.
- Palette now has its own entry in the project root
  - **Clear Palette** action
  - **Import Palette...** action
  - **Remap Tile** action (Remaps a tile to the current palette)
- Pressing Cmd / Ctrl during dragging of **sectors** moves all embedded sectors with the sector. Useful for moving complete houses etc (in 2D).
- Sector creation with the linedef tool: By default manual mode is used which only closes polygons based on the click history. When Cmd / Ctrl is pressed auto mode is used which tries to close polygons automatically (also allows closing of old polygons). Auto mode however fails when operating in a grid (Rect tool).
- New **Debug Log** project tree item. Shows debug output from the server when running.
- New **Entity Tool** to move and delete entity and item instances on the map.
- New **Game Input** switch to send keyboard events directly to the running game from within the editor.
- New **Apply Tile** action now has a repate mode setting (repeat / scale).

- **Items** can now be associated to Door / Gates (i.e. profile cutouts), controlling blocking states, visibility and more. The item name can be entered in the sector settings.
- Door / Gate billboards can now be animated when visibility changes, with scrolling up /down, left / right or fading in / out.

- Switched from Python to my own scripting language: **Eldrin**. Old projects need to be tweaked to work again.

### Renderer

- Support for **vertex-weighted texture blending**.
- Fixed a bug where transparent billboards would prevent proper ambient occlusion / shadow tracing.

### Client

---

# Eldiron Creator v0.8.90

## New Features

### Creator

- New UI concept: A project tree view now drives the content shown in the dock window (instead of Tools). This also drives a new Undo / Redo system, each dock window has its own undo / redo stack.
- Maximizing the tile picker now reveals the new tile editor. Edit tiles directly in Eldiron and see them update the region in realtime.
- The action list has been expanded and is now central to nearly all functionality inside Eldiron. A lot of new actions were added covering all aspects of Eldiron.
- The Rect tool now works in 3D, draw tiles directly on surfaces.
- New 3D editing actions include creation of gates and doors within surface holes, material settings for tiles and more.
- Now localization system and initial Chinese, Taiwanese, Spanish and German translations for the Creator.
- Added a minimal starter project for new projects.

### Client

- Switched from software based rendering to GPU based rendering for 2D and 3D. 3D is utilizing PBR shading and ray tracing.
- A new collision system for extruded surfaces allowing opening / closing passages.

## Bug Fixes

- A DPI setting > 1.0 could crash Windows and Linux machines.
- In 2D mode drawing blocking tiles would not make them blocking.
- And many others ...

---

# Eldiron Creator v0.8.80

## New Features

### Creator

- New visual real time shading language for materials and more.
- New 3D editing functionality. 3D views are now integrated into the editing workflow.
- New "Action" system. Apply actions based on geometry and UI selections.
- New default 256 color palette.
- The project format changed a bit. If your project does not show tiles anymore, load it into a text editor and replace "floor_source" with "source".

### CI

- Build clients for all platforms at release.

## Bug Fixes

- Correctly refresh screen and tilemap lists after loading a new project.

---

# Eldiron Creator v0.8.70

## New Features

### Creator

- Character and item classes can now be renamed via their context menus.
- New grid based node editor for coding entity and item behavior in the code tool. **The main new feature for this release.**

### Server

- Removed `get_entity_attr` and `get_item_attr` and replaced it with `get_attr_of` which works for both entities and items.

## Bug Fixes

- Fixed deletion of character and item instances in the map (the map would not immediately update sometimes).

---

# Eldiron Creator v0.8.60

## New Features

### Creator

- The `Data Tool` now supports direct sector selections in the map. Making it easier to select and edit widgets who are mostly data driven.
- Button widgets have new capabilities
  - **active** - Boolean, switch if the widget is active by default
  - **show** - String array of widgets to show when clicked
  - **hide** - String array of widgets to hide when clicked
  - **deactivate** - String array of button widgets to deactivate when clicked
- New `inventory_index` attribute for button widgets to display the inventory item at the given index.
- Intent based actions now also work on items in the inventory (when an intent is active and an inventory button is clicked).
- Material node graphs can now be created for screen widgets, allowing procedural borders and content for screen widgets.

### Client

- Messages widgets now support some new config strings: `multiple_choice` the color for multiple choice items (like inventory sales) and `column_width` to define the maximum size of item columns for multiple choice items.
- New localisation and text formatting system, the server may now generate strings like **"{you_bought} {I:{}.name, article=indef, case=lower}"** which gets automatically resolved by the client. Characters and items also can send strings like this now, allowing for powerful in-game text formatting and localization.

### Server

- New `drop` function to drop a specific item with the given id.
- Refactored some code to make sure all actions / intent are executed correctly on items on the map **and** on items in inventories.
- **Major refactoring of the server instancing code. Removes the ref_thread_local dependency and enables rayon parallelism, which in turn finally enables web deployment**.
- New `wealth` attribute for entities which defines the initial characters wealth in the base currency.
- New multiple choice system, implemented right now for inventory sales which vendors can initiate via the new `offer_inventory` command after receiving an intent. `offer_inventory` takes two arguments, the target entity id and a filter string, if empty, i.e. "", all items are offered.
- block_events() now supports specific intents via "intent: attack", this allows for blocking specific intents for a given amount of time. Previously it was only possible to block all intents via "intent".

## Bug Fixes

- Rect tool content was not shown in the screen editor.
- Items in an inventory had a bug during creation which prevented them to be used with events later on.

---

# Eldiron Creator v0.8.50

## New Features

### Server

- New 'entered' and 'left' entity system events when entering / leaving named sectors.
- New 'teleport' command which either takes one argument (destination sector name in the same region) or two, the destination sector name and the name of the destination region (which will transfer the character to a different region). The entity will be transferred to the center of the destination sector.
- New `[light]` data attributes to enable light emission for entities and items.
- New 'set_emit_light(True / False)` cmd to enable / disable light emission for an entity or an item.
- New special `active` item attribute which specifies if the item is active or not. On startup (or if the attribute is changed) a new `active` event is send to the item which can than decide what to do based on the value, like enabling / disabling light emission for a torch.
- New `intent` system. Define the current player intent (like "talk", "use", "open" etc.) via the new `intent` parameter for button widgets. Server will send new `intent` events to both entities and items for direction based and click based item interations.
- New `health` config attribute which holds the name of the default entity health attribute, by default `HP`.
- New `mode` entity attribute which holds the current state string of the entity. Set to `active` on entity instantiation and `dead` when the health attribute is <= 0.
- New `death` event send to an entity when the health attribute is <= 0.
- New `id` command which returns the id of the current entity.
- New `took_damage` command (my_id, from_id, damage_amount). This command sends out messages and checks for death.
- New `goto` command (sector name, speed). Makes an NPC go to a sector. Sends `arrived` event on arrival with the name of the sector as value.
- New  `close_in` command (target id, target radius, speed). Makes an NPC close in (in weapon range given by the target radius) of the entity id with the given speed. Once the target is in range a `closed_in` event is send.
- New `kill` event send to the attacker when he kills his target. The value of the event is the id of the dead target.

### Client

- New `intent` command to invoke an intention via key shortcuts (same as actions).

### Creator

- Tileset tool: Preview icons now in the minimap.
- Tilepicker: Icons preview on hover in the minimap.

## Bug Fixes

- Make game widgets honor the global render graph.
- Info viewer did not show item values correctly.
- Changed `Data` tool shortcut from `A` to `D`.
- When adding tiles to the project the background renderer was not updated correctly.
- Adjust Undo / Redo state when switching regions.
