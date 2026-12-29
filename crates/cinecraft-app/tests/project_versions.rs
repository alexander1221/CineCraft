use cinecraft_app::{
    AppError::{Conflict, ConflictId, UnsupportedVersion, Validation},
    Command, Session,
    history::{Edit::*, Snapshot},
};
use cinecraft_core::world::{ReparentMode::KeepLocal, Transform};
use std::{fs, path::PathBuf};
const V1: &str = r#"{"version":1,"camera":{"id":"é","position_m":[0,0,0],"sensor_mm":[36,20.25],"focal_mm":18},"cube":{"id":"é","center_m":[0,0,-2.5],"side_m":1}}"#;
const V2: &str = r#"{"camera":{"id":"cam","position_m":[0,0,0],"sensor_mm":[36,20.25],"focal_mm":18},"nodes":[{"id":"child","kind":"cube","parent_id":"A","side_m":1,"transform":{"translation_m":[0,0,-2.5],"rotation_xyzw":[0,0,0,1],"scale":1}},{"id":"A","kind":"group","parent_id":null,"transform":{"translation_m":[0,0,0],"rotation_xyzw":[0,0,0,1],"scale":1}}],"version":2}"#;
struct Dir(PathBuf);
impl Dir {
    fn new(name: &str) -> Self {
        let p =
            std::env::temp_dir().join(format!("CineCraft версии {name} {}", std::process::id()));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn session(&self) -> Session {
        Session::new(self.0.clone())
    }
    fn input(&self, text: &str) {
        fs::write(self.0.join("in.cinecraft"), text).unwrap();
    }
    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.0.join(name)).unwrap()
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn save(s: &mut Session, name: &str) {
    s.execute(Command::Save(name.into())).unwrap();
}
#[test]
fn g13_limits_and_atomic_growth() {
    for (base, key, limit) in [(V1, "é", 65536), (V2, "child", 1048576)] {
        let d = Dir::new(&limit.to_string());
        let id = format!("{key}{}", "x".repeat(limit - base.len()));
        let text = base.replace(key, &id);
        assert_eq!(text.len(), limit);
        let mut s = d.session();
        d.input(&(text.clone() + " "));
        assert_eq!(s.open_project("in.cinecraft"), Err(Validation("file")));
        d.input(&text);
        s.open_project("in.cinecraft").unwrap();
        s.edit(SetFocal(19.)).unwrap();
        s.edit(Undo).unwrap();
        assert_eq!(
            s.edit(SetFocal(18.000000000000004)),
            Err(Validation("scene"))
        );
        assert!(s.document().unwrap().can_redo());
        assert!(!s.document().unwrap().can_undo());
        assert_eq!(s.document().unwrap().current().camera().focal_mm, 18.);
        save(&mut s, "copy.cinecraft");
        assert_eq!(d.read("copy.cinecraft").len(), limit);
        assert_eq!(d.read("in.cinecraft"), text);
        let mut reopened = d.session();
        reopened.open_project("copy.cinecraft").unwrap();
        assert!(!reopened.document().unwrap().can_undo());
        if limit == 65536 {
            s.edit(AddGroup("A", None)).unwrap();
            save(&mut s, "v2.cinecraft");
            s.edit(Undo).unwrap();
            save(&mut s, "back.cinecraft");
            assert_eq!(d.read("back.cinecraft").len(), limit);
            s.edit(Redo).unwrap();
            let mut fresh = d.session();
            fresh.open_project("v2.cinecraft").unwrap();
            fresh.edit(Reparent(&id, Some("A"), KeepLocal)).unwrap();
        } else {
            assert_eq!(s.edit(AddGroup("R", None)), Err(Validation("scene")));
            // null занимает на байт больше, чем "A". Сначала освободим место.
            assert_eq!(
                s.edit(Reparent(&id, None, KeepLocal)),
                Err(Validation("scene"))
            );
            s.edit(SetLocal(
                &id,
                Transform::new([0.; 3], [0., 0., 0., 1.], 1.).unwrap(),
            ))
            .unwrap();
            s.edit(Reparent(&id, None, KeepLocal)).unwrap();
            s.edit(RemoveNode("A")).unwrap();
            s.edit(AddGroup("R", None)).unwrap();
        }
    }
}

#[test]
fn strict_schema_and_version_priority() {
    let d = Dir::new("schema");
    let mut s = d.session();
    for bad in [
        V2.replace("\"parent_id\":null,", ""),
        V2.replace("\"kind\":\"group\"", "\"kind\":\"group\",\"side_m\":1"),
        V2.replace("\"side_m\":1,", ""),
        V2.replace("\"scale\":1", "\"scale\":1,\"scale\":1"),
        V2.replace("\"scale\":1", "\"scale\":1,\"world\":[]"),
        V2.replace("\"id\":\"child\"", "\"id\":\"child\",\"id\":\"child\""),
        V2.replace("\"version\":2", "\"version\":2,\"can_undo\":false"),
        V2.replace(
            r#"{"translation_m":[0,0,0],"rotation_xyzw":[0,0,0,1],"scale":1}"#,
            "[[0,0,0],[0,0,0,1],1]",
        ),
        V2.replace(
            r#"{"id":"cam","position_m":[0,0,0],"sensor_mm":[36,20.25],"focal_mm":18}"#,
            r#"["cam",[0,0,0],[36,20.25],18]"#,
        ),
        V2[..V2.len() - 1].to_owned(),
    ] {
        d.input(&bad);
        assert_eq!(
            s.open_project("in.cinecraft"),
            Err(Validation("file")),
            "{bad}"
        );
    }
    for bad in [
        V2.replace("\"child\"", "\"A\""),
        V2.replace("\"child\"", "\"cam\""),
        V2.replace("\"parent_id\":null", "\"parent_id\":\"A\""),
        V2.replace("\"scale\":1", "\"scale\":0"),
        V2.replace("\"side_m\":1", "\"side_m\":2"),
        V2.replace("20.25", "22"),
    ] {
        d.input(&bad);
        assert_eq!(s.open_project("in.cinecraft"), Err(Validation("scene")));
    }
    for bad in [
        r#"{"version":1,"version":2}"#,
        r#"{"version":2.0}"#,
        "{}",
        r#"{"version":-1}"#,
    ] {
        d.input(bad);
        assert_eq!(s.open_project("in.cinecraft"), Err(Validation("version")));
    }
    d.input(r#"{"nodes":false,"version":4294967295}"#);
    assert_eq!(s.open_project("in.cinecraft"), Err(UnsupportedVersion));
    d.input(V2);
    assert!(matches!(
        s.execute(Command::Open("in.cinecraft".into())),
        Err(UnsupportedVersion)
    ));
    s.open_project("in.cinecraft").unwrap();
    assert_eq!(s.edit(AddGroup("A", None)), Err(ConflictId));
    assert_eq!(s.edit(AddGroup("cam", None)), Err(ConflictId));
    assert_eq!(s.edit(AddGroup("child", None)), Err(ConflictId));
}

#[test]
fn h4_h6_m6_sorted_canonical_copies() {
    let d = Dir::new("copies");
    d.input(V2);
    let mut s = d.session();
    s.open_project("in.cinecraft").unwrap();
    let w = 1. + 2f64.powi(-43);
    let local = Transform::new([0.1, -0., -2.5], [-0., 0., 0., -w], 1.).unwrap();
    s.edit(SetLocal("child", local)).unwrap();
    save(&mut s, "first.cinecraft");
    let bytes = d.read("first.cinecraft");
    let json: serde_json::Value = serde_json::from_str(&bytes).unwrap();
    assert_eq!(json["nodes"][0]["id"], "A");
    assert_eq!(json["nodes"][1]["transform"]["rotation_xyzw"][3], w);
    assert!(!bytes.contains("-0.0"));
    assert_eq!(json.as_object().unwrap().len(), 3);
    s.edit(Undo).unwrap();
    assert!(matches!(
        s.execute(Command::Save("first.cinecraft".into())),
        Err(Conflict)
    ));
    s.edit(Redo).unwrap();
    assert_eq!(d.read("first.cinecraft"), bytes);
    let mut next = d.session();
    next.open_project("first.cinecraft").unwrap();
    save(&mut next, "second.cinecraft");
    assert_eq!(d.read("second.cinecraft"), bytes);
    let mut last = d.session();
    last.open_project("second.cinecraft").unwrap();
    let Snapshot::V2(scene) = last.document().unwrap().current() else {
        panic!()
    };
    assert_eq!(scene.nodes["child"].local, local);
    assert!(!last.document().unwrap().can_undo());
    last.edit(Reparent("child", None, KeepLocal)).unwrap();
    last.edit(RemoveNode("A")).unwrap();
    save(&mut last, "simple.cinecraft");
    assert_eq!(last.edit(AddGroup("A", None)), Err(ConflictId));
    let mut simple = d.session();
    simple.open_project("simple.cinecraft").unwrap();
    assert!(matches!(
        simple.document().unwrap().current(),
        Snapshot::V2(_)
    ));
    simple.edit(AddGroup("A", None)).unwrap();
}

#[test]
fn shortest_focal_and_bitwise_reopen() {
    let d = Dir::new("focal");
    for (i, token) in [
        "12e5",
        "1e-8",
        "18.000000000000004",
        "1.7976931348623157e305",
        "12345678901234567",
        "1e100",
    ]
    .iter()
    .enumerate()
    {
        let base = V1.replace(":18}", &format!(":{token}}}"));
        let text = base.replace("é", &format!("é{}", "y".repeat(65536 - base.len())));
        d.input(&text);
        let mut s = d.session();
        s.open_project("in.cinecraft").unwrap();
        let name = format!("{i}.cinecraft");
        save(&mut s, &name);
        let mut next = d.session();
        next.open_project(&name).unwrap();
        assert_eq!(
            next.document()
                .unwrap()
                .current()
                .camera()
                .focal_mm
                .to_bits(),
            token.parse::<f64>().unwrap().to_bits()
        );
    }
}

#[test]
fn m5_h6_files_and_history_are_independent() {
    let d = Dir::new("M5");
    let source = include_str!("../../../specs/002-scene-core/contracts/project.md")
        .split("~~~json")
        .last()
        .unwrap()
        .split("~~~")
        .next()
        .unwrap();
    let mut fixture: serde_json::Value = serde_json::from_str(source).unwrap();
    let mut reference = None;
    for i in 0..3 {
        let mut s = d.session();
        let input = serde_json::to_string(&fixture).unwrap();
        d.input(&input);
        s.open_project("in.cinecraft").unwrap();
        s.edit(RemoveNode("cube-2")).unwrap();
        s.edit(Undo).unwrap();
        let file = format!("copy{i}.cinecraft");
        let png = format!("frame{i}.png");
        save(&mut s, &file);
        s.execute(Command::Render(png.clone())).unwrap();
        let copy = d.read(&file);
        let pixels = fs::read(d.0.join(&png)).unwrap();
        if let Some((bytes, frame)) = &reference {
            assert_eq!(bytes, &copy);
            assert_eq!(frame, &pixels);
        } else {
            reference = Some((copy.clone(), pixels.clone()));
        }
        s.edit(Redo).unwrap();
        s.edit(Undo).unwrap();
        assert_eq!(copy, d.read(&file));
        assert_eq!(pixels, fs::read(d.0.join(&png)).unwrap());
        assert_eq!(d.read("in.cinecraft"), input);
        let mut fresh = d.session();
        fresh.open_project(&file).unwrap();
        assert!(!fresh.document().unwrap().can_undo());
        let Snapshot::V2(scene) = fresh.document().unwrap().current() else {
            panic!()
        };
        let world = scene.world().unwrap();
        assert_eq!(world.center_px("cube-2", 18.).unwrap(), Some([352., 164.]));
        assert_eq!(
            world
                .render(18.)
                .unwrap()
                .iter()
                .filter(|&&b| b == 255)
                .count(),
            34400 * 3
        );
        fs::remove_file(d.0.join(&png)).unwrap();
        fs::remove_file(d.0.join(&file)).unwrap();
        s.edit(Redo).unwrap();
        s.edit(Undo).unwrap();
        assert!(!d.0.join(&file).exists() && !d.0.join(&png).exists());
        let nodes = fixture["nodes"].as_array_mut().unwrap();
        if i == 0 {
            nodes.reverse();
        } else {
            nodes.swap(1, 2);
        }
    }
}

#[test]
fn reject_invalid_counts_before_open() {
    let d = Dir::new("counts");
    let mut s = d.session();
    let mut fixture: serde_json::Value = serde_json::from_str(V2).unwrap();
    let cube = fixture["nodes"][0].clone();
    let group = fixture["nodes"][1].clone();
    for (cubes, groups) in [(0, 1), (17, 1), (1, 127)] {
        let mut nodes = vec![group.clone()];
        for i in 1..groups {
            let mut n = group.clone();
            n["id"] = format!("g{i}").into();
            nodes.push(n);
        }
        for i in 0..cubes {
            let mut n = cube.clone();
            n["id"] = format!("c{i}").into();
            nodes.push(n);
        }
        fixture["nodes"] = nodes.into();
        d.input(&fixture.to_string());
        assert_eq!(s.open_project("in.cinecraft"), Err(Validation("scene")));
        assert!(!s.has_document());
    }
}
