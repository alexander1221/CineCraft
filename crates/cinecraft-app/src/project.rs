//! ADR-0009. Строгие файлы обеих версий, проверка и запись одним кодировщиком.
//! См. specs/002-scene-core/contracts/project.md и verification.md#t007.

use super::{
    AppError, Res,
    history::{Snapshot, Spatial},
    invalid, io,
};
use cinecraft_core::{Camera, Cube, Scene};
use serde::{Deserialize, Serialize};
use std::{fs::File, io::Read, path::Path};

mod v2;
pub use v2::ProjectFileV2;
const V1_LIMIT: usize = 65536;
const V2_LIMIT: usize = 1048576;
pub(super) enum Profile {
    Legacy,
    SceneCore,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectFileV1 {
    version: u32,
    #[serde(deserialize_with = "object")]
    camera: FileCamera,
    #[serde(deserialize_with = "object")]
    cube: CubeV1,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FileCamera {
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

impl From<&Camera> for FileCamera {
    fn from(c: &Camera) -> Self {
        Self {
            id: c.id.clone(),
            position_m: c.position_m,
            sensor_mm: c.sensor_mm,
            focal_mm: c.focal_mm,
        }
    }
}
impl From<FileCamera> for Camera {
    fn from(c: FileCamera) -> Self {
        Self {
            id: c.id,
            position_m: c.position_m,
            sensor_mm: c.sensor_mm,
            focal_mm: c.focal_mm,
        }
    }
}

impl From<&Scene> for ProjectFileV1 {
    fn from(scene: &Scene) -> Self {
        let c = scene.camera();
        let b = scene.cube();
        Self {
            version: 1,
            camera: c.into(),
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
            c.into(),
            Cube {
                id: b.id,
                center_m: b.center_m,
                side_m: b.side_m,
            },
        )?)
    }
}

pub(super) fn load(p: &Path, profile: Profile) -> Res<Snapshot> {
    let limit = match profile {
        Profile::Legacy => V1_LIMIT,
        Profile::SceneCore => V2_LIMIT,
    };
    let m = p.symlink_metadata().map_err(io)?;
    if !m.is_file() || m.len() > limit as u64 {
        return Err(invalid("file"));
    }
    let mut bytes = Vec::new();
    File::open(p)
        .map_err(io)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(io)?;
    if bytes.len() > limit {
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
    let snapshot = match header.version {
        1 if bytes.len() > V1_LIMIT => return Err(invalid("file")),
        1 => {
            let file: ProjectFileV1 =
                serde_json::from_slice(&bytes).map_err(|_| invalid("file"))?;
            Snapshot::V1(file.try_into()?)
        }
        2 if matches!(profile, Profile::SceneCore) => {
            let file: ProjectFileV2 =
                serde_json::from_slice(&bytes).map_err(|_| invalid("file"))?;
            Snapshot::V2(Spatial::try_from(file).map_err(|_| invalid("scene"))?)
        }
        _ => return Err(AppError::UnsupportedVersion),
    };
    encode(&snapshot)?;
    Ok(snapshot)
}

// Serde допускает для структур и позиционные массивы. Требуем объект,
// сохраняя исходный поток ключей для диагностики дубликатов.
fn object<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<T, D::Error> {
    struct OnlyMap<T>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>> serde::de::Visitor<'de> for OnlyMap<T> {
        type Value = T;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("JSON object")
        }
        fn visit_map<M: serde::de::MapAccess<'de>>(self, m: M) -> Result<T, M::Error> {
            T::deserialize(serde::de::value::MapAccessDeserializer::new(m))
        }
    }
    d.deserialize_map(OnlyMap(std::marker::PhantomData))
}

// Стандартная краткая запись f64 уже восстанавливает биты. Перенос
// десятичной точки в показатель позволяет также записать 1200000 как 12e5.
struct Compact;
fn write_exact<W: std::io::Write + ?Sized>(
    w: &mut W,
    text: &str,
    value: f64,
) -> std::io::Result<()> {
    if serde_json::from_str::<f64>(text).map(f64::to_bits).ok() != Some(value.to_bits()) {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    w.write_all(text.as_bytes())
}

impl serde_json::ser::Formatter for Compact {
    fn write_f64<W: std::io::Write + ?Sized>(
        &mut self,
        w: &mut W,
        value: f64,
    ) -> std::io::Result<()> {
        let plain = value.to_string();
        if plain.len() <= 3 {
            return write_exact(w, &plain, value);
        }
        let scientific = format!("{value:e}");
        let mut best = plain.as_str();
        if scientific.len() < best.len() {
            best = &scientific;
        }
        if let Some((mantissa, exp)) = scientific.split_once('e')
            && let Some((whole, fraction)) = mantissa.split_once('.')
            && let Ok(exponent) = exp.parse::<i32>()
        {
            let integer = format!("{whole}{fraction}e{}", exponent - fraction.len() as i32);
            if integer.len() < best.len() {
                return write_exact(w, &integer, value);
            }
        }
        write_exact(w, best, value)
    }
}

pub(super) fn encode(snapshot: &Snapshot) -> Res<Vec<u8>> {
    let mut data = Vec::new();
    let mut serializer = serde_json::Serializer::with_formatter(&mut data, Compact);
    let (result, limit) = match snapshot {
        Snapshot::V1(s) => (ProjectFileV1::from(s).serialize(&mut serializer), V1_LIMIT),
        Snapshot::V2(s) => (ProjectFileV2::from(s).serialize(&mut serializer), V2_LIMIT),
    };
    result.map_err(|_| invalid("scene"))?;
    if data.len() > limit {
        return Err(invalid("scene"));
    }
    Ok(data)
}
