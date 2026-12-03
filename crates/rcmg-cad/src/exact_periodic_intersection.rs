//! 圆柱绕行交线的缝对齐与周期参数开割；单段/同strand多段共用原物化核。
mod align;
mod chain;
mod pcurve;
mod ring;
pub(crate) use align::align_circular_seams;
pub(crate) use ring::materialize_ring;
