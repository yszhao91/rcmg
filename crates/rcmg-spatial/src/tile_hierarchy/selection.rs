use super::{
    TileFocus,
    priority::{PreparedFocus, Requests},
};
use super::{
    TileHierarchy, TileNode, TileProjection, TileSelection, TileSelectionBudget, TileView,
};
use alloc::{string::String, vec::Vec};
use rcmg_scalar::{Root, Trig};

impl TileHierarchy {
    /// 就绪回调必须表示完整内容依赖可用；可见性回调接收(节点索引,视图索引)。
    /// 剔除只由宿主的权威包围体/视锥核判定；没有证明时返回 true，不能猜测不可见。
    /// 本内核只做层次切换，不复制剔除算法。只读树可由多个宿主共享。
    pub fn select(
        &self,
        views: &[TileView],
        budget: TileSelectionBudget,
        ready: impl FnMut(usize) -> bool,
        visible: impl FnMut(usize, usize) -> bool,
    ) -> Result<TileSelection, String> {
        self.select_focused(views, &[], budget, ready, visible)
    }

    /// 关注范围只决定已访问缺块的请求次序，不改可绘集合。空切片表示全景等权。
    /// visible 是独立的硬剔除证据，必须能证明整棵子树都无需参与该视图。
    pub fn select_focused(
        &self,
        views: &[TileView],
        focus: &[TileFocus],
        budget: TileSelectionBudget,
        mut ready: impl FnMut(usize) -> bool,
        mut visible: impl FnMut(usize, usize) -> bool,
    ) -> Result<TileSelection, String> {
        if views.is_empty() || views.len() > 64 || budget.maximum_visited == 0 {
            return Err("瓦片选择需要 1..64 个视图和非零遍历预算".into());
        }
        for view in views {
            view.validate()?;
        }
        if !focus.is_empty() && focus.len() != views.len() {
            return Err("加载关注范围必须与视图一一对应".into());
        }
        let prepared = focus
            .iter()
            .zip(views)
            .map(|(f, v)| f.prepare(v))
            .collect::<Result<Vec<_>, _>>()?;
        let mut traversal = Traversal {
            focus: &prepared,
            requests: Requests::default(),
            hierarchy: self,
            views,
            budget,
            ready: &mut ready,
            visible: &mut visible,
            result: TileSelection::default(),
        };
        traversal.result.complete = traversal.visit(self.root, 0, 0);
        traversal.result.requests = traversal.requests.finish();
        Ok(traversal.result)
    }
}

struct Traversal<'a, R, V> {
    hierarchy: &'a TileHierarchy,
    views: &'a [TileView],
    focus: &'a [PreparedFocus<'a>],
    requests: Requests,
    budget: TileSelectionBudget,
    ready: &'a mut R,
    visible: &'a mut V,
    result: TileSelection,
}

impl<R: FnMut(usize) -> bool, V: FnMut(usize, usize) -> bool> Traversal<'_, R, V> {
    fn visit(&mut self, index: usize, reserved_siblings: usize, depth: u8) -> bool {
        if self.result.visited >= self.budget.maximum_visited {
            self.result.budget_limited = true;
            return false;
        }
        self.result.visited += 1;
        let node = &self.hierarchy.nodes[index];
        let mut visible = false;
        let mut ready = false;
        let mut refine = false;
        let mut foreground = false;
        let mut worst = 0.0_f64;
        for (view_index, view) in self.views.iter().enumerate() {
            if (self.visible)(index, view_index) {
                if !visible {
                    ready = node.content.is_some() && (self.ready)(index);
                    visible = true;
                }
                let error = screen_error(node, view);
                refine |= error > view.maximum_error_pixels;
                if ready || node.content.is_none() {
                    continue;
                }
                let primary = self.focus.is_empty() || self.focus[view_index].foreground(node);
                // 屏外相机即使离得很近也不抬高另一台相机的前景请求。
                if primary && !foreground {
                    worst = 0.;
                    foreground = true;
                }
                if primary == foreground {
                    worst = worst.max(error / view.maximum_error_pixels);
                }
            }
        }
        if !visible {
            return true;
        }
        if node.content.is_some() && !ready {
            self.result.budget_limited |= self.requests.offer(
                self.budget.maximum_requests,
                index,
                depth,
                foreground,
                worst,
            );
        }
        if node.children.is_empty() {
            self.result.unresolved_leaves += usize::from(refine);
        } else if refine || !ready {
            // 部分子块不能替换整个父块；一处未就绪即回退完整父内容。
            let saved = self.result.selected.len();
            let coarse = self.result.coarse_tiles;
            let mut covered = true;
            if node.children.len()
                > self.budget.maximum_visited - self.result.visited - reserved_siblings
            {
                self.result.budget_limited = true;
                covered = false;
            } else {
                for (offset, child) in node.children.iter().enumerate() {
                    // 为每个尚未访问的兄弟保留一次访问，不能把预算全花在首个子树，
                    // 否则已有完整 Ready 树也会每帧退回最粗根块而无法细化。
                    covered &= self.visit(
                        *child,
                        reserved_siblings + node.children.len() - offset - 1,
                        depth + 1,
                    );
                }
            }
            if covered {
                return true;
            }
            self.result.selected.truncate(saved);
            self.result.coarse_tiles = coarse + usize::from(ready && refine);
        }
        if ready {
            self.result.selected.push(index);
        }
        ready
    }
}

fn screen_error(node: &TileNode, view: &TileView) -> f64 {
    if node.geometric_error == 0.0 {
        return 0.0;
    }
    let pixels_per_meter = match view.projection {
        TileProjection::Orthographic { vertical_size } => {
            f64::from(view.height_pixels) / vertical_size
        }
        TileProjection::Perspective {
            vertical_fov_radians,
        } => {
            let delta: [f64; 3] = core::array::from_fn(|i| node.center[i] - view.position[i]);
            let distance = Root::hypot(Root::hypot(delta[0], delta[1]), delta[2]) - node.radius;
            if distance <= 0.0 {
                return f64::INFINITY;
            }
            f64::from(view.height_pixels) / (2.0 * Trig::tan(vertical_fov_radians * 0.5) * distance)
        }
    };
    node.geometric_error * pixels_per_meter
}
