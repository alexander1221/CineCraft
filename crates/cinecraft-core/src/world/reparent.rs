//! ADR-0007. Формулы и постусловие в specs/002-scene-core/mathematics.md.
use super::{Graph, GraphError, Node, Transform, World, WorldError, product, rotate, unit};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReparentMode {
    KeepLocal,
    KeepWorld,
}

/// Меняет одну запись проверенной сцены после проверки всего кандидата.
/// Для отсоединения передайте None. Ok(false) означает прежнюю связь.
/// Любой отказ сохраняет все исходные записи.
pub fn reparent<'a>(
    camera_id: &str,
    entries: &mut [(Node<'a>, Transform)],
    id: &str,
    parent_id: Option<&str>,
    mode: ReparentMode,
) -> Result<bool, WorldError> {
    let index = entries
        .iter()
        .position(|(node, _)| node.id == id)
        .ok_or(WorldError::Graph(GraphError::InvalidId))?;
    if entries[index].0.parent_id == parent_id {
        return Ok(false);
    }
    let mut candidate = entries.to_vec();
    // Заимствуем ID из документа, чтобы не сохранять ссылку на запрос.
    candidate[index].0.parent_id = parent_id
        .map(|parent| {
            entries
                .iter()
                .find(|(node, _)| node.id == parent)
                .map(|(node, _)| node.id)
                .ok_or(WorldError::Graph(GraphError::InvalidParent))
        })
        .transpose()?;

    match mode {
        ReparentMode::KeepLocal => {
            World::build(camera_id, &candidate)?;
        }
        ReparentMode::KeepWorld => {
            // Цикл или превышение глубины имеют приоритет над арифметикой.
            let nodes: Vec<_> = candidate.iter().map(|(node, _)| *node).collect();
            Graph::build(camera_id, &nodes).map_err(WorldError::Graph)?;
            let before = World::build(camera_id, entries)?;
            let pose = before
                .get(id)
                .ok_or(WorldError::Graph(GraphError::InvalidId))?;
            candidate[index].1 = match parent_id {
                None => pose,
                Some(parent) => relative(
                    pose,
                    before
                        .get(parent)
                        .ok_or(WorldError::Graph(GraphError::InvalidParent))?,
                )?,
            };
            let after = World::build(camera_id, &candidate)?;
            check_preserved(&before, &after)?;
        }
    }
    entries[index] = candidate[index];
    Ok(true)
}

fn relative(pose: Transform, parent: Transform) -> Result<Transform, WorldError> {
    let [x, y, z, w] = parent.q;
    let inverse = [-x, -y, -z, w];
    let delta = std::array::from_fn(|i| pose.t[i] - parent.t[i]);
    Transform::new(
        rotate(inverse, delta).map(|v| v / parent.s),
        unit(product(inverse, pose.q)),
        pose.s / parent.s,
    )
}

// Проверяем весь лес (до 127 узлов), включая все уровни поддерева.
fn check_preserved(before: &World<'_>, after: &World<'_>) -> Result<(), WorldError> {
    const LIMIT_M: f64 = 1e-9;
    const PROBES: [[f64; 3]; 4] = [[0.; 3], [1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
    for (&id, &(_, old)) in &before.poses {
        let new = after
            .get(id)
            .ok_or(WorldError::Graph(GraphError::InvalidId))?;
        for point in PROBES {
            let a = old.apply(old.q, point);
            let b = new.apply(new.q, point);
            if a.into_iter().zip(b).any(|(x, y)| (x - y).abs() > LIMIT_M) {
                return Err(WorldError::InvalidTransform);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::Kind;

    #[test]
    fn inverse_rejects_out_of_range_before_world_comparison() {
        let pose = |s| Transform::new([0.; 3], [0., 0., 0., 1.], s).unwrap();
        for (world, parent) in [(2., 1. / 1024.), (0.5, 1024.)] {
            assert_eq!(
                relative(pose(world), pose(parent)),
                Err(WorldError::InvalidTransform)
            );
        }
    }

    #[test]
    fn check_last_child_and_basis() {
        let pose = Transform::new([0.; 3], [0., 0., 0., 1.], 1.).unwrap();
        let nodes = [
            (
                Node {
                    id: "G",
                    kind: Kind::Group,
                    parent_id: None,
                },
                pose,
            ),
            (
                Node {
                    id: "u",
                    kind: Kind::Cube,
                    parent_id: Some("G"),
                },
                pose,
            ),
            (
                Node {
                    id: "v",
                    kind: Kind::Cube,
                    parent_id: Some("G"),
                },
                pose,
            ),
        ];
        let before = World::build("cam", &nodes).unwrap();
        for (delta, result) in [
            (2f64.powi(-30), Ok(())),
            (2f64.powi(-29), Err(WorldError::InvalidTransform)),
        ] {
            for changed in [
                Transform {
                    t: [0., 0., delta],
                    ..pose
                },
                Transform {
                    s: 1. + delta,
                    ..pose
                },
            ] {
                if entries[index].0.parent_id == parent_id {
                    return Ok(false);
                }
                let mut candidate = nodes;
                candidate[2].1 = changed;
                assert_eq!(
                    check_preserved(&before, &World::build("cam", &candidate).unwrap()),
                    result
                );
            }
        }
    }
}
