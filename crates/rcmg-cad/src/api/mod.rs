//! 专业 CAD 公共 API。
//!
//! 子域门面是新增调用的唯一推荐入口。它们只组织稳定能力，不复制实现。

pub mod analysis;
pub mod assembly;
pub mod documentation;
pub mod exchange;
pub mod kernel;
pub mod manufacturing;
pub mod modeling;
