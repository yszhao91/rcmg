//! 独立解析求交回归；期望根由二次方程给出，不从被测采样/迭代结果推导。
use rcmg_core::XYZ;
use rcmg_curve::{Curve, IntersectionType, NurbsCurve, curve_curve_intersection};

const HEIGHT: f64 = 255. / 256.;
const ROOTS: [f64; 2] = [15. / 32., 17. / 32.];

enum AnalyticCurve {
    Arch,
    Horizontal(f64),
    Vertical(f64),
}

impl Curve<f64> for AnalyticCurve {
    fn evaluate(&self, t: f64) -> XYZ<f64> {
        match self {
            Self::Arch => XYZ::new(t, 4. * t * (1. - t), 0.),
            Self::Horizontal(y) => XYZ::new(t, *y, 0.),
            Self::Vertical(x) => XYZ::new(*x, t, 0.),
        }
    }

    fn derivative(&self, t: f64) -> XYZ<f64> {
        match self {
            Self::Arch => XYZ::new(1., 4. - 8. * t, 0.),
            Self::Horizontal(_) => XYZ::X,
            Self::Vertical(_) => XYZ::Y,
        }
    }

    fn tangent(&self, t: f64) -> XYZ<f64> {
        self.derivative(t).normalize()
    }

    fn parameter_range(&self) -> (f64, f64) {
        (0., 1.)
    }

    fn conservative_bounds(&self, range: (f64, f64)) -> Option<(XYZ<f64>, XYZ<f64>)> {
        // 解析适配消费公共控制界；两根 oracle 不从这个界或搜索器生成。
        match self {
            Self::Arch => rcmg_curve::bezier::interval_control_bounds(
                &[XYZ::ZERO, XYZ::new(0.5, 2., 0.), XYZ::X],
                range,
            ),
            _ => rcmg_curve::bezier::interval_control_bounds(
                &[self.evaluate(0.), self.evaluate(1.)],
                range,
            ),
        }
    }
}

#[test]
fn arch_crossings_between_sample_locations_cannot_be_discarded() {
    // y=4t(1-t)=255/256的根为15/32、17/32；根及坐标均二进制精确。
    // 原i/9采样的最高点只有80/81，低于水平线，导致根节点包围盒误排除。
    let first = AnalyticCurve::Arch;
    let second = AnalyticCurve::Horizontal(HEIGHT);
    let report = curve_curve_intersection(&first, &second, 1e-9).unwrap();
    assert!(report.is_complete_within_tolerance(), "{report:?}");
    let mut hits = report.intersections;
    hits.sort_by(|a, b| a.t1.total_cmp(&b.t1));
    assert_eq!(
        hits.len(),
        ROOTS.len(),
        "真实两交点不能被采样盒排除：{hits:?}"
    );
    for (hit, expected) in hits.iter().zip(ROOTS) {
        let t2 = hit.t2.expect("曲线对求交必须保留第二参数");
        assert!((hit.t1 - expected).abs() < 1e-6, "{hit:?}");
        assert!((t2 - expected).abs() < 1e-6, "{hit:?}");
        assert!((first.evaluate(hit.t1) - second.evaluate(t2)).length() <= 1e-9);
        assert!((hit.point - XYZ::new(expected, HEIGHT, 0.)).length() < 1e-6);
        assert_eq!(hit.intersection_type, IntersectionType::Transversal);
    }
}

// 仅提供公共trait的数据适配，求值和导数仍消费原NURBS Owner。
struct NativeNurbs(NurbsCurve<f32>);

impl Curve<f32> for NativeNurbs {
    fn evaluate(&self, t: f32) -> XYZ<f32> {
        self.0.evaluate(t)
    }

    fn derivative(&self, t: f32) -> XYZ<f32> {
        self.0.derivative(t, 1)
    }

    fn tangent(&self, t: f32) -> XYZ<f32> {
        self.derivative(t).normalize()
    }

