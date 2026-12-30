//! Полные снимки и резерв экземпляра по ADR-0008.
//! Контракт и сценарии H1–H5 в specs/002-scene-core/data-model.md.
use super::{AppError, Res, Scene, invalid};
use cinecraft_core::{
    Camera,
    graph::{GraphError, Node, validate_new_id},
    world::{World, WorldError, reparent},
};
pub use cinecraft_core::{
    graph::Kind,
    world::{ReparentMode, Transform},
};
use std::collections::{BTreeMap, HashSet, VecDeque};

const MAX_TRANSITIONS: usize = 32;
const MAX_IDS: usize = 4096;
const IDENTITY: [f64; 4] = [0., 0., 0., 1.];

pub enum Edit<'a> {
    SetFocal(f64),
    AddGroup(&'a str, Option<&'a str>),
    AddCube(&'a str, Option<&'a str>, Transform),
    RemoveNode(&'a str),
    SetLocal(&'a str, Transform),
    Reparent(&'a str, Option<&'a str>, ReparentMode),
    Undo,
    Redo,
}

/// Вид Cube задаёт единичное ребро по ADR-0006.
#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    pub kind: Kind,
    pub parent_id: Option<String>,
    pub local: Transform,
}

#[derive(Clone, Debug)]
pub struct Spatial {
    pub camera: Camera,
    pub nodes: BTreeMap<String, Record>,
}

#[derive(Clone, Debug)]
pub enum Snapshot {
    V1(Scene),
    V2(Spatial),
}

impl Snapshot {
    pub fn horizontal_fov_deg(&self) -> Res<f64> {
        Ok(cinecraft_core::fov_deg(self.camera().focal_mm)?)
    }

    pub fn camera(&self) -> &Camera {
        match self {
            Self::V1(s) => s.camera(),
            Self::V2(s) => &s.camera,
        }
    }
    pub(crate) fn v1(&self) -> Res<&Scene> {
        match self {
            Self::V1(s) => Ok(s),
            Self::V2(_) => Err(AppError::UnsupportedVersion),
        }
    }
    fn spatial(&self) -> Res<Spatial> {
        match self {
            Self::V2(s) => Ok(s.clone()),
            Self::V1(s) => {
                let cube = s.cube();
                let record = Record {
                    kind: Kind::Cube,
                    parent_id: None,
                    local: Transform::new(cube.center_m, IDENTITY, 1.)?,
                };
                Ok(Spatial {
                    camera: s.camera().clone(),
                    nodes: BTreeMap::from([(cube.id.clone(), record)]),
                })
            }
        }
    }
}

impl From<WorldError> for AppError {
    fn from(error: WorldError) -> Self {
        invalid(match error {
            WorldError::Graph(GraphError::InvalidId) => "id",
            WorldError::Graph(GraphError::InvalidParent) => "parent_id",
            WorldError::Graph(GraphError::InvalidCount) => "scene",
            WorldError::InvalidTransform => "transform",
        })
    }
}

impl Spatial {
    fn entries(&self) -> Vec<(Node<'_>, Transform)> {
        self.nodes
            .iter()
            .map(|(id, r)| {
                (
                    Node {
                        id,
                        kind: r.kind,
                        parent_id: r.parent_id.as_deref(),
                    },
                    r.local,
                )
            })
            .collect()
    }
    /// Производные данные не входят в историю.
    pub fn world(&self) -> Res<World<'_>> {
        Ok(World::build(&self.camera.id, &self.entries())?)
    }
    fn remove(&mut self, id: &str) -> Res<()> {
        let node = self.nodes.get(id).ok_or_else(|| invalid("id"))?;
        if self
            .nodes
            .values()
            .any(|r| r.parent_id.as_deref() == Some(id))
            || (node.kind == Kind::Cube
                && self.nodes.values().filter(|r| r.kind == Kind::Cube).count() == 1)
        {
            return Err(invalid("id"));
        }
        self.nodes.remove(id);
        Ok(())
    }
    fn move_node(&mut self, id: &str, parent: Option<&str>, mode: ReparentMode) -> Res<bool> {
        let mut entries = self.entries();
        if !reparent(&self.camera.id, &mut entries, id, parent, mode)? {
            return Ok(false);
        }
        let local = entries
            .iter()
            .find(|(n, _)| n.id == id)
            .ok_or_else(|| invalid("id"))?
            .1;
        let record = self.nodes.get_mut(id).ok_or_else(|| invalid("id"))?;
        record.local = local;
        record.parent_id = parent.map(str::to_owned);
        Ok(true)
    }
}

