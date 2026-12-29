use serde_json::json;
use std::io::{self, BufRead, Write};
fn main() -> io::Result<std::process::ExitCode> {
    let (root, profile) = cinecraft_adapters::startup();
    let mut app = cinecraft_app::Session::new(root);
    let mut failed = false;
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let reply = match serde_json::from_str(&line?) {
            Ok(req) => cinecraft_adapters::execute(profile, &mut app, req),
            Err(_) => {
                json!({"error":{"code":"validation","field":"request","message":"Invalid JSON"}})
            }
        };
        failed |= reply.get("error").is_some();
        writeln!(out, "{reply}")?;
        out.flush()?;
    }
    Ok(std::process::ExitCode::from(u8::from(failed)))
}
