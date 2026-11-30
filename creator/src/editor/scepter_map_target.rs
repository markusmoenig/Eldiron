use super::scepter_authoring::parse_id;
use super::*;
use eldiron_scepter::{MapSelection, ProjectObjectKind, ProjectObjectRef};
use serde_json::{Value as Json, json};

pub(super) fn set_selection(map: &mut Map, command: &MapSelection) -> Result<(), String> {
    if command
        .sectors
        .iter()
        .any(|id| map.find_sector(*id).is_none())
        || command
            .vertices
            .iter()
            .any(|id| map.find_vertex(*id).is_none())
        || command
            .linedefs
            .iter()
            .any(|id| map.find_linedef(*id).is_none())
    {
        return Err("Selection includes a missing sector, vertex or line".into());
    }
    let object = |id: &str| {
        let id = parse_id(id)?;
        map.geometry_objects
            .iter()
            .find(|object| object.id == id)
            .ok_or_else(|| format!("Geometry object not found: {id}"))
    };
    let mut objects = command
        .geometry
        .iter()
        .map(|id| object(id).map(|object| object.id))
        .collect::<Result<Vec<_>, _>>()?;
    let faces = command
        .faces
        .iter()
        .map(|(id, index)| {
            let object = object(id)?;
            object
                .faces
                .get(*index)
                .ok_or("Geometry face index does not exist")?;
            Ok::<_, String>((object.id, *index))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let vertices = command
        .geometry_vertices
        .iter()
        .map(|(id, index)| {
            let object = object(id)?;
            object
                .vertices
                .get(*index)
                .ok_or("Geometry vertex index does not exist")?;
            Ok::<_, String>((object.id, *index))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let edges = command
        .edges
        .iter()
        .map(|(id, a, b)| {
            let object = object(id)?;
            if !object.faces.iter().any(|face| {
                face.indices
                    .iter()
                    .zip(face.indices.iter().cycle().skip(1))
                    .any(|(x, y)| (x == a && y == b) || (x == b && y == a))
            }) {
                return Err("Geometry edge does not exist".into());
            }
            Ok((object.id, (*a).min(*b), (*a).max(*b)))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let mode = match (!faces.is_empty(), !vertices.is_empty(), !edges.is_empty()) {
        (false, false, false) => 0,
        (true, false, false) => 1,
        (false, true, false) => 2,
        (false, false, true) => 3,
        _ => return Err("Select one kind of geometry component at a time".into()),
    };
    for id in faces
        .iter()
        .map(|(id, _)| *id)
        .chain(vertices.iter().map(|(id, _)| *id))
        .chain(edges.iter().map(|(id, _, _)| *id))
    {
        if !objects.contains(&id) {
            objects.push(id);
        }
    }
    map.clear_selection();
    map.selected_sectors.clone_from(&command.sectors);
    map.selected_vertices.clone_from(&command.vertices);
    map.selected_linedefs.clone_from(&command.linedefs);
    map.selected_geometry_objects = objects;
    map.selected_geometry_faces = faces;
    map.selected_geometry_vertices = vertices;
    map.selected_geometry_surface_segments = edges;
    map.geometry_selection_mode = mode;
    Ok(())
}

impl Editor {
    pub(super) fn scepter_map_get(&self, target: ProjectObjectRef) -> Result<Json, String> {
        let project = &self.documents.project;
        let id = parse_id(&target.id)?;
        match target.kind {
            ProjectObjectKind::Screen => {
                let screen = project.screens.get(&id).ok_or("Screen not found")?;
                Ok(json!({"target":target,"settings":screen.settings,"map":screen.map}))
            }
            ProjectObjectKind::Prefab => {
                let asset = project.block_props.get(&id).ok_or("Prefab not found")?;
                let active = if self.server_ctx.shared.pc == ProjectContext::Prefab(id) {
                    project.prefab_editor_map.as_ref()
                } else {
                    None
                };
                let read_map;
                let (map, ownership) = if let Some(map) = active {
                    (map, project.prefab_editor_part_by_object.clone())
                } else {
                    let (map, ownership) = crate::block_props::prefab_source_map(asset);
                    read_map = map;
                    (&read_map, ownership)
                };
                Ok(json!({"target":target,"map":map,"part_by_object":ownership}))
            }
            _ => Err(
                "map.get accepts screen and prefab targets. Use region.snapshot for regions".into(),
            ),
        }
    }

    pub(super) fn scepter_map_select(
        &mut self,
        command: MapSelection,
        ui: &mut TheUI,
        ctx: &mut TheContext,
    ) -> Result<Json, String> {
        let id = parse_id(&command.target.id)?;
        let project = &self.documents.project;
        let mut staged =
            match command.target.kind {
                ProjectObjectKind::Screen => project
                    .screens
                    .get(&id)
                    .ok_or("Screen not found")?
                    .map
                    .clone(),
                ProjectObjectKind::Prefab => {
                    let asset = project.block_props.get(&id).ok_or("Prefab not found")?;
                    if self.server_ctx.shared.pc == ProjectContext::Prefab(id) {
                        project
                            .prefab_editor_map
                            .clone()
                            .ok_or("Prefab editor is not open")?
                    } else {
                        crate::block_props::prefab_source_map(asset).0
                    }
                }
                _ => return Err(
                    "map.select accepts screen and prefab targets. Use editor.select for regions"
                        .into(),
                ),
            };
        set_selection(&mut staged, &command)?;
        self.scepter_select_object(command.target, ui, ctx)?;
        let map = self
            .documents
            .project
            .get_map_mut(&self.server_ctx.shared)
            .ok_or("Target editor map is unavailable")?;
        map.clear_selection();
        map.selected_sectors = staged.selected_sectors;
        map.selected_vertices = staged.selected_vertices;
        map.selected_linedefs = staged.selected_linedefs;
        map.selected_geometry_objects = staged.selected_geometry_objects;
        map.selected_geometry_faces = staged.selected_geometry_faces;
        map.selected_geometry_vertices = staged.selected_geometry_vertices;
        map.selected_geometry_surface_segments = staged.selected_geometry_surface_segments;
        map.geometry_selection_mode = staged.geometry_selection_mode;
        ctx.ui.send(TheEvent::Custom(
            TheId::named("Map Selection Changed"),
            TheValue::Empty,
        ));
        self.server_ctx
            .tools
            .write()
            .update_geometry_overlay_3d(&mut self.documents.project, &mut self.server_ctx);
        ctx.ui.invalidate_paint();
        Ok(self.scepter_context(ui))
    }
}
