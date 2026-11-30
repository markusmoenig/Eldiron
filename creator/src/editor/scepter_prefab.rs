use super::scepter_authoring::parse_id;
use super::*;
use eldiron_scepter::{PrefabGraphTarget, ProjectObjectKind, ProjectObjectRef};
use serde_json::{Value as Json, json};
use shared::prefab_graph::{self, PrefabGraphWorkspace, PrefabSourceKey};

impl Editor {
    pub(super) fn scepter_prefab_graph_get(
        &self,
        target: PrefabGraphTarget,
    ) -> Result<Json, String> {
        let id = parse_id(&target.id)?;
        let project = &self.documents.project;
        let asset = project.block_props.get(&id).ok_or("Prefab not found")?;
        let part = target
            .part
            .as_deref()
            .map(parse_id)
            .transpose()?
            .or_else(|| asset.parts.first().map(|part| part.id));
        let mut workspace = PrefabGraphWorkspace::default();
        let document = if let Some(part) = part {
            Some(
                workspace
                    .load(project, PrefabSourceKey { asset: id, part }, false)
                    .map_err(|error| error.to_string())?
                    .document(),
            )
        } else {
            None
        };
        let definitions = prefab_graph::definitions();
        let mut catalog: Vec<_> = definitions
            .nodes()
            .filter(|node| crate::docks::prefab_nodes::node_available(&node.id))
            .collect();
        catalog.sort_by_key(|node| &node.id);
        Ok(
            json!({"id":id,"part":part,"parts":asset.parts.iter().map(|part|
            json!({"id":part.id,"name":part.name,"parent":part.parent_part_id})).collect::<Vec<_>>(),
            "document":document,"catalog":catalog}),
        )
    }

    pub(super) fn scepter_prefab_graph_edit(
        &mut self,
        command: eldiron_scepter::PrefabGraphEdit,
        ui: &mut TheUI,
        ctx: &mut TheContext,
    ) -> Result<Json, String> {
        #[cfg(feature = "native-ui")]
        {
            let id = parse_id(&command.id)?;
            let part = parse_id(&command.part)?;
            let key = PrefabSourceKey { asset: id, part };
            let mut workspace = PrefabGraphWorkspace::default();
            let document = stage_part_graph(
                workspace
                    .load(&self.documents.project, key, false)
                    .map_err(|error| error.to_string())?
                    .document(),
                command.edits,
            )?;
            // Validate before opening the editor, which can migrate legacy assets.
            let project = &self.documents.project;
            let asset = project.block_props.get(&id).ok_or("Prefab not found")?;
            let mut graphs = project
                .prefab_graphs
                .get(&id)
                .cloned()
                .unwrap_or_else(|| prefab_graph::PrefabGraphs::import(asset));
            graphs.reconcile(asset);
            let branch = graphs
                .branches
                .iter_mut()
                .find(|branch| branch.part_id == part)
                .ok_or("Prefab part not found")?;
            let changed = branch.graph != document;
            if changed {
                branch.graph = document.clone();
                graphs.compile_for_authoring(asset)?;
                self.scepter_select_object(
                    ProjectObjectRef {
                        kind: ProjectObjectKind::Prefab,
                        id: command.id,
                    },
                    ui,
                    ctx,
                )?;
                let project = &mut self.documents.project;
                workspace
                    .load(project, key, false)
                    .map_err(|error| error.to_string())?;
                let outcome = workspace
                    .commit_document(project, key, document)
                    .map_err(|error| error.to_string())?;
                if let Some(error) = outcome.diagnostic {
                    return Err(error.to_string());
                }
                if let Some(change) = outcome.change {
                    self.server_ctx
                        .history
                        .write()
                        .add_undo(ProjectUndoAtom::PrefabGraphEdit(Box::new(change)), ctx);
                    crate::block_props::sync_existing_prefab_presentations(
                        project,
                        &self.server_ctx.jobs,
                        &self.server_ctx.reference,
                    );
                    ctx.ui.send(TheEvent::Custom(
                        TheId::named(crate::docks::blocks::BLOCKS_DOCK_SYNC_EVENT),
                        TheValue::Empty,
                    ));
                    if let Some(dock) = self
                        .server_ctx
                        .docks
                        .write()
                        .editor_docks
                        .get_mut("Prefabs")
                        .and_then(|dock| dock.prefab_editor_dock())
                    {
                        dock.scepter_show_part(project, id, part, ui, ctx, &mut self.server_ctx);
                    }
                    ctx.ui.clear_focus();
                    ctx.ui.invalidate_paint();
                    return Ok(json!({"id":id,"part":part,"changed":true,"undo_steps":1}));
                }
            }
            Ok(json!({"id":id,"part":part,"changed":false,"undo_steps":0}))
        }
        #[cfg(not(feature = "native-ui"))]
        {
            let _ = (command, ui, ctx);
            Err("Prefab graph authoring requires Creator's native editor".into())
        }
    }
}

