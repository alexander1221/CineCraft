use cinecraft_core::{fov_deg, project, render};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Scene {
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
type Res<T> = Result<T, Value>;
fn err(code: &str, field: &str) -> Value {
    json!({"code":code,"field":field,"message":match (code,field){
 ("validation","focal_mm")=>"Expected a positive focal length in camera range",
 ("state",_)=>"Operation unavailable in current session",
 ("conflict",_)=>"File exists",("io",_)=>"File operation failed",
 ("unsupported_version",_)=>"Expected project version 1",_=>"Invalid or missing field"}})
}
fn invalid(f: &str) -> Value {
    err("validation", f)
}
fn io(e: std::io::Error) -> Value {
    err(
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            "conflict"
        } else {
            "io"
        },
        "file",
    )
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
        return Err(err("unsupported_version", "version"));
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
// Publish a complete file without replacing an existing destination.
fn publish(p: &Path, data: &[u8]) -> Res<()> {
    let temp = p.with_extension(format!("tmp-{}", std::process::id()));
    let mut f = File::create_new(&temp).map_err(io)?;
    let written = f.write_all(data).and_then(|_| f.sync_all());
    drop(f);
    let result = written.and_then(|_| fs::hard_link(&temp, p));
    let cleanup = fs::remove_file(temp);
    result.map_err(io)?;
    cleanup.map_err(io)
}
pub struct Session {
    root: PathBuf,
    scene: Option<Scene>,
}
impl Session {
    pub fn new(root: PathBuf) -> Self {
        Self { root, scene: None }
    }
    pub fn execute(&mut self, req: Value) -> Value {
        match self.run(req) {
            Ok(v) => json!({"result":v}),
            Err(v) => json!({"error":v}),
        }
    }
    fn run(&mut self, r: Value) -> Res<Value> {
        let op = r["op"].as_str().ok_or_else(|| invalid("op"))?;
        let args = r["args"].as_object().ok_or_else(|| invalid("args"))?;
        let n = match op {
            "create" | "inspect" => 0,
            "set_focal" | "open" | "render" | "save" => 1,
            _ => return Err(invalid("op")),
        };
        if args.len() != n || r.as_object().is_none_or(|m| m.len() != 2) {
            return Err(invalid("args"));
        }
        let file = || {
            args.get("file")
                .and_then(Value::as_str)
                .ok_or_else(|| invalid("file"))
        };
        if matches!(op, "create" | "open") {
            if self.scene.is_some() {
                return Err(err("state", "op"));
            }
            let s = if op == "create" {
                initial()
            } else {
                load(&path(&self.root, file()?, ".cinecraft")?)?
            };
            self.scene = Some(s);
            return Ok(json!(self.scene));
        }
        let s = self.scene.as_mut().ok_or_else(|| err("state", "op"))?;
        let f = s.camera.focal_mm;
        match op {
            "inspect" => Ok(
                json!({"scene":s,"horizontal_fov_deg":focal(f)?,"center_px":project(f,CENTER).map_err(|_|invalid("focal_mm"))?}),
            ),
            "set_focal" => {
                let v = r["args"]["focal_mm"]
                    .as_f64()
                    .ok_or_else(|| invalid("focal_mm"))?;
                focal(v)?;
                s.camera.focal_mm = v;
                Ok(json!(s))
            }
            "save" => {
                let name = file()?;
                publish(
                    &path(&self.root, name, ".cinecraft")?,
                    &serde_json::to_vec(s).map_err(|_| invalid("scene"))?,
                )?;
                Ok(json!({"file":name}))
            }
            "render" => {
                let name = file()?;
                let p = path(&self.root, name, ".png")?;
                let rgb = render(f, CENTER).map_err(|_| invalid("focal_mm"))?;
                let mut data = Vec::new();
                {
                    let mut enc = png::Encoder::new(&mut data, 640, 360);
                    enc.set_color(png::ColorType::Rgb);
                    enc.set_depth(png::BitDepth::Eight);
                    let mut w = enc.write_header().map_err(|_| err("io", "png"))?;
                    w.write_image_data(&rgb).map_err(|_| err("io", "png"))?;
                    w.finish().map_err(|_| err("io", "png"))?;
                }
                publish(&p, &data)?;
                Ok(json!({"file":name,"width":640,"height":360}))
            }
            _ => Err(invalid("op")),
        }
    }
}