    fn parameter_range(&self) -> (f32, f32) {
        self.0.parameter_range()
    }

    fn conservative_bounds(&self, range: (f32, f32)) -> Option<(XYZ<f64>, XYZ<f64>)> {
        Curve::conservative_bounds(&self.0, range)
    }
}

fn arch_controls() -> [XYZ<f32>; 3] {
    [XYZ::ZERO, XYZ::new(0.5, 2., 0.), XYZ::X]
}

#[test]
fn native_nurbs_domains_preserve_the_same_two_geometric_crossings() {
    let first = NativeNurbs(NurbsCurve::new(
        arch_controls().to_vec(),
        vec![1.; 3],
        vec![2., 2., 2., 6., 6., 6.],
        2,
    ));
    let second = NativeNurbs(NurbsCurve::new(
        vec![
            XYZ::new(0., HEIGHT as f32, 0.),
            XYZ::new(1., HEIGHT as f32, 0.),
        ],
        vec![1.; 2],
        vec![-3., -3., 5., 5.],
        1,
    ));
    let report = curve_curve_intersection(&first, &second, 1e-6).unwrap();
    assert!(report.is_complete_within_tolerance(), "{report:?}");
    let mut hits = report.intersections;
    hits.sort_by(|a, b| a.t1.total_cmp(&b.t1));
    assert_eq!(hits.len(), ROOTS.len(), "原生NURBS真实两交点丢失：{hits:?}");
    for (hit, root) in hits.iter().zip(ROOTS) {
        let t2 = hit.t2.expect("缺失第二曲线参数");
        assert!((f64::from(hit.t1) - (2. + 4. * root)).abs() < 5e-5);
        assert!((f64::from(t2) - (-3. + 8. * root)).abs() < 1e-4);
        assert!((first.evaluate(hit.t1) - second.evaluate(t2)).length() <= 2e-6);
        assert_eq!(hit.intersection_type, IntersectionType::Transversal);
    }
}

#[test]
fn straight_line_crossing_is_a_positive_control() {
    let hits = curve_curve_intersection(
        &AnalyticCurve::Horizontal(0.25),
        &AnalyticCurve::Vertical(0.75),
        1e-9,
    )
    .unwrap();
    assert!(hits.is_complete_within_tolerance(), "{hits:?}");
    let hits = hits.intersections;
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!((hits[0].t1 - 0.75).abs() < 1e-8);
    assert!((hits[0].t2.unwrap() - 0.25).abs() < 1e-8);
    assert!((hits[0].point - XYZ::new(0.75, 0.25, 0.)).length() <= 1e-9);
}

#[test]
fn genuinely_separated_lines_have_no_crossing() {
    let hits = curve_curve_intersection(
        &AnalyticCurve::Horizontal(0.),
        &AnalyticCurve::Horizontal(1.),
        1e-9,
    )
    .unwrap();
    assert!(hits.is_complete_within_tolerance(), "{hits:?}");
    let hits = hits.intersections;
    assert!(hits.is_empty(), "{hits:?}");
}

#[test]
fn existing_control_enclosures_keep_both_analytic_roots() {
    let controls = arch_controls();
    let bezier = rcmg_curve::bezier::interval_control_bounds(&controls, (0.4, 0.6)).unwrap();
    let nurbs = rcmg_curve::nurbs::interval_control_bounds(
        &controls,
        &[1.; 3],
        &[0., 0., 0., 1., 1., 1.],
        2,
        (0.4, 0.6),
    )
    .unwrap();
    for root in ROOTS {
        assert!(bezier.0.x <= root && root <= bezier.1.x);
        assert!(bezier.0.y <= HEIGHT && HEIGHT <= bezier.1.y);
        assert!(f64::from(nurbs.0.x) <= root && root <= f64::from(nurbs.1.x));
        assert!(f64::from(nurbs.0.y) <= HEIGHT && HEIGHT <= f64::from(nurbs.1.y));
    }
}
