use crate::prelude::*;
use rusterix::{TileRole, TileSource, VertexBlendPreset};
use web_time::Instant;

const TILES_TAB_LAYOUT: &str = "Tiles Dock Tabs";
const TILE_VIEW_PREFIX: &str = "Tiles Dock View ";
const PREFAB_TILES_PREFIX: &str = "Prefab Editor ";
const TILE_BOARD_COLS: i32 = 12;
const TILE_BOARD_EXTRA_COLS: i32 = 1;
const TILE_BOARD_EXTRA_ROWS: i32 = 1;
const TILE_CELL_BASE: i32 = 40;
const TILE_DRAG_THRESHOLD_SQUARED: i32 = 16;

#[derive(Clone, Copy)]
struct TileBoardEntry {
    source: TileSource,
    span: Vec2<i32>,
    pos: Option<Vec2<i32>>,
}

#[derive(Clone, Copy)]
struct TileBoardPlacement {
    source: TileSource,
    rect: Vec4<i32>,
}

#[derive(Clone, Copy)]
struct TileDrag {
    tab: usize,
    source: TileSource,
    start_cell: Vec2<i32>,
    origin: Vec2<i32>,
    drop_cell: Option<Vec2<i32>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TileTabKind {
    Project,
    Materials,
    Collection(Uuid),
}

#[derive(Clone, Copy)]
struct TileTabSpec {
    kind: TileTabKind,
}

impl TileTabSpec {
    fn name(&self, project: &Project) -> String {
        match self.kind {
            TileTabKind::Project => "Project".to_string(),
            TileTabKind::Materials => "MZ Materials".into(),
            TileTabKind::Collection(id) => project
                .tile_collections
                .get(&id)
                .map(|c| c.name.clone())
                .unwrap_or_else(|| "Collection".to_string()),
        }
    }
}

struct TileBoardLayout {
    cell: i32,
    width: i32,
    height: i32,
    board_cols: i32,
    offset: Vec2<i32>,
    total_rows: i32,
    visible_rows: i32,
    occupied: FxHashSet<(i32, i32)>,
    placements: Vec<TileBoardPlacement>,
}

#[cfg(feature = "native-ui")]
mod native_board;

#[cfg(all(test, feature = "native-ui"))]
pub(crate) fn native_reference_cases_for_test() -> Vec<(
    &'static str,
    std::sync::Arc<dyn theframework::theui::thewidget::therenderview::RenderViewPaintSource>,
    TheRGBABuffer,
)> {
    native_board::reference_cases()
}

pub struct TilesDock {
    iso_mode: bool,
    #[cfg(feature = "native-ui")]
    native_images: native_board::Images,
    #[cfg(any(not(feature = "native-ui"), test))]
    bitmap_previews: std::sync::Mutex<std::collections::HashMap<Uuid,rusterix::Texture>>,
    widget_prefix: &'static str,
    pub filter: String,
    pub filter_role: u8,
    pub zoom: f32,
    pub apply_tile_mode: i32,

    pub curr_tile: Option<Uuid>,
    pub curr_source: Option<TileSource>,
    selected_empty_cell: Option<(usize, Vec2<i32>)>,

    pub tile_preview_mode: bool,
    pub tile_hover_source: Option<TileSource>,

    blend_index: usize,
    active_tab: usize,
    tab_names: Vec<String>,
    tab_offset: Vec<Vec2<i32>>,
    placements: Vec<Vec<TileBoardPlacement>>,
    drag_pan: Option<(usize, Vec2<i32>, Vec2<i32>)>,
    drag_item: Option<TileDrag>,
    particle_preview_time: f32,
    particle_preview_last_tick: Instant,
}

impl Dock for TilesDock {
    fn new() -> Self
    where
        Self: Sized,
    {
        Self {
            iso_mode: false,
            #[cfg(feature = "native-ui")]
            native_images: Default::default(),
            #[cfg(any(not(feature = "native-ui"), test))]
            bitmap_previews: Default::default(),
            widget_prefix: "",
            filter: String::new(),
            filter_role: 0,
            zoom: 1.5,
            apply_tile_mode: 1,
            curr_tile: None,
            curr_source: None,
            selected_empty_cell: None,
            tile_preview_mode: false,
            tile_hover_source: None,
            blend_index: 0,
            active_tab: 0,
            tab_names: Vec::new(),
            tab_offset: Vec::new(),
            placements: Vec::new(),
            drag_pan: None,
            drag_item: None,
            particle_preview_time: 0.0,
            particle_preview_last_tick: Instant::now(),
        }
    }

    fn setup(&mut self, _ctx: &mut TheContext) -> TheCanvas {
        let mut canvas = TheCanvas::new();

        let mut toolbar_canvas = TheCanvas::default();
        let traybar_widget = TheTraybar::new(TheId::empty());
        toolbar_canvas.set_widget(traybar_widget);
        let mut toolbar_hlayout = TheHLayout::new(TheId::empty());
        toolbar_hlayout.set_background_color(None);

        toolbar_hlayout.set_margin(Vec4::new(10, 1, 5, 1));
        toolbar_hlayout.set_padding(3);

        let mut filter_edit =
            TheTextLineEdit::new(TheId::named(&self.widget_name("Tiles Dock Filter Edit")));
        filter_edit.set_text(String::new());
        filter_edit.limiter_mut().set_max_size(Vec2::new(120, 18));
        filter_edit.set_font_size(12.5);
        filter_edit.set_status_text(&fl!("status_tiles_filter_edit"));
        filter_edit.set_continuous(true);
        toolbar_hlayout.add_widget(Box::new(filter_edit));

        let mut drop_down =
            TheDropdownMenu::new(TheId::named(&self.widget_name("Tiles Dock Filter Role")));
        drop_down.add_option(fl!("all"));
        for dir in TileRole::iterator() {
            drop_down.add_option(dir.to_string().to_string());
        }
        toolbar_hlayout.add_widget(Box::new(drop_down));

        let mut spacer = TheSpacer::new(TheId::empty());
        spacer.limiter_mut().set_max_width(10);
        toolbar_hlayout.add_widget(Box::new(spacer));
        toolbar_hlayout.add_widget(Box::new(TheHDivider::new(TheId::empty())));

        let mut add_button =
            TheTraybarButton::new(TheId::named(&self.widget_name("Tiles Dock Add")));
        add_button.set_text("Make Proc".to_string());
        add_button.set_status_text("Create a procedural material in the selected empty tile slot.");
        toolbar_hlayout.add_widget(Box::new(add_button));

        let mut collection_button =
            TheTraybarButton::new(TheId::named(&self.widget_name("Tiles Dock Collections")));
        collection_button.set_text("Collections".to_string());
        collection_button.set_status_text("Manage collection membership for the selected tile.");
        toolbar_hlayout.add_widget(Box::new(collection_button));

        let mut copy_id_button =
            TheTraybarButton::new(TheId::named(&self.widget_name("Tiles Dock Copy ID")));
        copy_id_button.set_text(fl!("action_copy_tile_id"));
        copy_id_button.set_status_text(&fl!("action_copy_tile_id_desc"));
        toolbar_hlayout.add_widget(Box::new(copy_id_button));

        let mut apply_button =
            TheTraybarButton::new(TheId::named(&self.widget_name("Tiles Dock Apply Tile")));
        apply_button.set_text(fl!("action_apply_tile"));
        apply_button.set_status_text(&fl!("status_tiles_apply_tile"));
        apply_button.set_context_menu(Some(TheContextMenu {
            items: vec![
                TheContextMenuItem::new(
                    "Repeat".to_string(),
                    TheId::named(&self.widget_name("Tiles Dock Apply Tile Repeat")),
                ),
                TheContextMenuItem::new(
                    "Scale".to_string(),
                    TheId::named(&self.widget_name("Tiles Dock Apply Tile Scale")),
                ),
            ],
            ..Default::default()
        }));
        toolbar_hlayout.add_widget(Box::new(apply_button));

        let mut clear_button =
            TheTraybarButton::new(TheId::named(&self.widget_name("Tiles Dock Clear Tile")));
        clear_button.set_text("Clear".to_string());
        clear_button.set_status_text(&fl!("status_tiles_clear_tile"));
        toolbar_hlayout.add_widget(Box::new(clear_button));
        toolbar_hlayout.set_reverse_index(Some(2));

        toolbar_canvas.set_layout(toolbar_hlayout);
        canvas.set_top(toolbar_canvas);

        let mut tab_layout = TheTabLayout::new(TheId::named(&self.tab_layout_name()));
        let mut tab_canvas = TheCanvas::new();
        tab_canvas.set_widget(TheRenderView::new(TheId::named(&self.view_name(0))));
        tab_layout.add_canvas("Project".to_string(), tab_canvas);
        canvas.set_layout(tab_layout);

        let mut bottom_toolbar_canvas = TheCanvas::default();
        let traybar_widget = TheTraybar::new(TheId::empty());
        bottom_toolbar_canvas.set_widget(traybar_widget);
        let mut bottom_toolbar_hlayout = TheHLayout::new(TheId::empty());
        bottom_toolbar_hlayout.set_background_color(None);
        bottom_toolbar_hlayout.set_margin(Vec4::new(10, 1, 5, 1));
        bottom_toolbar_hlayout.set_padding(3);

        let size = 24;
        for (index, p) in VertexBlendPreset::ALL.iter().enumerate() {
            let weights = p.weights();
            let buffer = p.preview_vertex_blend(weights, size);
            let rgba = TheRGBABuffer::from(buffer, size as u32, size as u32);
            let mut view = TheIconView::new(TheId::named(&format!("Blend #{}", index)));
            view.set_rgba_tile(TheRGBATile::buffer(rgba));
            if index == 0 {
                view.set_border_color(Some(WHITE));
            }
            bottom_toolbar_hlayout.add_widget(Box::new(view));

            if index == 2 || index == 6 || index == 10 || index == 14 {
                let mut spacer = TheSpacer::new(TheId::empty());
                spacer.limiter_mut().set_max_width(4);
                bottom_toolbar_hlayout.add_widget(Box::new(spacer));
            }
        }

        bottom_toolbar_canvas.set_layout(bottom_toolbar_hlayout);
        //canvas.set_bottom(bottom_toolbar_canvas);

        canvas
    }

    fn activate(
        &mut self,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        project: &Project,
        server_ctx: &mut CreatorContext,
    ) {
        self.iso_mode = project
            .get_map(&server_ctx.shared)
            .is_some_and(|m| m.camera == rusterix::MapCamera::TwoDIso);
        self.curr_tile = server_ctx.shared.curr_tile_id;
        self.curr_source = server_ctx.shared.curr_tile_source;
        if server_ctx.shared.curr_tile_board_cell.is_none() {
            self.selected_empty_cell = None;
        }
        self.sync_tabs(ui, ctx, project);
        self.sync_collection_menu(ui, project);
        self.sync_sidebar(ctx, project);
        self.render_views(ui, ctx, project);
    }

