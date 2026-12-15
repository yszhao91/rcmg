//! 示例输入预算及显示回执；没有求交、求解或几何修改实现。
use serde::Serialize;
use serde_json::{Value, json};
pub type Point = [f64; 3];
#[derive(Clone, Serialize)]
pub struct Path {
    pub points: Vec<Point>,
    pub color: &'static str,
    /// 离散点集不连成折线；显示层只读取该标记，不改变原计算输入。
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub points_only: bool,
    /// 原Owner已证的共面分片边；保留原线，仅允许显示策略切换。
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub surface_partition: bool,
    /// 原Topo确认的周期参数接缝；保留原边槽位，只在实体棱线呈现中默认不绘制。
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub parameter_seam: bool,
    /// 内核按相切截面放样的分片交界，仍保留原始拓扑线。
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub tangent_join: bool,
}
#[derive(Clone, Serialize)]
pub struct Label {
    pub point: Point,
    pub text: String,
}
#[derive(Clone, Serialize)]
pub struct Scene {
    pub dimension: u8,
    pub lines: Vec<Path>,
    pub triangles: Vec<[Point; 3]>,
    pub labels: Vec<Label>,
}
#[derive(Serialize)]
pub struct Frame {
    pub title: String,
    pub summary: Value,
    pub scene: Scene,
}
#[derive(Serialize)]
pub struct Output {
    pub summary: Value,
    pub scene: Scene,
    /// 同一次原核操作的有序快照；不另建作者、历史或几何实现。
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub frames: Vec<Frame>,
}
impl Output {
    pub fn plot(summary: Value, lines: Vec<Path>) -> Self {
        Self {
            summary,
            frames: vec![],
            scene: Scene {
                dimension: 2,
                lines,
                triangles: vec![],
                labels: vec![],
            },
        }
    }
    pub fn mesh(summary: Value, triangles: Vec<[Point; 3]>, lines: Vec<Path>) -> Self {
        Self {
            summary,
            frames: vec![],
            scene: Scene {
                dimension: 3,
                lines,
                triangles,
                labels: vec![],
            },
        }
    }
    pub fn with_labels(mut self, labels: Vec<Label>) -> Self {
        self.scene.labels = labels;
        self
    }
}
pub fn line(points: Vec<Point>, color: &'static str) -> Path {
    Path {
        points,
        color,
        points_only: false,
        surface_partition: false,
        parameter_seam: false,
        tangent_join: false,
    }
}
pub fn number(v: &Value, name: &str, low: f64, high: f64) -> Result<f64, String> {
    let x = v
        .get(name)
        .and_then(Value::as_f64)
        .ok_or_else(|| format!("Missing numeric input: {name}"))?;
    if !x.is_finite() || x < low || x > high {
        return Err(format!("{name} outside [{low},{high}]"));
    }
    Ok(x)
}
pub fn count(v: &Value, name: &str, low: usize, high: usize) -> Result<usize, String> {
    let n = v
        .get(name)
        .and_then(Value::as_u64)
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| format!("Missing integer input: {name}"))?;
    if n < low || n > high {
        return Err(format!("{name} outside [{low},{high}]"));
    }
    Ok(n)
}
pub fn array(v: &Value, name: &str, len: usize) -> Result<Vec<f32>, String> {
    array64(v, name, len).map(|values| values.into_iter().map(|x| x as f32).collect())
}
/// f64入口直接保留JSON数值，不能为了复用f32示例而缩窄精度。
pub fn array64(v: &Value, name: &str, len: usize) -> Result<Vec<f64>, String> {
    let a = v
        .get(name)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("Missing array: {name}"))?;
    if a.len() != len {
        return Err(format!("{name} requires {len} numbers"));
    }
    a.iter()
        .map(|x| {
            x.as_f64()
                .filter(|x| x.is_finite() && x.abs() <= 1e6)
                .ok_or_else(|| format!("Invalid value in {name}"))
        })
        .collect()
}
pub fn xyz(p: rcmg_core::XYZ<f32>) -> Point {
    [f64::from(p.x), f64::from(p.y), f64::from(p.z)]
}
pub fn matrix_grid(values: &[f32], columns: usize, shift: f64) -> Vec<Path> {
    values
        .iter()
        .enumerate()
        .map(|(i, x)| {
            line(
                vec![
                    [shift + (i % columns) as f64, 0., 0.],
                    [
                        shift + (i % columns) as f64,
                        f64::from(*x),
                        (i / columns) as f64,
                    ],
                ],
                "#285ed0",
            )
        })
        .collect()
}
pub fn finite_output(output: &Output) -> Result<(), String> {
    for scene in
        core::iter::once(&output.scene).chain(output.frames.iter().map(|frame| &frame.scene))
    {
        let all = scene
            .lines
            .iter()
            .flat_map(|l| l.points.iter())
            .chain(scene.triangles.iter().flat_map(|t| t.iter()));
        if all
            .chain(scene.labels.iter().map(|label| &label.point))
            .flatten()
            .any(|x| !x.is_finite())
        {
            return Err("Kernel returned non-finite display coordinates".into());
        }
    }
    Ok(())
}
pub fn catalog() -> Value {
    json!(
        rcmg::architecture::CAPABILITY_BOUNDARIES
            .iter()
            .map(|b| json!({
                "id":format!("{:?}", b.capability), "owner":b.owner, "path":b.canonical_path
            }))
            .collect::<Vec<_>>()
    )
}
