use super::scepter_authoring::parse_id;
use super::scepter_map::{name, polygon, source};
use super::*;
use eldiron_scepter::{ProjectObjectKind, ProjectObjectRef, ScreenEdit, ScreenOperation};
use serde_json::{Value as Json, json};

fn data_table(data: &str) -> Result<(), String> {
    data.parse::<toml::Table>()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn widget(map: &Map, id: &str) -> Result<rusterix::Sector, String> {
    let id = parse_id(id)?;
    map.sectors
        .iter()
        .find(|sector| sector.creator_id == id)
        .cloned()
        .ok_or_else(|| format!("Screen widget not found: {id}"))
}

fn stage_screen(
    project: &Project,
    screen: &Screen,
    edits: Vec<ScreenOperation>,
) -> Result<(Screen, Vec<Json>), String> {
    let mut screen = screen.clone();
    let mut results = Vec::with_capacity(edits.len());
    for edit in edits {
        let map = &mut screen.map;
        results.push(match edit {
            ScreenOperation::SetSettings { data } => {
                data_table(&data)?;
                screen.settings = data;
                json!({"settings":true})
            }
            ScreenOperation::AddWidget {
                name: label,
                polygon: points,
                data,
                layer,
                source: material,
            } => {
                name(&label)?;
                if let Some(data) = &data {
                    data_table(data)?;
                }
                let material = source(project, &material)?;
                let id = polygon(map, &points, &label, layer)?;
                let sector = map.find_sector_mut(id).ok_or("Could not create widget")?;
                if let Some(data) = data {
                    sector.properties.set("data", Value::Str(data));
                }
                if let Some(material) = material {
                    sector.properties.set("source", Value::Source(material));
                }
                json!({"widget":sector.creator_id,"sector":sector.id})
            }
            ScreenOperation::EditWidget {
                widget: id,
                name: label,
                data,
                polygon: points,
                layer,
                source: material,
            } => {
                let mut previous = widget(map, &id)?;
                if let Some(label) = label {
                    name(&label)?;
                    previous.name = label;
                }
                if let Some(data) = data {
                    data_table(&data)?;
                    previous.properties.set("data", Value::Str(data));
                }
                if let Some(material) = source(project, &material)? {
                    previous.properties.set("source", Value::Source(material));
                }
                if layer.is_some() {
                    previous.layer = layer;
                }
                if let Some(points) = points {
                    let id = previous.id;
                    // Build the new footprint before removing the old one.
                    // Keeping its sector and creator IDs preserves other
                    // references, including the current editor selection.
                    let temporary = polygon(map, &points, &previous.name, previous.layer)?;
                    let selected = map.selected_sectors.contains(&id);
                    map.delete_elements(&[], &[], &[id]);
                    let replacement = map
                        .find_sector_mut(temporary)
                        .ok_or("Could not replace widget")?;
                    previous.linedefs = std::mem::take(&mut replacement.linedefs);
                    previous.footprint_topology = None;
                    *replacement = previous.clone();
                    for line in &mut map.linedefs {
                        for sector in &mut line.sector_ids {
                            if *sector == temporary {
                                *sector = id;
                            }
                        }
                    }
                    for surface in map
                        .surfaces
                        .values_mut()
                        .filter(|surface| surface.sector_id == temporary)
                    {
                        surface.sector_id = id;
                    }
                    if selected && !map.selected_sectors.contains(&id) {
                        map.selected_sectors.push(id);
                    }
                } else {
                    let sector = map
                        .find_sector_mut(previous.id)
                        .ok_or("Screen widget disappeared")?;
                    *sector = previous.clone();
                }
                json!({"widget":previous.creator_id,"sector":previous.id})
            }
            ScreenOperation::RemoveWidget { widget: id } => {
                let sector = widget(map, &id)?;
                map.delete_elements(&[], &[], &[sector.id]);
                json!({"removed":sector.creator_id})
            }
        });
    }
    screen.map.update_surfaces();
    Ok((screen, results))
}

impl Editor {
    pub(super) fn scepter_screen_edit(
        &mut self,
        command: ScreenEdit,
        ui: &mut TheUI,
        ctx: &mut TheContext,
    ) -> Result<Json, String> {
        let id = parse_id(&command.id)?;
        let before = self
            .documents
            .project
            .screens
            .get(&id)
            .ok_or("Screen not found")?;
        let (after, results) = stage_screen(&self.documents.project, before, command.edits)?;
        let changed = before.settings != after.settings
            || serde_json::to_value(&before.map).ok() != serde_json::to_value(&after.map).ok();
        if changed {
            let atom = ProjectUndoAtom::ScreenEdit(id, Box::new(before.clone()), Box::new(after));
            self.scepter_select_object(
                ProjectObjectRef {
                    kind: ProjectObjectKind::Screen,
                    id: id.to_string(),
                },
                ui,
                ctx,
            )?;
            atom.redo(&mut self.documents.project, ui, ctx, &mut self.server_ctx);
            self.server_ctx.history.write().add_undo(atom, ctx);
            ctx.ui.clear_focus();
        }
        Ok(
            json!({"screen":id,"changed":changed,"results":results,"undo_steps":usize::from(changed)}),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assistant_authoring_screen_batch_preserves_widget_identity_and_undo() {
        let mut project = Project::default();
        let screen = Screen::new();
        let id = screen.id;
        project.screens.insert(id, screen.clone());
        let (after, result) = stage_screen(
            &project,
            &screen,
            vec![
                ScreenOperation::SetSettings {
                    data: "[layout]\nmode = 'responsive'".into(),
                },
                ScreenOperation::AddWidget {
                    name: "Inventory".into(),
                    polygon: vec![[1., 1.], [4., 1.], [4., 3.], [1., 3.]],
                    data: Some("[widget]\nkind = 'inventory'".into()),
                    layer: Some(1),
                    source: None,
                },
            ],
        )
        .unwrap();
        assert!(after.is_responsive());
        let widget_id = result[1]["widget"].as_str().unwrap().to_owned();
        let edit = ScreenOperation::EditWidget {
            widget: widget_id.clone(),
            name: Some("Backpack".into()),
            data: None,
            polygon: Some(vec![[2., 2.], [5., 2.], [5., 4.], [2., 4.]]),
            layer: None,
            source: None,
        };
        assert!(
            stage_screen(
                &project,
                &after,
                vec![
                    edit.clone(),
                    ScreenOperation::SetSettings {
                        data: "[broken".into()
                    },
                ]
            )
            .is_err()
        );
        assert_eq!(after.map.sectors[0].name, "Inventory");
        let (replacement, _) = stage_screen(&project, &after, vec![edit]).unwrap();
        let changed = widget(&replacement.map, &widget_id).unwrap();
        assert_eq!(changed.name, "Backpack");
        assert_eq!(changed.id, after.map.sectors[0].id);
        assert_eq!(
            changed.properties.get_str("data").as_deref(),
            Some("[widget]\nkind = 'inventory'")
        );
        let atom = ProjectUndoAtom::ScreenEdit(id, Box::new(screen), Box::new(replacement));
        let mut ui = TheUI::new();
        let mut ctx = TheContext::new(640, 480, 1.);
        ui.init(&mut ctx);
        let mut creator = CreatorContext::default();
        atom.redo(&mut project, &mut ui, &mut ctx, &mut creator);
        assert_eq!(
            project.screens[&id].map.sectors[0].creator_id.to_string(),
            widget_id
        );
        atom.undo(&mut project, &mut ui, &mut ctx, &mut creator);
        assert!(project.screens[&id].map.sectors.is_empty());
        assert!(!project.screens[&id].is_responsive());
        atom.redo(&mut project, &mut ui, &mut ctx, &mut creator);
        assert_eq!(project.screens[&id].map.sectors[0].name, "Backpack");
    }
}