    fn handle_event(
        &mut self,
        event: &TheEvent,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        project: &mut Project,
        server_ctx: &mut CreatorContext,
    ) -> bool {
        self.iso_mode = project
            .get_map(&server_ctx.shared)
            .is_some_and(|m| m.camera == rusterix::MapCamera::TwoDIso);
        project.ensure_material_tiles();
        let mut redraw = false;

        match event {
            TheEvent::WidgetResized(id, _) => {
                if self.tab_from_view_name(&id.name).is_some() {
                    self.render_views(ui, ctx, project);
                    redraw = true;
                }
            }
            TheEvent::IndexChanged(id, index) => {
                if id.name == format!("{} Tabbar", self.tab_layout_name()) {
                    self.clear_selection(server_ctx);
                    self.active_tab = *index;
                    self.sync_collection_menu(ui, project);
                    self.sync_sidebar(ctx, project);
                    self.render_views(ui, ctx, project);
                    redraw = true;
                }
            }
            TheEvent::ContextMenuSelected(widget_id, item_id) => {
                if item_id.name=="Edit Iso Sprite" {
                    ctx.ui.send(TheEvent::Custom(TheId::named("Edit Iso Sprite"),TheValue::Id(item_id.uuid)));return true;
                }

                if widget_id.name == self.widget_name("Tiles Dock Collections") {
                    if item_id.name == self.widget_name("Tiles Dock New Collection") {
                        self.create_collection(project, ui, ctx);
                        self.sync_collection_menu(ui, project);
                        self.sync_sidebar(ctx, project);
                        self.render_views(ui, ctx, project);
                        redraw = true;
                    } else if item_id.name == self.widget_name("Tiles Dock Import Collection") {
                        ctx.ui.open_file_requester(
                            TheId::named(&self.widget_name("Tiles Dock Import Collection")),
                            "Import Tile Collection".into(),
                            TheFileExtension::new(
                                "Eldiron Tile Collection".into(),
                                vec!["eldiron_tiles".to_string(), "json".to_string()],
                            ),
                        );
                    } else if item_id.name
                        == self.widget_name("Tiles Dock Export Current Collection")
                        && let TileTabKind::Collection(collection_id) =
                            self.current_tab_kind(project)
                    {
                        ctx.ui.save_file_requester(
                            TheId::named_with_id(
                                &self.widget_name("Tiles Dock Export Current Collection"),
                                collection_id,
                            ),
                            "Export Tile Collection".into(),
                            TheFileExtension::new(
                                "Eldiron Tile Collection".into(),
                                vec!["eldiron_tiles".to_string()],
                            ),
                        );
                    } else if item_id.name == self.widget_name("Tiles Dock Add To Collection") {
                        if let Some(source) = self.curr_source {
                            project.add_source_to_collection(&item_id.uuid, source);
                            let target_tab = self
                                .tab_specs(project)
                                .iter()
                                .position(|spec| spec.kind == TileTabKind::Collection(item_id.uuid))
                                .unwrap_or(self.active_tab);
                            let span = self.source_span(project, source);
                            let pos = self.find_open_cell_for_span(project, target_tab, span);
                            project.set_collection_tile_board_position(&item_id.uuid, source, pos);
                            self.sync_tabs(ui, ctx, project);
                            self.sync_collection_menu(ui, project);
                            self.sync_sidebar(ctx, project);
                            self.render_views(ui, ctx, project);
                            redraw = true;
                        }
                    } else if item_id.name
                        == self.widget_name("Tiles Dock Remove From Current Collection")
                    {
                        if let Some(source) = self.curr_source
                            && let TileTabKind::Collection(collection_id) =
                                self.current_tab_kind(project)
                            && let Some(collection) =
                                project.tile_collections.get_mut(&collection_id)
                        {
                            collection
                                .entries
                                .retain(|entry| !entry.matches_source(source));
                            match source {
                                TileSource::SingleTile(id) => {
                                    collection.tile_board_tiles.shift_remove(&id);
                                }
                            }
                            self.sync_collection_menu(ui, project);
                            self.sync_sidebar(ctx, project);
                            self.render_views(ui, ctx, project);
                            redraw = true;
                        }
                    } else if item_id.name
                        == self.widget_name("Tiles Dock Delete Current Collection")
                        && let TileTabKind::Collection(collection_id) =
                            self.current_tab_kind(project)
                    {
                        project.tile_collections.shift_remove(&collection_id);
                        self.active_tab = 0;
                        self.sync_tabs(ui, ctx, project);
                        self.sync_collection_menu(ui, project);
                        self.sync_sidebar(ctx, project);
                        self.render_views(ui, ctx, project);
                        redraw = true;
                    }
                } else if widget_id.name == self.widget_name("Tiles Dock Apply Tile") {
                    if item_id.name == self.widget_name("Tiles Dock Apply Tile Repeat") {
                        self.apply_tile_mode = 1;
                        let mut undo_atom: Option<ProjectUndoAtom> = None;
                        let mut needs_scene_redraw = false;
                        if let Some(map) = project.get_map_mut(&server_ctx.shared) {
                            let prev = map.clone();
                            let mut changed = false;
                            for sector_id in map.selected_sectors.clone() {
                                if let Some(sector) = map.find_sector_mut(sector_id)
                                    && sector.properties.get_int_default("tile_mode", 1) != 1
                                {
                                    sector.properties.set("tile_mode", Value::Int(1));
                                    changed = true;
                                }
                            }
                            let selected_geometry_faces = map.selected_geometry_faces.clone();
                            if selected_geometry_faces.is_empty() {
                                for object_id in map.selected_geometry_objects.clone() {
                                    if let Some(object) = map
                                        .geometry_objects
                                        .iter_mut()
                                        .find(|object| object.id == object_id)
                                    {
                                        for face in &mut object.faces {
                                            if !face.auto_uv {
                                                face.auto_uv = true;
                                                changed = true;
                                            }
                                        }
                                    }
                                }
                            } else {
                                for (object_id, face_index) in selected_geometry_faces {
                                    if let Some(object) = map
                                        .geometry_objects
                                        .iter_mut()
                                        .find(|object| object.id == object_id)
                                        && let Some(face) = object.faces.get_mut(face_index)
                                        && !face.auto_uv
                                    {
                                        face.auto_uv = true;
                                        changed = true;
                                    }
                                }
                            }
                            if changed {
                                map.update_surfaces();
                                undo_atom = Some(ProjectUndoAtom::MapEdit(
                                    server_ctx.shared.pc,
                                    Box::new(prev),
                                    Box::new(map.clone()),
                                ));
                                needs_scene_redraw = true;
                            }
                        }
                        if needs_scene_redraw && let Some(undo_atom) = &undo_atom {
                            crate::utils::editor_scene_apply_map_edit_atom(
                                project, server_ctx, undo_atom,
                            );
                        }
                        if let Some(undo_atom) = undo_atom {
                            server_ctx.history.write().add_undo(undo_atom, ctx);
                            ctx.ui.send(TheEvent::Custom(
                                TheId::named("Update Minimap"),
                                TheValue::Empty,
                            ));
                        }
                        ctx.ui.send(TheEvent::SetStatusText(
                            widget_id.clone(),
                            "Apply tile with repeating UVs.".to_string(),
                        ));
                    } else if item_id.name == self.widget_name("Tiles Dock Apply Tile Scale") {
                        self.apply_tile_mode = 0;
                        let mut undo_atom: Option<ProjectUndoAtom> = None;
                        let mut needs_scene_redraw = false;
                        if let Some(map) = project.get_map_mut(&server_ctx.shared) {
                            let prev = map.clone();
                            let mut changed = false;
                            for sector_id in map.selected_sectors.clone() {
                                if let Some(sector) = map.find_sector_mut(sector_id)
                                    && sector.properties.get_int_default("tile_mode", 1) != 0
                                {
                                    sector.properties.set("tile_mode", Value::Int(0));
                                    changed = true;
                                }
                            }
                            let selected_geometry_faces = map.selected_geometry_faces.clone();
                            if selected_geometry_faces.is_empty() {
                                for object_id in map.selected_geometry_objects.clone() {
                                    if let Some(object) = map
                                        .geometry_objects
                                        .iter_mut()
                                        .find(|object| object.id == object_id)
                                    {
                                        for face in &mut object.faces {
                                            if face.auto_uv {
                                                face.auto_uv = false;
                                                changed = true;
                                            }
                                        }
                                    }
                                }
                            } else {
                                for (object_id, face_index) in selected_geometry_faces {
                                    if let Some(object) = map
                                        .geometry_objects
                                        .iter_mut()
                                        .find(|object| object.id == object_id)
                                        && let Some(face) = object.faces.get_mut(face_index)
                                        && face.auto_uv
                                    {
                                        face.auto_uv = false;
                                        changed = true;
                                    }
                                }
                            }
                            if changed {
                                map.update_surfaces();
                                undo_atom = Some(ProjectUndoAtom::MapEdit(
                                    server_ctx.shared.pc,
                                    Box::new(prev),
                                    Box::new(map.clone()),
                                ));
                                needs_scene_redraw = true;
                            }
                        }
                        if needs_scene_redraw && let Some(undo_atom) = &undo_atom {
                            crate::utils::editor_scene_apply_map_edit_atom(
                                project, server_ctx, undo_atom,
                            );
                        }
                        if let Some(undo_atom) = undo_atom {
                            server_ctx.history.write().add_undo(undo_atom, ctx);
                            ctx.ui.send(TheEvent::Custom(
                                TheId::named("Update Minimap"),
                                TheValue::Empty,
                            ));
                        }
                        ctx.ui.send(TheEvent::SetStatusText(
                            widget_id.clone(),
                            "Apply tile scaled to fit the sector surface.".to_string(),
                        ));
                    }
                }
            }
            TheEvent::FileRequesterResult(id, paths) => {
                if id.name == self.widget_name("Tiles Dock Import Collection") {
                    let mut last_collection_id = None;
                    for path in paths {
                        match import_tile_collection_package(project, path) {
                            Ok(collection_id) => {
                                last_collection_id = Some(collection_id);
                            }
                            Err(err) => {
                                ctx.ui.send(TheEvent::SetStatusText(
                                    id.clone(),
                                    format!("Collection import failed: {err}"),
                                ));
                            }
                        }
                    }
                    if let Some(collection_id) = last_collection_id {
                        self.active_tab = self
                            .tab_specs(project)
                            .iter()
                            .position(|spec| spec.kind == TileTabKind::Collection(collection_id))
                            .unwrap_or(0);
                        self.sync_tabs(ui, ctx, project);
                        self.sync_collection_menu(ui, project);
                        self.sync_sidebar(ctx, project);
                        self.render_views(ui, ctx, project);
                        redraw = true;
                    }
                } else if id.name == self.widget_name("Tiles Dock Export Current Collection")
                    && let Some(path) = paths.first()
                {
                    match export_tile_collection_package(project, id.uuid, path) {
                        Ok(saved_path) => {
                            ctx.ui.send(TheEvent::SetStatusText(
                                id.clone(),
                                format!("Collection exported to {}", saved_path.to_string_lossy()),
                            ));
                        }
                        Err(err) => {
                            ctx.ui.send(TheEvent::SetStatusText(
                                id.clone(),
                                format!("Collection export failed: {err}"),
                            ));
                        }
                    }
                }
            }
            TheEvent::StateChanged(id, TheWidgetState::Clicked) => {
                if id.name.starts_with("Blend #") {
                    if let Ok(index) = id.name.strip_prefix("Blend #").unwrap().parse::<usize>() {
                        if let Some(old_icon) =
                            ui.get_icon_view(&format!("Blend #{}", self.blend_index))
                        {
                            old_icon.set_border_color(None);
                        }
                        if let Some(old_icon) = ui.get_icon_view(&format!("Blend #{}", index)) {
                            old_icon.set_border_color(Some(WHITE));
                        }
                        self.blend_index = index;
                        server_ctx.shared.rect_blend_preset = VertexBlendPreset::from_index(index)
                            .unwrap_or(VertexBlendPreset::Solid);
                    }
                } else if id.name == self.widget_name("Tiles Dock Copy ID") {
                    if let Some(id) = self.current_copy_id() {
                        ctx.ui.send(TheEvent::SetClipboard(
                            TheValue::Text(format!("\"{id}\"")),
                            None,
                        ));
                    }
                } else if id.name == self.widget_name("Tiles Dock Add") {
                    ctx.ui.send(TheEvent::Custom(
                        TheId::named("Make Procedural Tile"),
                        TheValue::Empty,
                    ));
                } else if id.name == self.widget_name("Tiles Dock Apply Tile") {
                    if let Some(map) = project.get_map(&server_ctx.shared) {
                        server_ctx.shared.curr_map_tool_type =
                            crate::actions::current_selection_tool_type(map);
                    }

                    let selected_source =
                        crate::utils::get_surface_apply_source(project, server_ctx);
                    if let Some(selected_source) = selected_source {
                        let selected_material_source = match &selected_source {
                            crate::utils::SurfaceApplySource::Direct(source) => {
                                Some(source.clone())
                            }
                        };
                        let mut applied_to_action = false;
                        let mut undo_atom: Option<ProjectUndoAtom> = None;
                        let mut needs_scene_redraw = false;

                        if let Some(map) = project.get_map(&server_ctx.shared) {
                            server_ctx.shared.curr_map_tool_type =
                                crate::actions::current_selection_tool_type(map);
                        }

                        let before = project.get_map(&server_ctx.shared).cloned();
                        if crate::block_props::apply_surface_source_to_selected_prefab_instances(
                            project,
                            server_ctx,
                            &selected_source,
                            server_ctx.shared.selected_hud_icon_index,
                        ) {
                            if let (Some(before), Some(after)) =
                                (before, project.get_map(&server_ctx.shared).cloned())
                            {
                                undo_atom = Some(ProjectUndoAtom::MapEdit(
                                    server_ctx.shared.pc,
                                    Box::new(before),
                                    Box::new(after),
                                ));
                                needs_scene_redraw = true;
                                applied_to_action = true;
                            }
                        }

                        let applied_to_action_slot = if !applied_to_action
                            && server_ctx.shared.get_map_context() == MapContext::Region
                        {
                            if let Some(map) = project.get_map(&server_ctx.shared)
                                && let Some(action_id) = server_ctx.shared.curr_action_id
                                && let Some(source) = selected_material_source.clone()
                            {
                                server_ctx.actions.write()
                                    .get_action_by_id_mut(action_id)
                                    .is_some_and(|action| {
                                        action.hud_material_slots(map, server_ctx).is_some_and(
                                            |slots| {
                                                let selected_index =
                                                    server_ctx.shared.selected_hud_icon_index;
                                                let slot_index = if selected_index >= 0
                                                    && (selected_index as usize) < slots.len()
                                                {
                                                    selected_index
                                                } else if slots.len() == 1 {
                                                    0
                                                } else {
                                                    -1
                                                };
                                                slot_index >= 0
                                                    && action.set_hud_material_source(
                                                        map, server_ctx, slot_index, source,
                                                    )
                                            },
                                        )
                                    })
                            } else {
                                false
                            }
                        } else {
                            false
                        };
                        if applied_to_action_slot {
                            ctx.ui.send(TheEvent::Custom(
                                TheId::named("Refresh Action Parameters"),
                                TheValue::Empty,
                            ));
                            applied_to_action = true;
                        }

                        if !applied_to_action && let Some(map) = project.get_map_mut(&server_ctx.shared) {
                            let prev = map.clone();
                            if crate::actions::apply_named_geometry_hud_surface_source_to_selection(
                                map,
                                server_ctx.shared.selected_hud_icon_index,
                                Some(&selected_source),
                                Some(self.apply_tile_mode),
                            ) {
                                undo_atom = Some(ProjectUndoAtom::MapEdit(
                                    server_ctx.shared.pc,
                                    Box::new(prev),
                                    Box::new(map.clone()),
                                ));
                                needs_scene_redraw = true;
                                applied_to_action = true;
                            }
                        }

                        if !applied_to_action {
                            if let Some(map) = project.get_map_mut(&server_ctx.shared) {
                                let mut changed = false;
                                let prev = map.clone();

                                let selected_geometry_faces = map.selected_geometry_faces.clone();
                                if selected_geometry_faces.is_empty() {
                                    for object_id in map.selected_geometry_objects.clone() {
                                        changed |=
                                            crate::utils::apply_surface_source_to_geometry_object(
                                                map,
                                                object_id,
                                                &selected_source,
                                                Some(self.apply_tile_mode),
                                            );
                                    }
                                } else {
                                    for (object_id, face_index) in selected_geometry_faces {
                                        changed |=
                                            crate::utils::apply_surface_source_to_geometry_face(
                                                map,
                                                object_id,
                                                face_index,
                                                &selected_source,
                                                Some(self.apply_tile_mode),
                                            );
                                    }
                                }

                                for sector_id in map.selected_sectors.clone() {
                                    let mut source_key = "source";
                                    if server_ctx.shared.pc.is_screen()
                                        && server_ctx.shared.selected_hud_icon_index == 1
                                    {
                                        source_key = "ceiling_source";
                                    }
                                    changed |= crate::utils::apply_surface_source_to_sector(
                                        map,
                                        sector_id,
                                        source_key,
                                        &selected_source,
                                        Some(self.apply_tile_mode),
                                    );
                                }

                                if changed {
                                    map.update_surfaces();
                                    undo_atom = Some(ProjectUndoAtom::MapEdit(
                                        server_ctx.shared.pc,
                                        Box::new(prev),
                                        Box::new(map.clone()),
                                    ));
                                    needs_scene_redraw = true;
                                }
                            }
                        }

                        if needs_scene_redraw && let Some(undo_atom) = &undo_atom {
                            crate::utils::editor_scene_apply_map_edit_atom(
                                project, server_ctx, undo_atom,
                            );
                        }

                        if let Some(undo_atom) = undo_atom {
                            server_ctx.history.write().add_undo(undo_atom, ctx);
                            ctx.ui.send(TheEvent::Custom(
                                TheId::named("Update Minimap"),
                                TheValue::Empty,
                            ));
                        }
                    }
                } else if id.name == self.widget_name("Tiles Dock Clear Tile") {
                    if let Some(map) = project.get_map(&server_ctx.shared) {
                        server_ctx.shared.curr_map_tool_type =
                            crate::actions::current_selection_tool_type(map);
                    }

                    let mut cleared_action_slot = false;
                    let mut undo_atom: Option<ProjectUndoAtom> = None;
                    let mut needs_scene_redraw = false;

                    if let Some(map) = project.get_map(&server_ctx.shared) {
                        server_ctx.shared.curr_map_tool_type =
                            crate::actions::current_selection_tool_type(map);
                    }

                    let before = project.get_map(&server_ctx.shared).cloned();
                    if crate::block_props::clear_material_slot_on_selected_prefab_instances(
                        project,
                        server_ctx,
                        server_ctx.shared.selected_hud_icon_index,
                    ) {
                        if let (Some(before), Some(after)) =
                            (before, project.get_map(&server_ctx.shared).cloned())
                        {
                            undo_atom = Some(ProjectUndoAtom::MapEdit(
                                server_ctx.shared.pc,
                                Box::new(before),
                                Box::new(after),
                            ));
                            needs_scene_redraw = true;
                            cleared_action_slot = true;
                        }
                    }

                    if !cleared_action_slot && let Some(map) = project.get_map_mut(&server_ctx.shared) {
                        let prev = map.clone();
                        if crate::actions::apply_named_geometry_hud_material_to_selection(
                            map,
                            server_ctx.shared.selected_hud_icon_index,
                            None,
                        ) {
                            undo_atom = Some(ProjectUndoAtom::MapEdit(
                                server_ctx.shared.pc,
                                Box::new(prev),
                                Box::new(map.clone()),
                            ));
                            needs_scene_redraw = true;
                            cleared_action_slot = true;
                        }
                    }

                    let cleared_action_material_slot = if !cleared_action_slot
                        && server_ctx.shared.get_map_context() == MapContext::Region
                    {
                        if let Some(map) = project.get_map(&server_ctx.shared)
                            && let Some(action_id) = server_ctx.shared.curr_action_id
                        {
                            server_ctx.actions.write()
                                .get_action_by_id_mut(action_id)
                                .is_some_and(|action| {
                                    action.hud_material_slots(map, server_ctx).is_some_and(
                                        |slots| {
                                            let selected_index = server_ctx.shared.selected_hud_icon_index;
                                            let slot_index = if selected_index >= 0
                                                && (selected_index as usize) < slots.len()
                                            {
                                                selected_index
                                            } else if slots.len() == 1 {
                                                0
                                            } else {
                                                -1
                                            };
                                            slot_index >= 0
                                                && action.clear_hud_material_slot(
                                                    map, server_ctx, slot_index,
                                                )
                                        },
                                    )
                                })
                        } else {
                            false
                        }
                    } else {
                        false
                    };
                    if cleared_action_material_slot {
                        ctx.ui.send(TheEvent::Custom(
                            TheId::named("Refresh Action Parameters"),
                            TheValue::Empty,
                        ));
                        cleared_action_slot = true;
                    }

                    if !cleared_action_slot {
                        if let Some(map) = project.get_map_mut(&server_ctx.shared) {
                            let mut changed = false;
                            let prev = map.clone();

                            let selected_geometry_faces = map.selected_geometry_faces.clone();
                            if selected_geometry_faces.is_empty() {
                                for object_id in map.selected_geometry_objects.clone() {
                                    changed |=
                                        crate::utils::clear_surface_source_on_geometry_object(
                                            map, object_id,
                                        );
                                }
                            } else {
                                for (object_id, face_index) in selected_geometry_faces {
                                    changed |= crate::utils::clear_surface_source_on_geometry_face(
                                        map, object_id, face_index,
                                    );
                                }
                            }

                            for sector_id in map.selected_sectors.clone() {
                                let mut source = "source";
                                if server_ctx.shared.pc.is_screen()
                                    && server_ctx.shared.selected_hud_icon_index == 1
                                {
                                    source = "ceiling_source";
                                }

                                changed |= crate::utils::clear_surface_source_on_sector(
                                    map, sector_id, source,
                                );
                            }

                            if changed {
                                map.update_surfaces();
                                undo_atom = Some(ProjectUndoAtom::MapEdit(
                                    server_ctx.shared.pc,
                                    Box::new(prev),
                                    Box::new(map.clone()),
                                ));
                                needs_scene_redraw = true;
                            }
                        }
                    }

                    if needs_scene_redraw && let Some(undo_atom) = &undo_atom {
                        crate::utils::editor_scene_apply_map_edit_atom(
                            project, server_ctx, undo_atom,
                        );
                    }

                    if let Some(undo_atom) = undo_atom {
                        server_ctx.history.write().add_undo(undo_atom, ctx);
                        ctx.ui.send(TheEvent::Custom(
                            TheId::named("Update Minimap"),
                            TheValue::Empty,
                        ));
                    }
                }
            }
            TheEvent::Resize => {
                self.render_views(ui, ctx, project);
                redraw = true;
            }
            TheEvent::RenderViewClicked(id, coord) => {
                if let Some(tab) = self.tab_from_view_name(&id.name) {
                    if let Some(source) = self.pick_top_level_source(tab, *coord) {
                        let start_cell = self
                            .source_board_cell(project, tab, source)
                            .unwrap_or(Vec2::zero());
                        self.drag_item = Some(TileDrag {
                            tab,
                            source,
                            start_cell,
                            origin: *coord,
                            drop_cell: None,
                        });
                        self.drag_pan = None;
                    } else {
                        self.drag_pan = Some((tab, *coord, self.tab_offset[tab]));
                        self.drag_item = None;
                    }
                    if let Some(source) = self.pick_source(project, tab, *coord) {
                        self.select_source(project, source, ui, ctx, server_ctx);
                    } else if let Some(cell) = self.coord_to_board_cell(tab, *coord) {
                        self.select_empty_cell(project, tab, cell, server_ctx);
                        ctx.ui.send(TheEvent::Custom(
                            TheId::named("Tilepicker Empty Selected"),
                            TheValue::Empty,
                        ));
                        self.sync_collection_menu(ui, project);
                        ctx.ui.send(TheEvent::Custom(
                            TheId::named("Update Action List"),
                            TheValue::Empty,
                        ));
                    } else {
                        self.clear_selection(server_ctx);
                    }
                    self.render_views(ui, ctx, project);
                    redraw = true;
                }
            }
            TheEvent::RenderViewDragged(id, coord) => {
                if let Some(tab) = self.tab_from_view_name(&id.name) {
                    if let Some(mut drag) = self.drag_item.filter(|drag| drag.tab == tab) {
                        if drag.drop_cell.is_none()
                            && (*coord - drag.origin).magnitude_squared()
                                < TILE_DRAG_THRESHOLD_SQUARED
                        {
                            return false;
                        }
                        self.auto_scroll_drag(ui, tab, &id.name, *coord);
                        drag.drop_cell = self.coord_to_board_cell(tab, *coord);
                        self.drag_item = Some(drag);
                    } else if let Some((drag_tab, origin, start_offset)) = self.drag_pan
                        && drag_tab == tab
                    {
                        let delta = *coord - origin;
                        self.tab_offset[tab] = Vec2::new(
                            (start_offset.x - delta.x).max(0),
                            (start_offset.y - delta.y).max(0),
                        );
                    }
                    self.render_views(ui, ctx, project);
                    redraw = true;
                }
            }
            TheEvent::RenderViewUp(id, _coord) => {
                if let Some(tab) = self.tab_from_view_name(&id.name) {
                    if let Some(drag) = self.drag_item.take()
                        && drag.tab == tab
                        && let Some(cell) = drag.drop_cell
                        && cell != drag.start_cell
                    {
                        let before = project.clone();
                        if self.try_move_with_displacement(
                            project, tab, drag.source, drag.start_cell, cell,
                        ) {
                            let after = project.clone();
                            server_ctx.history.write().add_undo(
                                ProjectUndoAtom::TilePickerEdit(Box::new(before), Box::new(after)),
                                ctx,
                            );
                        }
                    }
                    self.drag_pan = None;
                    self.render_views(ui, ctx, project);
                    redraw = true;
                }
            }
            TheEvent::RenderViewHoverChanged(id, coord) => {
                if let Some(tab) = self.tab_from_view_name(&id.name) {
                    self.tile_hover_source = self.pick_source(project, tab, *coord);
                    self.tile_preview_mode = self.tile_hover_source.is_some();
                    if let Some(source) = self.tile_hover_source {
                        ctx.ui.send(TheEvent::SetStatusText(
                            id.clone(),
                            self.status_text_for_source(project, source),
                        ));
                    }
                    ctx.ui.send(TheEvent::Custom(
                        TheId::named("Soft Update Minimap"),
                        TheValue::Empty,
                    ));
                    self.render_views(ui, ctx, project);
                    redraw = true;
                }
            }
            TheEvent::RenderViewLostHover(id) => {
                if self.tab_from_view_name(&id.name).is_some() {
                    self.drag_pan = None;
                    self.drag_item = None;
                    self.tile_preview_mode = false;
                    self.tile_hover_source = None;
                    ctx.ui.send(TheEvent::Custom(
                        TheId::named("Soft Update Minimap"),
                        TheValue::Empty,
                    ));
                    self.render_views(ui, ctx, project);
                    redraw = true;
                }
            }
            TheEvent::RenderViewScrollBy(id, delta)
            | TheEvent::RenderViewPreciseScrollBy(id, delta) => {
                if let Some(tab) = self.tab_from_view_name(&id.name) {
                    if ui.ctrl || ui.logo {
                        let zoom_delta = (delta.y as f32) * 0.05;
                        self.zoom = (self.zoom + zoom_delta).clamp(1.0, 3.0);
                        ui.set_widget_value(
                            &self.widget_name("Tiles Dock Zoom"),
                            ctx,
                            TheValue::Float(self.zoom),
                        );
                    } else {
                        self.tab_offset[tab].x = (self.tab_offset[tab].x + delta.x).max(0);
                        self.tab_offset[tab].y = (self.tab_offset[tab].y + delta.y).max(0);
                    }
                    self.render_views(ui, ctx, project);
                    if let Some(render_view) = ui.get_render_view(&id.name) {
                        render_view.set_needs_redraw(true);
                    }
                    ctx.ui.invalidate_paint();
                    redraw = true;
                }
            }
            TheEvent::KeyCodeDown(TheValue::KeyCode(key)) => {
                if *key == TheKeyCode::Delete {
                    if self.board_has_active_focus(ctx) && !ui.focus_widget_supports_text_input(ctx)
                    {
                        if let Some(source) = self.curr_source {
                            if self.delete_source(project, source, ui, ctx, server_ctx) {
                                redraw = true;
                            }
                        } else if self.delete_reserved_slot(project, ui, ctx, server_ctx) {
                            redraw = true;
                        }
                    }
                } else if *key == TheKeyCode::Escape && self.board_has_active_focus(ctx) {
                    self.clear_selection(server_ctx);
                    self.sync_collection_menu(ui, project);
                    ctx.ui.send(TheEvent::Custom(
                        TheId::named("Update Action List"),
                        TheValue::Empty,
                    ));
                    self.render_views(ui, ctx, project);
                    redraw = true;
                }
            }
            TheEvent::Custom(id, value) => {
                if id.name == "Reveal Tile Collection" {
                    if let TheValue::Id(collection)=value {
                        self.sync_tabs(ui,ctx,project);
                        if let Some(index)=self.tab_specs(project).iter().position(|tab|tab.kind==TileTabKind::Collection(*collection)) {
                            self.active_tab=index;
                            if let Some(layout)=ui.get_layout(&self.widget_name(TILES_TAB_LAYOUT)) && let Some(tabs)=layout.as_tab_layout(){tabs.set_index(index);}
                            self.sync_collection_menu(ui,project);self.sync_sidebar(ctx,project);self.render_views(ui,ctx,project);redraw=true;
                        }
                    }
                } else if id.name == "Update Tilepicker Textures" {
                    #[cfg(any(not(feature = "native-ui"), test))]
                    self.bitmap_previews.lock().unwrap().clear();
                    // Baking updates pixels, not board layout, selection, filters
                    // or sidebar context. Keep those stable while images arrive.
                    self.render_views(ui, ctx, project);
                    redraw = true;
                } else if id.name == "Update Tilepicker" {
                    #[cfg(any(not(feature = "native-ui"), test))]
                    self.bitmap_previews.lock().unwrap().clear();
                    self.curr_tile = server_ctx.shared.curr_tile_id;
                    self.curr_source = server_ctx.shared.curr_tile_source;
                    if self.curr_source.is_some() {
                        self.selected_empty_cell = None;
                    }
                    self.sync_collection_menu(ui, project);
                    self.sync_sidebar(ctx, project);
                    self.render_views(ui, ctx, project);
                    redraw = true;
                } else if id.name == "Reveal Tilepicker Source" {
                    self.curr_tile = server_ctx.shared.curr_tile_id;
                    self.curr_source = server_ctx.shared.curr_tile_source;
                    if let Some(source) = self.curr_source {
                        self.reveal_source(project, ui, ctx, source);
                        self.sync_collection_menu(ui, project);
                        self.sync_sidebar(ctx, project);
                        redraw = true;
                    }
                } else if id.name == "Soft Update Minimap" {
                    let now = Instant::now();
                    let elapsed = now
                        .saturating_duration_since(self.particle_preview_last_tick)
                        .as_secs_f32();
                    self.particle_preview_last_tick = now;
                    self.particle_preview_time += elapsed.clamp(0.0, 0.25);
                }
            }
            TheEvent::ValueChanged(id, value) => {
                if id.name == self.widget_name("Tiles Dock Filter Edit") {
                    if let TheValue::Text(filter) = value {
                        self.filter = filter.to_lowercase();
                        self.render_views(ui, ctx, project);
                        redraw = true;
                    }
                } else if id.name == self.widget_name("Tiles Dock Filter Role") {
                    if let TheValue::Int(filter) = value {
                        self.filter_role = *filter as u8;
                        self.render_views(ui, ctx, project);
                        redraw = true;
                    }
                } else if id.name == self.widget_name("Tiles Dock Zoom")
                    && let TheValue::Float(zoom) = value
                {
                    self.zoom = *zoom;
                    self.render_views(ui, ctx, project);
                    redraw = true;
                }
            }
            _ => {}
        }
        redraw
    }

