use crate::prelude::*;
use crate::toollist::ToolList;
use shared::project::PaletteMaterial;
use theframework::prelude::*;

// #[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug)]
pub enum ProjectUndoAtom {
    MapEdit(ProjectContext, Box<Map>, Box<Map>),
    ScreenEdit(Uuid, Box<Screen>, Box<Screen>),
    RegionEdit(ProjectContext, Box<Region>, Box<Region>),
    RegionPaintEdit(ProjectContext, Uuid, Box<IsoPaintLayer>, Box<IsoPaintLayer>),
    PrefabPaintEdit(ProjectContext, Uuid, Box<IsoPaintLayer>, Box<IsoPaintLayer>),
    PrefabAssetEdit(
        Uuid,
        Box<rusterix::BlockPropAsset>,
        Box<rusterix::BlockPropAsset>,
    ),
    PrefabGraphEdit(Box<shared::prefab_graph::PrefabGraphChange>),
    TilePickerEdit(Box<Project>, Box<Project>),
    ProceduralMaterialEdit(Uuid, String, String),
    ProceduralAppearanceEdit(Uuid, Option<String>, Option<String>),
    MaterialCompositionEdit(
        Uuid,
        shared::material_composition::MaterialComposition,
        shared::material_composition::MaterialComposition,
    ),
    MapMaterialCompositionCreate(
        ProjectContext,
        Box<Map>,
        Box<Map>,
        Box<crate::procedural_material::map_composition::CreatedMapComposition>,
    ),
    ProjectEdit(String, Box<Project>, Box<Project>),
    AddRegion(Region),
    RemoveRegion(usize, Region),
    RenameRegion(Uuid, String, String),
    AddRegionCharacterInstance(Uuid, Character),
    RemoveRegionCharacterInstance(usize, Uuid, Character),
    MoveRegionCharacterInstance(Uuid, Uuid, Vec3<f32>, Vec3<f32>), // region, instance, from, to
    AddRegionItemInstance(Uuid, Item),
    RemoveRegionItemInstance(usize, Uuid, Item),
    MoveRegionItemInstance(
        Uuid,
        Uuid,
        Vec3<f32>,
        Vec3<f32>,
        Option<rusterix::BlockPropSurfacePlacement>,
        Option<rusterix::BlockPropSurfacePlacement>,
    ), // region, instance, from, to, old/new support relationship
    AddCharacter(Character),
    AddAnimal(Character, serde_json::Value), // character and Entity configuration
    RemoveCharacter(usize, Character),
    RenameCharacter(Uuid, String, String),
    AddItem(Item),
    RemoveItem(usize, Item),
    RenameItem(Uuid, String, String),
    AddTilemap(Tilemap),
    CreateTileSource(Box<Tilemap>,Option<shared::project::TileCollectionAsset>,Vec<rusterix::Tile>),
    RemoveTilemap(usize, Tilemap),
    RenameTilemap(Uuid, String, String),
    EditTilemapGridSize(Uuid, i32, i32),
    AddScreen(Screen),
    ImportScreen(Box<Project>, Box<Project>, Screen, ProjectContext),
    RemoveScreen(usize, Screen),
    RenameScreen(Uuid, String, String),
    AddAsset(Asset),
    RemoveAsset(usize, Asset),
    RenameAsset(Uuid, String, String),
    AddAvatar(Avatar),
    RemoveAvatar(usize, Avatar),
    EditAvatar(Uuid, Avatar, Avatar),
    RenameAvatar(Uuid, String, String),
    EditAvatarResolution(Uuid, u16, u16),
    EditAvatarPerspectiveCount(Uuid, AvatarPerspectiveCount, AvatarPerspectiveCount),
    AddAvatarAnimation(Uuid, AvatarAnimation),
    RemoveAvatarAnimation(Uuid, usize, AvatarAnimation),
    RenameAvatarAnimation(Uuid, Uuid, String, String),
    EditAvatarAnimationFrameCount(Uuid, Uuid, usize, usize),
    EditAvatarAnimationSpeed(Uuid, Uuid, f32, f32),
    PaletteSwitch(
        Box<shared::palette::PaletteState>,
        Box<shared::palette::PaletteState>,
    ),
    PaletteEdit(
        ThePalette,
        Vec<PaletteMaterial>,
        ThePalette,
        Vec<PaletteMaterial>,
    ),
    TileEdit(rusterix::Tile, rusterix::Tile),
    TileBatchEdit(Vec<(rusterix::Tile, rusterix::Tile)>),
}

use ProjectUndoAtom::*;

impl ProjectUndoAtom {
    fn refresh_prefab_editor_after_project_restore(
        ctx: &mut TheContext,
        server_ctx: &CreatorContext,
    ) {
        // Project snapshots restore both compiled parts and their authoring graphs.
        // Reload the pane too, so its next edit cannot reapply the undone graph.
        if matches!(server_ctx.shared.pc, ProjectContext::Prefab(_)) {
            ctx.ui.send(TheEvent::Custom(
                TheId::named(crate::docks::blocks::BLOCKS_DOCK_SYNC_EVENT),
                TheValue::Empty,
            ));
            ctx.ui.invalidate_paint();
        }
    }

    fn apply_screen_edit(
        project: &mut Project,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        server_ctx: &mut CreatorContext,
        id: Uuid,
        screen: &Screen,
    ) {
        let Some(current) = project.screens.get_mut(&id) else { return };
        current.settings.clone_from(&screen.settings);
        let revision = current.map.changed.max(screen.map.changed).wrapping_add(1);
        current.map = screen.map.clone();
        current.map.changed = revision;
        current.map.clear_temp();
        if let Some(tree) = ui.get_tree_layout("Project Tree")
            && let Some(node) = tree.get_node_by_id_mut(&id)
        {
            gen_screen_tree_items(node, current);
        }
        if server_ctx.shared.pc.is_screen() && server_ctx.shared.pc.id() == Some(id) {
            let pc = server_ctx.shared.pc;
            let pc = match pc {
                ProjectContext::ScreenWidget(_, widget) if !current.map.sectors.iter().any(|sector| sector.creator_id == widget) => ProjectContext::Screen(id),
                _ => pc,
            };
            set_project_context(ctx, ui, project, server_ctx, pc);
            if let Some(mut runtime) = server_ctx.reference.existing_mut() {
                runtime.set_dirty();
            }
            ctx.ui.send(TheEvent::Custom(TheId::named("Update Content List"), TheValue::Empty));
            ctx.ui.send(TheEvent::Custom(TheId::named("Map Selection Changed"), TheValue::Empty));
        }
        ctx.ui.invalidate_layout();
        ctx.ui.invalidate_paint();
    }

    fn apply_map_edit_state(
        project: &mut Project,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        server_ctx: &mut CreatorContext,
        pc: ProjectContext,
        restored_map: &Map,
        previous_map: Option<&Map>,
    ) {
        if let ProjectContext::Prefab(asset_id) = pc {
            project.prefab_editor_map = Some(restored_map.clone());
            if let Err(message) = crate::block_props::sync_prefab_editor(project, asset_id) {
                ctx.ui
                    .send(TheEvent::SetStatusText(TheId::empty(), message));
                return;
            }
            let prefabs = project.block_props.clone();
            server_ctx.reference.write().set_block_props(prefabs.clone());
            server_ctx.jobs.scene_mut().set_block_props(prefabs);
            if server_ctx.shared.pc.is_prefab() {
                let used_incremental = previous_map
                    .map(|previous| {
                        ToolList::try_incremental_map_edit(previous, restored_map, server_ctx)
                    })
                    .unwrap_or(false);
                if !used_incremental {
                    server_ctx.jobs.scene_mut()
                        .update_map(restored_map.clone());
                }
            } else {
                crate::utils::editor_scene_full_rebuild(project, server_ctx);
            }
            ctx.ui.send(TheEvent::Custom(
                TheId::named(crate::docks::blocks::BLOCKS_DOCK_SYNC_EVENT),
                TheValue::Empty,
            ));
            return;
        }
        let preserved_dock = server_ctx.docks.read().dock.clone();
        set_project_context(ctx, ui, project, server_ctx, pc);
        // A world-scoped action may run while a detail profile stays selected.
        // Its captured map identity, rather than that selection, owns the undo.
        let parent = if let ProjectContext::Region(id) = pc {
            project.get_region(&id).filter(|region| region.map.id == restored_map.id).map(|_| id)
        } else { None };
        let map = if let Some(id) = parent {
            project.get_region_mut(&id).map(|region| &mut region.map)
        } else {
            project.get_map_mut(&server_ctx.shared)
        };
        if let Some(map) = map {
            let revision = map.changed.max(restored_map.changed).wrapping_add(1);
            *map = restored_map.clone();
            // Restoring a snapshot must invalidate caches even when a new edit
            // subsequently reaches a revision used by the abandoned stroke.
            map.changed = revision;
            map.clear_temp();
            if pc.is_region() {
                map.update_surfaces();
                let used_incremental = previous_map
                    .map(|previous_map| {
                        ToolList::try_incremental_map_edit(previous_map, map, server_ctx)
                    })
                    .unwrap_or(false);
                if used_incremental {
                    ctx.ui.send(TheEvent::Custom(
                        TheId::named("Update Minimap"),
                        TheValue::Empty,
                    ));
                    server_ctx.reference.write().set_dirty();
                } else {
                    server_ctx.jobs.scene_mut().update_map(map.clone());
                    update_region(ctx, &server_ctx.reference);
                }
            } else if pc.is_screen() {
                server_ctx.reference.write().set_dirty();
                ctx.ui.send(TheEvent::Custom(
                    TheId::named("Update Content List"),
                    TheValue::Empty,
                ));
                ctx.ui.send(TheEvent::Custom(
                    TheId::named("Map Selection Changed"),
                    TheValue::Empty,
                ));
            }
        }
        if !preserved_dock.is_empty() && server_ctx.docks.read().dock != preserved_dock {
            server_ctx.docks.write()
                .set_dock(preserved_dock, ui, ctx, project, server_ctx);
        }
        server_ctx.tools.write()
            .update_geometry_overlay_3d(project, server_ctx);
    }

