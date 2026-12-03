//! 非 x86 的 no_std 数学入口；直接复用统一的 libm，不维护第二份平方根算法。

pub(crate) use libm::{sqrt, sqrtf};
