use crate::docks::code_undo::{CodeUndo, CodeUndoAtom};
use crate::prelude::*;
use theframework::prelude::*;
use theframework::theui::thewidget::thetextedit::TheTextEditState;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum EntityKey {
    RegionSector(Uuid, Uuid),
    RegionLinedef(Uuid, Uuid),
    RegionGeometryObject(Uuid, Uuid),
    RegionCharacter(Uuid, Uuid),
    RegionItem(Uuid, Uuid),
    PrefabInstance(Uuid, Uuid),
    CharacterTemplate(Uuid),
    ItemTemplate(Uuid),
    PrefabAsset(Uuid),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AuthoringTarget {
    Sector(Uuid, u32, Uuid),
    Linedef(Uuid, u32, Uuid),
    GeometryObject(Uuid, Uuid),
    RegionCharacter(Uuid, Uuid),
    RegionItem(Uuid, Uuid),
    PrefabInstance(Uuid, Uuid),
    CharacterTemplate(Uuid),
    ItemTemplate(Uuid),
    PrefabAsset(Uuid),
}

impl AuthoringTarget {
    fn supports_resource_binding(self) -> bool {
        matches!(
            self,
            Self::Sector(..) | Self::Linedef(..) | Self::GeometryObject(..)
        )
    }

    fn entity_key(self) -> EntityKey {
        match self {
            Self::Sector(region_id, _, creator_id) => {
                EntityKey::RegionSector(region_id, creator_id)
            }
            Self::Linedef(region_id, _, creator_id) => {
                EntityKey::RegionLinedef(region_id, creator_id)
            }
            Self::GeometryObject(region_id, object_id) => {
                EntityKey::RegionGeometryObject(region_id, object_id)
            }
            Self::RegionCharacter(r, id) => EntityKey::RegionCharacter(r, id),
            Self::RegionItem(r, id) => EntityKey::RegionItem(r, id),
            Self::PrefabInstance(r, id) => EntityKey::PrefabInstance(r, id),
            Self::CharacterTemplate(id) => EntityKey::CharacterTemplate(id),
            Self::ItemTemplate(id) => EntityKey::ItemTemplate(id),
            Self::PrefabAsset(id) => EntityKey::PrefabAsset(id),
        }
    }

    fn title(self) -> String {
        match self {
            Self::Sector(_, id, _) => format!("{} {}", fl!("authoring_target_sector"), id),
            Self::Linedef(_, id, _) => format!("{} {}", fl!("authoring_target_linedef"), id),
            Self::GeometryObject(_, _) => fl!("authoring_target_geometry_object"),
            Self::RegionCharacter(..) => fl!("authoring_target_character"),
            Self::RegionItem(..) => fl!("authoring_target_item"),
            Self::PrefabInstance(..) => fl!("authoring_target_prefab"),
            Self::CharacterTemplate(_) => fl!("authoring_target_character"),
            Self::ItemTemplate(_) => fl!("authoring_target_item"),
            Self::PrefabAsset(_) => fl!("authoring_target_prefab"),
        }
    }

    fn region_id(self) -> Option<Uuid> {
        match self {
            Self::Sector(region_id, ..)
            | Self::Linedef(region_id, ..)
            | Self::GeometryObject(region_id, ..)
            | Self::RegionCharacter(region_id, ..)
            | Self::RegionItem(region_id, ..)
            | Self::PrefabInstance(region_id, ..) => Some(region_id),
            Self::CharacterTemplate(_) | Self::ItemTemplate(_) | Self::PrefabAsset(_) => None,
        }
    }
}

const EDITOR: &str = "DockAuthoringEditor";
const TOOLBAR: &str = "Authoring Dock Toolbar";
const RESOURCES: &str = "Authoring Resource Controls";
const TOGGLE_RESOURCES: &str = "Authoring Toggle Resources";
const ROW_HEIGHT: i32 = 26;

pub(crate) fn sector_authoring(sector: &rusterix::Sector) -> Option<toml::Table> {
    sector.properties.get_str("data")?.parse().ok()
}

pub(crate) fn authoring_field<'a>(data: Option<&'a toml::Table>, key: &str) -> Option<&'a str> {
    let value = data?.get(key)?.as_str()?.trim();
    (!value.is_empty()).then_some(value)
}

pub(crate) fn editor_has_focus(ctx: &TheContext) -> bool {
    ctx.ui.focus.as_ref().is_some_and(|id| id.name == EDITOR)
}

pub struct AuthoringDock {
    entity_undos: FxHashMap<EntityKey, CodeUndo>,
    current_entity: Option<EntityKey>,
    max_undo: usize,
    prev_state: Option<TheTextEditState>,
    resources_expanded: bool,
}

impl Dock for AuthoringDock {
    fn new() -> Self
    where
        Self: Sized,
    {
        Self {
            entity_undos: FxHashMap::default(),
            current_entity: None,
            max_undo: 30,
            prev_state: None,
            resources_expanded: false,
        }
    }

