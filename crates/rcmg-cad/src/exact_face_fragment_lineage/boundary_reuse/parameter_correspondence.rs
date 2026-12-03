//! 跨曲线表示的局部参数对应，不向权威交线图注入表示性切分。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, evaluate_curve};

use crate::{
    ExactIntersectionCurve3, ExactIntersectionGraph, MaterializedIntersectionEdge,
    exact_face_fragment_lineage::FaceFragmentLineageError,
};

const MAX_MAPPING_DEPTH: usize = 16;

pub(super) fn attach_piecewise_parameterizations(
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    mappings: &mut [MaterializedIntersectionEdge],
    tolerance: f32,
) -> Result<(), FaceFragmentLineageError> {
    for mapping in mappings {
        let graph_edge = graph
            .edges
            .get(mapping.graph_edge.0)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        let brep_curve = &topology
            .edges
            .get(mapping.brep_edge.0)
            .ok_or(FaceFragmentLineageError::InvalidInput)?
            .curve;
        let (ExactIntersectionCurve3::Spline(spline), CurveGeometry::CircularArc { .. }) =
            (&graph_edge.curve, brep_curve)
        else {
            continue;
        };
        certify_mapping_orientation(&graph_edge.curve, brep_curve, mapping, tolerance)?;
        let graph_range = mapping.graph_subrange;
        let brep_range = mapping.brep_parameters_in_graph_order();
        let mut breakpoints = vec![graph_range.0];
        append_segment_boundaries(graph_range, spline.segments().len(), &mut breakpoints);
        breakpoints.push(graph_range.1);

        let mut samples = vec![(graph_range.0, brep_range.0)];
        for interval in breakpoints.windows(2) {
            if let Err(error) = append_certified_interval(
                &graph_edge.curve,
                brep_curve,
                graph_range,
                brep_range,
                interval[0],
                interval[1],
                &mut samples,
                tolerance,
                0,
            ) {
                trace_failure(
                    "adaptive-interval",
                    mapping,
                    &samples,
                    Some((interval[0], interval[1])),
                );
                return Err(error);
            }
        }
        coalesce_unrepresentable_samples(&mut samples);
        if !mapping.set_piecewise_parameterization(&samples) {
            trace_failure("sample-contract", mapping, &samples, None);
            return Err(FaceFragmentLineageError::InvalidInput);
        }
    }
    Ok(())
}

/// 同一 f32 边界参数无法反解两个图参数，只在映射表内合并该退化样本。
fn coalesce_unrepresentable_samples(samples: &mut Vec<(f32, f32)>) {
    if samples.len() < 3 {
        return;
    }
    let last = samples[samples.len() - 1];
    let mut normalized = Vec::with_capacity(samples.len());
    normalized.push(samples[0]);
    for sample in samples[1..samples.len() - 1].iter().copied() {
        if normalized
            .last()
            .is_some_and(|previous| previous.1.to_bits() == sample.1.to_bits())
        {
            continue;
        }
        normalized.push(sample);
    }
    if normalized
        .last()
        .is_some_and(|previous| previous.1.to_bits() == last.1.to_bits())
        && normalized.len() > 1
    {
        normalized.pop();
    }
    normalized.push(last);
    *samples = normalized;
}

fn certify_mapping_orientation(
    graph_curve: &ExactIntersectionCurve3,
    brep_curve: &CurveGeometry,
    mapping: &mut MaterializedIntersectionEdge,
    tolerance: f32,
) -> Result<(), FaceFragmentLineageError> {
    let graph_start = graph_curve.evaluate(mapping.graph_subrange.0);
    let graph_end = graph_curve.evaluate(mapping.graph_subrange.1);
    let brep_start = evaluate_curve(brep_curve, mapping.brep_subrange.0);
    let brep_end = evaluate_curve(brep_curve, mapping.brep_subrange.1);
    let direct = (graph_start - brep_start)
        .length()
        .max((graph_end - brep_end).length());
    let reversed = (graph_start - brep_end)
        .length()
        .max((graph_end - brep_start).length());
    let (best, reverse) = if reversed < direct {
        (reversed, true)
    } else {
        (direct, false)
    };
    let budget = scaled_tolerance(tolerance, graph_start, brep_start)
        .max(scaled_tolerance(tolerance, graph_end, brep_end));
    if !best.is_finite() || best > budget {
        trace_failure("endpoint-orientation", mapping, &[], None);
        return Err(FaceFragmentLineageError::InvalidInput);
    }
    mapping.reversed = reverse;
    Ok(())
}

fn trace_failure(
    rule: &str,
    mapping: &MaterializedIntersectionEdge,
    samples: &[(f32, f32)],
    interval: Option<(f32, f32)>,
) {
    #[cfg(feature = "std")]
    if crate::exact_boolean_trace::enabled() {
        eprintln!(
            "RCMG parameter correspondence failed: rule={rule}, graph_edge={:?}, graph_range={:?}, brep_edge={:?}, brep_range={:?}, reversed={}, interval={interval:?}, samples={samples:?}",
            mapping.graph_edge,
            mapping.graph_subrange,
            mapping.brep_edge,
            mapping.brep_subrange,
            mapping.reversed,
        );
    }
    #[cfg(not(feature = "std"))]
    let _ = (rule, mapping, samples, interval);
}

