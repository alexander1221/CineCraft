//! ADR-0009. Состав профиля фиксируется при запуске. Список полей
//! используется и для проверки запроса, и для tools/list.
use serde_json::{Value, json};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Legacy,
    SceneCore,
}

pub fn startup() -> (PathBuf, Profile) {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let pair = match args.as_slice() {
        [root, path] if root == "--root" => Some((path, Profile::Legacy)),
        [root, path, flag] if root == "--root" && flag == "--scene-core" => {
            Some((path, Profile::SceneCore))
        }
        [flag, root, path] if root == "--root" && flag == "--scene-core" => {
            Some((path, Profile::SceneCore))
        }
        _ => None,
    };
    if let Some((path, profile)) = pair
        && std::path::Path::new(path).is_dir()
    {
        return (path.into(), profile);
    }
    eprintln!("Expected --root <existing directory> [--scene-core]");
    std::process::exit(2)
}

struct Tool(&'static str, &'static str, &'static [&'static str]);
const BASE: &[Tool] = &[
    Tool("create", "Create the reference scene", &[]),
    Tool(
        "inspect",
        "Inspect the scene, field of view and projected cube center",
        &[],
    ),
    Tool(
        "set_focal",
        "Set camera focal length in millimeters",
        &["focal_mm"],
    ),
    Tool("render", "Render to a new .png file", &["file"]),
    Tool("save", "Save to a new .cinecraft file", &["file"]),
    Tool("open", "Open a .cinecraft file", &["file"]),
];
const EXTRA: &[Tool] = &[
    Tool(
        "add_group",
        "Create an identity group",
        &["id", "parent_id"],
    ),
    Tool(
        "add_cube",
        "Create a unit cube with a local pose",
        &["id", "parent_id", "transform"],
    ),
    Tool(
        "remove_node",
        "Remove an empty group or a non-final cube",
        &["id"],
    ),
    Tool(
        "set_local",
        "Replace a node's local pose",
        &["id", "transform"],
    ),
    Tool(
        "reparent",
        "Change parent or detach with null",
        &["id", "parent_id", "mode"],
    ),
    Tool("undo", "Restore the previous snapshot", &[]),
    Tool("redo", "Restore the next snapshot", &[]),
];

impl Profile {
    fn tools(self) -> impl Iterator<Item = &'static Tool> {
        BASE.iter()
            .chain(if self == Self::SceneCore { EXTRA } else { &[] })
    }
    pub fn fields(self, name: &str) -> Option<&'static [&'static str]> {
        self.tools().find(|t| t.0 == name).map(|t| t.2)
    }
    pub fn schemas(self) -> Vec<Value> {
        self.tools()
            .map(|Tool(name, description, fields)| {
                let mut schema =
                    json!({"type":"object","properties":{},"additionalProperties":false});
                if !fields.is_empty() {
                    schema["required"] = json!(fields);
                }
                for &key in *fields {
                    schema["properties"][key] = match key {
                        "focal_mm" => json!({"type":"number","exclusiveMinimum":0}),
                        "parent_id" => json!({"type":["string","null"]}),
                        "mode" => json!({"type":"string","enum":["keep_local","keep_world"]}),
                        "transform" => transform_schema(),
                        _ => json!({"type":"string"}),
                    };
                }
                json!({"name":name,"description":description,"inputSchema":schema})
            })
            .collect()
    }
}

fn transform_schema() -> Value {
    let vector = |n| json!({"type":"array","items":{"type":"number"},"minItems":n,"maxItems":n});
    json!({
        "type":"object","additionalProperties":false,
        "required":["translation_m","rotation_xyzw","scale"],
        "properties":{
            "translation_m":vector(3),
            "rotation_xyzw":vector(4),
            "scale":{"type":"number","exclusiveMinimum":0}
        }
    })
}
