//! 编辑前完成可失败准入；局部提交后不再返回取消/预算错误。
use super::{
    Delaunay2, DelaunayEditMode as Mode, DelaunayEditReport as Report, DelaunayError as Error,
    Site,
    build::{Work, canonical, checked_point},
    cohort::Cohort,
};
use rcmg_core::{XY, revision::RevisionId};
use spade::{Triangulation, handles::FixedVertexHandle};

impl Delaunay2 {
    /// 新增原身份；重复位置合并来源，重复身份拒绝。
    pub fn insert(&mut self, id: u64, point_m: XY<f64>) -> Result<Report, Error> {
        self.insert_with(id, point_m, |_| true)
    }
    /// 新增前检查公开工作/取消；任何返回Err保持原作者、图及修订不变。
    pub fn insert_with(
        &mut self,
        id: u64,
        point_m: XY<f64>,
        control: impl FnMut(usize) -> bool,
    ) -> Result<Report, Error> {
        self.edit(id, Some(point_m), true, control)
    }
    /// 移动原身份；作者位模式保留，不用jitter或容差合点。
    pub fn move_point(&mut self, id: u64, point_m: XY<f64>) -> Result<Report, Error> {
        self.move_point_with(id, point_m, |_| true)
    }
    /// 高连接度删除明确重建；其余修改真实局部更新。
    /// 移动先插入新站点再移除旧点，内部可暂多一个站点；容量约束针对提交结果。
    /// 后端原子调用不可抢占，分配失败遵循Rust全局策略，不承诺OOM回滚。
    pub fn move_point_with(
        &mut self,
        id: u64,
        point_m: XY<f64>,
        control: impl FnMut(usize) -> bool,
    ) -> Result<Report, Error> {
        self.edit(id, Some(point_m), false, control)
    }
    /// 移除原身份；重复位置仍有来源时不移除几何站点。
    pub fn remove(&mut self, id: u64) -> Result<Report, Error> {
        self.remove_with(id, |_| true)
    }
    /// 可取消删除的所有准入检查；提交后不再返回取消假装未修改。
    pub fn remove_with(
        &mut self,
        id: u64,
        control: impl FnMut(usize) -> bool,
    ) -> Result<Report, Error> {
        self.edit(id, None, false, control)
    }
    fn edit(
        &mut self,
        id: u64,
        new: Option<XY<f64>>,
        insert: bool,
        mut control: impl FnMut(usize) -> bool,
    ) -> Result<Report, Error> {
        let old = self.authors.get(&id).copied();
        match (insert, old) {
            (true, Some(_)) => return Err(Error::DuplicateSource(id)),
            (false, None) => return Err(Error::MissingSource(id)),
            _ => {}
        }
        if let Some(p) = new {
            checked_point(p)?;
        }
        let mut work = Work::new(self.options.max_work, &mut control);
        work.add(1)?;
        let before = self.revision;
        if old.zip(new).is_some_and(|(a, b)| bits(a) == bits(b)) {
            return Ok(Report {
                mode: Mode::Unchanged,
                before,
                after: before,
                work_units: work.count(),
                old_degree: 0,
            });
        }
        let after = RevisionId::new(
            before
                .raw()
                .checked_add(1)
                .ok_or(Error::RevisionExhausted)?,
        );
        let count = self.source_count() + usize::from(insert) - usize::from(new.is_none());
        if count > self.options.max_sources {
            return Err(Error::Capacity);
        }
        let old_handle = old.map(|p| self.handle(p)).transpose()?;
        let old_single =
            old_handle.is_some_and(|h| self.backend.vertex(h).data().sources.len() == 1);
        let same_site = old
            .zip(new)
            .is_some_and(|(a, b)| canonical(a) == canonical(b));
        let target = new
            .and_then(|p| {
                self.backend
                    .locate_vertex(checked_point(p).expect("已验证坐标"))
            })
            .map(|v| v.fix());
        let remove_site = old_single && !same_site;
        let add_site = new.is_some() && target.is_none();
        let final_sites = self.site_count() + usize::from(add_site) - usize::from(remove_site);
        if final_sites > self.options.max_sites {
            return Err(Error::Capacity);
        }
        let mut old_degree: usize = 0;
        if let Some(h) = old_handle {
            if !self.backend.vertex(h).data().sources.contains(id) {
                return Err(Error::InconsistentState);
            }
            if remove_site {
                for _ in self.backend.vertex(h).out_edges() {
                    work.add(1)?;
                    old_degree += 1;
                }
            }
        }
        // 插入新点最多给旧站点新增一条连接；保守计入删除前的可能增长。
        let local_degree = old_degree
            .checked_add(usize::from(add_site))
            .ok_or(Error::Capacity)?;
        if remove_site && local_degree > self.options.max_local_star_degree {
            let prefix = work.count();
            let mut options = self.options;
            options.max_work = options
                .max_work
                .checked_sub(prefix)
                .ok_or(Error::Capacity)?;
            let mut used = prefix;
            let points = self
                .authors
                .iter()
                .filter(move |(key, _)| **key != id)
                .map(|(&key, &p)| (key, p))
                .chain(new.map(|p| (id, p)));
            let mut candidate = Self::from_iter(points, count, options, &mut |n| {
                used = prefix + n;
                control(used)
            })?;
            candidate.options = self.options;
            candidate.revision = after;
            *self = candidate;
            return Ok(Report {
                mode: Mode::Rebuilt,
                before,
                after,
                work_units: used,
                old_degree,
            });
        }
        // 唯一可返回Err的后端插入在原数据移除之前；新点已验证且目标不存在。
        work.add(usize::from(add_site) + usize::from(remove_site))?;
        let units = work.count();
        if let Some(p) = new {
            if let Some(h) = target {
                self.backend.vertex_data_mut(h).sources.insert(id);
            } else {
                self.backend
                    .insert(Site {
                        point_m: canonical(p),
                        sources: Cohort::One(id),
                    })
                    .map_err(|_| Error::NumericRange)?;
            }
        }
        if !same_site && let Some(p) = old {
            // 不能跨remove保留Spade句柄；插入/删除之后均按坐标重新定位。
            let h = self.handle(p).expect("旧站点在删除前仍存在");
            if old_single {
                self.backend.remove(h);
            } else {
                self.backend.vertex_data_mut(h).sources.remove_shared(id);
            }
        }
        match new {
            Some(p) => {
                self.authors.insert(id, p);
            }
            None => {
                self.authors.remove(&id);
            }
        }
        self.revision = after;
        Ok(Report {
            mode: if add_site || remove_site {
                Mode::Local
            } else {
                Mode::SourcesOnly
            },
            before,
            after,
            work_units: units,
            old_degree,
        })
    }
    fn handle(&self, p: XY<f64>) -> Result<FixedVertexHandle, Error> {
        self.backend
            .locate_vertex(checked_point(p)?)
            .map(|v| v.fix())
            .ok_or(Error::InconsistentState)
    }
}
fn bits(p: XY<f64>) -> [u64; 2] {
    [p.x.to_bits(), p.y.to_bits()]
}
