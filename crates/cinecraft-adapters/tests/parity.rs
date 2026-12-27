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
