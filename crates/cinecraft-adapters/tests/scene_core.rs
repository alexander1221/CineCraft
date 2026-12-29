//! Только stdio, без вызова реализации диспетчера.
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Command, Stdio},
};

fn run(root: &Path, mcp: bool, extended: bool, steps: &[(&str, Value)]) -> Vec<Value> {
    let mut command = Command::new(if mcp {
        env!("CARGO_BIN_EXE_cinecraft-mcp")
    } else {
        env!("CARGO_BIN_EXE_cinecraft-cli")
    });
    command.arg("--root").arg(root);
    if extended {
        command.arg("--scene-core");
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut read = || serde_json::from_str::<Value>(&lines.next().unwrap().unwrap()).unwrap();
    if mcp {
        writeln!(input,"{}",json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-03-26","clientInfo":{"name":"check","version":"1"},"capabilities":{}}})).unwrap();
        assert_eq!(read()["result"]["protocolVersion"], "2025-03-26");
        writeln!(
            input,
            "{}",
            json!({"jsonrpc":"2.0","method":"notifications/initialized"})
        )
        .unwrap();
    }
    let mut rows = vec![];
    for (i, (op, args)) in steps.iter().enumerate() {
        let req = if !mcp {
            json!({"op":op,"args":args})
        } else if *op == "tools/list" {
            json!({"jsonrpc":"2.0","id":i+1,"method":op})
        } else {
            json!({"jsonrpc":"2.0","id":i+1,"method":"tools/call","params":{"name":op,"arguments":args}})
        };
        writeln!(input, "{req}").unwrap();
        let reply = read();
        if mcp {
            assert_eq!(reply["id"], i + 1);
        }
        if mcp && *op != "tools/list" {
            let result = &reply["result"];
            let body: Value =
                serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
            rows.push(if result["isError"].as_bool().unwrap() {
                json!({"error":body})
            } else {
                json!({"result":body})
            });
        } else {
            rows.push(reply);
        }
    }
    drop(input);
    let fail = !mcp && rows.iter().any(|r| r.get("error").is_some());
    assert_eq!(child.wait().unwrap().code(), Some(i32::from(fail)));
    rows
}
fn both(steps: &[(&str, Value)]) -> Vec<Value> {
    let cli = run(Path::new("."), false, true, steps);
    assert_eq!(cli, run(Path::new("."), true, true, steps));
    cli
}
#[test]
fn profiles_and_schemas() {
    let expected = [
        ("create", ""),
        ("inspect", ""),
        ("set_focal", "focal_mm"),
        ("render", "file"),
        ("save", "file"),
        ("open", "file"),
        ("add_group", "id parent_id"),
        ("add_cube", "id parent_id transform"),
        ("remove_node", "id"),
        ("set_local", "id transform"),
        ("reparent", "id parent_id mode"),
        ("undo", ""),
        ("redo", ""),
    ];
    for extended in [false, true] {
        let rows = run(Path::new("."), true, extended, &[("tools/list", json!({}))]);
        let tools = rows[0]["result"]["tools"].as_array().unwrap();
        assert_eq!(tools.len(), if extended { 13 } else { 6 });
        for (name, fields) in &expected[..tools.len()] {
            let schema = &tools.iter().find(|t| t["name"] == *name).unwrap()["inputSchema"];
            assert_eq!(schema["additionalProperties"], false);
            let props = schema["properties"].as_object().unwrap();
            assert_eq!(props.len(), fields.split_whitespace().count());
            let required = schema["required"]
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or_default();
            assert_eq!(required.len(), props.len());
            for field in fields.split_whitespace() {
                assert!(required.contains(&json!(field)));
                let p = &props[field];
                match field {
                    "transform" => {
                        assert_eq!(p["additionalProperties"], false);
                        assert_eq!(p["required"].as_array().unwrap().len(), 3);
                        for (key, n) in [("translation_m", 3), ("rotation_xyzw", 4)] {
                            assert_eq!(p["properties"][key]["minItems"], n);
                            assert_eq!(p["properties"][key]["maxItems"], n);
                        }
                    }
                    "parent_id" => assert_eq!(p["type"], json!(["string", "null"])),
                    "mode" => assert_eq!(p["enum"], json!(["keep_local", "keep_world"])),
                    "focal_mm" => assert_eq!(p["type"], "number"),
                    _ => assert_eq!(p["type"], "string"),
                }
            }
        }
    }
    let legacy = run(
        Path::new("."),
        false,
        false,
        &[
            ("create", json!({})),
            ("undo", json!({})),
            ("inspect", json!({})),
        ],
    );
    assert_eq!(legacy[1]["error"]["field"], "op");
    assert!(legacy[2]["result"].get("can_undo").is_none());
}
#[test]
fn h4_flags_and_diagnostics() {
    let inspect = ("inspect", json!({}));
    let a = ("add_group", json!({"id":"A","parent_id":null}));
    let focus = ("set_focal", json!({"focal_mm":24}));
    let r = both(&[
        ("create", json!({})),
        inspect.clone(),
        focus.clone(),
        inspect.clone(),
        a.clone(),
        inspect.clone(),
        ("undo", json!({})),
        inspect.clone(),
        focus,
        (
            "set_local",
            json!({"id":"cube-1","transform":{"translation_m":[0,0,-2.5],"rotation_xyzw":[0,0,0,-1],"scale":1}}),
        ),
        ("set_focal", json!({"focal_mm":0})),
        ("open", json!({"file":"x.cinecraft"})),
        a,
        inspect.clone(),
        ("redo", json!({})),
        inspect.clone(),
        ("undo", json!({})),
        ("set_focal", json!({"focal_mm":36})),
        inspect,
        ("redo", json!({})),
    ]);
    for (i, v, f, u, d) in [
        (1, 1, 18., false, false),
        (3, 1, 24., true, false),
        (5, 2, 24., true, false),
        (7, 1, 24., true, true),
        (13, 1, 24., true, true),
        (15, 2, 24., true, false),
        (18, 1, 36., true, false),
    ] {
        let view = &r[i]["result"];
        assert_eq!(view["scene"]["version"], v);
        assert_eq!(view["scene"]["camera"]["focal_mm"], f);
        assert_eq!(view["can_undo"], u);
        assert_eq!(view["can_redo"], d);
        assert_eq!(view.get("world").is_some(), v == 2);
        assert_eq!(view.get("center_px").is_some(), v == 1);
        assert!(view["scene"].get("can_redo").is_none());
    }
    assert_eq!(r[7], r[13]);
    assert_eq!(r[8], r[9]);
    for (i, code, field) in [
        (10, "validation", "focal_mm"),
        (11, "state", "op"),
        (12, "conflict", "id"),
        (19, "state", "op"),
    ] {
        assert_eq!(r[i]["error"]["code"], code);
        assert_eq!(r[i]["error"]["field"], field);
    }
}

#[test]
fn precedence_and_world() {
    let r = both(&[
        ("add_group", json!({"id":"A"})),
        ("add_group", json!({"id":0,"parent_id":false})),
        ("create", json!({})),
        ("add_group", json!({"id":"A","parent_id":null})),
        (
            "set_local",
            json!({"id":"A","transform":{"translation_m":[0.25,0.125,0],"rotation_xyzw":[0,0,0,1],"scale":1}}),
        ),
        (
            "reparent",
            json!({"id":"cube-1","parent_id":"A","mode":"keep_world"}),
        ),
        (
            "add_cube",
            json!({"id":"back","parent_id":null,"transform":{"translation_m":[0,0,1],"rotation_xyzw":[0,0,0,1],"scale":1}}),
        ),
        ("inspect", json!({})),
        (
            "add_cube",
            json!({"id":"A","parent_id":false,"transform":{}}),
        ),
        ("set_local", json!({"id":"absent","transform":{}})),
        (
            "reparent",
            json!({"id":"A","parent_id":"back","mode":"bad"}),
        ),
        ("reparent", json!({"id":"A","parent_id":null,"mode":"bad"})),
        (
            "add_cube",
            json!({"id":"new","parent_id":null,"transform":{"translation_m":[0,0,1],"rotation_xyzw":[0,0,0,1],"scale":1,"extra":0}}),
        ),
        ("remove_node", json!({"id":"A"})),
        ("undo", json!({"extra":0})),
        ("inspect", json!({})),
    ]);
    for (i, field) in [
        (0, "args"),
        (1, "op"),
        (8, "id"),
        (9, "id"),
        (10, "parent_id"),
        (11, "mode"),
        (12, "transform"),
        (13, "id"),
        (14, "args"),
    ] {
        assert_eq!(r[i]["error"]["field"], field, "{i}");
    }
    assert_eq!(r[8]["error"]["code"], "conflict");
    let view = &r[7]["result"];
    assert_eq!(view["world"][0]["id"], "A");
    assert!(view["world"][0].get("center_px").is_none());
    assert_eq!(view["world"][1]["id"], "back");
    assert_eq!(view["world"][1].get("center_px"), Some(&Value::Null));
    assert_eq!(view["world"][2]["center_px"], json!([320., 180.]));
    assert_eq!(
        view["scene"]["nodes"][2]["transform"]["translation_m"],
        json!([-0.25, -0.125, -2.5])
    );
    assert_eq!(r[7], r[15]);
}

#[test]
fn rejected_poses_do_not_consume_id_or_clear_redo() {
    let mut steps = vec![
        ("create", json!({})),
        ("add_group", json!({"id":"A","parent_id":null})),
        ("undo", json!({})),
    ];
    let valid = json!({"translation_m":[0,0,-2.5],"rotation_xyzw":[0,0,0,1],"scale":1});
    for (field, bad) in [
        ("scale", json!(0)),
        ("scale", json!(-1)),
        ("scale", json!(true)),
        ("rotation_xyzw", json!([0, 0, 0, 0])),
        ("translation_m", json!([0, 1])),
        ("rotation_xyzw", json!([0, 0, 0, 1, 1])),
    ] {
        let mut t = valid.clone();
        t[field] = bad;
        steps.push(("add_cube", json!({"id":"B","parent_id":null,"transform":t})));
    }
    steps.push(("redo", json!({})));
    steps.push((
        "add_cube",
        json!({"id":"B","parent_id":"A","transform":valid}),
    ));
    steps.push(("remove_node", json!({"id":"B"})));
    steps.push(("remove_node", json!({"id":"A"})));
    steps.push(("undo", json!({})));
    steps.push(("undo", json!({})));
    let replies = both(&steps);
    for row in &replies[3..9] {
        assert_eq!(row["error"]["field"], "transform");
    }
    assert_eq!(replies[9], replies[1]);
    assert_eq!(replies[10]["result"]["nodes"][1]["parent_id"], "A");
    assert_eq!(replies[11], replies[1]);
    assert_eq!(replies[12]["result"]["version"], 2);
    assert_eq!(replies[13], replies[11]);
    assert_eq!(replies[14], replies[10]);
}