    fn apply_region_edit_state(
        project: &mut Project,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        server_ctx: &mut CreatorContext,
        pc: ProjectContext,
        restored_region: &Region,
    ) {
        let preserved_dock = server_ctx.docks.read().dock.clone();
        set_project_context(ctx, ui, project, server_ctx, pc);
        if let Some(region) = project.get_region_mut(&restored_region.id) {
            let revision = region.map.changed.max(restored_region.map.changed);
            *region = restored_region.clone();
            region.map.changed = revision.wrapping_add(1);
            region.map.clear_temp();
            region.map.update_surfaces();
            server_ctx.jobs.scene_mut().update_map(region.map.clone());
            update_region(ctx, &server_ctx.reference);
        }
        if !preserved_dock.is_empty() && server_ctx.docks.read().dock != preserved_dock {
            server_ctx.docks.write()
                .set_dock(preserved_dock, ui, ctx, project, server_ctx);
        }
        server_ctx.tools.write()
            .update_geometry_overlay_3d(project, server_ctx);
    }

    fn is_iso_paint_only_region_edit(old: &Region, new: &Region) -> bool {
        if old.iso_paint == new.iso_paint {
            return false;
        }

        let mut normalized_new = new.clone();
        normalized_new.iso_paint = old.iso_paint.clone();
        serde_json::to_value(old).ok() == serde_json::to_value(normalized_new).ok()
    }

    pub fn is_iso_paint_only(&self) -> bool {
        match self {
            RegionEdit(_, old, new) => Self::is_iso_paint_only_region_edit(old, new),
            RegionPaintEdit(_, _, _, _) => true,
            PrefabPaintEdit(_, _, _, _) => true,
            _ => false,
        }
    }

    fn apply_region_paint_state(
        project: &mut Project,
        ctx: &mut TheContext,
        region_id: Uuid,
        restored_paint: &IsoPaintLayer,
    ) {
        if let Some(region) = project.get_region_mut(&region_id) {
            region.iso_paint = restored_paint.clone();
            ctx.ui.invalidate_paint();
        }
    }

    fn apply_prefab_paint_state(
        project: &mut Project,
        ctx: &mut TheContext,
        asset_id: Uuid,
        restored_paint: &IsoPaintLayer,
    ) {
        project
            .block_prop_paint
            .insert(asset_id, restored_paint.clone());
        ctx.ui.invalidate_paint();
    }

    fn apply_prefab_asset_state(
        project: &mut Project,
        ctx: &mut TheContext,
        asset_id: Uuid,
        restored_asset: &rusterix::BlockPropAsset,
        jobs: &CreatorJobs,
     reference: &CreatorReference) {
        project.block_props.insert(asset_id, restored_asset.clone());
        let prefabs = project.block_props.clone();
        {
            let mut rusterix = reference.write();
            rusterix.set_block_props(prefabs.clone());
            rusterix.scene_handler.reset_geometry_particle_emitters();
        }
        jobs.scene_mut().set_block_props(prefabs);
        ctx.ui.send(TheEvent::Custom(
            TheId::named(crate::docks::blocks::BLOCKS_DOCK_SYNC_EVENT),
            TheValue::Empty,
        ));
        ctx.ui.invalidate_paint();
    }

    fn apply_prefab_graph_state(
        project: &mut Project,
        ctx: &mut TheContext,
        change: &shared::prefab_graph::PrefabGraphChange,
        forward: bool,
        server_ctx: &mut CreatorContext,
    ) {
        if change.apply(project, forward) {
            let asset_id = change.asset_id();
            if server_ctx.shared.pc == ProjectContext::Prefab(asset_id)
                && let Some(asset) = project.block_props.get(&asset_id)
                && let Some(map) = project.prefab_editor_map.as_mut()
            {
                let (source, owners) = crate::block_props::prefab_source_map(asset);
                map.name = asset.name.clone();
                if map.geometry_objects != source.geometry_objects
                    || project.prefab_editor_part_by_object != owners
                {
                    map.geometry_objects = source.geometry_objects;
                    project.prefab_editor_part_by_object = owners;
                    map.clear_selection();
                    map.changed = map.changed.wrapping_add(1);
                    map.update_surfaces();
                    if let Some(mut scene) = server_ctx.jobs.existing_scene_mut() {
                        scene.update_map(map.clone());
                    }
                    ctx.ui.send(TheEvent::Custom(TheId::named("Update Geometry Overlay 3D"), TheValue::Empty));
                }
            }
            crate::block_props::sync_existing_prefab_presentations(project, &server_ctx.jobs, &server_ctx.reference);
            ctx.ui.send(TheEvent::Custom(
                TheId::named(crate::docks::blocks::BLOCKS_DOCK_SYNC_EVENT),
                TheValue::Empty,
            ));
            ctx.ui.invalidate_paint();
        }
    }

    /// Returns the ProjectContext for the MapEdit
    pub fn pc(&self) -> Option<ProjectContext> {
        match self {
            MapEdit(pc, _, _) => Some(*pc),
            ScreenEdit(id, _, _) => Some(ProjectContext::Screen(*id)),
            RegionEdit(pc, _, _) => Some(*pc),
            RegionPaintEdit(pc, _, _, _) => Some(*pc),
            PrefabPaintEdit(pc, _, _, _) => Some(*pc),
            PrefabAssetEdit(asset_id, _, _) => Some(ProjectContext::Prefab(*asset_id)),
            PrefabGraphEdit(change) => Some(ProjectContext::Prefab(change.asset_id())),
            _ => None,
        }
    }

    /// Descriptive text of the undo atom.
    pub fn to_string(&self) -> String {
        match self {
            MapEdit(_, old, new)
                if old.properties.get("terrain_sculpt") != new.properties.get("terrain_sculpt") =>
            {
                "Terrain Sculpt".to_string()
            }
            MapEdit(_, _, _) => "Map Edit".to_string(),
            ScreenEdit(_, _, _) => "Edit Screen".to_string(),
            RegionEdit(_, _, _) => "Region Edit".to_string(),
            RegionPaintEdit(_, _, _, _) => "Paint Edit".to_string(),
            PrefabPaintEdit(_, _, _, _) => "Prefab Paint Edit".to_string(),
            PrefabAssetEdit(_, _, _) => "Prefab Effect Preset".to_string(),
            PrefabGraphEdit(_) => fl!("undo_prefab_parts_edit"),
            TilePickerEdit(_, _) => "Tile Picker Edit".to_string(),
            ProceduralMaterialEdit(..) => "Edit Procedural Material".to_string(),
            ProceduralAppearanceEdit(..) => "Edit Procedural Geometry".to_string(),
            MaterialCompositionEdit(..) => "Edit Material Composition".to_string(),
            MapMaterialCompositionCreate(..) => "Compose Map Materials".to_string(),
            ProjectEdit(label, _, _) => label.clone(),
            AddRegion(region) => format!("Add Region: {}", region.name),
            RemoveRegion(_, region) => format!("Remove Region: {}", region.name),
            RenameRegion(_, old, new) => format!("Rename Region: {} -> {}", old, new),
            AddRegionCharacterInstance(_, character) => {
                format!("Add Region Character Instance: {}", character.name)
            }
            RemoveRegionCharacterInstance(_, _, character) => {
                format!("Remove Region Character Instance: {}", character.name)
            }
            MoveRegionCharacterInstance(_, _, _, _) => "Move Region Character Instance".into(),
            AddRegionItemInstance(_, item) => {
                format!("Add Region Item Instance: {}", item.name)
            }
            RemoveRegionItemInstance(_, _, item) => {
                format!("Remove Region Item Instance: {}", item.name)
            }
            MoveRegionItemInstance(_, _, _, _, _, _) => "Move Region Item Instance".into(),
            AddCharacter(character) => format!("Add Character: {}", character.name),
            AddAnimal(character, _) => format!("Add Animal: {}", character.name),
            RemoveCharacter(_, character) => format!("Remove Character: {}", character.name),
            RenameCharacter(_, old, new) => format!("Rename Character: {} -> {}", old, new),
            AddItem(character) => format!("Add Item: {}", character.name),
            RemoveItem(_, character) => format!("Remove Item: {}", character.name),
            RenameItem(_, old, new) => format!("Rename Item: {} -> {}", old, new),
            CreateTileSource(_,_,_) => fl!("tileset_add"),
            AddTilemap(tilemap) => format!("Add Tilemap: {}", tilemap.name),
            RemoveTilemap(_, tilemap) => format!("Remove Tilemap: {}", tilemap.name),
            RenameTilemap(_, old, new) => format!("Rename Tilemap: {} -> {}", old, new),
            EditTilemapGridSize(_, old, new) => {
                format!("Edit Tilemap Grid Size: {} -> {}", old, new)
            }
            AddScreen(screen) => format!("Add Screen: {}", screen.name),
            ImportScreen(..) => "Import Screen".into(),
            RemoveScreen(_, screen) => format!("Remove Screen: {}", screen.name),
            RenameScreen(_, old, new) => format!("Rename Screen: {} -> {}", old, new),
            AddAsset(asset) => format!("Add Asset: {}", asset.name),
            RemoveAsset(_, asset) => format!("Remove Asset: {}", asset.name),
            RenameAsset(_, old, new) => format!("Rename Asset: {} -> {}", old, new),

            AddAvatar(avatar) => format!("Add Avatar: {}", avatar.name),
            RemoveAvatar(_, avatar) => format!("Remove Avatar: {}", avatar.name),
            EditAvatar(_, old, _new) => format!("Edit Avatar: {}", old.name),
            RenameAvatar(_, old, new) => format!("Rename Avatar: {} -> {}", old, new),
            EditAvatarResolution(_, old, new) => {
                format!("Edit Avatar Resolution: {} -> {}", old, new)
            }
            EditAvatarPerspectiveCount(_, old, new) => {
                format!("Edit Avatar Perspectives: {:?} -> {:?}", old, new)
            }
            AddAvatarAnimation(_, anim) => format!("Add Animation: {}", anim.name),
            RemoveAvatarAnimation(_, _, anim) => format!("Remove Animation: {}", anim.name),
            RenameAvatarAnimation(_, _, old, new) => {
                format!("Rename Animation: {} -> {}", old, new)
            }
            EditAvatarAnimationFrameCount(_, _, old, new) => {
                format!("Edit Animation Frames: {} -> {}", old, new)
            }
            EditAvatarAnimationSpeed(_, _, old, new) => {
                format!("Edit Animation Speed: {:.2} -> {:.2}", old, new)
            }
            PaletteSwitch(_, _) => "Palette Switched".into(),
            PaletteEdit(_old, _old_mats, _new, _new_mats) => format!("Palette Changed"),
            TileEdit(_old, _new) => format!("Tile Changed"),
            TileBatchEdit(_edits) => format!("Tiles Changed"),
        }
    }

