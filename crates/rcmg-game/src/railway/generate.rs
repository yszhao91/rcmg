use super::geometry::{add_box, track_frame};
use super::types::{
    RailwayTrackChunk, RailwayTrackError as Error, RailwayTrackLimits, RailwayTrackMesh,
    RailwayTrackOptions,
};
use crate::Vec3;
use rcmg_core::XYZ;
use rcmg_core::{Mat3, Vec3 as Vector3};
use rcmg_curve::{PolylinePath, PolylinePathLimits};
use rcmg_geometry::{Point3, OBB};
use rcmg_mesh::IndexedTriangleMesh;

/// 沿给定折线路径生成两根钢轨、等间距轨枕及可独立LOD处理的长度分块。
/// 路径点是钢轨底面中心线；间距从路径起点量取半个轨枕间距后重复。
/// 世界坐标、尺寸、间距、分块长度和返回累计距离的单位均为米（m）。
pub fn generate_railway_track(
    path: &[Vec3],
    options: RailwayTrackOptions,
    limits: RailwayTrackLimits,
) -> Result<RailwayTrackMesh, Error> {
    if path.len() < 2 || path.iter().any(|p| !finite(*p)) {
        return Err(Error::InvalidPath);
    }
    if path.len() > limits.max_path_points {
        return Err(Error::PathPointBudget {
            requested: path.len(),
            maximum: limits.max_path_points,
        });
    }
    if !positive(options.sleeper_spacing)
        || !positive(options.track_gauge)
        || !positive(options.rail_width)
        || !positive(options.rail_height)
        || !positive(options.sleeper_length)
        || !positive(options.sleeper_width)
        || !positive(options.sleeper_height)
        || !positive(options.chunk_length)
        || options.track_gauge <= options.rail_width
    {
        return Err(Error::InvalidOptions);
    }

    let points = path
        .iter()
        .map(|p| XYZ::new(f64::from(p.x), f64::from(p.y), f64::from(p.z)))
        .collect::<Vec<_>>();
    // 只在配方输入边界提升f32控制点精度；站位、查段、插值统一消费RCMG原核。
    let station_path = PolylinePath::from_owned(
        points,
        1.0e-8,
        PolylinePathLimits {
            max_points: limits.max_path_points,
            max_output_samples: limits.max_path_points,
        },
    )
    .map_err(|_| Error::InvalidPath)?;
    let distances = station_path.stations_m();
    let total_length = station_path.total_length_m();
    let spacing = f64::from(options.sleeper_spacing);
    let sleeper_count = if total_length < spacing * 0.5 {
        0
    } else {
        ((total_length - spacing * 0.5) / spacing).floor() as usize + 1
    };
    if sleeper_count > limits.max_sleepers {
        return Err(Error::SleeperBudget {
            requested: sleeper_count,
            maximum: limits.max_sleepers,
        });
    }
    let chunk_length = f64::from(options.chunk_length);
    let chunk_count = (total_length / chunk_length).ceil().max(1.0) as usize;
    if chunk_count > limits.max_chunks {
        return Err(Error::ChunkBudget {
            requested: chunk_count,
            maximum: limits.max_chunks,
        });
    }
    let mut chunks = (0..chunk_count)
        .map(|i| RailwayTrackChunk {
            start_distance: i as f64 * chunk_length,
            end_distance: ((i + 1) as f64 * chunk_length).min(total_length),
            rails: empty_mesh(),
            sleepers: empty_mesh(),
        })
        .collect::<Vec<_>>();

    for segment in 0..station_path.points_m().len() - 1 {
        let start = distances[segment];
        let end = distances[segment + 1];
        let direction = station_path
            .sample(start)
            .map_err(|_| Error::InvalidPath)?
            .tangent;
        let frame = track_frame(direction).ok_or(Error::InvalidPath)?;
        let mut cursor = start;
        while cursor < end {
            let chunk_index = ((cursor / chunk_length).floor() as usize).min(chunk_count - 1);
            let piece_end = end.min((chunk_index + 1) as f64 * chunk_length);
            if piece_end <= cursor {
                return Err(Error::InvalidPath);
            }
            let a = station_path
                .sample(cursor)
                .map_err(|_| Error::InvalidPath)?
                .position_m;
            let b = station_path
                .sample(piece_end)
                .map_err(|_| Error::InvalidPath)?
                .position_m;
            for side in [-0.5_f64, 0.5] {
                let offset = frame.x_axis * (side * f64::from(options.track_gauge));
                let center = ((a + b) + offset * 2.0) * 0.5;
                add_box(
                    &mut chunks[chunk_index].rails,
                    make_box(
                        center,
                        frame,
                        [
                            f64::from(options.rail_width),
                            f64::from(options.rail_height),
                            rcmg_core::reduction::norm(
                                [b.x - a.x, b.y - a.y, b.z - a.z].into_iter(),
                            ),
                        ],
                    ),
                    limits.max_vertices_per_mesh,
                )?;
            }
            cursor = piece_end;
        }
    }

    for index in 0..sleeper_count {
        let distance = spacing * (index as f64 + 0.5);
        let sample = station_path
            .sample(distance)
            .map_err(|_| Error::InvalidPath)?;
        let direction = sample.tangent;
        let frame = track_frame(direction).ok_or(Error::InvalidPath)?;
        let point = sample.position_m;
        let center = point - frame.y_axis * (f64::from(options.sleeper_height) * 0.5);
        let chunk_index = ((distance / chunk_length).floor() as usize).min(chunk_count - 1);
        add_box(
            &mut chunks[chunk_index].sleepers,
            make_box(
                center,
                frame,
                [
                    f64::from(options.sleeper_length),
                    f64::from(options.sleeper_height),
                    f64::from(options.sleeper_width),
                ],
            ),
            limits.max_vertices_per_mesh,
        )?;
    }

    Ok(RailwayTrackMesh {
        total_length,
        sleeper_count,
        chunks,
    })
}

fn empty_mesh() -> IndexedTriangleMesh {
    IndexedTriangleMesh {
        vertices: Vec::new(),
        triangles: Vec::new(),
    }
}
fn finite(v: Vec3) -> bool {
    v.x.is_finite() && v.y.is_finite() && v.z.is_finite()
}
fn positive(v: f32) -> bool {
    v.is_finite() && v > 0.0
}
fn make_box(center: XYZ<f64>, axes: Mat3<f64>, size: [f64; 3]) -> OBB<f64> {
    OBB::new(
        Point3::from_xyz(center),
        axes,
        Vector3::new(size[0] * 0.5, size[1] * 0.5, size[2] * 0.5),
    )
}
