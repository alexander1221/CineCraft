use cinecraft_core::{fov_deg, project, render};
use serde::{Deserialize, Serialize};

use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    version: u32,
    camera: Camera,
    cube: Cube,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Camera {
    id: String,
    position_m: [f64; 3],
    sensor_mm: [f64; 2],
    focal_mm: f64,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cube {
    id: String,
    center_m: [f64; 3],
    side_m: f64,
}
const CENTER: [f64; 3] = [0., 0., -2.5];
fn initial() -> Scene {
    Scene {
        version: 1,
        camera: Camera {
            id: "camera-1".into(),
            position_m: [0.; 3],
            sensor_mm: [36., 20.25],
            focal_mm: 18.,
        },
        cube: Cube {
            id: "cube-1".into(),
            center_m: CENTER,
            side_m: 1.,
        },
    }
}
#[derive(Debug, PartialEq, Eq)]
pub enum AppError {
    Validation(&'static str),
    State,
    Conflict,
    Io(&'static str),
    UnsupportedVersion,
}

type Res<T> = Result<T, AppError>;
fn invalid(field: &'static str) -> AppError {
    AppError::Validation(field)
}
fn io(e: std::io::Error) -> AppError {
    if e.kind() == std::io::ErrorKind::AlreadyExists {
        AppError::Conflict
    } else {
        AppError::Io("file")
    }
}
fn focal(f: f64) -> Res<f64> {
    let a = fov_deg(f).map_err(|_| invalid("focal_mm"))?;
    if !(0. < a && a < 180. && (640. * f).is_finite()) {
        return Err(invalid("focal_mm"));
    }
    Ok(a)
}
fn path(root: &Path, s: &str, ext: &str) -> Res<PathBuf> {
    let stem = s.strip_suffix(ext).ok_or_else(|| invalid("file"))?;
    let device = stem
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_uppercase();
    if stem.trim().is_empty()
        || s.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
        || s.chars().any(char::is_control)
        || matches!(
            device.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        )
        || (device.starts_with("COM") || device.starts_with("LPT"))
            && device.chars().count() == 4
            && device.ends_with([
                '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '\u{b9}', '\u{b2}', '\u{b3}',
            ])
    {
        return Err(invalid("file"));
    }
    Ok(root.join(s))
}
fn load(p: &Path) -> Res<Scene> {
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
    let mut s: Scene = serde_json::from_slice(&bytes).map_err(|_| invalid("file"))?;
    let c = &s.camera;
    let b = &s.cube;
    if c.id.trim().is_empty()
        || b.id.trim().is_empty()
        || c.id == b.id
        || c.sensor_mm != [36., 20.25]
        || c.position_m != [0.; 3]
        || b.center_m != CENTER
        || b.side_m != 1.
    {
        return Err(invalid("scene"));
    }
    focal(c.focal_mm)?;
    // ADR-0001: equality accepts both signs of zero. Restore the exact
    // canonical coordinates only after checking the fixed v1 pose.
    s.camera.position_m = [0.; 3];
    s.cube.center_m = CENTER;
    Ok(s)
}
#[derive(Debug, PartialEq, Eq)]
pub enum Publication {
    Complete,
    CleanupFailed,
}

// The hard link commits the file. Cleanup cannot undo that outcome.
fn publish(p: &Path, data: &[u8]) -> Res<Publication> {
    publish_with_cleanup(p, data, |file| fs::remove_file(file))
}
fn publish_with_cleanup(
    p: &Path,
    data: &[u8],
    cleanup: impl FnOnce(&Path) -> std::io::Result<()>,
) -> Res<Publication> {
    let temp = p.with_extension(format!("tmp-{}", std::process::id()));
    let mut f = File::create_new(&temp).map_err(io)?;
    let written = f.write_all(data).and_then(|_| f.sync_all());
    drop(f);
    let result = written.and_then(|_| fs::hard_link(&temp, p));
    let cleanup = cleanup(&temp);
    result.map_err(io)?;
    Ok(if cleanup.is_ok() {
        Publication::Complete
    } else {
        Publication::CleanupFailed
    })
}
pub enum Command {
    Create,
    Open(String),
    SetFocal(f64),
    Save(String),
    Render(String),
}

pub enum Query {
    Inspect,
}

pub struct Inspection<'a> {
    pub scene: &'a Scene,
    pub horizontal_fov_deg: f64,
    pub center_px: [f64; 2],
}

pub enum CommandResult<'a> {
    Scene(&'a Scene),
    Saved {
        file: String,
        publication: Publication,
    },
    Rendered {
        file: String,
        width: u32,
        height: u32,
        publication: Publication,
    },
}

/// One sequential document session. See docs/adr/0004-commands.md.
pub struct Session {
    root: PathBuf,
    scene: Option<Scene>,
}
impl Session {
    pub fn new(root: PathBuf) -> Self {
        Self { root, scene: None }
    }
    pub fn has_document(&self) -> bool {
        self.scene.is_some()
    }

    pub fn query(&self, query: Query) -> Res<Inspection<'_>> {
        let scene = self.scene.as_ref().ok_or(AppError::State)?;
        let f = scene.camera.focal_mm;
        match query {
            Query::Inspect => Ok(Inspection {
                scene,
                horizontal_fov_deg: focal(f)?,
                center_px: project(f, CENTER).map_err(|_| invalid("focal_mm"))?,
            }),
        }
    }

    pub fn execute(&mut self, command: Command) -> Res<CommandResult<'_>> {
        match command {
            Command::Create | Command::Open(_) if self.scene.is_some() => Err(AppError::State),
            Command::Create => Ok(CommandResult::Scene(self.scene.insert(initial()))),
            Command::Open(file) => {
                let candidate = load(&path(&self.root, &file, ".cinecraft")?)?;
                Ok(CommandResult::Scene(self.scene.insert(candidate)))
            }
            Command::SetFocal(value) => {
                let s = self.scene.as_mut().ok_or(AppError::State)?;
                focal(value)?;
                s.camera.focal_mm = value;
                Ok(CommandResult::Scene(s))
            }
            Command::Save(file) => {
                let s = self.scene.as_ref().ok_or(AppError::State)?;
                let dest = path(&self.root, &file, ".cinecraft")?;
                let data = serde_json::to_vec(s).map_err(|_| invalid("scene"))?;
                let publication = publish(&dest, &data)?;
                Ok(CommandResult::Saved { file, publication })
            }
            Command::Render(file) => {
                let s = self.scene.as_ref().ok_or(AppError::State)?;
                let p = path(&self.root, &file, ".png")?;
                let rgb = render(s.camera.focal_mm, CENTER).map_err(|_| invalid("focal_mm"))?;
                let mut data = Vec::new();
                {
                    let mut enc = png::Encoder::new(&mut data, 640, 360);
                    enc.set_color(png::ColorType::Rgb);
                    enc.set_depth(png::BitDepth::Eight);
                    let mut w = enc.write_header().map_err(|_| AppError::Io("png"))?;
                    w.write_image_data(&rgb).map_err(|_| AppError::Io("png"))?;
                    w.finish().map_err(|_| AppError::Io("png"))?;
                }
                let publication = publish(&p, &data)?;
                Ok(CommandResult::Rendered {
                    file,
                    width: 640,
                    height: 360,
                    publication,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleanup_failure_preserves_publication_outcome() {
        let root = std::env::temp_dir().join(format!(
            "cc-cleanup-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let file = root.join("take.cinecraft");
        let deny = |_: &Path| Err(std::io::ErrorKind::PermissionDenied.into());
        let published = publish_with_cleanup(&file, b"first", deny);
        assert_eq!(fs::read(&file).unwrap(), b"first");
        let temp = file.with_extension(format!("tmp-{}", std::process::id()));
        fs::remove_file(temp).unwrap();
        let conflict = publish_with_cleanup(&file, b"second", deny);
        assert_eq!(fs::read(&file).unwrap(), b"first");
        fs::remove_dir_all(root).unwrap();
        assert_eq!(published, Ok(Publication::CleanupFailed));
        assert_eq!(conflict, Err(AppError::Conflict));
    }
}