    #[cfg(feature = "native-ui")]
    fn native_minimap_source(
        &self,
        size: Vec2<i32>,
        project: &Project,
        server_ctx: &CreatorContext,
        sources: &mut crate::minimap::native::Sources,
    ) -> Option<
        std::sync::Arc<dyn theframework::theui::thewidget::therenderview::RenderViewPaintSource>,
    > {
        let TileSource::SingleTile(id) = self.tile_hover_source?;
        if let Some(emitter) = project
            .tiles
            .get(&id)
            .and_then(|tile| tile.particle_emitter.as_ref())
        {
            return Some(sources.particles(size, emitter, self.particle_preview_time(), true));
        }
        Some(sources.sprite(size, self.preview_texture(project, server_ctx, id)))
    }

    #[cfg(any(not(feature = "native-ui"), test))]
    fn draw_minimap(
        &self,
        buffer: &mut TheRGBABuffer,
        project: &Project,
        ctx: &mut TheContext,
        server_ctx: &CreatorContext,
    ) -> bool {
        let Some(source) = self.tile_hover_source else {
            return false;
        };

        self.draw_source_preview(buffer, project, ctx, server_ctx, source);
        true
    }

    fn supports_minimap_animation(&self) -> bool {
        // With no tile preview, the minimap is the stopped map's cached image.
        // Rebuilding it on every animation tick needlessly invalidates the root.
        self.tile_hover_source.is_some()
    }
}

impl TilesDock {
    #[cfg(test)]
    pub(crate) fn native_minimap_fixture(id: Uuid) -> Self {
        let mut dock = Self::new();
        dock.tile_hover_source = Some(TileSource::SingleTile(id));
        dock
    }

