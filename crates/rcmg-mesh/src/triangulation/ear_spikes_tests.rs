//! 精确回折只消零材料反向重走；环起点、近点与停止预算分别检查。
use super::spikes::peel;
use super::{PlanarPolygonVertex, PolygonWorkError};
use alloc::{vec, vec::Vec};

fn vertices(points: &[[f64; 2]]) -> Vec<PlanarPolygonVertex<usize>> {
    points
        .iter()
        .copied()
        .enumerate()
        .map(|(payload, point)| PlanarPolygonVertex { point, payload })
        .collect()
}

#[test]
fn exact_spikes_peel_at_every_cyclic_start_without_replacing_payloads() {
    let vertices = vertices(&[[0., 0.], [1., 0.], [0., 0.], [0., 1.]]);
    for rotation in 0..4 {
        let mut polygon = vec![0, 1, 2, 3];
        polygon.rotate_left(rotation);
        assert!(peel(&vertices, &mut polygon, &mut |_| Ok::<_, ()>(())).unwrap());
        assert_eq!(polygon.len(), 2);
        for index in polygon {
            assert_eq!(vertices[index].payload, index);
        }
    }
}

#[test]
fn nearby_and_merely_collinear_vertices_are_not_spikes() {
    for points in [
        [[0., 0.], [1., 0.], [f64::from_bits(1), 0.], [0., 1.]],
        [[0., 0.], [1., 0.], [2., 0.], [3., 0.]],
    ] {
        let vertices = vertices(&points);
        let mut polygon = vec![0, 1, 2, 3];
        assert!(!peel(&vertices, &mut polygon, &mut |_| Ok::<_, ()>(())).unwrap());
        assert_eq!(polygon, vec![0, 1, 2, 3]);
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Stop(usize);

#[test]
fn spike_scan_and_moves_stop_at_every_checkpoint_without_retry() {
    let vertices = vertices(&[[0., 0.], [1., 0.], [0., 0.], [0., 1.]]);
    let initial = vec![0, 1, 2, 3];
    let mut calls = 0;
    let mut polygon = initial.clone();
    peel(&vertices, &mut polygon, &mut |amount| {
        assert!(amount > 0);
        calls += 1;
        Ok::<_, Stop>(())
    })
    .unwrap();
    for stop in 0..calls {
        let mut calls = 0;
        let mut polygon = initial.clone();
        let result = peel(&vertices, &mut polygon, &mut |amount| {
            assert!(amount > 0);
            let current = calls;
            calls += 1;
            if current == stop {
                Err(Stop(stop))
            } else {
                Ok(())
            }
        });
        assert_eq!(result, Err(PolygonWorkError::Stopped(Stop(stop))));
        assert_eq!(calls, stop + 1);
        assert_eq!(polygon, initial);
    }
}
