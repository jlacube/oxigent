//! C001-TS-0773: a permission update cannot be built without a destination.
use oxigent::{PermissionMode, PermissionUpdate, PermissionUpdateKind};

fn main() {
    let kind = PermissionUpdateKind::SetMode { mode: PermissionMode::Default };
    let _update = PermissionUpdate::new(kind);
}
