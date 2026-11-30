//! Scepter graph operations on a staged copy of the editor's graph document.
use eldiron_scepter::GraphOperation;
use std::collections::HashSet;
use theframework::thegraph::*;

pub(crate) fn graph_id(id: &str) -> Result<GraphId, String> {
    GraphId::parse_str(id).map_err(|_| format!("Invalid graph UUID: {id}"))
}

pub(crate) fn graph_position(position: [f32; 2]) -> Result<[f32; 2], String> {
    if position.iter().all(|p| p.is_finite()) {
        Ok(position)
    } else {
        Err("Graph position must be finite".into())
    }
}

pub(crate) fn remove_nodes(document: &mut GraphDocument, nodes: &HashSet<GraphId>) {
    let ports: HashSet<_> = document
        .nodes
        .iter()
        .filter(|node| nodes.contains(&node.id))
        .flat_map(|node| node.ports.iter().map(|port| port.id))
        .collect();
    document.nodes.retain(|node| !nodes.contains(&node.id));
    document
        .connections
        .retain(|wire| !ports.contains(&wire.from) && !ports.contains(&wire.to));
}

pub(crate) fn edit_node_graph(
    doc: &mut GraphDocument,
    operation: GraphOperation,
    policy: &impl GraphConnectionPolicy,
    visible: &impl Fn(GraphId) -> bool,
) -> Result<(), String> {
    let node_id = |id: &str| {
        let id = graph_id(id)?;
        if !visible(id) || !doc.nodes.iter().any(|node| node.id == id) {
            return Err("Node is missing from the selected graph".to_string());
        }
        Ok(id)
    };
    let port_id = |id: &str| {
        let id = graph_id(id)?;
        if !doc.port(id).is_some_and(|(node, _)| visible(node.id)) {
            return Err("Port is missing from the selected graph".to_string());
        }
        Ok(id)
    };
    match operation {
        GraphOperation::MoveNode { node, position } => {
            let id = node_id(&node)?;
            let position = graph_position(position)?;
            doc.nodes.iter_mut().find(|n| n.id == id).unwrap().position = position;
        }
        GraphOperation::FoldNode { node, folded } => {
            let id = node_id(&node)?;
            doc.nodes.iter_mut().find(|n| n.id == id).unwrap().folded = folded;
        }
        GraphOperation::RemoveNode { node } => {
            let id = node_id(&node)?;
            remove_nodes(doc, &HashSet::from([id]));
        }
        GraphOperation::SetValue { node, row, value } => {
            let id = node_id(&node)?;
            let row_id = GraphId::parse_str(&row).ok();
            let field = doc
                .nodes
                .iter_mut()
                .find(|node| node.id == id)
                .unwrap()
                .rows
                .iter_mut()
                .find(|field| field.key.as_deref() == Some(&row) || Some(field.id) == row_id)
                .ok_or("Node has no such row")?;
            let value = serde_json::from_value(value).map_err(|error| error.to_string())?;
            set_control(&mut field.value, value)?;
        }
        GraphOperation::Connect { from, to } => {
            let from = port_id(&from)?;
            let to = port_id(&to)?;
            doc.validate_connection(from, to)?;
            policy.validate(doc, from, to)?;
            doc.connections.push(GraphConnection {
                id: GraphId::new_v4(),
                from,
                to,
            });
        }
        GraphOperation::Disconnect { connection } => {
            let id = graph_id(&connection)?;
            let wire = doc
                .connections
                .iter()
                .find(|wire| wire.id == id)
                .ok_or("Connection does not exist")?;
            if ![wire.from, wire.to]
                .into_iter()
                .all(|port| doc.port(port).is_some_and(|(node, _)| visible(node.id)))
            {
                return Err("Connection is missing from the selected graph".into());
            }
            doc.connections.retain(|wire| wire.id != id);
        }
        _ => return Err("This operation requires a Behavior or Entity Nodes branch".into()),
    }
    Ok(())
}

fn set_control(current: &mut GraphControlValue, input: GraphControlValue) -> Result<(), String> {
    use GraphControlValue::*;
    match (current, input) {
        (
            Number {
                value, min, max, ..
            },
            Number { value: new, .. },
        ) if new.is_finite() && new >= *min && new <= *max => *value = new,
        (
            Choice { options, selected },
            Choice {
                options: incoming,
                selected: new,
            },
        ) if incoming == *options && new < options.len() => *selected = new,
        (Toggle(value), Toggle(new)) => *value = new,
        (Text(value), Text(new)) => *value = new,
        (Label(value), Label(new)) if *value == new => {}
        (Preview { asset, .. }, Preview { asset: new, .. }) => *asset = new,
        (
            Custom { kind, data },
            Custom {
                kind: incoming,
                data: new,
            },
        ) if *kind == incoming => *data = new,
        (
            List {
                columns,
                rows,
                row_ids,
            },
            List {
                rows: incoming,
                row_ids: ids,
                ..
            },
        ) => {
            let mut next = Vec::with_capacity(incoming.len());
            for (i, values) in incoming.into_iter().enumerate() {
                if values.len() != columns.len() {
                    return Err("List row must match the node's column count".into());
                }
                let mut row = ids
                    .get(i)
                    .and_then(|id| row_ids.iter().position(|current| current == id))
                    .and_then(|index| rows.get(index).cloned())
                    .unwrap_or_else(|| {
                        columns
                            .iter()
                            .map(|column| column.control.clone())
                            .collect()
                    });
                for (cell, value) in row.iter_mut().zip(values) {
                    set_control(cell, value)?;
                }
                next.push(row);
            }
            if ids.len() > next.len() || ids.iter().collect::<HashSet<_>>().len() != ids.len() {
                return Err("List row IDs must be unique and match the supplied rows".into());
            }
            *row_ids = (0..next.len())
                .map(|i| ids.get(i).copied().unwrap_or_else(GraphId::new_v4))
                .collect();
            *rows = next;
        }
        _ => return Err("Value does not match the editable control or its allowed values".into()),
    }
    Ok(())
}
