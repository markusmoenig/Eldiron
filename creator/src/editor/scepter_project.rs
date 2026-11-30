//! Typed access to project-tree objects through Creator's native selection and undo paths.
use super::*;
use eldiron_scepter::{
    ProjectObjectCreate, ProjectObjectKind as Kind, ProjectObjectRef, ProjectObjectRename,
    ProjectObjects,
};
use serde_json::{Value as Json, json};

impl Editor {
    pub(super) fn scepter_project_objects(&self, query: ProjectObjects) -> Json {
        let project = &self.documents.project;
        let mut objects = Vec::new();
        macro_rules! extend {
            ($kind:ident, $objects:expr) => {
                if query.kind.is_none_or(|kind| kind == Kind::$kind) {
                    objects.extend(
                        $objects.map(|object| (Kind::$kind, object.id, object.name.as_str())),
                    );
                }
            };
        }
        extend!(Region, project.regions.iter());
        extend!(Character, project.characters.values());
        extend!(Item, project.items.values());
        extend!(Screen, project.screens.values());
        extend!(Avatar, project.avatars.values());
        extend!(Tileset, project.tilemaps.iter());
        extend!(Asset, project.assets.values());
        extend!(Prefab, project.block_props.values());
        let count = objects.len();
        let offset = query.offset.min(count);
        let end = offset
            .saturating_add(query.limit.unwrap_or(128).clamp(1, 256))
            .min(count);
        let objects = objects[offset..end]
            .iter()
            .map(|(kind, id, name)| json!({"kind":kind,"id":id,"name":name}))
            .collect::<Vec<_>>();
        json!({"objects":objects,"total":count,"offset":offset,"next_offset":(end < count).then_some(end)})
    }

    pub(super) fn scepter_read_object(&self, target: ProjectObjectRef) -> Result<Json, String> {
        let object = Object::resolve(&self.documents.project, &target)?;
        let details = match object {
            Object::Region(_, region) => {
                json!({"name":region.name,"settings_toml":region.config,"map_id":region.map.id})
            }
            Object::Character(_, character) => {
                json!({"name":character.name,"data_toml":character.data,"source":character.source,"authoring_toml":character.authoring})
            }
            Object::Item(_, item) => {
                json!({"name":item.name,"data_toml":item.data,"source":item.source,"authoring_toml":item.authoring})
            }
            Object::Screen(_, screen) => {
                json!({"name":screen.name,"settings_toml":screen.settings,"map_id":screen.map.id,"sectors":screen.map.sectors})
            }
            Object::Avatar(_, avatar) => {
                json!({"name":avatar.name,"animations":avatar.animations.iter().map(|a| json!({"id":a.id,"name":a.name})).collect::<Vec<_>>()})
            }
            Object::Tileset(_, source) => {
                return self.scepter_tileset_inspect(Some(&source.id.to_string()));
            }
            Object::Asset(_, asset) => {
                json!({"name":asset.name,"asset_type":match &asset.buffer { AssetBuffer::Empty => "empty", AssetBuffer::Image(_) => "image", AssetBuffer::Font(_) => "font", AssetBuffer::Audio(_) => "audio" }})
            }
            Object::Prefab(prefab) => json!({"name":prefab.name,"packaged_prefab":prefab}),
        };
        Ok(json!({"target":target,"object":details}))
    }

