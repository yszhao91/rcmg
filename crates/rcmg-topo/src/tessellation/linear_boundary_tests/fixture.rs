//! 实际Writer Source33 Face6的4个存储顶点/原Line support与原native域，仅测试数据投影。
use crate::{BRepTopology, CurveGeometry, OrientedEdge, SurfaceGeometry};
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
pub(super) fn topology() -> BRepTopology {
    let xyz = |p: [u32; 3]| {
        let p = p.map(f32::from_bits);
        XYZ::new(p[0], p[1], p[2])
    };
    let mut body = BRepTopology::new();
    let points = [
        [3212836862, 855638023, 0],
        [3212836862, 0, 0],
        [3204448260, 0, 0],
        [3204448260, 864026625, 0],
    ]
    .map(xyz);
    let vertices = points.map(|p| body.add_vertex(p));
    let ring = body.add_loop(true);
    let supports = [
        ([3212836864, 1056964616, 0], [3212836860, 3204448240, 0]),
        ([3217031170, 0, 0], [1069547520, 0, 0]),
        ([3204448260, 1048576000, 0], [3204448260, 3196059656, 0]),
        ([1075838974, 880803840, 0], [3217031170, 0, 0]),
    ];
    let ranges = [
        [1056964615, 1056964616],
        [1042983602, 1051372202],
        [1056964596, 1056964600],
        [1061158912, 1063256062],
    ];
    for (i, (start, end, reversed)) in [(0, 1, false), (1, 2, false), (3, 2, true), (3, 0, false)]
        .into_iter()
        .enumerate()
    {
        let edge = body.add_edge(
            vertices[start],
            vertices[end],
            CurveGeometry::Line {
                start: xyz(supports[i].0),
                end: xyz(supports[i].1),
            },
            (f32::from_bits(ranges[i][0]), f32::from_bits(ranges[i][1])),
        );
        body.loops[ring.0].add_edge(if reversed {
            OrientedEdge::reversed(edge)
        } else {
            OrientedEdge::forward(edge)
        });
    }
    body.add_face(
        SurfaceGeometry::Plane(PlaneSurface::new(
            XYZ::new(0., 0., 0.),
            XYZ::new(1., 0., 0.),
            XYZ::new(0., 1., 0.),
        )),
        ring,
    );
    body
}