    fn setup(&mut self, _ctx: &mut TheContext) -> TheCanvas {
        self.resources_expanded = false;
        let mut center = TheCanvas::new();

        let mut toolbar_canvas = TheCanvas::default();
        let mut background = TheTraybar::new(TheId::named(TOOLBAR));
        background.limiter_mut().set_max_height(ROW_HEIGHT);
        toolbar_canvas.set_widget(background);
        let mut toolbar_hlayout = TheHLayout::new(TheId::named("Authoring Title Row"));
        toolbar_hlayout.set_background_color(None);
        toolbar_hlayout.set_margin(Vec4::new(10, 1, 5, 1));
        toolbar_hlayout.set_mode(TheHLayoutMode::SizeBased);

        let mut title = TheText::new(TheId::named("Authoring Dock Title"));
        title.set_text(fl!("authoring_select_prompt"));
        title.set_text_size(12.0);
        toolbar_hlayout.add_widget(Box::new(title));

        let mut resource_button = TheTraybarButton::new(TheId::named(TOGGLE_RESOURCES));
        resource_button.set_text(fl!("authoring_resources"));
        resource_button.set_fixed_size(false);
        resource_button.set_status_text("Show resource binding for the selected map element.");
        let mut resource_button_canvas = TheCanvas::default();
        let mut button_background = TheTraybar::new(TheId::empty());
        button_background.limiter_mut().set_max_width(100);
        resource_button_canvas.set_widget(button_background);
        let mut button_layout = TheHLayout::new(TheId::empty());
        button_layout.set_background_color(None);
        button_layout.set_margin(Vec4::new(5, 2, 5, 2));
        button_layout.set_mode(TheHLayoutMode::SizeBased);
        button_layout.add_widget(Box::new(resource_button));
        resource_button_canvas.set_layout(button_layout);
        toolbar_canvas.set_layout(toolbar_hlayout);
        toolbar_canvas.set_right(resource_button_canvas);

        let mut resource_row = TheHLayout::new(TheId::named(RESOURCES));
        resource_row.set_margin(Vec4::new(10, 1, 5, 1));
        resource_row.set_padding(3);
        resource_row.limiter_mut().set_max_height(0);
        let mut profiles = TheDropdownMenu::new(TheId::named("Authoring Resource Profile"));
        profiles.limiter_mut().set_max_width(170);
        profiles.add_option("No resource profiles".into());
        profiles.set_status_text("Select a ruleset resource profile for this map placement.");
        resource_row.add_widget(Box::new(profiles));
        let mut pools = TheDropdownMenu::new(TheId::named("Authoring Resource Pool"));
        pools.limiter_mut().set_max_width(140);
        pools.add_option("Independent".into());
        pools.set_status_text(
            "An optional shared pool owns stock across access points and regions.",
        );
        resource_row.add_widget(Box::new(pools));
        let mut bind = TheTraybarButton::new(TheId::named("Authoring Bind Resource"));
        bind.set_text("Bind Resource".into());
        bind.set_fixed_size(false);
        resource_row.add_widget(Box::new(bind));

        let mut resources_canvas = TheCanvas::default();
        resources_canvas.set_layout(resource_row);
        toolbar_canvas.set_bottom(resources_canvas);
        toolbar_canvas.bottom_is_expanding = true;
        center.set_top(toolbar_canvas);

        let mut textedit = TheTextAreaEdit::new(TheId::named(EDITOR));
        if let Some(bytes) = crate::Embedded::get("parser/TOML.sublime-syntax") {
            if let Ok(source) = std::str::from_utf8(bytes.data.as_ref()) {
                textedit.add_syntax_from_string(source);
                textedit.set_code_type("TOML");
            }
        }

        if let Some(bytes) = crate::Embedded::get("parser/gruvbox-dark.tmTheme") {
            if let Ok(source) = std::str::from_utf8(bytes.data.as_ref()) {
                textedit.add_theme_from_string(source);
                textedit.set_code_theme("Gruvbox Dark");
            }
        }

        textedit.set_continuous(true);
        textedit.display_line_number(true);
        textedit.use_global_statusbar(true);
        textedit.set_font_size(14.0);
        textedit.set_supports_undo(false);
        center.set_widget(textedit);

        center
    }

    fn activate(
        &mut self,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        project: &Project,
        server_ctx: &mut CreatorContext,
    ) {
        self.refresh_from_selection(ui, ctx, project, server_ctx);
    }

