pub mod history;
pub use cinecraft_core::Scene;
use cinecraft_core::{CoreError, HEIGHT, WIDTH};
use history::{Document, Edit, Snapshot};
mod project;
pub use project::{ProjectFileV1, ProjectFileV2};

use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Debug, PartialEq, Eq)]
pub enum AppError {
    Validation(&'static str),
    State,
    Conflict,
    ConflictId,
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
impl From<CoreError> for AppError {
    fn from(error: CoreError) -> Self {
        match error {
            CoreError::InvalidFocal => invalid("focal_mm"),
            CoreError::InvalidId
            | CoreError::InvalidCamera
            | CoreError::InvalidCube
            | CoreError::NonFiniteCoordinates
            | CoreError::BehindCamera
            | CoreError::ProjectionOverflow => invalid("scene"),
        }
    }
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
    document: Option<Document>,
}
impl Session {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            document: None,
        }
    }
    pub fn has_document(&self) -> bool {
        self.document.is_some()
    }

    pub fn document(&self) -> Res<&Document> {
        self.document.as_ref().ok_or(AppError::State)
    }
    pub fn edit(&mut self, edit: Edit<'_>) -> Res<()> {
        self.document.as_mut().ok_or(AppError::State)?.edit(edit)
    }

    /// Открывает обе версии в расширенном профиле. До успешной проверки
    /// не создаёт документ, историю и резерв идентификаторов.
    pub fn open_project(&mut self, file: &str) -> Res<()> {
        self.load_project(file, project::Profile::SceneCore)
    }

    fn load_project(&mut self, file: &str, profile: project::Profile) -> Res<()> {
        if self.has_document() {
            return Err(AppError::State);
        }
        let snapshot = project::load(&path(&self.root, file, ".cinecraft")?, profile)?;
        self.document = Some(Document::new(snapshot));
        Ok(())
    }

    pub fn query(&self, query: Query) -> Res<Inspection<'_>> {
        let scene = self.document()?.current().v1()?;

        match query {
            Query::Inspect => Ok(Inspection {
                scene,
                horizontal_fov_deg: scene.horizontal_fov_deg()?,
                center_px: scene.center_px()?,
            }),
        }
    }

    pub fn execute(&mut self, command: Command) -> Res<CommandResult<'_>> {
        match command {
            Command::Create | Command::Open(_) if self.document.is_some() => Err(AppError::State),
            Command::Create => Ok(CommandResult::Scene(
                self.document
                    .insert(Document::new(Snapshot::V1(Scene::control())))
                    .current()
                    .v1()?,
            )),
            Command::Open(file) => {
                self.load_project(&file, project::Profile::Legacy)?;
                Ok(CommandResult::Scene(self.document()?.current().v1()?))
            }
            Command::SetFocal(value) => {
                self.document()?.current().v1()?;
                self.edit(Edit::SetFocal(value))?;
                Ok(CommandResult::Scene(self.document()?.current().v1()?))
            }
            Command::Save(file) => {
                let snapshot = self.document()?.current();
                let dest = path(&self.root, &file, ".cinecraft")?;
                let data = project::encode(snapshot)?;
                let publication = publish(&dest, &data)?;
                Ok(CommandResult::Saved { file, publication })
            }
            Command::Render(file) => {
                let snapshot = self.document()?.current();
                let p = path(&self.root, &file, ".png")?;
                let rgb = match snapshot {
                    Snapshot::V1(s) => s.render()?,
                    Snapshot::V2(s) => s.world()?.render(s.camera.focal_mm)?,
                };
                let mut data = Vec::new();
                {
                    let mut enc = png::Encoder::new(&mut data, WIDTH as u32, HEIGHT as u32);
                    enc.set_color(png::ColorType::Rgb);
                    enc.set_depth(png::BitDepth::Eight);
                    let mut w = enc.write_header().map_err(|_| AppError::Io("png"))?;
                    w.write_image_data(&rgb).map_err(|_| AppError::Io("png"))?;
                    w.finish().map_err(|_| AppError::Io("png"))?;
                }
                let publication = publish(&p, &data)?;
                Ok(CommandResult::Rendered {
                    file,
                    width: WIDTH as u32,
                    height: HEIGHT as u32,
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
