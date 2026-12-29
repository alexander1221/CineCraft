use cinecraft_app::{
    AppError::{ConflictId, State, Validation},
    Command, Session,
    history::{Edit::*, Snapshot},
};
use cinecraft_core::{
    graph::Kind,
    world::{
        ReparentMode::{KeepLocal, KeepWorld},
        Transform,
    },
};
fn start() -> Session {
    let mut s = Session::new(std::path::PathBuf::new());
    s.execute(Command::Create).unwrap();
    s
}
fn pose(x: f64) -> Transform {
    Transform::new([x, 0., -2.5], [0., 0., 0., 1.], 1.).unwrap()
}
fn check(s: &Session, v: u8, f: f64, undo: bool, redo: bool) {
    let d = s.document().unwrap();
    assert_eq!((d.can_undo(), d.can_redo()), (undo, redo));
    assert_eq!(d.current().camera().focal_mm, f);
    assert_eq!(matches!(d.current(), Snapshot::V1(_)), v == 1);
}
fn spatial(s: &Session) -> &cinecraft_app::history::Spatial {
    let Snapshot::V2(scene) = s.document().unwrap().current() else {
        panic!("expected v2")
    };
    scene
}
#[test]
fn h1_h4_no_op_and_failure_preserve_redo() {
    let mut s = start();
    check(&s, 1, 18., false, false);
    s.execute(Command::SetFocal(24.)).unwrap();
    check(&s, 1, 24., true, false);
    s.edit(AddGroup("A", None)).unwrap();
    check(&s, 2, 24., true, false);
    s.edit(Undo).unwrap();
    check(&s, 1, 24., true, true);
    s.edit(SetFocal(24.)).unwrap();
    s.edit(SetLocal("cube-1", pose(-0.))).unwrap();
    s.edit(Reparent("cube-1", None, KeepWorld)).unwrap();
    assert_eq!(s.edit(SetFocal(0.)), Err(Validation("focal_mm")));
    assert!(matches!(
        s.execute(Command::Open("unused.cinecraft".into())),
        Err(State)
    ));
    assert_eq!(s.edit(AddGroup("A", None)), Err(ConflictId));
    check(&s, 1, 24., true, true);
    s.edit(Redo).unwrap();
    check(&s, 2, 24., true, false);
    s.edit(Undo).unwrap();
    s.edit(SetFocal(36.)).unwrap();
    check(&s, 1, 36., true, false);
    assert_eq!(s.edit(Redo), Err(State));
    assert_eq!(s.edit(AddGroup("A", None)), Err(ConflictId));
    s.edit(Undo).unwrap();
    check(&s, 1, 24., true, true);
    s.edit(Undo).unwrap();
    check(&s, 1, 18., false, true);
}

#[test]
fn h3_evict_only_after_truncation() {
    for count in [32, 33] {
        let mut s = start();
        for i in 1..=count {
            s.edit(SetFocal((18 + i) as f64)).unwrap();
        }
        for i in 1..=32 {
            s.edit(Undo).unwrap();
            check(&s, 1, (18 + count - i) as f64, i < 32, true);
        }
        assert_eq!(s.edit(Undo), Err(State));
        for i in 1..=32 {
            s.edit(Redo).unwrap();
            check(&s, 1, (18 + count - 32 + i) as f64, true, i < 32);
        }
        assert_eq!(s.edit(Redo), Err(State));
        for _ in 0..31 {
            s.edit(Undo).unwrap();
        }
        s.edit(SetFocal(60.)).unwrap();
        check(&s, 1, 60., true, false);
        s.edit(Undo).unwrap();
        s.edit(Undo).unwrap();
        check(&s, 1, (18 + count - 32) as f64, false, true);
    }
}

