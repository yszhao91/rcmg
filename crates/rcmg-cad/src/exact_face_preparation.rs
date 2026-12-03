//! 解析修剪面的可复用参数域准备缓存。

extern crate alloc;

use alloc::{sync::Arc, vec::Vec};
use rcmg_topo::{
    BRepTopology, ExactParameterFaceDomain, FaceId, PCurveDomainError, PCurveDomainOptions,
    TessellatedParameterFace,
};

const DEFAULT_ENTRY_CAPACITY: usize = 1024;

/// 按面的权威参数化语义构造离散修剪域。
///
/// 调用方不得自行猜测曲面是否周期；所有生产路径统一由这里展开 U 接缝。
pub(crate) fn prepare_tessellated_face_domain(
    topology: &BRepTopology,
    face_id: FaceId,
    options: PCurveDomainOptions,
) -> Result<TessellatedParameterFace, PCurveDomainError> {
    ExactParameterFaceDomain::from_topology(topology, face_id)?
        .tessellate_periodic(options, face_u_period(topology, face_id))
}

fn face_u_period(topology: &BRepTopology, face_id: FaceId) -> f32 {
    topology
        .faces
        .get(face_id.0)
        .map(|face| rcmg_topo::surface_u_period(&face.surface))
        .unwrap_or(0.0)
}

#[derive(Debug, Clone)]
struct CachedFaceDomain {
    exact: ExactParameterFaceDomain,
    options: PCurveDomainOptions,
    u_period: f32,
    prepared: Arc<TessellatedParameterFace>,
}

/// 参数域准备缓存的命中统计。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnalyticFacePreparationStats {
    /// 已复用的参数域数量。
    pub hits: usize,
    /// 实际执行离散准备的参数域数量。
    pub misses: usize,
    /// 因容量限制被回收的参数域数量。
    pub evictions: usize,
}

/// 按精确面边界内容复用参数域离散结果的有界缓存。
///
/// 缓存不使用易变化的拓扑 ID；相同曲面边界在布尔重建后仍可命中。完整参数曲线、
/// 原生参数范围、方向和离散选项共同参与相等性判断，避免容差或边界变化复用旧结果。
#[derive(Debug, Clone)]
pub struct AnalyticFacePreparationCache {
    entries: Vec<CachedFaceDomain>,
    capacity: usize,
    stats: AnalyticFacePreparationStats,
}

impl AnalyticFacePreparationCache {
    /// 创建指定最大条目数的准备缓存；零容量会被规范为一个条目。
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            entries: Vec::with_capacity(capacity.clamp(1, DEFAULT_ENTRY_CAPACITY)),
            capacity: capacity.max(1),
            stats: AnalyticFacePreparationStats::default(),
        }
    }

    /// 从拓扑提取精确参数边界，并复用或生成离散分类器。
    pub fn prepare_domain(
        &mut self,
        topology: &BRepTopology,
        face_id: FaceId,
        options: PCurveDomainOptions,
    ) -> Result<Arc<TessellatedParameterFace>, PCurveDomainError> {
        #[cfg(feature = "std")]
        let started = crate::exact_boolean_trace::timing_enabled().then(std::time::Instant::now);
        let exact = {
            let _trace = crate::exact_boolean_trace::stage("face-domain-key-build");
            ExactParameterFaceDomain::from_topology(topology, face_id)?
        };
        // 参数域是否周期属于支撑曲面的语义，必须参与缓存身份与离散。
        // 否则圆柱接缝两侧相差一个整周期的合法边界会被误判为开环。
        let u_period = face_u_period(topology, face_id);
        let cached = {
            let _trace = crate::exact_boolean_trace::stage("face-domain-cache-lookup");
            self.entries.iter().find(|entry| {
                entry.options == options && entry.u_period == u_period && entry.exact == exact
            })
        };
        if let Some(entry) = cached {
            self.stats.hits += 1;
            return Ok(Arc::clone(&entry.prepared));
        }

        let prepared = {
            let _trace = crate::exact_boolean_trace::stage("face-domain-tessellate");
            Arc::new(exact.tessellate_periodic(options, u_period)?)
        };
        #[cfg(feature = "std")]
        if let Some(started) = started {
            let elapsed = started.elapsed();
            if elapsed >= std::time::Duration::from_millis(1) {
                eprintln!(
                    "RCMG face domain timing: face={face_id:?}, outer_points={}, holes={}, boundary_points={}, elapsed={elapsed:?}",
                    prepared.outer_points().len(),
                    prepared.hole_points().count(),
                    prepared.boundary_samples().count(),
                );
            }
        }
        self.stats.misses += 1;
        if self.entries.len() == self.capacity {
            self.entries.remove(0);
            self.stats.evictions += 1;
        }
        self.entries.push(CachedFaceDomain {
            exact,
            options,
            u_period,
            prepared: Arc::clone(&prepared),
        });
        Ok(prepared)
    }

    /// 返回累计命中、构建和回收统计。
    pub const fn stats(&self) -> AnalyticFacePreparationStats {
        self.stats
    }

    /// 返回当前驻留条目数量。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 判断缓存是否没有驻留条目。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 清空驻留数据和统计计数。
    pub fn clear(&mut self) {
        self.entries.clear();
        self.stats = AnalyticFacePreparationStats::default();
    }
}

impl Default for AnalyticFacePreparationCache {
    fn default() -> Self {
        Self::with_capacity(DEFAULT_ENTRY_CAPACITY)
    }
}
