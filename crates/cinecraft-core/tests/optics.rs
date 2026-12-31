use cinecraft_core::optics::{Projection::*, *};
fn wide() -> Ratio {
    Ratio::new([16, 9]).unwrap()
}
fn control(f: f64) -> Geometry {
    Optics::legacy(f).unwrap().evaluate(wide(), None).unwrap()
}

#[test]
fn c1_to_c4_and_c8() {
    // Exact ratios, decimal atan by half-angle reduction and alternating series.
    let a = (
        [90., 58.715507085582544],
        [std::f64::consts::FRAC_PI_4, 0.5123894603107377],
    );
    let b = (
        [53.13010235415598, 31.41727565803149],
        [0.4636476090008061, 0.2741674511196588],
    );
    let c = (
        [67.38013505195957, 41.11209043916693],
        [0.5880026035475675, 0.35877067027057225],
    );
    let full = [36., 24.];
    let film = [36., 20.25];
    let small = [24., 13.5];
    for (sensor, record, f, window, scale, uv, (degrees, atan)) in [
        (full, full, 18., film, 320., [352., 164.], a),
        (full, film, 18., film, 320., [352., 164.], a),
        (full, full, 36., film, 640., [384., 148.], b),
        (small, small, 12., small, 320., [352., 164.], a),
        (
            [48., 18.],
            [48., 18.],
            32.,
            [32., 18.],
            640.,
            [384., 148.],
            b,
        ),
        (full, small, 18., small, 480., [368., 156.], c),
    ] {
        let lens = Optics::new(sensor, record, f).unwrap();
        let g = lens.evaluate(wide(), None).unwrap();
        assert_eq!(g.window_mm(), window);
        assert_eq!(g.focal_px(), scale);
        assert_eq!(g.project([0.25, 0.125, -2.5]), Ok(Projected(uv)));
        for i in 0..2 {
            let right = degrees[i] == 90.;
            assert!((g.fov_deg()[i] - degrees[i]).abs() <= if right { 6e-14 } else { 3.3e-13 });
            assert!(
                (window[i] / 2. / f)
                    .atan()
                    .to_bits()
                    .abs_diff(atan[i].to_bits())
                    <= if right { 1 } else { 2 }
            );
        }
        let large = lens.evaluate(wide(), Some([1280, 720])).unwrap();
        assert_eq!(
            large.project([0.25, 0.125, -2.5]),
            Ok(Projected(uv.map(|n| 2. * n)))
        );
        assert_eq!(large.fov_deg(), g.fov_deg());
    }
}

#[test]
fn r1() {
    assert_eq!(Ratio::new([32, 18]).unwrap(), wide());
    assert_eq!(Ratio::new([u32::MAX; 2]).unwrap().pair(), [1, 1]);
    assert_ne!(Ratio::new([178, 100]).unwrap(), wide());
    let lens = Optics::legacy(18.).unwrap();
    for size in [
        [513, 513],
        [360, 640],
        [641, 359],
        [1195, 500],
        [4096, 2048],
        [2048, 4096],
        [4095, 2048],
    ] {
        let ratio = Ratio::new(size).unwrap();
        let g = lens.evaluate(ratio, Some(size)).unwrap();
        assert_eq!(g.viewport(), [0, 0, size[0], size[1]]);
        assert_eq!(g.center_px(), size.map(|n| n as f64 / 2.));
        if size[0] == 641 || size[0] == 4095 {
            assert_eq!(ratio.preview(), size);
        }
    }
    for size in [[4096, 2049], [4097, 1], [0, 1], [u32::MAX, 1]] {
        for pair in [size, [size[1], size[0]]] {
            assert!(Ratio::new(pair).is_err());
            assert!(!valid_size(pair));
        }
    }
    let square = Ratio::new([1, 1]).unwrap();
    assert_eq!(
        lens.evaluate(square, Some([640, 360])),
        Err(Error::Mismatch)
    );
    assert_eq!(lens.evaluate(square, Some([3000; 2])), Err(Error::Size));
    assert_eq!(
        lens.evaluate(Ratio::new([241, 1]).unwrap(), Some([4097, 17])),
        Err(Error::Size)
    );
}

#[test]
fn limits() {
    for bad in [
        1f64.next_down(),
        1e-20,
        2000f64.next_up(),
        f64::NAN,
        f64::INFINITY,
        -0.,
    ] {
        assert!(Optics::open_gate([36., 24.], bad).is_err());
        assert!(Optics::open_gate([bad, 24.], 18.).is_err());
        assert!(Optics::new([36., 24.], [36., bad], 18.).is_err());
    }
    assert!(Optics::new([36., 24.], [36f64.next_up(), 24.], 18.).is_err());
    assert!(Optics::open_gate([1., 1000f64.next_up()], 18.).is_err());
    for f in [1., 18.125, 2000.] {
        let g = Optics::open_gate([1000., 1.], f)
            .unwrap()
            .evaluate(Ratio::new([1, 4096]).unwrap(), None)
            .unwrap();
        assert_eq!(g.window_mm(), [1. / 4096., 1.]);
        assert_eq!(g.focal_px(), 4096. * f);
    }
    for w in [36f64.next_down(), 36., 36f64.next_up()] {
        let g = Optics::open_gate([w, 20.25], 18.)
            .unwrap()
            .evaluate(wide(), None)
            .unwrap();
        assert_eq!(g.window_mm()[0], w.min(36.));
    }
}