    fn handle_event(
        &mut self,
        event: &TheEvent,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        project: &mut Project,
        server_ctx: &mut CreatorContext,
    ) -> bool {
        match event {
            TheEvent::StateChanged(id, TheWidgetState::Clicked) if id.name == TOGGLE_RESOURCES => {
                if self
                    .current_target(project, server_ctx)
                    .is_some_and(AuthoringTarget::supports_resource_binding)
                {
                    self.set_resources_expanded(!self.resources_expanded, ui, ctx);
                }
                true
            }
            TheEvent::StateChanged(id, TheWidgetState::Clicked)
                if id.name == "Authoring Bind Resource" =>
            {
                if !self.resources_expanded {
                    return false;
                }
                if !self
                    .current_target(project, server_ctx)
                    .is_some_and(AuthoringTarget::supports_resource_binding)
                {
                    ctx.ui.send(TheEvent::SetStatusText(
                        TheId::empty(),
                        "Select a map tile, edge or 3D object to bind a resource".into(),
                    ));
                    return true;
                }
                let profile = ui
                    .get_drop_down_menu("Authoring Resource Profile")
                    .map(|m| m.selected_text())
                    .unwrap_or_default();
                let pool = ui
                    .get_drop_down_menu("Authoring Resource Pool")
                    .and_then(|m| (m.selected_index() > 0).then(|| m.selected_text()));
                let source = self
                    .current_target(project, server_ctx)
                    .and_then(|t| self.read_target_text(project, t))
                    .unwrap_or_default();
                let result = project.rules_catalogue_document().and_then(|doc| {
                    shared::rulesets::world_resources::bind_source(
                        doc.table(),
                        &source,
                        shared::rulesets::world_resources::ResourceBinding {
                            profile,
                            pool,
                            ..Default::default()
                        },
                    )
                });
                match result {
                    Ok(source) => {
                        if let Some(edit) = ui.get_text_area_edit(EDITOR) {
                            let before = edit.get_state();
                            edit.set_value(TheValue::Text(source.clone()));
                            let after = edit.get_state();
                            self.prev_state = Some(after.clone());
                            self.add_undo(CodeUndoAtom::TextEdit(before, after), ctx);
                        }
                        self.write_current(project, server_ctx, source);
                    }
                    Err(error) => ctx.ui.send(TheEvent::SetStatusText(TheId::empty(), error)),
                }
                true
            }
            TheEvent::GainedFocus(id) | TheEvent::LostFocus(id) if id.name == EDITOR => {
                self.set_undo_state_to_ui(ctx);
                false
            }
            TheEvent::ValueChanged(id, value) if id.name == EDITOR => {
                if let Some(edit) = ui.get_text_area_edit(EDITOR)
                    && let Some(prev) = &self.prev_state
                {
                    let current_state = edit.get_state();
                    let atom = CodeUndoAtom::TextEdit(prev.clone(), current_state.clone());
                    self.add_undo(atom, ctx);
                    self.prev_state = Some(current_state);
                }

                if let Some(text) = value.to_string() {
                    self.write_current(project, server_ctx, text);
                    self.update_title(self.current_target(project, server_ctx), project, ui, ctx);
                }
                true
            }
            TheEvent::Custom(id, _) if id.name == "Map Selection Changed" => {
                self.refresh_from_selection(ui, ctx, project, server_ctx);
                false
            }
            TheEvent::StateChanged(id, _)
                if id.name == "Region Content List Item"
                    || id.name == "Screen Content List Item"
                    || id.name == "Character Item"
                    || id.name == "Character Item Name Edit"
                    || id.name == "Character Item Data Edit"
                    || id.name == "Item Item"
                    || id.name == "Item Item Name Edit"
                    || id.name == "Item Item Data Edit" =>
            {
                self.refresh_from_content_item(ui, ctx, project, server_ctx, id);
                false
            }
            _ => false,
        }
    }

    fn supports_undo(&self) -> bool {
        true
    }

    fn has_changes(&self) -> bool {
        self.entity_undos.values().any(|undo| undo.has_changes())
    }

    fn mark_saved(&mut self) {
        for undo in self.entity_undos.values_mut() {
            undo.index = -1;
        }
    }

    fn reset_for_project_switch(&mut self) {
        self.entity_undos.clear();
        self.current_entity = None;
        self.prev_state = None;
    }

    fn undo(
        &mut self,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        project: &mut Project,
        server_ctx: &mut CreatorContext,
    ) {
        if let Some(entity_key) = self.current_entity
            && let Some(undo) = self.entity_undos.get_mut(&entity_key)
            && let Some(edit) = ui.get_text_area_edit(EDITOR)
        {
            undo.undo(edit);
            self.prev_state = Some(edit.get_state());
            self.set_undo_state_to_ui(ctx);
            self.write_current(project, server_ctx, edit.text());
            self.update_title(self.current_target(project, server_ctx), project, ui, ctx);
        }
    }

    fn redo(
        &mut self,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        project: &mut Project,
        server_ctx: &mut CreatorContext,
    ) {
        if let Some(entity_key) = self.current_entity
            && let Some(undo) = self.entity_undos.get_mut(&entity_key)
            && let Some(edit) = ui.get_text_area_edit(EDITOR)
        {
            undo.redo(edit);
            self.prev_state = Some(edit.get_state());
            self.set_undo_state_to_ui(ctx);
            self.write_current(project, server_ctx, edit.text());
            self.update_title(self.current_target(project, server_ctx), project, ui, ctx);
        }
    }

    fn set_undo_state_to_ui(&self, ctx: &mut TheContext) {
        if !editor_has_focus(ctx) {
            ctx.ui.send(TheEvent::Custom(
                TheId::named("Set Project Undo State"),
                TheValue::Empty,
            ));
            return;
        }

        if let Some(entity_key) = self.current_entity
            && let Some(undo) = self.entity_undos.get(&entity_key)
        {
            if undo.has_undo() {
                ctx.ui.set_enabled("Undo");
            } else {
                ctx.ui.set_disabled("Undo");
            }

            if undo.has_redo() {
                ctx.ui.set_enabled("Redo");
            } else {
                ctx.ui.set_disabled("Redo");
            }
            return;
        }

        ctx.ui.set_disabled("Undo");
        ctx.ui.set_disabled("Redo");
    }
}

