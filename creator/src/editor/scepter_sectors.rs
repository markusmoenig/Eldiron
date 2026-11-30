use super::*;
use crate::docks::authoring::{authoring_field, sector_authoring};
use eldiron_scepter::SectorLookup;
use serde_json::{Value as Json, json};

const PAGE_SIZE: usize = 8;
const MAX_FOOTPRINT_POINTS: usize = 256;

impl Editor {
    pub(super) fn scepter_sector_lookup(&self, query: SectorLookup) -> Result<Json, String> {
        let regions = &self.documents.project.regions;
        let region = if let Some(region) = &query.region {
            regions.get(self.scepter_resolve_region_index(region)?)
        } else {
            regions
                .iter()
                .find(|region| region.id == self.server_ctx.shared.curr_region)
                .or_else(|| regions.first())
        }
        .ok_or("No region to inspect")?;
        let label = query
            .label
            .as_deref()
            .map(|label| label.trim().to_lowercase());
        if label.as_deref() == Some("") {
            return Err("Supply a nonempty sector label".into());
        }

        let offset = query.offset.unwrap_or(0);
        let mut match_count: usize = 0;
        let mut sectors = Vec::new();
        for sector in &region.map.sectors {
            let selected = region.map.selected_sectors.contains(&sector.id);
            if query.id.is_some_and(|id| id != sector.id)
                || (query.id.is_none() && label.is_none() && !selected)
            {
                continue;
            }
            let data = sector_authoring(sector);
            let title = authoring_field(data.as_ref(), "title");
            if let Some(label) = &label
                && sector.name.trim().to_lowercase() != *label
                && !title.is_some_and(|title| title.to_lowercase() == *label)
            {
                continue;
            }
            match_count += 1;
            if match_count <= offset || sectors.len() == PAGE_SIZE {
                continue;
            }

            let bbox = sector.bounding_box(&region.map);
            let center = sector.center(&region.map);
            let footprint_omitted = sector.linedefs.len() > MAX_FOOTPRINT_POINTS;
            let footprint = if footprint_omitted {
                None
            } else {
                sector.footprint_shape(&region.map)
            };
            let description = authoring_field(data.as_ref(), "description");
            sectors.push(json!({
                "id": sector.id,
                "creator_id": sector.creator_id,
                "name": bounded_text(&sector.name, 192),
                "authoring_title": title.map(|title| bounded_text(title, 192)),
                "description": description.map(|description| bounded_text(description, 768)),
                "description_truncated": description.is_some_and(|description| description.len() > 768),
                "selected": selected,
                "bbox": {"min": [bbox.min.x, bbox.min.y], "max": [bbox.max.x, bbox.max.y]},
                "center": center.map(|center| [center.x, center.y]),
                "footprint": footprint,
                "footprint_omitted": footprint_omitted,
            }));
        }
        let end = offset.saturating_add(sectors.len());
        Ok(json!({
            "region": {"id": region.id, "name": bounded_text(&region.name, 192)},
            "sectors": sectors,
            "match_count": match_count,
            "next_offset": (end < match_count).then_some(end),
        }))
    }
}

fn bounded_text(text: &str, max_bytes: usize) -> &str {
    &text[..text.floor_char_boundary(max_bytes)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scepter_sector_lookup_reads_authoring_label_on_large_village_map() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../test_projects/Village2DIso.eldiron");
        let mut project =
            shared::project_io::decode_project_streaming(&std::fs::read(path).unwrap()).unwrap();
        let region = &mut project.regions[0];
        let id = super::super::scepter_map::polygon(
            &mut region.map,
            &[[4., 4.], [9., 4.], [9., 9.], [4., 9.]],
            "",
            None,
        )
        .unwrap();
        let sector = region.map.find_sector_mut(id).unwrap();
        sector.properties.set(
            "data",
            Value::Str("title = 'Windmill'\ndescription = 'A windmill'".into()),
        );
        region.map.selected_sectors = vec![id];
        let region_id = region.id;
        let editor = Editor::with_project(project);
        let region_request = ScepterRegionRequest {
            id: Some(region_id.to_string()),
            name: None,
            include_tiles: false,
            include_ascii: false,
        };
        let snapshot = editor.scepter_region_snapshot(&region_request);
        assert!(snapshot.to_string().len() > 192 * 1024);
        let summary = editor.scepter_region_summary(&region_request);
        assert!(
            summary["map"]["named_sectors"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s["id"] == id && s["name"] == "" && s["authoring_title"] == "Windmill")
        );
        for query in [
            SectorLookup::default(),
            SectorLookup {
                id: Some(id),
                ..Default::default()
            },
            SectorLookup {
                label: Some("wInDmIlL".into()),
                ..Default::default()
            },
        ] {
            let result = editor.scepter_sector_lookup(query).unwrap();
            assert_eq!(result["match_count"], 1);
            assert!(result.to_string().len() < 4096);
            let sector = &result["sectors"][0];
            assert_eq!(sector["id"], id);
            assert_eq!(sector["authoring_title"], "Windmill");
            assert_eq!(sector["description"], "A windmill");
            assert_eq!(sector["bbox"], json!({"min":[4.0, 4.0],"max":[9.0, 9.0]}));
            assert_eq!(
                sector["footprint"]["regions"][0]["outer"]
                    .as_array()
                    .unwrap()
                    .len(),
                4
            );
        }
    }

    #[test]
    fn scepter_sector_lookup_preserves_ambiguous_matches_across_pages() {
        let mut project = Project::default();
        for id in 0..10 {
            let mut sector = rusterix::Sector::new(id, vec![]);
            if id % 2 == 0 {
                sector.name = "Windmill".into();
                sector
                    .properties
                    .set("data", Value::Str("Invalid TOML".into()));
            } else {
                sector
                    .properties
                    .set("data", Value::Str("title = 'windmill'".into()));
            }
            project.regions[0].map.sectors.push(sector);
        }
        let editor = Editor::with_project(project);
        let first = editor
            .scepter_sector_lookup(SectorLookup {
                label: Some(" Windmill ".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(first["match_count"], 10);
        assert_eq!(first["next_offset"], 8);
        assert_eq!(first["sectors"][0]["name"], "Windmill");
        assert!(first["sectors"][0]["authoring_title"].is_null());
        let second = editor
            .scepter_sector_lookup(SectorLookup {
                label: Some("windmill".into()),
                offset: Some(8),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(second["match_count"], 10);
        assert_eq!(second["sectors"][1]["id"], 9);
        assert!(second["next_offset"].is_null());
    }
}
