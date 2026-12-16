#![doc = include_str!("../docs/overview.md")]
#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

extern crate alloc;

mod aabb;
mod angular_nearest;
mod axis;
pub use angular_nearest::{AngularNearest2, AngularQueryError};
mod box2;
mod box3;
mod convex_clip;
mod convex_volume;
mod coordinate_system;
mod cylinder;
mod direction;
pub mod geodesy;
mod obb;
mod open_triangle_overlap;
mod plane;
mod point;
mod ray;
mod segment;
mod sphere;
mod triangle;
#[path = "triangle/normal.rs"]
mod triangle_normal;
mod winding;

// 2D 图元
mod arc2;
mod circle2;
mod ellipse2;
mod polygon2;

// 3D 图元
mod capsule;
mod cone;
mod torus;

pub mod certified_predicates;
pub mod distance;
pub mod frustum;
pub mod intersection;
pub mod line_incidence;
pub mod line_support_relation;
pub mod plane_frame_relation;
pub mod point_distance;
pub mod predicates;
pub mod primitives;
pub mod projection;
pub mod ray_query;
pub mod ray_torus;
pub mod segment_pair;
pub mod structure_catalog;

pub use aabb::{AABB, AabbInputError};
pub use axis::{Axis, Axis2};
pub use box2::Box2;
pub use box3::Box3;
pub use convex_clip::{
    ConvexBoxClass, ConvexClipError, ConvexClipRegion, convex_intersection_vertices,
};
pub use convex_volume::{ConvexVolume, ConvexVolumeError, ConvexVolumeRelation, HalfSpace3};
pub use coordinate_system::{CoordinateSystem, CoordinateSystem2};
pub use cylinder::Cylinder;
pub use direction::{Direction2, Direction3};
pub use frustum::{ClipDepthRange, Frustum, FrustumBuildError};
pub use obb::OBB;
pub use open_triangle_overlap::{OpenTriangleOverlapError, open_triangles_overlap_f32};
pub use plane::{Plane, PointClassification};
pub use point::{Point2, Point3};
pub use ray::Ray;
pub use segment::{Segment2, Segment3};
pub use sphere::Sphere;
pub use triangle::{Triangle2, Triangle3};
pub use triangle_normal::{TriangleNormalError, triangle_unit_normal_f32};

// 2D 图元导出
pub use arc2::Arc2;
pub use circle2::Circle2;
pub use ellipse2::Ellipse2;
pub use polygon2::{
    LineAreaError, Polygon2, oriented_line_area_exact_f32, oriented_line_area_interval,
};

// 3D 图元导出
pub use capsule::Capsule;
pub use cone::Cone;
pub use torus::Torus;

pub use certified_predicates::{
    CertifiedPredicate, PredicateError, PredicateSign, collinear3d_checked, incircle_sign,
    insphere_sign, orient2d_sign, orient3d_sign,
};
pub use primitives::{Circle3, Line3, Plane3};

pub use winding::{SignedWinding, WindingError, winding_edges, winding_number};
