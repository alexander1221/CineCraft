use cinecraft_core::{
    graph::{
        Kind::{Cube, Group},
        Node,
    },
    world::{Transform, World, WorldError},
};
const I: [f64; 4] = [0., 0., 0., 1.];
const Z: [f64; 4] = [0., 0., 0.6, 0.8];
fn pose(t: [f64; 3], q: [f64; 4], s: f64) -> Transform {
    Transform::new(t, q, s).unwrap()
}
fn group(id: &'static str, parent_id: Option<&'static str>) -> Node<'static> {
    Node {
        id,
        parent_id,
        kind: Group,
    }
}
fn cube(id: &'static str, parent_id: Option<&'static str>) -> Node<'static> {
    Node {
        id,
        parent_id,
        kind: Cube,
    }
}
fn single(local: Transform) -> World<'static> {
    World::build("cam", &[(cube("c", None), local)]).unwrap()
}

#[test]
fn m1_m6_parent_scale_basis_and_descendants() {
    let mut nodes = [
        (cube("first", Some("G")), pose([0., 1., 0.], I, 1.)),
        (cube("second", Some("G")), pose([0., -1., 0.], I, 1.)),
        (group("G", Some("A")), pose([1., 0., 0.], I, 0.5)),
        (group("A", None), pose([1., 2., -5.], [0.5; 4], 2.)),
    ];
    let w = World::build("cam", &nodes).unwrap();
    let g = w.get("G").unwrap();
    assert_eq!(g.scale(), 1.);
    assert_eq!(g.translation(), [1., 4., -5.]);
    assert_eq!(g.point([1., 0., 0.]), [1., 5., -5.]);
    assert_eq!(g.point([0., 1., 0.]), [1., 4., -4.]);
    assert_eq!(g.point([0., 0., 1.]), [2., 4., -5.]);
    assert_eq!(w.get("first").unwrap().translation(), [1., 4., -4.]);
    assert_eq!(w.get("second").unwrap().translation(), [1., 4., -6.]);
    // Local half-turn about X precedes the cyclic permutation of axes.
    nodes[2].1 = pose([1., 0., 0.], [1., 0., 0., 0.], 0.5);
    let rotated = World::build("cam", &nodes).unwrap();
    assert_eq!(rotated.get("G").unwrap().point([1., 0., 0.]), [1., 5., -5.]);
    assert_eq!(
        World::build("cam", &nodes)
            .unwrap()
            .get("first")
            .unwrap()
            .translation(),
        [1., 4., -6.]
    );
}

#[test]
fn m3_m6_sign_and_working_copy() {
    for q in [Z, [-0., 1., 0., 0.], [0., 0., 1., 0.], [1., 0., 0., 0.]] {
        for sign in [1., -1.] {
            let t = pose([-0., 0.1, 0.], q.map(|x| x * sign), 1.);
            assert_eq!(t.rotation().map(f64::to_bits), q.map(|x| x.abs().to_bits()));
            assert_eq!(t.translation().map(f64::to_bits), [0, 0.1_f64.to_bits(), 0]);
        }
    }
    let w = 1. + 2f64.powi(-43);
    let local = pose([0.; 3], [0., 0., 0., w], 1.);
    assert_eq!(single(local).get("c").unwrap().rotation(), I);
    assert_eq!(local.rotation()[3].to_bits(), w.to_bits());
    let p = single(pose([0.; 3], Z, 1.))
        .get("c")
        .unwrap()
        .point([1., 0., 0.]);
    for (a, b) in p.into_iter().zip([7. / 25., 24. / 25., 0.]) {
        assert!((a - b).abs() < 1e-14);
    }
}

#[test]
fn reject_invalid_local_and_world() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 10001.] {
        assert!(Transform::new([0., bad, 0.], I, 1.).is_err());
        assert!(Transform::new([0.; 3], [bad, 0., 0., 1.], 1.).is_err());
    }
    for s in [0., -1., 1. / 2048., 1025., f64::NAN, f64::INFINITY] {
        assert!(Transform::new([0.; 3], I, s).is_err());
    }
    for w in [0., 1. + 2f64.powi(-40)] {
        assert!(Transform::new([0.; 3], [0., 0., 0., w], 1.).is_err());
    }
    pose([0.; 3], [0., 0., 0., 1. + 2f64.powi(-41)], 1.);
    for (parent, child) in [
        (pose([0.; 3], I, 1024.), pose([0.; 3], I, 2.)),
        (pose([0.; 3], I, 1. / 1024.), pose([0.; 3], I, 0.5)),
        (pose([10000., 0., 0.], I, 1.), pose([1., 0., 0.], I, 1.)),
    ] {
        assert!(matches!(
            World::build(
                "cam",
                &[(group("a", None), parent), (cube("c", Some("a")), child)]
            ),
            Err(WorldError::InvalidTransform)
        ));
    }
}