fn branches() -> Session {
    let mut s = start();
    s.edit(AddGroup("A", None)).unwrap();
    s.edit(AddGroup("B", None)).unwrap();
    s.edit(Reparent("cube-1", Some("A"), KeepLocal)).unwrap();
    s.edit(SetLocal(
        "B",
        Transform::new([0.25, 0.125, 0.], [0., 0., 0., 1.], 1.).unwrap(),
    ))
    .unwrap();
    s.edit(AddCube("cube-2", Some("B"), pose(0.))).unwrap();
    s
}
#[test]
fn h2_delete_restore_and_branch() {
    let mut s = branches();
    let frame = spatial(&s).world().unwrap().render(18.).unwrap();
    assert_eq!(frame.iter().filter(|&&b| b == 255).count(), 34400 * 3);
    for id in ["B", "camera-1", "unknown"] {
        assert_eq!(s.edit(RemoveNode(id)), Err(Validation("id")));
    }
    s.edit(RemoveNode("cube-2")).unwrap();
    assert_eq!(s.edit(RemoveNode("cube-1")), Err(Validation("id")));
    assert_eq!(s.edit(AddGroup("cube-2", None)), Err(ConflictId));
    s.edit(RemoveNode("B")).unwrap();
    s.edit(Undo).unwrap();
    assert!(spatial(&s).nodes.contains_key("B"));
    assert!(!spatial(&s).nodes.contains_key("cube-2"));
    s.edit(Undo).unwrap();
    assert_eq!(spatial(&s).nodes["cube-2"].parent_id.as_deref(), Some("B"));
    assert_eq!(spatial(&s).world().unwrap().render(18.).unwrap(), frame);
    assert_eq!(s.edit(RemoveNode("B")), Err(Validation("id")));
    s.edit(Redo).unwrap();
    s.edit(Redo).unwrap();
    assert!(!spatial(&s).nodes.contains_key("B"));
    s.edit(Undo).unwrap();
    s.edit(Undo).unwrap();
    s.edit(RemoveNode("cube-1")).unwrap();
    assert_eq!(spatial(&s).nodes["cube-2"].kind, Kind::Cube);
    s.edit(Undo).unwrap();
    s.edit(SetFocal(24.)).unwrap();
    assert_eq!(s.edit(Redo), Err(State));
    assert!(spatial(&s).nodes.contains_key("cube-1"));
}

#[test]
fn h5_repeated_snapshots_preserve_bits() {
    let mut s = branches();
    let local =
        |x, sign| Transform::new([x, 0., -2.5], [0., 0., 0.6 * sign, 0.8 * sign], 0.5).unwrap();
    s.edit(SetLocal("cube-2", local(0.1, 1.))).unwrap();
    s.edit(Reparent("cube-2", Some("A"), KeepLocal)).unwrap();
    s.edit(SetLocal("cube-2", local(0.2, 1.))).unwrap();
    for _ in 0..100 {
        for (op, parent, x) in [
            (Undo, "A", 0.1_f64),
            (Undo, "B", 0.1),
            (Redo, "A", 0.1),
            (Redo, "A", 0.2),
        ] {
            s.edit(op).unwrap();
            let n = &spatial(&s).nodes["cube-2"];
            assert_eq!(n.parent_id.as_deref(), Some(parent));
            assert_eq!(
                n.local.translation().map(f64::to_bits),
                [x, 0., -2.5].map(f64::to_bits)
            );
            assert_eq!(
                n.local.rotation().map(f64::to_bits),
                [0., 0., 0.6, 0.8].map(f64::to_bits)
            );
            assert_eq!(n.local.scale().to_bits(), 0.5_f64.to_bits());
            if x == 0.1 {
                s.edit(SetLocal("cube-2", local(x, -1.))).unwrap();
            }
        }
    }
}

#[test]
fn reservation_survives_undo_eviction_and_exhaustion() {
    let mut s = start();
    for id in ["camera-1", "cube-1"] {
        assert_eq!(s.edit(AddGroup(id, None)), Err(ConflictId));
    }
    assert_eq!(
        s.edit(AddCube("new", Some("bad"), pose(0.))),
        Err(Validation("parent_id"))
    );
    s.edit(AddCube("new", None, pose(0.))).unwrap();
    s.edit(Undo).unwrap();
    check(&s, 1, 18., false, true);
    assert_eq!(s.edit(AddCube("new", None, pose(0.))), Err(ConflictId));
    s.edit(Redo).unwrap();
    s.edit(RemoveNode("new")).unwrap();
    for i in 0..4093 {
        let id = i.to_string();
        s.edit(AddGroup(&id, None)).unwrap();
        s.edit(RemoveNode(&id)).unwrap();
    }
    assert_eq!(s.edit(AddGroup("overflow", None)), Err(State));
    s.edit(Undo).unwrap();
    assert!(spatial(&s).nodes.contains_key("4092"));
    s.edit(Redo).unwrap();
    s.edit(SetFocal(36.)).unwrap();
    check(&s, 2, 36., true, false);
}