    pub fn undo(
        &self,
        project: &mut Project,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        server_ctx: &mut CreatorContext,
    ) {
        match self {
            MapEdit(pc, old, new) => {
                Self::apply_map_edit_state(project, ui, ctx, server_ctx, *pc, old, Some(new));
            }
            ScreenEdit(id, old, _) => {
                Self::apply_screen_edit(project, ui, ctx, server_ctx, *id, old);
            }
            RegionEdit(pc, old, new) => {
                if Self::is_iso_paint_only_region_edit(old, new) {
                    Self::apply_region_paint_state(project, ctx, old.id, &old.iso_paint);
                } else {
                    Self::apply_region_edit_state(project, ui, ctx, server_ctx, *pc, old);
                }
            }
            RegionPaintEdit(_, region_id, old, _) => {
                Self::apply_region_paint_state(project, ctx, *region_id, old);
            }
            PrefabPaintEdit(_, asset_id, old, _) => {
                Self::apply_prefab_paint_state(project, ctx, *asset_id, old);
            }
            PrefabAssetEdit(asset_id, old, _) => {
                Self::apply_prefab_asset_state(project, ctx, *asset_id, old, &server_ctx.jobs, &server_ctx.reference);
            }
            PrefabGraphEdit(change) => {
                Self::apply_prefab_graph_state(project, ctx, change, false, server_ctx);
            }
            MapMaterialCompositionCreate(pc, old, new, created) => {
                project.remove_tile(&created.tile.id);
                Self::apply_map_edit_state(project, ui, ctx, server_ctx, *pc, old, Some(new));
                ctx.ui.send(TheEvent::Custom(
                    TheId::named("Procedural Tiles Restored"),
                    TheValue::Empty,
                ));
                ctx.ui.send(TheEvent::Custom(
                    TheId::named("Map Selection Changed"),
                    TheValue::Empty,
                ));
            }
            MaterialCompositionEdit(id, old, _) => {
                if project.tiles.contains_key(id) {
                    project.material_compositions.insert(*id, old.clone());
                    project.procedural_material_cache_keys.shift_remove(id);
                    ctx.ui.send(TheEvent::Custom(
                        TheId::named("Procedural Tiles Restored"),
                        TheValue::Empty,
                    ));
                }
            }
            ProceduralAppearanceEdit(id, old, _) => {
                if let Some(text) = old {
                    project.procedural_appearances.insert(*id, text.clone());
                } else {
                    project.procedural_appearances.shift_remove(id);
                }
                ctx.ui.invalidate_paint();
            }
            ProceduralMaterialEdit(id, old, _) => {
                if project.tiles.contains_key(id)
                    || shared::isometric::is_material_source(project, *id)
                {
                    project.procedural_materials.insert(*id, old.clone());
                    project.procedural_material_cache_keys.shift_remove(id);
                    ctx.ui.send(TheEvent::Custom(
                        TheId::named(
                            if shared::ruleset_materials::is_library_tile(&project.config, id) {
                                "Ruleset Materials Restored"
                            } else {
                                "Procedural Tiles Restored"
                            },
                        ),
                        TheValue::Empty,
                    ));
                }
            }
            TilePickerEdit(old, _new) => {
                if project.procedural_materials != old.procedural_materials
                    || project.material_compositions != old.material_compositions
                {
                    ctx.ui.send(TheEvent::Custom(
                        TheId::named("Procedural Tiles Restored"),
                        TheValue::Empty,
                    ));
                }
                *project = (*old.clone()).clone();
                ctx.ui.send(TheEvent::Custom(
                    TheId::named("Update Tilepicker"),
                    TheValue::Empty,
                ));
            }
            ProjectEdit(_, old, new) => {
                *project = (*old.clone()).clone();
                refresh_region_tree_diff(ui, new, project);
                shared::runtime_assets::insert_content_into_maps(project);
                crate::utils::editor_scene_full_rebuild(project, server_ctx);
                update_region(ctx, &server_ctx.reference);
                ctx.ui.send(TheEvent::Custom(
                    TheId::named("Map Selection Changed"),
                    TheValue::Empty,
                ));
                if old.procedural_materials != new.procedural_materials
                    || old.material_compositions != new.material_compositions
                    || old.procedural_appearances != new.procedural_appearances
                {
                    ctx.ui.send(TheEvent::Custom(
                        TheId::named("Scepter Materials Published"),
                        TheValue::Empty,
                    ));
                }
                Self::refresh_prefab_editor_after_project_restore(ctx, server_ctx);
            }
            AddRegion(region) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(region_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_regions_id)
                    {
                        project.remove_region(&region.id);
                        region_node.remove_child_by_uuid(&region.id);
                    }
                }
            }
            RemoveRegion(index, region) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    let mut region = region.clone();
                    region.map.name = region.name.clone();

                    let mut node = gen_region_tree_node(&region);
                    node.set_open(true);
                    if let Some(region_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_regions_id)
                    {
                        region_node.add_child_at(*index, node);
                    }
                    let region_id: Uuid = region.id;
                    project.regions.insert(*index, region);

