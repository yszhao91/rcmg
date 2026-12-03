//! CAD 特征操作示例
//!
//! 演示如何使用 rcmg-cad 库进行拉伸、旋转等特征操作。

use rcmg_cad::{Profile, extrude};
use rcmg_core::XYZ;

fn main() {
    println!("=== CAD 特征操作示例 ===\n");

    // 示例 1：拉伸矩形
    println!("--- 示例 1：拉伸矩形 ---\n");

    let rectangle = Profile::rectangle(2.0, 1.0);

    println!("草图：");
    println!("  - 轮廓：矩形 2.0 x 1.0");
    println!("  - 拉伸距离：3.0\n");

    let extruded = extrude(&rectangle, 3.0);

    println!("拉伸结果：");
    println!("  - 顶点数：{}", extruded.vertices.len());
    println!("  - 三角形数：{}", extruded.indices.len() / 3);
    println!("  - 理论体积：{:.2} 立方单位\n", 2.0 * 1.0 * 3.0);

    // 示例 2：拉伸圆形
    println!("--- 示例 2：拉伸圆形（圆柱体）---\n");

    let circle = Profile::circle(0.5, 32); // 32 段

    println!("草图：");
    println!("  - 轮廓：圆形 (半径 0.5, 32 段)");
    println!("  - 拉伸距离：2.0\n");

    let cylinder = extrude(&circle, 2.0);

    println!("拉伸结果：");
    println!("  - 顶点数：{}", cylinder.vertices.len());
    println!("  - 三角形数：{}", cylinder.indices.len() / 3);

    // 理论体积：π * r² * h = π * 0.5² * 2 = 0.5π ≈ 1.57
    let theoretical_volume = std::f32::consts::PI * 0.5_f32.powi(2) * 2.0;
    println!("  - 理论体积：{:.2} 立方单位\n", theoretical_volume);

    // 示例 3：拉伸正六边形
    println!("--- 示例 3：拉伸正六边形 ---\n");

    let hexagon_points: Vec<XYZ<f32>> = (0..6)
        .map(|i| {
            let angle = (i as f32) * std::f32::consts::PI / 3.0;
            XYZ::new(angle.cos(), angle.sin(), 0.0)
        })
        .collect();

    let hexagon = Profile::new(hexagon_points);

    println!("草图：");
    println!("  - 轮廓：正六边形 (外接圆半径 1.0)");
    println!("  - 拉伸距离：1.5\n");

    let hexagonal_prism = extrude(&hexagon, 1.5);

    println!("拉伸结果：");
    println!("  - 顶点数：{}", hexagonal_prism.vertices.len());
    println!("  - 三角形数：{}", hexagonal_prism.indices.len() / 3);

    // 理论体积：(3√3/2) * a² * h，其中 a ≈ 1（边长）
    let theoretical_hex_volume = (3.0 * 3.0_f32.sqrt() / 2.0) * 1.0 * 1.5;
    println!("  - 理论体积：{:.2} 立方单位\n", theoretical_hex_volume);

    // 示例 4：自定义轮廓（L 形）
    println!("--- 示例 4：拉伸 L 形轮廓 ---\n");

    let l_shape = Profile::new(vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
        XYZ::new(2.0, 0.5, 0.0),
        XYZ::new(0.5, 0.5, 0.0),
        XYZ::new(0.5, 2.0, 0.0),
        XYZ::new(0.0, 2.0, 0.0),
    ]);

    println!("草图：");
    println!("  - 轮廓：L 形 (2x2, 宽度 0.5)");
    println!("  - 拉伸距离：1.0\n");

    let l_prism = extrude(&l_shape, 1.0);

    println!("拉伸结果：");
    println!("  - 顶点数：{}", l_prism.vertices.len());
    println!("  - 三角形数：{}", l_prism.indices.len() / 3);

    // 理论体积：(2*0.5 + 1.5*0.5) * 1.0 = 1.75
    let theoretical_l_volume = (2.0 * 0.5 + 1.5 * 0.5) * 1.0;
    println!("  - 理论体积：{:.2} 立方单位", theoretical_l_volume);

    // 示例 5：多段圆形（不同分辨率）
    println!("\n--- 示例 5：圆形分辨率对比 ---\n");

    for segments in [8, 16, 32, 64] {
        let circle = Profile::circle(1.0, segments);
        let result = extrude(&circle, 1.0);
        println!(
            "  {} 段：{} 顶点，{} 三角形",
            segments,
            result.vertices.len(),
            result.indices.len() / 3
        );
    }
}
