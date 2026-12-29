//! Файловые типы SPEC-002. Снимки не содержат производных данных.
use super::{FileCamera, Spatial, object};
use crate::{AppError, history::Record, invalid};
use cinecraft_core::{Camera, graph::Kind, world::Transform};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectFileV2 {
    version: u32,
    #[serde(deserialize_with = "object")]
    camera: FileCamera,
    nodes: Vec<FileNode>,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum FileNode {
    Cube {
        id: String,
        // Явный null допустим, пропуск ключа запрещён.
        #[serde(deserialize_with = "Deserialize::deserialize")]
        parent_id: Option<String>,
        side_m: f64,
        #[serde(deserialize_with = "object")]
        transform: Pose,
    },
    Group {
        id: String,
        #[serde(deserialize_with = "Deserialize::deserialize")]
        parent_id: Option<String>,
        #[serde(deserialize_with = "object")]
        transform: Pose,
    },
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Pose {
    translation_m: [f64; 3],
    rotation_xyzw: [f64; 4],
    scale: f64,
}

impl From<&Spatial> for ProjectFileV2 {
    fn from(scene: &Spatial) -> Self {
        let camera = FileCamera::from(&scene.camera);
        let nodes = scene
            .nodes
            .iter()
            .map(|(id, r)| {
                let id = id.clone();
                let parent_id = r.parent_id.clone();
                let transform = Pose {
                    translation_m: r.local.translation(),
                    rotation_xyzw: r.local.rotation(),
                    scale: r.local.scale(),
                };
                match r.kind {
                    Kind::Cube => FileNode::Cube {
                        id,
                        parent_id,
                        side_m: 1.,
                        transform,
                    },
                    Kind::Group => FileNode::Group {
                        id,
                        parent_id,
                        transform,
                    },
                }
            })
            .collect();
        Self {
            version: 2,
            camera,
            nodes,
        }
    }
}

impl TryFrom<ProjectFileV2> for Spatial {
    type Error = AppError;
    fn try_from(file: ProjectFileV2) -> Result<Self, AppError> {
        if file.version != 2 {
            return Err(AppError::UnsupportedVersion);
        }
        let camera = Camera::from(file.camera).validated()?;
        let mut nodes = BTreeMap::new();
        for node in file.nodes {
            let (kind, id, parent_id, t) = match node {
                FileNode::Cube {
                    id,
                    parent_id,
                    side_m,
                    transform,
                } => {
                    if side_m != 1. {
                        return Err(invalid("scene"));
                    }
                    (Kind::Cube, id, parent_id, transform)
                }
                FileNode::Group {
                    id,
                    parent_id,
                    transform,
                } => (Kind::Group, id, parent_id, transform),
            };
            let local = Transform::new(t.translation_m, t.rotation_xyzw, t.scale)?;
            if nodes
                .insert(
                    id,
                    Record {
                        kind,
                        parent_id,
                        local,
                    },
                )
                .is_some()
            {
                return Err(invalid("scene"));
            }
        }
        let scene = Spatial { camera, nodes };
        scene.world()?;
        Ok(scene)
    }
}
