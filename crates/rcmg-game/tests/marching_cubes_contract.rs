//! 独立解析平面对照，防止把单一 case 的占位三角形当成完整算法。
use rcmg_game::volume::{marching_cubes::extract_surface, VoxelGrid};

#[test]
fn marching_cubes_interpolates_plane_across_adjacent_cells() {
    let mut grid = VoxelGrid::new(3, 3, 3);
    for z in 0..3 {
        for y in 0..3 {
            for x in 0..3 {
                grid.set(x, y, z, x as f32 - 0.25);
            }
        }
    }
    let mesh = extract_surface(&grid, 0.0);
    assert_eq!(mesh.len(), 8, "四个穿越单元必须各生成两个三角形");
    let mut area = 0.0;
    for triangle in mesh {
        for p in [triangle.v0, triangle.v1, triangle.v2] {
            assert!((p.x - 0.25).abs() < 1e-6, "必须在边上插值");
        }
        let u = triangle.v1 - triangle.v0;
        let v = triangle.v2 - triangle.v0;
        area += u.cross(v).length() * 0.5;
    }
    assert!((area - 4.0).abs() < 1e-6);
}
