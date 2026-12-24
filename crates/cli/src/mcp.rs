//! A Model Context Protocol server over stdin and stdout, so agents can ask for
//! work and check it without parsing terminal output.

use crate::{check, next};
use anyhow::{Context, Result, bail};
use codling_core::Kind;
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::Path;

const PROTOCOL: &str = "2025-06-18";

pub fn run(root: &Path) -> Result<()> {
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = reply(root, &line) {
            writeln!(out, "{reply}")?;
            out.flush()?;
        }
    }
    Ok(())
}

fn reply(root: &Path, line: &str) -> Option<Value> {
    let failure = |id: Value, code: i64, message: String| json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}});
    let request: Value = match serde_json::from_str(line) {
        Ok(request) => request,
        Err(e) => return Some(failure(Value::Null, -32700, e.to_string())),
    };
    // Messages without an id are notifications, which get no reply.
    let id = request.get("id")?.clone();
    let result = match request["method"].as_str().unwrap_or("") {
        "initialize" => json!({
            "protocolVersion": PROTOCOL,
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "codling", "version": env!("CARGO_PKG_VERSION")},
            "instructions": "Call next_debt for work, do what the plan says, then call check_debt. \
                The work is finished when tests pass and nothing is worse.",
        }),
        "ping" => json!({}),
        "tools/list" => json!({"tools": tools()}),
        "tools/call" => {
            let params = &request["params"];
            let name = params["name"].as_str().unwrap_or("");
            match call(root, name, &params["arguments"]) {
                Ok(text) => json!({"content": [{"type": "text", "text": text}]}),
                Err(e) => json!({
                    "content": [{"type": "text", "text": format!("{e:#}")}],
                    "isError": true,
                }),
            }
        }
        method => return Some(failure(id, -32601, format!("unknown method {method}"))),
    };
    Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

fn tools() -> Value {
    let kinds: Vec<&str> = Kind::ALL.iter().map(|k| k.name()).collect();
    json!([
        {
            "name": "next_debt",
            "description": "The technical debt worth fixing next, as work orders with a target, \
                the reasons, a plan and what counts as done.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "kind": {"type": "string", "enum": kinds, "description": "Only this kind"},
                    "count": {"type": "integer", "minimum": 1, "maximum": 50, "default": 1},
                    "coverage": {
                        "type": "string",
                        "description": "Path to an LCOV report or Go cover profile",
                    },
                },
            },
            "annotations": {"readOnlyHint": true},
        },
        {
            "name": "check_debt",
            "description": "Compares the files on disk with a commit and lists debt that got \
                better or worse. Does not run tests.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "base": {
                        "type": "string",
                        "description": "Commit to compare with. Where the branch started if left out",
                    },
                },
            },
            "annotations": {"readOnlyHint": true},
        },
    ])
}

fn call(root: &Path, name: &str, arguments: &Value) -> Result<String> {
    match name {
        "next_debt" => {
            let kind = match arguments["kind"].as_str() {
                Some(name) => Some(
                    Kind::ALL
                        .into_iter()
                        .find(|k| k.name() == name)
                        .with_context(|| format!("unknown kind {name}"))?,
                ),
                None => None,
            };
            let count = arguments["count"].as_u64().unwrap_or(1).clamp(1, 50);
            let coverage = arguments["coverage"].as_str().map(|p| root.join(p));
            let found = next::find(root, kind, count as usize, coverage.as_deref())?;
            Ok(serde_json::to_string_pretty(&found)?)
        }
        "check_debt" => {
            let found = check::find(root, arguments["base"].as_str())?;
            Ok(serde_json::to_string_pretty(&found)?)
        }
        _ => bail!("unknown tool {name}"),
    }
}
