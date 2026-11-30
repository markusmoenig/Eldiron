//! Clipboard text keeps the canonical MZ source readable and carries the
//! remaining bundle data in a comment.
use super::*;
use denrim_materials::integration::EditableDocument;
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;
use std::collections::BTreeMap;

const FOOTER: &str = "\n# Eldiron MaterialZ: ";

#[derive(Deserialize, Serialize)]
struct Metadata {
    bundle: Json,
    palette: BTreeMap<u32, [u8; 4]>,
}

pub(crate) fn snapshot(
    asset: &EditableMaterialAsset,
    project: &Project,
) -> Result<EditableMaterialAsset, String> {
    let mut asset = image_source::refresh(asset, project)?.unwrap_or_else(|| asset.clone());
    palette::resolve(&mut asset, &project.palette)?;
    // The bundle owns the pixel buffers. Copy those instead of keeping live
    // tile/model links to assets that may not exist in the destination.
    for document in std::iter::once(&mut asset.root).chain(&mut asset.dependencies) {
        for tile in document
            .project
            .materials
            .iter_mut()
            .flat_map(|m| &mut m.rows)
            .flat_map(|r| &mut r.tiles)
        {
            if let Some(image) = &mut tile.image
                && image
                    .reference
                    .as_deref()
                    .is_some_and(|source| source.starts_with("eldiron:"))
            {
                image.reference = None;
            }
        }
    }
    Ok(asset)
}

pub(super) fn export(asset: &EditableMaterialAsset, project: &Project) -> Result<String, String> {
    let asset = snapshot(asset, project)?;
    let mut colors = BTreeMap::new();
    for record in &asset.instances {
        for binding in &record.palette_bindings {
            if let Some(Some(color)) = project.palette.colors.get(binding.index as usize) {
                colors.insert(binding.index, color.to_u8_array());
            }
        }
    }
    let bundle = asset.save().map_err(|e| e.to_string())?;
    let mut bundle: Json = serde_json::from_str(&bundle).map_err(|e| e.to_string())?;
    let source = bundle["root"]["recipe"].take();
    let source = source
        .as_str()
        .ok_or("The MaterialZ bundle is missing its recipe")?;
    let metadata = serde_json::to_string(&Metadata {
        bundle,
        palette: colors,
    })
    .map_err(|e| e.to_string())?;
    Ok(format!("{}{FOOTER}{metadata}\n", source.trim_end()))
}

pub(super) fn import(text: &str, id: Uuid, project: &Project) -> Result<String, String> {
    let text = text.trim();
    let mut asset = if let Some((source, footer)) = text.rsplit_once(FOOTER) {
        let mut metadata: Metadata = serde_json::from_str(footer)
            .map_err(|e| format!("Invalid MaterialZ recipe metadata: {e}"))?;
        let recipe = metadata
            .bundle
            .get_mut("root")
            .and_then(|root| root.get_mut("recipe"))
            .ok_or("The MaterialZ bundle is missing its recipe")?;
        *recipe = Json::String(source.trim_end().to_owned());
        let mut asset = EditableMaterialAsset::reopen(&metadata.bundle.to_string())
            .map_err(|e| e.to_string())?;
        remap_palette(&mut asset, &metadata.palette, &project.palette);
        asset
    } else if text.starts_with('{') {
        EditableMaterialAsset::reopen(text).map_err(|e| e.to_string())?
    } else {
        let root = EditableDocument::parse(&id.to_string(), text).map_err(|e| e.to_string())?;
        let selected_material = root
            .project
            .result
            .clone()
            .or_else(|| root.project.materials.first().map(|m| m.id.clone()))
            .ok_or("The recipe has no material")?;
        EditableMaterialAsset {
            root,
            selected_material,
            dependencies: vec![],
            instances: vec![],
        }
    };
    palette::resolve(&mut asset, &project.palette)?;
    let bundle = asset.save().map_err(|e| e.to_string())?;
    duplicate_bundle(&bundle, id)
}

