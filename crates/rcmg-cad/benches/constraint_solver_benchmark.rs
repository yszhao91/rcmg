use std::hint::black_box;

use criterion::{BatchSize, BenchmarkId, Criterion, criterion_group, criterion_main};
use rcmg_cad::constraints::solver::ConstraintSolveWorkspace;
use rcmg_cad::constraints::{Constraint, ConstraintSolver, GeometricEntity};
use rcmg_core::XYZ;

fn distance_chain(point_count: usize) -> ConstraintSolver {
    assert!(point_count >= 2);
    let mut solver = ConstraintSolver::new();
    let points = (0..point_count)
        .map(|index| {
            solver.add_entity(GeometricEntity::Point(XYZ::new(
                index as f32 * 1.02,
                if index.is_multiple_of(2) { 0.01 } else { -0.01 },
                0.0,
            )))
        })
        .collect::<Vec<_>>();
    solver.fix_entity(points[0]);
    for pair in points.windows(2) {
        solver
            .add_constraint(Constraint::Distance {
                entity_a: pair[0],
                entity_b: pair[1],
                distance: 1.0,
            })
            .expect("距离链约束必须有效");
    }
    solver
}

fn bench_constraint_assembly(c: &mut Criterion) {
    let mut group = c.benchmark_group("约束装配与图构建");
    group.sample_size(20);
    let point_counts = if extended_benchmark() {
        vec![100, 1_000, 10_000]
    } else {
        vec![100, 1_000]
    };
    for point_count in point_counts {
        group.bench_with_input(
            BenchmarkId::from_parameter(point_count),
            &point_count,
            |b, &point_count| b.iter(|| black_box(distance_chain(black_box(point_count)))),
        );
    }
    group.finish();
}

fn bench_constraint_cold_solve(c: &mut Criterion) {
    let mut group = c.benchmark_group("约束冷求解");
    group.sample_size(10);
    let point_counts = if extended_benchmark() {
        vec![100, 1_000]
    } else {
        vec![10, 25, 50]
    };
    for point_count in point_counts {
        group.bench_with_input(
            BenchmarkId::from_parameter(point_count),
            &point_count,
            |b, &point_count| {
                b.iter_batched(
                    || distance_chain(point_count),
                    |mut solver| {
                        black_box(solver.solve().expect("距离链必须可求解"));
                    },
                    BatchSize::LargeInput,
                );
            },
        );
    }
    group.finish();
}

fn bench_constraint_warm_resolve(c: &mut Criterion) {
    let mut group = c.benchmark_group("约束工作区复用重求解");
    group.sample_size(10);
    let point_counts = if extended_benchmark() {
        vec![100, 1_000]
    } else {
        vec![10, 25, 50]
    };
    for point_count in point_counts {
        let mut solver = distance_chain(point_count);
        let mut workspace = ConstraintSolveWorkspace::default();
        solver
            .solve_with_workspace(&mut workspace)
            .expect("预热距离链必须可求解");
        group.bench_with_input(
            BenchmarkId::from_parameter(point_count),
            &point_count,
            |b, _| {
                b.iter(|| {
                    black_box(
                        solver
                            .solve_with_workspace(&mut workspace)
                            .expect("复用工作区的距离链必须可重求解"),
                    );
                });
            },
        );
    }
    group.finish();
}

fn extended_benchmark() -> bool {
    std::env::var_os("XOR_EXTENDED_BENCHMARK").is_some()
}

criterion_group!(
    benches,
    bench_constraint_assembly,
    bench_constraint_cold_solve,
    bench_constraint_warm_resolve
);
criterion_main!(benches);
