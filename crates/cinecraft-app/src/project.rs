//! Файл и снимок v1 по SPEC-001/contracts/project.md. Модель не зависит от Serde.
use super::{AppError, Res, invalid, io};
use cinecraft_core::{Camera, Cube, Scene};
use serde::{Deserialize, Serialize};
use std::{fs::File, io::Read, path::Path};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectFileV1 {
    version: u32,
    camera: CameraV1,
    cube: CubeV1,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CameraV1 {
    id: String,
    position_m: [f64; 3],
    sensor_mm: [f64; 2],
    focal_mm: f64,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CubeV1 {
    id: String,
    center_m: [f64; 3],
    side_m: f64,
}

impl From<&Scene> for ProjectFileV1 {
    fn from(scene: &Scene) -> Self {
        let c = scene.camera();
        let b = scene.cube();
        Self {
            version: 1,
            camera: CameraV1 {
                id: c.id.clone(),
                position_m: c.position_m,
                sensor_mm: c.sensor_mm,
                focal_mm: c.focal_mm,
            },
            cube: CubeV1 {
                id: b.id.clone(),
                center_m: b.center_m,
                side_m: b.side_m,
            },
        }
    }
}

impl TryFrom<ProjectFileV1> for Scene {
    type Error = AppError;
    fn try_from(file: ProjectFileV1) -> Res<Self> {
        if file.version != 1 {
            return Err(AppError::UnsupportedVersion);
        }
        let c = file.camera;
        let b = file.cube;
        Ok(Scene::new(
            Camera {
                id: c.id,
                position_m: c.position_m,
                sensor_mm: c.sensor_mm,
                focal_mm: c.focal_mm,
            },
            Cube {
                id: b.id,
                center_m: b.center_m,
                side_m: b.side_m,
            },
        )?)
    }
}

pub(super) fn load(p: &Path) -> Res<Scene> {
    let m = p.symlink_metadata().map_err(io)?;
    if !m.is_file() || m.len() > 65536 {
        return Err(invalid("file"));
    }
    let mut bytes = Vec::new();
    File::open(p)
        .map_err(io)?
        .take(65537)
        .read_to_end(&mut bytes)
        .map_err(io)?;
    if bytes.len() > 65536 {
        return Err(invalid("file"));
    }
    #[derive(Deserialize)]
    struct Header {
        version: u32,
    }
    // Serde also accepts positional arrays for structs. Projects require an object.
    if bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
        return Err(invalid("file"));
    }
    // A JSON map would silently keep the last duplicate version.
    let header: Header = serde_json::from_slice(&bytes).map_err(|e| {
        if e.is_data() {
            invalid("version")
        } else {
            invalid("file")
        }
    })?;
    if header.version != 1 {
        return Err(AppError::UnsupportedVersion);
    }
    let file: ProjectFileV1 = serde_json::from_slice(&bytes).map_err(|_| invalid("file"))?;
    file.try_into()
}
