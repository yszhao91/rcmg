//! 同一份枚举声明同时生成强类型关系和工具可读的参数表，新增关系自动进入目录。
macro_rules! declare_constraints {
    ($($(#[$doc:meta])* $name:ident { $($(#[$note:meta])* $field:ident : $ty:ty),* $(,)? }),* $(,)?) => {
        /// 尺寸、几何关系、曲线关系和定位约束的统一枚举。
        #[cfg_attr(feature="std",derive(serde::Serialize,serde::Deserialize),serde(deny_unknown_fields))]
        #[derive(Debug,Clone)]
        pub enum Constraint {
            $($(#[$doc])* $name { $($(#[$note])* $field:$ty,)* },)*
        }
        impl Constraint {
            /// 关系名称和字段类型，由原枚举生成。实体索引从零开始，长度 m，角度 rad。
            #[cfg(feature="std")]
            pub fn relation_fields() -> std::collections::BTreeMap<&'static str, std::collections::BTreeMap<&'static str, &'static str>> {
                std::collections::BTreeMap::from([
                    $((stringify!($name),std::collections::BTreeMap::from([
                        $((stringify!($field),stringify!($ty)),)*
                    ])),)*
                ])
            }
        }
    }
}
pub(super) use declare_constraints;