/// Один непустой ряд снимков. Резерв живёт дольше любого перехода.
pub struct Document {
    states: VecDeque<Snapshot>,
    cursor: usize,
    reserved: HashSet<String>,
}

impl Document {
    pub(crate) fn new(snapshot: Snapshot) -> Self {
        let mut reserved = HashSet::from([snapshot.camera().id.clone()]);
        match &snapshot {
            Snapshot::V1(s) => {
                reserved.insert(s.cube().id.clone());
            }
            Snapshot::V2(s) => reserved.extend(s.nodes.keys().cloned()),
        }
        Self {
            states: VecDeque::from([snapshot]),
            cursor: 0,
            reserved,
        }
    }
    pub fn current(&self) -> &Snapshot {
        &self.states[self.cursor]
    }
    pub fn can_undo(&self) -> bool {
        self.cursor > 0
    }
    pub fn can_redo(&self) -> bool {
        self.cursor + 1 < self.states.len()
    }

    /// Предварительные проверки для порядка диагностик SPEC-002.
    /// При фиксации правки те же инварианты проверяются повторно.
    pub fn check_new_id(&self, id: &str) -> Res<()> {
        if self.reserved.len() >= MAX_IDS {
            return Err(AppError::State);
        }
        if self.reserved.contains(id) {
            return Err(AppError::ConflictId);
        }
        validate_new_id(id).map_err(|_| invalid("id"))
    }

    pub fn check_target(&self, id: &str) -> Res<()> {
        let exists = match self.current() {
            Snapshot::V1(s) => s.cube().id == id,
            Snapshot::V2(s) => s.nodes.contains_key(id),
        };
        exists.then_some(()).ok_or_else(|| invalid("id"))
    }

    pub fn check_parent(&self, parent: Option<&str>) -> Res<()> {
        if let Some(p) = parent
            && !matches!(self.current(),Snapshot::V2(s) if s.nodes.get(p).is_some_and(|r|r.kind==Kind::Group))
        {
            return Err(invalid("parent_id"));
        }
        Ok(())
    }

    pub(crate) fn edit(&mut self, edit: Edit<'_>) -> Res<()> {
        let mut reserve = None;
        let candidate = match edit {
            Edit::Undo if self.can_undo() => {
                self.cursor -= 1;
                return Ok(());
            }
            Edit::Redo if self.can_redo() => {
                self.cursor += 1;
                return Ok(());
            }
            Edit::Undo | Edit::Redo => return Err(AppError::State),
            Edit::SetFocal(value) => {
                if self.current().camera().focal_mm == value {
                    return Ok(());
                }
                let mut next = self.current().clone();
                match &mut next {
                    Snapshot::V1(s) => s.set_focal(value)?,
                    Snapshot::V2(s) => s.camera.set_focal(value)?,
                }
                next
            }
            Edit::AddGroup(id, parent) | Edit::AddCube(id, parent, _) => {
                let mut next = self.current().spatial()?;
                self.check_new_id(id)?;
                self.check_parent(parent)?;
                let (kind, local) = if let Edit::AddCube(_, _, local) = edit {
                    (Kind::Cube, local)
                } else {
                    (Kind::Group, Transform::new([0.; 3], IDENTITY, 1.)?)
                };
                next.nodes.insert(
                    id.to_owned(),
                    Record {
                        kind,
                        parent_id: parent.map(str::to_owned),
                        local,
                    },
                );
                reserve = Some(id);
                Snapshot::V2(next)
            }
            Edit::RemoveNode(id) => {
                let mut next = self.current().spatial()?;
                next.remove(id)?;
                Snapshot::V2(next)
            }
            Edit::SetLocal(id, local) => {
                let mut next = self.current().spatial()?;
                let record = next.nodes.get_mut(id).ok_or_else(|| invalid("id"))?;
                // Канонические f64 конечны и не содержат отрицательных нулей.
                if record.local == local {
                    return Ok(());
                }
                record.local = local;
                Snapshot::V2(next)
            }
            Edit::Reparent(id, parent, mode) => {
                let mut next = self.current().spatial()?;
                if !next.move_node(id, parent, mode)? {
                    return Ok(());
                }
                Snapshot::V2(next)
            }
        };
        if let Snapshot::V2(scene) = &candidate {
            scene.world()?;
        }
        super::project::encode(&candidate)?;
        // После проверки кандидата нет отказов предметной модели.
        self.states.truncate(self.cursor + 1);
        self.states.push_back(candidate);
        if self.states.len() > MAX_TRANSITIONS + 1 {
            self.states.pop_front();
        }
        self.cursor = self.states.len() - 1;
        if let Some(id) = reserve {
            self.reserved.insert(id.to_owned());
        }
        Ok(())
    }
}