#[cfg(feature = "native-ui")]
fn stage_part_graph(
    document: &theframework::thegraph::GraphDocument,
    edits: Vec<eldiron_scepter::PrefabGraphOperation>,
) -> Result<theframework::thegraph::GraphDocument, String> {
    use crate::docks::graph_edit::{edit_node_graph, graph_position};
    use eldiron_scepter::{AddPrefabNode, GraphOperation, PrefabGraphOperation};
    use theframework::thegraph::{AllowGraphConnections, layout_branch};

    let mut document = document.clone();
    let definitions = prefab_graph::definitions();
    for operation in edits {
        match operation {
            PrefabGraphOperation::Add(AddPrefabNode::AddNode {
                definition,
                position,
            }) => {
                if !crate::docks::prefab_nodes::node_available(&definition) {
                    return Err("Node definition is unavailable in Prefab Parts".into());
                }
                document
                    .nodes
                    .push(definitions.instantiate(&definition, graph_position(position)?)?);
            }
            PrefabGraphOperation::Edit(GraphOperation::TidyBranch) => {
                let nodes = document.nodes.iter().map(|node| node.id).collect();
                layout_branch(&mut document, &nodes);
            }
            PrefabGraphOperation::Edit(edit) => {
                edit_node_graph(&mut document, edit, &AllowGraphConnections, &|_| true)?;
            }
        }
    }
    Ok(document)
}

fn stage_prefab(
    project: &Project,
    target: &ProjectObjectRef,
    asset: &rusterix::BlockPropAsset,
    edits: Vec<eldiron_scepter::PrefabOperation>,
) -> Result<
    (
        rusterix::BlockPropAsset,
        prefab_graph::PrefabGraphs,
        Vec<Json>,
    ),
    String,
