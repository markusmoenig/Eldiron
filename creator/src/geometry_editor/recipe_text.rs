//! Transfer the editable mesh, its resolved geometry snapshots, and surface recipes.
use super::*;
use crate::procedural_material::recipe_text as material_text;
use denrim_materials::integration::EditableMaterialAsset;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

const FORMAT: &str = "eldiron.mz-mesh";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MeshRecipe {
    format: String,
    version: u32,
    mesh: Document,
    palette: BTreeMap<u32, [u8; 4]>,
}

pub(super) fn export(project: &Project, source: &str) -> Result<String, String> {
    let mesh = assets::portable_document(project, source, |asset| {
        material_text::snapshot(&asset, project)
    })?;
    assets::document_text(&mesh)?;
    let palette = project
        .palette
        .colors
        .iter()
        .take(256)
        .enumerate()
        .filter_map(|(index, color)| Some((index as u32, color.as_ref()?.to_u8_array())))
        .collect();
    serde_json::to_string_pretty(&MeshRecipe {
        format: FORMAT.into(),
        version: 1,
        mesh,
        palette,
    })
    .map_err(|e| e.to_string())
}

pub(super) fn import(project: &Project, text: &str) -> Result<Document, String> {
    let value: serde_json::Value =
        serde_json::from_str(text.trim()).map_err(|e| format!("Invalid mesh recipe: {e}"))?;
    if value.get("format").is_none() {
        // Also accept the existing standalone MZ mesh document.
        return Document::load(text).map_err(|e| e.to_string());
    }
    let recipe: MeshRecipe = serde_json::from_value(value).map_err(|e| e.to_string())?;
    if recipe.format != FORMAT || recipe.version != 1 || recipe.mesh.version != 1 {
        return Err("Unsupported MZ mesh recipe format".into());
    }
    let mut mesh = recipe.mesh;
    let slots = palette_slots(&recipe.palette, &project.palette);
    let mut geometry_ids = HashMap::new();
    restore(
        &mut mesh,
        &slots,
        &recipe.palette,
        &project.palette,
        &mut geometry_ids,
    )?;
    shared::appearance_assets::resolve(project, &mesh)?;
    Ok(mesh)
}

fn palette_slots(source: &BTreeMap<u32, [u8; 4]>, target: &ThePalette) -> BTreeMap<u16, u16> {
    let (indices, colors): (Vec<_>, Vec<_>) = target
        .colors
        .iter()
        .take(256)
        .enumerate()
        .filter_map(|(index, color)| Some((index as u16, color.as_ref()?.clone())))
        .unzip();
    source
        .iter()
        .filter_map(|(index, rgba)| {
            let original = u16::try_from(*index).ok()?;
            let color = TheColor::from_u8_array(*rgba);
            let slot = if target
                .colors
                .get(original as usize)
                .and_then(Option::as_ref)
                .is_some_and(|candidate| candidate.to_u8_array() == *rgba)
                && original < 256
            {
                original
            } else {
                let index = colors
                    .iter()
                    .position(|candidate| candidate.to_u8_array() == *rgba)
                    .or_else(|| shared::palette::closest(&color, &colors))?;
                indices[index]
            };
            Some((original, slot))
        })
        .collect()
}

