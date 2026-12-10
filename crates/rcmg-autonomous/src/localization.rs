//! 定位领域适配：姿态/里程计属于本域，点云配准直接调用 Algo 唯一 Owner。
mod matchers;
mod odometry;
mod pose;
#[cfg(test)]
mod tests;

pub use matchers::{IcpMatcher, NdtMatcher};
pub use odometry::Odometry;
pub use pose::Pose;
