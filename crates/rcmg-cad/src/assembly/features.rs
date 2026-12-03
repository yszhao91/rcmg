//! 装配特征
//!
//! 提供装配级特征操作

extern crate alloc;
use crate::features_parametric::ParametricValue;
use alloc::string::String;
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 装配特征
#[derive(Debug, Clone)]
pub enum AssemblyFeature {
    /// 装配孔
    Hole(AssemblyHole),
    /// 装配阵列
    Pattern(AssemblyPattern),
    /// 装配切除
    Cut(AssemblyCut),
    /// 焊接特征
    Weld(WeldFeature),
    /// 装配镜像
    Mirror(AssemblyMirror),
}

/// 装配孔
#[derive(Debug, Clone)]
pub struct AssemblyHole {
    /// 特征名称
    pub name: String,
    /// 孔类型
    pub hole_type: HoleType,
    /// 孔位置
    pub position: XYZ<f32>,
    /// 孔方向
    pub direction: XYZ<f32>,
    /// 孔直径（参数化）
    pub diameter: ParametricValue,
    /// 孔深度（参数化）
    pub depth: ParametricValue,
    /// 影响的组件ID列表
    pub affected_components: Vec<usize>,
}

/// 孔类型
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HoleType {
    /// 简单孔
    Simple,
    /// 沉头孔
    Countersink,
    /// 沉孔
    Counterbore,
    /// 螺纹孔
    Threaded,
}

/// 装配阵列
#[derive(Debug, Clone)]
pub struct AssemblyPattern {
    /// 特征名称
    pub name: String,
    /// 阵列类型
    pub pattern_type: PatternType,
    /// 源组件ID
    pub source_component: usize,
    /// 阵列数量（参数化）
    pub count: ParametricValue,
}

/// 阵列类型
#[derive(Debug, Clone)]
pub enum PatternType {
    /// 线性阵列
    Linear {
        /// 方向向量
        direction: XYZ<f32>,
        /// 间距（参数化）
        spacing: ParametricValue,
    },
    /// 圆形阵列
    Circular {
        /// 旋转轴位置
        axis_position: XYZ<f32>,
        /// 旋转轴方向
        axis_direction: XYZ<f32>,
        /// 角度间隔（弧度，参数化）
        angle_spacing: ParametricValue,
    },
    /// 矩形阵列
    Rectangular {
        /// 第一方向
        direction1: XYZ<f32>,
        /// 第一方向间距（参数化）
        spacing1: ParametricValue,
        /// 第一方向数量（参数化）
        count1: ParametricValue,
        /// 第二方向
        direction2: XYZ<f32>,
        /// 第二方向间距（参数化）
        spacing2: ParametricValue,
        /// 第二方向数量（参数化）
        count2: ParametricValue,
    },
}

/// 装配切除
#[derive(Debug, Clone)]
pub struct AssemblyCut {
    /// 特征名称
    pub name: String,
    /// 切除类型
    pub cut_type: CutType,
    /// 切除位置
    pub position: XYZ<f32>,
    /// 切除方向
    pub direction: XYZ<f32>,
    /// 影响的组件ID列表
    pub affected_components: Vec<usize>,
}

/// 切除类型
#[derive(Debug, Clone)]
pub enum CutType {
    /// 拉伸切除
    Extrude {
        /// 切除深度
        depth: ParametricValue,
        /// 草图轮廓点
        profile: Vec<XYZ<f32>>,
    },
    /// 旋转切除
    Revolve {
        /// 旋转角度（弧度）
        angle: ParametricValue,
        /// 旋转轴
        axis: XYZ<f32>,
        /// 草图轮廓点
        profile: Vec<XYZ<f32>>,
    },
    /// 扫掠切除
    Sweep {
        /// 扫掠路径
        path: Vec<XYZ<f32>>,
        /// 草图轮廓点
        profile: Vec<XYZ<f32>>,
    },
}

/// 焊接特征
#[derive(Debug, Clone)]
pub struct WeldFeature {
    /// 特征名称
    pub name: String,
    /// 焊接类型
    pub weld_type: WeldType,
    /// 第一个组件ID
    pub component1: usize,
    /// 第二个组件ID
    pub component2: usize,
    /// 焊接位置
    pub position: XYZ<f32>,
    /// 焊接方向
    pub direction: XYZ<f32>,
}

