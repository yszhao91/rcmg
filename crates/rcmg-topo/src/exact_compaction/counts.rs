//! 中性BRep基表数目投影；不同容器只报原关联长度，不复制计数权重公式。
use super::ExactCompactionError as Error;
/// 七个真实基表的原长度；不拥有几何、不依赖序列化StableID或业务类型。
#[derive(Debug, Clone, Copy, Default)]
pub struct ExactBRepTableCounts {
    /// 顶点表项。
    pub vertices: usize,
    /// 边表项；每边另有两个端点引用。
    pub edges: usize,
    /// 环表项；变长EdgeUses由关联长度迭代器提供。
    pub loops: usize,
    /// 面表项；每面另有一个外环引用，孔环由迭代器提供。
    pub faces: usize,
    /// 壳表项；变长Face引用由迭代器提供。
    pub shells: usize,
    /// 实体表项；每体另有一个外壳引用，内壳由迭代器提供。
    pub solids: usize,
    /// pcurve表项；每条另有Face/Loop/Edge三个引用。
    pub pcurves: usize,
}
impl ExactBRepTableCounts {
    /// 唯一表/固定引用/变长引用计数公式。迭代器依次提供各环EdgeUse、各面孔环、
    /// 各壳Face、各体内壳的长度；不含调用者额外root/support/seed表。
    /// 错误或溢出只返回Budget；不验证引用、几何或授予编辑资格，不分配内存。
    pub fn entry_count(self, relations: impl IntoIterator<Item = usize>) -> Result<usize, Error> {
        let mut count = 0usize;
        for n in [
            self.vertices,
            self.edges,
            self.loops,
            self.faces,
            self.shells,
            self.solids,
            self.pcurves,
            self.edges.checked_mul(2).ok_or(Error::Budget)?,
            self.pcurves.checked_mul(3).ok_or(Error::Budget)?,
            self.faces,
            self.solids,
        ]
        .into_iter()
        .chain(relations)
        {
            count = count.checked_add(n).ok_or(Error::Budget)?;
        }
        Ok(count)
    }
}
