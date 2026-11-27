use serde_json::{Value, json};
use std::io::{self, BufRead, Write};

fn main() -> io::Result<()> {
    let mut output = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let response = match serde_json::from_str(&line?) {
            Ok(request) => dispatch(&request),
            Err(_) => Some(error(&Value::Null, -32700, "Parse error")),
        };
        if let Some(response) = response {
            writeln!(output, "{response}")?;
            output.flush()?;
        }
    }
    Ok(())
}

fn error(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0", "id":id, "error":{"code":code, "message":message}})
}

fn dispatch(request: &Value) -> Option<Value> {
    let method = request["method"].as_str();
    let id = request.get("id");
    if request["jsonrpc"] != "2.0"
        || method.is_none()
        || id.is_some_and(|id| !(id.is_string() || id.is_number() || id.is_null()))
    {
        return Some(error(&Value::Null, -32600, "Invalid Request"));
    }
    let id = id?;
    let params = &request["params"];
    let result = match method.unwrap() {
        "initialize" => {
            let Some(version) = params["protocolVersion"].as_str() else {
                return Some(error(id, -32602, "Expected protocolVersion string"));
            };
            json!({"protocolVersion":version, "capabilities":{"tools":{}},
                "serverInfo":{"name":"yt-note-mcp", "version":env!("CARGO_PKG_VERSION")}})
        }
        "ping" => json!({}),
        "tools/list" => tools(),
        "tools/call" => match call(params) {
            Ok(result) => result,
            Err(message) => return Some(error(id, -32602, message)),
        },
        _ => return Some(error(id, -32601, "Method not found")),
    };
    Some(json!({"jsonrpc":"2.0", "id":id, "result":result}))
}

fn tools() -> Value {
    json!({"tools": []})
}

fn call(_: &Value) -> Result<Value, &'static str> {
    Err("Unknown tool")
}