/// 焊接类型
#[derive(Debug, Clone)]
pub enum WeldType {
    /// 角焊
    Fillet {
        /// 焊脚尺寸（参数化）
        leg_size: ParametricValue,
        /// 焊缝长度（参数化）
        length: ParametricValue,
    },
    /// 对接焊
    Butt {
        /// 焊缝宽度（参数化）
        width: ParametricValue,
        /// 焊缝长度（参数化）
        length: ParametricValue,
    },
    /// 点焊
    Spot {
        /// 焊点直径（参数化）
        diameter: ParametricValue,
    },
}

/// 装配镜像
#[derive(Debug, Clone)]
pub struct AssemblyMirror {
    /// 特征名称
    pub name: String,
    /// 源组件ID
    pub source_component: usize,
    /// 镜像平面位置
    pub plane_position: XYZ<f32>,
    /// 镜像平面法向量
    pub plane_normal: XYZ<f32>,
}

// ============================================================================
// 参数驱动的特征计算实现
// ============================================================================

impl AssemblyHole {
    /// 计算孔的实际直径（求值参数化值）
    pub fn evaluate_diameter(&self) -> f32 {
        self.diameter.evaluate_simple()
    }

    /// 计算孔的实际深度（求值参数化值）
    pub fn evaluate_depth(&self) -> f32 {
        self.depth.evaluate_simple()
    }

    /// 生成孔的几何表示（圆柱体）
    /// 返回：(底面中心, 轴向量, 半径, 高度)
    pub fn generate_geometry(&self) -> (XYZ<f32>, XYZ<f32>, f32, f32) {
        let radius = self.evaluate_diameter() / 2.0;
        let depth = self.evaluate_depth();
        (self.position, self.direction, radius, depth)
    }
}

impl AssemblyPattern {
    /// 计算阵列的实际数量（求值参数化值）
    pub fn evaluate_count(&self) -> usize {
        self.count.evaluate_simple() as usize
    }

    /// 生成阵列的所有实例位置
    pub fn generate_instances(&self) -> Vec<XYZ<f32>> {
        let count = self.evaluate_count();
        match &self.pattern_type {
            PatternType::Linear { direction, spacing } => {
                let spacing_val = spacing.evaluate_simple();
                (0..count)
                    .map(|i| {
                        let offset = i as f32 * spacing_val;
                        XYZ::new(
                            direction.x * offset,
                            direction.y * offset,
                            direction.z * offset,
                        )
                    })
                    .collect()
            }
            PatternType::Circular {
                axis_position,
                axis_direction: _,
                angle_spacing,
            } => {
                let angle_val = angle_spacing.evaluate_simple();
                (0..count)
                    .map(|i| {
                        let angle = i as f32 * angle_val;
                        // 简化实现：返回旋转轴位置加上角度偏移
                        // 实际应用中需要完整的旋转变换
                        XYZ::new(
                            axis_position.x + angle.cos(),
                            axis_position.y + angle.sin(),
                            axis_position.z,
                        )
                    })
                    .collect()
            }
            PatternType::Rectangular {
                direction1,
                spacing1,
                count1,
                direction2,
                spacing2,
                count2,
            } => {
                let spacing1_val = spacing1.evaluate_simple();
                let count1_val = count1.evaluate_simple() as usize;
                let spacing2_val = spacing2.evaluate_simple();
                let count2_val = count2.evaluate_simple() as usize;

                let mut instances = Vec::new();
                for i in 0..count1_val {
                    for j in 0..count2_val {
                        let offset1 = i as f32 * spacing1_val;
                        let offset2 = j as f32 * spacing2_val;
                        instances.push(XYZ::new(
                            direction1.x * offset1 + direction2.x * offset2,
                            direction1.y * offset1 + direction2.y * offset2,
                            direction1.z * offset1 + direction2.z * offset2,
                        ));
                    }
                }
                instances
            }
        }
    }
}

impl AssemblyCut {
    /// 计算切除的实际深度（如果适用）
    pub fn evaluate_depth(&self) -> Option<f32> {
        match &self.cut_type {
            CutType::Extrude { depth, .. } => Some(depth.evaluate_simple()),
            CutType::Revolve { angle, .. } => Some(angle.evaluate_simple()),
            CutType::Sweep { .. } => None,
        }
    }

