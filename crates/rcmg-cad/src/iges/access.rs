//! IGES 文件状态与精确拓扑的只读访问接口。

use alloc::collections::BTreeMap;
use rcmg_core::Result;

use super::{
    IgesBrepImport, IgesDirectoryMetadata, IgesEntity, IgesFile, IgesGlobalSection,
    IgesTransformation,
};

impl IgesFile {
    /// 获取实体
    pub fn get_entity(&self, sequence: i32) -> Option<&IgesEntity> {
        self.entities.get(&sequence)
    }

    /// 获取所有实体
    pub fn entities(&self) -> &BTreeMap<i32, IgesEntity> {
        &self.entities
    }

    /// 返回 Global Section 中的比例、分隔符和长度单位。
    pub fn global(&self) -> &IgesGlobalSection {
        &self.global
    }

    /// 返回协议目录项中的原始标签与层级。
    pub fn directory_metadata(&self, sequence: i32) -> Option<&IgesDirectoryMetadata> {
        self.directory_metadata.get(&sequence)
    }

    /// 返回实体 Directory Entry 声明的直接 Type 124 引用。
    pub fn transformation_reference(&self, sequence: i32) -> Option<i32> {
        self.transformation_references.get(&sequence).copied()
    }

    /// 解析实体的完整 Type 124 变换链，未声明时返回单位变换。
    pub fn entity_transformation(&self, sequence: i32) -> Result<IgesTransformation> {
        crate::iges_transform::resolve_transformation(
            sequence, &self.transformation_references, &self.transformations,
        )
    }

    /// 从 Type 186 流形实体重建当前权威精确 B-Rep。
    pub fn parse_brep(&self) -> Result<crate::brep::BRepTopology> {
        crate::iges_brep::parse_iges_brep(self).map(|result| result.topology)
    }

    /// 重建精确 B-Rep，并保留 IGES 实体及列表子索引来源映射。
    pub fn parse_brep_with_provenance(&self) -> Result<IgesBrepImport> {
        crate::iges_brep::parse_iges_brep(self)
    }

    /// 获取文件头信息
    pub fn header(&self) -> &str {
        &self.header
    }
}
