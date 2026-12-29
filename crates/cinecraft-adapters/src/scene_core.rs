//! Общий контракт SPEC-002 для CLI и MCP. См. specs/002-scene-core/contracts/commands.md.
use cinecraft_app::{
    AppError,
    AppError::Validation,
    ProjectFileV1, ProjectFileV2, Session,
    history::{Edit, Kind, ReparentMode, Snapshot, Transform},
};
use serde_json::{Value, json};

fn snapshot(state: &Snapshot) -> Value {
    match state {
        Snapshot::V1(scene) => json!(ProjectFileV1::from(scene)),
        Snapshot::V2(scene) => json!(ProjectFileV2::from(scene)),
    }
}

pub(super) fn inspect(session: &Session) -> Result<Value, AppError> {
    let document = session.document()?;
    let state = document.current();
    let focal = state.camera().focal_mm;
    let mut result = json!({
        "scene":snapshot(state),
        "horizontal_fov_deg":state.horizontal_fov_deg()?,
        "can_undo":document.can_undo(),
        "can_redo":document.can_redo()
    });
    match state {
        Snapshot::V1(s) => result["center_px"] = json!(s.center_px()?),
        Snapshot::V2(s) => {
            let world = s.world()?;
            let mut rows = Vec::with_capacity(s.nodes.len());
            for (id, node) in &s.nodes {
                let p = world.get(id).ok_or(Validation("scene"))?;
                let mut row = json!({
                    "id":id,
                    "transform":{
                        "translation_m":p.translation(),
                        "rotation_xyzw":p.rotation(),
                        "scale":p.scale()
                    }
                });
                if node.kind == Kind::Cube {
                    row["center_px"] = json!(world.center_px(id, focal)?);
                }
                rows.push(row);
            }
            result["world"] = Value::Array(rows);
        }
    }
    Ok(result)
}

fn transform(t: &Value) -> Result<Transform, AppError> {
    let bad = || Validation("transform");
    if !t.as_object().is_some_and(|m| m.len() == 3) {
        return Err(bad());
    }
    Transform::new(
        serde_json::from_value(t["translation_m"].clone()).map_err(|_| bad())?,
        serde_json::from_value(t["rotation_xyzw"].clone()).map_err(|_| bad())?,
        t["scale"].as_f64().ok_or_else(bad)?,
    )
    .map_err(Into::into)
}

pub(super) fn execute(session: &mut Session, op: &str, args: &Value) -> Result<Value, AppError> {
    if op == "open" {
        if session.has_document() {
            return Err(AppError::State);
        }
        session.open_project(args["file"].as_str().ok_or(Validation("file"))?)?;
    } else {
        let doc = session.document()?;
        let id = || args["id"].as_str().ok_or(Validation("id"));
        let parent = || {
            let p = match &args["parent_id"] {
                Value::Null => None,
                Value::String(p) => Some(p.as_str()),
                _ => return Err(Validation("parent_id")),
            };
            doc.check_parent(p)?;
            Ok(p)
        };
        let edit = match op {
            "undo" => Edit::Undo,
            "redo" => Edit::Redo,
            "set_focal" => Edit::SetFocal(args["focal_mm"].as_f64().ok_or(Validation("focal_mm"))?),
            "add_group" | "add_cube" => {
                let id = id()?;
                doc.check_new_id(id)?;
                let p = parent()?;
                if op == "add_group" {
                    Edit::AddGroup(id, p)
                } else {
                    Edit::AddCube(id, p, transform(&args["transform"])?)
                }
            }
            "remove_node" => Edit::RemoveNode(id()?),
            "set_local" => {
                let id = id()?;
                doc.check_target(id)?;
                Edit::SetLocal(id, transform(&args["transform"])?)
            }
            "reparent" => {
                let id = id()?;
                doc.check_target(id)?;
                let p = parent()?;
                let mode = match args["mode"].as_str() {
                    Some("keep_local") => ReparentMode::KeepLocal,
                    Some("keep_world") => ReparentMode::KeepWorld,
                    _ => return Err(Validation("mode")),
                };
                Edit::Reparent(id, p, mode)
            }
            _ => return Err(Validation("op")),
        };
        session.edit(edit)?;
    }
    Ok(snapshot(session.document()?.current()))
}
