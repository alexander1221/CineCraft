use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

fn run(dir: &Path, mcp: bool, steps: &[(&str, Value)], fails: bool) -> Vec<Value> {
    let bin = if mcp {
        env!("CARGO_BIN_EXE_cinecraft-mcp")
    } else {
        env!("CARGO_BIN_EXE_cinecraft-cli")
    };
    let mut p = Command::new(bin)
        .arg("--root")
        .arg(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = p.stdin.take().unwrap();
    if mcp {
        for v in [
            json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-03-26","clientInfo":{"name":"test","version":"1"},"capabilities":{}}}),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        ] {
            writeln!(input, "{v}").unwrap()
        }
    }
    for (i, (op, args)) in steps.iter().enumerate() {
        let v = if mcp {
            json!({"jsonrpc":"2.0","id":i+1,"method":"tools/call","params":{"name":op,"arguments":args}})
        } else {
            json!({"op":op,"args":args})
        };
        writeln!(input, "{v}").unwrap();
    }
    drop(input);
    let out = p.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(i32::from(!mcp && fails)));
    let rows: Vec<Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .skip(usize::from(mcp))
        .map(|l| {
            let v: Value = serde_json::from_str(l).unwrap();
            if !mcp {
                return v;
            }
            let r = &v["result"];
            let body: Value =
                serde_json::from_str(r["content"][0]["text"].as_str().unwrap()).unwrap();
            if r["isError"] == true {
                json!({"error":body})
            } else {
                json!({"result":body})
            }
        })
        .collect();
    assert_eq!(rows.len(), steps.len());
    rows
}

