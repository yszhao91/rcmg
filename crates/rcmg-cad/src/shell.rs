//! 三角网格抽壳特征。
//!
//! 公共 API、偏移法向策略、拓扑分析和网格装配彼此独立。精确 B-Rep 壳化由精确内核
//! 承担，本模块提供具有显式拓扑诊断的网格壳化能力。

mod model;
mod normals;
mod operation;
mod topology;
mod vector;

pub use model::{CornerType, ShellError, ShellMesh, ShellParams, ShellResult};
pub use operation::{shell, shell_solid};

#[cfg(test)]
#[path = "shell/tests.rs"]
mod tests;
