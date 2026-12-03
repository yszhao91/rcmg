use crate::model::*;
use rcmg_core::XYZ;
use serde_json::{Value, json};

/// 原严格 Loop 核：开放方片随迭代细分，输入/输出预算均由原 API 校验。
pub fn subdivision(v: &Value) -> Result<Output, String> {
    use rcmg_mesh::{
        IndexedTriangleMesh, LoopSubdivisionLimits, LoopSubdivisionOptions,
        subdivide_loop_triangles,
    };
    let iterations = count(v, "iterations", 1, 3)?;
    let mesh = IndexedTriangleMesh {
        vertices: vec![[-1., -1., 0.], [1., -1., 0.], [1., 1., 0.], [-1., 1., 0.]],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    };
    let result = subdivide_loop_triangles(
        &mesh,
        LoopSubdivisionOptions { iterations },
        LoopSubdivisionLimits::default(),
    )
    .map_err(|e| e.to_string())?;
    let triangles = result
        .mesh
        .triangles
        .iter()
        .map(|t| t.map(|i| result.mesh.vertices[i].map(f64::from)))
        .collect();
    Ok(Output::mesh(
        json!({"input_triangles":2,"output_triangles":result.report.output_triangles,"vertices":result.report.output_vertices,"iterations":iterations}),
        triangles,
        vec![],
    ))
}

/// 原二次 NURBS 曲面求值；网格是参数采样的显示连接，不冒充自适应曲面剖分。
pub fn surface(v: &Value) -> Result<Output, String> {
    let height = number(v, "height", -4., 4.)? as f32;
    let resolution = count(v, "resolution", 3, 24)?;
    let controls = (0..3)
        .map(|u| {
            (0..3)
                .map(|w| {
                    XYZ::new(
                        u as f32,
                        w as f32,
                        if u == 1 && w == 1 { height } else { 0. },
                    )
                })
                .collect()
        })
        .collect();
    let surface = rcmg_surface::NurbsSurface::new(
        controls,
        vec![0., 0., 0., 1., 1., 1.],
        vec![0., 0., 0., 1., 1., 1.],
        2,
        2,
    );
    let mut lines = Vec::new();
    for i in 0..=resolution {
        let t = i as f32 / resolution as f32;
        lines.push(line(
            (0..=resolution)
                .map(|j| xyz(surface.evaluate(t, j as f32 / resolution as f32)))
                .collect(),
            "#148563",
        ));
        lines.push(line(
            (0..=resolution)
                .map(|j| xyz(surface.evaluate(j as f32 / resolution as f32, t)))
                .collect(),
            "#285ed0",
        ));
    }
    Ok(Output::mesh(
        json!({"center":xyz(surface.evaluate(0.5,0.5)),"degree":[2,2],"display_sampling":resolution}),
        vec![],
        lines,
    ))
}

/// 同一 SIMD 抽象的逐 lane 算术；WASM 当前采用该库原标量回退。
pub fn simd(v: &Value) -> Result<Output, String> {
    let a = array(v, "a", 4)?;
    let b = array(v, "b", 4)?;
    let av = rcmg_simd::F32x4::new(a[0], a[1], a[2], a[3]);
    let bv = rcmg_simd::F32x4::new(b[0], b[1], b[2], b[3]);
    let sum = (av + bv).to_array();
    let product = (av * bv).to_array();
    Ok(Output::mesh(
        json!({"sum":sum,"product":product,"wasm_instruction_acceleration":false}),
        vec![],
        matrix_grid(&product, 4, 0.),
    ))
}
