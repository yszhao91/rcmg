//! 动态稀疏矩阵存储、算子与迭代求解。

mod block_csr;
mod coo;
mod csc;
mod csr;
mod error;
mod gmres;
mod iterative;
mod ldlt;
mod least_squares;
mod normal_equations;
mod operator;
mod ordering;
mod preconditioner;
mod saddle_point;
mod schur;
mod solve;
mod symbolic;
mod variable_block_csr;
mod variable_block_elimination;
mod variable_block_normal;
mod variable_block_schur;

pub use block_csr::BlockCsrMatrix;
pub use coo::{CooMatrix, SparseEntry};
pub use csc::CscMatrix;
pub use csr::CsrMatrix;
pub use error::SparseMatrixError;
pub use gmres::solve_gmres;
pub use iterative::{
    IdentityPreconditioner, IterativeAlgorithm, IterativeSolveOptions, IterativeSolveReport,
    IterativeTermination, JacobiPreconditioner, Preconditioner, solve_bicgstab,
    solve_conjugate_gradient,
};
pub use ldlt::{SparseLdlt, SparseLdltOptions, SparseLdltReport, SymmetricStorage};
pub use least_squares::{LsqrOptions, LsqrReport, LsqrTermination, solve_lsqr};
pub use normal_equations::{
    assemble_weighted_sparse_gram, scale_sparse_symmetric, shift_sparse_diagonal,
};
pub use operator::{LinearOperator, MatrixFreeOperator, TransposeLinearOperator};
pub use ordering::{SparseOrdering, SymmetricPermutation, minimum_degree_ordering};
pub use preconditioner::{
    Ilu0Preconditioner, IncompleteCholesky0, SparsePreconditioner, SparsePreconditionerMethod,
    build_sparse_preconditioner,
};
pub use saddle_point::solve_sparse_saddle_point_system;
pub use schur::{
    SchurComplementOptions, SchurComplementReport, SchurEliminationBlock, SchurReducedSolver,
    solve_block_schur,
};
pub use solve::{
    SparseSelectionReason, SparseSolveMethod, SparseSolveOptions, SparseSolveReport,
    SparseSolveWorkspace, SparseSystemKind, solve_sparse_system,
    solve_sparse_system_with_workspace,
};
pub use symbolic::{SparseSymbolicAnalysis, analyze_sparse_symmetric_pattern};
pub use variable_block_csr::VariableBlockCsrMatrix;
pub use variable_block_elimination::{
    VariableBlockEliminationOptions, VariableBlockEliminationPlan,
    analyze_variable_block_elimination,
};
pub use variable_block_normal::{
    assemble_weighted_variable_block_gram, scale_variable_block_symmetric,
    shift_variable_block_diagonal,
};
pub use variable_block_schur::{
    VariableBlockSchurOptions, VariableBlockSchurReport, solve_variable_block_schur,
    solve_variable_block_schur_with_plan,
};

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
