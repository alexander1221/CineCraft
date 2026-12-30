use cinecraft_app::Session;
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};

enum Phase {
    New,
    Negotiated,
    Ready,
}

struct Server {
    profile: cinecraft_adapters::Profile,
    phase: Phase,
    session: Session,
}

fn error(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}

impl Server {
    fn request(&mut self, req: Value) -> Option<Value> {
        let id = &req["id"];
        if req["jsonrpc"] != "2.0"
            || !req["method"].is_string()
            || (req.get("id").is_some() && !(id.is_string() || id.is_i64() || id.is_u64()))
        {
            return Some(error(&Value::Null, -32600, "Invalid Request"));
        }
        let method = req["method"].as_str()?;
        if req.get("id").is_none() {
            if method == "notifications/initialized" && matches!(self.phase, Phase::Negotiated) {
                self.phase = Phase::Ready;
            }
            return None;
        }
        let params = &req["params"];
        if req.get("params").is_some() && !params.is_object() {
            return Some(error(id, -32602, "Invalid params"));
        }
        let result = match method {
            "ping" => json!({}),
            "initialize" if matches!(self.phase, Phase::New) => {
                if !params["protocolVersion"].is_string()
                    || !params["capabilities"].is_object()
                    || !params["clientInfo"]["name"].is_string()
                    || !params["clientInfo"]["version"].is_string()
                {
                    return Some(error(id, -32602, "Invalid initialize params"));
                }
                self.phase = Phase::Negotiated;
                json!({"protocolVersion":"2025-03-26","capabilities":{"tools":{}},
                    "serverInfo":{"name":"cinecraft","version":env!("CARGO_PKG_VERSION")}})
            }
            "initialize" => return Some(error(id, -32600, "Already initialized")),
            _ if !matches!(self.phase, Phase::Ready) => {
                return Some(error(id, -32002, "Server not initialized"));
            }
            "tools/list" => json!({"tools":self.profile.schemas()}),
            "tools/call" => {
                let name = &params["name"];
                if name
                    .as_str()
                    .and_then(|op| self.profile.fields(op))
                    .is_none()
                {
                    return Some(error(id, -32602, "Unknown tool"));
                }
                let args = params
                    .get("arguments")
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                if !args.is_object() {
                    return Some(error(id, -32602, "Invalid tool arguments"));
                }
                let reply = cinecraft_adapters::execute(
                    self.profile,
                    &mut self.session,
                    json!({"op":name,"args":args}),
                );
                let failed = reply.get("error").is_some();
                let body = if failed {
                    &reply["error"]
                } else {
                    &reply["result"]
                };
                json!({"isError":failed,"content":[{"type":"text","text":body.to_string()}]})
            }
            _ => return Some(error(id, -32601, "Method not found")),
        };
        Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
    }

    fn line(&mut self, line: &str) -> Option<Value> {
        match serde_json::from_str(line) {
            Ok(Value::Array(batch)) if !batch.is_empty() => {
                let responses: Vec<_> = batch.into_iter().filter_map(|r| self.request(r)).collect();
                (!responses.is_empty()).then_some(Value::Array(responses))
            }
            Ok(req) => self.request(req),
            Err(_) => Some(error(&Value::Null, -32700, "Parse error")),
        }
    }
}

fn main() -> io::Result<()> {
    let (root, profile) = cinecraft_adapters::startup();
    let mut server = Server {
        profile,
        phase: Phase::New,
        session: Session::new(root),
    };
    let mut stdout = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        if let Some(response) = server.line(&line?) {
            writeln!(stdout, "{response}")?;
            stdout.flush()?;
        }
    }
    Ok(())
}