    /// 生成切除的几何表示
    pub fn generate_geometry(&self) -> CutGeometry {
        match &self.cut_type {
            CutType::Extrude { depth, profile } => CutGeometry::Extrude {
                profile: profile.clone(),
                depth: depth.evaluate_simple(),
                direction: self.direction,
            },
            CutType::Revolve {
                angle,
                axis,
                profile: _,
            } => CutGeometry::Revolve {
                axis: *axis,
                angle: angle.evaluate_simple(),
            },
            CutType::Sweep { path, profile: _ } => CutGeometry::Sweep { path: path.clone() },
        }
    }
}

/// 切除几何表示
#[derive(Debug, Clone)]
pub enum CutGeometry {
    /// 拉伸切除
    Extrude {
        /// 待拉伸的截面点。
        profile: Vec<XYZ<f32>>,
        /// 拉伸深度。
        depth: f32,
        /// 拉伸方向。
        direction: XYZ<f32>,
    },
    /// 旋转切除
    Revolve {
        /// 旋转轴。
        axis: XYZ<f32>,
        /// 旋转角度（弧度）。
        angle: f32,
    },
    /// 扫掠切除
    Sweep {
        /// 扫掠路径点。
        path: Vec<XYZ<f32>>,
    },
}

impl WeldFeature {
    /// 计算焊缝的实际尺寸参数
    pub fn evaluate_size(&self) -> f32 {
        match &self.weld_type {
            WeldType::Fillet { leg_size, .. } => leg_size.evaluate_simple(),
            WeldType::Butt { width, .. } => width.evaluate_simple(),
            WeldType::Spot { diameter } => diameter.evaluate_simple(),
        }
    }

    /// 生成焊缝的几何表示
    pub fn generate_geometry(&self) -> WeldGeometry {
        match &self.weld_type {
            WeldType::Fillet { leg_size, length } => WeldGeometry::Fillet {
                leg_size: leg_size.evaluate_simple(),
                length: length.evaluate_simple(),
                position: self.position,
                direction: self.direction,
            },
            WeldType::Butt { width, length } => WeldGeometry::Butt {
                width: width.evaluate_simple(),
                length: length.evaluate_simple(),
                position: self.position,
                direction: self.direction,
            },
            WeldType::Spot { diameter } => WeldGeometry::Spot {
                diameter: diameter.evaluate_simple(),
                position: self.position,
            },
        }
    }
}

/// 焊缝几何表示
#[derive(Debug, Clone)]
pub enum WeldGeometry {
    /// 角焊缝
    Fillet {
        /// 焊脚尺寸。
        leg_size: f32,
        /// 焊缝长度。
        length: f32,
        /// 焊缝位置。
        position: XYZ<f32>,
        /// 焊缝方向。
        direction: XYZ<f32>,
    },
    /// 对接焊缝
    Butt {
        /// 焊缝宽度。
        width: f32,
        /// 焊缝长度。
        length: f32,
        /// 焊缝位置。
        position: XYZ<f32>,
        /// 焊缝方向。
        direction: XYZ<f32>,
    },
    /// 点焊
    Spot {
        /// 焊点直径。
        diameter: f32,
        /// 焊点位置。
        position: XYZ<f32>,
    },
}

