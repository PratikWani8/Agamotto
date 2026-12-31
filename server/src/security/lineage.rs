use std::collections::{BTreeMap, HashSet, VecDeque};

use chrono::Utc;
use uuid::Uuid;

use crate::models::{
    LineageEdge, LineageFilter, LineageGraph, LineageNode, LineageNodeType, LineageRecord,
    LineageRelationship, TaintState,
};

pub struct LineageBuilder;

impl LineageBuilder {
    #[allow(clippy::too_many_arguments)]
    pub fn edge(
        workspace_id: &str,
        parent_id: impl Into<String>,
        parent_type: LineageNodeType,
        parent_label: impl Into<String>,
        child_id: impl Into<String>,
        child_type: LineageNodeType,
        child_label: impl Into<String>,
        relationship: LineageRelationship,
        taint_state: TaintState,
        agent_id: Option<String>,
        session_id: Option<String>,
        source_ids: Vec<String>,
        file_id: Option<String>,
        metadata: serde_json::Value,
    ) -> LineageRecord {
        LineageRecord {
            lineage_id: format!("lin_{}", Uuid::new_v4().simple()),
            workspace_id: workspace_id.to_string(),
            parent_id: parent_id.into(),
            parent_type,
            parent_label: parent_label.into(),
            child_id: child_id.into(),
            child_type,
            child_label: child_label.into(),
            relationship,
            taint_state,
            agent_id,
            session_id,
            source_ids,
            file_id,
            timestamp: Utc::now(),
            metadata,
        }
    }

    pub fn filter_records(
        records: Vec<LineageRecord>,
        filter: &LineageFilter,
    ) -> Vec<LineageRecord> {
        records
            .into_iter()
            .filter(|rec| {
                if let Some(ref ws) = filter.workspace_id {
                    if &rec.workspace_id != ws {
                        return false;
                    }
                }
                if let Some(ref aid) = filter.agent_id {
                    if rec.agent_id.as_deref() != Some(aid.as_str())
                        && rec.parent_id != *aid
                        && rec.child_id != *aid
                    {
                        return false;
                    }
                }
                if let Some(ref sid) = filter.session_id {
                    if rec.session_id.as_deref() != Some(sid.as_str())
                        && rec.parent_id != *sid
                        && rec.child_id != *sid
                    {
                        return false;
                    }
                }
                if let Some(ref fid) = filter.file_id {
                    if rec.file_id.as_deref() != Some(fid.as_str())
                        && rec.parent_id != *fid
                        && rec.child_id != *fid
                    {
                        return false;
                    }
                }
                if let Some(ref src) = filter.source_id {
                    if !rec.source_ids.contains(src)
                        && rec.parent_id != *src
                        && rec.child_id != *src
                    {
                        return false;
                    }
                }
                if let Some(taint) = filter.taint_state {
                    if rec.taint_state != taint {
                        return false;
                    }
                }
                true
            })
            .collect()
    }

    /// Extracts the connected ancestor/descendant lineage records touching `root_id` (e.g., a file ID).
    pub fn subgraph_for_node(all_records: &[LineageRecord], root_id: &str) -> Vec<LineageRecord> {
        let mut related_nodes = HashSet::new();
        related_nodes.insert(root_id.to_string());
        let mut queue = VecDeque::new();
        queue.push_back(root_id.to_string());

        let mut selected_ids = HashSet::new();
        while let Some(node) = queue.pop_front() {
            for rec in all_records {
                if rec.parent_id == node || rec.child_id == node {
                    if selected_ids.insert(rec.lineage_id.clone()) {
                        if related_nodes.insert(rec.parent_id.clone()) {
                            queue.push_back(rec.parent_id.clone());
                        }
                        if related_nodes.insert(rec.child_id.clone()) {
                            queue.push_back(rec.child_id.clone());
                        }
                    }
                }
            }
        }

        all_records
            .iter()
            .filter(|rec| selected_ids.contains(&rec.lineage_id))
            .cloned()
            .collect()
    }

    pub fn to_graph(records: &[LineageRecord]) -> LineageGraph {
        let mut nodes: BTreeMap<String, LineageNode> = BTreeMap::new();
        let mut edges: Vec<LineageEdge> = Vec::with_capacity(records.len());

        for rec in records {
            let parent_meta = serde_json::json!({
                "workspace_id": rec.workspace_id,
                "agent_id": rec.agent_id,
                "session_id": rec.session_id,
                "source_ids": rec.source_ids,
            });
            nodes
                .entry(rec.parent_id.clone())
                .and_modify(|existing| {
                    existing.taint_state = existing.taint_state.combine(rec.taint_state);
                    if rec.timestamp > existing.timestamp {
                        existing.timestamp = rec.timestamp;
                    }
                })
                .or_insert_with(|| LineageNode {
                    id: rec.parent_id.clone(),
                    node_type: rec.parent_type,
                    label: rec.parent_label.clone(),
                    taint_state: rec.taint_state,
                    timestamp: rec.timestamp,
                    metadata: parent_meta,
                });

            let child_meta = serde_json::json!({
                "workspace_id": rec.workspace_id,
                "agent_id": rec.agent_id,
                "session_id": rec.session_id,
                "file_id": rec.file_id,
                "source_ids": rec.source_ids,
            });
            nodes
                .entry(rec.child_id.clone())
                .and_modify(|existing| {
                    existing.taint_state = existing.taint_state.combine(rec.taint_state);
                    if rec.timestamp > existing.timestamp {
                        existing.timestamp = rec.timestamp;
                    }
                })
                .or_insert_with(|| LineageNode {
                    id: rec.child_id.clone(),
                    node_type: rec.child_type,
                    label: rec.child_label.clone(),
                    taint_state: rec.taint_state,
                    timestamp: rec.timestamp,
                    metadata: child_meta,
                });

            edges.push(LineageEdge {
                id: rec.lineage_id.clone(),
                source: rec.parent_id.clone(),
                target: rec.child_id.clone(),
                relationship: rec.relationship,
                timestamp: rec.timestamp,
            });
        }

        LineageGraph {
            nodes: nodes.into_values().collect(),
            edges,
        }
    }
}
