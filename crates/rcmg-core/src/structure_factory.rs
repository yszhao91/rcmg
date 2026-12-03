//! 类型安全、开放组合的数据结构后端工厂注册表。
//!
//! 一个注册表只服务同一输入、输出和错误类型的端口族。不同语义端口分别建立注册表，
//! 禁止通过 `Any` 或万能枚举混合 bounds、point、topology、sparse 等不兼容后端。

/// 一个叶级结构后端的类型安全构造器。
pub trait StructureBackendFactory {
    /// 构建所需的类型化输入。
    type Input;
    /// 构建完成后的端口类型。
    type Output;
    /// 叶级构建错误。
    type Error;

    /// 返回与叶级结构目录一致的稳定后端 ID。
    fn backend_id(&self) -> &'static str;

    /// 使用完整输入构建后端；失败时不得发布部分结果。
    fn build(&self, input: Self::Input) -> Result<Self::Output, Self::Error>;
}

/// 工厂注册表定义无效。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StructureFactoryRegistryError {
    /// 指定位置的工厂返回空稳定 ID。
    EmptyBackendId {
        /// 工厂在注册切片中的位置。
        index: usize,
    },
    /// 同一个稳定 ID 被多个工厂占用。
    DuplicateBackendId {
        /// 冲突的稳定后端 ID。
        backend_id: &'static str,
        /// 第一个工厂的位置。
        first_index: usize,
        /// 第二个工厂的位置。
        second_index: usize,
    },
}

/// 按稳定 ID 构建后端时的错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StructureFactoryBuildError<E> {
    /// 注册表中不存在选中的稳定 ID。
    UnknownBackend {
        /// 请求的稳定后端 ID。
        backend_id: &'static str,
    },
    /// 叶级工厂返回的类型化错误。
    Backend(E),
}

/// 同一类型化端口族的只读工厂组合。
///
/// 注册表借用调用方提供的稳定切片，因此核心库、插件和应用可以在装配根组合工厂，
/// 无需全局可变注册表，也不会引入初始化顺序和并发写入问题。
pub struct StructureFactoryRegistry<'a, Input, Output, Error> {
    factories: &'a [&'a dyn StructureBackendFactory<Input = Input, Output = Output, Error = Error>],
}

impl<Input, Output, Error> Copy for StructureFactoryRegistry<'_, Input, Output, Error> {}

impl<Input, Output, Error> Clone for StructureFactoryRegistry<'_, Input, Output, Error> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<'a, Input, Output, Error> StructureFactoryRegistry<'a, Input, Output, Error> {
    /// 校验工厂 ID 唯一性并建立只读注册表。
    pub fn try_new(
        factories: &'a [&'a dyn StructureBackendFactory<Input = Input, Output = Output, Error = Error>],
    ) -> Result<Self, StructureFactoryRegistryError> {
        for (index, factory) in factories.iter().enumerate() {
            let backend_id = factory.backend_id();
            if backend_id.is_empty() {
                return Err(StructureFactoryRegistryError::EmptyBackendId { index });
            }
            if let Some(first_index) = factories[..index]
                .iter()
                .position(|other| other.backend_id() == backend_id)
            {
                return Err(StructureFactoryRegistryError::DuplicateBackendId {
                    backend_id,
                    first_index,
                    second_index: index,
                });
            }
        }
        Ok(Self { factories })
    }

    /// 返回注册工厂数量。
    pub const fn len(self) -> usize {
        self.factories.len()
    }

    /// 返回注册表是否为空。
    pub const fn is_empty(self) -> bool {
        self.factories.is_empty()
    }

    /// 以确定性装配顺序枚举稳定后端 ID。
    pub fn backend_ids(self) -> impl Iterator<Item = &'static str> + 'a {
        self.factories.iter().map(|factory| factory.backend_id())
    }

    /// 查询指定稳定 ID 的工厂。
    pub fn factory(
        self,
        backend_id: &str,
    ) -> Option<&'a dyn StructureBackendFactory<Input = Input, Output = Output, Error = Error>>
    {
        self.factories
            .iter()
            .copied()
            .find(|factory| factory.backend_id() == backend_id)
    }

    /// 通过稳定 ID 构建后端。
    pub fn build(
        self,
        backend_id: &'static str,
        input: Input,
    ) -> Result<Output, StructureFactoryBuildError<Error>> {
        self.factory(backend_id)
            .ok_or(StructureFactoryBuildError::UnknownBackend { backend_id })?
            .build(input)
            .map_err(StructureFactoryBuildError::Backend)
    }
}
