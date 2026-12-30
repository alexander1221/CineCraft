//! G11. Отдельный процесс для каждой комбинации, без кодирования PNG.
use cinecraft_core::{
    graph::{Kind, Node},
    world::{Transform, World},
};
use std::{hint::black_box, time::Instant};

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let n: usize = args[1].parse().unwrap();
    let deep = args[2] == "deep";
    let groups = if args[2] == "bare" { 0 } else { 127 - n };
    let ids: Vec<_> = (0..groups)
        .map(|i| format!("group-{:03}", i + 1))
        .chain((1..=n).map(|i| format!("cube-{i}")))
        .collect();
    let entries: Vec<_> = ids
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let (kind, parent_id, pos) = if i < groups {
                let p = if deep && (1..15).contains(&i) {
                    Some(ids[i - 1].as_str())
                } else {
                    None
                };
                (Kind::Group, p, [0.; 3])
            } else {
                let j = i - groups;
                let p = if deep { Some(ids[14].as_str()) } else { None };
                let pos = match args[3].as_str() {
                    "spread" => [
                        ((j % 4) as f64 - 1.5) * 1.5,
                        ((j / 4) as f64 - 1.5) * 1.5,
                        -8.,
                    ],
                    "overlap" => [0., 0., -8.],
                    "behind" => [0., 0., 8.],
                    _ => panic!(),
                };
                (Kind::Cube, p, pos)
            };
            (
                Node {
                    id,
                    parent_id,
                    kind,
                },
                Transform::new(pos, [0., 0., 0., 1.], 1.).unwrap(),
            )
        })
        .collect();
    let world = World::build("camera-1", &entries).unwrap();
    for _ in 0..35 {
        let start = Instant::now();
        let frame = black_box(world.render(18.).unwrap());
        let ns = start.elapsed().as_nanos();
        assert_eq!(frame.iter().any(|&v| v != 0), args[3] != "behind");
        println!("{ns}");
    }
}