impl AuthoringDock {
    fn target_from_content_item(
        &self,
        project: &Project,
        server_ctx: &CreatorContext,
        id: &TheId,
    ) -> Option<AuthoringTarget> {
        if matches!(
            id.name.as_str(),
            "Character Item" | "Character Item Name Edit" | "Character Item Data Edit"
        ) && project.characters.contains_key(&id.references)
        {
            return Some(AuthoringTarget::CharacterTemplate(id.references));
        }

        if matches!(
            id.name.as_str(),
            "Item Item" | "Item Item Name Edit" | "Item Item Data Edit"
        ) && project.items.contains_key(&id.references)
        {
            return Some(AuthoringTarget::ItemTemplate(id.references));
        }

        let region = project.get_region(&server_ctx.shared.curr_region)?;
        if id.name == "Screen Content List Item" || id.name == "Region Content List Item" {
            if let Some(sector) = region
                .map
                .sectors
                .iter()
                .find(|sector| sector.creator_id == id.uuid)
            {
                return Some(AuthoringTarget::Sector(
                    server_ctx.shared.curr_region,
                    sector.id,
                    sector.creator_id,
                ));
            }
            if let Some(linedef) = region
                .map
                .linedefs
                .iter()
                .find(|linedef| linedef.creator_id == id.uuid)
            {
                return Some(AuthoringTarget::Linedef(
                    server_ctx.shared.curr_region,
                    linedef.id,
                    linedef.creator_id,
                ));
            }
        }

        None
    }

    fn template_for_target(&self, target: AuthoringTarget) -> String {
        match target {
            AuthoringTarget::CharacterTemplate(..) | AuthoringTarget::RegionCharacter(..) => {
                "title = \"\"\ndescription = \"\"\"\n\"\"\"\n\n[mode.active]\ndescription = \"\"\"\n\"\"\"\n\n[mode.dead]\ndescription = \"\"\"\n\"\"\"\n"
                    .to_string()
            }
            AuthoringTarget::ItemTemplate(..) | AuthoringTarget::RegionItem(..) => {
                "title = \"\"\ndescription = \"\"\"\n\"\"\"\n\n[state.off]\ndescription = \"\"\"\n\"\"\"\n\n[state.on]\ndescription = \"\"\"\n\"\"\"\n"
                    .to_string()
            }
            AuthoringTarget::PrefabAsset(..) => {
                "title = \"\"\ndescription = \"\"\"\n\"\"\"\n".to_string()
            }
            _ => "title = \"\"\ndescription = \"\"\"\n\"\"\"\n".to_string(),
        }
    }

    fn current_target(
        &self,
        project: &Project,
        server_ctx: &CreatorContext,
    ) -> Option<AuthoringTarget> {
        // Linked Prefab geometry is rendered with derived object IDs and is not
        // stored in `map.geometry_objects`. The Geometry tool records the
        // owning instance instead, so resolve that selection back to the shared
        // source asset whose authoring data all linked instances use.
        if let Some(region) = project.get_region(&server_ctx.shared.curr_region)
            && let Some(instance_id) = region.map.selected_block_prop_instances.first()
            && let Some(instance) = region
                .map
                .block_prop_instances
                .iter()
                .find(|instance| instance.id == *instance_id)
            && project.block_props.contains_key(&instance.asset_id)
        {
            return Some(AuthoringTarget::PrefabInstance(region.id, instance.id));
        }

        if server_ctx.shared.block_tool_active
            && let Some(asset_id) = server_ctx.shared.curr_block_asset_id
            && project.block_props.contains_key(&asset_id)
        {
            return Some(AuthoringTarget::PrefabAsset(asset_id));
        }

        let region = project.get_region(&server_ctx.shared.curr_region)?;
        let map = &region.map;

        // Placed content owns its authoring; no global template is required.
        if let Some(id) = map.selected_entity_item {
            if region.items.contains_key(&id) {
                return Some(AuthoringTarget::RegionItem(region.id, id));
            }
            if region.characters.contains_key(&id) {
                return Some(AuthoringTarget::RegionCharacter(region.id, id));
            }
        }
        match server_ctx.shared.pc {
            ProjectContext::RegionItemInstance(r, id)
                if project.get_region(&r)?.items.contains_key(&id) =>
            {
                return Some(AuthoringTarget::RegionItem(r, id));
            }
            ProjectContext::RegionCharacterInstance(r, id)
                if project.get_region(&r)?.characters.contains_key(&id) =>
            {
                return Some(AuthoringTarget::RegionCharacter(r, id));
            }
            _ => {}
        }

        // A 3D object selection is the most specific map authoring target. It
        // must win over stale 2D selections when switching editor views.
        if let Some(object_id) = map.selected_geometry_objects.first().copied()
            && map
                .geometry_objects
                .iter()
                .any(|object| object.id == object_id)
        {
            return Some(AuthoringTarget::GeometryObject(
                server_ctx.shared.curr_region,
                object_id,
            ));
        }

        if let Some(sector_id) = map.selected_sectors.first().copied()
            && let Some(sector) = map.find_sector(sector_id)
        {
            return Some(AuthoringTarget::Sector(
                server_ctx.shared.curr_region,
                sector.id,
                sector.creator_id,
            ));
        }

        if let Some(linedef_id) = map.selected_linedefs.first().copied()
            && let Some(linedef) = map.find_linedef(linedef_id)
        {
            return Some(AuthoringTarget::Linedef(
                server_ctx.shared.curr_region,
                linedef.id,
                linedef.creator_id,
            ));
        }

        match server_ctx.shared.pc {
            ProjectContext::Character(id)
            | ProjectContext::CharacterData(id)
            | ProjectContext::CharacterCode(id)
            | ProjectContext::CharacterPreviewRigging(id)
                if project.characters.contains_key(&id) =>
            {
                return Some(AuthoringTarget::CharacterTemplate(id));
            }
            ProjectContext::Item(id)
            | ProjectContext::ItemData(id)
            | ProjectContext::ItemCode(id)
                if project.items.contains_key(&id) =>
            {
                return Some(AuthoringTarget::ItemTemplate(id));
            }
            _ => {}
        }

        match server_ctx.shared.curr_region_content {
            ContentContext::ItemInstance(id) if region.items.contains_key(&id) => {
                return Some(AuthoringTarget::RegionItem(region.id, id));
            }
            ContentContext::CharacterInstance(id) if region.characters.contains_key(&id) => {
                return Some(AuthoringTarget::RegionCharacter(region.id, id));
            }
            ContentContext::Sector(creator_id) => {
                if let Some(sector) = map
                    .sectors
                    .iter()
                    .find(|sector| sector.creator_id == creator_id)
                {
                    return Some(AuthoringTarget::Sector(
                        server_ctx.shared.curr_region,
                        sector.id,
                        sector.creator_id,
                    ));
                }
            }
            _ => {}
        }

        match server_ctx.shared.curr_character {
            ContentContext::CharacterTemplate(id) if project.characters.contains_key(&id) => {
                return Some(AuthoringTarget::CharacterTemplate(id));
            }
            _ => {}
        }

        match server_ctx.shared.curr_item {
            ContentContext::ItemTemplate(id) if project.items.contains_key(&id) => {
                return Some(AuthoringTarget::ItemTemplate(id));
            }
            _ => {}
        }

        None
    }

