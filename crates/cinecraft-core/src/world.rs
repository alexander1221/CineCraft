//! SPEC-002, ADR-0007. Локальные подобия и проверенный мир для чтения и
//! CPU Reference. Формулы, пределы и эталоны в specs/002-scene-core/mathematics.md.
use super::{CoreError, SENSOR_MM, camera_scale, hits_cube, project, sample_frame};
use crate::graph::{Graph, GraphError, Kind, Node};
use std::collections::BTreeMap;
mod reparent;
pub use reparent::{ReparentMode, reparent};

type Vec3 = [f64; 3];
type Quat = [f64; 4];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldError {
    Graph(GraphError),
    InvalidTransform,
}

fn positive_zero(x: f64) -> f64 {
    if x == 0. { 0. } else { x }
}

fn canonical([x, y, z, w]: Quat) -> Quat {
    let negative = [w, x, y, z]
        .into_iter()
        .find(|&v| v != 0.)
        .is_some_and(|v| v < 0.);
    [x, y, z, w].map(|v| positive_zero(if negative { -v } else { v }))
}

fn norm_squared([x, y, z, w]: Quat) -> f64 {
    x * x + y * y + z * z + w * w
}

// Только проверенные почти единичные входы или их произведения.
fn unit(q: Quat) -> Quat {
    let norm = norm_squared(q).sqrt();
    canonical(q.map(|v| v / norm))
}

fn product([x, y, z, w]: Quat, [a, b, c, d]: Quat) -> Quat {
    [
        w * a + x * d + y * c - z * b,
        w * b - x * c + y * d + z * a,
        w * c + x * b - y * a + z * d,
        w * d - x * a - y * b - z * c,
    ]
}

fn rotate([x, y, z, w]: Quat, [a, b, c]: Vec3) -> Vec3 {
    // v + w t + q.xyz × t, где t = 2(q.xyz × v).
    let u = 2. * (y * c - z * b);
    let v = 2. * (z * a - x * c);
    let t = 2. * (x * b - y * a);
    [
        a + w * u + y * t - z * v,
        b + w * v + z * u - x * t,
        c + w * t + x * v - y * u,
    ]
}

/// Каноническая поза. В сохранённой локальной позе норма не корректируется.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    t: Vec3,
    q: Quat,
    s: f64,
}

impl Transform {
    /// Метры, XYZW, равномерный масштаб. Отказ без обрезки значений.
    pub fn new(t: Vec3, q: Quat, s: f64) -> Result<Self, WorldError> {
        if !t.iter().all(|v| v.abs() <= 10_000.)
            || !(1. / 1024. ..=1024.).contains(&s)
            || !q.iter().all(|v| v.abs() <= 2.)
            || (norm_squared(q) - 1.).abs() > 1. / (1_u64 << 40) as f64
        {
            return Err(WorldError::InvalidTransform);
        }
        Ok(Self {
            t: t.map(positive_zero),
            q: canonical(q),
            s,
        })
    }
    pub fn translation(self) -> Vec3 {
        self.t
    }
    pub fn rotation(self) -> Quat {
        self.q
    }
    pub fn scale(self) -> f64 {
        self.s
    }

    /// Образ локальной точки в родительской системе.
    pub fn point(self, p: Vec3) -> Vec3 {
        self.apply(unit(self.q), p)
    }
    fn apply(self, rotation: Quat, p: Vec3) -> Vec3 {
        let r = rotate(rotation, p);
        std::array::from_fn(|i| self.t[i] + self.s * r[i])
    }

    // Родитель уже нормирован при обходе.
    fn child(self, local: Self) -> Result<Self, WorldError> {
        Self::new(
            self.apply(self.q, local.t),
            unit(product(self.q, unit(local.q))),
            self.s * local.s,
        )
    }
}

/// Производные позы одного кандидата по точным ID, без камеры.
#[derive(Debug)]
pub struct World<'a> {
    poses: BTreeMap<&'a str, (Kind, Transform)>,
}

impl<'a> World<'a> {
    /// Проверяет граф и все мировые позы до публикации результата.
    pub fn build(camera_id: &str, entries: &[(Node<'a>, Transform)]) -> Result<Self, WorldError> {
        let nodes: Vec<_> = entries.iter().map(|(node, _)| *node).collect();
        let graph = Graph::build(camera_id, &nodes).map_err(WorldError::Graph)?;
        let mut world = Self {
            poses: BTreeMap::new(),
        };
        for &i in graph.order() {
            let (node, local) = entries[i];
            let pose = match node.parent_id {
                None => Transform {
                    q: unit(local.q),
                    ..local
                },
                Some(id) => world
                    .get(id)
                    .ok_or(WorldError::Graph(GraphError::InvalidParent))?
                    .child(local)?,
            };
            world.poses.insert(node.id, (node.kind, pose));
        }
        Ok(world)
    }

    pub fn get(&self, id: &str) -> Option<Transform> {
        self.poses.get(id).map(|&(_, pose)| pose)
    }

    /// Проекция центра куба без отсечения по краям кадра.
    /// Для групп и неположительной глубины возвращает None.
    pub fn center_px(&self, id: &str, focal_mm: f64) -> Result<Option<[f64; 2]>, CoreError> {
        let &(kind, pose) = self.poses.get(id).ok_or(CoreError::InvalidId)?;
        if kind == Kind::Group || pose.t[2] >= 0. {
            return Ok(None);
        }
        project(focal_mm, pose.t).map(Some)
    }

    /// Объединение попаданий всех единичных кубов, RGB8 640 × 360.
    pub fn render(&self, focal_mm: f64) -> Result<Vec<u8>, CoreError> {
        let scale = camera_scale(focal_mm, SENSOR_MM[0], [0.; 3])?;
        let cubes: Vec<_> = self
            .poses
            .values()
            .filter(|(kind, _)| *kind == Kind::Cube)
            .map(|(_, pose)| RaySpace::new(*pose))
            .collect();
        Ok(sample_frame(scale, |ray| {
            // Для экстремального фокуса масштабируем направление до поворота.
            let ray = if scale > f64::MAX / 8192. {
                ray.map(|v| v / scale)
            } else {
                ray
            };
            cubes.iter().any(|cube| cube.hit(ray))
        }))
    }
}

// hits_cube принимает вектор от начала луча к центру. В локальных
// координатах это -o' = R⁻¹ t / s. Направление не зависит от t.
struct RaySpace {
    rotation: Quat,
    scale: f64,
    center: Vec3,
}
impl RaySpace {
    fn new(pose: Transform) -> Self {
        let [x, y, z, w] = pose.q;
        let rotation = [-x, -y, -z, w];
        Self {
            rotation,
            scale: pose.s,
            center: rotate(rotation, pose.t).map(|v| v / pose.s),
        }
    }
    fn hit(&self, ray: Vec3) -> bool {
        hits_cube(
            rotate(self.rotation, ray).map(|v| v / self.scale),
            self.center,
            0.5,
        )
    }
}
