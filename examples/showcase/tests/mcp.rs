//! 真正启动二进制，经换行 JSON-RPC 验证发现、调用、错误恢复与全部预设。
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

struct Client {
    child: Child,
    tx: ChildStdin,
    rx: BufReader<ChildStdout>,
    next: u64,
}
impl Client {
    fn new() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_rcmg-showcase-cli"))
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut s = Self {
            tx: child.stdin.take().unwrap(),
            rx: BufReader::new(child.stdout.take().unwrap()),
            next: 0,
            child,
        };
        assert_eq!(s.request("tools/list", json!({}))["error"]["code"], -32002);
        let init=s.request("initialize",json!({"protocolVersion":"2025-06-18","clientInfo":{"name":"rcmg-test","version":"1"},"capabilities":{}}));
        assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
        writeln!(
            s.tx,
            "{}",
            json!({"jsonrpc":"2.0","method":"notifications/initialized"})
        )
        .unwrap();
        assert_eq!(
            s.request("tools/list", json!({}))["result"]["tools"]
                .as_array()
                .unwrap()
                .len(),
            5
        );
        s
    }
    fn request(&mut self, method: &str, params: Value) -> Value {
        self.next += 1;
        writeln!(
            self.tx,
            "{}",
            json!({"jsonrpc":"2.0","id":self.next,"method":method,"params":params})
        )
        .unwrap();
        let mut line = String::new();
        self.rx.read_line(&mut line).unwrap();
        let r: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(r["id"], self.next);
        r
    }
    fn call(&mut self, name: &str, args: Value) -> Value {
        let r = self.request("tools/call", json!({"name":name,"arguments":args}));
        assert_eq!(
            r["result"]["isError"], false,
            "{name} {args} {}",
            r["result"]["content"][0]["text"]
        );
        let out = &r["result"]["structuredContent"];
        assert_eq!(
            out,
            &serde_json::from_str::<Value>(r["result"]["content"][0]["text"].as_str().unwrap())
                .unwrap()
        );
        out.clone()
    }
    fn finish(mut self) {
        drop(self.tx);
        assert!(self.child.wait().unwrap().success());
    }
}

#[path = "contracts/sweep_stdio.rs"]
mod sweep_stdio;
#[test]
fn adjacent_vector_pages_through_stdio() {
    let mut c = Client::new();
    let mut sum = 0.;
    for name in ["west-tile", "east-tile"] {
        let v = c.call(
            "rcmg_run",
            json!({"id":"terrain-vector-clip","preset":name}),
        );
        sum += v["summary"]["area_m2"].as_f64().unwrap();
        assert_eq!(
            v["summary"]["covers"][4],
            if name == "west-tile" {
                json!(null)
            } else {
                json!(true)
            }
        );
    }
    assert!((sum - 2536.).abs() < 1e-8);
    c.finish();
}

#[test]
fn planet_hierarchy_through_stdio() {
    let mut c = Client::new();
    let bad = c.request(
        "tools/call",
        json!({"name":"rcmg_run","arguments":{"id":"planet-tiles","parameters":{"level":31}}}),
    );
    assert_eq!(bad["result"]["isError"], true);
    let fine = c.call(
        "rcmg_run",
        json!({"id":"planet-tiles","preset":"lunar-descent"}),
    );
    let pending = c.call(
        "rcmg_run",
        json!({"id":"planet-tiles","preset":"parent-fallback"}),
    );
    assert_eq!(fine["summary"]["complete"], true);
    assert_eq!(fine["summary"]["coarse_tiles"], 0);
    assert_eq!(pending["summary"]["requests"].as_array().unwrap().len(), 2);
    assert_eq!(pending["summary"]["budget_limited"], true);
    assert_eq!(pending["summary"]["complete"], true);
    assert!(pending["summary"]["coarse_tiles"].as_u64().unwrap() > 0);
    let visible = c.call(
        "rcmg_run",
        json!({"id":"planet-tiles","preset":"lunar-descent","parameters":{
            "visible_keep_m":0,"opaque_radius_m":1729000,
            "relative_clip_columns":[[1,0,0,0],[0,1,0,0],[0,0,1,0],[0,0,0,1]]
        }}),
    );
    assert_eq!(visible["summary"]["complete"], true);
    assert_eq!(visible["summary"]["selected_count"], 1);
    let cold = c.call(
        "rcmg_run",
        json!({"id":"planet-tiles","preset":"lunar-descent",
        "parameters":{"missing":[0],"progressive":true}}),
    );
    assert_eq!(cold["summary"]["visited"], 1);
    assert_eq!(cold["summary"]["requests"], json!([0]));
    let seam = c.call(
        "rcmg_run",
        json!({"id":"planet-tiles","preset":"date-line"}),
    );
    assert_eq!(seam["summary"]["root"][1], 0);
    c.finish();
}

