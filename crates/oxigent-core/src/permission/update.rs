//! Permission updates on the layered rule set (C001-IF-011 §10; C001-REQ-0757 to C001-REQ-0771;
//! C001-T-046).
//!
//! Each update acts on exactly one layer, the one its destination names: `Session` the in-memory
//! session layer, `Project` and `Local` the saved-permission file's layer, `User` the user
//! settings file's layer (C001-REQ-0769). No update reaches the layers of the options, the
//! programmatic settings or the `.claude` files, nor removes the primary working directory
//! (C001-REQ-0770): those live in other layers. One allow result may hold at most 4096 entries
//! (C001-REQ-0762).

use std::path::Path;

use oxigent_protocol::{PermissionUpdate, PermissionUpdateKind, UpdateDestination};

use super::case_rule::case_rule_at;
use super::dirs::{DirForms, WorkingDirs};
use super::rules::{Layer, RuleSet};

/// The most entries (rules and directories) the updates of one allow result may hold.
pub const MAX_ENTRIES: usize = 4096;

/// The layer of a destination.
#[must_use]
pub fn target_layer(destination: UpdateDestination) -> Layer {
    match destination {
        UpdateDestination::Session => Layer::Session,
        UpdateDestination::User => Layer::UserSettings,
        _ => Layer::SavedPermissions,
    }
}

/// Whether the updates of one allow result stay within [`MAX_ENTRIES`].
#[must_use]
pub fn within_limit(updates: &[PermissionUpdate]) -> bool {
    updates
        .iter()
        .map(PermissionUpdate::entry_count)
        .sum::<usize>()
        <= MAX_ENTRIES
}

/// Applies a rule or directory update to its layer of `rules` and `dirs`; a `SetMode` update
/// changes neither (the caller sets the mode). Relative directories resolve against `cwd`.
pub fn apply(rules: &mut RuleSet, dirs: &mut WorkingDirs, cwd: &Path, update: &PermissionUpdate) {
    let layer = target_layer(update.destination);
    match &update.kind {
        PermissionUpdateKind::AddRules {
            behavior,
            rules: list,
        } => {
            for rule in list {
                rules.add(layer, *behavior, rule.clone());
            }
        }
        PermissionUpdateKind::ReplaceRules {
            behavior,
            rules: list,
        } => {
            let target = rules.layer_mut(layer).list_mut(*behavior);
            target.clear();
            for rule in list {
                if !target.contains(rule) {
                    target.push(rule.clone());
                }
            }
        }
        PermissionUpdateKind::RemoveRules {
            behavior,
            rules: list,
        } => {
            rules
                .layer_mut(layer)
                .list_mut(*behavior)
                .retain(|r| !list.contains(r));
        }
        PermissionUpdateKind::AddDirectories { directories } => {
            for dir in directories {
                let path = cwd.join(dir);
                dirs.add(layer, DirForms::of(&path, cwd), case_rule_at(&path));
            }
        }
        PermissionUpdateKind::RemoveDirectories { directories } => {
            for dir in directories {
                let path = cwd.join(dir);
                dirs.remove(layer, &DirForms::of(&path, cwd), case_rule_at(&path));
            }
        }
        _ => {}
    }
}