                    server_ctx.shared.curr_region = region_id;
                    set_project_context(
                        ctx,
                        ui,
                        project,
                        server_ctx,
                        ProjectContext::Region(region_id),
                    );
                    update_region(ctx, &server_ctx.reference);
                }
            }
            RenameRegion(id, old, _new) => {
                if let Some(region) = project.get_region_mut(id) {
                    region.name = old.clone();
                    region.map.name = old.clone();
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(region_node) = tree_layout.get_node_by_id_mut(&region.id) {
                            region_node.widget.set_value(TheValue::Text(old.clone()));
                            if let Some(widget) = region_node.widgets[0].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Text(old.clone()));
                                }
                            }
                        }
                    }
                }
            }
            AddRegionCharacterInstance(region_id, character) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(region_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_regions_id)
                    {
                        region_node.remove_widget_by_uuid(&character.id);
                    }

                    if let Some(region) = project.get_region_mut(region_id) {
                        region.characters.shift_remove(&character.id);
                        region.map.entities.retain(|e| e.creator_id != character.id);
                    }

                    if let Some(region) = project.get_region(region_id) {
                        if let Some(region_node) = tree_layout.get_node_by_id_mut(&region.id) {
                            region_node.set_open(true);
                        }
                        server_ctx.shared.curr_region = region.id;
                        set_project_context(
                            ctx,
                            ui,
                            project,
                            server_ctx,
                            ProjectContext::Region(region.id),
                        );
                        update_region(ctx, &server_ctx.reference);
                    }
                }
            }
            RemoveRegionCharacterInstance(index, region_id, character) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    let character = character.clone();

                    if let Some(region) = project.get_region_mut(region_id) {
                        region
                            .characters
                            .insert_before(*index, character.id, character);

                        if let Some(region_node) = tree_layout.get_node_by_id_mut(&region_id) {
                            gen_region_tree_items(region_node, region);
                        }
                    }
                    shared::runtime_assets::insert_content_into_maps(project);
                }
            }
            MoveRegionCharacterInstance(region_id, instance_id, from, _to) => {
                move_region_character_pos(
                    project,
                    ui,
                    ctx,
                    server_ctx,
                    *region_id,
                    *instance_id,
                    *from,
                );
            }
            AddRegionItemInstance(region_id, item) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(region_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_regions_id)
                    {
                        region_node.remove_widget_by_uuid(&item.id);
                    }

                    if let Some(region) = project.get_region_mut(region_id) {
                        region.items.shift_remove(&item.id);
                        region.map.items.retain(|e| e.creator_id != item.id);
                    }

                    if let Some(region) = project.get_region(region_id) {
                        if let Some(region_node) = tree_layout.get_node_by_id_mut(&region.id) {
                            region_node.set_open(true);
                        }
                        server_ctx.shared.curr_region = region.id;
                        set_project_context(
                            ctx,
                            ui,
                            project,
                            server_ctx,
                            ProjectContext::Region(region.id),
                        );
                        update_region(ctx, &server_ctx.reference);
                    }
                }
            }
            RemoveRegionItemInstance(index, region_id, item) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    let item = item.clone();

                    if let Some(region) = project.get_region_mut(region_id) {
                        region.items.insert_before(*index, item.id, item);

                        if let Some(region_node) = tree_layout.get_node_by_id_mut(&region_id) {
                            gen_region_tree_items(region_node, region);
                        }
                    }
                    shared::runtime_assets::insert_content_into_maps(project);
                }
            }
            MoveRegionItemInstance(
                region_id,
                instance_id,
                from,
                _to,
                old_surface,
                _new_surface,
            ) => {
                move_region_item_pos(
                    project,
                    ui,
                    ctx,
                    server_ctx,
                    *region_id,
                    *instance_id,
                    *from,
                    old_surface.as_ref(),
                );
            }
            AddCharacter(character) | AddAnimal(character, _) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(region_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_characters_id)
                    {
                        project.remove_character(&character.id);
                        if matches!(self, AddAnimal(_, _)) {
                            project.node_graphs.shift_remove(&shared::entity_graph::character_key(character.id));
                        }
                        region_node.remove_child_by_uuid(&character.id);
                    }
                }
            }
            RemoveCharacter(index, character) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    let character = character.clone();

                    let mut node = gen_character_tree_node(&character);
                    node.set_open(true);
                    if let Some(character_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_characters_id)
                    {
                        character_node.add_child_at(*index, node);
                    }
                    let character_id: Uuid = character.id;
                    project
                        .characters
                        .insert_before(*index, character_id, character);

                    set_project_context(
                        ctx,
                        ui,
                        project,
                        server_ctx,
                        ProjectContext::Character(character_id),
                    );
                    update_region(ctx, &server_ctx.reference);
                }
            }
            RenameCharacter(id, old, _new) => {
                if let Some(character) = project.characters.get_mut(id) {
                    character.name = old.clone();
                    character.map.name = old.clone();
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(region_node) = tree_layout.get_node_by_id_mut(&character.id) {
                            region_node.widget.set_value(TheValue::Text(old.clone()));
                            if let Some(widget) = region_node.widgets[0].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Text(old.clone()));
                                }
                            }
                        }
                    }
                }
            }
            AddItem(item) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(region_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_items_id)
                    {
                        project.remove_item(&item.id);
                        remove_item_tree(region_node, &item.id);
                    }
                }
            }
            RemoveItem(index, item) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    let item = item.clone();

                    if let Some(item_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_items_id)
                    {
                        append_item_tree(item_node, &item, project, true);
                    }
                    let item_id: Uuid = item.id;
                    project.items.insert_before(*index, item_id, item);

                    set_project_context(
                        ctx,
                        ui,
                        project,
                        server_ctx,
                        ProjectContext::Item(item_id),
                    );
                    update_region(ctx, &server_ctx.reference);
                }
            }
            RenameItem(id, old, _new) => {
                if let Some(item) = project.items.get_mut(id) {
                    item.name = old.clone();
                    item.map.name = old.clone();
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(region_node) = tree_layout.get_node_by_id_mut(&item.id) {
                            region_node.widget.set_value(TheValue::Text(old.clone()));
                            if let Some(widget) = region_node.widgets[0].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Text(old.clone()));
                                }
                            }
                        }
                    }
                }
            }
            CreateTileSource(source,collection,tiles) => {
                ProjectUndoAtom::AddTilemap((**source).clone()).undo(project,ui,ctx,server_ctx);
                project.tilemaps.retain(|s|s.id!=source.id);
                if let Some(c)=collection {project.tile_collections.shift_remove(&c.id);}
                for tile in tiles {project.tiles.shift_remove(&tile.id);}
                ctx.ui.send(TheEvent::Custom(TheId::named("Update Tiles"),TheValue::Empty));
            }
            AddTilemap(tilemap) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(tilemap_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_tilemaps_id)
                    {
                        // Find the index of the tilemap in the project
                        if let Some(index) =
                            project.tilemaps.iter().position(|t| t.id == tilemap.id)
                        {
                            project.tilemaps.remove(index);
                        }
                        tilemap_node.remove_child_by_uuid(&tilemap.id);
                    }
                }
            }
            RemoveTilemap(index, tilemap) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    let tilemap = tilemap.clone();

                    let mut node = gen_tilemap_tree_node(&tilemap);
                    node.set_open(true);
                    if let Some(tilemap_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_tilemaps_id)
                    {
                        tilemap_node.add_child_at(*index, node);
                    }
                    project.tilemaps.insert(*index, tilemap.clone());

                    set_project_context(
                        ctx,
                        ui,
                        project,
                        server_ctx,
                        ProjectContext::Tilemap(tilemap.id),
                    );
                    update_region(ctx, &server_ctx.reference);
                }
            }
            RenameTilemap(id, old, _new) => {
                if let Some(tilemap) = project.get_tilemap_mut(*id) {
                    tilemap.name = old.clone();
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(tilemap_node) = tree_layout.get_node_by_id_mut(id) {
                            tilemap_node.widget.set_value(TheValue::Text(old.clone()));
                            if let Some(widget) = tilemap_node.widgets[0].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Text(old.clone()));
                                }
                            }
                        }
                    }
                }
            }
            EditTilemapGridSize(id, old, _new) => {
                if let Some(tilemap) = project.get_tilemap_mut(*id) {
                    tilemap.grid_size = *old;
                    // Update the tree node widget
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(node) = tree_layout.get_node_by_id_mut(id) {
                            if let Some(widget) = node.widgets[1].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Int(*old));

                                    ctx.ui.send(TheEvent::Custom(
                                        TheId::named("Tilemap Grid Size Changed"),
                                        TheValue::Int(*old),
                                    ));
                                }
                            }
                        }
                    }
                }
            }
            ImportScreen(before, _, screen, previous) => {
                *project = (**before).clone();
                AddScreen(screen.clone()).undo(project, ui, ctx, server_ctx);
                set_project_context(ctx, ui, project, server_ctx, *previous);
                crate::utils::editor_scene_full_rebuild(project, server_ctx);
                ctx.ui.send(TheEvent::Custom(
                    TheId::named("Update Tilepicker"),
                    TheValue::Empty,
                ));
            }
            AddScreen(screen) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(screen_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_screens_id)
                    {
                        project.remove_screen(&screen.id);
                        screen_node.remove_child_by_uuid(&screen.id);
                    }
                }
            }
            RemoveScreen(index, screen) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    let screen = screen.clone();

                    let mut node = gen_screen_tree_node(&screen);
                    node.set_open(true);
                    if let Some(screen_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_screens_id)
                    {
                        screen_node.add_child_at(*index, node);
                    }
                    let screen_id: Uuid = screen.id;
                    project.screens.insert_before(*index, screen_id, screen);

                    set_project_context(
                        ctx,
                        ui,
                        project,
                        server_ctx,
                        ProjectContext::Screen(screen_id),
                    );
                    update_region(ctx, &server_ctx.reference);
                }
            }
            RenameScreen(id, old, _new) => {
                if let Some(screen) = project.screens.get_mut(id) {
                    screen.name = old.clone();
                    screen.map.name = old.clone();
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(screen_node) = tree_layout.get_node_by_id_mut(&screen.id) {
                            screen_node.widget.set_value(TheValue::Text(old.clone()));
                            if let Some(widget) = screen_node.widgets[0].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Text(old.clone()));
                                }
                            }
                        }
                    }
                }
            }
            AddAsset(asset) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    let parent_id = match &asset.buffer {
                        AssetBuffer::Audio(_) => server_ctx.shared.tree_assets_audio_id,
                        _ => server_ctx.shared.tree_assets_fonts_id,
                    };
                    if let Some(asset_node) = tree_layout.get_node_by_id_mut(&parent_id) {
                        project.remove_asset(&asset.id);
                        asset_node.remove_child_by_uuid(&asset.id);
                    }
                }
            }
            RemoveAsset(index, asset) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    let asset = asset.clone();

                    let mut node = gen_asset_tree_node(&asset);
                    node.set_open(true);
                    let parent_id = match &asset.buffer {
                        AssetBuffer::Audio(_) => server_ctx.shared.tree_assets_audio_id,
                        _ => server_ctx.shared.tree_assets_fonts_id,
                    };
                    if let Some(asset_node) = tree_layout.get_node_by_id_mut(&parent_id) {
                        let insert_index = (*index).min(asset_node.childs.len());
                        asset_node.add_child_at(insert_index, node);
                    }
                    let asset_id: Uuid = asset.id;
                    project.assets.insert_before(*index, asset_id, asset);

                    set_project_context(
                        ctx,
                        ui,
                        project,
                        server_ctx,
                        ProjectContext::Asset(asset_id),
                    );
                    update_region(ctx, &server_ctx.reference);
                }
            }
            RenameAsset(id, old, _new) => {
                if let Some(asset) = project.assets.get_mut(id) {
                    asset.name = old.clone();
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(asset_node) = tree_layout.get_node_by_id_mut(&asset.id) {
                            asset_node.widget.set_value(TheValue::Text(old.clone()));
                            if let Some(widget) = asset_node.widgets[0].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Text(old.clone()));
                                }
                            }
                        }
                    }
                }
            }

            AddAvatar(avatar) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(avatar_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_avatars_id)
                    {
                        project.remove_avatar(&avatar.id);
                        avatar_node.remove_child_by_uuid(&avatar.id);
                    }
                }
            }
            RemoveAvatar(index, avatar) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    let avatar = avatar.clone();

                    let mut node = gen_avatar_tree_node(&avatar);
                    node.set_open(true);
                    if let Some(avatar_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_avatars_id)
                    {
                        avatar_node.add_child_at(*index, node);
                    }
                    let avatar_id: Uuid = avatar.id;
                    project.avatars.insert_before(*index, avatar_id, avatar);

                    set_project_context(
                        ctx,
                        ui,
                        project,
                        server_ctx,
                        ProjectContext::Avatar(avatar_id),
                    );
                    update_region(ctx, &server_ctx.reference);
                }
            }
            EditAvatar(id, old, _new) => {
                project.avatars.insert(*id, old.clone());
                rebuild_avatar_tree_node(id, project, ui, server_ctx);
                set_project_context(ctx, ui, project, server_ctx, ProjectContext::Avatar(*id));
                update_region(ctx, &server_ctx.reference);
            }
            RenameAvatar(id, old, _new) => {
                if let Some(avatar) = project.avatars.get_mut(id) {
                    avatar.name = old.clone();
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(avatar_node) = tree_layout.get_node_by_id_mut(&avatar.id) {
                            avatar_node.widget.set_value(TheValue::Text(old.clone()));
                            if let Some(widget) = avatar_node.widgets[0].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Text(old.clone()));
                                }
                            }
                        }
                    }
                }
            }
            EditAvatarResolution(id, old, _new) => {
                if let Some(avatar) = project.avatars.get_mut(id) {
                    avatar.set_resolution(*old);
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(avatar_node) = tree_layout.get_node_by_id_mut(id) {
                            if let Some(widget) = avatar_node.widgets[1].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Int(*old as i32));
                                }
                            }
                        }
                    }
                }
            }
            EditAvatarPerspectiveCount(id, old, _new) => {
                if let Some(avatar) = project.avatars.get_mut(id) {
                    avatar.set_perspective_count(*old);
                }
                rebuild_avatar_tree_node(id, project, ui, server_ctx);
            }
            AddAvatarAnimation(avatar_id, anim) => {
                // Undo: remove the animation
                if let Some(avatar) = project.avatars.get_mut(avatar_id) {
                    avatar.animations.retain(|a| a.id != anim.id);
                    rebuild_avatar_tree_node(avatar_id, project, ui, server_ctx);
                }
            }
            RemoveAvatarAnimation(avatar_id, index, anim) => {
                // Undo: re-insert the animation at its original index
                if let Some(avatar) = project.avatars.get_mut(avatar_id) {
                    let idx = (*index).min(avatar.animations.len());
                    avatar.animations.insert(idx, anim.clone());
                    rebuild_avatar_tree_node(avatar_id, project, ui, server_ctx);
                }
            }
            RenameAvatarAnimation(_avatar_id, anim_id, old, _new) => {
                if let Some(avatar) = project
                    .avatars
                    .values_mut()
                    .find(|a| a.animations.iter().any(|anim| anim.id == *anim_id))
                {
                    if let Some(anim) = avatar.animations.iter_mut().find(|a| a.id == *anim_id) {
                        anim.name = old.clone();
                    }
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(anim_node) = tree_layout.get_node_by_id_mut(anim_id) {
                            let label = format!("{} - Animation", old);
                            anim_node.widget.set_value(TheValue::Text(label));
                            if let Some(widget) = anim_node.widgets[0].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Text(old.clone()));
                                }
                            }
                        }
                    }
                }
            }
            EditAvatarAnimationFrameCount(avatar_id, anim_id, old, _new) => {
                if let Some(avatar) = project.avatars.get_mut(avatar_id) {
                    avatar.set_animation_frame_count(anim_id, *old);
                }
                rebuild_animation_tree_node(avatar_id, anim_id, project, ui, server_ctx);
            }
            EditAvatarAnimationSpeed(avatar_id, anim_id, old, _new) => {
                if let Some(avatar) = project.avatars.get_mut(avatar_id) {
                    if let Some(anim) = avatar.animations.iter_mut().find(|a| a.id == *anim_id) {
                        anim.speed = *old;
                    }
                }
                rebuild_animation_tree_node(avatar_id, anim_id, project, ui, server_ctx);
            }
            PaletteSwitch(old, _) => {
                old.apply(project);
                apply_palette(ui, ctx, &mut server_ctx.shared, project, &server_ctx.reference);
                crate::undo::project_helper::refresh_palette_runtime(project, &server_ctx.jobs, &server_ctx.reference);
                ctx.ui.send(TheEvent::Custom(
                    TheId::named("Palette Changed"),
                    TheValue::Empty,
                ));
            }
            PaletteEdit(old, old_materials, _new, _new_materials) => {
                let sel = project.palette.current_index;
                project.palette = old.clone();
                project.palette.current_index = sel;
                project.palette_materials = old_materials.clone();
                project.ensure_palette_materials_len();
                apply_palette(ui, ctx, &mut server_ctx.shared, project, &server_ctx.reference);
                crate::undo::project_helper::refresh_palette_runtime(project, &server_ctx.jobs, &server_ctx.reference);
            }
            TileEdit(old, _new) => {
                project.tiles.insert(old.id, old.clone());
                ctx.ui.send(TheEvent::Custom(
                    TheId::named("Update Tiles"),
                    TheValue::Empty,
                ));
            }
            TileBatchEdit(edits) => {
                for (old, _new) in edits {
                    project.tiles.insert(old.id, old.clone());
                }
                ctx.ui.send(TheEvent::Custom(
                    TheId::named("Update Tiles"),
                    TheValue::Empty,
                ));
            }
        }
    }

    pub fn redo(
        &self,
        project: &mut Project,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        server_ctx: &mut CreatorContext,
    ) {
        match self {
            MapEdit(pc, old, new) => {
                Self::apply_map_edit_state(project, ui, ctx, server_ctx, *pc, new, Some(old));
            }
            ScreenEdit(id, _, new) => {
                Self::apply_screen_edit(project, ui, ctx, server_ctx, *id, new);
            }
            RegionEdit(pc, old, new) => {
                if Self::is_iso_paint_only_region_edit(old, new) {
                    Self::apply_region_paint_state(project, ctx, new.id, &new.iso_paint);
                } else {
                    Self::apply_region_edit_state(project, ui, ctx, server_ctx, *pc, new);
                }
            }
            RegionPaintEdit(_, region_id, _, new) => {
                Self::apply_region_paint_state(project, ctx, *region_id, new);
            }
            PrefabPaintEdit(_, asset_id, _, new) => {
                Self::apply_prefab_paint_state(project, ctx, *asset_id, new);
            }
            PrefabAssetEdit(asset_id, _, new) => {
                Self::apply_prefab_asset_state(project, ctx, *asset_id, new, &server_ctx.jobs, &server_ctx.reference);
            }
            PrefabGraphEdit(change) => {
                Self::apply_prefab_graph_state(project, ctx, change, true, server_ctx);
            }
            MapMaterialCompositionCreate(pc, old, new, created) => {
                created.install(project);
                Self::apply_map_edit_state(project, ui, ctx, server_ctx, *pc, new, Some(old));
                ctx.ui.send(TheEvent::Custom(
                    TheId::named("Procedural Tiles Restored"),
                    TheValue::Empty,
                ));
                ctx.ui.send(TheEvent::Custom(
                    TheId::named("Map Selection Changed"),
                    TheValue::Empty,
                ));
            }
            MaterialCompositionEdit(id, _, new) => {
                if project.tiles.contains_key(id) {
                    project.material_compositions.insert(*id, new.clone());
                    project.procedural_material_cache_keys.shift_remove(id);
                    ctx.ui.send(TheEvent::Custom(
                        TheId::named("Procedural Tiles Restored"),
                        TheValue::Empty,
                    ));
                }
            }
            ProceduralAppearanceEdit(id, _, new) => {
                if let Some(text) = new {
                    project.procedural_appearances.insert(*id, text.clone());
                } else {
                    project.procedural_appearances.shift_remove(id);
                }
                ctx.ui.invalidate_paint();
            }
            ProceduralMaterialEdit(id, _, new) => {
                if project.tiles.contains_key(id)
                    || shared::isometric::is_material_source(project, *id)
                {
                    project.procedural_materials.insert(*id, new.clone());
                    project.procedural_material_cache_keys.shift_remove(id);
                    ctx.ui.send(TheEvent::Custom(
                        TheId::named(
                            if shared::ruleset_materials::is_library_tile(&project.config, id) {
                                "Ruleset Materials Restored"
                            } else {
                                "Procedural Tiles Restored"
                            },
                        ),
                        TheValue::Empty,
                    ));
                }
            }
            TilePickerEdit(_old, new) => {
                if project.procedural_materials != new.procedural_materials
                    || project.material_compositions != new.material_compositions
                {
                    ctx.ui.send(TheEvent::Custom(
                        TheId::named("Procedural Tiles Restored"),
                        TheValue::Empty,
                    ));
                }
                *project = (*new.clone()).clone();
                ctx.ui.send(TheEvent::Custom(
                    TheId::named("Update Tilepicker"),
                    TheValue::Empty,
                ));
            }
            ProjectEdit(_, old, new) => {
                *project = (*new.clone()).clone();
                refresh_region_tree_diff(ui, old, project);
                shared::runtime_assets::insert_content_into_maps(project);
                crate::utils::editor_scene_full_rebuild(project, server_ctx);
                update_region(ctx, &server_ctx.reference);
                ctx.ui.send(TheEvent::Custom(
                    TheId::named("Map Selection Changed"),
                    TheValue::Empty,
                ));
                if old.procedural_materials != new.procedural_materials
                    || old.material_compositions != new.material_compositions
                    || old.procedural_appearances != new.procedural_appearances
                {
                    ctx.ui.send(TheEvent::Custom(
                        TheId::named("Scepter Materials Published"),
                        TheValue::Empty,
                    ));
                }
                Self::refresh_prefab_editor_after_project_restore(ctx, server_ctx);
            }
            AddRegion(region) => {
                // Add Region
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    let mut region = region.clone();
                    region.map.name = region.name.clone();

                    let mut node = gen_region_tree_node(&region);
                    node.set_open(true);
                    if let Some(region_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_regions_id)
                    {
                        region_node.add_child(node);
                    }
                    let region_id: Uuid = region.id;
                    project.regions.push(region);

                    server_ctx.shared.curr_region = region_id;
                    set_project_context(
                        ctx,
                        ui,
                        project,
                        server_ctx,
                        ProjectContext::Region(region_id),
                    );
                    update_region(ctx, &server_ctx.reference);
                }
            }
            RemoveRegion(_, region) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(region_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_regions_id)
                    {
                        region_node.remove_child_by_uuid(&region.id);
                    }
                    project.remove_region(&region.id);

                    if let Some(region) = project.regions.first() {
                        if let Some(region_node) = tree_layout.get_node_by_id_mut(&region.id) {
                            region_node.set_open(true);
                        }
                        server_ctx.shared.curr_region = region.id;
                        set_project_context(
                            ctx,
                            ui,
                            project,
                            server_ctx,
                            ProjectContext::Region(region.id),
                        );
                        update_region(ctx, &server_ctx.reference);
                    }
                }
            }
            RenameRegion(id, _old, new) => {
                if let Some(region) = project.get_region_mut(id) {
                    region.name = new.clone();
                    region.map.name = new.clone();
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(region_node) = tree_layout.get_node_by_id_mut(&region.id) {
                            region_node.widget.set_value(TheValue::Text(new.clone()));
                            if let Some(widget) = region_node.widgets[0].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Text(new.clone()));
                                }
                            }
                        }
                    }
                }
            }
            AddRegionCharacterInstance(region_id, character) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    let character = character.clone();

                    if let Some(region) = project.get_region_mut(region_id) {
                        region.characters.insert(character.id, character);

                        if let Some(region_node) = tree_layout.get_node_by_id_mut(&region_id) {
                            gen_region_tree_items(region_node, region);
                        }
                    }
                    shared::runtime_assets::insert_content_into_maps(project);
                }
            }
            MoveRegionCharacterInstance(region_id, instance_id, _from, to) => {
                move_region_character_pos(
                    project,
                    ui,
                    ctx,
                    server_ctx,
                    *region_id,
                    *instance_id,
                    *to,
                );
            }
            RemoveRegionCharacterInstance(_, region_id, character) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(region_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_regions_id)
                    {
                        region_node.remove_widget_by_uuid(&character.id);
                    }

                    if let Some(region) = project.get_region_mut(region_id) {
                        region.characters.shift_remove(&character.id);
                        region.map.entities.retain(|e| e.creator_id != character.id);
                    }

                    if let Some(region) = project.get_region(region_id) {
                        if let Some(region_node) = tree_layout.get_node_by_id_mut(&region.id) {
                            region_node.set_open(true);
                        }
                        server_ctx.shared.curr_region = region.id;
                        set_project_context(
                            ctx,
                            ui,
                            project,
                            server_ctx,
                            ProjectContext::Region(region.id),
                        );
                        update_region(ctx, &server_ctx.reference);
                    }
                }
            }
            AddRegionItemInstance(region_id, item) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    let item = item.clone();

                    if let Some(region) = project.get_region_mut(region_id) {
                        region.items.insert(item.id, item);

                        if let Some(region_node) = tree_layout.get_node_by_id_mut(&region_id) {
                            gen_region_tree_items(region_node, region);
                        }
                    }
                    shared::runtime_assets::insert_content_into_maps(project);
                }
            }
            MoveRegionItemInstance(
                region_id,
                instance_id,
                _from,
                to,
                _old_surface,
                new_surface,
            ) => {
                move_region_item_pos(
                    project,
                    ui,
                    ctx,
                    server_ctx,
                    *region_id,
                    *instance_id,
                    *to,
                    new_surface.as_ref(),
                );
            }
            RemoveRegionItemInstance(_, region_id, item) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(region_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_regions_id)
                    {
                        region_node.remove_widget_by_uuid(&item.id);
                    }

                    if let Some(region) = project.get_region_mut(region_id) {
                        region.items.shift_remove(&item.id);
                        region.map.items.retain(|e| e.creator_id != item.id);
                    }

                    if let Some(region) = project.get_region(region_id) {
                        if let Some(region_node) = tree_layout.get_node_by_id_mut(&region.id) {
                            region_node.set_open(true);
                        }
                        server_ctx.shared.curr_region = region.id;
                        set_project_context(
                            ctx,
                            ui,
                            project,
                            server_ctx,
                            ProjectContext::Region(region.id),
                        );
                        update_region(ctx, &server_ctx.reference);
                    }
                }
            }
            AddCharacter(character) | AddAnimal(character, _) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_characters_id)
                    {
                        let mut character = character.clone();

                        if matches!(self, AddCharacter(_)) {
                            if let Some(bytes) = crate::Embedded::get("eldrin/character.eldrin") {
                                if let Ok(source) = std::str::from_utf8(bytes.data.as_ref()) {
                                    character.source = source.to_string();
                                }
                            }

                            if let Some(bytes) = crate::Embedded::get("toml/character.toml") {
                                if let Ok(source) = std::str::from_utf8(bytes.data.as_ref()) {
                                    character.data = source.to_string();
                                }
                            }
                        }

                        let mut character_node = gen_character_tree_node(&character);
                        character_node.set_open(true);
                        node.add_child(character_node);

                        let character_id = character.id;
                        project.add_character(character);
                        if let AddAnimal(_, configuration) = self {
                            project.node_graphs.insert(
                                shared::entity_graph::character_key(character_id),
                                configuration.clone(),
                            );
                        }

                        set_project_context(
                            ctx,
                            ui,
                            project,
                            server_ctx,
                            if matches!(self, AddAnimal(_, _)) {
                                ProjectContext::CharacterData(character_id)
                            } else {
                                ProjectContext::Character(character_id)
                            },
                        );
                        update_region(ctx, &server_ctx.reference);
                    }
                }
            }
            RemoveCharacter(_, character) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(character_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_characters_id)
                    {
                        character_node.remove_child_by_uuid(&character.id);
                    }
                    project.remove_character(&character.id);

                    if let Some(character) = project.characters.first() {
                        if let Some(character_node) = tree_layout.get_node_by_id_mut(character.0) {
                            character_node.set_open(true);
                        }
                        set_project_context(
                            ctx,
                            ui,
                            project,
                            server_ctx,
                            ProjectContext::Character(*character.0),
                        );
                    }
                }
            }
            RenameCharacter(id, _old, new) => {
                if let Some(character) = project.characters.get_mut(id) {
                    character.name = new.clone();
                    character.map.name = new.clone();
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(region_node) = tree_layout.get_node_by_id_mut(&character.id) {
                            region_node.widget.set_value(TheValue::Text(new.clone()));
                            if let Some(widget) = region_node.widgets[0].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Text(new.clone()));
                                }
                            }
                        }
                    }
                }
            }
            AddItem(item) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(node) = tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_items_id) {
                        let mut item = item.clone();

                        if let Some(bytes) = crate::Embedded::get("eldrin/item.eldrin") {
                            if let Ok(source) = std::str::from_utf8(bytes.data.as_ref()) {
                                item.source = source.to_string();
                            }
                        }

                        if let Some(bytes) = crate::Embedded::get("toml/item.toml") {
                            if let Ok(source) = std::str::from_utf8(bytes.data.as_ref()) {
                                item.data = source.to_string();
                            }
                        }

                        append_item_tree(node, &item, project, true);

                        let item_id = item.id;
                        project.add_item(item);

                        set_project_context(
                            ctx,
                            ui,
                            project,
                            server_ctx,
                            ProjectContext::Item(item_id),
                        );
                        update_region(ctx, &server_ctx.reference);
                    }
                }
            }
            RemoveItem(_, item) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(character_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_items_id)
                    {
                        remove_item_tree(character_node, &item.id);
                    }
                    project.remove_item(&item.id);

                    if let Some(item) = project.items.first() {
                        if let Some(item_node) = tree_layout.get_node_by_id_mut(item.0) {
                            item_node.set_open(true);
                        }
                        set_project_context(
                            ctx,
                            ui,
                            project,
                            server_ctx,
                            ProjectContext::Item(*item.0),
                        );
                    }
                }
            }
            RenameItem(id, _old, new) => {
                if let Some(item) = project.items.get_mut(id) {
                    item.name = new.clone();
                    item.map.name = new.clone();
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(item_node) = tree_layout.get_node_by_id_mut(&item.id) {
                            item_node.widget.set_value(TheValue::Text(new.clone()));
                            if let Some(widget) = item_node.widgets[0].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Text(new.clone()));
                                }
                            }
                        }
                    }
                }
            }
            CreateTileSource(source,collection,tiles) => {
                ProjectUndoAtom::AddTilemap((**source).clone()).redo(project,ui,ctx,server_ctx);
                if project.get_tilemap(source.id).is_none(){project.add_tilemap((**source).clone());}
                if let Some(c)=collection {project.add_tile_collection(c.clone());}
                for tile in tiles {project.tiles.insert(tile.id,tile.clone());}
                ctx.ui.send(TheEvent::Custom(TheId::named("Update Tiles"),TheValue::Empty));
            }
            AddTilemap(tilemap) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(node) = tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_tilemaps_id)
                    {
                        let tilemap = tilemap.clone();

                        let mut tilemap_node = gen_tilemap_tree_node(&tilemap);
                        tilemap_node.set_open(true);
                        node.add_child(tilemap_node);

                        let tilemap_id = tilemap.id;
                        project.add_tilemap(tilemap);

                        set_project_context(
                            ctx,
                            ui,
                            project,
                            server_ctx,
                            ProjectContext::Tilemap(tilemap_id),
                        );
                        update_region(ctx, &server_ctx.reference);
                    }
                }
            }
            RemoveTilemap(_, tilemap) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(tilemap_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_tilemaps_id)
                    {
                        tilemap_node.remove_child_by_uuid(&tilemap.id);
                    }
                    // Find the index of the tilemap in the project
                    if let Some(index) = project.tilemaps.iter().position(|t| t.id == tilemap.id) {
                        project.tilemaps.remove(index);
                    }

                    if let Some(first_tilemap) = project.tilemaps.first() {
                        if let Some(tilemap_node) =
                            tree_layout.get_node_by_id_mut(&first_tilemap.id)
                        {
                            tilemap_node.set_open(true);
                        }
                        set_project_context(
                            ctx,
                            ui,
                            project,
                            server_ctx,
                            ProjectContext::Tilemap(first_tilemap.id),
                        );
                    }
                }
            }
            RenameTilemap(id, _old, new) => {
                if let Some(tilemap) = project.get_tilemap_mut(*id) {
                    tilemap.name = new.clone();
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(tilemap_node) = tree_layout.get_node_by_id_mut(id) {
                            tilemap_node.widget.set_value(TheValue::Text(new.clone()));
                            if let Some(widget) = tilemap_node.widgets[0].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Text(new.clone()));
                                }
                            }
                        }
                    }
                }
            }
            EditTilemapGridSize(id, _old, new) => {
                if let Some(tilemap) = project.get_tilemap_mut(*id) {
                    tilemap.grid_size = *new;
                    // Update the tree node widget
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(node) = tree_layout.get_node_by_id_mut(id) {
                            if let Some(widget) = node.widgets[1].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Int(*new));

                                    ctx.ui.send(TheEvent::Custom(
                                        TheId::named("Tilemap Grid Size Changed"),
                                        TheValue::Int(*new),
                                    ));
                                }
                            }
                        }
                    }
                }
            }
            ImportScreen(_, after, screen, _) => {
                *project = (**after).clone();
                AddScreen(screen.clone()).redo(project, ui, ctx, server_ctx);
                crate::utils::editor_scene_full_rebuild(project, server_ctx);
                ctx.ui.send(TheEvent::Custom(
                    TheId::named("Update Tilepicker"),
                    TheValue::Empty,
                ));
            }
            AddScreen(screen) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(node) = tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_screens_id)
                    {
                        let screen = screen.clone();

                        let mut screen_node = gen_screen_tree_node(&screen);
                        screen_node.set_open(true);
                        node.add_child(screen_node);

                        let screen_id = screen.id;
                        project.add_screen(screen);

                        set_project_context(
                            ctx,
                            ui,
                            project,
                            server_ctx,
                            ProjectContext::Screen(screen_id),
                        );
                        update_region(ctx, &server_ctx.reference);
                    }
                }
            }
            RemoveScreen(_, screen) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(screen_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_screens_id)
                    {
                        screen_node.remove_child_by_uuid(&screen.id);
                    }
                    project.remove_screen(&screen.id);

                    if let Some(first_screen) = project.screens.first() {
                        if let Some(screen_node) = tree_layout.get_node_by_id_mut(first_screen.0) {
                            screen_node.set_open(true);
                        }
                        set_project_context(
                            ctx,
                            ui,
                            project,
                            server_ctx,
                            ProjectContext::Screen(*first_screen.0),
                        );
                    }
                }
            }
            RenameScreen(id, _old, new) => {
                if let Some(screen) = project.screens.get_mut(id) {
                    screen.name = new.clone();
                    screen.map.name = new.clone();
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(screen_node) = tree_layout.get_node_by_id_mut(id) {
                            screen_node.widget.set_value(TheValue::Text(new.clone()));
                            if let Some(widget) = screen_node.widgets[0].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Text(new.clone()));
                                }
                            }
                        }
                    }
                }
            }
            AddAsset(asset) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    let parent_id = match &asset.buffer {
                        AssetBuffer::Audio(_) => server_ctx.shared.tree_assets_audio_id,
                        _ => server_ctx.shared.tree_assets_fonts_id,
                    };
                    if let Some(node) = tree_layout.get_node_by_id_mut(&parent_id) {
                        let asset = asset.clone();

                        let mut asset_node = gen_asset_tree_node(&asset);
                        asset_node.set_open(true);
                        node.add_child(asset_node);

                        let asset_id = asset.id;
                        project.add_asset(asset);

                        set_project_context(
                            ctx,
                            ui,
                            project,
                            server_ctx,
                            ProjectContext::Asset(asset_id),
                        );
                        update_region(ctx, &server_ctx.reference);
                    }
                }
            }
            RemoveAsset(_, asset) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(asset_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_assets_fonts_id)
                    {
                        asset_node.remove_child_by_uuid(&asset.id);
                    }
                    if let Some(asset_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_assets_audio_id)
                    {
                        asset_node.remove_child_by_uuid(&asset.id);
                    }
                    project.remove_asset(&asset.id);

                    if let Some(first_asset) = project.assets.first() {
                        if let Some(asset_node) = tree_layout.get_node_by_id_mut(first_asset.0) {
                            asset_node.set_open(true);
                        }
                        set_project_context(
                            ctx,
                            ui,
                            project,
                            server_ctx,
                            ProjectContext::Asset(*first_asset.0),
                        );
                    }
                }
            }
            RenameAsset(id, _old, new) => {
                if let Some(asset) = project.assets.get_mut(id) {
                    asset.name = new.clone();
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(asset_node) = tree_layout.get_node_by_id_mut(id) {
                            asset_node.widget.set_value(TheValue::Text(new.clone()));
                            if let Some(widget) = asset_node.widgets[0].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Text(new.clone()));
                                }
                            }
                        }
                    }
                }
            }

            AddAvatar(avatar) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(node) = tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_avatars_id)
                    {
                        let avatar = avatar.clone();

                        let mut avatar_node = gen_avatar_tree_node(&avatar);
                        avatar_node.set_open(true);
                        node.add_child(avatar_node);

                        let avatar_id = avatar.id;
                        project.add_avatar(avatar);

                        set_project_context(
                            ctx,
                            ui,
                            project,
                            server_ctx,
                            ProjectContext::Avatar(avatar_id),
                        );
                        update_region(ctx, &server_ctx.reference);
                    }
                }
            }
            RemoveAvatar(_, avatar) => {
                if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                    if let Some(avatar_node) =
                        tree_layout.get_node_by_id_mut(&server_ctx.shared.tree_avatars_id)
                    {
                        avatar_node.remove_child_by_uuid(&avatar.id);
                    }
                    project.remove_avatar(&avatar.id);

                    if let Some(first_avatar) = project.avatars.first() {
                        if let Some(avatar_node) = tree_layout.get_node_by_id_mut(first_avatar.0) {
                            avatar_node.set_open(true);
                        }
                        set_project_context(
                            ctx,
                            ui,
                            project,
                            server_ctx,
                            ProjectContext::Avatar(*first_avatar.0),
                        );
                    }
                }
            }
            EditAvatar(id, _old, new) => {
                project.avatars.insert(*id, new.clone());
                rebuild_avatar_tree_node(id, project, ui, server_ctx);
                set_project_context(ctx, ui, project, server_ctx, ProjectContext::Avatar(*id));
                update_region(ctx, &server_ctx.reference);
            }
            RenameAvatar(id, _old, new) => {
                if let Some(avatar) = project.avatars.get_mut(id) {
                    avatar.name = new.clone();
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(avatar_node) = tree_layout.get_node_by_id_mut(id) {
                            avatar_node.widget.set_value(TheValue::Text(new.clone()));
                            if let Some(widget) = avatar_node.widgets[0].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Text(new.clone()));
                                }
                            }
                        }
                    }
                }
            }
            EditAvatarResolution(id, _old, new) => {
                if let Some(avatar) = project.avatars.get_mut(id) {
                    avatar.set_resolution(*new);
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(avatar_node) = tree_layout.get_node_by_id_mut(id) {
                            if let Some(widget) = avatar_node.widgets[1].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Int(*new as i32));
                                }
                            }
                        }
                    }
                }
            }
            EditAvatarPerspectiveCount(id, _old, new) => {
                if let Some(avatar) = project.avatars.get_mut(id) {
                    avatar.set_perspective_count(*new);
                }
                rebuild_avatar_tree_node(id, project, ui, server_ctx);
            }
            AddAvatarAnimation(avatar_id, anim) => {
                // Redo: add the animation (already has correct perspectives/frames)
                if let Some(avatar) = project.avatars.get_mut(avatar_id) {
                    avatar.animations.push(anim.clone());
                    rebuild_avatar_tree_node(avatar_id, project, ui, server_ctx);
                }
            }
            RemoveAvatarAnimation(avatar_id, _, anim) => {
                // Redo: remove the animation
                if let Some(avatar) = project.avatars.get_mut(avatar_id) {
                    avatar.animations.retain(|a| a.id != anim.id);
                    rebuild_avatar_tree_node(avatar_id, project, ui, server_ctx);
                }
            }
            RenameAvatarAnimation(_avatar_id, anim_id, _old, new) => {
                if let Some(avatar) = project
                    .avatars
                    .values_mut()
                    .find(|a| a.animations.iter().any(|anim| anim.id == *anim_id))
                {
                    if let Some(anim) = avatar.animations.iter_mut().find(|a| a.id == *anim_id) {
                        anim.name = new.clone();
                    }
                    if let Some(tree_layout) = ui.get_tree_layout("Project Tree") {
                        if let Some(anim_node) = tree_layout.get_node_by_id_mut(anim_id) {
                            let label = format!("{} - Animation", new);
                            anim_node.widget.set_value(TheValue::Text(label));
                            if let Some(widget) = anim_node.widgets[0].as_tree_item() {
                                if let Some(embedded) = widget.embedded_widget_mut() {
                                    embedded.set_value(TheValue::Text(new.clone()));
                                }
                            }
                        }
                    }
                }
            }
            EditAvatarAnimationFrameCount(avatar_id, anim_id, _old, new) => {
                if let Some(avatar) = project.avatars.get_mut(avatar_id) {
                    avatar.set_animation_frame_count(anim_id, *new);
                }
                rebuild_animation_tree_node(avatar_id, anim_id, project, ui, server_ctx);
            }
            EditAvatarAnimationSpeed(avatar_id, anim_id, _old, new) => {
                if let Some(avatar) = project.avatars.get_mut(avatar_id) {
                    if let Some(anim) = avatar.animations.iter_mut().find(|a| a.id == *anim_id) {
                        anim.speed = *new;
                    }
                }
                rebuild_animation_tree_node(avatar_id, anim_id, project, ui, server_ctx);
            }
            PaletteSwitch(_, new) => {
                new.apply(project);
                apply_palette(ui, ctx, &mut server_ctx.shared, project, &server_ctx.reference);
                crate::undo::project_helper::refresh_palette_runtime(project, &server_ctx.jobs, &server_ctx.reference);
                ctx.ui.send(TheEvent::Custom(
                    TheId::named("Palette Changed"),
                    TheValue::Empty,
                ));
            }
            PaletteEdit(_old, _old_materials, new, new_materials) => {
                let sel = project.palette.current_index;
                project.palette = new.clone();
                project.palette.current_index = sel;
                project.palette_materials = new_materials.clone();
                project.ensure_palette_materials_len();
                apply_palette(ui, ctx, &mut server_ctx.shared, project, &server_ctx.reference);
                crate::undo::project_helper::refresh_palette_runtime(project, &server_ctx.jobs, &server_ctx.reference);
            }
            TileEdit(_old, new) => {
                project.tiles.insert(new.id, new.clone());
                ctx.ui.send(TheEvent::Custom(
                    TheId::named("Update Tiles"),
                    TheValue::Empty,
                ));
            }
            TileBatchEdit(edits) => {
                for (_old, new) in edits {
                    project.tiles.insert(new.id, new.clone());
                }
                ctx.ui.send(TheEvent::Custom(
                    TheId::named("Update Tiles"),
                    TheValue::Empty,
                ));
            }
        }
    }
}

