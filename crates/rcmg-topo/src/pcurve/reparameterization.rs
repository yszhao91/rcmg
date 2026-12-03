//! 二维参数曲线的精确仿射重参数化。

mod affine;
mod piecewise;

#[cfg(test)]
use crate::ParametricCurve2D;
#[cfg(test)]
use piecewise::distance;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod affine_scale_tests;