> {
    use super::scepter_map::{build_geometry, name, transform_geometry, validate_transform};
    use super::scepter_map_target::set_selection;
    use crate::block_props;
    use eldiron_scepter::{MapSelection, PrefabOperation};

    let id = asset.id;
    let mut draft = Project::default();
    draft.block_props.insert(id, asset.clone());
    let (map, owners) = block_props::prefab_source_map(asset);
    draft.prefab_editor_map = Some(map);
    draft.prefab_editor_part_by_object = owners;
    let mut results = Vec::with_capacity(edits.len());
    for edit in edits {
        let selection = |geometry, faces| MapSelection {
            target: target.clone(),
            sectors: vec![],
            vertices: vec![],
            linedefs: vec![],
            geometry,
            faces,
            geometry_vertices: vec![],
            edges: vec![],
        };
        let map = draft.prefab_editor_map.as_mut().unwrap();
        results.push(match edit {
            PrefabOperation::AddGeometry {
                part,
                name,
                shape,
                min,
                max,
                segments,
                source,
            } => {
                let part = parse_id(&part)?;
                if draft.block_props[&id].find_part(part).is_none() {
                    return Err("Prefab part not found".into());
                }
                let object = build_geometry(project, &name, &shape, min, max, segments, &source)?;
                let object_id = object.id;
                map.geometry_objects.push(object);
                draft.prefab_editor_part_by_object.insert(object_id, part);
                json!({"geometry":object_id,"part":part})
            }
            PrefabOperation::TransformGeometry {
                objects,
                translation,
                pivot,
                rotation_y,
                scale,
            } => {
                validate_transform(translation, pivot, rotation_y, scale)?;
                set_selection(map, &selection(objects, vec![]))?;
                let selected = &map.selected_geometry_objects;
                for object in map
                    .geometry_objects
                    .iter_mut()
                    .filter(|object| selected.contains(&object.id))
                {
                    transform_geometry(object, translation, pivot, rotation_y, scale);
                }
                json!({"geometry":selected})
            }
            PrefabOperation::RemoveGeometry { objects } => {
                set_selection(map, &selection(objects, vec![]))?;
                let selected = &map.selected_geometry_objects;
                map.geometry_objects
                    .retain(|object| !selected.contains(&object.id));
                draft
                    .prefab_editor_part_by_object
                    .retain(|id, _| !selected.contains(id));
                json!({"removed":selected})
            }
            PrefabOperation::EditMesh {
                objects,
                vertices,
                faces,
                edges,
                edit,
            } => {
                let mut selection = selection(objects, faces);
                selection.geometry_vertices = vertices;
                selection.edges = edges;
                set_selection(map, &selection)?;
                edit_mesh(project, map, edit)?;
                json!({"geometry":map.selected_geometry_objects})
            }
            PrefabOperation::CreatePart {
                name: label,
                objects,
            } => {
                name(&label)?;
                set_selection(map, &selection(objects, vec![]))?;
                let part = block_props::create_prefab_part_from_selection(&mut draft, id, label)?;
                json!({"part":part})
            }
            PrefabOperation::MoveToPart { part, objects } => {
                let part = parse_id(&part)?;
                set_selection(map, &selection(objects, vec![]))?;
                let count = block_props::move_prefab_selection_to_part(&mut draft, id, part)?;
                json!({"part":part,"moved":count})
            }
            PrefabOperation::SetParent { part, parent } => {
                let part = parse_id(&part)?;
                let parent = parent.as_deref().map(parse_id).transpose()?;
                block_props::set_prefab_part_parent(&mut draft, id, part, parent)?;
                json!({"part":part,"parent":parent})
            }
            PrefabOperation::RemovePart { part } => {
                let part = parse_id(&part)?;
                if draft.block_props[&id].find_part(part).is_none() {
                    return Err("Prefab part not found".into());
                }
                let fallback = block_props::remove_prefab_part(&mut draft, id, part)?;
                json!({"removed":part,"geometry_moved_to":fallback})
            }
            PrefabOperation::CreateSupportSurface { name: label, faces } => {
                name(&label)?;
                set_selection(map, &selection(vec![], faces))?;
                let (surface, part, face_count) =
                    block_props::create_prefab_support_surface_from_selection(
                        &mut draft, id, label,
                    )?;
                json!({"surface":surface,"part":part,"faces":face_count})
            }
            PrefabOperation::RemoveSupportSurface { surface } => {
                let surface = parse_id(&surface)?;
                block_props::remove_prefab_support_surface(&mut draft, id, surface)?;
                json!({"removed":surface})
            }
        });
    }
    block_props::sync_prefab_editor(&mut draft, id)?;
    let after = draft
        .block_props
        .shift_remove(&id)
        .ok_or("Prefab not found")?;
    let mut graphs = project
        .prefab_graphs
        .get(&id)
        .cloned()
        .unwrap_or_else(|| prefab_graph::PrefabGraphs::import(asset));
    graphs.reconcile(&after);
    Ok((after, graphs, results))
}

