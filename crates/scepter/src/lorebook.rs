use crate::ScepterCapability;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;

/// One command parameter entry in the Scepter Lorebook.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScepterParamMeta {
    pub name: String,
    pub description: String,
    pub required: bool,
    pub schema: String,
}

impl ScepterParamMeta {
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        required: bool,
        schema: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            required,
            schema: schema.into(),
        }
    }
}

/// Machine-readable help for a single Scepter command.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScepterCommandMeta {
    #[serde(default)]
    pub implemented: bool,
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub params: Vec<ScepterParamMeta>,
    #[serde(default)]
    pub previewable: bool,
    #[serde(default)]
    pub undoable: bool,
    #[serde(default)]
    pub capabilities: Vec<ScepterCapability>,
    #[serde(default)]
    pub examples: Vec<serde_json::Value>,
}

impl ScepterCommandMeta {
    pub fn new(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            implemented: false,
            description: description.into(),
            params: Vec::new(),
            previewable: false,
            undoable: false,
            capabilities: Vec::new(),
            examples: Vec::new(),
        }
    }

    pub fn params(mut self, params: Vec<ScepterParamMeta>) -> Self {
        self.params = params;
        self
    }

    pub fn capabilities(mut self, capabilities: Vec<ScepterCapability>) -> Self {
        self.capabilities = capabilities;
        self
    }

    pub fn previewable(mut self) -> Self {
        self.previewable = true;
        self
    }

    pub fn undoable(mut self) -> Self {
        self.undoable = true;
        self
    }

    pub fn examples(mut self, examples: Vec<serde_json::Value>) -> Self {
        self.examples = examples;
        self
    }
}

/// The live Scepter command catalog.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ScepterLorebook {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub guide: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quick_start: Vec<String>,
    pub commands: BTreeMap<String, ScepterCommandMeta>,
}

