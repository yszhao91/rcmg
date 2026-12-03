//! 单变量多项式与有限区间实根隔离。

mod exact;
mod isolate;
mod model;
mod sturm;

pub use exact::ExpansionArithmetic;
pub use isolate::{isolate_expansion_roots, isolate_real_roots};
pub use model::{
    Polynomial64, PolynomialError, RealRootInterval, RootIsolationOptions, RootIsolationReport,
    RootIsolationTermination,
};
