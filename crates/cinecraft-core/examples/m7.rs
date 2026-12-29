//! Численный протокол для specs/002-scene-core/check-core-m7.py.
use cinecraft_core::{
    graph::{
        Kind::{Cube, Group},
        Node,
    },
    world::{ReparentMode::KeepWorld, Transform, World, reparent},
};
fn emit(p: Transform) {
    for x in p
        .translation()
        .into_iter()
        .chain(p.rotation())
        .chain([p.scale()])
    {
        print!(" {x}");
    }
}
fn main() {
    let ids: Vec<_> = (0..28).map(|i| i.to_string()).collect();
    for (case, scale) in [1. / 1024., 1., 1024., 2.].into_iter().enumerate() {
        let mut nodes = Vec::new();
        for i in 0usize..28 {
            let root = i % 14 == 0;
            let mut q = [0., 0., 0., 0.8];
            q[if case == 3 { i % 3 } else { 2 }] = if i < 14 { 0.6 } else { -0.6 };
            let t = if root && case == 0 {
                [9999., -9999., 0.]
            } else {
                [0.; 3]
            };
            let s = if !root {
                1.
            } else if case == 3 && i >= 14 {
                0.5
            } else {
                scale
            };
            nodes.push((
                Node {
                    id: ids[i].as_str(),
                    kind: Group,
                    parent_id: if root { None } else { Some(&ids[i - 1]) },
                },
                Transform::new(t, q, s).unwrap(),
            ));
        }
        nodes.push((
            Node {
                id: "G",
                kind: Group,
                parent_id: Some("13"),
            },
            Transform::new([0.25, 0.125, 0.], [0., 0., 0.6, 0.8], 1.).unwrap(),
        ));
        for (id, x) in [("u", -9.), ("v", 9.)] {
            nodes.push((
                Node {
                    id,
                    kind: Cube,
                    parent_id: Some("G"),
                },
                Transform::new([x, 0., 0.], [0., 0., 0., 1.], 1.).unwrap(),
            ));
        }
        let original = nodes.clone();
        for step in 0..=1001 {
            let parent = match step {
                1001 => None,
                n if n % 2 == 0 => Some("13"),
                _ => Some("27"),
            };
            if step > 0 {
                assert_eq!(
                    reparent("cam", &mut nodes, "G", parent, KeepWorld),
                    Ok(true)
                );
            }
            assert_eq!(nodes[28].0.parent_id, parent);
            assert_eq!(nodes[..28], original[..28]);
            assert_eq!(nodes[29..], original[29..]);
            let w = World::build("cam", &nodes).unwrap();
            print!("{case} {step}");
            emit(nodes[28].1);
            for id in ["G", "u", "v"] {
                emit(w.get(id).unwrap());
            }
            println!();
        }
    }
}
