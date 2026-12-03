//! 同正文公开入口 CPU 观察；不含 App、GPU、工作预算或峰值内存宣称。
use rcmg_mesh::{PlanarPolygonVertex, PolygonTriangulationOptions, triangulate_planar_polygon};
use std::{hint::black_box, time::Instant};

struct Case {
    name: &'static str,
    outer: Vec<PlanarPolygonVertex<usize>>,
    holes: Vec<Vec<PlanarPolygonVertex<usize>>>,
    points: Vec<[f64; 2]>,
    expected_area: f64,
    calls: usize,
}

fn ring(points: &[[f64; 2]], offset: usize) -> Vec<PlanarPolygonVertex<usize>> {
    points
        .iter()
        .copied()
        .enumerate()
        .map(|(index, point)| PlanarPolygonVertex {
            point,
            payload: offset + index,
        })
        .collect()
}

fn convex(count: usize, name: &'static str, calls: usize) -> Case {
    // 抛物线各整数点及首尾闭弦组成严格凸环，不依赖三角函数或随机样本。
    let points = (0..count)
        .map(|index| {
            let x = index as f64;
            [x, x * x]
        })
        .collect::<Vec<_>>();
    Case {
        name,
        outer: ring(&points, 0),
        holes: vec![],
        points,
        expected_area: (count * (count - 1) * (count - 2) / 6) as f64,
        calls,
    }
}

fn cases() -> Vec<Case> {
    let points = vec![[0.0, 0.0], [2.0, 0.0], [0.0, 2.0]];
    let triangle = Case {
        name: "triangle",
        outer: ring(&points, 0),
        holes: vec![],
        points,
        expected_area: 2.0,
        calls: 65536,
    };
    let outer = vec![[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];
    let hole = vec![[1.0, 1.0], [3.0, 1.0], [3.0, 3.0], [1.0, 3.0]];
    let mut points = outer.clone();
    points.extend_from_slice(&hole);
    let single_hole = Case {
        name: "single_hole",
        outer: ring(&outer, 0),
        holes: vec![ring(&hole, 4)],
        points,
        expected_area: 12.0,
        calls: 4096,
    };
    vec![
        triangle,
        convex(64, "convex64", 512),
        convex(256, "convex256", 32),
        single_hole,
    ]
}

fn feed(hash: &mut u64, value: u64) {
    // 固定 FNV-1a 仅作跨进程输出指纹，不用随机种子的 DefaultHasher。
    for byte in value.to_le_bytes() {
        *hash = (*hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
    }
}

fn input_hash(case: &Case, options: PolygonTriangulationOptions) -> u64 {
    let mut hash = 0xcbf29ce484222325;
    feed(&mut hash, options.distance_tolerance.to_bits());
    feed(&mut hash, case.holes.len() as u64);
    for ring in std::iter::once(&case.outer).chain(&case.holes) {
        feed(&mut hash, ring.len() as u64);
        for vertex in ring {
            feed(&mut hash, vertex.point[0].to_bits());
            feed(&mut hash, vertex.point[1].to_bits());
            feed(&mut hash, vertex.payload as u64);
        }
    }
    hash
}

fn validate(case: &Case, triangles: &[[usize; 3]]) -> u64 {
    assert_eq!(
        triangles.len(),
        case.points.len() + 2 * case.holes.len() - 2
    );
    let mut area = 0.0;
    let mut hash = 0xcbf29ce484222325;
    feed(&mut hash, triangles.len() as u64);
    for triangle in triangles {
        assert!(triangle.iter().all(|index| *index < case.points.len()));
        let [a, b, c] = triangle.map(|index| case.points[index]);
        let determinant = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        assert!(determinant > 0.0);
        area += determinant * 0.5;
        for index in triangle {
            feed(&mut hash, *index as u64);
        }
    }
    assert_eq!(area, case.expected_area);
    hash
}

fn main() {
    let label = std::env::var("XOR_POLYGON_PROFILE_LABEL").unwrap_or_else(|_| "unset".into());
    assert!(
        label
            .bytes()
            .all(|v| v.is_ascii_alphanumeric() || b"_-".contains(&v))
    );
    let options = PolygonTriangulationOptions {
        distance_tolerance: 1.0e-10,
    };
    println!(
        "{{\"kind\":\"config\",\"label\":\"{label}\",\"warm_batches\":3,\"repeats\":7,\"usize_bits\":{}}}",
        usize::BITS
    );
    for case in cases() {
        let golden = triangulate_planar_polygon(&case.outer, &case.holes, options)
            .expect("本正常性能输入必须三角化成功；失败则停止且不比较耗时");
        let expected_hash = validate(&case, &golden);
        for _ in 0..3 {
            for _ in 0..case.calls {
                black_box(
                    triangulate_planar_polygon(
                        black_box(&case.outer),
                        black_box(&case.holes),
                        options,
                    )
                    .unwrap(),
                );
            }
        }
        println!(
            "{{\"kind\":\"case\",\"label\":\"{label}\",\"case\":\"{}\",\"vertices\":{},\"holes\":{},\"calls_per_batch\":{},\"input_hash\":\"{:016x}\",\"output_hash\":\"{expected_hash:016x}\",\"triangles\":{},\"output\":{golden:?}}}",
            case.name,
            case.points.len(),
            case.holes.len(),
            case.calls,
            input_hash(&case, options),
            golden.len()
        );
        for repeat in 0..7 {
            let start = Instant::now();
            for _ in 0..case.calls {
                // 分配、payload clone 与本次结果 Drop 都在计时内；校验及打印在外。
                black_box(
                    triangulate_planar_polygon(
                        black_box(&case.outer),
                        black_box(&case.holes),
                        options,
                    )
                    .unwrap(),
                );
            }
            let elapsed_ns = start.elapsed().as_nanos();
            let check = triangulate_planar_polygon(&case.outer, &case.holes, options).unwrap();
            assert_eq!(check, golden);
            assert_eq!(validate(&case, &check), expected_hash);
            println!(
                "{{\"kind\":\"sample\",\"label\":\"{label}\",\"case\":\"{}\",\"repeat\":{repeat},\"calls\":{},\"elapsed_ns\":{elapsed_ns}}}",
                case.name, case.calls
            );
        }
    }
}
