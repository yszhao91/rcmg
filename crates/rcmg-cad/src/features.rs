//! 基础离散实体生成特征。
//!
//! 轮廓、拉伸、旋转和测量分别实现。可失败入口是生产接口，旧无错误返回入口仅用于兼容。

mod extrude;
mod measurement;
mod profile;
mod revolve;

pub use extrude::{ExtrudeError, ExtrudeResult, extrude, try_extrude};
pub use measurement::{extrude_volume, profile_area, profile_bounding_box, profile_perimeter};
pub use profile::Profile;
pub use revolve::{RevolveError, RevolveParams, revolve, try_revolve};

#[cfg(test)]
#[path = "features/tests.rs"]
mod tests;
