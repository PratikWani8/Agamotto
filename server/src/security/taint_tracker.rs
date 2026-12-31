use std::collections::BTreeSet;

use chrono::Utc;

use crate::models::{FileLifecycleState, FileRecord, Session, TaintState};
use crate::security::blast_radius::BlastRadiusClassifier;
use crate::security::path_guard::WorkspacePathGuard;

/// Monotonic taint propagation helpers.
///
/// Guarantees:
/// - Taint is sticky: once a session or file becomes TAINTED, edits never silently launder it back to CLEAN.
/// - Multiple sources and multiple parent files are unioned deterministically (sorted, deduplicated).
/// - Repeated edits increment `revision` while preserving full prior lineage.
pub struct TaintTracker;

impl TaintTracker {
    /// Merges taint and source IDs into a session. Returns `true` if session transitioned CLEAN -> TAINTED.
    pub fn apply_to_session(
        session: &mut Session,
        incoming_taint: TaintState,
        incoming_source_ids: &[String],
        incoming_parent_file_ids: &[String],
    ) -> bool {
        let was_clean = session.taint_state == TaintState::Clean;
        session.taint_state = session.taint_state.combine(incoming_taint);
        session.source_ids = merge_unique(&session.source_ids, incoming_source_ids);
        session.parent_file_ids = merge_unique(&session.parent_file_ids, incoming_parent_file_ids);
        session.updated_at = Utc::now();
        was_clean && session.taint_state.is_tainted()
    }

    /// Creates or updates a file record with taint inherited from the writing session and any explicit parent files.
    /// Returns `(updated_file, newly_tainted)`.
    pub fn propagate_to_file(
        existing: Option<FileRecord>,
        workspace_id: &str,
        normalized_rel_path: &str,
        session: &Session,
        extra_parent_file_ids: &[String],
        extra_source_ids: &[String],
    ) -> (FileRecord, bool) {
        let now = Utc::now();
        let sensitive = BlastRadiusClassifier::is_sensitive_path(normalized_rel_path);
        let merged_sources = merge_unique(&session.source_ids, extra_source_ids);
        let merged_parents = merge_unique(&session.parent_file_ids, extra_parent_file_ids);

        match existing {
            Some(mut file) => {
                let was_clean = file.taint_state == TaintState::Clean;
                file.taint_state = file.taint_state.combine(session.taint_state);
                file.source_ids = merge_unique(&file.source_ids, &merged_sources);
                file.parent_file_ids = merge_unique(&file.parent_file_ids, &merged_parents);
                file.contributing_agent_ids = merge_unique(
                    &file.contributing_agent_ids,
                    std::slice::from_ref(&session.agent_id),
                );
                file.contributing_session_ids = merge_unique(
                    &file.contributing_session_ids,
                    std::slice::from_ref(&session.session_id),
                );
                file.sensitive = file.sensitive || sensitive;
                file.lifecycle_state = FileLifecycleState::Active;
                file.revision += 1;
                file.updated_at = now;
                let newly_tainted = was_clean && file.taint_state.is_tainted();
                (file, newly_tainted)
            }
            None => {
                let file_id = WorkspacePathGuard::file_id(workspace_id, normalized_rel_path);
                let taint_state = session.taint_state;
                let file = FileRecord {
                    file_id,
                    workspace_id: workspace_id.to_string(),
                    relative_path: normalized_rel_path.to_string(),
                    taint_state,
                    source_ids: merged_sources,
                    parent_file_ids: merged_parents,
                    contributing_agent_ids: vec![session.agent_id.clone()],
                    contributing_session_ids: vec![session.session_id.clone()],
                    sensitive,
                    lifecycle_state: FileLifecycleState::Active,
                    renamed_to_file_id: None,
                    revision: 1,
                    created_at: now,
                    updated_at: now,
                };
                let newly_tainted = file.taint_state.is_tainted();
                (file, newly_tainted)
            }
        }
    }

    /// Rename policy:
    /// - The original `FileRecord` is retained with `lifecycle_state = RENAMED` and `renamed_to_file_id`.
    /// - The destination `FileRecord` inherits the full taint state, source IDs, parent file IDs (including
    ///   the old file_id), and contributing agent/session history.
    pub fn apply_rename(
        mut old_file: FileRecord,
        existing_dest: Option<FileRecord>,
        workspace_id: &str,
        new_rel_path: &str,
        agent_id: &str,
        session_id: &str,
    ) -> (FileRecord, FileRecord) {
        let now = Utc::now();
        let new_file_id = WorkspacePathGuard::file_id(workspace_id, new_rel_path);

        old_file.lifecycle_state = FileLifecycleState::Renamed;
        old_file.renamed_to_file_id = Some(new_file_id.clone());
        old_file.updated_at = now;

        let inherited_parents = merge_unique(
            &old_file.parent_file_ids,
            std::slice::from_ref(&old_file.file_id),
        );
        let dest_agents = merge_unique(&old_file.contributing_agent_ids, &[agent_id.to_string()]);
        let dest_sessions = merge_unique(
            &old_file.contributing_session_ids,
            &[session_id.to_string()],
        );
        let sensitive = BlastRadiusClassifier::is_sensitive_path(new_rel_path);

        let new_file = match existing_dest {
            Some(mut dest) => {
                dest.taint_state = dest.taint_state.combine(old_file.taint_state);
                dest.source_ids = merge_unique(&dest.source_ids, &old_file.source_ids);
                dest.parent_file_ids = merge_unique(&dest.parent_file_ids, &inherited_parents);
                dest.contributing_agent_ids =
                    merge_unique(&dest.contributing_agent_ids, &dest_agents);
                dest.contributing_session_ids =
                    merge_unique(&dest.contributing_session_ids, &dest_sessions);
                dest.sensitive = dest.sensitive || sensitive || old_file.sensitive;
                dest.lifecycle_state = FileLifecycleState::Active;
                dest.revision += 1;
                dest.updated_at = now;
                dest
            }
            None => FileRecord {
                file_id: new_file_id,
                workspace_id: workspace_id.to_string(),
                relative_path: new_rel_path.to_string(),
                taint_state: old_file.taint_state,
                source_ids: old_file.source_ids.clone(),
                parent_file_ids: inherited_parents,
                contributing_agent_ids: dest_agents,
                contributing_session_ids: dest_sessions,
                sensitive: sensitive || old_file.sensitive,
                lifecycle_state: FileLifecycleState::Active,
                renamed_to_file_id: None,
                revision: old_file.revision + 1,
                created_at: now,
                updated_at: now,
            },
        };

        (old_file, new_file)
    }

    /// Deletion policy:
    /// - Records are tombstoned (`lifecycle_state = DELETED`) rather than purged so historical
    ///   audit and taint graphs never lose provenance after an agent deletes a file.
    pub fn apply_delete(mut file: FileRecord, agent_id: &str, session_id: &str) -> FileRecord {
        file.lifecycle_state = FileLifecycleState::Deleted;
        file.contributing_agent_ids =
            merge_unique(&file.contributing_agent_ids, &[agent_id.to_string()]);
        file.contributing_session_ids =
            merge_unique(&file.contributing_session_ids, &[session_id.to_string()]);
        file.revision += 1;
        file.updated_at = Utc::now();
        file
    }
}

pub fn merge_unique(existing: &[String], additions: &[String]) -> Vec<String> {
    let mut set = BTreeSet::new();
    for item in existing {
        if !item.is_empty() {
            set.insert(item.clone());
        }
    }
    for item in additions {
        if !item.is_empty() {
            set.insert(item.clone());
        }
    }
    set.into_iter().collect()
}
