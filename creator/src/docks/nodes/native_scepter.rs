use super::*;
impl NodesDock {
    pub(crate) fn scepter_graph_get(
        &mut self,
        project: &Project,
        context: ProjectContext,
        target: eldiron_scepter::GraphTarget,
    ) -> Result<serde_json::Value, String> {
        use crate::docks::graph_edit::{graph_id, remove_nodes};
        use serde_json::json;

        let key = NodeSourceKey {
            owner: Self::owner(context).ok_or("Missing Nodes source")?,
            branch: None,
        };
        let requested = target.branch.as_deref().map(graph_id).transpose()?;
        let defs = native_workspace::source_definitions(project, &key);
        let graphs = self
            .native
            .cpu
            .graphs(project, &key.owner, &defs)
            .map_err(|error| error.to_string())?;
        let mut catalog: Vec<_> = defs
            .nodes()
            .filter(|def| node_available(context, &def.id))
            .collect();
        catalog.sort_by_key(|def| &def.id);
        let mut events: Vec<_> = defs.events().collect();
        events.sort_by_key(|event| &event.id);
        let (branches, branch, mut document) = if key.kind() == NodeGraphKind::Configuration {
            let branches = graph_branches(&graphs.draft, &defs);
            let order: Vec<_> = graphs
                .draft
                .nodes
                .iter()
                .filter(|node| branches.branch(node.id).is_some())
                .map(|node| node.id)
                .collect();
            let branch = requested.or_else(|| order.first().copied());
            let mut document = graphs.draft;
            if let Some(root) = branch {
                let included = &branches.branch(root).ok_or("Graph branch not found")?.nodes;
                let excluded = document
                    .nodes
                    .iter()
                    .map(|node| node.id)
                    .filter(|id| !included.contains(id))
                    .collect();
                remove_nodes(&mut document, &excluded);
            }
            (order, branch, document)
        } else {
            let branch = requested.or_else(|| graphs.order.first().copied());
            let document = match branch {
                Some(id) => graphs
                    .branches
                    .get(&id)
                    .ok_or("Graph branch not found")?
                    .clone(),
                None => graphs.draft,
            };
            (graphs.order, branch, document)
        };
        catalog::hydrate_lookout_distances(&mut document, project);
        catalog::sync_fields(&mut document, &defs);
        Ok(
            json!({"owner":key.owner,"branch":branch,"branches":branches,"document":document,
            "catalog":catalog,"events":events}),
        )
    }

    pub(crate) fn scepter_graph_action(
        &mut self,
        project: &mut Project,
        context: ProjectContext,
        action: crate::editor::scepter_graph::GraphAction,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        reference: &CreatorReference,
    ) -> Result<(bool, serde_json::Value), String> {
        use crate::docks::graph_edit::{edit_node_graph, graph_id, graph_position};
        use crate::editor::scepter_graph::GraphAction;
        use eldiron_scepter::GraphOperation;
        use serde_json::json;

        let branch = action
            .target()
            .branch
            .as_deref()
            .map(graph_id)
            .transpose()?;
        let key = self
            .native
            .activate(project, context, branch, &mut ctx.text)?
            .ok_or("Missing Nodes source")?;
        let shown = self.native.views[&key].shown;
        let change = match action {
            GraphAction::Open(_) => Ok(false),
            GraphAction::Duplicate(_) => self
                .native
                .branch_document(project, &key, &mut ctx.text)
                .and_then(|document| {
                    self.native
                        .paste_branch_document(project, &key, &document, &mut ctx.text)
                }),
            GraphAction::Add(command) => {
                if !node_available(context, &command.definition) {
                    Err("Node definition is unavailable for this owner".into())
                } else {
                    graph_position(command.position).and_then(|position| {
                        self.native.add_catalog_node(
                            project,
                            &key,
                            &command.definition,
                            position,
                            &mut ctx.text,
                        )
                    })
                }
            }
            GraphAction::Edit(command) => {
                self.native
                    .edit_source(project, &key, &mut ctx.text, |doc, defs| {
                        for edit in command.edits {
                            let configuration = key.kind() == NodeGraphKind::Configuration;
                            let branches = configuration.then(|| graph_branches(doc, defs));
                            let branch = branches
                                .as_ref()
                                .and_then(|branches| shown.and_then(|id| branches.branch(id)));
                            match edit {
                                GraphOperation::SetBranchEnabled { enabled } => {
                                    let root =
                                        key.branch.ok_or("Select a Behavior trigger branch")?;
                                    let node = doc
                                        .nodes
                                        .iter_mut()
                                        .find(|node| node.id == root)
                                        .ok_or("Branch trigger no longer exists")?;
                                    node.disabled = !enabled;
                                }
                                GraphOperation::TidyBranch => {
                                    let nodes =
                                        branch.map(|branch| branch.nodes.clone()).unwrap_or_else(
                                            || doc.nodes.iter().map(|node| node.id).collect(),
                                        );
                                    layout_branch(doc, &nodes);
                                }
                                GraphOperation::RemoveBranch => {
                                    if !configuration {
                                        doc.nodes.clear();
                                        doc.connections.clear();
                                    } else if let Some((branches, branch)) =
                                        branches.as_ref().zip(branch)
                                    {
                                        let shared = branches.shared_nodes();
                                        let nodes = branch
                                            .nodes
                                            .iter()
                                            .filter(|id| !shared.contains(id))
                                            .copied()
                                            .collect();
                                        remove_native_nodes(doc, &nodes);
                                    } else {
                                        return Err("Select an Entity Nodes branch".into());
                                    }
                                }
                                operation => {
                                    edit_node_graph(doc, operation, &NodeConnectionPolicy, &|id| {
                                        branch.is_none_or(|branch| branch.nodes.contains(&id))
                                    })?
                                }
                            }
                        }
                        let to = if key.kind() == NodeGraphKind::Behavior
                            && !doc.nodes.is_empty()
                            && !doc.nodes.iter().any(|node| is_branch_trigger(node, defs))
                        {
                            NodeSourceKey {
                                owner: key.owner.clone(),
                                branch: None,
                            }
                        } else {
                            key.clone()
                        };
                        Ok(to)
                    })
            }
            GraphAction::History(_, forward) => {
                if forward {
                    self.native.redo_source(project, &key, &mut ctx.text)
                } else {
                    self.native.undo_source(project, &key, &mut ctx.text)
                }
            }
        };
        self.native_effects(project, ctx, reference);
        self.sync_native(project);
        self.render_native(ui, ctx);
        let changed = change?;
        if let Some(widget) = ui.get_widget(VIEW) {
            ctx.ui.set_focus(widget.id());
        }
        let active = self.native.active.as_ref().ok_or("No active graph")?;
        let view = &self.native.views[active];
        let selection = view.model.lock().unwrap().editor().selected;
        Ok((
            changed,
            json!({"owner":active.owner,"branch":view.shown,"selected_node":selection,
            "can_undo":self.native.can_undo(active),"can_redo":self.native.can_redo(active)}),
        ))
    }
}