fn restore(
    doc: &mut Document,
    slots: &BTreeMap<u16, u16>,
    source_palette: &BTreeMap<u32, [u8; 4]>,
    target_palette: &ThePalette,
    geometry_ids: &mut HashMap<String, Uuid>,
) -> Result<(), String> {
    let slot = |id: u16| slots.get(&id).copied().unwrap_or(id);
    for tile in doc.rows.iter_mut().flat_map(|row| &mut row.tiles) {
        match &mut tile.op {
            Operation::Asset { source, document } => {
                if source != denrim_materials::geometry::WEARER_SOURCE {
                    // Allocate identities outside the target project's linked assets.
                    // The embedded document remains the editable source for this copy.
                    *source = geometry_ids
                        .entry(source.clone())
                        .or_insert_with(Uuid::new_v4)
                        .to_string();
                }
                restore(
                    document,
                    slots,
                    source_palette,
                    target_palette,
                    geometry_ids,
                )?;
            }
            Operation::Group {
                document, controls, ..
            } => {
                for control in controls.iter_mut().filter(|control| control.is_palette()) {
                    control.value = slot(control.value as u16) as f32;
                    if control.reference.fract() == 0. {
                        control.reference = slot(control.reference as u16) as f32;
                    }
                    control.min = control.min.min(control.value).min(control.reference);
                    control.max = control.max.max(control.value).max(control.reference);
                }
                restore(
                    document,
                    slots,
                    source_palette,
                    target_palette,
                    geometry_ids,
                )?;
            }
            Operation::Input { preview, .. } => {
                restore(preview, slots, source_palette, target_palette, geometry_ids)?;
            }
            Operation::Texture { source, bundle, .. } => {
                let text = bundle
                    .as_mut()
                    .ok_or("The mesh recipe is missing an embedded texture")?;
                let mut asset = EditableMaterialAsset::reopen(text).map_err(|e| e.to_string())?;
                material_text::remap_palette(&mut asset, source_palette, target_palette);
                crate::procedural_material::palette::resolve(&mut asset, target_palette)?;
                asset.validate().map_err(|e| e.to_string())?;
                *text = asset.save().map_err(|e| e.to_string())?;
                // A project UUID or ruleset URI takes priority over the bundle
                // in some renderers. Use an embedded identity in every host.
                *source = format!("mz:embedded/{:016x}", fingerprint(text));
            }
            Operation::Material { palette, .. } => *palette = slot(*palette),
            Operation::ParticleEffect { effect } => effect.palette = effect.palette.map(slot),
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use denrim_materials::geometry::{Row, Tile};

    fn row(id: &str, operations: Vec<Operation>) -> Row {
        Row {
            id: id.into(),
            label: id.into(),
            tiles: operations
                .into_iter()
                .enumerate()
                .map(|(index, op)| Tile {
                    id: format!("{id}-{index}"),
                    op,
                })
                .collect(),
        }
    }

    #[test]
    fn mesh_recipe_keeps_linked_geometry_and_textures_across_projects() {
        let mut source = Project::default();
        let red = TheColor::from_hex("#c63621");
        let blue = TheColor::from_hex("#2047b1");
        source.palette.colors = vec![Some(red.clone()), Some(blue.clone())];
        let material = Uuid::new_v4();
        let surface = EditableMaterialAsset::parse(
            &material.to_string(),
            "project 1\nmaterial \"surface\" called \"Paint\"\n  mode pbr\n  row \"paint\"\n    use \"Color\" id \"color\"\n  output base color from row \"paint\" xyz",
            "surface",
        ).unwrap();
        let surface = crate::procedural_material::palette::bind_parameter(
            &surface,
            "color",
            "color",
            1,
            &source.palette,
        )
        .unwrap();
        source
            .procedural_materials
            .insert(material, surface.save().unwrap());
        let child_id = Uuid::new_v4();
        let child = Document {
            version: 1,
            id: child_id.to_string(),
            label: "Published cap".into(),
            rows: vec![
                row(
                    "base",
                    vec![Operation::Material {
                        palette: 0,
                        roughness: 0.6,
                        metallic: 0.,
                    }],
                ),
                row(
                    "solid",
                    vec![
                        Operation::Box { size: [2., 1., 2.] },
                        Operation::AssignMaterial { row: "base".into() },
                        Operation::Texture {
                            preserve_uv: true,
                            parts: vec![],
                            source: material.to_string(),
                            bundle: None,
                            size: 16,
                            axes: [0, 1],
                            origin: [0.; 2],
                            span: [1.; 2],
                        },
                    ],
                ),
            ],
            output: "solid".into(),
            grip: None,
        };
        source
            .procedural_appearances
            .insert(child_id, child.save().unwrap());
        let parent = Document {
            version: 1,
            id: Uuid::new_v4().to_string(),
            label: "Linked mesh".into(),
            rows: vec![row(
                "mesh",
                vec![Operation::Asset {
                    source: child_id.to_string(),
                    document: Box::new(child.clone()),
                }],
            )],
            output: "mesh".into(),
            grip: None,
        };
        let text = export(&source, &parent.save().unwrap()).unwrap();

        let mut target = Project::default();
        target.palette.colors = vec![Some(blue), Some(red)];
        let mut unrelated = child;
        unrelated.rows[1].tiles = row("different", vec![Operation::Box { size: [5.; 3] }]).tiles;
        target
            .procedural_appearances
            .insert(child_id, unrelated.save().unwrap());
        let imported = import(&target, &text).unwrap();
        let Operation::Asset {
            source: imported_link,
            ..
        } = &imported.rows[0].tiles[0].op
        else {
            panic!("Expected an embedded asset");
        };
        assert_ne!(imported_link, &child_id.to_string());
        let evaluation = shared::appearance_assets::resolve(&target, &imported)
            .unwrap()
            .evaluate()
            .unwrap();
        for part in &evaluation.mesh.parts {
            assert_eq!(part.surface.as_ref().unwrap().palette, 1);
            let texture = part.texture.as_ref().unwrap();
            assert!(texture.source.starts_with("mz:embedded/"));
            let asset = textures::asset(texture, &target.palette, Some(&target)).unwrap();
            assert_eq!(asset.instances[0].palette_bindings[0].index, 0);
        }
        let history = CreatorHistory::default();
        let mut ctx = TheContext::new(800, 600, 1.);
        let mut ui = TheUI::new();
        ui.canvas = workspace(TheCanvas::new());
        let mut editor = GeometryEditor::default();
        assert!(editor.handle_event(
            &TheEvent::StateChanged(
                TheId::named("MZ Edit Selected Mesh"),
                TheWidgetState::Clicked
            ),
            &mut target,
            &mut ui,
            &mut ctx,
            &history,
        ));
        assert_eq!(ui.get_stack_layout(STACK).unwrap().index(), 1);
        assert!(editor.selected.is_none());
        editor
            .install_new_recipe(imported, &mut target, &mut ctx, &history)
            .unwrap();
        let id = editor.selected.unwrap();
        assert_ne!(id.to_string(), parent.id);
        target.regions[0].map.camera = rusterix::MapCamera::TwoDIso;
        target.isometric_bakes.insert(
            id,
            shared::isometric::Bake {
                recipe: id,
                ground: false,
                yaw: 0.,
                directions: 1,
                motion: None,
                frames: 1,
                signature: 0,
            },
        );
        let errors = shared::isometric::synchronize(&mut target);
        assert!(
            target
                .tiles
                .get(&id)
                .is_some_and(|tile| !tile.textures.is_empty()),
            "{errors:?}"
        );
        assert!(history.read().has_undo());
    }

    #[cfg(feature = "native-render")]
    #[test]
    #[ignore = "requires the native GPU for Creator scene rebuild on Undo"]
    fn mesh_recipe_import_undo_removes_the_mesh_and_derived_tile() {
        let mut target = Project::default();
        let history = CreatorHistory::default();
        let mut ctx = TheContext::new(800, 600, 1.);
        let mut ui = TheUI::new();
        let mut editor = GeometryEditor::default();
        let mut server = CreatorContext::default();
        let mesh = Document::load(denrim_materials::geometry::SWORD_EXAMPLE).unwrap();
        editor
            .install_new_recipe(mesh, &mut target, &mut ctx, &history)
            .unwrap();
        let id = editor.selected.unwrap();
        target.isometric_bakes.insert(
            id,
            shared::isometric::Bake {
                recipe: id,
                ground: false,
                yaw: 0.,
                directions: 1,
                motion: None,
                frames: 1,
                signature: 0,
            },
        );
        let mut tile = rusterix::Tile::empty();
        tile.id = id;
        target.tiles.insert(id, tile);
        history
            .write()
            .undo(&mut server, &mut target, &mut ui, &mut ctx);
        assert!(!target.procedural_appearances.contains_key(&id));
        assert!(!target.isometric_bakes.contains_key(&id));
        assert!(!target.tiles.contains_key(&id));
        history
            .write()
            .redo(&mut server, &mut target, &mut ui, &mut ctx);
        assert!(target.procedural_appearances.contains_key(&id));
    }
}