fn move_region_character_pos(
    project: &mut Project,
    ui: &mut TheUI,
    ctx: &mut TheContext,
    server_ctx: &mut CreatorContext,
    region_id: Uuid,
    instance_id: Uuid,
    pos: Vec3<f32>,
) {
    set_project_context(
        ctx,
        ui,
        project,
        server_ctx,
        ProjectContext::Region(region_id),
    );

    if let Some(region) = project.get_region_mut(&region_id) {
        if let Some(instance) = region.characters.get_mut(&instance_id) {
            instance.position = pos;
        }
        for entity in region.map.entities.iter_mut() {
            if entity.creator_id == instance_id {
                entity.position = pos;
            }
        }
    }

    if let Some(map) = project.get_map_mut(&server_ctx.shared) {
        for entity in map.entities.iter_mut() {
            if entity.creator_id == instance_id {
                entity.position = pos;
            }
        }
    }
}

fn move_region_item_pos(
    project: &mut Project,
    ui: &mut TheUI,
    ctx: &mut TheContext,
    server_ctx: &mut CreatorContext,
    region_id: Uuid,
    instance_id: Uuid,
    pos: Vec3<f32>,
    surface_placement: Option<&rusterix::BlockPropSurfacePlacement>,
) {
    set_project_context(
        ctx,
        ui,
        project,
        server_ctx,
        ProjectContext::Region(region_id),
    );

    if let Some(region) = project.get_region_mut(&region_id) {
        let occupant = rusterix::BlockPropOccupant::ItemInstance(instance_id);
        region
            .map
            .block_prop_surface_placements
            .retain(|placement| placement.occupant != occupant);
        if let Some(placement) = surface_placement {
            region
                .map
                .block_prop_surface_placements
                .push(placement.clone());
        }
        if let Some(instance) = region.items.get_mut(&instance_id) {
            instance.position = pos;
        }
        for item in region.map.items.iter_mut() {
            if item.creator_id == instance_id {
                item.position = pos;
            }
        }
    }

    if let Some(map) = project.get_map_mut(&server_ctx.shared) {
        for item in map.items.iter_mut() {
            if item.creator_id == instance_id {
                item.position = pos;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefab_graph_project_undo_is_scoped_and_does_not_require_world_renderers() {
        use shared::prefab_graph::{PrefabGraphChange, PrefabGraphs};
        let isolated = std::env::var_os("ELDIRON_NATIVE_PREFAB_ISOLATED").is_some();
        if isolated {
            // No global reference owner exists; data-only APIs receive no service.
            // No process-global scene preparation service exists.
        }
        let mut project = Project::default();
        let mut asset = rusterix::BlockPropAsset::new("Undo scope");
        asset
            .parts
            .push(rusterix::BlockPropPart::new_authored("Before", Vec::new()));
        let id = asset.id;
        let mut graphs = PrefabGraphs::import(&asset);
        project.block_props.insert(id, asset.clone());
        let row = graphs.branches[0]
            .graph
            .nodes
            .iter_mut()
            .find(|node| node.definition.as_deref() == Some("prefab_part"))
            .unwrap()
            .rows
            .iter_mut()
            .find(|row| row.key.as_deref() == Some("name"))
            .unwrap();
        row.value = theframework::thegraph::GraphControlValue::Text("After 日本".into());
        let compiled = graphs.compile(&asset).unwrap();
        let change = PrefabGraphChange::capture(&project, id, graphs, compiled).unwrap();
        assert!(change.apply(&mut project, true));
        let atom = ProjectUndoAtom::PrefabGraphEdit(Box::new(change));
        assert_eq!(atom.pc(), Some(ProjectContext::Prefab(id)));
        let mut ui = TheUI::new();
        let mut ctx = TheContext::new(64, 64, 1.);
        let mut server_ctx = CreatorContext::default();
        assert!(!server_ctx.jobs.scene_initialized());
        assert!(!server_ctx.reference.initialized());
        let mut history = crate::undo::project_undo::ProjectUndo::new();
        history.add(atom);
        history.mark_saved();
        project.name = "Unrelated edit".into();
        project.regions[0].map.name = "Unrelated world edit".into();
        for forward in [false, true, false, true] {
            if forward {
                history.redo(&mut project, &mut ui, &mut ctx, &mut server_ctx);
            } else {
                history.undo(&mut project, &mut ui, &mut ctx, &mut server_ctx);
            }
            assert_eq!(history.has_unsaved(), !forward);
            assert_eq!(project.name, "Unrelated edit");
            assert_eq!(project.regions[0].map.name, "Unrelated world edit");
            assert_eq!(
                project.block_props[&id].parts[0].name,
                if forward { "After 日本" } else { "Before" }
            );
            assert_eq!(project.prefab_graphs.contains_key(&id), forward);
            assert!(ui.canvas.buffer.pixels().is_empty());
        }
        if isolated {
            // No global reference owner exists; data-only APIs receive no service.
            assert!(!server_ctx.jobs.scene_initialized());
        assert!(!server_ctx.reference.initialized());
        }
    }

    #[test]
    #[ignore = "Requires a native GPU adapter for the editor asset registry"]
    fn screen_import_undo_redo_restores_artwork_and_runtime_assets_atomically() {
        let before = Project::default();
        let mut source = Project::default();
        let tile = rusterix::Tile::from_texture(rusterix::Texture::from_color([40, 80, 120, 128]));
        source.tiles.insert(tile.id, tile.clone());
        let mut screen = Screen::new();
        screen.map.properties.set(
            "source",
            Value::Source(rusterix::PixelSource::TileId(tile.id)),
        );
        let package = shared::screen_package::ScreenPackage::capture(&source, &screen).unwrap();
        let (after, id) = package.imported_project(&before).unwrap();
        let imported = after.screens[&id].clone();
        let rusterix::PixelSource::TileId(tile_id) =
            *imported.map.properties.get_default_source().unwrap()
        else {
            panic!("missing source")
        };
        let context = ProjectContext::Region(before.regions[0].id);
        let atom = ProjectUndoAtom::ImportScreen(
            Box::new(before.clone()),
            Box::new(after.clone()),
            imported,
            context,
        );
        let mut project = before;
        let mut ui = TheUI::default();
        let mut ctx = TheContext::new(64, 64, 1.0);
        let mut server_ctx = CreatorContext::default();
        atom.redo(&mut project, &mut ui, &mut ctx, &mut server_ctx);
        assert!(project.screens.contains_key(&id));
        assert!(server_ctx.reference.read().assets.tiles.contains_key(&tile_id));
        atom.undo(&mut project, &mut ui, &mut ctx, &mut server_ctx);
        assert!(!project.screens.contains_key(&id));
        assert!(!project.tiles.contains_key(&tile_id));
        assert!(!server_ctx.reference.read().assets.tiles.contains_key(&tile_id));
        assert_eq!(server_ctx.shared.pc, context);
        atom.redo(&mut project, &mut ui, &mut ctx, &mut server_ctx);
        assert_eq!(project.tiles[&tile_id], after.tiles[&tile_id]);
        assert!(project.screens.contains_key(&id));
    }

    #[test]
    fn ruleset_material_edit_undo_redo_keeps_the_library_identity() {
        let mut project = Project::default();
        shared::ruleset_materials::install(&mut project).unwrap();
        let id = shared::rulesets::material_asset_id("tunic");
        let before = project.procedural_materials[&id].clone();
        let mut material = shared::ruleset_materials::editable(&project, "tunic").unwrap();
        material.root.project.materials[0].label = "Edited tunic".into();
        let after = material.save().unwrap();
        project.procedural_materials.insert(id, after.clone());
        let atom = ProjectUndoAtom::ProceduralMaterialEdit(id, before.clone(), after.clone());
        let mut ui = TheUI::default();
        let mut ctx = TheContext::new(64, 64, 1.0);
        let mut server_ctx = CreatorContext::default();
        atom.undo(&mut project, &mut ui, &mut ctx, &mut server_ctx);
        assert_eq!(project.procedural_materials[&id], before);
        atom.redo(&mut project, &mut ui, &mut ctx, &mut server_ctx);
        assert_eq!(project.procedural_materials[&id], after);
        assert!(shared::ruleset_materials::is_library_tile(
            &project.config,
            &id
        ));
    }

    #[test]
    fn region_paint_edit_restores_only_paint_state() {
        let mut project = Project::default();
        let region_id = project.regions[0].id;
        project.regions[0].map.name = "Preserved map".to_string();

        let before = project.regions[0].iso_paint.clone();
        let mut after = before.clone();
        after.visible = false;
        after.active_size = 7.5;
        project.regions[0].iso_paint = after.clone();

        let atom = ProjectUndoAtom::RegionPaintEdit(
            ProjectContext::Region(region_id),
            region_id,
            Box::new(before.clone()),
            Box::new(after.clone()),
        );
        let mut ui = TheUI::default();
        let mut ctx = TheContext::new(64, 64, 1.0);
        let mut server_ctx = CreatorContext::default();

        assert!(atom.is_iso_paint_only());
        atom.undo(&mut project, &mut ui, &mut ctx, &mut server_ctx);
        assert_eq!(project.regions[0].iso_paint, before);
        assert_eq!(project.regions[0].map.name, "Preserved map");

        atom.redo(&mut project, &mut ui, &mut ctx, &mut server_ctx);
        assert_eq!(project.regions[0].iso_paint, after);
        assert_eq!(project.regions[0].map.name, "Preserved map");
    }
}