fn mask(world: &World<'_>, white: impl Fn(i32, i32) -> bool) {
    let frame = world.render(18.).unwrap();
    assert_eq!(frame.len(), 640 * 360 * 3);
    for (i, &pixel) in frame.as_chunks::<3>().0.iter().enumerate() {
        let (x, y) = (i as i32 % 640, i as i32 / 640);
        assert_eq!(pixel, [if white(x, y) { 255 } else { 0 }; 3], "({x},{y})");
    }
}

#[test]
fn m4_m5_union_and_independent_branches() {
    let c = pose([0., 0., -2.5], I, 1.);
    let a = pose([0.; 3], I, 1.);
    let b = pose([0.25, 0.125, 0.], I, 1.);
    let mut nodes = [
        (cube("b", Some("B")), c),
        (group("B", None), b),
        (cube("a", Some("A")), c),
        (group("A", None), a),
    ];
    mask(&World::build("cam", &nodes[..2]).unwrap(), |x, y| {
        (280..440).contains(&x) && (80..240).contains(&y)
    });
    for _ in 0..3 {
        let w = World::build("cam", &nodes).unwrap();
        assert_eq!(w.center_px("a", 18.).unwrap(), Some([320., 180.]));
        assert_eq!(w.center_px("b", 18.).unwrap(), Some([352., 164.]));
        assert_eq!(w.center_px("A", 18.).unwrap(), None);
        mask(&w, |x, y| match y {
            80..100 => (280..440).contains(&x),
            100..240 => (240..440).contains(&x),
            240..260 => (240..400).contains(&x),
            _ => false,
        });
        nodes.rotate_left(1);
    }
    let original = World::build("cam", &nodes).unwrap();
    nodes.iter_mut().find(|(n, _)| n.id == "B").unwrap().1 = a;
    let overlap = World::build("cam", &nodes).unwrap();
    assert_eq!(original.get("a"), overlap.get("a"));
    mask(&overlap, |x, y| {
        (240..400).contains(&x) && (100..260).contains(&y)
    });
}

#[test]
fn rotated_scaled_cube_and_positive_rays() {
    // Front face at depth 4. In half pixels its half-width is 160.
    // Inverse planar rotation has rows (7,24)/25 and (-24,7)/25.
    for q in [Z, Z.map(|x| -x)] {
        let world = single(pose([0.25, 0.125, -5.], q, 2.));
        mask(&world, |x, y| {
            let (u, v) = (2 * x - 679, 339 - 2 * y);
            (7 * u + 24 * v).abs() < 4000 && (7 * v - 24 * u).abs() < 4000
        });
    }
    let behind = single(pose([0., 0., 2.], Z, 1.));
    assert_eq!(behind.center_px("c", 18.).unwrap(), None);
    mask(&behind, |_, _| false);
    mask(&single(pose([0.; 3], Z, 1.)), |_, _| true);
}

#[test]
fn depth_16_alternating_scales_and_axes() {
    // Independent signed-axis maps for half turns about X, Y, Z.
    let ids: Vec<_> = (0..16).map(|i| i.to_string()).collect();
    let mut entries = Vec::new();
    for i in 0usize..16 {
        let mut q = [0.; 4];
        q[i % 3] = 1.;
        entries.push((
            Node {
                id: &ids[i],
                kind: if i == 15 { Cube } else { Group },
                parent_id: i.checked_sub(1).map(|j| ids[j].as_str()),
            },
            pose([0.125, -0.25, 0.5], q, if i % 2 == 0 { 2. } else { 0.5 }),
        ));
    }
    entries.reverse();
    let w = World::build("cam", &entries).unwrap();
    let leaf = w.get("15").unwrap();
    assert_eq!(leaf.scale(), 1.);
    for p in [[0.; 3], [1., 0., 0.], [0., 1., 0.], [0., 0., 1.]] {
        let mut expected = p;
        for i in (0..16).rev() {
            let s = if i % 2 == 0 { 2. } else { 0.5 };
            for axis in 0..3 {
                expected[axis] =
                    [0.125, -0.25, 0.5][axis] + expected[axis] * if i % 3 == axis { s } else { -s };
            }
        }
        assert_eq!(leaf.point(p), expected);
    }
}
