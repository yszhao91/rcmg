//! 发现与执行分开，默认返回尺寸和审计回执，避免把数万三角形塞进模型上下文。
use super::catalog::Catalog;
use serde_json::{Value, json};

fn tool(name: &str, description: &str, fields: Value, required: &[&str]) -> Value {
    json!({"name":name,"description":description,"inputSchema":{"type":"object","properties":fields,
 "additionalProperties":false,"required":required},"outputSchema":{"type":"object"},
 "annotations":{"readOnlyHint":true,"destructiveHint":false,"idempotentHint":true,"openWorldHint":false}})
}
pub(super) fn list() -> Value {
    let id = json!({"type":"string","description":"rcmg_search 返回的 id","minLength":1});
    json!({"tools":[
     tool("rcmg_constraint_help","读取原生几何关系字段表、量纲与可执行的圆弧弓高求解样例。",json!({}),&[]),
     tool("rcmg_solve","提交自己的实体和任意组合约束。先调用 rcmg_constraint_help 获取输入格式。长度 m，角度 rad，索引从零起。结果未收敛时仅供诊断。",json!({
        "entities":{"type":"array","minItems":1,"maxItems":128,"items":{"type":"object"}},
        "fixed":{"type":"array","uniqueItems":true,"items":{"type":"integer","minimum":0}},
        "constraints":{"type":"array","maxItems":256,"items":{"type":"object"}}
     }),&["entities","constraints"]),
     tool("rcmg_search","搜索可执行的 RCMG 几何、约束、布尔、工程与数值示例。中英文关键词按空白取交集。空词分页列举。",json!({
      "query":{"type":"string"},"offset":{"type":"integer","minimum":0}}),&[]),
     tool("rcmg_describe","输入 id，读取单位、可执行预设、参数、源码与约束类型。预设键直接用于 rcmg_run。",json!({"id":id}),&["id"]),
     tool("rcmg_run","在原生 RCMG 上重建。先 describe 选预设，parameters 仅覆盖顶层字段，数组整体替换。返回实际输入、求解与几何摘要。根据收敛、残差和错误调整参数，不代表工程安全验证。",json!({
      "id":id,"preset":{"type":"string"},"parameters":{"type":"object"}}),&["id"])
    ]})
}
fn text<'a>(v: &'a Value, key: &str) -> Result<Option<&'a str>, String> {
    v.get(key)
        .map(|s| s.as_str().ok_or_else(|| format!("{key} must be a string")))
        .transpose()
}
fn execute(c: &Catalog, name: &str, args: &Value) -> Result<Value, String> {
    if name == "rcmg_constraint_help" && args == &json!({}) {
        return Ok(super::relations::help());
    }
    if name == "rcmg_solve" {
        let system: rcmg_cad::constraints::ConstraintSystem =
            serde_json::from_value(args.clone()).map_err(|e| e.to_string())?;
        return serde_json::to_value(system.solve()?).map_err(|e| e.to_string());
    }
    let allowed: &[&str] = match name {
        "rcmg_search" => &["offset", "query"],
        "rcmg_describe" => &["id"],
        "rcmg_run" => &["id", "parameters", "preset"],
        _ => return Err("Unknown tool".into()),
    };
    for k in args
        .as_object()
        .ok_or("arguments must be an object")?
        .keys()
    {
        if !allowed.contains(&k.as_str()) {
            return Err(format!("Unknown argument {k}"));
        }
    }
    if name == "rcmg_search" {
        let offset = args
            .get("offset")
            .map(|v| {
                v.as_u64()
                    .and_then(|n| usize::try_from(n).ok())
                    .ok_or("Invalid offset")
            })
            .transpose()?
            .unwrap_or(0);
        return Ok(c.search(text(args, "query")?.unwrap_or(""), offset));
    }
    let id = text(args, "id")?.ok_or("Missing id")?;
    if name == "rcmg_describe" {
        return c.describe(id);
    }
    c.run(
        id,
        text(args, "preset")?,
        args.get("parameters").unwrap_or(&json!({})),
    )
}

pub(super) fn call(c: &Catalog, name: &str, args: &Value) -> Value {
    let data=execute(c,name,args).and_then(|result|{
    let text=result.to_string();
    if text.len()>256*1024{return Err("Summary exceeds 256 KiB. Reduce input size or use the native CLI.".into())}
    Ok(json!({"isError":false,"structuredContent":result,"content":[{"type":"text","text":text}]}))
 });
    data.unwrap_or_else(|reason| json!({"isError":true,"content":[{"type":"text","text":reason}]}))
}