    pub(super) fn scepter_select_object(
        &mut self,
        target: ProjectObjectRef,
        ui: &mut TheUI,
        ctx: &mut TheContext,
    ) -> Result<Json, String> {
        let object = Object::resolve(&self.documents.project, &target)?;
        let selection = object.context();
        if self.server_ctx.shared.pc == selection {
            return Ok(json!({"selected": target,"context":self.scepter_view(ui)}));
        }
        if self.server_ctx.shared.pc.is_prefab() {
            self.server_ctx.docks.write().minimize(
                ui,
                ctx,
                &self.documents.project,
                &mut self.server_ctx,
            );
        }
        if let Object::Prefab(prefab) = object {
            self.server_ctx.shared.curr_block_asset_id = Some(prefab.id);
            self.server_ctx.shared.curr_block_asset_name = Some(prefab.name.clone());
            let mut docks = self.server_ctx.docks.write();
            docks.set_dock(
                "Prefabs".into(),
                ui,
                ctx,
                &self.documents.project,
                &mut self.server_ctx,
            );
            if docks.dock == "Prefabs" {
                docks.edit_maximize(ui, ctx, &mut self.documents.project, &mut self.server_ctx);
            }
        } else {
            crate::undo::project_helper::set_project_context(
                ctx,
                ui,
                &self.documents.project,
                &mut self.server_ctx,
                selection,
            );
            if let ProjectContext::Screen(id) = selection {
                self.sidebar.apply_screen(ui, ctx, self.documents.project.screens.get(&id));
                if let Some(mut runtime) = self.server_ctx.reference.existing_mut() {
                    runtime.set_dirty();
                }
            }
            if let ProjectContext::Region(id) = selection {
                self.sidebar
                    .apply_region(ui, ctx, Some(id), &mut self.documents.project);
                let _ = crate::utils::update_region_settings(
                    &mut self.documents.project,
                    &mut self.server_ctx,
                );
            }
        }
        if self.server_ctx.shared.pc != selection {
            return Err("Creator could not select the project object".into());
        }
        Ok(json!({"selected": target,"context":self.scepter_view(ui)}))
    }

    pub(super) fn scepter_create_object(
        &mut self,
        command: ProjectObjectCreate,
        ui: &mut TheUI,
        ctx: &mut TheContext,
    ) -> Result<Json, String> {
        let name = project_name(command.name)?;
        let (id, atom) = match command.kind {
            Kind::Region => {
                let mut object = Sidebar::new_region();
                object.name = name;
                (object.id, ProjectUndoAtom::AddRegion(object))
            }
            Kind::Character => {
                let object = Character {
                    name,
                    ..Default::default()
                };
                (object.id, ProjectUndoAtom::AddCharacter(object))
            }
            Kind::Item => {
                let object = Item {
                    name,
                    ..Default::default()
                };
                (object.id, ProjectUndoAtom::AddItem(object))
            }
            Kind::Screen => {
                let object = Screen {
                    name,
                    ..Default::default()
                };
                (object.id, ProjectUndoAtom::AddScreen(object))
            }
            Kind::Avatar => {
                let object = Avatar {
                    name,
                    ..Default::default()
                };
                (object.id, ProjectUndoAtom::AddAvatar(object))
            }
            Kind::Tileset | Kind::Prefab | Kind::Asset => {
                return Err("This kind is created from source content in Creator".into());
            }
        };
        self.scepter_apply_object_atom(atom, ui, ctx)?;
        Ok(json!({"created":{"kind":command.kind,"id":id},"undo_steps":1}))
    }

    pub(super) fn scepter_rename_object(
        &mut self,
        command: ProjectObjectRename,
        ui: &mut TheUI,
        ctx: &mut TheContext,
    ) -> Result<Json, String> {
        let name = project_name(command.name)?;
        let object = Object::resolve(&self.documents.project, &command.target)?;
        let atom = match object {
            Object::Region(_, object) => {
                ProjectUndoAtom::RenameRegion(object.id, object.name.clone(), name.clone())
            }
            Object::Character(_, object) => {
                ProjectUndoAtom::RenameCharacter(object.id, object.name.clone(), name.clone())
            }
            Object::Item(_, object) => {
                ProjectUndoAtom::RenameItem(object.id, object.name.clone(), name.clone())
            }
            Object::Screen(_, object) => {
                ProjectUndoAtom::RenameScreen(object.id, object.name.clone(), name.clone())
            }
            Object::Avatar(_, object) => {
                ProjectUndoAtom::RenameAvatar(object.id, object.name.clone(), name.clone())
            }
            Object::Tileset(_, object) => {
                ProjectUndoAtom::RenameTilemap(object.id, object.name.clone(), name.clone())
            }
            Object::Asset(_, object) => {
                ProjectUndoAtom::RenameAsset(object.id, object.name.clone(), name.clone())
            }
            Object::Prefab(object) => {
                let mut project = self.documents.project.clone();
                project.block_props[&object.id].name = name.clone();
                self.scepter_prefab_atom("Rename Prefab", project)
            }
        };
        self.scepter_apply_object_atom(atom, ui, ctx)?;
        Ok(json!({"target":command.target,"name":name,"undo_steps":1}))
    }

