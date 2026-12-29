use cinecraft_core::graph::{
    Graph,
    GraphError::*,
    Kind::{Cube, Group},
    Node, validate_new_id,
};

fn cube<'a>(id: &'a str, parent_id: Option<&'a str>) -> Node<'a> {
    Node {
        id,
        parent_id,
        kind: Cube,
    }
}
fn group<'a>(id: &'a str, parent_id: Option<&'a str>) -> Node<'a> {
    Node {
        id,
        parent_id,
        kind: Group,
    }
}

#[test]
fn m5_all_orders() {
    let expected = [
        cube("cube-2", Some("B")),
        cube("cube-1", Some("A")),
        group("A", None),
        group("B", None),
    ];
    let mut nodes = expected;
    for i in 0..4 {
        nodes.swap(0, i);
        for j in 1..4 {
            nodes.swap(1, j);
            for k in 2..4 {
                nodes.swap(2, k);
                let graph = Graph::build("camera-1", &nodes).unwrap();
                assert_eq!(graph.order().len(), 4);
                assert_eq!(graph.index("camera-1"), None);
                for node in expected {
                    let index = graph.index(node.id).unwrap();
                    assert_eq!(nodes[index], node);
                    let rank = |idx| graph.order().iter().position(|&n| n == idx).unwrap();
                    let position = rank(index);
                    if let Some(parent) = node.parent_id {
                        assert!(rank(graph.index(parent).unwrap()) < position);
                    }
                }
                nodes.swap(2, k);
            }
            nodes.swap(1, j);
        }
        nodes.swap(0, i);
    }
}

#[test]
fn identity() {
    let c = cube("c", None);
    for bad in ["", " \t", "\u{2003}"] {
        assert_eq!(validate_new_id(bad), Err(InvalidId));
        assert_eq!(Graph::build(bad, &[c]).unwrap_err(), InvalidId);
        assert_eq!(
            Graph::build("cam", &[cube(bad, None)]).unwrap_err(),
            InvalidId
        );
    }
    for other in [group("cam", None), cube("cam", None), group("c", None), c] {
        assert_eq!(Graph::build("cam", &[c, other]).unwrap_err(), InvalidId);
    }
    let boundary = "я".repeat(64);
    let long = format!("{boundary}a");
    assert_eq!(validate_new_id(&boundary), Ok(()));
    assert_eq!(validate_new_id(&long), Err(InvalidId));
    let nodes = [
        cube("é", Some(&long)),
        group(&long, None),
        group("e\u{301}", None),
        c,
        group("C", None),
        group(" c ", None),
    ];
    let graph = Graph::build("cam", &nodes).unwrap();
    for (i, n) in nodes.iter().enumerate() {
        assert_eq!(graph.index(n.id), Some(i));
    }
}

#[test]
fn invalid_components() {
    let c = cube("c", None);
    for parent in ["missing", "cam", "c", "A", ""] {
        assert_eq!(
            Graph::build("cam", &[c, group("A", Some(parent))]).unwrap_err(),
            InvalidParent
        );
    }
    let cycle = [group("A", Some("B")), group("B", Some("A"))];
    for root in [c, cube("c", Some("A"))] {
        assert_eq!(
            Graph::build("cam", &[root, cycle[0], cycle[1]]).unwrap_err(),
            InvalidParent
        );
    }
}

#[test]
fn depth_includes_root_and_leaf() {
    let ids: Vec<_> = (0..17).map(|i| i.to_string()).collect();
    for depth in [16, 17] {
        let mut nodes = vec![cube("leaf", Some(&ids[0]))];
        for i in 0..depth - 1 {
            nodes.push(group(
                &ids[i],
                (i < depth - 2).then_some(ids[i + 1].as_str()),
            ));
        }
        let result = Graph::build("cam", &nodes);
        if depth == 16 {
            assert!(result.is_ok());
        } else {
            assert_eq!(result.unwrap_err(), InvalidParent);
        }
    }
}

#[test]
fn limits_include_camera() {
    let ids: Vec<_> = (0..128).map(|i| i.to_string()).collect();
    for (cubes, groups, valid) in [
        (0, 1, false),
        (1, 0, true),
        (16, 0, true),
        (17, 0, false),
        (1, 126, true),
        (1, 127, false),
        (16, 111, true),
        (16, 112, false),
    ] {
        let nodes: Vec<_> = ids
            .iter()
            .take(cubes + groups)
            .enumerate()
            .map(|(i, id)| {
                if i < cubes {
                    cube(id, None)
                } else {
                    group(id, None)
                }
            })
            .collect();
        let result = Graph::build("cam", &nodes);
        if valid {
            assert!(result.is_ok());
        } else {
            assert_eq!(result.unwrap_err(), InvalidCount);
        }
    }
}

#[test]
fn compare_with_parent_chains() {
    // Четыре группы и куб. У каждого шесть вариантов, включая корень.
    let ids = ["A", "B", "C", "D", "leaf"];
    for mut code in 0..6_usize.pow(5) {
        let parents = ids.map(|_| {
            let digit = code % 6;
            code /= 6;
            digit
        });
        let valid = (0..5).all(|mut current| {
            let mut seen = [false; 5];
            loop {
                if seen[current] {
                    return false;
                }
                seen[current] = true;
                match parents[current] {
                    5 => return true,
                    4 => return false,
                    next => current = next,
                }
            }
        });
        let nodes = std::array::from_fn::<_, 5, _>(|i| Node {
            id: ids[i],
            kind: if i == 4 { Cube } else { Group },
            parent_id: ids.get(parents[i]).copied(),
        });
        assert_eq!(Graph::build("cam", &nodes).is_ok(), valid, "{parents:?}");
    }
}
