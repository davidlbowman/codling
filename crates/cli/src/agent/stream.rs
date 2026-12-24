//! Reads what Claude Code reports while it works, one JSON value a line.

use serde_json::Value;

/// How much of a command to show.
const COMMAND_SHOWN: usize = 50;

/// What an agent did and said.
#[derive(Debug, Default)]
pub(crate) struct Report {
    pub answer: String,
    pub usage: Option<Usage>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Usage {
    /// What it would cost at API prices. Only good for comparing runs, because
    /// a subscription does not pay this.
    pub cost: f64,
    pub turns: i64,
    pub tokens_out: i64,
}

impl Report {
    /// Takes in one line, and returns what the agent started doing, if anything.
    pub(crate) fn read(&mut self, line: &str) -> Option<String> {
        let line: Value = serde_json::from_str(line).ok()?;
        match line["type"].as_str()? {
            "assistant" => {
                let parts = line["message"]["content"].as_array()?;
                parts.iter().rev().find_map(describe)
            }
            "result" => {
                self.answer = line["result"].as_str().unwrap_or("").to_string();
                self.usage = Some(Usage {
                    cost: line["total_cost_usd"].as_f64().unwrap_or(0.0),
                    turns: line["num_turns"].as_i64().unwrap_or(0),
                    tokens_out: line["usage"]["output_tokens"].as_i64().unwrap_or(0),
                });
                None
            }
            _ => None,
        }
    }
}

fn describe(part: &Value) -> Option<String> {
    let input = &part["input"];
    let file = || {
        let path = input["file_path"].as_str().unwrap_or("a file");
        path.rsplit(['/', '\\']).next().unwrap_or(path).to_string()
    };
    Some(match part["type"].as_str()? {
        "thinking" | "text" => "thinking".into(),
        "tool_use" => match part["name"].as_str()? {
            "Read" => format!("reading {}", file()),
            "Edit" | "Write" => format!("editing {}", file()),
            "Grep" | "Glob" => "searching".into(),
            "Bash" => {
                let command = input["command"].as_str()?.lines().next()?;
                let shown: String = command.chars().take(COMMAND_SHOWN).collect();
                format!("running {shown}")
            }
            other => format!("using {other}"),
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_an_agent_while_it_works() {
        let mut report = Report::default();
        let mut read = |line: &str| report.read(line);
        let edit = r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Edit","input":{"file_path":"/a/b.ts"}}]}}"#;
        assert_eq!(read(edit).unwrap(), "editing b.ts");
        let bash = r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Bash","input":{"command":"bun test\nmore"}}]}}"#;
        assert_eq!(read(bash).unwrap(), "running bun test");
        assert_eq!(read(r#"{"type":"system"}"#), None);
        assert_eq!(read("not json"), None);
        read(
            r#"{"type":"result","result":"Done","total_cost_usd":0.5,"num_turns":3,"usage":{"output_tokens":9}}"#,
        );
        assert_eq!(report.answer, "Done");
        let usage = Usage {
            cost: 0.5,
            turns: 3,
            tokens_out: 9,
        };
        assert_eq!(report.usage, Some(usage));
    }
}