    pub(crate) fn new_prefab() -> Self {
        let mut dock = <Self as Dock>::new();
        dock.widget_prefix = PREFAB_TILES_PREFIX;
        dock
    }

    fn widget_name(&self, base: &str) -> String {
        format!("{}{}", self.widget_prefix, base)
    }

    /// Returns true for picker events which can edit the map currently being
    /// authored. `handle_event` returns whether the view needs redrawing, not
    /// whether an event was consumed, so an embedded editor must not use that
    /// return value to decide whether its backing asset needs to be synced.
    pub(crate) fn edits_map_for_event(&self, event: &TheEvent) -> bool {
        match event {
            TheEvent::StateChanged(id, TheWidgetState::Clicked) => {
                id.name == self.widget_name("Tiles Dock Apply Tile")
                    || id.name == self.widget_name("Tiles Dock Clear Tile")
            }
            TheEvent::ContextMenuSelected(widget_id, item_id)
                if widget_id.name == self.widget_name("Tiles Dock Apply Tile") =>
            {
                item_id.name == self.widget_name("Tiles Dock Apply Tile Repeat")
                    || item_id.name == self.widget_name("Tiles Dock Apply Tile Scale")
            }
            _ => false,
        }
    }

    fn tab_layout_name(&self) -> String {
        self.widget_name(TILES_TAB_LAYOUT)
    }

    fn view_name(&self, tab: usize) -> String {
        format!("{}{TILE_VIEW_PREFIX}{tab}", self.widget_prefix)
    }

    fn particle_preview_time(&self) -> f32 {
        const PREVIEW_FPS: f32 = 15.0;
        (self.particle_preview_time * PREVIEW_FPS).floor() / PREVIEW_FPS
    }

    fn activate_edit_tile_meta_action(server_ctx: &mut CreatorContext) {
        if server_ctx.shared.curr_tile_id.is_none() {
            return;
        }

        if let Some(action) = server_ctx.actions.read()
            .get_action_by_command_id("tile.edit_metadata")
        {
            server_ctx.shared.curr_action_id = Some(action.id().uuid);
        }
    }

    fn sync_sidebar(&self, ctx: &mut TheContext, project: &Project) {
        if let TileTabKind::Collection(id) = self.current_tab_kind(project) {
            ctx.ui.send(TheEvent::Custom(
                TheId::named("Show Collection Settings"),
                TheValue::Id(id),
            ));
        } else {
            ctx.ui.send(TheEvent::Custom(
                TheId::named("Hide Collection Settings"),
                TheValue::Empty,
            ));
        }
    }

    fn tab_specs(&self, project: &Project) -> Vec<TileTabSpec> {
        let mut specs = vec![TileTabSpec {
            kind: TileTabKind::Project,
        }];
        for id in project.tile_collections.keys() {
            specs.push(TileTabSpec {
                kind: TileTabKind::Collection(*id),
            });
        }
        specs.push(TileTabSpec {
            kind: TileTabKind::Materials,
        });
        specs
    }

    fn current_tab_kind(&self, project: &Project) -> TileTabKind {
        self.tab_specs(project)
            .get(self.active_tab)
            .map(|tab| tab.kind)
            .unwrap_or(TileTabKind::Project)
    }

    fn ensure_tab_state(&mut self, count: usize) {
        if self.tab_offset.len() < count {
            self.tab_offset.resize(count, Vec2::zero());
        } else if self.tab_offset.len() > count {
            self.tab_offset.truncate(count);
        }
        if self.placements.len() < count {
            self.placements.resize_with(count, Vec::new);
        } else if self.placements.len() > count {
            self.placements.truncate(count);
        }
        if count == 0 {
            self.active_tab = 0;
        } else {
            self.active_tab = self.active_tab.min(count - 1);
        }
    }

    fn sync_tabs(&mut self, ui: &mut TheUI, ctx: &mut TheContext, project: &Project) {
        let specs = self.tab_specs(project);
        let names: Vec<String> = specs.iter().map(|spec| spec.name(project)).collect();
        self.ensure_tab_state(specs.len());
        if self.tab_names == names {
            if let Some(layout) = ui.canvas.get_layout(Some(&self.tab_layout_name()), None)
                && let Some(tab_layout) = layout.as_tab_layout()
            {
                tab_layout.set_index(self.active_tab.min(specs.len().saturating_sub(1)));
            }
            return;
        }
        self.tab_names = names.clone();
        if let Some(layout) = ui.canvas.get_layout(Some(&self.tab_layout_name()), None)
            && let Some(tab_layout) = layout.as_tab_layout()
        {
            tab_layout.clear();
            for (index, name) in names.iter().enumerate() {
                let mut tab_canvas = TheCanvas::new();
                let render_view = TheRenderView::new(TheId::named(&self.view_name(index)));
                tab_canvas.set_widget(render_view);
                tab_layout.add_canvas(name.clone(), tab_canvas);
            }
            tab_layout.set_index(self.active_tab.min(specs.len().saturating_sub(1)));
        }
        ctx.ui.invalidate_layout();
        ctx.ui.invalidate_paint();
    }

    fn sync_collection_menu(&mut self, ui: &mut TheUI, project: &Project) {
        let mut items = vec![TheContextMenuItem::new(
            "New Collection".to_string(),
            TheId::named(&self.widget_name("Tiles Dock New Collection")),
        )];
        items.push(TheContextMenuItem::new(
            "Import Collection...".to_string(),
            TheId::named(&self.widget_name("Tiles Dock Import Collection")),
        ));

        if let Some(source) = self.curr_source {
            if let TileSource::SingleTile(id)=source && project.tiles.get(&id).is_some_and(|t|t.isometric.as_ref().is_some_and(|s|s.bitmap)) {
                items.push(TheContextMenuItem::new(fl!("tileset_iso_settings"),TheId::named_with_id("Edit Iso Sprite",id)));
            }

            for collection in project.tile_collections.values() {
                items.push(TheContextMenuItem::new(
                    format!("Add To {}", collection.name),
                    TheId::named_with_id(
                        &self.widget_name("Tiles Dock Add To Collection"),
                        collection.id,
                    ),
                ));
            }

            if let TileTabKind::Collection(collection_id) = self.current_tab_kind(project)
                && project.collection_contains_source(&collection_id, source)
            {
                items.push(TheContextMenuItem::new(
                    "Remove From Current".to_string(),
                    TheId::named(&self.widget_name("Tiles Dock Remove From Current Collection")),
                ));
            }
        }

        if matches!(self.current_tab_kind(project), TileTabKind::Collection(_)) {
            items.push(TheContextMenuItem::new(
                "Export Current...".to_string(),
                TheId::named(&self.widget_name("Tiles Dock Export Current Collection")),
            ));
            items.push(TheContextMenuItem::new(
                "Delete Current Collection".to_string(),
                TheId::named(&self.widget_name("Tiles Dock Delete Current Collection")),
            ));
        }

        if let Some(widget) = ui.get_widget(&self.widget_name("Tiles Dock Collections")) {
            widget.set_context_menu(Some(TheContextMenu {
                items,
                ..Default::default()
            }));
        }
    }

    fn set_active_tab_ui(
        &mut self,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        project: &Project,
        tab: usize,
    ) {
        self.active_tab = tab;
        self.sync_tabs(ui, ctx, project);
        if let Some(layout) = ui.canvas.get_layout(Some(&self.tab_layout_name()), None)
            && let Some(tab_layout) = layout.as_tab_layout()
        {
            tab_layout.set_index(tab);
        }
    }

    fn reveal_source(
        &mut self,
        project: &Project,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        source: TileSource,
    ) {
        self.set_active_tab_ui(ui, ctx, project, 0);
        if let Some(cell) = self.source_board_cell(project, self.active_tab, source) {
            self.scroll_cell_into_view(ui, self.active_tab, cell, Vec2::new(1, 1));
        }
        self.render_views(ui, ctx, project);
    }

    fn create_collection(
        &mut self,
        project: &mut Project,
        ui: &mut TheUI,
        ctx: &mut TheContext,
    ) -> Uuid {
        let index = project.tile_collections.len() + 1;
        let collection = TileCollectionAsset::new(format!("Collection {}", index));
        let collection_id = collection.id;
        project.add_tile_collection(collection);
        let specs = self.tab_specs(project);
        self.active_tab = specs
            .iter()
            .position(|spec| spec.kind == TileTabKind::Collection(collection_id))
            .unwrap_or(0);
        self.sync_tabs(ui, ctx, project);
        collection_id
    }

    fn source_span(&self, _project: &Project, _source: TileSource) -> Vec2<i32> {
        Vec2::new(1, 1)
    }

    fn clear_selection(&mut self, server_ctx: &mut CreatorContext) {
        self.curr_source = None;
        self.curr_tile = None;
        self.tile_hover_source = None;
        self.tile_preview_mode = false;
        self.selected_empty_cell = None;
        server_ctx.shared.curr_tile_source = None;
        server_ctx.shared.curr_tile_board_cell = None;
        server_ctx.shared.curr_tile_id = None;
    }

    fn scroll_cell_into_view(
        &mut self,
        ui: &mut TheUI,
        tab: usize,
        cell_pos: Vec2<i32>,
        cell_span: Vec2<i32>,
    ) {
        let Some(render_view) = ui.get_render_view(&self.view_name(tab)) else {
            return;
        };
        let dim = *render_view.dim();
        let cell = ((TILE_CELL_BASE as f32) * self.zoom) as i32;
        let cell = cell.max(TILE_CELL_BASE);
        let margin = cell / 2;
        let x0 = cell_pos.x * cell;
        let y0 = cell_pos.y * cell;
        let x1 = x0 + cell_span.x.max(1) * cell;
        let y1 = y0 + cell_span.y.max(1) * cell;
        let view_w = dim.width.max(cell);
        let view_h = dim.height.max(cell);

        if x0 - margin < self.tab_offset[tab].x {
            self.tab_offset[tab].x = (x0 - margin).max(0);
        } else if x1 + margin > self.tab_offset[tab].x + view_w {
            self.tab_offset[tab].x = (x1 + margin - view_w).max(0);
        }
        if y0 - margin < self.tab_offset[tab].y {
            self.tab_offset[tab].y = (y0 - margin).max(0);
        } else if y1 + margin > self.tab_offset[tab].y + view_h {
            self.tab_offset[tab].y = (y1 + margin - view_h).max(0);
        }
    }

    fn auto_scroll_drag(&mut self, ui: &mut TheUI, tab: usize, view_name: &str, coord: Vec2<i32>) {
        let Some(render_view) = ui.get_render_view(view_name) else {
            return;
        };
        let dim = *render_view.dim();
        let margin = 36;
        let step = 28;

        if coord.x < margin {
            self.tab_offset[tab].x = (self.tab_offset[tab].x - step).max(0);
        } else if coord.x > dim.width - margin {
            self.tab_offset[tab].x += step;
        }
        if coord.y < margin {
            self.tab_offset[tab].y = (self.tab_offset[tab].y - step).max(0);
        } else if coord.y > dim.height - margin {
            self.tab_offset[tab].y += step;
        }
    }

    fn board_has_active_focus(&self, ctx: &TheContext) -> bool {
        ctx.ui
            .focus
            .as_ref()
            .is_some_and(|id| self.tab_from_view_name(&id.name).is_some())
            || ctx
                .ui
                .hover
                .as_ref()
                .is_some_and(|id| self.tab_from_view_name(&id.name).is_some())
    }

