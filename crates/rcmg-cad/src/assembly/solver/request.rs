//! 装配求解器内部的稳定请求对象。

use super::{ComponentId, MateEntity};

/// 一对参与配合求解的组件与几何引用。
///
/// 将重复出现的组件标识和实体引用收束为一个不可变请求，避免各类配合
/// 求解器形成易错的长参数列表。该类型仅用于装配求解器内部，不改变公共 API。
#[derive(Debug, Clone, Copy)]
pub(super) struct MateEntityPair<'a> {
    pub first_component: ComponentId,
    pub second_component: ComponentId,
    pub first_entity: &'a MateEntity,
    pub second_entity: &'a MateEntity,
}

impl<'a> MateEntityPair<'a> {
    pub const fn new(
        first_component: ComponentId,
        second_component: ComponentId,
        first_entity: &'a MateEntity,
        second_entity: &'a MateEntity,
    ) -> Self {
        Self {
            first_component,
            second_component,
            first_entity,
            second_entity,
        }
    }
}