#[test]
fn roundtrip_and_protocol_parity() {
    let mut reference: Option<(Vec<Value>, Vec<Value>, Vec<u8>)> = None;
    for mcp in [false, true] {
        let dir = std::env::temp_dir().join(format!(
            "Кадр {} {mcp} {:?}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let project = json!({"file":"Сцена 1.cinecraft"});
        let first = run(
            &dir,
            mcp,
            &[
                ("create", json!({})),
                ("inspect", json!({})),
                ("render", json!({"file":"a.png"})),
                ("save", project.clone()),
                ("set_focal", json!({"focal_mm":0})),
                ("inspect", json!({})),
                ("save", project.clone()),
                ("save", json!({"file":"../bad.cinecraft"})),
                ("set_focal", json!({"focal_mm":24})),
            ],
            true,
        );
        assert_eq!(first[1]["result"]["center_px"], json!([320.0, 180.0]));
        assert_eq!(first[1], first[5]);
        assert_eq!(first[4]["error"]["field"], "focal_mm");
        assert_eq!(first[6]["error"]["code"], "conflict");
        assert_eq!(first[7]["error"]["code"], "validation");
        assert_eq!(first[8]["result"]["camera"]["focal_mm"], 24.);
        let second = run(
            &dir,
            mcp,
            &[
                ("open", project),
                ("inspect", json!({})),
                ("render", json!({"file":"b.png"})),
            ],
            false,
        );
        assert_eq!(first[0], second[0]);
        assert_eq!(first[1], second[1]);
        let png = fs::read(dir.join("a.png")).unwrap();
        assert_eq!(png, fs::read(dir.join("b.png")).unwrap());
        let evidence = (first, second, png);
        if let Some(other) = &reference {
            assert_eq!(other.0, evidence.0);
            assert_eq!(other.1, evidence.1);
            assert!(other.2 == evidence.2)
        }
        reference = Some(evidence);
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn rejected_projects_leave_session_empty() {
    const GOOD: &str = r#"{"version":1,"camera":{"id":"a","position_m":[0,0,0],"sensor_mm":[36,20.25],"focal_mm":24},"cube":{"id":"b","center_m":[0,0,-2.5],"side_m":1}}"#;
    for mcp in [false, true] {
        let dir = std::env::temp_dir().join(format!("Сцена {} {mcp}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let file = json!({"file":"ok.cinecraft"});
        let padded = GOOD.to_owned() + &" ".repeat(65536 - GOOD.len());
        fs::write(dir.join("ok.cinecraft"), &padded).unwrap();
        let mut steps = Vec::new();
        let mut expected = Vec::new();
        for (i, (data, code)) in [
            (
                GOOD.replace("version\":1", "version\":2"),
                "unsupported_version",
            ),
            (GOOD[..GOOD.len() - 1].to_owned(), "validation"),
            (format!("{padded} "), "validation"),
            (
                GOOD.replace("version\":1", "version\":1,\"version\":2"),
                "validation",
            ),
            (GOOD.replace("version\":1", "version\":\"1\""), "validation"),
            (GOOD.replace("side_m", "extra"), "validation"),
            (GOOD.replace("side_m\":1", "side_m\":2"), "validation"),
            (GOOD.replace("20.25", "24"), "validation"),
            (GOOD.replace("focal_mm\":24", "focal_mm\":0"), "validation"),
            (GOOD.replace("\"b\"", "\"a\""), "validation"),
            ("[2]".to_owned(), "validation"),
        ]
        .into_iter()
        .enumerate()
        {
            let name = format!("{i}.cinecraft");
            fs::write(dir.join(&name), data).unwrap();
            steps.push(("open", json!({"file":name})));
            steps.push(("inspect", json!({})));
            expected.extend([code, "state"]);
        }
        steps.extend([
            ("open", file.clone()),
            ("set_focal", json!({"focal_mm":36})),
            ("save", file),
            ("inspect", json!({})),
        ]);
        let rows = run(&dir, mcp, &steps, true);
        assert_eq!(
            fs::read_to_string(dir.join("ok.cinecraft")).unwrap(),
            padded
        );
        fs::remove_dir_all(&dir).unwrap();
        for (row, code) in rows.iter().zip(&expected) {
            assert_eq!(row["error"]["code"], *code, "{row}");
        }
        let tail = &rows[expected.len()..];
        assert_eq!(tail[0]["result"]["camera"]["focal_mm"], 24.);
        assert_eq!(tail[2]["error"]["code"], "conflict");
        assert_eq!(tail[3]["result"]["scene"]["camera"]["focal_mm"], 36.);
    }
}

#[test]
fn open_and_save_canonicalize_signed_zero() {
    let source = json!({
        "version":1,
        "camera":{"id":"a","position_m":[-0.0,0.0,-0.0],"sensor_mm":[36,20.25],"focal_mm":18},
        "cube":{"id":"b","center_m":[-0.0,-0.0,-2.5],"side_m":1}
    });
    for mcp in [false, true] {
        let dir = std::env::temp_dir().join(format!("zero-{}-{mcp}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("in.cinecraft"), source.to_string()).unwrap();
        let rows = run(
            &dir,
            mcp,
            &[
                ("open", json!({"file":"in.cinecraft"})),
                ("save", json!({"file":"out.cinecraft"})),
            ],
            false,
        );
        let saved: Value =
            serde_json::from_slice(&fs::read(dir.join("out.cinecraft")).unwrap()).unwrap();
        fs::remove_dir_all(dir).unwrap();
        for scene in [&rows[0]["result"], &saved] {
            let position = &scene["camera"]["position_m"];
            let center = &scene["cube"]["center_m"];
            for coordinate in [
                &position[0],
                &position[1],
                &position[2],
                &center[0],
                &center[1],
            ] {
                assert_eq!(coordinate.as_f64().unwrap().to_bits(), 0);
            }
            assert_eq!(center[2], -2.5);
        }
    }
}

#[test]
fn unavailable_operation_precedes_invalid_argument_value() {
    for mcp in [false, true] {
        let rows = run(
            &std::env::temp_dir(),
            mcp,
            &[
                ("save", json!({"file":false})),
                ("set_focal", json!({"focal_mm":"bad"})),
                ("create", json!({})),
                ("open", json!({"file":false})),
                ("set_focal", json!({"focal_mm":"bad"})),
            ],
            true,
        );
        for i in [0, 1, 3] {
            assert_eq!(rows[i]["error"]["code"], "state");
        }
        assert_eq!(rows[4]["error"]["code"], "validation");
        assert_eq!(rows[4]["error"]["field"], "focal_mm");
    }
}

#[test]
fn legacy_project_keeps_ids_and_optics_across_processes() {
    // Independent v1 fixture, not serialized by the code under test.
    let bytes = r#"{"version":1,"camera":{"id":"Камера 7","position_m":[0.0,0.0,0.0],"sensor_mm":[36.0,20.25],"focal_mm":36.0},"cube":{"id":"Box 9","center_m":[0.0,0.0,-2.5],"side_m":1.0}}"#;
    let original: Value = serde_json::from_str(bytes).unwrap();
    for mcp in [false, true] {
        let dir = std::env::temp_dir().join(format!("legacy-{}-{mcp}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("old.cinecraft"), bytes).unwrap();
        let first = run(
            &dir,
            mcp,
            &[
                ("open", json!({"file":"old.cinecraft"})),
                ("inspect", json!({})),
                ("save", json!({"file":"copy.cinecraft"})),
                ("render", json!({"file":"before.png"})),
            ],
            false,
        );
        let second = run(
            &dir,
            !mcp,
            &[
                ("open", json!({"file":"copy.cinecraft"})),
                ("inspect", json!({})),
                ("render", json!({"file":"after.png"})),
            ],
            false,
        );
        assert_eq!(first[0]["result"], original);
        assert_eq!(first[..2], second[..2]);
        assert_eq!(first[1]["result"]["scene"], original);
        assert_eq!(first[1]["result"]["center_px"], json!([320.0, 180.0]));
        assert!(first[1]["result"]["horizontal_fov_deg"].as_f64().unwrap() < 90.);
        assert_eq!(
            fs::read_to_string(dir.join("old.cinecraft")).unwrap(),
            bytes
        );
        assert_eq!(
            fs::read(dir.join("before.png")).unwrap(),
            fs::read(dir.join("after.png")).unwrap()
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
