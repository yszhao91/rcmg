//! 参数化零件的分析网格生成。

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use rcmg_core::XYZ;

use crate::assembly::{AssemblyError, AssemblyResult};
use super::InterferenceChecker;

impl InterferenceChecker {    /// 从参数化生成器生成网格（静态方法）
    pub(super) fn generate_mesh_from_parameters_static(
        generator: &str,
        parameters: &BTreeMap<String, f32>,
    ) -> AssemblyResult<(Vec<XYZ>, Vec<u32>)> {
        match generator {
            "box" => {
                let width = parameters.get("width").copied().unwrap_or(1.0);
                let height = parameters.get("height").copied().unwrap_or(1.0);
                let depth = parameters.get("depth").copied().unwrap_or(1.0);
                Ok(Self::generate_box_mesh(width, height, depth))
            }
            "sphere" => {
                let radius = parameters.get("radius").copied().unwrap_or(1.0);
                let segments = parameters.get("segments").copied().unwrap_or(16.0) as usize;
                let rings = parameters.get("rings").copied().unwrap_or(8.0) as usize;
                Ok(Self::generate_sphere_mesh(radius, segments, rings))
            }
            "cylinder" => {
                let radius = parameters.get("radius").copied().unwrap_or(1.0);
                let height = parameters.get("height").copied().unwrap_or(2.0);
                let segments = parameters.get("segments").copied().unwrap_or(16.0) as usize;
                Ok(Self::generate_cylinder_mesh(radius, height, segments))
            }
            "cone" => {
                let radius = parameters.get("radius").copied().unwrap_or(1.0);
                let height = parameters.get("height").copied().unwrap_or(2.0);
                let segments = parameters.get("segments").copied().unwrap_or(16.0) as usize;
                Ok(Self::generate_cone_mesh(radius, height, segments))
            }
            _ => Err(AssemblyError::UnsupportedOperation(format!(
                "Unknown parametric generator: '{}'",
                generator
            ))),
        }
    }

    fn generate_box_mesh(width: f32, height: f32, depth: f32) -> (Vec<XYZ>, Vec<u32>) {
        let hw = width * 0.5;
        let hh = height * 0.5;
        let hd = depth * 0.5;

        let vertices = vec![
            // Front face
            XYZ::new(-hw, -hh, hd),
            XYZ::new(hw, -hh, hd),
            XYZ::new(hw, hh, hd),
            XYZ::new(-hw, hh, hd),
            // Back face
            XYZ::new(-hw, -hh, -hd),
            XYZ::new(hw, -hh, -hd),
            XYZ::new(hw, hh, -hd),
            XYZ::new(-hw, hh, -hd),
            // Top face
            XYZ::new(-hw, hh, -hd),
            XYZ::new(hw, hh, -hd),
            XYZ::new(hw, hh, hd),
            XYZ::new(-hw, hh, hd),
            // Bottom face
            XYZ::new(-hw, -hh, -hd),
            XYZ::new(hw, -hh, -hd),
            XYZ::new(hw, -hh, hd),
            XYZ::new(-hw, -hh, hd),
            // Right face
            XYZ::new(hw, -hh, -hd),
            XYZ::new(hw, -hh, hd),
            XYZ::new(hw, hh, hd),
            XYZ::new(hw, hh, -hd),
            // Left face
            XYZ::new(-hw, -hh, -hd),
            XYZ::new(-hw, -hh, hd),
            XYZ::new(-hw, hh, hd),
            XYZ::new(-hw, hh, -hd),
        ];

        let indices = vec![
            0, 1, 2, 0, 2, 3, // Front
            4, 6, 5, 4, 7, 6, // Back
            8, 9, 10, 8, 10, 11, // Top
            12, 14, 13, 12, 15, 14, // Bottom
            16, 17, 18, 16, 18, 19, // Right
            20, 22, 21, 20, 23, 22, // Left
        ];

        (vertices, indices)
    }

    fn generate_sphere_mesh(radius: f32, segments: usize, rings: usize) -> (Vec<XYZ>, Vec<u32>) {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        use core::f32::consts::PI;

        // Generate vertices
        for ring in 0..=rings {
            let phi = PI * ring as f32 / rings as f32;
            let sin_phi = phi.sin();
            let cos_phi = phi.cos();

            for segment in 0..=segments {
                let theta = 2.0 * PI * segment as f32 / segments as f32;
                let sin_theta = theta.sin();
                let cos_theta = theta.cos();

                let x = radius * sin_phi * cos_theta;
                let y = radius * cos_phi;
                let z = radius * sin_phi * sin_theta;

                vertices.push(XYZ::new(x, y, z));
            }
        }

        // Generate indices
        for ring in 0..rings {
            for segment in 0..segments {
                let current = (ring * (segments + 1) + segment) as u32;
                let next = current + segments as u32 + 1;

                indices.push(current);
                indices.push(next);
                indices.push(current + 1);

                indices.push(current + 1);
                indices.push(next);
                indices.push(next + 1);
            }
        }

        (vertices, indices)
    }

    fn generate_cylinder_mesh(radius: f32, height: f32, segments: usize) -> (Vec<XYZ>, Vec<u32>) {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        use core::f32::consts::PI;
        let half_height = height * 0.5;

        // Bottom center
        vertices.push(XYZ::new(0.0, -half_height, 0.0));
        // Top center
        vertices.push(XYZ::new(0.0, half_height, 0.0));

        // Generate side vertices
        for i in 0..=segments {
            let theta = 2.0 * PI * i as f32 / segments as f32;
            let x = radius * theta.cos();
            let z = radius * theta.sin();

            vertices.push(XYZ::new(x, -half_height, z)); // Bottom ring
            vertices.push(XYZ::new(x, half_height, z)); // Top ring
        }

        // Bottom cap
        for i in 0..segments {
            let base = 2 + i * 2;
            indices.push(0);
            indices.push((base + 2) as u32);
            indices.push(base as u32);
        }

        // Top cap
        for i in 0..segments {
            let base = 3 + i * 2;
            indices.push(1);
            indices.push(base as u32);
            indices.push((base + 2) as u32);
        }

        // Side faces
        for i in 0..segments {
            let base = 2 + i * 2;
            indices.push(base as u32);
            indices.push((base + 2) as u32);
            indices.push((base + 1) as u32);

            indices.push((base + 1) as u32);
            indices.push((base + 2) as u32);
            indices.push((base + 3) as u32);
        }

        (vertices, indices)
    }

    fn generate_cone_mesh(radius: f32, height: f32, segments: usize) -> (Vec<XYZ>, Vec<u32>) {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        use core::f32::consts::PI;

        // Apex
        vertices.push(XYZ::new(0.0, height, 0.0));
        // Base center
        vertices.push(XYZ::new(0.0, 0.0, 0.0));

        // Generate base vertices
        for i in 0..=segments {
            let theta = 2.0 * PI * i as f32 / segments as f32;
            let x = radius * theta.cos();
            let z = radius * theta.sin();
            vertices.push(XYZ::new(x, 0.0, z));
        }

        // Base cap
        for i in 0..segments {
            indices.push(1);
            indices.push((2 + i + 1) as u32);
            indices.push((2 + i) as u32);
        }

        // Side faces
        for i in 0..segments {
            indices.push(0);
            indices.push((2 + i) as u32);
            indices.push((2 + i + 1) as u32);
        }

        (vertices, indices)
    }
}