impl ScepterLorebook {
    pub fn built_in() -> Self {
        let mut lorebook = Self {
            guide: "https://eldiron.com/docs/creator/scepter_remote_editing/".into(),
            quick_start: [
                "Use a local HTTP client on the same machine as desktop Creator. Open the project in Creator before making requests.",
                "GET /scepter/project to read the open project, session, and revision.",
                "POST {command, params} to /scepter/command with Content-Type: application/json. Use commands with implemented: true.",
                "Read editor.context for the active region and selection. Use sector.lookup to find a sector by name, Authoring title, ID or selection and read its footprint and description.",
                "Use project.preview_transaction for a staged preview and project.transaction to apply the same operations.",
                "For mutations, pass request_id, session, and revision at the top level. On HTTP 409, reread the project and affected content before retrying.",
                "On HTTP 202, poll GET /scepter/job?request_id=<request_id> until the job finishes.",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
            ..Self::default()
        };
        for mut command in built_in_commands() {
            command.implemented = crate::creator_implements(&command.name);
            lorebook.commands.insert(command.name.clone(), command);
        }
        for (name, description) in [
            (
                "editor.context",
                "Read current region, viewport, tool, camera, selection, stream and change cursor.",
            ),
            (
                "editor.select",
                "Select explicit map target IDs. Requires request_id, session and revision. params: {region?,targets,vertices?,linedefs?,faces?,geometry_vertices?}.",
            ),
            (
                "editor.focus",
                "Focus a region and camera. params: {region?,view?,center:[x,y,z],position?,scale?}. Requires edit context.",
            ),
            (
                "project.changes",
                "Bounded change feed. params: {after:sequence,stream?:UUID,limit?:64}. Handle reset_required by reading context/snapshots.",
            ),
            (
                "entity.templates",
                "List project/ruleset item and character templates and setup TOML.",
            ),
            (
                "region.entities",
                "Read placed character/item instances with positions, template IDs and TOML. params: {region?}.",
            ),
            (
                "project.transaction",
                "Atomic material, mesh, composition, sector, geometry, entity and paint operations. Prepares off the UI thread, rechecks revision and adds one undo step.",
            ),
            (
                "project.preview_transaction",
                "Render a staged transaction without publishing. Use the returned session and revision to apply the same operations.",
            ),
            (
                "material.list",
                "Project palette and material/composition IDs.",
            ),
            (
                "material.get",
                "Read editable MZ bundle, composition and map binding. params: {id:UUID}.",
            ),
            (
                "material.validate",
                "Validate an MZ PBR bundle against the project palette. params: {bundle:string}.",
            ),
            (
                "mesh.get",
                "Read an editable MZ mesh recipe and its 2D isometric bake settings. params: {id:UUID}.",
            ),
            (
                "composition.get",
                "Read layered composition and map binding. params: {id:UUID}.",
            ),
            (
                "surface.list",
                "Read map geometry and material bindings. params: {region:{id:UUID}}.",
            ),
        ] {
            let mut meta = ScepterCommandMeta::new(name, description);
            meta.implemented = true;
            meta.capabilities = if matches!(
                name,
                "project.transaction" | "editor.select" | "editor.focus"
            ) {
                if name == "project.transaction" {
                    vec![
                        ScepterCapability::ProjectWrite,
                        ScepterCapability::RegionWrite,
                        ScepterCapability::Undo,
                    ]
                } else {
                    vec![ScepterCapability::ProjectWrite]
                }
            } else if name == "project.preview_transaction" {
                vec![ScepterCapability::ProjectRead, ScepterCapability::Preview]
            } else {
                vec![ScepterCapability::ProjectRead]
            };
            meta.undoable = name == "project.transaction";
            meta.previewable = name == "project.preview_transaction";
            meta.params = match name {
                "project.transaction" => vec![
                    ScepterParamMeta::new(
                        "operations",
                        "1–128 typed {op,params} operations. Ops: material_put, mesh_put (id, recipe, blocking?), composition_put/copy, surface_apply, paint_cells/rect, erase_cells, sector_create/update (with optional data TOML), geometry_create, entity_place/update, map_copy/transform/delete. Map targets: sectors(integer IDs), geometry/characters/items(UUIDs). 3D uses X/Y/Z, 2D X/Z; rotation_y is degrees.",
                        true,
                        "array",
                    ),
                    ScepterParamMeta::new(
                        "dry_run",
                        "Validate without publishing or undo",
                        false,
                        "boolean",
                    ),
                ],
                "project.preview_transaction" => vec![
                    ScepterParamMeta::new(
                        "operations",
                        "Same operations as project.transaction",
                        true,
                        "array",
                    ),
                    ScepterParamMeta::new(
                        "preview",
                        "Same parameters as region.render_preview",
                        true,
                        "object",
                    ),
                ],
                "project.changes" => vec![
                    ScepterParamMeta::new("after", "Last consumed sequence", false, "integer"),
                    ScepterParamMeta::new(
                        "stream",
                        "Stream UUID from editor.context; handle reset_required",
                        false,
                        "string",
                    ),
                    ScepterParamMeta::new("limit", "1–128 events (default 64)", false, "integer"),
                ],
                "editor.select" => vec![
                    ScepterParamMeta::new(
                        "targets",
                        "Map targets include sectors, geometry, characters, and items",
                        true,
                        "object",
                    ),
                    ScepterParamMeta::new(
                        "region",
                        "{id:UUID} or {name:unique name}; active region by default",
                        false,
                        "object",
                    ),
                    ScepterParamMeta::new(
                        "faces",
                        "[object UUID, face index] pairs; also supports geometry_vertices and vertices/linedefs",
                        false,
                        "array",
                    ),
                ],
                "editor.focus" => vec![
                    ScepterParamMeta::new(
                        "center",
                        "World X/Y/Z focus",
                        true,
                        "[number,number,number]",
                    ),
                    ScepterParamMeta::new(
                        "view",
                        "2d, 2d_iso, iso, orbit or firstp",
                        false,
                        "string",
                    ),
                    ScepterParamMeta::new("region", "Region reference", false, "object"),
                    ScepterParamMeta::new(
                        "position",
                        "3D camera anchor",
                        false,
                        "[number,number,number]",
                    ),
                    ScepterParamMeta::new("scale", "2D zoom or isometric scale", false, "number"),
                ],
                "region.entities" | "surface.list" => vec![ScepterParamMeta::new(
                    "region",
                    "Region reference. Defaults to the active region.",
                    false,
                    "object",
                )],
                "material.get" | "composition.get" | "mesh.get" => {
                    vec![ScepterParamMeta::new("id", "Asset UUID", true, "string")]
                }
                "material.validate" => vec![ScepterParamMeta::new(
                    "bundle",
                    "Editable MZ material bundle encoded as a string",
                    true,
                    "string",
                )],
                _ => vec![],
            };
            if name == "project.preview_transaction" {
                meta.examples.push(json!({
                    "command": "project.preview_transaction",
                    "params": {
                        "operations": [{
                            "op": "sector_create",
                            "params": {
                                "region": {"name": "Harbor"},
                                "name": "Courtyard",
                                "polygon": [[2, 4], [6, 4], [6, 8], [2, 8]],
                                "floor": {"alias": "Street"},
                                "data": "description = \"A cobbled courtyard.\""
                            }
                        }],
                        "preview": {
                            "region": {"name": "Harbor"},
                            "view": "2d_iso",
                            "bounds": [1, 3, 6, 6],
                            "size": [768, 512]
                        }
                    }
                }));
            }

            lorebook.commands.insert(name.into(), meta);
        }
        lorebook
    }

    pub fn list_commands(&self) -> Vec<&str> {
        self.commands.keys().map(String::as_str).collect()
    }

    pub fn describe_command(&self, name: &str) -> Option<&ScepterCommandMeta> {
        self.commands.get(name)
    }
}

pub fn built_in_commands() -> Vec<ScepterCommandMeta> {
    use ScepterCapability::*;

    vec![
        ScepterCommandMeta::new(
            "scepter.help",
            "Return high-level help for Eldiron Scepter and its Lorebook.",
        )
        .capabilities(vec![ProjectRead]),
        ScepterCommandMeta::new(
            "scepter.list_commands",
            "List all commands currently exposed by the Scepter Lorebook.",
        )
        .capabilities(vec![ProjectRead]),
        ScepterCommandMeta::new(
            "scepter.describe_command",
            "Describe one command, including parameters, examples, and capabilities.",
        )
        .params(vec![ScepterParamMeta::new(
            "name",
            "Stable command name such as region.paint_rect.",
            true,
            "string",
        )])
        .capabilities(vec![ProjectRead]),
        ScepterCommandMeta::new("graph.owners", "List editable Behavior and Entity Nodes owner keys and their project object names.")
            .capabilities(vec![ProjectRead]),
        ScepterCommandMeta::new("graph.get", "Read a graph and the node/event catalog available for its owner. Params: {owner,branch?}. The response lists branch, node, port and row IDs and the serialized control values accepted by graph.edit.")
            .capabilities(vec![ProjectRead]),
        ScepterCommandMeta::new("graph.open", "Open a graph or branch in Creator. Params: {owner,branch?}.")
            .capabilities(vec![ToolSelect]),
        ScepterCommandMeta::new("graph.duplicate_branch", "Duplicate a graph branch using Creator's graph copy and paste. Params: {owner,branch?}.")
            .capabilities(vec![ProjectWrite]).undoable(),
        ScepterCommandMeta::new("graph.add_node", "Add a catalog node with {target:{owner,branch?},definition,position:[x,y]}. Trigger definitions create their own branch. Opens the graph in Creator.")
            .capabilities(vec![ProjectWrite]).undoable(),
        ScepterCommandMeta::new("graph.edit", "Edit a graph with {target:{owner,branch?},edits:[...]}. Ops: move_node {node,position}, fold_node {node,folded}, remove_node {node}, set_value {node,row,value} (use row UUID or key and the tagged value from graph.get), connect {from,to} (port UUIDs), disconnect {connection}, set_branch_enabled {enabled}, tidy_branch, remove_branch. One normal graph undo step for a changed batch.")
            .capabilities(vec![ProjectWrite]).undoable(),
        ScepterCommandMeta::new("graph.undo", "Undo on the graph's normal Creator history. Params: {owner,branch?}.")
            .capabilities(vec![ProjectWrite]),
        ScepterCommandMeta::new("graph.redo", "Redo on the graph's normal Creator history. Params: {owner,branch?}.")
            .capabilities(vec![ProjectWrite]),
        ScepterCommandMeta::new("map.get", "Read the editable map of a screen or prefab. Params: {kind:'screen'|'prefab',id}. Includes screen settings and widget IDs, or prefab geometry IDs and part ownership.")
            .capabilities(vec![ProjectRead]),
        ScepterCommandMeta::new("map.select", "Open a screen or prefab and select its map elements for normal Creator tools and actions. Params: {target:{kind,id},sectors?,vertices?,linedefs?,geometry?,faces?,geometry_vertices?,edges?}. For 3D entries use [object UUID,index] pairs or [object UUID,vertex index,vertex index] for edges.")
            .capabilities(vec![ToolSelect]),
        ScepterCommandMeta::new("screen.edit", "Edit a screen in one normal undo step. Params: {id,edits:[...]}. Ops: set_settings {data:TOML}; add_widget {name,polygon:[[x,y],...],data?:TOML,layer?,source?:TileSelector}; edit_widget {widget:creator UUID,name?,polygon?,data?,layer?,source?}; remove_widget {widget:creator UUID}.")
            .capabilities(vec![ProjectWrite]).undoable(),
        ScepterCommandMeta::new("prefab.edit", "Edit one prefab with {id,edits:[...]}, applied as one normal undo step. Ops: add_geometry {part,name,shape:box|cylinder|floor|ceiling,min,max,segments?,source?}; transform_geometry {objects,translation?,pivot?,rotation_y?,scale?}; remove_geometry {objects}; edit_mesh {objects?,vertices?,faces?,edges?,edit:{kind,...}} (move_vertices {delta}, push_faces {distance}, delete_faces, delete_vertices, merge_vertices, fill, split_edges, apply_source {source:TileSelector|null}); create_part {name,objects}; move_to_part {part,objects}; set_parent {part,parent:UUID|null}; remove_part {part}; create_support_surface {name,faces:[[object UUID,index],...]}; remove_support_surface {surface}.")
            .capabilities(vec![ProjectWrite]).undoable(),
        ScepterCommandMeta::new("prefab.graph.get", "Read a prefab part's graph and catalog. Params: {id:prefab UUID,part?:part UUID}. Lists the available parts.")
            .capabilities(vec![ProjectRead]),
        ScepterCommandMeta::new("prefab.graph.edit", "Edit the prefab part graph with {id,part,edits:[...]}. Supports add_node {definition,position} and graph.edit's move_node, fold_node, remove_node, set_value, connect, disconnect and tidy_branch. Batches compile and apply as one normal undo step.")
            .capabilities(vec![ProjectWrite]).undoable(),
        ScepterCommandMeta::new("project.describe", "Describe the open Eldiron project.")
            .capabilities(vec![ProjectRead]),
        ScepterCommandMeta::new("project.objects", "Browse the entire project tree. Kinds are region, character, item, screen, avatar, tileset, asset, prefab.")
            .params(vec![
                ScepterParamMeta::new("kind", "Filter by object kind.", false, "ProjectObjectKind"),
                ScepterParamMeta::new("offset", "Start at this object index.", false, "integer"),
                ScepterParamMeta::new("limit", "Page size, up to 256.", false, "integer"),
            ])
            .capabilities(vec![ProjectRead]),
        ScepterCommandMeta::new("project.read_object", "Inspect a project object by {kind,id} from project.objects.")
            .capabilities(vec![ProjectRead]),
        ScepterCommandMeta::new("project.select_object", "Select {kind,id} in Creator, including non-map objects. Then use action.list and tool.list to discover operations for this context.")
            .capabilities(vec![ProjectRead, ToolSelect]),
        ScepterCommandMeta::new("project.create_object", "Create a region, character, item, screen, or avatar with {kind,name}.")
            .capabilities(vec![ProjectWrite]).undoable(),
        ScepterCommandMeta::new("project.rename_object", "Rename an object with {target:{kind,id},name}.")
            .capabilities(vec![ProjectWrite]).undoable(),
        ScepterCommandMeta::new("project.remove_object", "Remove a project object with {kind,id}, using Creator's normal undo history.")
            .capabilities(vec![ProjectWrite]).undoable(),
        ScepterCommandMeta::new("project.save", "Save the open project to its current file.")
            .capabilities(vec![ProjectWrite]),
        ScepterCommandMeta::new("project.undo", "Undo the last undoable Creator change.")
            .capabilities(vec![Undo, ProjectWrite])
            .undoable(),
        ScepterCommandMeta::new("project.redo", "Redo the next redoable Creator change.")
            .capabilities(vec![Undo, ProjectWrite])
            .undoable(),
        ScepterCommandMeta::new("region.list", "List regions in the open project.")
            .capabilities(vec![RegionRead]),
        ScepterCommandMeta::new(
            "region.snapshot",
            "Read all sectors, vertices, tile sources and entities in a region. Raw polygon points use [x,z,height]. Use sector.lookup for an individual or selected sector, especially on large maps.",
        )
        .params(vec![
            ScepterParamMeta::new(
                "region",
                "Optional region id or name. Defaults to Creator's current region.",
                false,
                "RegionRef",
            ),
            ScepterParamMeta::new(
                "include_tiles",
                "Include a project tile lookup table in the response.",
                false,
                "boolean",
            ),
        ])
        .capabilities(vec![RegionRead, TileRead])
        .examples(vec![json!({
            "command": "region.snapshot",
            "params": {
                "region": { "name": "Harbor" },
                "include_tiles": true
            }
        })]),
        ScepterCommandMeta::new(
            "region.summary",
            "Read a map summary with bounds, sector names and Authoring titles, source usage, blocking/walkable roles, entities, items, and a coarse visual layout.",
        )
        .params(vec![
            ScepterParamMeta::new(
                "region",
                "Optional region id or name. Defaults to Creator's current region.",
                false,
                "RegionRef",
            ),
            ScepterParamMeta::new(
                "include_ascii",
                "Include a coarse ASCII overview of tile roles and placed actors/items.",
                false,
                "boolean",
            ),
        ])
        .capabilities(vec![RegionRead, TileRead])
        .examples(vec![json!({
            "command": "region.summary",
            "params": {
                "region": { "name": "Dungeon" },
                "include_ascii": true
            }
        })]),
        ScepterCommandMeta::new(
            "sector.lookup",
            "Read focused sector details, including its Authoring title, description, bounds and footprint in [x,z] map coordinates. Match a numeric sector ID or an exact case-insensitive label against either the sector name or its Authoring TOML title. With no ID or label, inspect the current selection. Check match_count for ambiguity and use next_offset to read more matches.",
        )
        .params(vec![
            ScepterParamMeta::new("region", "Region ID or name. Defaults to the active region.", false, "RegionRef"),
            ScepterParamMeta::new("id", "Numeric sector ID in the region.", false, "integer"),
            ScepterParamMeta::new("label", "Sector name or Authoring title.", false, "string"),
            ScepterParamMeta::new("offset", "Read the next page of matches starting at this offset.", false, "integer"),
        ])
        .capabilities(vec![RegionRead])
        .examples(vec![
            json!({"command":"sector.lookup","params":{"label":"Windmill"}}),
            json!({"command":"sector.lookup","params":{"id":32}}),
        ]),
        ScepterCommandMeta::new(
            "region.render_preview",
            "Render a preview image for a region or region bounds.",
        )
        .params(vec![
            ScepterParamMeta::new("region", "Region id or name.", true, "RegionRef"),
            ScepterParamMeta::new(
                "bounds",
                "Optional [x, z, width, depth] bounds. Extents must be positive and at most 256.",
                false,
                "[integer; 4]",
            ),
            ScepterParamMeta::new("zoom", "Pixels per world unit in 2D views.", false, "number"),
            ScepterParamMeta::new(
                "view",
                "2d, 2d_iso (sprite isometric), iso (3D isometric), or 3d (perspective).",
                false,
                "string",
            ),
            ScepterParamMeta::new("size", "Width and height in pixels, each 64–1024.", false, "[integer; 2]"),
            ScepterParamMeta::new(
                "camera",
                "Explicit center [x,y,z], with optional position, scale, azimuth, elevation, fov, and pitch.",
                false,
                "object",
            ),
            ScepterParamMeta::new("editor_view", "Capture the active editor camera.", false, "boolean"),
            ScepterParamMeta::new("animation_frame", "Engine animation tick to capture.", false, "integer"),
        ])
        .capabilities(vec![RegionRead, Preview])
        .previewable()
        .examples(vec![json!({
            "command": "region.render_preview",
            "params": {
                "region": { "name": "Harbor" },
                "bounds": [-12, -24, 20, 16],
                "view": "2d_iso",
                "size": [768, 512],
                "zoom": 28
            }
        })]),
        ScepterCommandMeta::new(
            "region.paint_rect",
            "Paint a rectangular area in a 2D region using a tile selector.",
        )
        .params(vec![
            ScepterParamMeta::new("region", "Region id or name.", true, "RegionRef"),
            ScepterParamMeta::new(
                "tile",
                "Tile id, alias, or semantic query.",
                true,
                "TileSelector",
            ),
            ScepterParamMeta::new("rect", "[x, z, width, depth] in grid cells.", true, "[integer; 4]"),
            ScepterParamMeta::new("layer", "Numeric layer 0–255 encoded as a string. Defaults to 1.", false, "string"),
            ScepterParamMeta::new(
                "select",
                "Select painted sectors in Creator after applying. Defaults to false.",
                false,
                "boolean",
            ),
            ScepterParamMeta::new(
                "replace_existing",
                "Clear existing drawable tile sectors overlapping target cells before painting. Defaults to true.",
                false,
                "boolean",
            ),
        ])
        .capabilities(vec![RegionWrite, TileRead])
        .previewable()
        .undoable()
        .examples(vec![json!({
            "command": "region.paint_rect",
            "params": {
                "region": { "name": "Harbor" },
                "tile": { "alias": "stone_floor_dark" },
                "rect": [4, 4, 12, 8]
            }
        })]),
        ScepterCommandMeta::new(
            "region.paint_outline",
            "Paint the perimeter of a rectangular area in a 2D region with {region,tile,rect:[x,z,width,depth],layer?}.",
        )
        .capabilities(vec![RegionWrite, TileRead])
        .previewable()
        .undoable(),
        ScepterCommandMeta::new(
            "region.paint_cells",
            "Paint explicit 2D grid cells in a region, replacing existing cells by default.",
        )
        .params(vec![
            ScepterParamMeta::new("region", "Region id or name.", true, "RegionRef"),
            ScepterParamMeta::new(
                "tile",
                "Tile id, alias, or semantic query.",
                true,
                "TileSelector",
            ),
            ScepterParamMeta::new("cells", "Array of [x, z] grid cells.", true, "[[integer; 2]]"),
            ScepterParamMeta::new("layer", "Numeric layer 0–255 encoded as a string. Defaults to 1.", false, "string"),
            ScepterParamMeta::new(
                "select",
                "Select painted sectors in Creator after applying. Defaults to false.",
                false,
                "boolean",
            ),
            ScepterParamMeta::new(
                "replace_existing",
                "Clear existing drawable tile sectors overlapping target cells before painting. Defaults to true.",
                false,
                "boolean",
            ),
        ])
        .capabilities(vec![RegionWrite, TileRead])
        .previewable()
        .undoable()
        .examples(vec![json!({
            "command": "region.paint_cells",
            "params": {
                "region": { "name": "Harbor" },
                "tile": { "role": "Road" },
                "cells": [[-3, -14], [-3, -13], [-3, -12]],
                "replace_existing": true
            }
        })]),
        ScepterCommandMeta::new(
            "region.create_sector",
            "Create a named gameplay sector from a polygon.",
        )
        .capabilities(vec![RegionWrite])
        .previewable()
        .undoable(),
        ScepterCommandMeta::new(
            "region.place_item",
            "Place a region-local item instance from an item template.",
        )
        .capabilities(vec![RegionWrite, ProjectRead])
        .previewable()
        .undoable(),
        ScepterCommandMeta::new(
            "region.place_character",
            "Place a region-local character instance from a character template.",
        )
        .capabilities(vec![RegionWrite, ProjectRead])
        .previewable()
        .undoable(),
        ScepterCommandMeta::new("tile.list", "List tile metadata and IDs using optional filters.")
            .params(vec![
                ScepterParamMeta::new("role", "Filter by tile role.", false, "string"),
                ScepterParamMeta::new("kind", "Filter by procedural kind.", false, "string"),
                ScepterParamMeta::new("style", "Filter by procedural style.", false, "string"),
            ])
            .capabilities(vec![TileRead]),
        ScepterCommandMeta::new(
            "tile.contact_sheet",
            "Render a contact sheet for visual tile selection.",
        )
        .params(vec![
            ScepterParamMeta::new("tiles", "Ordered tile IDs or selectors, up to 64.", true, "TileSelector[]"),
            ScepterParamMeta::new("columns", "Number of columns, up to 12.", false, "integer"),
        ])
        .capabilities(vec![TileRead, Preview])
        .previewable(),
        ScepterCommandMeta::new(
            "tile.create_from_rgba",
            "Create a tile from RGBA8 pixel data and optional metadata.",
        )
        .params(vec![
            ScepterParamMeta::new("name", "Default tile alias.", true, "string"),
            ScepterParamMeta::new("width", "Image width in pixels.", true, "integer"),
            ScepterParamMeta::new("height", "Image height in pixels.", true, "integer"),
            ScepterParamMeta::new("rgba_base64", "Base64 encoding of width * height * 4 raw bytes.", true, "string"),
            ScepterParamMeta::new("role", "Creator tile role.", false, "string"),
            ScepterParamMeta::new("blocking", "2D collision flag.", false, "boolean"),
        ])
        .capabilities(vec![TileWrite])
        .previewable()
        .undoable(),
        ScepterCommandMeta::new(
            "tile.set_meta",
            "Update tile metadata such as alias, role, blocking, and procedural tags.",
        )
        .params(vec![
            ScepterParamMeta::new("tile", "Tile id, alias, or semantic query.", true, "TileSelector"),
            ScepterParamMeta::new("alias", "Optional replacement alias.", false, "string"),
            ScepterParamMeta::new("role", "Optional Creator tile role.", false, "string"),
            ScepterParamMeta::new(
                "procedural_kind",
                "Optional procedural kind such as floor, wall, door, tree, or prop.",
                false,
                "string",
            ),
            ScepterParamMeta::new(
                "procedural_style",
                "Optional procedural style such as stone, forest, crypt, or town.",
                false,
                "string",
            ),
            ScepterParamMeta::new("blocking", "Optional 2D collision flag.", false, "boolean"),
        ])
        .capabilities(vec![TileRead, TileWrite])
        .previewable()
        .undoable()
        .examples(vec![json!({
            "command": "tile.set_meta",
            "params": {
                "tile": { "alias": "stone_floor_02" },
                "role": "Dungeon",
                "procedural_kind": "floor",
                "procedural_style": "crypt",
                "blocking": false
            }
        })]),
        ScepterCommandMeta::new("tileset.list", "List tilesets available to Creator.")
            .capabilities(vec![TileRead]),
        ScepterCommandMeta::new(
            "tileset.inspect",
            "Inspect a tileset image, its grid metadata, and imported tile coverage.",
        )
        .params(vec![ScepterParamMeta::new(
            "tileset",
            "Optional tileset id, filename, or display name.",
            false,
            "string",
        )])
        .capabilities(vec![TileRead, Preview])
        .previewable(),
        ScepterCommandMeta::new(
            "tileset.grid_detect",
            "Detect or suggest a tileset grid for cell-based import.",
        )
        .params(vec![ScepterParamMeta::new(
            "tileset",
            "Tileset id, filename, or display name.",
            true,
            "string",
        )])
        .capabilities(vec![TileRead, Preview])
        .previewable(),
        ScepterCommandMeta::new(
            "tileset.list_unimported",
            "List tileset cells or ranges that have not yet been imported into the tile system.",
        )
        .params(vec![
            ScepterParamMeta::new("tileset", "Tileset id or display name.", true, "string"),
            ScepterParamMeta::new("offset", "Start at this grid cell index.", false, "integer"),
            ScepterParamMeta::new("limit", "Page size, up to 1024 cells.", false, "integer"),
        ])
        .capabilities(vec![TileRead]),
        ScepterCommandMeta::new(
            "tileset.import_tile",
            "Import one tileset cell as a tile with optional metadata.",
        )
        .params(vec![
            ScepterParamMeta::new("tileset", "Tileset id, filename, or display name.", true, "string"),
            ScepterParamMeta::new("cell", "Cell x and y in the tileset grid.", true, "[integer; 2]"),
            ScepterParamMeta::new("meta", "Optional tile metadata.", false, "TilesetTileMeta"),
        ])
        .capabilities(vec![TileRead, TileWrite])
        .previewable()
        .undoable(),
        ScepterCommandMeta::new(
            "tileset.import_anim",
            "Import multiple tileset cells as one animated tile.",
        )
        .params(vec![
            ScepterParamMeta::new("tileset", "Tileset id, filename, or display name.", true, "string"),
            ScepterParamMeta::new("cells", "Ordered animation cells.", true, "[integer; 2][]"),
            ScepterParamMeta::new("meta", "Optional tile metadata.", false, "TilesetTileMeta"),
        ])
        .capabilities(vec![TileRead, TileWrite])
        .previewable()
        .undoable(),
        ScepterCommandMeta::new(
            "tileset.import_multi",
            "Import a rectangular tileset range as a multi-tile group.",
        )
        .params(vec![
            ScepterParamMeta::new("tileset", "Tileset id, filename, or display name.", true, "string"),
            ScepterParamMeta::new("rect", "x, y, width, height in tileset cells.", true, "[integer; 4]"),
            ScepterParamMeta::new("name", "Created group name.", true, "string"),
            ScepterParamMeta::new("tags", "Optional searchable group tags.", false, "string[]"),
        ])
        .capabilities(vec![TileRead, TileWrite])
        .previewable()
        .undoable(),
        ScepterCommandMeta::new(
            "tileset.import_batch",
            "Import a planned batch of single tiles, animations, and multi-tile groups from one tileset.",
        )
        .params(vec![
            ScepterParamMeta::new("tileset", "Tileset id, filename, or display name.", true, "string"),
            ScepterParamMeta::new("grid_size", "Optional cell width and height override.", false, "[integer; 2]"),
            ScepterParamMeta::new("imports", "Tile, animation, and multi import specs.", true, "TilesetImportSpec[]"),
        ])
        .capabilities(vec![TileRead, TileWrite])
        .previewable()
        .undoable()
        .examples(vec![json!({
            "command": "tileset.import_batch",
            "params": {
                "tileset": "dungeon_a.png",
                "grid_size": [32, 32],
                "imports": [
                    {
                        "kind": "tile",
                        "cell": [4, 2],
                        "meta": {
                            "alias": "crypt_floor_cracked",
                            "role": "Dungeon",
                            "procedural_kind": "floor",
                            "procedural_style": "crypt"
                        }
                    },
                    {
                        "kind": "multi",
                        "rect": [8, 2, 2, 2],
                        "name": "crypt_pillar_cluster",
                        "tags": ["crypt", "pillar"]
                    }
                ]
            }
        })]),
        ScepterCommandMeta::new("script.get", "Read an Eldrin script from a target.")
            .params(vec![ScepterParamMeta::new(
                "target",
                "World, region, character, or item target. Character/item targets use project templates unless a region is supplied.",
                true,
                "ScriptTarget",
            )])
            .capabilities(vec![ScriptRead])
            .examples(vec![json!({
                "command": "script.get",
                "params": {
                    "target": {
                        "kind": "character",
                        "region": { "name": "Harbor" },
                        "name": "Old Smuggler"
                    }
                }
            })]),
        ScepterCommandMeta::new(
            "script.patch",
            "Apply a patch to an Eldrin script, optionally validating before apply.",
        )
        .params(vec![
            ScepterParamMeta::new(
                "target",
                "World, region, character, or item target.",
                true,
                "ScriptTarget",
            ),
            ScepterParamMeta::new(
                "patch",
                "Replacement Eldrin source for this first executable version.",
                true,
                "string",
            ),
            ScepterParamMeta::new(
                "validate",
                "Parse/validate before applying when validation support exists.",
                false,
                "boolean",
            ),
        ])
        .capabilities(vec![ScriptRead, ScriptWrite])
        .previewable()
        .undoable()
        .examples(vec![json!({
            "command": "script.patch",
            "params": {
                "target": { "kind": "item", "name": "Sign" },
                "patch": "on examine {\n    say(\"Weathered letters mark the path.\")\n}",
                "validate": true
            }
        })]),
        ScepterCommandMeta::new(
            "script.validate",
            "Validate Eldrin source for a target without applying it.",
        )
        .capabilities(vec![ScriptRead, Preview])
        .previewable(),
        ScepterCommandMeta::new(
            "action.list",
            "List Creator actions using stable non-localized ids, groups, applicability, and UI metadata.",
        )
        .params(vec![
            ScepterParamMeta::new(
                "group",
                "Optional stable group id such as camera, bake, face, or tile.",
                false,
                "string",
            ),
            ScepterParamMeta::new(
                "applicable_only",
                "Only return actions applicable to Creator's current context.",
                false,
                "boolean",
            ),
        ])
        .capabilities(vec![ActionRead])
        .examples(vec![json!({
            "command": "action.list",
            "params": { "group": "face", "applicable_only": true }
        })]),
        ScepterCommandMeta::new(
            "action.run",
            "Run one Creator action by stable id through its normal applicability, parameter, undo, and project hooks.",
        )
        .params(vec![
            ScepterParamMeta::new(
                "id",
                "Stable action id returned by action.list.",
                true,
                "string",
            ),
            ScepterParamMeta::new(
                "parameters_toml",
                "Optional action parameters using the same TOML representation as Creator's sidebar.",
                false,
                "string",
            ),
        ])
        .capabilities(vec![ActionExecute, ProjectWrite])
        .undoable()
        .examples(vec![json!({
            "command": "action.run",
            "params": {
                "id": "face.extrude",
                "parameters_toml": "amount = 2"
            }
        })]),
        ScepterCommandMeta::new(
            "action.run_script",
            "Run an Eldrin editor-automation script containing editor_action(id, parameters_toml) and editor_tool(id) calls.",
        )
        .params(vec![ScepterParamMeta::new(
            "source",
            "Eldrin source executed by the Creator action host.",
            true,
            "string",
        )])
        .capabilities(vec![ActionExecute, ToolSelect, ScriptRead, ProjectWrite])
        .undoable()
        .examples(vec![json!({
            "command": "action.run_script",
            "params": {
                "source": "editor_tool(\"tool.geometry\");\neditor_action(\"camera.isometric\", \"\");\neditor_action(\"face.extrude\", \"amount = 2\");"
            }
        })]),
        ScepterCommandMeta::new(
            "tool.list",
            "List Creator's long-lived interaction tools using stable non-localized ids.",
        )
        .params(vec![ScepterParamMeta::new(
            "include_hidden",
            "Include tools that are currently unavailable in the active editor context.",
            false,
            "boolean",
        )])
        .capabilities(vec![ToolRead]),
        ScepterCommandMeta::new(
            "tool.select",
            "Select a Creator interaction tool through its normal deactivate/activate lifecycle.",
        )
        .params(vec![ScepterParamMeta::new(
            "id",
            "Stable tool id returned by tool.list.",
            true,
            "string",
        )])
        .capabilities(vec![ToolSelect])
        .examples(vec![json!({
            "command": "tool.select",
            "params": { "id": "tool.geometry" }
        })]),
        ScepterCommandMeta::new(
            "attributes.get",
            "Read TOML attributes from a character or item template/instance.",
        )
        .params(vec![ScepterParamMeta::new(
            "target",
            "Character or item target. Add region to select a placed instance.",
            true,
            "ScriptTarget",
        )])
        .capabilities(vec![AttributeRead])
        .examples(vec![json!({
            "command": "attributes.get",
            "params": {
                "target": { "kind": "character", "name": "Orc" }
            }
        })]),
        ScepterCommandMeta::new(
            "attributes.patch",
            "Patch the [attributes] table of a character or item template/instance.",
        )
        .params(vec![
            ScepterParamMeta::new(
                "target",
                "Character or item target. Add region to select a placed instance.",
                true,
                "ScriptTarget",
            ),
            ScepterParamMeta::new(
                "values",
                "Attribute key/value pairs to set under [attributes]. JSON strings, numbers, booleans, arrays, and objects are converted to TOML.",
                false,
                "object",
            ),
            ScepterParamMeta::new(
                "remove",
                "Attribute keys to remove from [attributes].",
                false,
                "string[]",
            ),
            ScepterParamMeta::new(
                "validate",
                "Validate resulting TOML before applying.",
                false,
                "boolean",
            ),
        ])
        .capabilities(vec![AttributeRead, AttributeWrite])
        .previewable()
        .undoable()
        .examples(vec![json!({
            "command": "attributes.patch",
            "params": {
                "target": {
                    "kind": "character",
                    "region": { "name": "Harbor" },
                    "name": "Harbor Lookout"
                },
                "values": {
                    "faction": "dock_watch",
                    "visible": true,
                    "radius": 0.5
                },
                "remove": ["temporary_note"],
                "validate": true
            }
        })]),

    ]
}