pub(crate) fn remap_palette(
    asset: &mut EditableMaterialAsset,
    source: &BTreeMap<u32, [u8; 4]>,
    target: &ThePalette,
) {
    let matches = |index: usize, color: &[u8; 4]| {
        target
            .colors
            .get(index)
            .and_then(Option::as_ref)
            .is_some_and(|candidate| &candidate.to_u8_array() == color)
    };
    for record in &mut asset.instances {
        // Keep exact palette links. Otherwise the resolved color is already
        // stored in the recipe.
        record.palette_bindings.retain_mut(|binding| {
            let Some(color) = source.get(&binding.index) else {
                return false;
            };
            let original = binding.index as usize;
            let index = if matches(original, color) {
                Some(original)
            } else {
                (0..target.colors.len()).find(|index| matches(*index, color))
            };
            if let Some(index) = index {
                binding.index = index as u32;
            }
            index.is_some()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = r#"project 1
material "m" called "Painted Wood"
  mode pbr
  row "paint"
    use "Color" id "color"
  row "image"
    use "Image / Tile Source" id "image"
  output base color from row "paint" xyz
"#;

    #[test]
    fn recipe_text_round_trips_rows_palette_and_linked_pixels_between_projects() {
        let mut source = Project::default();
        let red = TheColor::from_hex("#c03528");
        source.palette.colors = vec![Some(red.clone())];
        let source_id = Uuid::new_v4();
        let original = EditableMaterialAsset::parse(&source_id.to_string(), SOURCE, "m").unwrap();
        let mut asset = palette::bind_color(&original, "color", 0, &source.palette).unwrap();
        let detail = SOURCE.replace("material \"m\"", "material \"detail\"");
        asset
            .dependencies
            .push(EditableDocument::parse("detail", &detail).unwrap());
        let tile = rusterix::Tile::from_texture(rusterix::Texture::from_color([10, 25, 30, 255]));
        let pixels = image_source::from_tile(tile.id, &tile).unwrap();
        asset.root.project.materials[0].rows[1].tiles[0].image = Some(pixels.clone());
        source.tiles.insert(tile.id, tile);

        let text = export(&asset, &source).unwrap();
        assert!(text.starts_with("project 1\n"));
        assert!(text.contains("material \"m\" called \"Painted Wood\""));
        assert!(text.contains("row \"paint\""));
        assert!(text.contains("row \"image\""));
        assert!(!text.contains("eldiron:tile:"));
        let mut target = Project::default();
        target.palette.colors = vec![Some(TheColor::from_hex("#309ed0")), Some(red)];
        let id = Uuid::new_v4();
        let bundle = import(&text, id, &target).unwrap();
        let imported = EditableMaterialAsset::reopen(&bundle).unwrap();
        assert_eq!(imported.root.id, id.to_string());
        assert_eq!(imported.selected_material, "m");
        assert_eq!(imported.dependencies, asset.dependencies);
        assert_eq!(imported.instances[0].palette_bindings[0].index, 1);
        assert_eq!(
            imported.instances[0].palette_bindings[0].key.asset,
            id.to_string()
        );
        let imported_pixels = imported.root.project.materials[0].rows[1].tiles[0]
            .image
            .as_ref()
            .unwrap();
        assert_eq!(imported_pixels.planes, pixels.planes);
        assert!(imported_pixels.reference.is_none());

        target.palette.colors.pop();
        let unmatched =
            EditableMaterialAsset::reopen(&import(&text, id, &target).unwrap()).unwrap();
        assert!(unmatched.instances[0].palette_bindings.is_empty());
        assert_eq!(
            unmatched.root.project.materials[0].rows[0].tiles[0].parameters,
            imported.root.project.materials[0].rows[0].tiles[0].parameters,
        );
        assert!(import(SOURCE, id, &target).is_ok());
        assert!(import("project 1\nmaterial", id, &target).is_err());
    }
}