    fn delete_source(
        &mut self,
        project: &mut Project,
        source: TileSource,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        server_ctx: &mut CreatorContext,
    ) -> bool {
        let TileSource::SingleTile(tile_id) = source;
        if shared::ruleset_materials::definition(&project.config, tile_id).is_some()
            || shared::rulesets::bundled_tile_ids_for_project(&project.config)
                .is_ok_and(|ids| ids.contains(&tile_id))
        {
            ctx.ui.send(TheEvent::SetStatusText(
                TheId::empty(),
                "This tile belongs to the shared ruleset.".into(),
            ));
            return false;
        }
        if project.procedural_materials.contains_key(&tile_id) {
            let used = project.regions.iter().map(|r| &r.iso_paint)
                .chain(project.block_prop_paint.values()).any(|paint| paint.chunks.values().any(|chunk|
                    chunk.strokes.iter().any(|stroke| stroke.source == Some(tile_id))
                    || chunk.stamps.iter().any(|stamp| stamp.source == Some(tile_id))))
                || shared::ruleset_materials::is_library_tile(&project.config, &tile_id)
                || project
                    .isometric_bakes
                    .values()
                    .any(|b| b.recipe == tile_id)
                || project
                    .procedural_appearances
                    .values()
                    .any(|s| s.contains(&tile_id.to_string()));
            if used {
                ctx.ui.send(TheEvent::SetStatusText(TheId::empty(),fl!("paint_picker_in_use")));
                return false;
            }
        }
        let before = project.clone();
        let deleted_reserved_slot = self
            .board_position_for_tab(project, self.active_tab, source)
            .map(|pos| (self.active_tab, pos));
        match source {
            TileSource::SingleTile(tile_id) => {
                if let Some(pos) = project.tile_board_tiles.get(&tile_id).copied() {
                    project.reserve_tile_board_empty_slot(pos);
                }
                for collection in project.tile_collections.values_mut() {
                    if let Some(pos) = collection.tile_board_tiles.get(&tile_id).copied()
                        && !collection.tile_board_empty_slots.contains(&pos)
                    {
                        collection.tile_board_empty_slots.push(pos);
                    }
                }
                project.remove_source_from_collections(TileSource::SingleTile(tile_id));
                project.tile_board_tiles.shift_remove(&tile_id);
                project.remove_tile(&tile_id);
            }
        }

        self.clear_selection(server_ctx);
        self.selected_empty_cell = deleted_reserved_slot;
        self.tile_hover_source = None;
        self.tile_preview_mode = false;
        let after = project.clone();
        server_ctx.history.write().add_undo(
            ProjectUndoAtom::TilePickerEdit(Box::new(before), Box::new(after)),
            ctx,
        );
        ctx.ui.send(TheEvent::Custom(
            TheId::named("Update Tilepicker"),
            TheValue::Empty,
        ));
        self.render_views(ui, ctx, project);
        true
    }

    fn delete_reserved_slot(
        &mut self,
        project: &mut Project,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        server_ctx: &mut CreatorContext,
    ) -> bool {
        let Some((tab, pos)) = self.selected_empty_cell else {
            return false;
        };
        if !self.is_reserved_slot(project, tab, pos) {
            return false;
        }

        let before = project.clone();
        self.clear_reserved_slot_for_tab(project, tab, pos);
        self.clear_selection(server_ctx);
        self.tile_hover_source = None;
        self.tile_preview_mode = false;
        let after = project.clone();
        server_ctx.history.write().add_undo(
            ProjectUndoAtom::TilePickerEdit(Box::new(before), Box::new(after)),
            ctx,
        );
        ctx.ui.send(TheEvent::Custom(
            TheId::named("Update Tilepicker"),
            TheValue::Empty,
        ));
        self.render_views(ui, ctx, project);
        true
    }

    fn find_open_cell_for_span(&self, project: &Project, tab: usize, span: Vec2<i32>) -> Vec2<i32> {
        let board_cols = project
            .tile_board_cols
            .max(TILE_BOARD_COLS + TILE_BOARD_EXTRA_COLS);
        let pack_cols = (board_cols - TILE_BOARD_EXTRA_COLS).max(1);
        let cell = ((TILE_CELL_BASE as f32) * self.zoom).max(TILE_CELL_BASE as f32) as i32;
        let start = Vec2::new(
            (self.tab_offset[tab].x / cell).max(0),
            (self.tab_offset[tab].y / cell).max(0),
        );
        let mut occupied: FxHashSet<(i32, i32)> = FxHashSet::default();

        for placement in &self.placements[tab] {
            let cell_x = ((placement.rect.x + self.tab_offset[tab].x) / cell).max(0);
            let cell_y = ((placement.rect.y + self.tab_offset[tab].y) / cell).max(0);
            let span_x = (placement.rect.z / cell).max(1);
            let span_y = (placement.rect.w / cell).max(1);
            for dy in 0..span_y {
                for dx in 0..span_x {
                    occupied.insert((cell_x + dx, cell_y + dy));
                }
            }
        }
        for pos in self.empty_slots_for_tab(project, tab) {
            let reserved_x = pos.x.max(0);
            let reserved_y = pos.y.max(0);
            occupied.insert((reserved_x, reserved_y));
        }

        for y in start.y..(project.tile_board_rows.max(8) + 32) {
            for x in start.x.min((pack_cols - span.x).max(0))..=(pack_cols - span.x).max(0) {
                let mut fits = true;
                for dy in 0..span.y.max(1) {
                    for dx in 0..span.x.max(1) {
                        if occupied.contains(&(x + dx, y + dy)) {
                            fits = false;
                            break;
                        }
                    }
                    if !fits {
                        break;
                    }
                }
                if fits {
                    return Vec2::new(x, y);
                }
            }
        }

        start
    }

    fn crop_texture_rgba(
        src: &[u8],
        src_size: (usize, usize),
        crop: (usize, usize, usize, usize),
    ) -> Vec<u8> {
        let (src_w, _src_h) = src_size;
        let (crop_x, crop_y, crop_w, crop_h) = crop;
        let mut out = vec![0; crop_w * crop_h * 4];

        for y in 0..crop_h {
            let src_start = ((crop_y + y) * src_w + crop_x) * 4;
            let src_end = src_start + crop_w * 4;
            let dst_start = y * crop_w * 4;
            out[dst_start..dst_start + crop_w * 4].copy_from_slice(&src[src_start..src_end]);
        }

        out
    }

    #[cfg(any(not(feature = "native-ui"), test))]
    fn clip_rect(
        buffer: &TheRGBABuffer,
        rect: Vec4<i32>,
        inset: i32,
    ) -> Option<(usize, usize, usize, usize)> {
        let x0 = (rect.x + inset).clamp(0, buffer.dim().width);
        let y0 = (rect.y + inset).clamp(0, buffer.dim().height);
        let x1 = (rect.x + rect.z - inset).clamp(0, buffer.dim().width);
        let y1 = (rect.y + rect.w - inset).clamp(0, buffer.dim().height);

        if x1 <= x0 || y1 <= y0 {
            return None;
        }

        Some((
            x0 as usize,
            y0 as usize,
            (x1 - x0) as usize,
            (y1 - y0) as usize,
        ))
    }

    fn render_views(&mut self, ui: &mut TheUI, ctx: &mut TheContext, project: &Project) {
        self.sync_tabs(ui, ctx, project);
        let specs = self.tab_specs(project);
        self.ensure_tab_state(specs.len());
        for tab in 0..specs.len() {
            let Some(render_view) = ui.get_render_view(&self.view_name(tab)) else {
                continue;
            };
            let dim = *render_view.dim();
            if dim.width <= 0 || dim.height <= 0 {
                continue;
            }

            #[cfg(feature = "native-ui")]
            if cfg!(not(test)) || ctx.ui.command_paint {
                let source = self.native_board(project, tab, Vec2::new(dim.width, dim.height));
                render_view.set_paint_source(Some(std::sync::Arc::new(source)));
                continue;
            }

            #[cfg(any(not(feature = "native-ui"), test))]
            {
                *render_view.render_buffer_mut() =
                    TheRGBABuffer::new(TheDim::new(0, 0, dim.width, dim.height));
                let buffer = render_view.render_buffer_mut();
                buffer.fill(BLACK);
                self.placements[tab] = self.draw_tab(buffer, ctx, project, tab);
                render_view.set_needs_redraw(true);
            }
        }
        ctx.ui.invalidate_paint();
    }

    fn layout_tab(&mut self, project: &Project, tab: usize, size: Vec2<i32>) -> TileBoardLayout {
        let cell = ((TILE_CELL_BASE as f32) * self.zoom) as i32;
        let cell = cell.max(TILE_CELL_BASE);
        let width = size.x.max(cell);
        let height = size.y.max(cell);
        let board_cols = project
            .tile_board_cols
            .max(TILE_BOARD_COLS + TILE_BOARD_EXTRA_COLS);
        let pack_cols = (board_cols - TILE_BOARD_EXTRA_COLS).max(1);

        let entries = self.entries_for_tab(project, tab);
        let placements = self.layout_entries(
            &entries,
            pack_cols,
            board_cols,
            cell,
            self.empty_slots_for_tab(project, tab),
        );
        let board_width = board_cols * cell;
        let content_height = placements
            .iter()
            .map(|placement| placement.rect.y + placement.rect.w)
            .max()
            .unwrap_or(cell);
        let board_rows = project
            .tile_board_rows
            .max(((content_height + cell - 1) / cell).max(1) + TILE_BOARD_EXTRA_ROWS);
        let board_height = board_rows * cell;
        self.tab_offset[tab].x = self.tab_offset[tab].x.min((board_width - width).max(0));
        self.tab_offset[tab].y = self.tab_offset[tab].y.min((board_height - height).max(0));

        let offset = self.tab_offset[tab];
        let total_rows = board_rows.max(1);
        let visible_rows = ((height + offset.y) / cell + 2).max(1);
        let mut occupied: FxHashSet<(i32, i32)> = FxHashSet::default();
        for pos in self.empty_slots_for_tab(project, tab) {
            let reserved_x = pos.x.max(0);
            let reserved_y = pos.y.max(0);
            occupied.insert((reserved_x, reserved_y));
        }
        for placement in &placements {
            let cell_x = placement.rect.x / cell;
            let cell_y = placement.rect.y / cell;
            let span_x = (placement.rect.z / cell).max(1);
            let span_y = (placement.rect.w / cell).max(1);
            for dy in 0..span_y {
                for dx in 0..span_x {
                    occupied.insert((cell_x + dx, cell_y + dy));
                }
            }
        }

        TileBoardLayout { cell, width, height, board_cols, offset, total_rows, visible_rows, occupied, placements }
    }

    #[cfg(any(not(feature = "native-ui"), test))]
    fn draw_tab(
        &mut self,
        buffer: &mut TheRGBABuffer,
        ctx: &mut TheContext,
        project: &Project,
        tab: usize,
    ) -> Vec<TileBoardPlacement> {
        let TileBoardLayout { cell, width, height, board_cols, offset, total_rows, visible_rows, occupied, mut placements } =
            self.layout_tab(project, tab, Vec2::new(buffer.dim().width, buffer.dim().height));
        let stride = buffer.stride();

        for row in 0..visible_rows.max(total_rows) {
            for col in 0..board_cols {
                let cell_pos = Vec2::new(col, row);
                let is_reserved = self.is_reserved_slot(project, tab, cell_pos);
                if occupied.contains(&(col, row)) && !is_reserved {
                    continue;
                }
                let x = col * cell - offset.x;
                let y = row * cell - offset.y;
                if x >= width || x + cell <= 0 || y >= height || y + cell <= 0 {
                    continue;
                }
                if let Some(rect) = Self::clip_rect(buffer, Vec4::new(x, y, cell, cell), 2) {
                    if !is_reserved {
                        ctx.draw
                            .rect(buffer.pixels_mut(), &rect, stride, &[62, 62, 62, 255]);
                        ctx.draw.rect_outline(
                            buffer.pixels_mut(),
                            &rect,
                            stride,
                            &[74, 74, 74, 255],
                        );
                    }
                    if Some((tab, cell_pos)) == self.selected_empty_cell {
                        ctx.draw
                            .rect_outline(buffer.pixels_mut(), &rect, stride, &WHITE);
                    }
                }
            }
        }

        for placement in &mut placements {
            let screen_rect = Vec4::new(
                placement.rect.x - offset.x,
                placement.rect.y - offset.y,
                placement.rect.z,
                placement.rect.w,
            );
            if screen_rect.x >= width
                || screen_rect.x + screen_rect.z <= 0
                || screen_rect.y >= height
                || screen_rect.y + screen_rect.w <= 0
            {
                placement.rect = screen_rect;
                continue;
            }

            self.draw_entry(buffer, ctx, project, tab, screen_rect, placement.source);
            placement.rect = screen_rect;
        }

        if tab == self.active_tab
            && let Some(drag) = self.drag_item.filter(|drag| drag.tab == tab)
            && let Some(preview_cell) = drag.drop_cell
        {
            let span = self.source_span(project, drag.source);
            let preview_rect = Vec4::new(
                preview_cell.x * cell - offset.x,
                preview_cell.y * cell - offset.y,
                span.x * cell,
                span.y * cell,
            );
            if let Some(outline_rect) = Self::clip_rect(buffer, preview_rect, 2) {
                ctx.draw.rect_outline(
                    buffer.pixels_mut(),
                    &outline_rect,
                    stride,
                    &[220, 220, 220, 255],
                );
            }
            self.draw_source_alpha(
                buffer,
                ctx,
                project,
                tab,
                preview_rect,
                drag.source,
                0.55,
            );
        }

        placements
    }