    fn read_target_text(&self, project: &Project, target: AuthoringTarget) -> Option<String> {
        let text = match target {
            AuthoringTarget::Sector(_, id, _) => project
                .get_region(&target.region_id()?)?
                .map
                .find_sector(id)
                .map(|sector| sector.properties.get_str_default("data", "".into())),
            AuthoringTarget::Linedef(_, id, _) => project
                .get_region(&target.region_id()?)?
                .map
                .find_linedef(id)
                .map(|linedef| linedef.properties.get_str_default("data", "".into())),
            AuthoringTarget::GeometryObject(_, object_id) => project
                .get_region(&target.region_id()?)?
                .map
                .geometry_objects
                .iter()
                .find(|object| object.id == object_id)
                .map(|object| object.properties.get_str_default("data", "".into())),
            AuthoringTarget::RegionItem(r, id) => project
                .get_region(&r)?
                .items
                .get(&id)
                .map(|i| i.authoring.clone()),
            AuthoringTarget::RegionCharacter(r, id) => project
                .get_region(&r)?
                .characters
                .get(&id)
                .map(|i| i.authoring.clone()),
            AuthoringTarget::PrefabInstance(r, id) => project
                .get_region(&r)?
                .map
                .block_prop_instances
                .iter()
                .find(|i| i.id == id)
                .map(|i| i.overrides.get_str_default("authoring", "".into())),
            AuthoringTarget::CharacterTemplate(id) => project
                .characters
                .get(&id)
                .map(|character| character.authoring.clone()),
            AuthoringTarget::ItemTemplate(id) => {
                project.items.get(&id).map(|item| item.authoring.clone())
            }
            AuthoringTarget::PrefabAsset(id) => project
                .block_props
                .get(&id)
                .map(|asset| asset.authoring.clone()),
        }?;

        if text.trim().is_empty() {
            Some(self.template_for_target(target))
        } else {
            Some(text)
        }
    }

    fn target_display_title(&self, project: &Project, target: AuthoringTarget) -> String {
        match target {
            AuthoringTarget::Sector(_, id, _) => project
                .get_region(&target.region_id().unwrap())
                .and_then(|region| region.map.find_sector(id))
                .and_then(|sector| {
                    authoring_field(sector_authoring(sector).as_ref(), "title")
                        .map(|title| format!("{} ({title})", target.title()))
                        .or_else(|| (!sector.name.trim().is_empty()).then(|| sector.name.clone()))
                })
                .unwrap_or_else(|| target.title()),
            AuthoringTarget::Linedef(_, id, _) => project
                .get_region(&target.region_id().unwrap())
                .and_then(|region| region.map.find_linedef(id))
                .map(|linedef| linedef.name.clone())
                .filter(|name| !name.trim().is_empty())
                .unwrap_or_else(|| target.title()),
            AuthoringTarget::GeometryObject(_, object_id) => project
                .get_region(&target.region_id().unwrap())
                .and_then(|region| {
                    region
                        .map
                        .geometry_objects
                        .iter()
                        .find(|object| object.id == object_id)
                })
                .map(|object| object.name.clone())
                .filter(|name| !name.trim().is_empty())
                .unwrap_or_else(|| target.title()),
            AuthoringTarget::RegionItem(r, id) => project
                .get_region(&r)
                .and_then(|r| r.items.get(&id))
                .map(|i| i.name.clone())
                .unwrap_or_else(|| target.title()),
            AuthoringTarget::RegionCharacter(r, id) => project
                .get_region(&r)
                .and_then(|r| r.characters.get(&id))
                .map(|i| i.name.clone())
                .unwrap_or_else(|| target.title()),
            AuthoringTarget::PrefabInstance(r, id) => project
                .get_region(&r)
                .and_then(|r| r.map.block_prop_instances.iter().find(|i| i.id == id))
                .and_then(|i| project.block_props.get(&i.asset_id))
                .map(|a| a.name.clone())
                .unwrap_or_else(|| target.title()),
            AuthoringTarget::CharacterTemplate(id) => project
                .characters
                .get(&id)
                .map(|character| character.name.clone())
                .filter(|name| !name.trim().is_empty())
                .unwrap_or_else(|| target.title()),
            AuthoringTarget::ItemTemplate(id) => project
                .items
                .get(&id)
                .map(|item| item.name.clone())
                .filter(|name| !name.trim().is_empty())
                .unwrap_or_else(|| target.title()),
            AuthoringTarget::PrefabAsset(id) => project
                .block_props
                .get(&id)
                .map(|asset| asset.name.clone())
                .filter(|name| !name.trim().is_empty())
                .unwrap_or_else(|| target.title()),
        }
    }