#[test]
fn h1_failed_world_preserves_both_directions() {
    let mut s = start();
    for (id, scale) in [("A", 1024.), ("B", 1. / 1024.)] {
        s.edit(AddGroup(id, None)).unwrap();
        s.edit(SetLocal(
            id,
            Transform::new([0.; 3], [0., 0., 0., 1.], scale).unwrap(),
        ))
        .unwrap();
    }
    s.edit(Reparent("cube-1", Some("A"), KeepLocal)).unwrap();
    s.edit(SetFocal(24.)).unwrap();
    s.edit(Undo).unwrap();
    assert_eq!(
        s.edit(Reparent("cube-1", Some("B"), KeepWorld)),
        Err(Validation("transform"))
    );
    check(&s, 2, 18., true, true);
    assert_eq!(spatial(&s).nodes["cube-1"].parent_id.as_deref(), Some("A"));
    s.edit(Redo).unwrap();
    check(&s, 2, 24., true, false);
    s.edit(Undo).unwrap();
    s.edit(Undo).unwrap();
    assert_eq!(spatial(&s).nodes["cube-1"].parent_id, None);
}

#[test]
fn failed_add_does_not_consume_id() {
    let mut s = start();
    for i in 1..16 {
        s.edit(AddCube(&i.to_string(), None, pose(0.))).unwrap();
    }
    assert_eq!(
        s.edit(AddCube("retry", None, pose(0.))),
        Err(Validation("scene"))
    );
    s.edit(RemoveNode("1")).unwrap();
    s.edit(AddCube("retry", None, pose(0.))).unwrap();
    assert!(spatial(&s).nodes.contains_key("retry"));
    for i in 0..111 {
        s.edit(AddGroup(&format!("g{i}"), None)).unwrap();
    }
    assert_eq!(s.edit(AddGroup("extra", None)), Err(Validation("scene")));
    s.edit(RemoveNode("g0")).unwrap();
    s.edit(AddGroup("extra", None)).unwrap();
    assert_eq!(s.edit(AddGroup("1", None)), Err(ConflictId));
}

#[test]
fn h4_open_and_publication_are_outside_history() {
    use std::fs;
    let dir = std::env::temp_dir().join(format!("CineCraft история {}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut s = Session::new(dir.clone());
    assert_eq!(s.edit(Undo), Err(State));
    fs::write(dir.join("bad.cinecraft"), b"{").unwrap();
    assert!(s.execute(Command::Open("bad.cinecraft".into())).is_err());
    assert!(!s.has_document());
    let mut source = Session::new(dir.clone());
    source.execute(Command::Create).unwrap();
    source
        .execute(Command::Save("ok.cinecraft".into()))
        .unwrap();
    s.execute(Command::Open("ok.cinecraft".into())).unwrap();
    check(&s, 1, 18., false, false);
    s.edit(AddGroup("A", None)).unwrap();
    s.edit(SetFocal(24.)).unwrap();
    s.edit(Undo).unwrap();
    s.execute(Command::Render("image.png".into())).unwrap();
    let image = dir.join("image.png");
    let bytes = fs::read(&image).unwrap();
    s.edit(Redo).unwrap();
    assert_eq!(fs::read(&image).unwrap(), bytes);
    fs::remove_file(&image).unwrap();
    s.edit(Undo).unwrap();
    s.edit(Undo).unwrap();
    check(&s, 1, 18., false, true);
    s.execute(Command::Save("copy.cinecraft".into())).unwrap();
    assert!(s.execute(Command::Save("copy.cinecraft".into())).is_err());
    s.edit(Redo).unwrap();
    s.edit(Redo).unwrap();
    check(&s, 2, 24., true, false);
    assert!(!image.exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn first_spatial_change_and_group_move_are_single_transitions() {
    let mut s = start();
    s.edit(SetLocal("cube-1", pose(0.1))).unwrap();
    check(&s, 2, 18., true, false);
    s.edit(Undo).unwrap();
    check(&s, 1, 18., false, true);
    s.edit(Redo).unwrap();
    assert_eq!(spatial(&s).nodes["cube-1"].local, pose(0.1));
    s.edit(AddGroup("G", None)).unwrap();
    s.edit(Reparent("cube-1", Some("G"), KeepLocal)).unwrap();
    s.edit(AddCube("other", Some("G"), pose(-0.1))).unwrap();
    s.edit(SetLocal("G", pose(1.))).unwrap();
    for x in [1.0, 0.0, 1.0] {
        let world = spatial(&s).world().unwrap();
        for (id, dx) in [("cube-1", 0.1), ("other", -0.1)] {
            assert_eq!(world.get(id).unwrap().translation()[0], x + dx);
        }
        if x == 1. {
            s.edit(Undo).unwrap();
        } else {
            s.edit(Redo).unwrap();
        }
    }
}