    pub(super) fn scepter_remove_object(
        &mut self,
        target: ProjectObjectRef,
        ui: &mut TheUI,
        ctx: &mut TheContext,
    ) -> Result<Json, String> {
        let object = Object::resolve(&self.documents.project, &target)?;
        let atom = match object {
            Object::Region(index, object) => ProjectUndoAtom::RemoveRegion(index, object.clone()),
            Object::Character(index, object) => {
                ProjectUndoAtom::RemoveCharacter(index, object.clone())
            }
            Object::Item(index, object) => ProjectUndoAtom::RemoveItem(index, object.clone()),
            Object::Screen(index, object) => ProjectUndoAtom::RemoveScreen(index, object.clone()),
            Object::Avatar(index, object) => ProjectUndoAtom::RemoveAvatar(index, object.clone()),
            Object::Tileset(index, object) => ProjectUndoAtom::RemoveTilemap(index, object.clone()),
            Object::Asset(index, object) => ProjectUndoAtom::RemoveAsset(index, object.clone()),
            Object::Prefab(object) => {
                let id = object.id;
                let mut project = self.documents.project.clone();
                crate::block_props::delete_unused_block_prop(&mut project, id)?;
                if self.server_ctx.shared.pc == ProjectContext::Prefab(id) {
                    self.server_ctx.docks.write().minimize(
                        ui,
                        ctx,
                        &self.documents.project,
                        &mut self.server_ctx,
                    );
                }
                self.scepter_prefab_atom("Remove Prefab", project)
            }
        };
        self.scepter_apply_object_atom(atom, ui, ctx)?;
        Ok(json!({"removed":target,"undo_steps":1}))
    }

    fn scepter_apply_object_atom(
        &mut self,
        atom: ProjectUndoAtom,
        ui: &mut TheUI,
        ctx: &mut TheContext,
    ) -> Result<(), String> {
        if ui.get_tree_layout("Project Tree").is_none() {
            return Err("Creator's project tree has not been initialized".into());
        }
        let prefab_edit = matches!(atom, ProjectUndoAtom::ProjectEdit(..));
        atom.redo(&mut self.documents.project, ui, ctx, &mut self.server_ctx);
        if prefab_edit {
            ctx.ui.send(TheEvent::Custom(
                TheId::named(crate::docks::blocks::BLOCKS_DOCK_SYNC_EVENT),
                TheValue::Empty,
            ));
        }
        self.server_ctx.history.write().add_undo(atom, ctx);
        ctx.ui.invalidate_layout();
        Ok(())
    }

    fn scepter_prefab_atom(&self, label: &str, project: Project) -> ProjectUndoAtom {
        ProjectUndoAtom::ProjectEdit(
            label.into(),
            Box::new(self.documents.project.clone()),
            Box::new(project),
        )
    }
}

