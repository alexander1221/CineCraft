use std::path::PathBuf;
pub fn root() -> PathBuf {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() == 2 && args[0] == "--root" {
        let dir = PathBuf::from(&args[1]);
        if dir.is_dir() {
            return dir;
        }
    }
    eprintln!("Expected --root <existing directory>");
    std::process::exit(2)
}

use cinecraft_app::{AppError, Command, CommandResult, ProjectFileV1, Publication, Query, Session};
use serde_json::{Value, json};

fn diagnostic(error: AppError) -> Value {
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
            "Expected project version 1",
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

fn dispatch(session: &mut Session, request: Value) -> Result<Value, AppError> {
    use AppError::Validation;
    let op = request["op"].as_str().ok_or(Validation("op"))?;
    let args = request["args"].as_object().ok_or(Validation("args"))?;
    let count = match op {
        "create" | "inspect" => 0,
        "set_focal" | "open" | "render" | "save" => 1,
        _ => return Err(Validation("op")),
    };
    if args.len() != count || request.as_object().is_none_or(|m| m.len() != 2) {
        return Err(Validation("args"));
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
pub fn execute(session: &mut Session, request: Value) -> Value {
    match dispatch(session, request) {
        Ok(value) => json!({"result":value}),
        Err(error) => json!({"error":diagnostic(error)}),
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
