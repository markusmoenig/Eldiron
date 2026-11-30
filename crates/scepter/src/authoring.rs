use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphTarget {
    pub owner: String,
    #[serde(default)]
    pub branch: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphAddNode {
    pub target: GraphTarget,
    pub definition: String,
    pub position: [f32; 2],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphEdit {
    pub target: GraphTarget,
    pub edits: Vec<GraphOperation>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum GraphOperation {
    MoveNode {
        node: String,
        position: [f32; 2],
    },
    FoldNode {
        node: String,
        folded: bool,
    },
    RemoveNode {
        node: String,
    },
    SetValue {
        node: String,
        row: String,
        value: serde_json::Value,
    },
    Connect {
        from: String,
        to: String,
    },
    Disconnect {
        connection: String,
    },
    SetBranchEnabled {
        enabled: bool,
    },
    TidyBranch,
    RemoveBranch,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapSelection {
    pub target: crate::ProjectObjectRef,
    #[serde(default)]
    pub sectors: Vec<u32>,
    #[serde(default)]
    pub vertices: Vec<u32>,
    #[serde(default)]
    pub linedefs: Vec<u32>,
    #[serde(default)]
    pub geometry: Vec<String>,
    #[serde(default)]
    pub faces: Vec<(String, usize)>,
    #[serde(default)]
    pub geometry_vertices: Vec<(String, usize)>,
    #[serde(default)]
    pub edges: Vec<(String, usize, usize)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenEdit {
    pub id: String,
    pub edits: Vec<ScreenOperation>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum ScreenOperation {
    SetSettings {
        data: String,
    },
    AddWidget {
        name: String,
        polygon: Vec<[f32; 2]>,
        #[serde(default)]
        data: Option<String>,
        #[serde(default)]
        layer: Option<u8>,
        #[serde(default)]
        source: Option<crate::TileSelector>,
    },
    EditWidget {
        widget: String,
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        data: Option<String>,
        #[serde(default)]
        polygon: Option<Vec<[f32; 2]>>,
        #[serde(default)]
        layer: Option<u8>,
        #[serde(default)]
        source: Option<crate::TileSelector>,
    },
    RemoveWidget {
        widget: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrefabGraphTarget {
    pub id: String,
    #[serde(default)]
    pub part: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrefabGraphEdit {
    pub id: String,
    pub part: String,
    pub edits: Vec<PrefabGraphOperation>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PrefabGraphOperation {
    Add(AddPrefabNode),
    Edit(GraphOperation),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum AddPrefabNode {
    AddNode {
        definition: String,
        position: [f32; 2],
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrefabEdit {
    pub id: String,
    pub edits: Vec<PrefabOperation>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum PrefabOperation {
    AddGeometry {
        part: String,
        name: String,
        shape: String,
        min: [f32; 3],
        max: [f32; 3],
        #[serde(default)]
        segments: Option<u32>,
        #[serde(default)]
        source: Option<crate::TileSelector>,
    },
    TransformGeometry {
        objects: Vec<String>,
        #[serde(default)]
        translation: [f32; 3],
        #[serde(default)]
        pivot: [f32; 3],
        #[serde(default)]
        rotation_y: f32,
        #[serde(default = "unit_scale")]
        scale: [f32; 3],
    },
    RemoveGeometry {
        objects: Vec<String>,
    },
    EditMesh {
        #[serde(default)]
        objects: Vec<String>,
        #[serde(default)]
        vertices: Vec<(String, usize)>,
        #[serde(default)]
        faces: Vec<(String, usize)>,
        #[serde(default)]
        edges: Vec<(String, usize, usize)>,
        edit: PrefabMeshEdit,
    },
    CreatePart {
        name: String,
        objects: Vec<String>,
    },
    MoveToPart {
        part: String,
        objects: Vec<String>,
    },
    SetParent {
        part: String,
        parent: Option<String>,
    },
    RemovePart {
        part: String,
    },
    CreateSupportSurface {
        name: String,
        faces: Vec<(String, usize)>,
    },
    RemoveSupportSurface {
        surface: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum PrefabMeshEdit {
    MoveVertices { delta: [f32; 3] },
    PushFaces { distance: f32 },
    DeleteFaces,
    DeleteVertices,
    MergeVertices,
    Fill,
    SplitEdges,
    ApplySource { source: Option<crate::TileSelector> },
}

fn unit_scale() -> [f32; 3] {
    [1.; 3]
}