#[test]
fn cut_fill_terrain_through_stdio() {
    let mut c = Client::new();
    let hits = c.call("rcmg_search", json!({"query":"挖填"}));
    assert!(
        hits["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["id"] == "terrain-earthwork")
    );
    let error = c.request("tools/call",json!({"name":"rcmg_run","arguments":{"id":"terrain-earthwork","parameters":{"z_m":[0.,0.]}}}));
    assert_eq!(error["result"]["isError"], true);
    let bench = c.call(
        "rcmg_run",
        json!({"id":"terrain-earthwork","preset":"benched-hillside"}),
    );
    assert_eq!(bench["summary"]["cut_m3"].as_f64(), Some(5250.));
    assert_eq!(bench["summary"]["fill_m3"].as_f64(), Some(3600.));
    c.finish();
}

#[test]
fn discover_edit_and_recover() {
    let mut c = Client::new();
    let page = c.call("rcmg_search", json!({"query":"双洞"}));
    assert!(
        page["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["id"] == "civil-portal")
    );
    for patch in [
        json!({"clear_width_m":-1}),
        json!({"unexpected":0}),
        json!({"portal_type":"unknown"}),
    ] {
        let error = c.request(
            "tools/call",
            json!({"name":"rcmg_run","arguments":{"id":"civil-portal","parameters":patch}}),
        );
        assert_eq!(error["result"]["isError"], true);
    }
    let reply = c.call(
        "rcmg_run",
        json!({"id":"civil-portal","parameters":{"clear_width_m":12,"portal_type":"twin"}}),
    );
    assert!((reply["summary"]["clear_height_m"].as_f64().unwrap() - 9.5).abs() < 1e-4);
    let rail = c.call("rcmg_describe", json!({"id":"civil-railway"}));
    assert_eq!(rail["parameters"]["height_m"]["maximum"], 14);
    let pier = c.call(
        "rcmg_run",
        json!({"id":"civil-railway","parameters":{"pile_stub_m":3.,"transition_m":3.2}}),
    );
    assert_eq!(pier["summary"]["components"], 14);
    assert_eq!(pier["geometry"]["tangent_joins"], 6);
    assert_eq!(pier["summary"]["section"]["remaining_dof"], 0);
    for kind in ["box_girder", "truss", "through_arch", "girder"] {
        let r=c.call("rcmg_run",json!({"id":"civil-viaduct","parameters":{"bridge_type":kind,"pier_type":"hammerhead","span_count":3}}));
        assert_eq!(r["summary"]["bridge_type"], kind);
        assert_eq!(r["summary"]["support_count"], 4);
    }
    c.finish();
}

#[test]
fn every_native_preset_is_discoverable_and_callable() {
    let mut c = Client::new();
    let mut offset = 0;
    let mut ids = std::collections::BTreeSet::new();
    loop {
        let r = c.call("rcmg_search", json!({"offset":offset}));
        for item in r["items"].as_array().unwrap() {
            assert!(ids.insert(item["id"].as_str().unwrap().to_owned()));
        }
        if let Some(n) = r["next_offset"].as_u64() {
            offset = n
        } else {
            break;
        }
    }
    let catalog: Value =
        serde_json::from_str(include_str!("../../../docs/examples/catalog.json")).unwrap();
    let mut runs = 0;
    for e in catalog["examples"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["runtime"]["kind"] == "showcase")
    {
        let id = e["runtime"]["case_id"].as_str().unwrap();
        assert!(ids.remove(id));
        let d = c.call("rcmg_describe", json!({"id":id}));
        let presets = d["presets"].as_object().unwrap();
        assert_eq!(
            presets.len(),
            e["runtime"]["presets"].as_object().unwrap().len()
        );
        for (key, input) in presets {
            let r = c.call("rcmg_run", json!({"id":id,"preset":key}));
            assert_eq!(&r["input"], input);
            assert!(r["summary"].is_object());
            runs += 1;
        }
    }
    assert!(ids.is_empty());
    println!("MCP checked {runs} native presets");
    c.finish();
}

#[test]
fn arbitrary_constraints_through_stdio() {
    let mut c = Client::new();
    let help = c.call("rcmg_constraint_help", json!({}));
    assert_eq!(help["relations"].as_object().unwrap().len(), 57);
    assert_eq!(help["relations"]["CurveLengthRelation"]["offset_m"], "f32");
    assert_eq!(help["relations"]["EqualAnglePoints"]["apex_a"], "EntityId");
    for id in ["CurveWeight", "NormalAxis", "CurveDirection"] {
        assert!(help["relations"][id].is_object());
        assert!(help["shape_inputs"][id].as_str().unwrap().len() > 40);
    }
    for id in [
        "constraint-curve-weight",
        "constraint-normal-axis",
        "constraint-curve-direction",
        "constraint-curve-length-relation",
        "constraint-equal-angle-points",
    ] {
        let reply = c.call("rcmg_run", json!({"id":id}));
        assert_eq!(reply["summary"]["converged"], true);
    }
    let mut sample = help["example"].clone();
    let result = c.call("rcmg_solve", sample.clone());
    assert_eq!(result["converged"], true);
    assert_eq!(result["remaining_dof"], 0);
    assert!((result["entities"][2]["Point"]["y"].as_f64().unwrap() + 3.).abs() < 1e-4);
    sample["constraints"][2]["ArcSagittaPoints"]["end"] = json!(300);
    let error = c.request(
        "tools/call",
        json!({"name":"rcmg_solve","arguments":sample}),
    );
    assert_eq!(error["result"]["isError"], true);
    assert!(
        error["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("constraints[2]")
    );
    c.finish();
}
