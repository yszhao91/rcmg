//! 领域适配层门面。
//!
//! 本层只组合通用能力并表达领域语义，不得定义可脱离领域复用的数学算法。

/// 游戏数学适配。
#[cfg(feature = "domain-game")]
pub mod game {
    pub use rcmg_game::*;
}
/// 物理仿真适配。
#[cfg(feature = "physics")]
pub mod physics {
    pub use rcmg_physics::*;
}
/// CAD 建模适配。
#[cfg(feature = "cad")]
pub mod cad {
    pub use rcmg_cad::*;
}
/// AI 数学适配。
#[cfg(feature = "ai")]
pub mod ai {
    pub use rcmg_ai::*;
}
/// 机器人学适配。
#[cfg(feature = "robotics")]
pub mod robot {
    pub use rcmg_robot::*;
}
/// BIM 适配。
#[cfg(feature = "bim")]
pub mod bim {
    pub use rcmg_bim::*;
}
/// 自动驾驶适配。
#[cfg(feature = "autonomous")]
pub mod autonomous {
    pub use rcmg_autonomous::*;
}