fn append_segment_boundaries(range: (f32, f32), segment_count: usize, output: &mut Vec<f32>) {
    if range.0 < range.1 {
        let mut parameter = range.0.ceil() as usize;
        while parameter < segment_count && (parameter as f32) < range.1 {
            if (parameter as f32) > range.0 {
                output.push(parameter as f32);
            }
            parameter += 1;
        }
    } else {
        let mut parameter = range.0.floor() as isize;
        while parameter > 0 && (parameter as f32) > range.1 {
            if (parameter as f32) < range.0 {
                output.push(parameter as f32);
            }
            parameter -= 1;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn append_certified_interval(
    graph_curve: &ExactIntersectionCurve3,
    brep_curve: &CurveGeometry,
    graph_range: (f32, f32),
    brep_range: (f32, f32),
    start: f32,
    end: f32,
    output: &mut Vec<(f32, f32)>,
    tolerance: f32,
    depth: usize,
) -> Result<(), FaceFragmentLineageError> {
    let start_brep = output
        .last()
        .map(|sample| sample.1)
        .ok_or(FaceFragmentLineageError::InvalidInput)?;
    let end_brep = if end.to_bits() == graph_range.1.to_bits() {
        brep_range.1
    } else {
        recover_arc_parameter(
            brep_curve,
            graph_curve.evaluate(end),
            remap(end, graph_range, brep_range)?,
        )?
    };
    let certified = [0.25_f32, 0.5, 0.75].into_iter().all(|fraction| {
        let graph_parameter = start + (end - start) * fraction;
        let brep_parameter = start_brep + (end_brep - start_brep) * fraction;
        let graph_point = graph_curve.evaluate(graph_parameter);
        let brep_point = evaluate_curve(brep_curve, brep_parameter);
        (graph_point - brep_point).length() <= scaled_tolerance(tolerance, graph_point, brep_point)
    });
    if certified {
        output.push((end, end_brep));
        return Ok(());
    }
    if depth >= MAX_MAPPING_DEPTH {
        #[cfg(feature = "std")]
        if crate::exact_boolean_trace::enabled() {
            let diagnostics = [0.0_f32, 0.25, 0.5, 0.75, 1.0]
                .into_iter()
                .map(|fraction| {
                    let graph_parameter = start + (end - start) * fraction;
                    let mapped = start_brep + (end_brep - start_brep) * fraction;
                    let graph_point = graph_curve.evaluate(graph_parameter);
                    let brep_point = evaluate_curve(brep_curve, mapped);
                    (
                        fraction,
                        graph_parameter,
                        mapped,
                        recover_arc_parameter(
                            brep_curve,
                            graph_point,
                            remap(graph_parameter, graph_range, brep_range).unwrap_or(mapped),
                        )
                        .ok(),
                        (graph_point - brep_point).length(),
                    )
                })
                .collect::<Vec<_>>();
            eprintln!(
                "RCMG parameter correspondence depth exhausted: interval=({start:?}, {end:?}), boundary=({start_brep:?}, {end_brep:?}), diagnostics={diagnostics:?}"
            );
        }
        return Err(FaceFragmentLineageError::InvalidInput);
    }
    let middle = start + (end - start) * 0.5;
    if middle.to_bits() == start.to_bits() || middle.to_bits() == end.to_bits() {
        return Err(FaceFragmentLineageError::InvalidInput);
    }
    append_certified_interval(
        graph_curve,
        brep_curve,
        graph_range,
        brep_range,
        start,
        middle,
        output,
        tolerance,
        depth + 1,
    )?;
    append_certified_interval(
        graph_curve,
        brep_curve,
        graph_range,
        brep_range,
        middle,
        end,
        output,
        tolerance,
        depth + 1,
    )
}

fn recover_arc_parameter(
    curve: &CurveGeometry,
    point: XYZ<f32>,
    expected: f32,
) -> Result<f32, FaceFragmentLineageError> {
    let CurveGeometry::CircularArc {
        center,
        normal,
        reference_direction,
        ..
    } = curve
    else {
        return Err(FaceFragmentLineageError::InvalidInput);
    };
    let x = normalized(*reference_direction)?;
    let y = normalized(normalized(*normal)?.cross(x))?;
    let radial = point - *center;
    let raw = radial.dot(y).atan2(radial.dot(x));
    let lifted = raw + ((expected - raw) / core::f32::consts::TAU).round() * core::f32::consts::TAU;
    lifted
        .is_finite()
        .then_some(lifted)
        .ok_or(FaceFragmentLineageError::InvalidInput)
}

fn normalized(vector: XYZ<f32>) -> Result<XYZ<f32>, FaceFragmentLineageError> {
    let length = vector.length();
    (length.is_finite() && length > f32::EPSILON)
        .then_some(vector / length)
        .ok_or(FaceFragmentLineageError::InvalidInput)
}

fn remap(
    parameter: f32,
    source: (f32, f32),
    target: (f32, f32),
) -> Result<f32, FaceFragmentLineageError> {
    let span = source.1 - source.0;
    if !parameter.is_finite() || !span.is_finite() || span.abs() <= f32::EPSILON {
        return Err(FaceFragmentLineageError::InvalidInput);
    }
    Ok(target.0 + (target.1 - target.0) * ((parameter - source.0) / span))
}

fn scaled_tolerance(tolerance: f32, first: XYZ<f32>, second: XYZ<f32>) -> f32 {
    let scale = first
        .x
        .abs()
        .max(first.y.abs())
        .max(first.z.abs())
        .max(second.x.abs())
        .max(second.y.abs())
        .max(second.z.abs())
        .max(1.0);
    tolerance + f32::EPSILON * scale * 16.0
}