#[test]
fn b03_b04() {
    let tiny = f64::from_bits(1);
    assert_eq!(
        control(0.028125).project([tiny, 0., -tiny]),
        Ok(Projected([320.5, 180.]))
    );
    let g = control(18.);
    for z in [0., -0., 1.] {
        assert_eq!(g.project([0., 0., z]), Ok(NonpositiveDepth));
    }
    assert_eq!(g.project([0., 1., -tiny]), Ok(Unrepresentable));
    assert_eq!(g.project([1., 0., -1.]), Ok(Projected([640., 180.])));
    assert_eq!(g.project([-2., 1., -1.]), Ok(Projected([-320., -140.])));
    assert!(g.project([f64::NAN, 0., -1.]).is_err());
    assert_eq!(g.project([-1., 0., -1.]), Ok(Projected([0., 180.])));
}
#[test]
fn b12() {
    let huge = 2f64.powi(1014);
    let lens = Optics::legacy(huge).unwrap();
    for (width, bits) in [(640, 0x7f91c71c71c71c72), (1280, 0x7fa1c71c71c71c72)] {
        let g = lens
            .evaluate(wide(), Some([width, width * 9 / 16]))
            .unwrap();
        assert_eq!(g.focal_px().to_bits(), bits);
        assert_eq!(
            g.project([1024., 0., -1024.]),
            Ok(Projected([g.focal_px(), 180. * (width as f64 / 640.)]))
        );
    }
    assert!(lens.evaluate(Ratio::new([1, 1]).unwrap(), None).is_err());
    for bad in [1e-20, f64::MAX, 0., f64::NAN] {
        assert!(Optics::legacy(bad).is_err());
    }
}

#[test]
fn exact_presets() {
    for (name, size) in SENSORS {
        let lens = Optics::open_gate(size, 18.).unwrap();
        assert_eq!(lens, Optics::new(size, size, 18.).unwrap());
        assert_eq!(lens.sensor_preset(), name);
        assert_eq!(lens.sensor_mm(), size);
        assert_eq!(lens.recording_mm(), size);
        assert_eq!(
            Optics::open_gate([size[0].next_up(), size[1]], 18.)
                .unwrap()
                .sensor_preset(),
            "custom"
        );
    }
    for n in LENSES {
        let f = f64::from(n);
        assert_eq!(
            control(f),
            Optics::open_gate([36., 20.25], f)
                .unwrap()
                .evaluate(wide(), None)
                .unwrap()
        );
        assert_eq!(Optics::legacy(f).unwrap().lens_mm(), Some(n));
        assert_eq!(Optics::legacy(f.next_down()).unwrap().lens_mm(), None);
    }
    for (name, pair) in FORMATS {
        assert_eq!(Ratio::new(pair).unwrap().preset(), Some(name));
    }
    assert_eq!(Ratio::new([178, 100]).unwrap().preset(), None);
}

#[test]
fn exact_products() {
    // W*9 > H*16, хотя оба произведения совпадают после округления.
    let lens = Optics::open_gate([36.00000000000029, 20.250000000000163], 18.).unwrap();
    assert_eq!(
        lens.evaluate(wide(), None).unwrap().focal_px(),
        319.99999999999744
    );
    // Два округления B-12 дают на один ulp меньше, чем одно.
    let f = 2f64.powi(1014).next_down();
    let lens = Optics::legacy(f).unwrap();
    let g = lens.evaluate(wide(), Some([656, 369])).unwrap();
    assert_eq!(g.focal_px().to_bits(), 0x7f9238e38e38e38d);
    assert_eq!(lens.focal_mm().to_bits(), f.to_bits());
}

#[test]
fn single_rounding() {
    // 320/(2^52+1) после почти полного сокращения.
    assert_eq!(
        control(18.).project([-1., 0., -1f64.next_up()]),
        Ok(Projected([f64::from_bits(0x3d33ffffffffffff), 180.]))
    );
    // F=1. Половина ulp при 320 равна 2^-45.
    let g = control(0.05625);
    for (n, steps) in [(1., 0), (3., 2), (5., 2)] {
        assert_eq!(
            g.project([n * 2f64.powi(-45), 0., -1.]),
            Ok(Projected([f64::from_bits(320f64.to_bits() + steps), 180.]))
        );
    }
}
