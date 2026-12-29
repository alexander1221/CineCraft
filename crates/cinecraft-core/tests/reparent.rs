use cinecraft_core::{
    graph::{
        GraphError::{InvalidId, InvalidParent},
        Kind::{Cube, Group},
        Node,
    },
    world::{
        ReparentMode::{KeepLocal, KeepWorld},
        Transform, World,
        WorldError::{Graph, InvalidTransform},
        reparent,
    },
};

const I: [f64; 4] = [0., 0., 0., 1.];
fn pose(t: [f64; 3], s: f64) -> Transform {
    Transform::new(t, I, s).unwrap()
}
fn scene() -> [(Node<'static>, Transform); 5] {
    [
        (
            Node {
                id: "u",
                kind: Cube,
                parent_id: Some("G"),
            },
            pose([0., 1., 0.], 1.),
        ),
        (
            Node {
                id: "v",
                kind: Cube,
                parent_id: Some("G"),
            },
            pose([0., -1., 0.], 1.),
        ),
        (
            Node {
                id: "G",
                kind: Group,
                parent_id: Some("A"),
            },
            pose([1., 0., 0.], 0.5),
        ),
        (
            Node {
                id: "A",
                kind: Group,
                parent_id: None,
            },
            Transform::new([1., 2., -5.], [0.5; 4], 2.).unwrap(),
        ),
        (
            Node {
                id: "B",
                kind: Group,
                parent_id: None,
            },
            Transform::new([3., 2., -5.], [0., 0., 1., 0.], 2.).unwrap(),
        ),
    ]
}
#[test]
fn m2_m6_exact_subtree() {
    let mut nodes = scene();
    for parent in [Some("B"), None] {
        assert_eq!(
            reparent("cam", &mut nodes, "G", parent, KeepWorld),
            Ok(true)
        );
        assert_eq!(nodes[2].0.parent_id, parent);
        let g = nodes[2].1;
        if parent.is_some() {
            assert_eq!(g.translation(), [1., -1., 0.]);
            assert_eq!(g.rotation(), [0.5, -0.5, -0.5, 0.5]);
            assert_eq!(g.scale(), 0.5);
        }
        assert_eq!(nodes[..2], scene()[..2]);
        assert_eq!(nodes[3..], scene()[3..]);
        let w = World::build("cam", &nodes).unwrap();
        for (id, z) in [("G", -5.), ("u", -4.), ("v", -6.)] {
            let p = w.get(id).unwrap();
            assert_eq!(p.translation(), [1., 4., z]);
            assert_eq!(p.point([1., 0., 0.]), [1., 5., z]);
            assert_eq!(p.point([0., 1., 0.]), [1., 4., z + 1.]);
            assert_eq!(p.point([0., 0., 1.]), [2., 4., z]);
        }
    }
}
#[test]
fn local_and_no_op() {
    let mut nodes = scene();
    for parent in [Some("B"), None] {
        assert_eq!(
            reparent("cam", &mut nodes, "G", parent, KeepLocal),
            Ok(true)
        );
        assert_eq!(nodes[2].1, scene()[2].1);
        let w = World::build("cam", &nodes).unwrap();
        for (id, sign) in [("u", 1.), ("v", -1.)] {
            let expected = if parent.is_some() {
                [1., 2. - sign, -5.]
            } else {
                [1., sign * 0.5, 0.]
            };
            assert_eq!(w.get(id).unwrap().translation(), expected);
        }
    }
    nodes[2].1 = Transform::new([0.; 3], [0., 0., 0., 1. + 2f64.powi(-43)], 1.).unwrap();
    let before = nodes;
    assert_eq!(reparent("cam", &mut nodes, "G", None, KeepWorld), Ok(false));
    assert_eq!(nodes, before);
}
#[test]
fn graph_errors_are_atomic() {
    for mode in [KeepLocal, KeepWorld] {
        for (id, parent, error) in [
            ("A", "G", InvalidParent),
            ("G", "G", InvalidParent),
            ("G", "cam", InvalidParent),
            ("G", "u", InvalidParent),
            ("G", "unknown", InvalidParent),
            ("cam", "B", InvalidId),
            ("unknown", "B", InvalidId),
        ] {
            let mut nodes = scene();
            assert_eq!(
                reparent("cam", &mut nodes, id, Some(parent), mode),
                Err(Graph(error))
            );
            assert_eq!(nodes, scene());
        }
    }
}
#[test]
fn m6_limits_are_not_clamped() {
    for (s, b, expected) in [
        (2., 1. / 1024., None),
        (0.5, 1024., None),
        (1., 1. / 1024., Some(1024.)),
        (1., 1024., Some(1. / 1024.)),
    ] {
        let mut n = scene();
        n[3].1 = pose([0.; 3], s);
        n[4].1 = pose([0.; 3], b);
        n[2].1 = pose([0.; 3], 1.);
        let old = n;
        let result = reparent("cam", &mut n, "A", Some("B"), KeepWorld);
        if let Some(scale) = expected {
            assert_eq!(result, Ok(true));
            assert_eq!(n[3].1.scale(), scale);
        } else {
            assert_eq!(result, Err(InvalidTransform));
            assert_eq!(n, old);
        }
    }
    let mut n = scene();
    n[3].1 = pose([10000., 0., 0.], 1.);
    n[4].1 = pose([-10000., 0., 0.], 1.);
    n[2].1 = pose([0.; 3], 1.);
    let old = n;
    assert_eq!(
        reparent("cam", &mut n, "A", Some("B"), KeepWorld),
        Err(InvalidTransform)
    );
    assert_eq!(n, old);
    n[3].1 = pose([0.; 3], 1.);
    n[4].1 = pose([0.; 3], 1024.);
    n[1].1 = pose([0.; 3], 2.);
    let old = n;
    assert_eq!(
        reparent("cam", &mut n, "G", Some("B"), KeepLocal),
        Err(InvalidTransform)
    );
    assert_eq!(n, old);
}

#[test]
fn cube_follows_only_new_parent() {
    let mut nodes = scene();
    reparent("cam", &mut nodes, "u", Some("B"), KeepWorld).unwrap();
    let before = World::build("cam", &nodes).unwrap();
    assert_eq!(before.get("u").unwrap().translation(), [1., 4., -4.]);
    nodes[4].1 = Transform::new([4., 2., -5.], [0., 0., 1., 0.], 2.).unwrap();
    let after = World::build("cam", &nodes).unwrap();
    assert_eq!(after.get("u").unwrap().translation(), [2., 4., -4.]);
    for id in ["A", "G", "v"] {
        assert_eq!(before.get(id), after.get(id));
    }
}

#[test]
fn reject_depth_17_when_only_leaf_exceeds_limit() {
    let ids: Vec<_> = (0..15).map(|i| i.to_string()).collect();
    let mut nodes = Vec::new();
    let unit = pose([0.; 3], 1.);
    for (i, id) in ids.iter().enumerate() {
        nodes.push((
            Node {
                id,
                kind: Group,
                parent_id: i.checked_sub(1).map(|j| ids[j].as_str()),
            },
            unit,
        ));
    }
    nodes.push((
        Node {
            id: "G",
            kind: Group,
            parent_id: None,
        },
        unit,
    ));
    nodes.push((
        Node {
            id: "leaf",
            kind: Cube,
            parent_id: Some("G"),
        },
        unit,
    ));
    for mode in [KeepLocal, KeepWorld] {
        let mut candidate = nodes.clone();
        assert_eq!(
            reparent("cam", &mut candidate, "G", Some("14"), mode),
            Err(Graph(InvalidParent))
        );
        assert_eq!(candidate, nodes);
        assert_eq!(
            reparent("cam", &mut candidate, "G", Some("13"), mode),
            Ok(true)
        );
    }
}
