//! 从网页和原生验证共用的唯一目录派生工具。用稳定 case_id、scenario id 作引用。
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(super) struct Catalog(BTreeMap<String, Value>);

fn presets(entry: &Value) -> Vec<(&str, &Value)> {
    let raw = &entry["runtime"]["presets"];
    if let Some(items) = entry["input_scenarios"]
        .as_array()
        .filter(|v| !v.is_empty())
    {
        return items
            .iter()
            .map(|v| {
                (
                    v["id"].as_str().unwrap(),
                    &raw[v["preset"].as_str().unwrap()],
                )
            })
            .collect();
    }
    vec![("default", raw.as_object().unwrap().values().next().unwrap())]
}
fn about(id: &str, e: &Value) -> Value {
    json!({"id":id,"title":e["title"],"english":e["title_en"],"units":e["units"],"modules":e["modules"]})
}

impl Catalog {
    pub fn new() -> Self {
        let mut data: Value =
            serde_json::from_str(include_str!("../../../../docs/examples/catalog.json"))
                .expect("compiled catalog");
        let mut entries = BTreeMap::new();
        for e in data["examples"].as_array_mut().unwrap() {
            if e["runtime"]["kind"] != "showcase" {
                continue;
            }
            let id = e["runtime"]["case_id"].as_str().unwrap().to_owned();
            assert!(entries.insert(id, e.take()).is_none(), "duplicate case");
        }
        Self(entries)
    }
    fn entry(&self, id: &str) -> Result<&Value, String> {
        self.0
            .get(id)
            .ok_or_else(|| format!("Unknown id {id}. Use rcmg_search for available ids."))
    }
    pub fn search(&self, query: &str, offset: usize) -> Value {
        let query = query.to_lowercase();
        let all = self
            .0
            .iter()
            .filter(|(id, e)| {
                let names = e["runtime"]["presets"]
                    .as_object()
                    .unwrap()
                    .keys()
                    .cloned()
                    .collect::<Vec<_>>();
                let terms = json!([
                    id,
                    e["title"],
                    e["title_en"],
                    e["modules"],
                    e["description"],
                    e["units"],
                    names,
                    e["constraint_variants"]
                ])
                .to_string()
                .to_lowercase();
                query.split_whitespace().all(|q| terms.contains(q))
            })
            .collect::<Vec<_>>();
        let items = all
            .iter()
            .skip(offset)
            .take(12)
            .map(|(id, e)| about(id, e))
            .collect::<Vec<_>>();
        let end = offset.saturating_add(items.len());
        json!({"total":all.len(),"items":items,"next_offset":(end<all.len()).then_some(end)})
    }
    pub fn describe(&self, id: &str) -> Result<Value, String> {
        let e = self.entry(id)?;
        let mut result = about(id, e);
        let samples = presets(e);
        result["description"] = e["description"].clone();
        result["default_preset"] = json!(samples[0].0);
        result["presets"] = json!(samples.into_iter().collect::<BTreeMap<_, _>>());
        result["source"] = e["source"]["path"].clone();
        result["kernel_sources"] = json!(
            e["kernel_sources"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|s| &s["path"])
                .collect::<Vec<_>>()
        );
        result["constraints"] = e["constraint_variants"].clone();
        result["parameters"] = e["runtime"].get("parameters").cloned().unwrap_or(json!({}));
        Ok(result)
    }
    pub fn run(&self, id: &str, selected: Option<&str>, patch: &Value) -> Result<Value, String> {
        let e = self.entry(id)?;
        let samples = presets(e);
        let name = selected.unwrap_or(samples[0].0);
        let mut input = samples
            .iter()
            .find(|p| p.0 == name)
            .ok_or_else(|| format!("Unknown preset {name}. Use rcmg_describe."))?
            .1
            .clone();
        let changes = patch.as_object().ok_or("parameters must be an object")?;
        let object = input.as_object_mut().ok_or("Invalid preset")?;
        for (key, value) in changes {
            if !object.contains_key(key) && e["runtime"]["parameters"].get(key).is_none() {
                return Err(format!(
                    "Unknown field {key} for {id}/{name}. Use rcmg_describe."
                ));
            }
            object.insert(key.clone(), value.clone());
        }
        // 切换梁型时清除预设中不再适用的矢跨比。显式传入错误组合仍由 CAD 拒绝。
        if matches!(id, "civil-pier" | "civil-viaduct")
            && object.get("pier_type").and_then(Value::as_str) != Some("hammerhead")
        {
            for k in ["shaft_flat_m", "flare_m"] {
                if !changes.contains_key(k) {
                    object.remove(k);
                }
            }
        }
        if id == "civil-portal" {
            if !changes.contains_key("shoulder_ratio")
                && !matches!(
                    object.get("portal_type").and_then(Value::as_str),
                    Some("oblique" | "three_center")
                )
            {
                object.remove("shoulder_ratio");
            }
            if !changes.contains_key("cut_slope")
                && object.get("portal_type").and_then(Value::as_str) != Some("oblique")
            {
                object.remove("cut_slope");
            }
        }
        if id == "civil-viaduct"
            && !changes.contains_key("rise_ratio")
            && matches!(
                object.get("bridge_type").and_then(Value::as_str),
                Some("box_girder" | "girder")
            )
        {
            object.remove("rise_ratio");
        }
        let raw = rcmg_showcase::run_example(id, &input.to_string())?;
        let output: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
        let scene = &output["scene"];
        let size = json!({"dimension":scene["dimension"],"paths":scene["lines"].as_array().map(Vec::len),"tangent_joins":scene["lines"].as_array().map(|paths|paths.iter().filter(|p|p["tangent_join"]==true).count()),"triangles":scene["triangles"].as_array().map(Vec::len)});
        let stages = output["frames"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|s| &s["title"])
            .collect::<Vec<_>>();
        Ok(
            json!({"id":id,"preset":name,"input":input,"units":e["units"],"summary":output["summary"],"geometry":size,"stages":stages}),
        )
    }
}