enum Object<'a> {
    Region(usize, &'a Region),
    Character(usize, &'a Character),
    Item(usize, &'a Item),
    Screen(usize, &'a Screen),
    Avatar(usize, &'a Avatar),
    Tileset(usize, &'a Tilemap),
    Asset(usize, &'a Asset),
    Prefab(&'a rusterix::BlockPropAsset),
}

impl<'a> Object<'a> {
    fn resolve(project: &'a Project, target: &ProjectObjectRef) -> Result<Self, String> {
        let id = super::scepter_authoring::parse_id(&target.id)?;
        let object = match target.kind {
            Kind::Region => project
                .regions
                .iter()
                .enumerate()
                .find(|(_, object)| object.id == id)
                .map(|(index, object)| Self::Region(index, object)),
            Kind::Character => project
                .characters
                .get_full(&id)
                .map(|(index, _, object)| Self::Character(index, object)),
            Kind::Item => project
                .items
                .get_full(&id)
                .map(|(index, _, object)| Self::Item(index, object)),
            Kind::Screen => project
                .screens
                .get_full(&id)
                .map(|(index, _, object)| Self::Screen(index, object)),
            Kind::Avatar => project
                .avatars
                .get_full(&id)
                .map(|(index, _, object)| Self::Avatar(index, object)),
            Kind::Tileset => project
                .tilemaps
                .iter()
                .enumerate()
                .find(|(_, object)| object.id == id)
                .map(|(index, object)| Self::Tileset(index, object)),
            Kind::Asset => project
                .assets
                .get_full(&id)
                .map(|(index, _, object)| Self::Asset(index, object)),
            Kind::Prefab => project.block_props.get(&id).map(Self::Prefab),
        };
        object.ok_or_else(|| format!("No {:?} object with that ID in this project", target.kind))
    }

    fn context(&self) -> ProjectContext {
        match self {
            Self::Region(_, object) => ProjectContext::Region(object.id),
            Self::Character(_, object) => ProjectContext::Character(object.id),
            Self::Item(_, object) => ProjectContext::Item(object.id),
            Self::Screen(_, object) => ProjectContext::Screen(object.id),
            Self::Avatar(_, object) => ProjectContext::Avatar(object.id),
            Self::Tileset(_, object) => ProjectContext::Tilemap(object.id),
            Self::Asset(_, object) => ProjectContext::Asset(object.id),
            Self::Prefab(object) => ProjectContext::Prefab(object.id),
        }
    }
}

fn project_name(name: String) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() || name.len() > 256 || name.chars().any(char::is_control) {
        return Err("Supply a non-empty name of at most 256 bytes".into());
    }
    Ok(name.to_owned())
}

#[cfg(all(
    test,
    any(target_os = "macos", target_os = "windows", target_os = "linux")
))]
mod tests {
    use super::*;
    use eldiron_scepter::ScepterRequest;
    use std::sync::{Arc, atomic::AtomicBool};

    fn execute(editor: &mut Editor, ui: &mut TheUI, ctx: &mut TheContext, call: Json) -> Json {
        let mut request: ScepterRequest = serde_json::from_value(call).unwrap();
        request
            .session
            .get_or_insert_with(|| editor.scepter_session());
        request
            .revision
            .get_or_insert_with(|| editor.scepter_revision());
        let job = Arc::new(crate::scepter::jobs::Job::for_assistant(Arc::new(
            AtomicBool::new(false),
        )));
        assert!(job.begin());
        editor.scepter_execute(request, job.clone(), ui, ctx);
        job.response(std::time::Duration::ZERO)
    }

    #[cfg(feature = "native-render")]
    #[test]
    #[ignore = "requires Creator's native GPU for the mounted editor"]
    fn assistant_authoring_commands_update_mounted_editor_and_undo() {
        fn undo(editor: &mut Editor, ui: &mut TheUI, ctx: &mut TheContext) {
            ctx.ui.send(TheEvent::StateChanged(TheId::named("Undo"), TheWidgetState::Clicked));
            // The retained graph issues a second editor event for its focused
            // document. Pump the same event bridge the platform loop uses.
            for _ in 0..2 {
                ui.prepare_paint_layout(ctx);
                ui.process_events(ctx);
                editor.update_ui(ui, ctx);
            }
        }

        let mut project = Project::default();
        let screen = Screen::new();
        let screen_id = screen.id;
        project.screens.insert(screen_id, screen);
        let object = rusterix::GeometryObject::box_from_bounds("Post", Vec3::zero(), Vec3::one());
        let object_id = object.id;
        let prefab = rusterix::BlockPropAsset::new_authored("Post", vec![object]);
        let prefab_id = prefab.id;
        project.block_props.insert(prefab.id, prefab);
        let mut editor = Editor::with_project(project);
        editor.bind_native_reference_context(
            pollster::block_on(renderkit::GpuContext::headless()).unwrap(),
        );
        let mut ui = TheUI::new();
        let mut ctx = TheContext::new(1200, 800, 1.0);
        ctx.framebuffer_width = 1200;
        ctx.framebuffer_height = 800;
        ui.init(&mut ctx);
        ctx.ui.command_paint = true;
        ui.canvas.root = true;
        ui.canvas.set_dim(TheDim::sized(1200, 800), &mut ctx);
        editor.init_ui(&mut ui, &mut ctx);
        ui.prepare_paint_layout(&mut ctx);

        let read_graph = json!({"command":"graph.get","params":{"owner":"behavior/world"}});
        let baseline = execute(&mut editor, &mut ui, &mut ctx, read_graph.clone());
        assert_eq!(baseline["ok"], true, "{baseline}");
        let graph = execute(&mut editor, &mut ui, &mut ctx, json!({
            "command":"graph.add_node",
            "params":{"target":{"owner":"behavior/world"},"definition":"event","position":[20,30]}
        }));
        assert_eq!(graph["ok"], true, "{graph}");
        assert_eq!(editor.server_ctx.docks.read().dock, "Nodes");
        assert_eq!(editor.server_ctx.shared.pc, ProjectContext::WorldCode);
        undo(&mut editor, &mut ui, &mut ctx);
        let restored = execute(&mut editor, &mut ui, &mut ctx, read_graph);
        assert_eq!(restored["ok"], true, "{restored}");
        assert_eq!(restored["document"], baseline["document"]);

        let screen = execute(&mut editor, &mut ui, &mut ctx, json!({
            "command":"screen.edit","params":{"id":screen_id,"edits":[
                {"op":"add_widget","name":"Inventory","polygon":[[1,1],[4,1],[4,3],[1,3]]}
            ]}
        }));
        assert_eq!(screen["ok"], true, "{screen}");
        assert_eq!(editor.server_ctx.shared.curr_screen, screen_id);
        assert_eq!(editor.documents.project.get_map(&editor.server_ctx.shared).unwrap().sectors[0].name, "Inventory");
        let select = execute(&mut editor, &mut ui, &mut ctx, json!({
            "command":"map.select","params":{"target":{"kind":"screen","id":screen_id},"sectors":[screen["results"][0]["sector"]]}
        }));
        assert_eq!(select["ok"], true, "{select}");
        undo(&mut editor, &mut ui, &mut ctx);
        assert!(editor.documents.project.screens[&screen_id].map.sectors.is_empty());

        let prefab = execute(&mut editor, &mut ui, &mut ctx, json!({
            "command":"prefab.edit","params":{"id":prefab_id,"edits":[
                {"op":"transform_geometry","objects":[object_id],"translation":[4,0,0]}
            ]}
        }));
        assert_eq!(prefab["ok"], true, "{prefab}");
        assert_eq!(editor.server_ctx.shared.pc, ProjectContext::Prefab(prefab_id));
        assert_eq!(editor.documents.project.get_map(&editor.server_ctx.shared).unwrap().geometry_objects[0].transform[3][0], 4.);
        undo(&mut editor, &mut ui, &mut ctx);
        assert_eq!(editor.documents.project.get_map(&editor.server_ctx.shared).unwrap().geometry_objects[0].transform[3][0], 0.);
    }

    #[test]
    #[ignore = "requires a GPU for Creator's native project-tree selection and scene refresh"]
    fn assistant_can_create_select_edit_and_undo_non_map_objects() {
        let mut editor = Editor::with_project(Project::default());
        #[cfg(feature = "native-render")]
        editor.bind_native_reference_context(
            pollster::block_on(renderkit::GpuContext::headless()).unwrap(),
        );
        let mut ui = TheUI::new();
        let mut ctx = TheContext::new(1000, 700, 1.0);
        ui.init(&mut ctx);
        editor
            .sidebar
            .init_ui(&mut ui, &mut ctx, &mut editor.server_ctx);
        let character = execute(
            &mut editor,
            &mut ui,
            &mut ctx,
            json!({
                "command":"project.create_object","params":{"kind":"character","name":"Innkeeper"}
            }),
        );
        assert_eq!(character["ok"], true, "{character}");
        let target = &character["created"];
        let id = Uuid::parse_str(target["id"].as_str().unwrap()).unwrap();
        assert_eq!(editor.documents.project.characters[&id].name, "Innkeeper");
        let screen = execute(
            &mut editor,
            &mut ui,
            &mut ctx,
            json!({
                "command":"project.create_object","params":{"kind":"screen","name":"Inn"}
            }),
        );
        assert_eq!(screen["ok"], true, "{screen}");
        let list = execute(
            &mut editor,
            &mut ui,
            &mut ctx,
            json!({"command":"project.objects","params":{"kind":"character"}}),
        );
        assert!(
            list["objects"]
                .as_array()
                .unwrap()
                .iter()
                .any(|o| o["id"] == target["id"])
        );
        let read = execute(
            &mut editor,
            &mut ui,
            &mut ctx,
            json!({"command":"project.read_object","params":target}),
        );
        assert_eq!(read["object"]["name"], "Innkeeper");
        let selected = execute(
            &mut editor,
            &mut ui,
            &mut ctx,
            json!({"command":"project.select_object","params":target}),
        );
        assert_eq!(selected["ok"], true, "{selected}");
        assert_eq!(editor.server_ctx.shared.pc, ProjectContext::Character(id));
        let rename = execute(
            &mut editor,
            &mut ui,
            &mut ctx,
            json!({"command":"project.rename_object","params":{"target":target,"name":"Mira"}}),
        );
        assert_eq!(rename["ok"], true, "{rename}");
        assert_eq!(editor.documents.project.characters[&id].name, "Mira");
        let undo = execute(
            &mut editor,
            &mut ui,
            &mut ctx,
            json!({"command":"project.undo"}),
        );
        assert_eq!(undo["ok"], true, "{undo}");
        assert_eq!(editor.documents.project.characters[&id].name, "Innkeeper");
        let session = editor.scepter_session();
        editor.documents.install(Project::default(), None, true);
        let stale = execute(
            &mut editor,
            &mut ui,
            &mut ctx,
            json!({"command":"project.remove_object","session":session,"params":target}),
        );
        assert_eq!(stale["http_status"], 409, "{stale}");
    }

    #[test]
    fn assistant_can_import_inspect_and_undo_project_tiles() {
        let mut project = Project::default();
        let mut source = Tilemap::default();
        source.name = "Torch source".into();
        source.grid_size = 8;
        source.buffer = TheRGBABuffer::from([180, 140, 80, 255].repeat(16 * 16), 16, 16);
        let id = source.id;
        project.add_tilemap(source);
        let mut editor = Editor::with_project(project);
        let mut ui = TheUI::new();
        let mut ctx = TheContext::new(1000, 700, 1.0);
        let probe = execute(
            &mut editor,
            &mut ui,
            &mut ctx,
            json!({"command":"tileset.list_unimported","params":{"tileset":id,"limit":2}}),
        );
        assert_eq!(probe["cells"], json!([[0, 0], [1, 0]]));
        assert_eq!(probe["next_offset"], 2);
        let fail = execute(
            &mut editor,
            &mut ui,
            &mut ctx,
            json!({"command":"tileset.import_batch","params":{"tileset":id,"imports":[
                {"kind":"tile","cell":[0,0]}, {"kind":"anim","cells":[[0,0],[2,2]]}
            ]}}),
        );
        assert_eq!(fail["ok"], false);
        assert!(
            editor
                .documents
                .project
                .get_tilemap(id)
                .unwrap()
                .tiles
                .is_empty()
        );
        let added = execute(
            &mut editor,
            &mut ui,
            &mut ctx,
            json!({"command":"tileset.import_anim","params":{"tileset":id,
                "cells":[[0,0],[1,0]],"meta":{"alias":"Torch","role":"Dungeon","blocking":true}
            }}),
        );
        assert_eq!(added["ok"], true, "{added}");
        let tile_id = added["imports"][0]["tiles"][0].as_str().unwrap();
        let tile = &editor.documents.project.tiles[&Uuid::parse_str(tile_id).unwrap()];
        assert_eq!(tile.alias, "Torch");
        assert_eq!(tile.textures.len(), 2);
        let sheet = execute(
            &mut editor,
            &mut ui,
            &mut ctx,
            json!({"command":"tile.contact_sheet","params":{"tiles":[{"id":tile_id}]}}),
        );
        assert!(
            sheet["preview"]["png_base64"]
                .as_str()
                .unwrap()
                .starts_with("iVBORw0")
        );
        let unimported = execute(
            &mut editor,
            &mut ui,
            &mut ctx,
            json!({"command":"tileset.list_unimported","params":{"tileset":id}}),
        );
        assert_eq!(unimported["cells"], json!([[0, 1], [1, 1]]));
        let undo = execute(
            &mut editor,
            &mut ui,
            &mut ctx,
            json!({"command":"project.undo"}),
        );
        assert_eq!(undo["ok"], true, "{undo}");
        assert!(
            editor
                .documents
                .project
                .get_tilemap(id)
                .unwrap()
                .tiles
                .is_empty()
        );
        assert!(
            !editor
                .documents
                .project
                .tiles
                .contains_key(&Uuid::parse_str(tile_id).unwrap())
        );
    }
}
