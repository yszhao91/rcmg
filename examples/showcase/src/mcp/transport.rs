//! MCP 2025-06-18 标准输入输出。只调用内置原生案例，不接受路径、网络地址或代码。
use super::{catalog::Catalog, tools};
use serde_json::{Value, json};
use std::io::{self, BufRead, Read, Write};

#[derive(Default)]
enum Phase {
    #[default]
    New,
    Starting,
    Ready,
}
type Reply = Result<Value, (i32, &'static str)>;
fn dispatch(c: &Catalog, state: &mut Phase, method: &str, p: &Value) -> Reply {
    let bad = (-32602, "Invalid params");
    if !p.is_object() {
        return Err(bad);
    }
    match method {
        "ping" => Ok(json!({})),
        "initialize" if matches!(state, Phase::New) => {
            if !p["protocolVersion"].is_string()
                || !p["clientInfo"]["name"].is_string()
                || !p["clientInfo"]["version"].is_string()
                || !p["capabilities"].is_object()
            {
                return Err(bad);
            }
            *state = Phase::Starting;
            Ok(
                json!({"protocolVersion":"2025-06-18","serverInfo":{"name":"rcmg-showcase","version":env!("CARGO_PKG_VERSION")},
      "capabilities":{"tools":{"listChanged":false}},"instructions":"先 rcmg_search，再 rcmg_describe，按 preset 和参数执行 rcmg_run。只读，示例输入 64 KiB。"}),
            )
        }
        _ if !matches!(state, Phase::Ready) => Err((-32002, "Initialize first")),
        "tools/list" if p.get("cursor").is_none() => Ok(tools::list()),
        "tools/list" | "initialize" => Err(bad),
        "tools/call" => {
            let name = p["name"].as_str().ok_or(bad)?;
            if !matches!(
                name,
                "rcmg_search"
                    | "rcmg_describe"
                    | "rcmg_run"
                    | "rcmg_constraint_help"
                    | "rcmg_solve"
            ) {
                return Err((-32602, "Unknown tool"));
            }
            Ok(tools::call(
                c,
                name,
                p.get("arguments").unwrap_or(&json!({})),
            ))
        }
        _ => Err((-32601, "Method not found")),
    }
}
fn failure(id: &Value, code: i32, why: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":why}})
}
fn handle(c: &Catalog, state: &mut Phase, line: &[u8]) -> Option<Value> {
    let Ok(req) = serde_json::from_slice::<Value>(line) else {
        return Some(failure(&Value::Null, -32700, "Invalid JSON"));
    };
    let invalid = || Some(failure(&Value::Null, -32600, "Invalid request"));
    let Some(method) = req["method"].as_str() else {
        return invalid();
    };
    if req["jsonrpc"] != "2.0" {
        return invalid();
    }
    let Some(id) = req.get("id") else {
        if method == "notifications/initialized" && matches!(state, Phase::Starting) {
            *state = Phase::Ready
        }
        return None;
    };
    if !(id.is_string() || id.is_i64() || id.is_u64()) {
        return invalid();
    }
    Some(
        match dispatch(c, state, method, req.get("params").unwrap_or(&json!({}))) {
            Ok(result) => json!({"jsonrpc":"2.0","id":id,"result":result}),
            Err((code, why)) => failure(id, code, why),
        },
    )
}
pub(crate) fn serve() -> io::Result<()> {
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut phase = Phase::default();
    let catalog = Catalog::new();
    let mut frame = Vec::new();
    loop {
        frame.clear();
        if input.by_ref().take(131073).read_until(b'\n', &mut frame)? == 0 {
            break;
        }
        let reply = if frame.len() > 131072 {
            if frame.last() != Some(&b'\n') {
                input.skip_until(b'\n')?;
            }
            Some(failure(&Value::Null, -32600, "Message exceeds 128 KiB"))
        } else {
            handle(&catalog, &mut phase, &frame)
        };
        if let Some(value) = reply {
            writeln!(output, "{value}")?;
            output.flush()?
        }
    }
    Ok(())
}
