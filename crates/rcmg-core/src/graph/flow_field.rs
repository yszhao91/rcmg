//! 原flow_field图算法；归集前后保持计算、节点顺序与结果合同。
use alloc::collections::VecDeque;
use alloc::{vec, vec::Vec};

/// 流场（每个单元格指向目标的方向）
pub struct FlowField {
    /// 网格横向单元数。
    pub width: usize,
    /// 网格纵向单元数。
    pub height: usize,
    /// 每个单元到目标的离散方向，阻塞或不可达为None。
    pub directions: Vec<Option<(i32, i32)>>, // (dx, dy)
}

impl FlowField {
    /// 生成流场
    ///
    /// # 参数
    ///
    /// - `width`, `height`: 网格尺寸
    /// - `goal`: 目标位置
    /// - `obstacles`: 障碍物位置
    pub fn generate(
        width: usize,
        height: usize,
        goal: (usize, usize),
        obstacles: &[(usize, usize)],
    ) -> Self {
        let mut distances = vec![f32::INFINITY; width * height];
        let mut directions = vec![None; width * height];

        // 标记障碍物
        for &(x, y) in obstacles {
            distances[y * width + x] = -1.0; // 使用负数标记障碍物
        }

        // BFS 计算距离场
        let mut queue = VecDeque::new();
        distances[goal.1 * width + goal.0] = 0.0;
        queue.push_back(goal);

        while let Some((x, y)) = queue.pop_front() {
            let current_dist = distances[y * width + x];

            // 检查四个方向
            let neighbors = [
                (x.wrapping_sub(1), y),
                (x + 1, y),
                (x, y.wrapping_sub(1)),
                (x, y + 1),
            ];

            for &(nx, ny) in &neighbors {
                if nx >= width || ny >= height {
                    continue;
                }

                let idx = ny * width + nx;
                if distances[idx] == -1.0 {
                    continue; // 障碍物
                }

                let new_dist = current_dist + 1.0;
                if new_dist < distances[idx] {
                    distances[idx] = new_dist;
                    queue.push_back((nx, ny));
                }
            }
        }

        // 计算流场方向
        for y in 0..height {
            for x in 0..width {
                let idx = y * width + x;
                if distances[idx] == -1.0 || distances[idx] == 0.0 {
                    continue;
                }

                let mut best_dir = None;
                let mut best_dist = distances[idx];

                let neighbors = [
                    ((x.wrapping_sub(1), y), (-1, 0)),
                    ((x + 1, y), (1, 0)),
                    ((x, y.wrapping_sub(1)), (0, -1)),
                    ((x, y + 1), (0, 1)),
                ];

                for &((nx, ny), dir) in &neighbors {
                    if nx >= width || ny >= height {
                        continue;
                    }

                    let neighbor_dist = distances[ny * width + nx];
                    if neighbor_dist >= 0.0 && neighbor_dist < best_dist {
                        best_dist = neighbor_dist;
                        best_dir = Some(dir);
                    }
                }

                directions[idx] = best_dir;
            }
        }

        Self {
            width,
            height,
            directions,
        }
    }

    /// 获取位置的流场方向
    pub fn get_direction(&self, x: usize, y: usize) -> Option<(i32, i32)> {
        self.directions[y * self.width + x]
    }
}