fn edit_mesh(
    project: &Project,
    map: &mut Map,
    edit: eldiron_scepter::PrefabMeshEdit,
) -> Result<(), String> {
    use super::scepter_map::{point, source};
    use crate::tools::geometry;
    use eldiron_scepter::PrefabMeshEdit;

    let normalize = matches!(
        edit,
        PrefabMeshEdit::MoveVertices { .. } | PrefabMeshEdit::MergeVertices | PrefabMeshEdit::Fill
    );
    let changed = match edit {
        PrefabMeshEdit::MoveVertices { delta } => {
            geometry::move_selected_geometry_vertices(map, point(delta)?)
        }
        PrefabMeshEdit::PushFaces { distance } => {
            geometry::move_selected_geometry_faces_along_normals(map, point([distance, 0., 0.])?.x)
        }
        PrefabMeshEdit::DeleteFaces => geometry::delete_selected_geometry_faces(map),
        PrefabMeshEdit::DeleteVertices => geometry::delete_selected_geometry_vertices(map),
        PrefabMeshEdit::MergeVertices => geometry::merge_selected_geometry_vertices(map),
        PrefabMeshEdit::Fill => geometry::fill_selected_geometry_vertices(map),
        PrefabMeshEdit::SplitEdges => geometry::split_selected_geometry_edges(map),
        PrefabMeshEdit::ApplySource { source: tile } => {
            geometry::apply_tile_to_selected_geometry_faces(
                map,
                source(project, &tile)?.unwrap_or(rusterix::PixelSource::Off),
            )
        }
    };
    if !changed {
        return Err("This mesh edit requires a compatible prefab geometry selection".into());
    }
    if normalize {
        geometry::normalize_selected_geometry_object_faces(map);
    }
    geometry::sanitize_geometry_selection(map);
    Ok(())
}

impl Editor {
    pub(super) fn scepter_prefab_edit(
        &mut self,
        command: eldiron_scepter::PrefabEdit,
        ui: &mut TheUI,
        ctx: &mut TheContext,
    ) -> Result<Json, String> {
        let id = parse_id(&command.id)?;
        let target = ProjectObjectRef {
            kind: ProjectObjectKind::Prefab,
            id: command.id,
        };
        let project = &self.documents.project;
        let before = project
            .block_props
            .get(&id)
            .ok_or("Prefab not found")?
            .clone();
        let (mut after, mut graphs, mut results) =
            stage_prefab(project, &target, &before, command.edits.clone())?;
        let mut changed = before != after;
        if changed {
            // Open after staging. It may migrate a legacy asset, so capture the
            // final candidate against the state the user actually opens.
            self.scepter_select_object(target.clone(), ui, ctx)?;
            let project = &self.documents.project;
            let current = project.block_props.get(&id).ok_or("Prefab not found")?;
            if current != &before {
                (after, graphs, results) = stage_prefab(project, &target, current, command.edits)?;
            }
            changed = current != &after;
            if !changed {
                return Ok(json!({"id":id,"changed":false,"results":results,"undo_steps":0}));
            }
            let change = prefab_graph::PrefabGraphChange::capture(
                &self.documents.project,
                id,
                graphs,
                after,
            )
            .ok_or("Prefab not found")?;
            let atom = ProjectUndoAtom::PrefabGraphEdit(Box::new(change));
            atom.redo(&mut self.documents.project, ui, ctx, &mut self.server_ctx);
            self.server_ctx.history.write().add_undo(atom, ctx);
            ctx.ui.clear_focus();
        }
        Ok(json!({"id":id,"changed":changed,"results":results,"undo_steps":usize::from(changed)}))
    }
}

#[cfg(all(test, feature = "native-ui"))]
mod tests {
    use super::*;
    use eldiron_scepter::{GraphOperation, PrefabGraphOperation, PrefabOperation};
    use rusterix::{BlockPropAsset, BlockPropPart, GeometryObject};

