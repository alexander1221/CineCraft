use serde_json::Value;
use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn stdio_protocol_and_command_errors() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cinecraft-mcp"))
        .args(["--root", "."])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(br#"{
{"jsonrpc":"2.0","id":0,"method":"tools/list"}
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","clientInfo":{"name":"test","version":"1"},"capabilities":{}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
[{"jsonrpc":"2.0","id":"p","method":"ping"},{"jsonrpc":"2.0","id":2,"method":"unknown"}]
{"jsonrpc":"2.0","id":3,"method":"tools/list"}
{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"missing"}}
{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"create"}}
{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"set_focal","arguments":{"focal_mm":0}}}
{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"inspect"}}
"#).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let replies: Vec<Value> = std::str::from_utf8(&output.stdout)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(replies.len(), 9);
    assert_eq!(replies[0]["error"]["code"], -32700);
    assert_eq!(replies[1]["error"]["code"], -32002);
    assert_eq!(replies[2]["result"]["protocolVersion"], "2025-03-26");
    assert_eq!(replies[3][0]["id"], "p");
    assert_eq!(replies[3][1]["error"]["code"], -32601);
    assert_eq!(replies[4]["result"]["tools"].as_array().unwrap().len(), 6);
    assert_eq!(replies[5]["error"]["code"], -32602);
    assert_eq!(replies[6]["result"]["isError"], false);
    let failure = &replies[7]["result"];
    assert_eq!(failure["isError"], true);
    let body: Value =
        serde_json::from_str(failure["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(body["code"], "validation");
    assert_eq!(body["field"], "focal_mm");
    assert_eq!(replies[8]["result"]["isError"], false);
}