    fn entries_for_tab(&self, project: &Project, tab: usize) -> Vec<TileBoardEntry> {
        let kind = self
            .tab_specs(project)
            .get(tab)
            .map(|spec| spec.kind)
            .unwrap_or(TileTabKind::Project);
        let ruleset_tiles =
            shared::rulesets::bundled_tile_ids_for_project(&project.config).unwrap_or_default();
        let ruleset_materials = shared::ruleset_materials::definitions(&project.config)
            .into_iter()
            .map(|def| shared::rulesets::material_asset_id(def.id))
            .collect::<std::collections::HashSet<_>>();
        project
            .tiles
            .iter()
            .filter_map(|(id, tile)| {
                if tile.alias.starts_with(rusterix::chunkbuilder::terrain_material::PREFIX) { return None; }
                if kind != TileTabKind::Materials
                    && (project.map_material_bindings.contains_key(id)
                        || ruleset_tiles.contains(id)
                        || shared::ruleset_materials::is_library_tile(&project.config, id))
                {
                    return None;
                }
                let source = TileSource::SingleTile(*id);
                let in_tab = match kind {
                    TileTabKind::Project => true,
                    TileTabKind::Materials => {
                        ruleset_materials.contains(id) || project.procedural_materials.contains_key(id)
                    }
                    TileTabKind::Collection(id) => project.collection_contains_source(&id, source),
                };
                (self.matches_tile(tile) && in_tab).then(|| TileBoardEntry {
                    source,
                    span: Vec2::new(1, 1),
                    pos: self.board_position_for_tab(project, tab, source),
                })
            })
            .collect()
    }

    fn layout_entries(
        &self,
        entries: &[TileBoardEntry],
        pack_cols: i32,
        board_cols: i32,
        cell: i32,
        empty_slots: &[Vec2<i32>],
    ) -> Vec<TileBoardPlacement> {
        let mut placements = Vec::with_capacity(entries.len());
        let mut occupied: FxHashSet<(i32, i32)> = FxHashSet::default();
        for pos in empty_slots {
            occupied.insert((pos.x.max(0), pos.y.max(0)));
        }
        let mut ordered_entries = entries.to_vec();
        ordered_entries.sort_by_key(|entry| entry.pos.is_none());

        for entry in &ordered_entries {
            let span_x = entry.span.x.clamp(1, board_cols);
            let span_y = entry.span.y.max(1);
            let mut placed = None;
            if let Some(pos) = entry.pos {
                let x = pos.x.max(0);
                let y = pos.y.max(0);
                if x + span_x <= board_cols {
                    let mut fits = true;
                    for dy in 0..span_y {
                        for dx in 0..span_x {
                            if occupied.contains(&(x + dx, y + dy)) {
                                fits = false;
                                break;
                            }
                        }
                        if !fits {
                            break;
                        }
                    }
                    if fits {
                        for dy in 0..span_y {
                            for dx in 0..span_x {
                                occupied.insert((x + dx, y + dy));
                            }
                        }
                        placed = Some(Vec4::new(x * cell, y * cell, span_x * cell, span_y * cell));
                    }
                }
            }

            let mut y = 0;
            while placed.is_none() {
                for x in 0..=(pack_cols - span_x) {
                    let mut fits = true;
                    for dy in 0..span_y {
                        for dx in 0..span_x {
                            if occupied.contains(&(x + dx, y + dy)) {
                                fits = false;
                                break;
                            }
                        }
                        if !fits {
                            break;
                        }
                    }

                    if fits {
                        for dy in 0..span_y {
                            for dx in 0..span_x {
                                occupied.insert((x + dx, y + dy));
                            }
                        }
                        placed = Some(Vec4::new(x * cell, y * cell, span_x * cell, span_y * cell));
                        break;
                    }
                }
                y += 1;
            }

            if let Some(rect) = placed {
                placements.push(TileBoardPlacement {
                    source: entry.source,
                    rect,
                });
            }
        }

        placements
    }

    #[cfg(any(not(feature = "native-ui"), test))]
    fn draw_entry(
        &self,
        buffer: &mut TheRGBABuffer,
        ctx: &mut TheContext,
        project: &Project,
        tab: usize,
        rect: Vec4<i32>,
        source: TileSource,
    ) {
        self.draw_source_alpha(buffer, ctx, project, tab, rect, source, 1.0);
    }

    #[cfg(any(not(feature = "native-ui"), test))]
    fn draw_source_alpha(
        &self,
        buffer: &mut TheRGBABuffer,
        ctx: &mut TheContext,
        project: &Project,
        _tab: usize,
        rect: Vec4<i32>,
        source: TileSource,
        alpha: f32,
    ) {
        let TileSource::SingleTile(id) = source;
        if let Some(tile) = project.tiles.get(&id) {
            self.draw_tile_into_rect_alpha(
                buffer,
                ctx,
                tile,
                rect,
                2,
                alpha,
                self.iso_mode && !project.procedural_materials.contains_key(&id),
            );
        }
        let hovered = Some(source) == self.tile_hover_source;
        if hovered || Some(source) == self.current_source() {
            if let Some(outer) = Self::clip_rect(buffer, rect, 1) {
                let stride = buffer.stride();
                ctx.draw.rect_outline(
                    buffer.pixels_mut(),
                    &outer,
                    stride,
                    if hovered {
                        &[210, 210, 210, 255]
                    } else {
                        &WHITE
                    },
                );
            }
        }
    }

    #[cfg(any(not(feature = "native-ui"), test))]
    fn draw_tile_into_rect_alpha(
        &self,
        buffer: &mut TheRGBABuffer,
        ctx: &mut TheContext,
        tile: &rusterix::Tile,
        rect: Vec4<i32>,
        padding: i32,
        alpha: f32,
        iso_preview: bool,
    ) {
        if tile.textures.is_empty() {
            return;
        }
        if let Some(emitter) = &tile.particle_emitter {
            let full_rect = Vec4::new(
                rect.x + padding,
                rect.y + padding,
                (rect.z - padding * 2).max(1),
                (rect.w - padding * 2).max(1),
            );
            let Some(draw_rect) = Self::clip_rect(buffer, rect, padding) else {
                return;
            };
            let preview = crate::docks::particle_preview::render_particle_emitter_preview(
                emitter,
                full_rect.z.max(1),
                full_rect.w.max(1),
                0.68,
            );
            let stride = buffer.stride();
            ctx.draw.blend_scale_chunk_alpha(
                buffer.pixels_mut(),
                &draw_rect,
                stride,
                preview.pixels(),
                &(preview.dim().width as usize, preview.dim().height as usize),
                alpha,
            );
            return;
        }
        let tex = if iso_preview {
            tile.isometric
                .as_ref()
                .and_then(|s| s.frames.first())
                .unwrap_or(&tile.textures[0])
        } else {
            &tile.textures[0]
        };
        // Padding is part of placement metadata, not of the picker thumbnail.
        let bitmap=tile.isometric.as_ref().is_some_and(|s|s.bitmap);
        let mut previews=self.bitmap_previews.lock().unwrap();
        let tex=if bitmap {previews.entry(tile.id).or_insert_with(|| {
            let mut bounds=[tex.width,tex.height,0,0];
            for y in 0..tex.height {for x in 0..tex.width {if tex.data[(y*tex.width+x)*4+3]>0 {
                bounds[0]=bounds[0].min(x);bounds[1]=bounds[1].min(y);bounds[2]=bounds[2].max(x+1);bounds[3]=bounds[3].max(y+1);
            }}}
            if bounds[2]<=bounds[0]||bounds[3]<=bounds[1] {return rusterix::Texture::alloc(1,1);}
            let w=bounds[2]-bounds[0];let h=bounds[3]-bounds[1];
            rusterix::Texture::new(Self::crop_texture_rgba(&tex.data,(tex.width,tex.height),(bounds[0],bounds[1],w,h)),w,h)
        })}else{tex};
        let stride = buffer.stride();
        let mut full_rect = Vec4::new(
            rect.x + padding,
            rect.y + padding,
            (rect.z - padding * 2).max(1),
            (rect.w - padding * 2).max(1),
        );
        if bitmap || (iso_preview && tile.isometric.is_some()) {
            let scale = (full_rect.z as f32 / tex.width.max(1) as f32)
                .min(full_rect.w as f32 / tex.height.max(1) as f32);
            let w = (tex.width as f32 * scale).round().max(1.) as i32;
            let h = (tex.height as f32 * scale).round().max(1.) as i32;
            full_rect.x += (full_rect.z - w) / 2;
            full_rect.y += (full_rect.w - h) / 2;
            full_rect.z = w;
            full_rect.w = h;
        }
        let Some(draw_rect) = Self::clip_rect(buffer, full_rect, 0) else {
            return;
        };
        let full_x0 = full_rect.x;
        let full_y0 = full_rect.y;

        let clip_x0 = draw_rect.0 as i32;
        let clip_y0 = draw_rect.1 as i32;
        let clip_x1 = clip_x0 + draw_rect.2 as i32;
        let clip_y1 = clip_y0 + draw_rect.3 as i32;

        let src_w = tex.width.max(1);
        let src_h = tex.height.max(1);

        let u0 = ((clip_x0 - full_x0) as f32 / full_rect.z as f32).clamp(0.0, 1.0);
        let v0 = ((clip_y0 - full_y0) as f32 / full_rect.w as f32).clamp(0.0, 1.0);
        let u1 = ((clip_x1 - full_x0) as f32 / full_rect.z as f32).clamp(0.0, 1.0);
        let v1 = ((clip_y1 - full_y0) as f32 / full_rect.w as f32).clamp(0.0, 1.0);

        let crop_x0 = ((u0 * src_w as f32).round() as usize).min(src_w.saturating_sub(1));
        let crop_y0 = ((v0 * src_h as f32).round() as usize).min(src_h.saturating_sub(1));
        let crop_x1 = ((u1 * src_w as f32).round() as usize).clamp(crop_x0 + 1, src_w);
        let crop_y1 = ((v1 * src_h as f32).round() as usize).clamp(crop_y0 + 1, src_h);
        let crop_w = crop_x1.saturating_sub(crop_x0).max(1);
        let crop_h = crop_y1.saturating_sub(crop_y0).max(1);
        let cropped = Self::crop_texture_rgba(
            &tex.data,
            (tex.width, tex.height),
            (crop_x0, crop_y0, crop_w, crop_h),
        );

        ctx.draw.blend_scale_chunk_alpha(
            buffer.pixels_mut(),
            &draw_rect,
            stride,
            &cropped,
            &(crop_w, crop_h),
            alpha,
        );
    }