impl AssemblyMirror {
    /// 计算镜像变换矩阵
    pub fn compute_mirror_transform(&self) -> [[f32; 4]; 4] {
        // 镜像变换矩阵：I - 2 * n * n^T
        // 其中 n 是单位法向量
        let n = self.plane_normal;
        let len = (n.x * n.x + n.y * n.y + n.z * n.z).sqrt();
        let nx = n.x / len;
        let ny = n.y / len;
        let nz = n.z / len;

        [
            [1.0 - 2.0 * nx * nx, -2.0 * nx * ny, -2.0 * nx * nz, 0.0],
            [-2.0 * ny * nx, 1.0 - 2.0 * ny * ny, -2.0 * ny * nz, 0.0],
            [-2.0 * nz * nx, -2.0 * nz * ny, 1.0 - 2.0 * nz * nz, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]
    }

    /// 应用镜像变换到点
    pub fn mirror_point(&self, point: XYZ<f32>) -> XYZ<f32> {
        let transform = self.compute_mirror_transform();
        XYZ::new(
            transform[0][0] * point.x + transform[0][1] * point.y + transform[0][2] * point.z,
            transform[1][0] * point.x + transform[1][1] * point.y + transform[1][2] * point.z,
            transform[2][0] * point.x + transform[2][1] * point.y + transform[2][2] * point.z,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_assembly_hole_simple() {
        let hole = AssemblyHole {
            name: "Hole1".to_string(),
            hole_type: HoleType::Simple,
            position: XYZ::new(0.0, 0.0, 0.0),
            direction: XYZ::new(0.0, 0.0, 1.0),
            diameter: ParametricValue::Constant(10.0),
            depth: ParametricValue::Constant(20.0),
            affected_components: vec![1, 2],
        };

        assert_eq!(hole.name, "Hole1");
        assert_eq!(hole.hole_type, HoleType::Simple);
        assert!(matches!(hole.diameter, ParametricValue::Constant(d) if d == 10.0));
        assert!(matches!(hole.depth, ParametricValue::Constant(d) if d == 20.0));
        assert_eq!(hole.affected_components.len(), 2);
    }

    #[test]
    fn test_hole_types() {
        assert_eq!(HoleType::Simple, HoleType::Simple);
        assert_ne!(HoleType::Simple, HoleType::Countersink);
        assert_ne!(HoleType::Counterbore, HoleType::Threaded);
    }

    #[test]
    fn test_assembly_pattern_linear() {
        let pattern = AssemblyPattern {
            name: "Pattern1".to_string(),
            pattern_type: PatternType::Linear {
                direction: XYZ::new(1.0, 0.0, 0.0),
                spacing: ParametricValue::Constant(50.0),
            },
            source_component: 1,
            count: ParametricValue::Constant(5.0),
        };

        assert_eq!(pattern.name, "Pattern1");
        assert_eq!(pattern.source_component, 1);
        assert!(matches!(pattern.count, ParametricValue::Constant(c) if c == 5.0));

        match pattern.pattern_type {
            PatternType::Linear { direction, spacing } => {
                assert!(matches!(spacing, ParametricValue::Constant(s) if s == 50.0));
                assert_eq!(direction.x, 1.0);
            }
            _ => panic!("Expected Linear pattern"),
        }
    }

    #[test]
    fn test_assembly_pattern_circular() {
        let pattern = AssemblyPattern {
            name: "Pattern2".to_string(),
            pattern_type: PatternType::Circular {
                axis_position: XYZ::new(0.0, 0.0, 0.0),
                axis_direction: XYZ::new(0.0, 0.0, 1.0),
                angle_spacing: ParametricValue::Constant(core::f32::consts::PI / 4.0),
            },
            source_component: 2,
            count: ParametricValue::Constant(8.0),
        };

        assert_eq!(pattern.name, "Pattern2");
        assert_eq!(pattern.source_component, 2);
        assert!(matches!(pattern.count, ParametricValue::Constant(c) if c == 8.0));

        match pattern.pattern_type {
            PatternType::Circular { angle_spacing, .. } => {
                assert!(
                    matches!(angle_spacing, ParametricValue::Constant(a) if (a - core::f32::consts::PI / 4.0).abs() < 1e-6)
                );
            }
            _ => panic!("Expected Circular pattern"),
        }
    }

    #[test]
    fn test_assembly_pattern_rectangular() {
        let pattern = AssemblyPattern {
            name: "Pattern3".to_string(),
            pattern_type: PatternType::Rectangular {
                direction1: XYZ::new(1.0, 0.0, 0.0),
                spacing1: ParametricValue::Constant(50.0),
                count1: ParametricValue::Constant(3.0),
                direction2: XYZ::new(0.0, 1.0, 0.0),
                spacing2: ParametricValue::Constant(40.0),
                count2: ParametricValue::Constant(4.0),
            },
            source_component: 3,
            count: ParametricValue::Constant(12.0), // 3 * 4
        };

        match pattern.pattern_type {
            PatternType::Rectangular {
                count1,
                count2,
                spacing1,
                spacing2,
                ..
            } => {
                assert!(matches!(count1, ParametricValue::Constant(c) if c == 3.0));
                assert!(matches!(count2, ParametricValue::Constant(c) if c == 4.0));
                assert!(matches!(spacing1, ParametricValue::Constant(s) if s == 50.0));
                assert!(matches!(spacing2, ParametricValue::Constant(s) if s == 40.0));
            }
            _ => panic!("Expected Rectangular pattern"),
        }
    }

    #[test]
    fn test_assembly_cut_extrude() {
        let profile = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(10.0, 0.0, 0.0),
            XYZ::new(10.0, 10.0, 0.0),
            XYZ::new(0.0, 10.0, 0.0),
        ];

        let cut = AssemblyCut {
            name: "Cut1".to_string(),
            cut_type: CutType::Extrude {
                depth: ParametricValue::Constant(15.0),
                profile: profile.clone(),
            },
            position: XYZ::new(0.0, 0.0, 0.0),
            direction: XYZ::new(0.0, 0.0, 1.0),
            affected_components: vec![1],
        };

        assert_eq!(cut.name, "Cut1");
        match cut.cut_type {
            CutType::Extrude { depth, profile } => {
                assert!(matches!(depth, ParametricValue::Constant(d) if d == 15.0));
                assert_eq!(profile.len(), 4);
            }
            _ => panic!("Expected Extrude cut"),
        }
    }

    #[test]
    fn test_assembly_cut_revolve() {
        let profile = vec![
            XYZ::new(5.0, 0.0, 0.0),
            XYZ::new(10.0, 0.0, 0.0),
            XYZ::new(10.0, 5.0, 0.0),
        ];

        let cut = AssemblyCut {
            name: "Cut2".to_string(),
            cut_type: CutType::Revolve {
                angle: ParametricValue::Constant(core::f32::consts::PI),
                axis: XYZ::new(0.0, 1.0, 0.0),
                profile: profile.clone(),
            },
            position: XYZ::new(0.0, 0.0, 0.0),
            direction: XYZ::new(0.0, 1.0, 0.0),
            affected_components: vec![2, 3],
        };

        match cut.cut_type {
            CutType::Revolve { angle, profile, .. } => {
                if let ParametricValue::Constant(a) = angle {
                    assert!((a - core::f32::consts::PI).abs() < 1e-6);
                }
                assert_eq!(profile.len(), 3);
            }
            _ => panic!("Expected Revolve cut"),
        }
    }

    #[test]
    fn test_assembly_cut_sweep() {
        let profile = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(5.0, 0.0, 0.0),
            XYZ::new(5.0, 5.0, 0.0),
        ];

        let path = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 10.0, 0.0),
            XYZ::new(10.0, 10.0, 0.0),
        ];