    fn write_current(&self, project: &mut Project, server_ctx: &CreatorContext, text: String) {
        let Some(target) = self.current_target(project, server_ctx) else {
            return;
        };

        match target {
            AuthoringTarget::Sector(_, id, _) => {
                if let Some(region) = project.get_region_mut(&target.region_id().unwrap())
                    && let Some(sector) = region.map.find_sector_mut(id)
                {
                    sector.properties.set("data".into(), Value::Str(text));
                }
            }
            AuthoringTarget::Linedef(_, id, _) => {
                if let Some(region) = project.get_region_mut(&target.region_id().unwrap())
                    && let Some(linedef) = region.map.find_linedef_mut(id)
                {
                    linedef.properties.set("data".into(), Value::Str(text));
                }
            }
            AuthoringTarget::GeometryObject(_, object_id) => {
                if let Some(region) = project.get_region_mut(&target.region_id().unwrap())
                    && let Some(object) = region
                        .map
                        .geometry_objects
                        .iter_mut()
                        .find(|object| object.id == object_id)
                {
                    object.properties.set("data".into(), Value::Str(text));
                }
            }
            AuthoringTarget::RegionItem(r, id) => {
                if let Some(i) = project
                    .get_region_mut(&r)
                    .and_then(|r| r.items.get_mut(&id))
                {
                    i.authoring = text;
                }
            }
            AuthoringTarget::RegionCharacter(r, id) => {
                if let Some(i) = project
                    .get_region_mut(&r)
                    .and_then(|r| r.characters.get_mut(&id))
                {
                    i.authoring = text;
                }
            }
            AuthoringTarget::PrefabInstance(r, id) => {
                if let Some(i) = project
                    .get_region_mut(&r)
                    .and_then(|r| r.map.block_prop_instances.iter_mut().find(|i| i.id == id))
                {
                    i.overrides.set("authoring".into(), Value::Str(text));
                }
            }
            AuthoringTarget::CharacterTemplate(id) => {
                if let Some(character) = project.characters.get_mut(&id) {
                    character.authoring = text;
                }
            }
            AuthoringTarget::ItemTemplate(id) => {
                if let Some(item) = project.items.get_mut(&id) {
                    item.authoring = text;
                }
            }
            AuthoringTarget::PrefabAsset(id) => {
                if let Some(asset) = project.block_props.get_mut(&id) {
                    asset.authoring = text;
                }
            }
        }
    }

    fn refresh_from_selection(
        &mut self,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        project: &Project,
        server_ctx: &CreatorContext,
    ) {
        let target = self.current_target(project, server_ctx);
        self.apply_target_to_ui(target, ui, ctx, project);
    }

    fn refresh_from_content_item(
        &mut self,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        project: &Project,
        server_ctx: &CreatorContext,
        id: &TheId,
    ) {
        let target = self
            .target_from_content_item(project, server_ctx, id)
            .or_else(|| self.current_target(project, server_ctx));
        self.apply_target_to_ui(target, ui, ctx, project);
    }

    fn apply_target_to_ui(
        &mut self,
        target: Option<AuthoringTarget>,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        project: &Project,
    ) {
        let can_bind_resources = target.is_some_and(AuthoringTarget::supports_resource_binding);
        if !can_bind_resources || target.map(AuthoringTarget::entity_key) != self.current_entity {
            self.set_resources_expanded(false, ui, ctx);
        }
        if let Some(button) = ui.get_widget(TOGGLE_RESOURCES) {
            button.set_disabled(!can_bind_resources);
        }
        if let Ok(doc) = project.rules_catalogue_document() {
            let catalogue = doc.catalogue();
            for (id, domain, independent) in [
                ("Authoring Resource Profile", "resource_profiles", false),
                ("Authoring Resource Pool", "resource_pools", true),
            ] {
                if let Some(menu) = ui.get_drop_down_menu(id) {
                    let previous = menu.selected_text();
                    menu.clear_options();
                    let mut choices = Vec::new();
                    if independent {
                        choices.push("Independent".to_string());
                    }
                    choices.extend(catalogue.ids(domain));
                    if choices.is_empty() {
                        choices.push("No resource profiles".into());
                    }
                    for choice in &choices {
                        menu.add_option(choice.clone());
                    }
                    menu.set_selected_index(
                        choices.iter().position(|s| s == &previous).unwrap_or(0) as i32,
                    );
                }
            }
        }
        let text = target
            .and_then(|target| self.read_target_text(project, target))
            .unwrap_or_default();
        if let Some(editor) = ui.get_text_area_edit(EDITOR)
            && editor.text() != text
        {
            editor.set_text(text);
        }

        self.update_title(target, project, ui, ctx);
        self.current_entity = target.map(|target| target.entity_key());
        self.set_undo_state_to_ui(ctx);

        if let Some(edit) = ui.get_text_area_edit(EDITOR) {
            self.prev_state = Some(edit.get_state());
        } else {
            self.prev_state = None;
        }
    }

