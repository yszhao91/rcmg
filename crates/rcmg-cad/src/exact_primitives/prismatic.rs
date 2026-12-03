//! 拉伸类精确基本体。

extern crate alloc;

use alloc::{format, vec};
use rcmg_topo::BRepTopology;

use crate::extrude_exact_regions;

use super::profile::{polyline_loop, region};
use super::types::positive;
use super::{
    ExactPrimitiveError, ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions,
};

impl ExactPrimitiveFactory {
    /// 构造长方体；`size` 分别沿坐标架 X、Y、Z 轴。
    pub fn cuboid(
        frame: ExactPrimitiveFrame,
        size: [f32; 3],
        options: ExactPrimitiveOptions,
    ) -> Result<BRepTopology, ExactPrimitiveError> {
        if !size.into_iter().all(positive) {
            return Err(ExactPrimitiveError::InvalidDimensions);
        }
        let options = options.validate()?;
        let origin = frame.origin;
        let x = frame.x_axis * size[0];
        let y = frame.y_axis * size[1];
        let outer = polyline_loop(
            "cuboid/outer",
            &[origin, origin + x, origin + x + y, origin + y],
        );
        extrude(frame, region("cuboid", outer, Vec::new()), size[2], options)
    }

    /// 构造贯通矩形管；壁厚分别作用于 X、Y 两个截面方向。
    pub fn rectangular_tube(
        frame: ExactPrimitiveFrame,
        outer_size: [f32; 2],
        wall_thickness: [f32; 2],
        depth: f32,
        options: ExactPrimitiveOptions,
    ) -> Result<BRepTopology, ExactPrimitiveError> {
        if !outer_size.into_iter().all(positive)
            || !wall_thickness.into_iter().all(positive)
            || !positive(depth)
            || wall_thickness[0] * 2.0 >= outer_size[0]
            || wall_thickness[1] * 2.0 >= outer_size[1]
        {
            return Err(ExactPrimitiveError::InvalidDimensions);
        }
        let options = options.validate()?;
        let origin = frame.origin;
        let x = frame.x_axis;
        let y = frame.y_axis;
        let outer = polyline_loop(
            "rectangular_tube/outer",
            &[
                origin,
                origin + x * outer_size[0],
                origin + x * outer_size[0] + y * outer_size[1],
                origin + y * outer_size[1],
            ],
        );
        let minimum = origin + x * wall_thickness[0] + y * wall_thickness[1];
        let maximum = origin
            + x * (outer_size[0] - wall_thickness[0])
            + y * (outer_size[1] - wall_thickness[1]);
        let hole = polyline_loop(
            "rectangular_tube/inner",
            &[
                minimum,
                minimum + y * (maximum - minimum).dot(y),
                maximum,
                minimum + x * (maximum - minimum).dot(x),
            ],
        );
        extrude(
            frame,
            region("rectangular_tube", outer, vec![hole]),
            depth,
            options,
        )
    }
}

fn extrude(
    frame: ExactPrimitiveFrame,
    profile: crate::ExactProfileRegion,
    depth: f32,
    options: ExactPrimitiveOptions,
) -> Result<BRepTopology, ExactPrimitiveError> {
    let topology = extrude_exact_regions(
        &[profile],
        frame.origin,
        frame.x_axis,
        frame.y_axis,
        frame.z_axis * depth,
        options.tolerance,
    )
    .map_err(ExactPrimitiveError::Kernel)?
    .topology;
    topology
        .validate()
        .map_err(|error| ExactPrimitiveError::InvalidTopology(format!("{error:?}")))?;
    Ok(topology)
}
