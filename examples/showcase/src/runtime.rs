use crate::{cases, model};

/// 从原 SDK 能力登记生成清单；不另外维护一份算法所有权表。
#[cfg_attr(target_arch="wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name=capabilityCatalog))]
pub fn capability_catalog() -> String {
    model::catalog().to_string()
}

/// 示例宿主入口；64KiB JSON 预算，不是 SDK 的通用求解接口。
#[cfg_attr(target_arch="wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name=runExample))]
pub fn run_example(id: &str, input: &str) -> Result<String, String> {
    if input.len() > 65_536 {
        return Err("Example input exceeds 64KiB".into());
    }
    let value = serde_json::from_str(input).map_err(|e| format!("Invalid JSON: {e}"))?;
    let output = cases::run(id, &value)?;
    model::finite_output(&output)?;
    serde_json::to_string(&output).map_err(|e| e.to_string())
}
