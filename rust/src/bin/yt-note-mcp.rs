mod vault;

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
    json!({"tools": [{
        "name": "fetch_youtube_captions",
        "description": "Fetch and clean YouTube captions and return Obsidian note instructions",
        "inputSchema": {"type":"object", "properties":{"url":{"type":"string"}}, "required":["url"]}
    }, {
        "name": "save_note",
        "description": "Save a finished note without overwriting an existing file",
        "inputSchema": {"type":"object", "properties":{
            "filename":{"type":"string"}, "content":{"type":"string"},
            "folder":{"type":"string", "description":"Existing folder under Reference/, e.g. Reference/Rust"}
        }, "required":["filename", "content"]}
    }]})
}

fn call(params: &Value) -> Result<Value, &'static str> {
    let args = &params["arguments"];
    let result = match params["name"].as_str() {
        Some("fetch_youtube_captions") => fetch_captions(required_string(args, "url")?),
        Some("save_note") => {
            let folder = args
                .get("folder")
                .map(|_| required_string(args, "folder"))
                .transpose()?;
            vault::save(
                required_string(args, "filename")?,
                required_string(args, "content")?,
                folder,
            )
            .map_err(|error| format!("{error:#}"))
        }
        _ => return Err("Unknown tool"),
    };
    let is_error = result.is_err();
    let text = result.unwrap_or_else(|message| message);
    Ok(json!({"content":[{"type":"text", "text":text}], "isError":is_error}))
}

fn required_string<'a>(args: &'a Value, key: &str) -> Result<&'a str, &'static str> {
    args[key].as_str().ok_or("Missing or invalid tool argument")
}

fn fetch_captions(url: &str) -> Result<String, String> {
    let config = yt_note::config::resolved().map_err(|error| format!("{error:#}"))?;
    let out = config.transcripts;
    let instructions = include_str!("../note_instructions.md").replace(
        "Reference/",
        &format!(
            "{}/",
            config
                .summaries
                .strip_prefix(&config.root)
                .unwrap_or(&config.summaries)
                .display()
        ),
    );
    let fetched = yt_note::fetch(url, &out).map_err(|failure| failure.message)?;
    Ok(format!(
        "Video URL: {}\nTitle: {}\nRequired note filename: {}\nTranscript path: {}\nStats: {} lines, {} words, {} characters\n\n{}\n## Cleaned transcript\n\n{}",
        fetched.url,
        fetched.title,
        fetched.note_filename,
        fetched.transcript_path,
        fetched.stats.lines,
        fetched.stats.words,
        fetched.stats.characters,
        instructions,
        fetched.text,
    ))
}
