//! 固定平面网格的细分CPU测量；同一入口可比较实现变更，不等价于App帧率。
use rcmg_core::XYZ;
use rcmg_mesh::HalfEdgeMesh;
use std::{hint::black_box, time::Instant};

fn grid(side: usize) -> HalfEdgeMesh {
    let vertices = (0..=side)
        .flat_map(|y| (0..=side).map(move |x| XYZ::new(x as f32, y as f32, 0.0)))
        .collect();
    let faces = (0..side)
        .flat_map(|y| {
            (0..side).map(move |x| {
                let a = y * (side + 1) + x;
                vec![a, a + 1, a + side + 2, a + side + 1]
            })
        })
        .collect();
    HalfEdgeMesh::new(vertices, faces)
}

fn main() {
    for side in [16, 32, 48] {
        let input = grid(side);
        black_box(input.catmull_clark_subdivide());
        let mut times = Vec::new();
        for _ in 0..7 {
            let start = Instant::now();
            let result = black_box(input.catmull_clark_subdivide());
            times.push(start.elapsed().as_secs_f64() * 1000.0);
            assert_eq!(result.faces.len(), side * side * 4);
        }
        times.sort_by(f64::total_cmp);
        println!(
            "side={side}, faces={}, median_ms={:.6}, samples_ms={times:?}",
            input.faces.len(),
            times[3]
        );
    }
}
