//! 同一公开宿主路径的迁移前后容量与拓扑指纹；显式运行，不代表GPU性能。
use rcmg_core::XYZ as Vec3;
use rcmg_geometry::AABB;
use rcmg_spatial::{BVH, BVHNode, BvhBuildOptions, BvhBuildStrategy};
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
};

#[test]
#[ignore = "显式迁移前后容量探针"]
fn spatial_storage_and_topology() {
    for count in [1, 512, 4096] {
        let bounds: Vec<_> = (0..count)
            .map(|i| {
                let x = (i % 64) as f32 * 2.;
                let z = (i / 64) as f32 * 3.;
                AABB::try_from_min_max(Vec3::new(x, 0., z), Vec3::new(x + 1., 1., z + 1.)).unwrap()
            })
            .collect();
        for strategy in [
            BvhBuildStrategy::Median,
            BvhBuildStrategy::SurfaceAreaHeuristic,
            BvhBuildStrategy::LinearMorton,
        ] {
            let tree = BVH::try_build_with_options(
                &bounds,
                BvhBuildOptions {
                    max_leaf_size: 8,
                    strategy,
                },
                count,
            )
            .unwrap();
            let mut topology = DefaultHasher::new();
            for node in tree.nodes() {
                for value in [
                    node.aabb().min.x,
                    node.aabb().min.y,
                    node.aabb().min.z,
                    node.aabb().max.x,
                    node.aabb().max.y,
                    node.aabb().max.z,
                ] {
                    value.to_bits().hash(&mut topology);
                }
                match node {
                    BVHNode::Leaf {
                        primitive_indices, ..
                    } => {
                        0u8.hash(&mut topology);
                        primitive_indices.hash(&mut topology);
                    }
                    BVHNode::Internal { left, right, .. } => {
                        1u8.hash(&mut topology);
                        left.hash(&mut topology);
                        right.hash(&mut topology);
                    }
                }
            }
            let mut hits = DefaultHasher::new();
            for offset in 0..16 {
                let query = AABB::try_from_min_max(
                    Vec3::new(offset as f32, 0., 0.),
                    Vec3::new(offset as f32 + 5., 1., 4.),
                )
                .unwrap();
                tree.query_aabb_intersections(&query)
                    .unwrap()
                    .hash(&mut hits);
                tree.query_intersections(&query).hash(&mut hits);
            }
            println!(
                "strategy={strategy:?} count={count} capacity={} topology={:016x} hits={:016x} median_bound={}",
                tree.capacity_bytes(),
                topology.finish(),
                hits.finish(),
                BVH::median_build_capacity_bound(count).unwrap()
            );
        }
    }
}
