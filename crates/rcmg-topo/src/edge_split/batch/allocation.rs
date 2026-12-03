//! 预留失败映射；测试故障仅作用于本线程的显式Vec预留，不劫持全局allocator。
use super::EdgeSplitBatchError;
use alloc::vec::Vec;

pub(in crate::edge_split) fn reserve<T>(
    values: &mut Vec<T>,
    additional: usize,
) -> Result<(), EdgeSplitBatchError> {
    #[cfg(test)]
    fault::check()?;
    values
        .try_reserve_exact(additional)
        .map_err(|_| EdgeSplitBatchError::AllocationFailed)
}

#[cfg(test)]
pub(in crate::edge_split) use fault::fail_after;

#[cfg(test)]
mod fault {
    extern crate std;
    use super::EdgeSplitBatchError;
    use core::cell::Cell;

    std::thread_local! { static REMAINING: Cell<Option<usize>> = const { Cell::new(None) }; }

    pub(in crate::edge_split) struct Reset(Option<usize>);

    impl Drop for Reset {
        fn drop(&mut self) {
            REMAINING.with(|value| value.set(self.0));
        }
    }

    pub(in crate::edge_split) fn fail_after(successful_reservations: usize) -> Reset {
        Reset(REMAINING.with(|value| value.replace(Some(successful_reservations))))
    }

    pub(super) fn check() -> Result<(), EdgeSplitBatchError> {
        REMAINING.with(|value| match value.get() {
            Some(0) => Err(EdgeSplitBatchError::AllocationFailed),
            Some(n) => {
                value.set(Some(n - 1));
                Ok(())
            }
            None => Ok(()),
        })
    }
}