    fn update_title(
        &self,
        target: Option<AuthoringTarget>,
        project: &Project,
        ui: &mut TheUI,
        ctx: &mut TheContext,
    ) {
        let title = target
            .map(|target| {
                format!(
                    "{} {}",
                    fl!("authoring_title_prefix"),
                    self.target_display_title(project, target)
                )
            })
            .unwrap_or_else(|| fl!("authoring_select_prompt"));
        ui.set_widget_value("Authoring Dock Title", ctx, TheValue::Text(title));
    }

    fn set_resources_expanded(&mut self, expanded: bool, ui: &mut TheUI, ctx: &mut TheContext) {
        self.resources_expanded = expanded;
        if let Some(row) = ui.get_layout(RESOURCES) {
            row.limiter_mut().set_max_height(if expanded { ROW_HEIGHT } else { 0 });
        }
        if let Some(toolbar) = ui.get_widget(TOOLBAR) {
            toolbar.limiter_mut().set_max_height(if expanded {
                2 * ROW_HEIGHT
            } else {
                ROW_HEIGHT
            });
        }
        ctx.ui.invalidate_layout();
    }

    fn add_undo(&mut self, atom: CodeUndoAtom, ctx: &mut TheContext) {
        if let Some(entity_key) = self.current_entity {
            let undo = self
                .entity_undos
                .entry(entity_key)
                .or_insert_with(CodeUndo::new);
            undo.add(atom);
            if undo.stack.len() > self.max_undo {
                undo.stack.remove(0);
                undo.index -= 1;
            }
            self.set_undo_state_to_ui(ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project_with_selected_geometry_object() -> (Project, CreatorContext, Uuid) {
        let mut project = Project::default();
        let region = &mut project.regions[0];
        let region_id = region.id;
        let object = rusterix::GeometryObject::box_("Ancient Pillar", Vec3::zero(), Vec3::one());
        let object_id = object.id;
        region.map.geometry_objects.push(object);
        region.map.selected_geometry_objects = vec![object_id];

        let mut server_ctx = CreatorContext::default();
        server_ctx.shared.curr_region = region_id;
        server_ctx.shared.pc = ProjectContext::Region(region_id);
        (project, server_ctx, object_id)
    }

    #[test]
    fn resource_binding_uses_catalogue_and_survives_undo_redo_and_archive_reload() {
        let (mut project, mut server, object) = project_with_selected_geometry_object();
        let mut dock = AuthoringDock::new();
        let mut ctx = TheContext::new(1000, 700, 1.0);
        let mut ui = TheUI::new();
        if std::env::var_os("ELDIRON_RESOURCE_BINDING_SNAPSHOT").is_some() {
            ui.init(&mut ctx);
        }
        ui.canvas = dock.setup(&mut ctx);
        dock.activate(&mut ui, &mut ctx, &project, &mut server);
        ui.canvas.layout(1000, 700, &mut ctx);
        let title = *ui.get_widget("Authoring Dock Title").unwrap().dim();
        assert!(title.is_valid());
        assert!(!ui.get_widget("Authoring Resource Profile").unwrap().dim().is_valid());
        assert!(dock.handle_event(
            &TheEvent::StateChanged(TheId::named(TOGGLE_RESOURCES), TheWidgetState::Clicked),
            &mut ui,
            &mut ctx,
            &mut project,
            &mut server,
        ));
        ui.canvas.layout(1000, 700, &mut ctx);
        let profile = *ui.get_widget("Authoring Resource Profile").unwrap().dim();
        assert!(profile.is_valid() && profile.y >= title.y + title.height);
        let before = ui.get_text_area_edit(EDITOR).unwrap().text();
        let profiles = project
            .rules_catalogue_document()
            .unwrap()
            .catalogue()
            .ids("resource_profiles");
        let tree = profiles.iter().position(|s| s == "mature_tree").unwrap();
        ui.get_drop_down_menu("Authoring Resource Profile")
            .unwrap()
            .set_selected_index(tree as i32);
        assert!(dock.handle_event(
            &TheEvent::StateChanged(
                TheId::named("Authoring Bind Resource"),
                TheWidgetState::Clicked
            ),
            &mut ui,
            &mut ctx,
            &mut project,
            &mut server
        ));
        if let Ok(path) = std::env::var("ELDIRON_RESOURCE_BINDING_SNAPSHOT") {
            let mut pixels = vec![0; 1000 * 700 * 4];
            ui.draw(&mut pixels, &mut ctx);
            for id in [
                "Authoring Resource Profile",
                "Authoring Resource Pool",
                "Authoring Bind Resource",
            ] {
                let dim = *ui.get_widget(id).unwrap().dim();
                assert!(
                    dim.width > 50 && dim.height > 10,
                    "{id} is clipped: {dim:?}"
                );
            }
            std::fs::write(
                path,
                TheRGBABuffer::from(pixels, 1000, 700).to_png().unwrap(),
            )
            .unwrap();
        }
        let source = project.regions[0]
            .map
            .geometry_objects
            .iter()
            .find(|o| o.id == object)
            .unwrap()
            .properties
            .get_str("data")
            .unwrap()
            .to_string();
        assert_eq!(
            shared::rulesets::world_resources::binding(&source)
                .unwrap()
                .unwrap()
                .profile,
            "mature_tree"
        );
        dock.undo(&mut ui, &mut ctx, &mut project, &mut server);
        assert_eq!(
            project.regions[0]
                .map
                .geometry_objects
                .iter()
                .find(|o| o.id == object)
                .unwrap()
                .properties
                .get_str("data"),
            Some(before.as_str())
        );
        dock.redo(&mut ui, &mut ctx, &mut project, &mut server);
        let bytes = shared::project_io::encode_project(&project).unwrap();
        let restored = shared::project_io::decode_project(&bytes).unwrap();
        assert_eq!(
            restored.regions[0]
                .map
                .geometry_objects
                .iter()
                .find(|o| o.id == object)
                .unwrap()
                .properties
                .get_str("data"),
            Some(source.as_str())
        );
    }

    #[test]
    fn placed_item_authoring_is_local_and_needs_no_template() {
        let mut p = Project::default();
        let mut item = shared::item::Item::new();
        item.name = "West door".into();
        let id = item.id;
        let mut other = item.clone();
        other.id = Uuid::new_v4();
        let other_id = other.id;
        let region = &mut p.regions[0];
        region.items.insert(id, item);
        region.items.insert(other_id, other);
        region.map.selected_entity_item = Some(id);
        let mut ctx = CreatorContext::default();
        ctx.shared.curr_region = region.id;
        let dock = AuthoringDock::new();
        let target = AuthoringTarget::RegionItem(region.id, id);
        assert_eq!(dock.current_target(&p, &ctx), Some(target));
        let text = r#"description = "An old door.""#.to_string();
        dock.write_current(&mut p, &ctx, text.clone());
        assert_eq!(dock.read_target_text(&p, target), Some(text));
        assert!(p.items.is_empty());
        assert!(p.regions[0].items[&other_id].authoring.is_empty());
        assert_eq!(dock.target_display_title(&p, target), "West door");
        ctx.shared.pc = ProjectContext::RegionItemInstance(ctx.shared.curr_region, id);
        p.regions[0].map.selected_entity_item = None;
        assert_eq!(dock.current_target(&p, &ctx), Some(target));
    }

    #[test]
    fn selected_geometry_object_is_an_authoring_target() {
        let (project, server_ctx, object_id) = project_with_selected_geometry_object();
        let dock = AuthoringDock::new();

        assert_eq!(
            dock.current_target(&project, &server_ctx),
            Some(AuthoringTarget::GeometryObject(
                server_ctx.shared.curr_region,
                object_id
            ))
        );
    }

    #[test]
    fn geometry_object_authoring_uses_its_data_property() {
        let (mut project, server_ctx, object_id) = project_with_selected_geometry_object();
        let dock = AuthoringDock::new();
        let target = AuthoringTarget::GeometryObject(server_ctx.shared.curr_region, object_id);

        assert_eq!(
            dock.read_target_text(&project, target),
            Some(dock.template_for_target(target))
        );

        let authored = "title = \"Pillar\"\ndescription = \"Weathered stone.\"\n".to_string();
        dock.write_current(&mut project, &server_ctx, authored.clone());

        assert_eq!(dock.read_target_text(&project, target), Some(authored));
        assert_eq!(
            dock.target_display_title(&project, target),
            "Ancient Pillar"
        );
    }

    #[test]
    fn selected_linked_prefab_instance_has_local_authoring() {
        let mut project = Project::default();
        let region_id = project.regions[0].id;
        let source = rusterix::GeometryObject::box_("Source", Vec3::zero(), Vec3::one());
        let asset = rusterix::BlockPropAsset::new_authored("Linked Pillar", vec![source]);
        let asset_id = asset.id;
        project.block_props.insert(asset_id, asset);

        let instance = rusterix::BlockPropInstance::new(asset_id);
        let instance_id = instance.id;
        project.regions[0].map.block_prop_instances.push(instance);
        project.regions[0].map.selected_block_prop_instances = vec![instance_id];

        let mut server_ctx = CreatorContext::default();
        server_ctx.shared.curr_region = region_id;
        let dock = AuthoringDock::new();

        assert_eq!(
            dock.current_target(&project, &server_ctx),
            Some(AuthoringTarget::PrefabInstance(region_id, instance_id))
        );

        let authored = "title = \"Pillar\"\ndescription = \"Shared.\"\n".to_string();
        dock.write_current(&mut project, &server_ctx, authored.clone());
        assert!(project.block_props[&asset_id].authoring.is_empty());
        assert_eq!(
            project.regions[0].map.block_prop_instances[0]
                .overrides
                .get_str("authoring"),
            Some(authored.as_str())
        );
    }
}
