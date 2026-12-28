use cinecraft_core::{fov_deg, project, render};

#[test]
fn analytic_masks() {
    // Similar triangles give a 160 px square at depth 2 m.
    for (center, left, top) in [([0., 0., -2.5], 240, 100), ([0.25, 0.125, -2.5], 280, 80)] {
        let frame = render(18., center).unwrap();
        assert_eq!(frame.len(), 640 * 360 * 3);
        for (index, &rgb) in frame.as_chunks::<3>().0.iter().enumerate() {
            let (x, y) = (index % 640, index / 640);
            let inside = (left..left + 160).contains(&x) && (top..top + 160).contains(&y);
            assert_eq!(rgb, [if inside { 255 } else { 0 }; 3], "pixel ({x}, {y})");
        }
    }
}

#[test]
fn optical_axis_and_shifted_points() {
    for (point, expected) in [
        ([0., 0., -2.5], [320., 180.]),
        ([0.25, 0.125, -2.5], [352., 164.]),
        ([0.25, 0.125, -2.], [360., 160.]),
        ([-0.5, 0.5, -2.], [240., 100.]),
        ([0.5, -0.5, -2.], [400., 260.]),
    ] {
        assert_eq!(project(18., point), Ok(expected));
    }
    assert_eq!(project(36., [0.25, 0.125, -2.]), Ok([400., 140.]));
}

#[test]
fn full_horizontal_angle() {
    assert!((fov_deg(18.).unwrap() - 90.).abs() <= 6e-14);
    assert!(fov_deg(36.).unwrap() < 90.);
}

#[test]
fn invalid_inputs_are_rejected() {
    for f in [0., -0., -1., f64::NAN, f64::INFINITY] {
        assert!(fov_deg(f).is_err());
        assert!(project(f, [0., 0., -2.5]).is_err());
        assert!(render(f, [0., 0., -2.5]).is_err());
    }
    for point in [[0., f64::NAN, -2.], [f64::INFINITY, 0., -2.]] {
        assert!(project(18., point).is_err());
        assert!(render(18., point).is_err());
    }
    for z in [0., -0., 1.] {
        assert!(project(18., [0., 0., z]).is_err());
    }
}

#[test]
fn atan_one_satisfies_adr_0001() {
    // Exact π/4 lies strictly between these adjacent binary64 numbers.
    // Only these two values are within one ULP of the real number.
    let bits = std::hint::black_box(1.0_f64).atan().to_bits();
    assert!((0x3fe9_21fb_5444_2d18..=0x3fe9_21fb_5444_2d19).contains(&bits));
    assert_eq!(std::f64::consts::PI.to_bits(), 0x4009_21fb_5444_2d18);
}

#[test]
fn visible_side_extends_beyond_front_face() {
    // SPEC-001 mathematics.md, T009: the far left edge projects to 373⅓,
    // the near left edge to 400. A front-face-only renderer misses 27 pixels.
    let frame = render(18., [1., 0., -2.5]).unwrap();
    let row = &frame[179 * 640 * 3..180 * 640 * 3];
    for (x, &rgb) in row.as_chunks::<3>().0.iter().enumerate() {
        let expected = if (373..560).contains(&x) { 255 } else { 0 };
        assert_eq!(rgb, [expected; 3], "column {x}");
    }
}

#[test]
fn model_edit_drives_projection_and_mask() {
    use cinecraft_core::{CoreError, Scene};
    let mut scene = Scene::control();
    scene.set_focal(36.).unwrap();
    for bad in [
        0.,
        -1.,
        f64::NAN,
        f64::INFINITY,
        f64::MAX,
        f64::MIN_POSITIVE,
    ] {
        assert_eq!(scene.set_focal(bad), Err(CoreError::InvalidFocal));
        assert_eq!(scene.camera().focal_mm, 36.);
    }
    assert_eq!(scene.center_px().unwrap(), [320., 180.]);
    assert!(scene.horizontal_fov_deg().unwrap() < 90.);
    // 640 px focal scale at depth 2 m gives a 320 px square.
    let frame = scene.render().unwrap();
    for (i, &rgb) in frame.as_chunks::<3>().0.iter().enumerate() {
        let inside = (160..480).contains(&(i % 640)) && (20..340).contains(&(i / 640));
        assert_eq!(rgb, [if inside { 255 } else { 0 }; 3]);
    }
}
