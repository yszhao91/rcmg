//! 局部点到点 ICP：查询调度归本域，刚体拟合复用原 DenseSvd。
mod fit;
mod pairing;
mod runner;
#[cfg(test)]
mod tests;
mod transform;
mod types;

#[cfg(test)]
use pairing::find_correspondences;
pub use runner::{icp, try_icp};
#[cfg(test)]
use transform::transform_point;
pub use types::{ICPReport, ICPResult, ICPTermination};