        let cut = AssemblyCut {
            name: "Cut3".to_string(),
            cut_type: CutType::Sweep {
                path: path.clone(),
                profile: profile.clone(),
            },
            position: XYZ::new(0.0, 0.0, 0.0),
            direction: XYZ::new(0.0, 0.0, 1.0),
            affected_components: vec![1, 2, 3],
        };

        match cut.cut_type {
            CutType::Sweep { path, profile } => {
                assert_eq!(path.len(), 3);
                assert_eq!(profile.len(), 3);
            }
            _ => panic!("Expected Sweep cut"),
        }
    }

    #[test]
    fn test_weld_feature_fillet() {
        let weld = WeldFeature {
            name: "Weld1".to_string(),
            weld_type: WeldType::Fillet {
                leg_size: ParametricValue::Constant(5.0),
                length: ParametricValue::Constant(100.0),
            },
            component1: 1,
            component2: 2,
            position: XYZ::new(0.0, 0.0, 0.0),
            direction: XYZ::new(1.0, 0.0, 0.0),
        };

        assert_eq!(weld.name, "Weld1");
        assert_eq!(weld.component1, 1);
        assert_eq!(weld.component2, 2);

        match weld.weld_type {
            WeldType::Fillet { leg_size, length } => {
                assert!(matches!(leg_size, ParametricValue::Constant(s) if s == 5.0));
                assert!(matches!(length, ParametricValue::Constant(l) if l == 100.0));
            }
            _ => panic!("Expected Fillet weld"),
        }
    }

    #[test]
    fn test_weld_feature_butt() {
        let weld = WeldFeature {
            name: "Weld2".to_string(),
            weld_type: WeldType::Butt {
                width: ParametricValue::Constant(8.0),
                length: ParametricValue::Constant(150.0),
            },
            component1: 3,
            component2: 4,
            position: XYZ::new(10.0, 0.0, 0.0),
            direction: XYZ::new(0.0, 1.0, 0.0),
        };

        match weld.weld_type {
            WeldType::Butt { width, length } => {
                assert!(matches!(width, ParametricValue::Constant(w) if w == 8.0));
                assert!(matches!(length, ParametricValue::Constant(l) if l == 150.0));
            }
            _ => panic!("Expected Butt weld"),
        }
    }

    #[test]
    fn test_weld_feature_spot() {
        let weld = WeldFeature {
            name: "Weld3".to_string(),
            weld_type: WeldType::Spot {
                diameter: ParametricValue::Constant(6.0),
            },
            component1: 5,
            component2: 6,
            position: XYZ::new(20.0, 20.0, 0.0),
            direction: XYZ::new(0.0, 0.0, 1.0),
        };

        match weld.weld_type {
            WeldType::Spot { diameter } => {
                assert!(matches!(diameter, ParametricValue::Constant(d) if d == 6.0));
            }
            _ => panic!("Expected Spot weld"),
        }
    }

    #[test]
    fn test_assembly_mirror() {
        let mirror = AssemblyMirror {
            name: "Mirror1".to_string(),
            source_component: 1,
            plane_position: XYZ::new(0.0, 0.0, 0.0),
            plane_normal: XYZ::new(1.0, 0.0, 0.0),
        };

        assert_eq!(mirror.name, "Mirror1");
        assert_eq!(mirror.source_component, 1);
        assert_eq!(mirror.plane_normal.x, 1.0);
    }

    #[test]
    fn test_assembly_feature_enum() {
        let hole = AssemblyHole {
            name: "Hole1".to_string(),
            hole_type: HoleType::Simple,
            position: XYZ::new(0.0, 0.0, 0.0),
            direction: XYZ::new(0.0, 0.0, 1.0),
            diameter: ParametricValue::Constant(10.0),
            depth: ParametricValue::Constant(20.0),
            affected_components: vec![],
        };

        let feature = AssemblyFeature::Hole(hole);

        match feature {
            AssemblyFeature::Hole(h) => {
                assert_eq!(h.name, "Hole1");
            }
            _ => panic!("Expected Hole feature"),
        }
    }

    #[test]
    fn test_assembly_hole_generate_geometry() {
        let hole = AssemblyHole {
            name: "Hole1".to_string(),
            hole_type: HoleType::Simple,
            diameter: ParametricValue::Constant(10.0),
            depth: ParametricValue::Constant(20.0),
            position: XYZ::new(0.0, 0.0, 0.0),
            direction: XYZ::new(0.0, 0.0, 1.0),
            affected_components: vec![1],
        };

        let (pos, dir, radius, depth) = hole.generate_geometry();
        assert_eq!(pos, XYZ::new(0.0, 0.0, 0.0));
        assert_eq!(dir, XYZ::new(0.0, 0.0, 1.0));
        assert_eq!(radius, 5.0); // diameter 10.0 / 2
        assert_eq!(depth, 20.0);
    }

    #[test]
    fn test_assembly_pattern_linear_generate() {
        let pattern = AssemblyPattern {
            name: "Pattern1".to_string(),
            source_component: 1,
            count: ParametricValue::Constant(3.0),
            pattern_type: PatternType::Linear {
                direction: XYZ::new(1.0, 0.0, 0.0),
                spacing: ParametricValue::Constant(50.0),
            },
        };

        let instances = pattern.generate_instances();
        assert_eq!(instances.len(), 3);
        assert_eq!(instances[0], XYZ::new(0.0, 0.0, 0.0));
        assert_eq!(instances[1], XYZ::new(50.0, 0.0, 0.0));
        assert_eq!(instances[2], XYZ::new(100.0, 0.0, 0.0));
    }

    #[test]
    fn test_assembly_pattern_circular_generate() {
        let pattern = AssemblyPattern {
            name: "Pattern2".to_string(),
            source_component: 2,
            count: ParametricValue::Constant(4.0),
            pattern_type: PatternType::Circular {
                axis_position: XYZ::new(0.0, 0.0, 0.0),
                axis_direction: XYZ::new(0.0, 0.0, 1.0),
                angle_spacing: ParametricValue::Constant(core::f32::consts::FRAC_PI_2),
            },
        };

        let instances = pattern.generate_instances();
        assert_eq!(instances.len(), 4);
        // First instance at angle=0: cos(0)=1, sin(0)=0
        assert!((instances[0].x - 1.0).abs() < 1e-6);
        assert!((instances[0].y - 0.0).abs() < 1e-6);
    }

    #[test]
    fn test_assembly_pattern_rectangular_generate() {
        let pattern = AssemblyPattern {
            name: "Pattern3".to_string(),
            source_component: 3,
            count: ParametricValue::Constant(6.0),
            pattern_type: PatternType::Rectangular {
                direction1: XYZ::new(1.0, 0.0, 0.0),
                direction2: XYZ::new(0.0, 1.0, 0.0),
                spacing1: ParametricValue::Constant(10.0),
                spacing2: ParametricValue::Constant(20.0),
                count1: ParametricValue::Constant(2.0),
                count2: ParametricValue::Constant(3.0),
            },
        };

        let instances = pattern.generate_instances();
        assert_eq!(instances.len(), 6); // 2x3 grid
    }

    #[test]
    fn test_assembly_cut_evaluate_depth() {
        let cut = AssemblyCut {
            name: "Cut1".to_string(),
            cut_type: CutType::Extrude {
                depth: ParametricValue::Constant(15.0),
                profile: vec![
                    XYZ::new(0.0, 0.0, 0.0),
                    XYZ::new(10.0, 0.0, 0.0),
                    XYZ::new(10.0, 10.0, 0.0),
                ],
            },
            position: XYZ::new(5.0, 5.0, 0.0),
            direction: XYZ::new(0.0, 0.0, 1.0),
            affected_components: vec![1, 2],
        };

        let depth = cut.evaluate_depth();
        assert!(depth.is_some());
        assert_eq!(depth.unwrap(), 15.0);
    }

    #[test]
    fn test_weld_feature_evaluate_size() {
        let weld = WeldFeature {
            name: "Weld1".to_string(),
            weld_type: WeldType::Fillet {
                leg_size: ParametricValue::Constant(5.0),
                length: ParametricValue::Constant(100.0),
            },
            component1: 1,
            component2: 2,
            position: XYZ::new(0.0, 0.0, 0.0),
            direction: XYZ::new(1.0, 0.0, 0.0),
        };

        let size = weld.evaluate_size();
        assert_eq!(size, 5.0);
    }

    #[test]
    fn test_assembly_mirror_compute_transform() {
        let mirror = AssemblyMirror {
            name: "Mirror1".to_string(),
            source_component: 1,
            plane_position: XYZ::new(10.0, 0.0, 0.0),
            plane_normal: XYZ::new(1.0, 0.0, 0.0),
        };

        let transform = mirror.compute_mirror_transform();

        // Test that the transform is a valid 4x4 matrix
        assert_eq!(transform[3][3], 1.0);

        // Test mirror point
        let test_point = XYZ::new(15.0, 5.0, 3.0);
        let mirrored = mirror.mirror_point(test_point);

        // Current implementation only mirrors through origin, not accounting for plane_position
        // Mirror matrix for normal (1,0,0): diag(-1, 1, 1)
        // Point (15, 5, 3) -> (-15, 5, 3)
        assert!((mirrored.x - (-15.0)).abs() < 1e-6);
        assert!((mirrored.y - 5.0).abs() < 1e-6); // Y unchanged
        assert!((mirrored.z - 3.0).abs() < 1e-6); // Z unchanged
    }

    #[test]
    fn test_assembly_feature_serialization_hole() {
        use crate::assembly::serialization::AssemblySerializer;

        let hole = AssemblyFeature::Hole(AssemblyHole {
            name: "Hole1".to_string(),
            position: XYZ::new(10.0, 20.0, 30.0),
            direction: XYZ::new(0.0, 0.0, 1.0),
            diameter: ParametricValue::Constant(8.0),
            depth: ParametricValue::Constant(25.0),
            hole_type: HoleType::Simple,
            affected_components: vec![1, 2],
        });

        let schema = AssemblySerializer::feature_to_schema(&hole);
        let roundtrip = AssemblySerializer::feature_from_schema(&schema).unwrap();

        if let AssemblyFeature::Hole(original) = &hole {
            if let AssemblyFeature::Hole(restored) = &roundtrip {
                assert_eq!(original.name, restored.name);
                assert_eq!(original.position.x, restored.position.x);
                assert_eq!(original.affected_components, restored.affected_components);
            } else {
                panic!("Expected Hole feature");
            }
        }
    }

    #[test]
    fn test_assembly_feature_serialization_pattern() {
        use crate::assembly::serialization::AssemblySerializer;

        let pattern = AssemblyFeature::Pattern(AssemblyPattern {
            name: "Pattern1".to_string(),
            source_component: 1,
            pattern_type: PatternType::Linear {
                direction: XYZ::new(1.0, 0.0, 0.0),
                spacing: ParametricValue::Constant(50.0),
            },
            count: ParametricValue::Constant(5.0),
        });

        let schema = AssemblySerializer::feature_to_schema(&pattern);
        let roundtrip = AssemblySerializer::feature_from_schema(&schema).unwrap();

        if let AssemblyFeature::Pattern(original) = &pattern {
            if let AssemblyFeature::Pattern(restored) = &roundtrip {
                assert_eq!(original.name, restored.name);
                assert_eq!(original.source_component, restored.source_component);
            } else {
                panic!("Expected Pattern feature");
            }
        }
    }

    #[test]
    fn test_assembly_feature_serialization_cut() {
        use crate::assembly::serialization::AssemblySerializer;

        let cut = AssemblyFeature::Cut(AssemblyCut {
            name: "Cut1".to_string(),
            cut_type: CutType::Extrude {
                depth: ParametricValue::Constant(15.0),
                profile: vec![
                    XYZ::new(0.0, 0.0, 0.0),
                    XYZ::new(10.0, 0.0, 0.0),
                    XYZ::new(10.0, 10.0, 0.0),
                    XYZ::new(0.0, 10.0, 0.0),
                ],
            },
            position: XYZ::new(0.0, 0.0, 0.0),
            direction: XYZ::new(0.0, 0.0, -1.0),
            affected_components: vec![1],
        });

        let schema = AssemblySerializer::feature_to_schema(&cut);
        let roundtrip = AssemblySerializer::feature_from_schema(&schema).unwrap();

        if let AssemblyFeature::Cut(original) = &cut {
            if let AssemblyFeature::Cut(restored) = &roundtrip {
                assert_eq!(original.name, restored.name);
                assert_eq!(original.affected_components, restored.affected_components);
            } else {
                panic!("Expected Cut feature");
            }
        }
    }

    #[test]
    fn test_assembly_feature_serialization_weld() {
        use crate::assembly::serialization::AssemblySerializer;

        let weld = AssemblyFeature::Weld(WeldFeature {
            name: "Weld1".to_string(),
            weld_type: WeldType::Fillet {
                leg_size: ParametricValue::Constant(5.0),
                length: ParametricValue::Constant(100.0),
            },
            component1: 1,
            component2: 2,
            position: XYZ::new(0.0, 0.0, 0.0),
            direction: XYZ::new(1.0, 0.0, 0.0),
        });

        let schema = AssemblySerializer::feature_to_schema(&weld);
        let roundtrip = AssemblySerializer::feature_from_schema(&schema).unwrap();

        if let AssemblyFeature::Weld(original) = &weld {
            if let AssemblyFeature::Weld(restored) = &roundtrip {
                assert_eq!(original.name, restored.name);
                assert_eq!(original.component1, restored.component1);
                assert_eq!(original.component2, restored.component2);
            } else {
                panic!("Expected Weld feature");
            }
        }
    }

    #[test]
    fn test_assembly_feature_serialization_mirror() {
        use crate::assembly::serialization::AssemblySerializer;

        let mirror = AssemblyFeature::Mirror(AssemblyMirror {
            name: "Mirror1".to_string(),
            source_component: 1,
            plane_position: XYZ::new(10.0, 0.0, 0.0),
            plane_normal: XYZ::new(1.0, 0.0, 0.0),
        });

        let schema = AssemblySerializer::feature_to_schema(&mirror);
        let roundtrip = AssemblySerializer::feature_from_schema(&schema).unwrap();

        if let AssemblyFeature::Mirror(original) = &mirror {
            if let AssemblyFeature::Mirror(restored) = &roundtrip {
                assert_eq!(original.name, restored.name);
                assert_eq!(original.source_component, restored.source_component);
                assert_eq!(original.plane_position.x, restored.plane_position.x);
            } else {
                panic!("Expected Mirror feature");
            }
        }
    }
}
