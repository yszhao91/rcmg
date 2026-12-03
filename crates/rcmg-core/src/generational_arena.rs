//! 长生命周期文档对象使用的代际 Arena。

use alloc::vec::Vec;

mod scoped;

pub use scoped::{ScopedGenerationalArena, ScopedGenerationalHandle};

/// 跨删除和重用安全的紧凑句柄。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GenerationalHandle {
    index: u32,
    generation: u32,
}

impl GenerationalHandle {
    /// 返回紧凑槽索引，仅用于诊断和序列化，不得单独作为身份。
    pub const fn index(self) -> u32 {
        self.index
    }

    /// 返回代际值。
    pub const fn generation(self) -> u32 {
        self.generation
    }
}

/// Arena 无法继续分配时的错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerationalArenaError {
    /// 所有可复用槽均已耗尽且索引超过 `u32` 表示范围。
    CapacityExhausted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Slot<T> {
    Occupied { generation: u32, value: T },
    Vacant { generation: u32, next: Option<u32> },
    Retired,
}

/// 保持稳定句柄且拒绝 generation 回绕的代际 Arena。
///
/// 删除为 `O(1)`；槽位会被复用，但旧句柄的 generation 不再匹配。generation 达到
/// `u32::MAX` 后该槽永久退役，宁可消耗容量也不允许陈旧引用重新生效。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerationalArena<T> {
    slots: Vec<Slot<T>>,
    free_head: Option<u32>,
    len: usize,
}

impl<T> GenerationalArena<T> {
    /// 创建空 Arena。
    pub const fn new() -> Self {
        Self {
            slots: Vec::new(),
            free_head: None,
            len: 0,
        }
    }

    /// 使用给定槽容量创建空 Arena。
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            slots: Vec::with_capacity(capacity),
            free_head: None,
            len: 0,
        }
    }

    /// 插入值并返回稳定代际句柄。
    pub fn insert(&mut self, value: T) -> Result<GenerationalHandle, GenerationalArenaError> {
        if let Some(index) = self.free_head {
            let slot = &mut self.slots[index as usize];
            let (generation, next) = match core::mem::replace(slot, Slot::Retired) {
                Slot::Vacant { generation, next } => (generation, next),
                Slot::Occupied { .. } | Slot::Retired => {
                    unreachable!("Arena 空闲链只能引用可复用槽")
                }
            };
            *slot = Slot::Occupied { generation, value };
            self.free_head = next;
            self.len += 1;
            return Ok(GenerationalHandle { index, generation });
        }

        let index = u32::try_from(self.slots.len())
            .map_err(|_| GenerationalArenaError::CapacityExhausted)?;
        let generation = 1;
        self.slots.push(Slot::Occupied { generation, value });
        self.len += 1;
        Ok(GenerationalHandle { index, generation })
    }

    /// 返回活动元素数量。
    pub const fn len(&self) -> usize {
        self.len
    }

    /// 返回是否没有活动元素。
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 返回已分配槽数量，包含空闲和永久退役槽。
    pub fn slot_count(&self) -> usize {
        self.slots.len()
    }

    /// 判断句柄是否仍指向原对象。
    pub fn contains(&self, handle: GenerationalHandle) -> bool {
        self.get(handle).is_some()
    }

    /// 获取只读对象。
    pub fn get(&self, handle: GenerationalHandle) -> Option<&T> {
        match self.slots.get(handle.index as usize)? {
            Slot::Occupied { generation, value } if *generation == handle.generation => Some(value),
            Slot::Occupied { .. } | Slot::Vacant { .. } | Slot::Retired => None,
        }
    }

    /// 获取可变对象。
    pub fn get_mut(&mut self, handle: GenerationalHandle) -> Option<&mut T> {
        match self.slots.get_mut(handle.index as usize)? {
            Slot::Occupied { generation, value } if *generation == handle.generation => Some(value),
            Slot::Occupied { .. } | Slot::Vacant { .. } | Slot::Retired => None,
        }
    }

    /// 同时借用两个不同句柄；句柄相同或任一失效时返回 `None`。
    pub fn get2_mut(
        &mut self,
        first: GenerationalHandle,
        second: GenerationalHandle,
    ) -> Option<(&mut T, &mut T)> {
        if first.index == second.index {
            return None;
        }
        if first.index as usize >= self.slots.len() || second.index as usize >= self.slots.len() {
            return None;
        }
        let (lower, upper, swapped) = if first.index < second.index {
            (first, second, false)
        } else {
            (second, first, true)
        };
        let (left, right) = self.slots.split_at_mut(upper.index as usize);
        let lower_value = occupied_value(&mut left[lower.index as usize], lower.generation)?;
        let upper_value = occupied_value(&mut right[0], upper.generation)?;
        if swapped {
            Some((upper_value, lower_value))
        } else {
            Some((lower_value, upper_value))
        }
    }

    /// 删除句柄指向的对象；陈旧句柄返回 `None`。
    pub fn remove(&mut self, handle: GenerationalHandle) -> Option<T> {
        let slot = self.slots.get_mut(handle.index as usize)?;
        let matches = matches!(
            slot,
            Slot::Occupied { generation, .. } if *generation == handle.generation
        );
        if !matches {
            return None;
        }
        let Slot::Occupied { generation, value } = core::mem::replace(slot, Slot::Retired) else {
            unreachable!("句柄匹配检查保证槽已占用")
        };
        if let Some(next_generation) = generation.checked_add(1) {
            *slot = Slot::Vacant {
                generation: next_generation,
                next: self.free_head,
            };
            self.free_head = Some(handle.index);
        }
        self.len -= 1;
        Some(value)
    }

    /// 以槽索引升序枚举活动句柄和值。
    pub fn iter(&self) -> impl Iterator<Item = (GenerationalHandle, &T)> {
        self.slots.iter().enumerate().filter_map(|(index, slot)| {
            let Slot::Occupied { generation, value } = slot else {
                return None;
            };
            Some((
                GenerationalHandle {
                    index: index as u32,
                    generation: *generation,
                },
                value,
            ))
        })
    }

    /// 以槽索引升序枚举活动句柄和可变值。
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (GenerationalHandle, &mut T)> {
        self.slots
            .iter_mut()
            .enumerate()
            .filter_map(|(index, slot)| {
                let Slot::Occupied { generation, value } = slot else {
                    return None;
                };
                Some((
                    GenerationalHandle {
                        index: index as u32,
                        generation: *generation,
                    },
                    value,
                ))
            })
    }

    /// 清除全部对象并使当前所有句柄失效。
    pub fn clear(&mut self) {
        self.free_head = None;
        for index in (0..self.slots.len()).rev() {
            let slot = &mut self.slots[index];
            let replacement = match core::mem::replace(slot, Slot::Retired) {
                Slot::Occupied { generation, .. } => generation.checked_add(1),
                Slot::Vacant { generation, .. } => Some(generation),
                Slot::Retired => None,
            };
            if let Some(generation) = replacement {
                *slot = Slot::Vacant {
                    generation,
                    next: self.free_head,
                };
                self.free_head = Some(index as u32);
            }
        }
        self.len = 0;
    }
}

impl<T> Default for GenerationalArena<T> {
    fn default() -> Self {
        Self::new()
    }
}

fn occupied_value<T>(slot: &mut Slot<T>, expected_generation: u32) -> Option<&mut T> {
    match slot {
        Slot::Occupied { generation, value } if *generation == expected_generation => Some(value),
        Slot::Occupied { .. } | Slot::Vacant { .. } | Slot::Retired => None,
    }
}
