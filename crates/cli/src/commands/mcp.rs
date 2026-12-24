use crate::args::NextQuery;
use crate::repo::Repo;
use crate::reports::check::check;
use crate::reports::next::find_work;
use anyhow::{Error, Result, bail};
use codling_core::DebtKind;
use serde_json::{Value, json};
use std::io::{BufRead, Write, stdin, stdout};
use std::path::Path;

const PROTOCOL: &str = "2025-06-18";
const PARSE_ERROR: i64 = -32700;
const METHOD_NOT_FOUND: i64 = -32601;
const MOST_ORDERS: u64 = 50;

/// Serves the Model Context Protocol over stdin and stdout, so agents can ask
/// for work and check it without parsing terminal output.
pub(crate) fn run(repo: &Repo) -> Result<()> {
    let mut out = stdout().lock();
    for line in stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = reply(&repo.root, &line) {
            writeln!(out, "{reply}")?;
            out.flush()?;
        }
    }
    Ok(())
}

fn reply(root: &Path, line: &str) -> Option<Value> {
    let request: Value = match serde_json::from_str(line) {
        Ok(request) => request,
        Err(e) => return Some(failure(&Value::Null, PARSE_ERROR, &e.to_string())),
    };
    // Messages without an id are notifications, which get no reply.
    let id = request.get("id")?;
    let result = match request["method"].as_str().unwrap_or("") {
        "initialize" => introduction(),
        "ping" => json!({}),
        "tools/list" => json!({"tools": tools()}),
        "tools/call" => call(root, &request["params"]),
        method => {
            let message = format!("unknown method {method}");
            return Some(failure(id, METHOD_NOT_FOUND, &message));
        }
    };
    Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

fn failure(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn introduction() -> Value {
    json!({
        "protocolVersion": PROTOCOL,
        "capabilities": {"tools": {}},
        "serverInfo": {"name": "codling", "version": env!("CARGO_PKG_VERSION")},
        "instructions": "Call next_debt for work, do what the plan says, then call check_debt. \
            The work is finished when tests pass and nothing is worse.",
    })
}

fn tools() -> Value {
    let kinds = DebtKind::ALL.map(DebtKind::name);
    json!([
        {
            "name": "next_debt",
            "description": "The technical debt worth fixing next, as work orders with a target, \
                the reasons, a plan and what counts as done.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "kind": {"type": "string", "enum": kinds, "description": "Only this kind"},
                    "count": {"type": "integer", "minimum": 1, "maximum": MOST_ORDERS, "default": 1},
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

fn call(root: &Path, params: &Value) -> Value {
    let name = params["name"].as_str().unwrap_or("");
    let (text, is_error) = match run_tool(root, name, &params["arguments"]) {
        Ok(text) => (text, false),
        Err(e) => (format!("{e:#}"), true),
    };
    json!({"content": [{"type": "text", "text": text}], "isError": is_error})
}

fn run_tool(root: &Path, name: &str, arguments: &Value) -> Result<String> {
    // Opened for every call, because the settings may have changed.
    let repo = Repo::open(root)?;
    let text = |name: &str| arguments[name].as_str();
    let report = match name {
        "next_debt" => {
            let count = arguments["count"].as_u64().unwrap_or(1);
            let query = NextQuery {
                kind: text("kind")
                    .map(str::parse)
                    .transpose()
                    .map_err(Error::msg)?,
                coverage: text("coverage").map(|path| root.join(path)),
                count: count.clamp(1, MOST_ORDERS) as usize,
            };
            serde_json::to_string_pretty(&find_work(&repo, &query)?)?
        }
        "check_debt" => serde_json::to_string_pretty(&check(&repo, text("base"))?)?,
        _ => bail!("unknown tool {name}"),
    };
    Ok(report)
}
