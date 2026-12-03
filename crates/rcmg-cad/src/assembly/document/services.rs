//! 求解、检查、持久化和统计服务门面。

use alloc::vec::Vec;
use crate::assembly::{AssemblyError, AssemblyResult};
use super::{metadata::AssemblyStatistics, model::Assembly};

impl Assembly {
    /// 求解全部活动配合。
    pub fn solve(&mut self) -> AssemblyResult<crate::assembly::SolverResult> {
        crate::assembly::AssemblySolver::new().solve(self)
    }
    /// 执行装配干涉检查。
    pub fn check_interference(&self) -> AssemblyResult<Vec<crate::assembly::Interference>> {
        crate::assembly::InterferenceChecker::new().check(self)
    }
    /// 生成当前活动配置的完整干涉分析报告。
    pub fn analyze_interference(&self) -> AssemblyResult<crate::assembly::InterferenceReport> {
        crate::assembly::InterferenceChecker::new().analyze(
            self,
            crate::assembly::InterferenceAnalysisOptions::default(),
        )
    }
    /// 生成当前活动配置的完整间隙分析报告。
    pub fn analyze_clearance(&self) -> AssemblyResult<crate::assembly::ClearanceReport> {
        crate::assembly::ClearanceAnalysis::new().analyze_report(
            self,
            crate::assembly::ClearanceAnalysisOptions::default(),
        )
    }
    /// 生成当前活动配置的完整质量属性报告。
    pub fn analyze_mass_properties(&self) -> crate::assembly::MassPropertiesReport {
        crate::assembly::analyze_mass_properties(
            self,
            crate::assembly::MassPropertiesOptions::default(),
        )
    }
    /// 生成当前活动配置的专业物料清单。
    pub fn generate_bom(&self) -> crate::assembly::BillOfMaterials {
        crate::assembly::BillOfMaterials::generate(
            self,
            crate::assembly::BOMOptions::default(),
        )
    }
    /// 生成当前活动配置的非破坏式爆炸图。
    pub fn generate_exploded_view(&self) -> AssemblyResult<crate::assembly::ExplodedViewReport> {
        crate::assembly::ExplodedView::generate(
            self,
            crate::assembly::ExplodedViewOptions::default(),
        )
    }
    /// 按扩展名保存 XOR 装配文档。
    pub fn save(&self, path: &str) -> AssemblyResult<()> {
        use crate::serialization::FileFormat;
        let extension = path.rsplit('.').next()
            .ok_or_else(|| AssemblyError::SerializationError("无法识别文件格式".into()))?;
        let format = FileFormat::from_extension(extension)
            .and_then(|value| value.to_xor_format())
            .ok_or_else(|| AssemblyError::SerializationError("仅支持 XOR 格式 (.xor/.xory/.xorj)".into()))?;
        let schema = crate::assembly::serialization::to_schema(self);
        crate::serialization::XorWriter::new(format).write_assembly(path, &schema)
            .map_err(|error| AssemblyError::SerializationError(alloc::format!("保存失败: {error:?}")))
    }
    /// 从 XOR 装配文档加载聚合根。
    pub fn load(path: &str) -> AssemblyResult<Self> {
        use crate::serialization::FileFormat;
        let extension = path.rsplit('.').next()
            .ok_or_else(|| AssemblyError::SerializationError("无法识别文件格式".into()))?;
        let format = FileFormat::from_extension(extension)
            .and_then(|value| value.to_xor_format())
            .ok_or_else(|| AssemblyError::SerializationError("仅支持 XOR 格式 (.xor/.xory/.xorj)".into()))?;
        let schema = crate::serialization::XorReader::new(format).read_assembly(path)
            .map_err(|error| AssemblyError::SerializationError(alloc::format!("加载失败: {error:?}")))?;
        crate::assembly::serialization::from_schema(&schema)
    }
    /// 计算当前文档统计快照。
    pub fn get_statistics(&self) -> AssemblyStatistics {
        AssemblyStatistics {
            total_components: self.components.len(), total_mates: self.mates.len(),
            total_features: self.features.len(), total_configurations: self.configurations.len(),
            fixed_components: self.components.values().filter(|value| value.is_fixed).count(),
            suppressed_components: self.components.values().filter(|value| value.is_suppressed).count(),
        }
    }
}