    #[test]
    fn assistant_authoring_prefab_geometry_updates_and_restores_the_open_map() {
        let mut project = Project::default();
        let object = GeometryObject::box_from_bounds("Beam", Vec3::zero(), Vec3::one());
        let object_id = object.id;
        let mut asset = BlockPropAsset::new("Bridge");
        let part = BlockPropPart::new_authored("Frame", vec![object]);
        let part_id = part.id;
        asset.parts.push(part);
        let id = asset.id;
        project.block_props.insert(id, asset.clone());
        crate::block_props::begin_prefab_editor(&mut project, id).unwrap();
        let target = ProjectObjectRef {
            kind: ProjectObjectKind::Prefab,
            id: id.to_string(),
        };
        let (after, graphs, result) = stage_prefab(
            &project,
            &target,
            &asset,
            vec![
                PrefabOperation::TransformGeometry {
                    objects: vec![object_id.to_string()],
                    translation: [4., 0., 0.],
                    pivot: [0.; 3],
                    rotation_y: 0.,
                    scale: [1.; 3],
                },
                PrefabOperation::CreatePart {
                    name: "Beam".into(),
                    objects: vec![object_id.to_string()],
                },
            ],
        )
        .unwrap();
        let beam = parse_id(result[1]["part"].as_str().unwrap()).unwrap();
        assert_eq!(after.parts.len(), 2);
        let change = prefab_graph::PrefabGraphChange::capture(&project, id, graphs, after).unwrap();
        let atom = ProjectUndoAtom::PrefabGraphEdit(Box::new(change));
        let mut ui = TheUI::new();
        let mut ctx = TheContext::new(640, 480, 1.);
        ui.init(&mut ctx);
        let mut creator = CreatorContext::default();
        creator.shared.pc = ProjectContext::Prefab(id);
        atom.redo(&mut project, &mut ui, &mut ctx, &mut creator);
        assert_eq!(project.prefab_editor_part_by_object[&object_id], beam);
        assert_eq!(
            project.prefab_editor_map.as_ref().unwrap().geometry_objects[0].transform[3][0],
            4.
        );
        atom.undo(&mut project, &mut ui, &mut ctx, &mut creator);
        assert_eq!(project.prefab_editor_part_by_object[&object_id], part_id);
        assert_eq!(
            project.prefab_editor_map.as_ref().unwrap().geometry_objects[0].transform[3][0],
            0.
        );
    }

    #[test]
    fn assistant_authoring_prefab_graph_can_address_legacy_nodes_before_opening() {
        use theframework::thegraph::GraphControlValue;
        let mut asset = BlockPropAsset::new("Legacy prefab");
        let part = BlockPropPart::new_authored("Before", vec![]);
        let key = PrefabSourceKey {
            asset: asset.id,
            part: part.id,
        };
        asset.parts.push(part);
        let mut project = Project::default();
        project.block_props.insert(asset.id, asset.clone());
        let document = PrefabGraphWorkspace::default()
            .load(&project, key, false)
            .unwrap()
            .document()
            .clone();
        crate::block_props::begin_prefab_editor(&mut project, asset.id).unwrap();
        let mut workspace = PrefabGraphWorkspace::default();
        let opened = workspace.load(&project, key, false).unwrap().document();
        assert_eq!(opened, &document);
        let row = document.nodes[0].rows[0].id;
        let operation = PrefabGraphOperation::Edit(GraphOperation::SetValue {
            node: key.part.to_string(),
            row: row.to_string(),
            value: serde_json::to_value(GraphControlValue::Text("After".into())).unwrap(),
        });
        let draft = stage_part_graph(opened, vec![operation]).unwrap();
        let outcome = workspace.commit_document(&mut project, key, draft).unwrap();
        assert!(outcome.diagnostic.is_none());
        let change = outcome.change.unwrap();
        assert_eq!(project.block_props[&asset.id].parts[0].name, "After");
        assert!(change.apply(&mut project, false));
        assert_eq!(project.block_props[&asset.id].parts[0].name, "Before");
    }
}
