mod profile;
mod scene_core;
use cinecraft_app::{AppError, Command, CommandResult, ProjectFileV1, Publication, Query, Session};
pub use profile::{Profile, startup};
use serde_json::{Value, json};

fn diagnostic(profile: Profile, error: AppError) -> Value {
    let (code, field, message) = match error {
        AppError::Validation(field) => (
            "validation",
            field,
            if field == "focal_mm" {
                "Expected a positive focal length in camera range"
            } else {
                "Invalid or missing field"
            },
        ),
        AppError::State => ("state", "op", "Operation unavailable in current session"),
        AppError::Conflict => ("conflict", "file", "File exists"),
        AppError::ConflictId => ("conflict", "id", "ID already reserved"),
        AppError::Io(field) => ("io", field, "File operation failed"),
        AppError::UnsupportedVersion => (
            "unsupported_version",
            "version",
            if profile == Profile::SceneCore {
                "Expected project version 1 or 2"
            } else {
                "Expected project version 1"
            },
        ),
    };
    json!({"code":code,"field":field,"message":message})
}

fn response(result: CommandResult<'_>) -> Value {
    let (mut value, publication) = match result {
        CommandResult::Scene(scene) => return json!(ProjectFileV1::from(scene)),
        CommandResult::Saved { file, publication } => (json!({"file":file}), publication),
        CommandResult::Rendered {
            file,
            width,
            height,
            publication,
        } => (
            json!({"file":file,"width":width,"height":height}),
            publication,
        ),
    };
    if publication == Publication::CleanupFailed {
        value["warning"] = json!({"code":"cleanup_failed","message":"File published, temporary file cleanup failed"});
    }
    value
}

fn dispatch(profile: Profile, session: &mut Session, request: Value) -> Result<Value, AppError> {
    use AppError::Validation;
    let op = request["op"].as_str().ok_or(Validation("op"))?;
    let args = request["args"].as_object().ok_or(Validation("args"))?;
    let fields = profile.fields(op).ok_or(Validation("op"))?;
    if args.len() != fields.len() || request.as_object().is_none_or(|m| m.len() != 2) {
        return Err(Validation("args"));
    }
    if profile == Profile::SceneCore {
        if fields.iter().any(|key| !args.contains_key(*key)) {
            return Err(Validation("args"));
        }
        match op {
            "inspect" => return scene_core::inspect(session),
            "create" | "save" | "render" => {}
            _ => return scene_core::execute(session, op, &request["args"]),
        }
    }
    // Keep v1 error precedence for malformed values. Session still enforces
    // its own state transitions for every typed command.
    let argument_error = |field| {
        if matches!(op, "open") == session.has_document() {
            AppError::State
        } else {
            Validation(field)
        }
    };
    let file = || {
        args.get("file")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| argument_error("file"))
    };
    let cmd = match op {
        "inspect" => {
            let view = session.query(Query::Inspect)?;
            return Ok(
                json!({"scene":ProjectFileV1::from(view.scene),"horizontal_fov_deg":view.horizontal_fov_deg,"center_px":view.center_px}),
            );
        }
        "create" => Command::Create,
        "open" => Command::Open(file()?),
        "save" => Command::Save(file()?),
        "render" => Command::Render(file()?),
        "set_focal" => Command::SetFocal(
            request["args"]["focal_mm"]
                .as_f64()
                .ok_or_else(|| argument_error("focal_mm"))?,
        ),
        _ => return Err(Validation("op")),
    };
    session.execute(cmd).map(response)
}

/// Shared JSON command envelope for CLI and MCP tool calls.
pub fn execute(profile: Profile, session: &mut Session, request: Value) -> Value {
    match dispatch(profile, session, request) {
        Ok(value) => json!({"result":value}),
        Err(error) => json!({"error":diagnostic(profile,error)}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publication_warning_is_additive() {
        for status in [Publication::Complete, Publication::CleanupFailed] {
            let warned = status == Publication::CleanupFailed;
            let value = response(CommandResult::Rendered {
                file: "frame.png".into(),
                width: 640,
                height: 360,
                publication: status,
            });
            let mut expected = json!({"file":"frame.png","width":640,"height":360});
            if warned {
                expected["warning"] = json!({"code":"cleanup_failed","message":"File published, temporary file cleanup failed"});
            }
            assert_eq!(value, expected);
        }
        let saved = response(CommandResult::Saved {
            file: "take.cinecraft".into(),
            publication: Publication::CleanupFailed,
        });
        assert_eq!(saved["file"], "take.cinecraft");
        assert_eq!(saved["warning"]["code"], "cleanup_failed");
    }
}