    fn preview_texture<'a>(
        &self,
        project: &'a Project,
        server_ctx: &CreatorContext,
        tile_id: Uuid,
    ) -> Option<&'a rusterix::Texture> {
        let tile = project.tiles.get(&tile_id)?;
        if tile.textures.is_empty() {
            return None;
        }
        let index = tile.frame_index(if tile.paint.is_some() {
            0
        } else {
            server_ctx.shared.animation_counter
        });
        let regular = tile.textures.get(index)?;
        if project
            .get_map(&server_ctx.shared)
            .is_some_and(|map| map.camera == MapCamera::TwoDIso)
            && !project.procedural_materials.contains_key(&tile_id)
        {
            Some(
                tile.isometric
                    .as_ref()
                    .and_then(|sprite| sprite.frames.get(index % sprite.frames.len().max(1)))
                    .unwrap_or(regular),
            )
        } else {
            Some(regular)
        }
    }

    #[cfg(any(not(feature = "native-ui"), test))]
    fn draw_source_preview(
        &self,
        buffer: &mut TheRGBABuffer,
        project: &Project,
        ctx: &mut TheContext,
        _serverctx: &CreatorContext,
        source: TileSource,
    ) {
        buffer.fill(BLACK);
        let stride = buffer.stride();
        let particle_time = self.particle_preview_time();

        match source {
            TileSource::SingleTile(tile_id) => {
                if let Some(tile) = project.tiles.get(&tile_id) {
                    if let Some(emitter) = &tile.particle_emitter {
                        let preview =
                            crate::docks::particle_preview::render_particle_emitter_preview(
                                emitter,
                                buffer.dim().width.max(1),
                                buffer.dim().height.max(1),
                                particle_time,
                            );
                        buffer.pixels_mut().copy_from_slice(preview.pixels());
                    }
                    if tile.particle_emitter.is_none()
                        && let Some(tex) = self.preview_texture(project, _serverctx, tile_id)
                    {
                        let src_w = tex.width as f32;
                        let src_h = tex.height as f32;
                        let dst_w = buffer.dim().width as f32;
                        let dst_h = buffer.dim().height as f32;
                        let scale = (dst_w / src_w).min(dst_h / src_h);
                        let draw_w = src_w * scale;
                        let draw_h = src_h * scale;
                        let offset_x = ((dst_w - draw_w) * 0.5).round() as usize;
                        let offset_y = ((dst_h - draw_h) * 0.5).round() as usize;
                        ctx.draw.blend_scale_chunk(
                            buffer.pixels_mut(),
                            &(
                                offset_x,
                                offset_y,
                                draw_w.round() as usize,
                                draw_h.round() as usize,
                            ),
                            stride,
                            &tex.data,
                            &(tex.width, tex.height),
                        );
                    }
                }
            }
        }
    }

    fn current_source(&self) -> Option<TileSource> {
        self.curr_source
    }

    fn current_copy_id(&self) -> Option<Uuid> {
        self.curr_source
            .map(|TileSource::SingleTile(id)| id)
            .or(self.curr_tile)
    }

    fn pick_top_level_source(&self, tab: usize, coord: Vec2<i32>) -> Option<TileSource> {
        self.placements[tab]
            .iter()
            .find(|placement| {
                coord.x >= placement.rect.x
                    && coord.x < placement.rect.x + placement.rect.z
                    && coord.y >= placement.rect.y
                    && coord.y < placement.rect.y + placement.rect.w
            })
            .map(|placement| placement.source)
    }

    fn overlapping_top_level_sources(
        &self,
        project: &Project,
        tab: usize,
        source: TileSource,
        target_cell: Vec2<i32>,
    ) -> Vec<TileSource> {
        let target_span = self.source_span(project, source);
        self.placements[tab]
            .iter()
            .filter_map(|placement| {
                if placement.source == source {
                    return None;
                }
                let other_cell = self.source_board_cell(project, tab, placement.source)?;
                let other_span = self.source_span(project, placement.source);
                let intersects = target_cell.x < other_cell.x + other_span.x
                    && target_cell.x + target_span.x > other_cell.x
                    && target_cell.y < other_cell.y + other_span.y
                    && target_cell.y + target_span.y > other_cell.y;
                intersects.then_some(placement.source)
            })
            .collect()
    }

    fn coord_to_board_cell(&self, tab: usize, coord: Vec2<i32>) -> Option<Vec2<i32>> {
        let cell = ((TILE_CELL_BASE as f32) * self.zoom) as i32;
        let cell = cell.max(TILE_CELL_BASE);
        if cell <= 0 {
            return None;
        }
        let board = coord + self.tab_offset[tab];
        Some(Vec2::new((board.x / cell).max(0), (board.y / cell).max(0)))
    }

    fn source_board_cell(
        &self,
        project: &Project,
        tab: usize,
        source: TileSource,
    ) -> Option<Vec2<i32>> {
        let cell = ((TILE_CELL_BASE as f32) * self.zoom) as i32;
        let cell = cell.max(TILE_CELL_BASE);
        self.placements[tab]
            .iter()
            .find(|placement| placement.source == source)
            .map(|placement| {
                Vec2::new(
                    ((placement.rect.x + self.tab_offset[tab].x) / cell).max(0),
                    ((placement.rect.y + self.tab_offset[tab].y) / cell).max(0),
                )
            })
            .or_else(|| self.board_position_for_tab(project, tab, source))
    }

    fn board_position_for_tab(
        &self,
        project: &Project,
        tab: usize,
        source: TileSource,
    ) -> Option<Vec2<i32>> {
        match self
            .tab_specs(project)
            .get(tab)
            .map(|spec| spec.kind)
            .unwrap_or(TileTabKind::Project)
        {
            TileTabKind::Collection(collection_id) => project
                .collection_tile_board_position(&collection_id, source)
                .or_else(|| project.tile_board_position(source)),
            _ => project.tile_board_position(source),
        }
    }

    fn empty_slots_for_tab<'a>(&self, project: &'a Project, tab: usize) -> &'a [Vec2<i32>] {
        match self
            .tab_specs(project)
            .get(tab)
            .map(|spec| spec.kind)
            .unwrap_or(TileTabKind::Project)
        {
            TileTabKind::Collection(collection_id) => project
                .collection_tile_board_empty_slots(&collection_id)
                .unwrap_or(&[]),
            _ => project.tile_board_empty_slots(),
        }
    }

    fn is_reserved_slot(&self, project: &Project, tab: usize, pos: Vec2<i32>) -> bool {
        self.empty_slots_for_tab(project, tab).contains(&pos)
    }

    fn clear_reserved_slot_for_tab(&self, project: &mut Project, tab: usize, pos: Vec2<i32>) {
        match self
            .tab_specs(project)
            .get(tab)
            .map(|spec| spec.kind)
            .unwrap_or(TileTabKind::Project)
        {
            TileTabKind::Collection(collection_id) => {
                if let Some(collection) = project.tile_collections.get_mut(&collection_id)
                    && let Some(index) = collection
                        .tile_board_empty_slots
                        .iter()
                        .position(|p| *p == pos)
                {
                    collection.tile_board_empty_slots.swap_remove(index);
                }
            }
            _ => {
                project.clear_tile_board_empty_slot(pos);
            }
        }
    }

    fn set_board_position_for_tab(
        &self,
        project: &mut Project,
        tab: usize,
        source: TileSource,
        pos: Vec2<i32>,
    ) {
        match self
            .tab_specs(project)
            .get(tab)
            .map(|spec| spec.kind)
            .unwrap_or(TileTabKind::Project)
        {
            TileTabKind::Collection(collection_id) => {
                project.set_collection_tile_board_position(&collection_id, source, pos);
            }
            _ => {
                project.set_tile_board_position(source, pos);
            }
        }
    }

    fn can_place_source_at(
        &self,
        project: &Project,
        tab: usize,
        source: TileSource,
        cell: Vec2<i32>,
        ignore: Option<TileSource>,
    ) -> bool {
        let span = self.source_span(project, source);
        if cell.x < 0 || cell.y < 0 {
            return false;
        }

        for placement in &self.placements[tab] {
            if placement.source == source || Some(placement.source) == ignore {
                continue;
            }
            let other_cell = self
                .source_board_cell(project, tab, placement.source)
                .unwrap_or(Vec2::zero());
            let other_span = self.source_span(project, placement.source);
            let intersects = cell.x < other_cell.x + other_span.x
                && cell.x + span.x > other_cell.x
                && cell.y < other_cell.y + other_span.y
                && cell.y + span.y > other_cell.y;
            if intersects {
                return false;
            }
        }

        true
    }

    fn try_move_with_displacement(
        &self,
        project: &mut Project,
        tab: usize,
        source: TileSource,
        start_cell: Vec2<i32>,
        target_cell: Vec2<i32>,
    ) -> bool {
        let displaced = self.overlapping_top_level_sources(project, tab, source, target_cell);
        if displaced.is_empty() {
            if self.can_place_source_at(project, tab, source, target_cell, None) {
                let target_span = self.source_span(project, source);
                project.ensure_tile_board_space(
                    target_cell + Vec2::new(target_span.x - 1, target_span.y - 1),
                );
                self.set_board_position_for_tab(project, tab, source, target_cell);
                return true;
            }
            return false;
        }

        let mut new_positions: Vec<(TileSource, Vec2<i32>, Vec2<i32>)> = Vec::new();
        for displaced_source in &displaced {
            let Some(old_cell) = self.source_board_cell(project, tab, *displaced_source) else {
                return false;
            };
            let offset = old_cell - target_cell;
            let new_cell = start_cell + offset;
            if new_cell.x < 0 || new_cell.y < 0 {
                return false;
            }
            new_positions.push((*displaced_source, old_cell, new_cell));
        }

        let source_span = self.source_span(project, source);
        for i in 0..new_positions.len() {
            let (src_a, _old_a, cell_a) = new_positions[i];
            let span_a = self.source_span(project, src_a);
            let intersects_source = cell_a.x < target_cell.x + source_span.x
                && cell_a.x + span_a.x > target_cell.x
                && cell_a.y < target_cell.y + source_span.y
                && cell_a.y + span_a.y > target_cell.y;
            if intersects_source {
                return false;
            }
            for j in (i + 1)..new_positions.len() {
                let (src_b, _old_b, cell_b) = new_positions[j];
                let span_b = self.source_span(project, src_b);
                let intersects = cell_a.x < cell_b.x + span_b.x
                    && cell_a.x + span_a.x > cell_b.x
                    && cell_a.y < cell_b.y + span_b.y
                    && cell_a.y + span_a.y > cell_b.y;
                if intersects {
                    return false;
                }
            }
        }

        for placement in &self.placements[tab] {
            if placement.source == source || displaced.contains(&placement.source) {
                continue;
            }
            let Some(other_cell) = self.source_board_cell(project, tab, placement.source) else {
                continue;
            };
            let other_span = self.source_span(project, placement.source);
            let source_intersects = target_cell.x < other_cell.x + other_span.x
                && target_cell.x + source_span.x > other_cell.x
                && target_cell.y < other_cell.y + other_span.y
                && target_cell.y + source_span.y > other_cell.y;
            if source_intersects {
                return false;
            }
            for (displaced_source, _old_cell, new_cell) in &new_positions {
                let displaced_span = self.source_span(project, *displaced_source);
                let intersects = new_cell.x < other_cell.x + other_span.x
                    && new_cell.x + displaced_span.x > other_cell.x
                    && new_cell.y < other_cell.y + other_span.y
                    && new_cell.y + displaced_span.y > other_cell.y;
                if intersects {
                    return false;
                }
            }
        }

        project
            .ensure_tile_board_space(target_cell + Vec2::new(source_span.x - 1, source_span.y - 1));
        self.set_board_position_for_tab(project, tab, source, target_cell);
        for (displaced_source, _old_cell, new_cell) in new_positions {
            let displaced_span = self.source_span(project, displaced_source);
            project.ensure_tile_board_space(
                new_cell + Vec2::new(displaced_span.x - 1, displaced_span.y - 1),
            );
            self.set_board_position_for_tab(project, tab, displaced_source, new_cell);
        }
        true
    }

    fn pick_source(&self, _project: &Project, tab: usize, coord: Vec2<i32>) -> Option<TileSource> {
        self.pick_top_level_source(tab, coord)
    }

    fn select_source(
        &mut self,
        project: &Project,
        source: TileSource,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        server_ctx: &mut CreatorContext,
    ) {
        let TileSource::SingleTile(tile_id) = source;
        self.selected_empty_cell = None;
        self.curr_source = Some(source);
        self.curr_tile = Some(tile_id);
        server_ctx.shared.curr_tile_source = Some(source);
        server_ctx.shared.curr_tile_board_cell = None;
        server_ctx.shared.curr_tile_id = Some(tile_id);
        ctx.ui.send(TheEvent::Custom(
            TheId::named("Tile Picked"),
            TheValue::Id(tile_id),
        ));
        if self.current_tab_kind(project) == TileTabKind::Materials && server_ctx.shared.curr_map_tool_type != MapToolType::IsoPaint {
            ctx.ui.send(TheEvent::Custom(
                TheId::named("Open Procedural Tile"),
                TheValue::Id(tile_id),
            ));
        }
        Self::activate_edit_tile_meta_action(server_ctx);
        ctx.ui.send(TheEvent::Custom(
            TheId::named("Update Action List"),
            TheValue::Empty,
        ));
        self.sync_collection_menu(ui, project);
        self.sync_sidebar(ctx, project);
    }

    fn select_empty_cell(
        &mut self,
        project: &Project,
        tab: usize,
        pos: Vec2<i32>,
        server_ctx: &mut CreatorContext,
    ) {
        self.clear_selection(server_ctx);
        self.selected_empty_cell = Some((tab, pos));
        let collection = match self.tab_specs(project).get(tab).map(|spec| spec.kind) {
            Some(TileTabKind::Collection(id)) => Some(id),
            _ => None,
        };
        server_ctx.shared.curr_tile_board_cell = Some((collection, pos));
    }

    fn status_text_for_source(&self, project: &Project, source: TileSource) -> String {
        match source {
            TileSource::SingleTile(tile_id) => {
                if let Some(tile) = project.tiles.get(&tile_id) {
                    if tile.alias.is_empty() {
                        format!(
                            "{}, Blocking: {}",
                            tile.role.to_string(),
                            if tile.blocking { "Yes" } else { "No" },
                        )
                    } else {
                        format!(
                            "{}, Blocking: {}, Alias: \"{}\"",
                            tile.role.to_string(),
                            if tile.blocking { "Yes" } else { "No" },
                            tile.alias
                        )
                    }
                } else {
                    "Tile".to_string()
                }
            }
        }
    }

    fn matches_tile(&self, tile: &rusterix::Tile) -> bool {
        tile.alias.to_lowercase().contains(&self.filter)
            && (self.filter_role == 0 || tile.role == TileRole::from_index(self.filter_role - 1))
    }

    fn tab_from_view_name(&self, name: &str) -> Option<usize> {
        name.strip_prefix(&format!("{}{}", self.widget_prefix, TILE_VIEW_PREFIX))
            .and_then(|index| index.parse::<usize>().ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn material_swatches_stay_flat_in_iso_while_output_tiles_keep_their_projection() {
        let mut project = Project::default();
        let mut material = rusterix::Tile::from_texture(rusterix::Texture::new(
            [180, 30, 20, 255].repeat(16),
            4,
            4,
        ));
        material.isometric = Some(rusterix::isometric::SpriteLayout {
            ground: true,
            frames: vec![rusterix::isometric::ground_sprite(&rusterix::Texture::new(
                [20, 180, 30, 255].repeat(16),
                4,
                4,
            ))],
            ..Default::default()
        });
        let source = material.id;
        let mut output = material.clone();
        output.id = Uuid::new_v4();
        let projected = output.id;
        project.tiles.insert(source, material);
        project.tiles.insert(projected, output);
        project.procedural_materials.insert(source, "source".into());
        let mut dock = <TilesDock as Dock>::new();
        dock.iso_mode = true;
        let mut ctx = TheContext::new(40, 40, 1.);
        let mut swatch = TheRGBABuffer::new(TheDim::sized(40, 40));
        dock.draw_source_alpha(
            &mut swatch,
            &mut ctx,
            &project,
            0,
            Vec4::new(0, 0, 40, 40),
            TileSource::SingleTile(source),
            1.,
        );
        assert_eq!(
            &swatch.pixels()[(4 * 40 + 4) * 4..(4 * 40 + 4) * 4 + 4],
            &[180, 30, 20, 255]
        );
        let mut image = TheRGBABuffer::new(TheDim::sized(40, 40));
        dock.draw_source_alpha(
            &mut image,
            &mut ctx,
            &project,
            0,
            Vec4::new(0, 0, 40, 40),
            TileSource::SingleTile(projected),
            1.,
        );
        assert_eq!(
            &image.pixels()[(20 * 40 + 20) * 4..(20 * 40 + 20) * 4 + 4],
            &[20, 180, 30, 255]
        );
        assert_eq!(
            image.pixels()[(4 * 40 + 4) * 4 + 3],
            0,
            "Only the output tile should have a diamond silhouette"
        );
    }
    #[test]
    fn all_mz_material_sources_have_named_picker_entries_and_library_materials_are_visible() {
        let mut p = Project::default();
        let id = Uuid::new_v4();
        let a = denrim_materials::integration::EditableMaterialAsset::parse(
            &id.to_string(),
            include_str!("../../embedded/materials/05-walls.material"),
            "surface",
        )
        .unwrap();
        p.procedural_materials.insert(id, a.save().unwrap());
        assert!(p.ensure_material_tiles());
        assert_eq!(p.tiles[&id].alias, "Walls");
        assert!(!p.ensure_material_tiles());
        shared::ruleset_materials::install(&mut p).unwrap();
        p.ensure_material_tiles();
        let dock = <TilesDock as Dock>::new();
        let tab = dock
            .tab_specs(&p)
            .iter()
            .position(|t| t.kind == TileTabKind::Materials)
            .unwrap();
        let entries = dock.entries_for_tab(&p, tab);
        for id in p.procedural_materials.keys() {
            assert!(
                entries
                    .iter()
                    .any(|entry| entry.source == TileSource::SingleTile(*id)),
                "Missing material {id}"
            );
        }
        let mut filtered = <TilesDock as Dock>::new();
        filtered.filter = "walls".into();
        assert!(
            filtered
                .entries_for_tab(&p, tab)
                .iter()
                .any(|e| e.source == TileSource::SingleTile(id))
        );
        p.procedural_appearances
            .insert(Uuid::new_v4(), format!("material reference: {id}"));
        let mut ui = TheUI::new();
        let mut ctx = TheContext::new(400, 300, 1.);
        let mut server = CreatorContext::default();
        assert!(!filtered.delete_source(
            &mut p,
            TileSource::SingleTile(id),
            &mut ui,
            &mut ctx,
            &mut server
        ));
        assert!(p.procedural_materials.contains_key(&id));
        assert!(p.tiles.contains_key(&id));
        p.procedural_appearances.clear();
        let mut region = shared::region::Region::new();
        region.iso_paint.active_source = Some(id);
        region.iso_paint.begin_stroke(IsoPaintPoint::new([0;2],None,None));
        p.regions.push(region);
        assert!(!filtered.delete_source(&mut p,TileSource::SingleTile(id),&mut ui,&mut ctx,&mut server),
            "paint references must prevent deletion of their editable recipe");
        assert!(p.procedural_materials.contains_key(&id));
    }

    #[test]
    fn baked_texture_refresh_keeps_picker_context() {
        let mut dock = <TilesDock as Dock>::new();
        let mut project = Project::new();
        let tile = rusterix::Tile::from_texture(rusterix::Texture::alloc(16, 16));
        let id = tile.id;
        project.tiles.insert(id, tile);
        dock.curr_tile = Some(id);
        dock.curr_source = Some(TileSource::SingleTile(id));
        dock.selected_empty_cell = Some((0, Vec2::new(3, 2)));
        dock.filter = "grass".into();
        dock.ensure_tab_state(1);
        dock.tab_offset[0] = Vec2::new(0, 120);
        let mut server = CreatorContext::default();
        let mut ui = TheUI::new();
        let mut ctx = TheContext::new(400, 300, 1.);
        let mut event =
            TheEvent::Custom(TheId::named("Update Tilepicker Textures"), TheValue::Empty);
        dock.handle_event(&mut event, &mut ui, &mut ctx, &mut project, &mut server);
        assert_eq!(dock.curr_tile, Some(id));
        assert_eq!(dock.curr_source, Some(TileSource::SingleTile(id)));
        assert_eq!(dock.selected_empty_cell, Some((0, Vec2::new(3, 2))));
        assert_eq!(dock.filter, "grass");
        assert_eq!(dock.tab_offset[0], Vec2::new(0, 120));
    }
    #[test]
    fn ruleset_sprites_stay_available_to_items_but_not_in_picker_tabs() {
        let mut project = Project::default();
        project.config = shared::rulesets::DEFAULT_RULESET_CONFIG.into();
        let bundled = shared::rulesets::bundled_tiles_for_project(&project.config).unwrap();
        assert!(!bundled.is_empty());
        let ids: Vec<_> = bundled.iter().map(|(id, _)| *id).collect();
        project.tiles.extend(bundled);
        shared::ruleset_materials::install(&mut project).unwrap();
        for (index, id) in ids.iter().enumerate() {
            project
                .set_tile_board_position(TileSource::SingleTile(*id), Vec2::new(index as i32, 0));
        }
        // User art with the same name/role remains a legitimate map tile.
        let mut user_tile = rusterix::Tile::from_texture(rusterix::Texture::alloc(4, 4));
        user_tile.alias = "torch on".into();
        user_tile.role = TileRole::Icon;
        let user_id = user_tile.id;
        project.tiles.insert(user_id, user_tile);
        let collection = TileCollectionAsset::new("Tiles".into());
        let collection_id = collection.id;
        project.add_tile_collection(collection);
        for id in ids.iter().chain(std::iter::once(&user_id)) {
            project.add_source_to_collection(&collection_id, TileSource::SingleTile(*id));
        }
        let dock = <TilesDock as Dock>::new();
        for tab in [0, 1] {
            let entries = dock.entries_for_tab(&project, tab);
            assert_eq!(entries.len(), 1);
            assert!(entries[0].source == TileSource::SingleTile(user_id));
        }
        assert!(
            ids.iter().all(|id| project.tiles.contains_key(id)),
            "Hiding item sprites must not remove their runtime textures"
        );
        crate::procedural_material::starters::install(&mut project).unwrap();
        let grass = *project
            .tiles
            .iter()
            .find(|(_, tile)| tile.alias == "Grass")
            .unwrap()
            .0;
        assert_eq!(
            project.tile_board_tiles[&grass],
            Vec2::new(1, 0),
            "Ruleset sprites must not reserve blank cells before the starter materials"
        );
    }

    #[test]
    fn empty_cell_selection_does_not_create_assets_and_new_tile_uses_it() {
        let mut dock = <TilesDock as Dock>::new();
        let mut project = Project::new();
        let mut collection = TileCollectionAsset::new("Tiles".into());
        let collection_id = collection.id;
        collection.tile_board_empty_slots.push(Vec2::new(2, 1));
        project.add_tile_collection(collection);
        dock.ensure_tab_state(2);
        let mut ctx = TheContext::new(400, 300, 1.0);
        let mut ui = TheUI::new();
        ui.canvas = dock.setup(&mut ctx);
        let mut server_ctx = CreatorContext::new();
        let before = serde_json::to_value(&project).unwrap();
        let cell_size = (TILE_CELL_BASE as f32 * dock.zoom) as i32;
        let click = TheEvent::RenderViewClicked(
            TheId::named(&dock.view_name(1)),
            Vec2::new(cell_size * 4 + 10, cell_size * 3 + 10),
        );
        assert!(dock.handle_event(&click, &mut ui, &mut ctx, &mut project, &mut server_ctx));
        assert_eq!(dock.selected_empty_cell, Some((1, Vec2::new(4, 3))));
        assert_eq!(
            server_ctx.shared.curr_tile_board_cell,
            Some((Some(collection_id), Vec2::new(4, 3)))
        );
        assert_eq!(server_ctx.shared.curr_tile_id, None);
        assert_eq!(serde_json::to_value(&project).unwrap(), before);

        let mut buffer = TheRGBABuffer::new(TheDim::new(0, 0, 400, 300));
        dock.draw_tab(&mut buffer, &mut ctx, &project, 1);
        let pixel = ((cell_size * 3 + 2) * 400 + cell_size * 4 + 2) as usize * 4;
        assert_eq!(&buffer.pixels()[pixel..pixel + 4], &WHITE);

        crate::actions::new_tile::NewTile::new().apply_project(
            &mut project,
            &mut ui,
            &mut ctx,
            &mut server_ctx,
        );
        let id = server_ctx.shared.curr_tile_id.unwrap();
        assert_eq!(project.tiles.len(), 1);
        assert_eq!(
            project.tile_collections[&collection_id].tile_board_tiles[&id],
            Vec2::new(4, 3)
        );
        assert!(project.collection_contains_source(&collection_id, TileSource::SingleTile(id)));
        assert_eq!(server_ctx.shared.curr_tile_board_cell, None);
    }

    #[test]
    fn clicking_a_bottom_row_tile_leaves_the_board_and_history_unchanged() {
        let mut dock = <TilesDock as Dock>::new();
        let mut project = Project::new();
        let tile = rusterix::Tile::from_texture(rusterix::Texture::alloc(8, 8));
        let source = TileSource::SingleTile(tile.id);
        let tile_id = tile.id;
        project.tiles.insert(tile_id, tile);
        let mut ctx = TheContext::new(400, 350, 1.0);
        let mut ui = TheUI::new();
        ui.canvas = dock.setup(&mut ctx);
        dock.sync_tabs(&mut ui, &mut ctx, &project);
        ui.canvas.set_dim(TheDim::sized(400, 350), &mut ctx);
        let view_name = dock.view_name(0);
        let height = ui.get_render_view(&view_name).unwrap().dim().height;
        let cell = (TILE_CELL_BASE as f32 * dock.zoom) as i32;
        assert!(height > cell + 36);
        let start = Vec2::new(1, height / cell + 1);
        let click = Vec2::new(cell + cell / 2, height - 2);
        let offset = Vec2::new(0, (start.y + 1) * cell - 2 - click.y);
        project.ensure_tile_board_space(start + Vec2::new(0, 4));
        project.set_tile_board_position(source, start);
        dock.tab_offset[0] = offset;
        dock.render_views(&mut ui, &mut ctx, &project);
        let before = serde_json::to_value(&project).unwrap();
        let mut server_ctx = CreatorContext::default();
        let id = TheId::named(&view_name);

        for nudge in [None, Some(Vec2::new(1, 0))] {
            let events = [
                Some(TheEvent::RenderViewClicked(id.clone(), click)),
                nudge.map(|nudge| TheEvent::RenderViewDragged(id.clone(), click + nudge)),
                Some(TheEvent::RenderViewUp(id.clone(), click)),
            ];
            for event in events.into_iter().flatten() {
                dock.handle_event(&event, &mut ui, &mut ctx, &mut project, &mut server_ctx);
            }
            assert_eq!(server_ctx.shared.curr_tile_id, Some(tile_id));
            assert_eq!(dock.tab_offset[0], offset);
            assert_eq!(serde_json::to_value(&project).unwrap(), before);
            assert!(!server_ctx.history.read().has_undo());
        }

        let drop = click - Vec2::new(0, cell);
        for event in [
            TheEvent::RenderViewClicked(id.clone(), click),
            TheEvent::RenderViewDragged(id.clone(), drop),
            TheEvent::RenderViewUp(id, drop),
        ] {
            dock.handle_event(&event, &mut ui, &mut ctx, &mut project, &mut server_ctx);
        }
        assert_eq!(project.tile_board_position(source), Some(start - Vec2::new(0, 1)));
        assert!(server_ctx.history.read().has_undo());
    }

    #[test]
    fn transparent_tiles_remain_pickable_and_clear_empty_cell_destination() {
        let mut dock = <TilesDock as Dock>::new();
        let mut project = Project::new();
        let tile = rusterix::Tile::from_texture(rusterix::Texture::alloc(8, 8));
        let id = tile.id;
        project.tiles.insert(id, tile);
        dock.ensure_tab_state(1);
        dock.placements[0].push(TileBoardPlacement {
            source: TileSource::SingleTile(id),
            rect: Vec4::new(0, 0, 60, 60),
        });
        let mut server_ctx = CreatorContext::new();
        dock.select_empty_cell(&project, 0, Vec2::new(3, 3), &mut server_ctx);
        let mut ctx = TheContext::new(400, 300, 1.0);
        let mut ui = TheUI::new();
        ui.canvas = dock.setup(&mut ctx);
        let click =
            TheEvent::RenderViewClicked(TheId::named(&dock.view_name(0)), Vec2::new(10, 10));
        dock.handle_event(&click, &mut ui, &mut ctx, &mut project, &mut server_ctx);
        assert_eq!(server_ctx.shared.curr_tile_id, Some(id));
        assert_eq!(dock.selected_empty_cell, None);
        assert_eq!(server_ctx.shared.curr_tile_board_cell, None);
        assert_eq!(dock.tab_specs(&project).len(), 2);
    }

    #[test]
    fn prefab_picker_widget_ids_do_not_collide_with_regular_tiles_dock() {
        let regular = <TilesDock as Dock>::new();
        let prefab = TilesDock::new_prefab();

        assert_ne!(regular.tab_layout_name(), prefab.tab_layout_name());
        assert_ne!(regular.view_name(0), prefab.view_name(0));
        assert_eq!(regular.tab_from_view_name(&regular.view_name(2)), Some(2));
        assert_eq!(prefab.tab_from_view_name(&prefab.view_name(2)), Some(2));
        assert_eq!(regular.tab_from_view_name(&prefab.view_name(2)), None);
    }

    #[test]
    fn prefab_picker_identifies_surface_edit_events() {
        let prefab = TilesDock::new_prefab();
        let apply = TheEvent::StateChanged(
            TheId::named("Prefab Editor Tiles Dock Apply Tile"),
            TheWidgetState::Clicked,
        );
        let clear = TheEvent::StateChanged(
            TheId::named("Prefab Editor Tiles Dock Clear Tile"),
            TheWidgetState::Clicked,
        );
        let select = TheEvent::RenderViewClicked(
            TheId::named("Prefab Editor Tiles Dock View 0"),
            Vec2::zero(),
        );

        assert!(prefab.edits_map_for_event(&apply));
        assert!(prefab.edits_map_for_event(&clear));
        assert!(!prefab.edits_map_for_event(&select));
    }
    #[test]
    fn map_composition_caches_are_not_picker_entries() {
        use shared::material_composition::{CompositionSurface, MapMaterialBinding};
        let mut p = Project::default();
        let source = rusterix::Tile::from_texture(rusterix::Texture::alloc(4, 4));
        let source_id = source.id;
        let cache = rusterix::Tile::from_texture(rusterix::Texture::alloc(4, 4));
        let cache_id = cache.id;
        p.tiles.insert(source_id, source);
        p.tiles.insert(cache_id, cache);
        p.map_material_bindings.insert(
            cache_id,
            MapMaterialBinding {
                map: Uuid::new_v4(),
                surface: CompositionSurface::Sector {
                    id: 1,
                    ceiling: false,
                },
            },
        );
        let dock = <TilesDock as Dock>::new();
        let entries = dock.entries_for_tab(&p, 0);
        assert!(
            entries
                .iter()
                .any(|entry| entry.source == TileSource::SingleTile(source_id))
        );
        assert!(
            !entries
                .iter()
                .any(|entry| entry.source == TileSource::SingleTile(cache_id))
        );
        let mut ui = TheUI::default();
        let mut ctx = TheContext::new(400, 400, 1.);
        let mut dock = <TilesDock as Dock>::new();
        ui.canvas = dock.setup(&mut ctx);
        assert!(ui.get_widget("Tiles Dock Compose").is_none());
    }
}
