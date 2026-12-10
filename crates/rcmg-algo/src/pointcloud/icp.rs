//! 局部点到点 ICP：查询调度归本域，刚体拟合复用原 DenseSvd。
mod fit;
mod index;
mod pairing;
mod runner;
#[cfg(test)]
mod tests;
use super::rigid as transform;
mod types;

pub use index::IcpTarget;
pub use runner::icp;
#[cfg(test)]
use transform::transform_point;
pub use types::{ICPOptions, ICPReport, ICPResult, ICPTermination};
