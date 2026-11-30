use super::*;
use eldiron_scepter::{GraphAddNode, GraphEdit, GraphTarget};
use serde_json::{Value as Json, json};

pub(crate) enum GraphAction {
    Add(GraphAddNode),
    Open(GraphTarget),
    Duplicate(GraphTarget),
    Edit(GraphEdit),
    History(GraphTarget, bool),
}

impl GraphAction {
    pub(crate) fn target(&self) -> &GraphTarget {
        match self {
            Self::Add(c) => &c.target,
            Self::Edit(c) => &c.target,
            Self::Open(target) | Self::Duplicate(target) | Self::History(target, _) => target,
        }
    }
}

pub(crate) fn graph_context(project: &Project, owner: &str) -> Result<ProjectContext, String> {
    let id = super::scepter_authoring::parse_id;
    let context = match owner.split('/').collect::<Vec<_>>().as_slice() {
        ["behavior", "world"] => ProjectContext::WorldCode,
        ["behavior", "region", region] => ProjectContext::RegionCode(id(region)?),
        ["behavior", "region", region, "character", instance] => {
            ProjectContext::RegionCharacterInstance(id(region)?, id(instance)?)
        }
        ["behavior", "region", region, "item", instance] => {
            ProjectContext::RegionItemInstance(id(region)?, id(instance)?)
        }
        ["behavior", "region", region, "area", area] => {
            ProjectContext::RegionArea(id(region)?, id(area)?)
        }
        ["behavior", "character", character] => ProjectContext::CharacterCode(id(character)?),
        ["behavior", "item", item] => ProjectContext::ItemCode(id(item)?),
        ["entity", "character", character] => ProjectContext::CharacterData(id(character)?),
        ["entity", "item", item] => ProjectContext::ItemData(id(item)?),
        _ => return Err("Unknown graph owner. Use graph.owners to get owner keys".into()),
    };
    if !shared::graph_authoring::node_owner_exists(project, owner) {
        return Err("Graph owner no longer exists".into());
    }
    Ok(context)
}

impl Editor {
    pub(super) fn scepter_graph_owners(&self) -> Json {
        let project = &self.documents.project;
        let mut owners = vec![json!({"owner":"behavior/world","name":"World Behavior"})];
        for region in &project.regions {
            let key = format!("behavior/region/{}", region.id);
            owners.push(json!({"owner":key,"name":region.name}));
            for (id, character) in &region.characters {
                owners.push(json!({"owner":format!("{key}/character/{id}"),"name":character.name,"region":region.name}));
            }
            for (id, item) in &region.items {
                owners.push(json!({"owner":format!("{key}/item/{id}"),"name":item.name,"region":region.name}));
            }
            for (id, name) in crate::undo::project_helper::region_areas(region) {
                owners.push(
                    json!({"owner":format!("{key}/area/{id}"),"name":name,"region":region.name}),
                );
            }
        }
        for (kind, id, name) in project
            .characters
            .iter()
            .map(|(id, c)| ("character", id, &c.name))
            .chain(project.items.iter().map(|(id, c)| ("item", id, &c.name)))
        {
            for graph in ["behavior", "entity"] {
                owners.push(json!({"owner":format!("{graph}/{kind}/{id}"),"name":name}));
            }
        }
        json!({"owners":owners})
    }

    pub(super) fn scepter_graph_get(&self, target: GraphTarget) -> Result<Json, String> {
        let context = graph_context(&self.documents.project, &target.owner)?;
        #[cfg(feature = "native-ui")]
        {
            self.server_ctx
                .docks
                .write()
                .docks
                .get_mut("Nodes")
                .and_then(|dock| dock.nodes_dock())
                .ok_or("Creator's Nodes dock has not been initialized")?
                .scepter_graph_get(&self.documents.project, context, target)
        }
        #[cfg(not(feature = "native-ui"))]
        {
            let _ = context;
            Err("Graph authoring requires Creator's native editor".into())
        }
    }

    pub(super) fn scepter_graph_action(
        &mut self,
        action: GraphAction,
        ui: &mut TheUI,
        ctx: &mut TheContext,
    ) -> Result<Json, String> {
        let context = graph_context(&self.documents.project, &action.target().owner)?;
        #[cfg(feature = "native-ui")]
        {
            if !ctx.ui.command_paint {
                return Err("Graph authoring requires Creator's native editor".into());
            }
            if self.server_ctx.shared.pc != context {
                crate::undo::project_helper::set_project_context(
                    ctx,
                    ui,
                    &self.documents.project,
                    &mut self.server_ctx,
                    context,
                );
            }
            let mut docks = self.server_ctx.docks.write();
            if docks.dock != "Nodes" {
                docks.set_dock(
                    "Nodes".into(),
                    ui,
                    ctx,
                    &self.documents.project,
                    &mut self.server_ctx,
                );
            }
            let dock = docks
                .docks
                .get_mut("Nodes")
                .and_then(|dock| dock.nodes_dock())
                .ok_or("Creator's Nodes dock has not been initialized")?;
            let (changed, graph) = dock.scepter_graph_action(
                &mut self.documents.project,
                context,
                action,
                ui,
                ctx,
                &self.server_ctx.reference,
            )?;
            Ok(json!({"changed":changed,"graph":graph}))
        }
        #[cfg(not(feature = "native-ui"))]
        {
            let _ = (context, ui, ctx);
            Err("Graph authoring requires Creator's native editor".into())
        }
    }
}
