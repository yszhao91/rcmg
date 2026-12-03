//! PCG（程序化内容生成）模块
//!
//! 提供游戏中常用的程序化生成算法

extern crate alloc;
use alloc::vec::Vec;

/// 迷宫生成
pub mod maze {
    use super::*;

    /// 迷宫单元格
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Cell {
        pub x: usize,
        pub y: usize,
        pub walls: [bool; 4], // [北, 东, 南, 西]
        pub visited: bool,
    }

    /// 迷宫
    pub struct Maze {
        pub width: usize,
        pub height: usize,
        pub cells: Vec<Cell>,
    }

    impl Maze {
        /// 创建新迷宫
        pub fn new(width: usize, height: usize) -> Self {
            let mut cells = Vec::with_capacity(width * height);
            for y in 0..height {
                for x in 0..width {
                    cells.push(Cell {
                        x,
                        y,
                        walls: [true, true, true, true],
                        visited: false,
                    });
                }
            }
            Self {
                width,
                height,
                cells,
            }
        }

        /// 获取单元格索引
        fn index(&self, x: usize, y: usize) -> usize {
            y * self.width + x
        }

        /// 递归回溯算法生成迷宫
        pub fn generate_recursive_backtracking(&mut self, seed: u32) {
            let mut rng = seed;
            let mut rand = || {
                rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                rng
            };

            let mut stack = Vec::new();
            let start_x = 0;
            let start_y = 0;

            let idx = self.index(start_x, start_y);
            self.cells[idx].visited = true;
            stack.push((start_x, start_y));

            while let Some((x, y)) = stack.last().copied() {
                let mut neighbors = Vec::new();

                // 检查四个方向的邻居
                if y > 0 && !self.cells[self.index(x, y - 1)].visited {
                    neighbors.push((x, y - 1, 0)); // 北
                }
                if x < self.width - 1 && !self.cells[self.index(x + 1, y)].visited {
                    neighbors.push((x + 1, y, 1)); // 东
                }
                if y < self.height - 1 && !self.cells[self.index(x, y + 1)].visited {
                    neighbors.push((x, y + 1, 2)); // 南
                }
                if x > 0 && !self.cells[self.index(x - 1, y)].visited {
                    neighbors.push((x - 1, y, 3)); // 西
                }

                if neighbors.is_empty() {
                    stack.pop();
                } else {
                    let choice = (rand() as usize) % neighbors.len();
                    let (nx, ny, dir) = neighbors[choice];

                    // 移除墙壁
                    let current_idx = self.index(x, y);
                    let next_idx = self.index(nx, ny);
                    self.cells[current_idx].walls[dir] = false;
                    self.cells[next_idx].walls[(dir + 2) % 4] = false;

                    self.cells[next_idx].visited = true;
                    stack.push((nx, ny));
                }
            }
        }
    }
}

/// 地形生成
pub mod terrain {
    use super::*;

    /// 高度图
    pub struct HeightMap {
        pub width: usize,
        pub height: usize,
        pub data: Vec<f32>,
    }

    impl HeightMap {
        /// 创建新高度图
        pub fn new(width: usize, height: usize) -> Self {
            Self {
                width,
                height,
                data: vec![0.0; width * height],
            }
        }

        /// 获取高度
        pub fn get(&self, x: usize, y: usize) -> f32 {
            self.data[y * self.width + x]
        }

        /// 设置高度
        pub fn set(&mut self, x: usize, y: usize, value: f32) {
            self.data[y * self.width + x] = value;
        }

        /// 应用侵蚀模拟（简化版）
        ///
        /// # 参数
        ///
        /// - `iterations`: 迭代次数
        /// - `erosion_rate`: 侵蚀率
        pub fn apply_erosion(&mut self, iterations: usize, erosion_rate: f32) {
            for _ in 0..iterations {
                let mut new_data = self.data.clone();

                for y in 1..self.height - 1 {
                    for x in 1..self.width - 1 {
                        let current = self.get(x, y);

                        // 计算周围平均高度
                        let mut sum = 0.0;
                        let mut count = 0;
                        for dy in -1..=1 {
                            for dx in -1..=1 {
                                if dx == 0 && dy == 0 {
                                    continue;
                                }
                                let nx = (x as i32 + dx) as usize;
                                let ny = (y as i32 + dy) as usize;
                                sum += self.get(nx, ny);
                                count += 1;
                            }
                        }
                        let avg = sum / count as f32;

                        // 侵蚀：高处向低处移动
                        let diff = current - avg;
                        new_data[y * self.width + x] = current - diff * erosion_rate;
                    }
                }

                self.data = new_data;
            }
        }

        /// 归一化到 [0, 1]
        pub fn normalize(&mut self) {
            let min = self.data.iter().copied().fold(f32::INFINITY, f32::min);
            let max = self.data.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let range = max - min;

            if range > 0.0 {
                for value in &mut self.data {
                    *value = (*value - min) / range;
                }
            }
        }

        /// 应用梯度（坡度）过滤
        ///
        /// 返回每个点的坡度（0-1，0=平坦，1=垂直）
        pub fn calculate_slope(&self) -> Vec<f32> {
            let mut slopes = vec![0.0; self.width * self.height];

            for y in 1..self.height - 1 {
                for x in 1..self.width - 1 {
                    let hx = self.get(x + 1, y) - self.get(x - 1, y);
                    let hy = self.get(x, y + 1) - self.get(x, y - 1);

                    let slope = (hx * hx + hy * hy).sqrt();
                    slopes[y * self.width + x] = slope.min(1.0);
                }
            }

            slopes
        }
    }
}

/// 洞穴生成
pub mod cave {
    use super::*;

    /// 细胞自动机洞穴生成
    ///
    /// # 参数
    ///
    /// - `width`, `height`: 地图尺寸
    /// - `fill_probability`: 初始填充概率（0-1）
    /// - `iterations`: 平滑迭代次数
    /// - `seed`: 随机种子
    ///
    /// # 返回
    ///
    /// 布尔数组，true = 墙壁，false = 空地
    pub fn generate_cellular_automata(
        width: usize,
        height: usize,
        fill_probability: f32,
        iterations: usize,
        seed: u32,
    ) -> Vec<bool> {
        let mut rng = seed;
        let mut rand = || {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            (rng as f32) / (u32::MAX as f32)
        };

        // 初始化随机地图
        let mut map = vec![false; width * height];
        for cell in &mut map {
            *cell = rand() < fill_probability;
        }

        // 细胞自动机规则：如果周围 5 个以上是墙，则变成墙
        for _ in 0..iterations {
            let mut new_map = map.clone();

            for y in 1..height - 1 {
                for x in 1..width - 1 {
                    let mut wall_count = 0;

                    for dy in -1..=1 {
                        for dx in -1..=1 {
                            if dx == 0 && dy == 0 {
                                continue;
                            }
                            let nx = (x as i32 + dx) as usize;
                            let ny = (y as i32 + dy) as usize;
                            if map[ny * width + nx] {
                                wall_count += 1;
                            }
                        }
                    }

                    new_map[y * width + x] = wall_count >= 5;
                }
            }

            map = new_map;
        }

        map
    }

    /// Drunk Walk 洞穴生成
    ///
    /// 模拟醉汉随机行走挖掘洞穴
    pub fn generate_drunk_walk(width: usize, height: usize, steps: usize, seed: u32) -> Vec<bool> {
        let mut map = vec![true; width * height]; // 全是墙

        let mut rng = seed;
        let mut rand = || {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            rng
        };

        let mut x = width / 2;
        let mut y = height / 2;

        for _ in 0..steps {
            map[y * width + x] = false; // 挖空

            // 随机移动
            let dir = (rand() % 4) as usize;
            match dir {
                0 if y > 0 => y -= 1,
                1 if x < width - 1 => x += 1,
                2 if y < height - 1 => y += 1,
                3 if x > 0 => x -= 1,
                _ => {}
            }
        }

        map
    }
}

/// 房间生成
pub mod room {
    use super::*;

    /// 矩形房间
    #[derive(Debug, Clone, Copy)]
    pub struct Rect {
        pub x: i32,
        pub y: i32,
        pub width: i32,
        pub height: i32,
    }

    impl Rect {
        pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
            Self {
                x,
                y,
                width,
                height,
            }
        }

        pub fn center(&self) -> (i32, i32) {
            (self.x + self.width / 2, self.y + self.height / 2)
        }

        pub fn intersects(&self, other: &Rect) -> bool {
            self.x < other.x + other.width
                && self.x + self.width > other.x
                && self.y < other.y + other.height
                && self.y + self.height > other.y
        }
    }

    /// BSP（二叉空间分割）房间生成
    pub fn generate_bsp_rooms(
        width: i32,
        height: i32,
        min_room_size: i32,
        max_depth: usize,
        seed: u32,
    ) -> Vec<Rect> {
        let mut rooms = Vec::new();
        let mut rng = seed;
        let mut rand = || {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            rng
        };

        fn split_recursive(
            area: Rect,
            depth: usize,
            max_depth: usize,
            min_size: i32,
            rooms: &mut Vec<Rect>,
            rand: &mut dyn FnMut() -> u32,
        ) {
            let Rect {
                x,
                y,
                width: w,
                height: h,
            } = area;
            if depth >= max_depth || w < min_size * 2 || h < min_size * 2 {
                // 创建房间（留出边界）
                let room_w = w - 2;
                let room_h = h - 2;
                if room_w >= min_size && room_h >= min_size {
                    rooms.push(Rect::new(x + 1, y + 1, room_w, room_h));
                }
                return;
            }

            // 随机选择水平或垂直分割
            let horizontal = if w > h {
                false
            } else if h > w {
                true
            } else {
                rand().is_multiple_of(2)
            };

            if horizontal {
                let split_y = y + min_size + ((rand() as i32) % (h - min_size * 2));
                split_recursive(
                    Rect::new(x, y, w, split_y - y),
                    depth + 1,
                    max_depth,
                    min_size,
                    rooms,
                    rand,
                );
                split_recursive(
                    Rect::new(x, split_y, w, h - (split_y - y)),
                    depth + 1,
                    max_depth,
                    min_size,
                    rooms,
                    rand,
                );
            } else {
                let split_x = x + min_size + ((rand() as i32) % (w - min_size * 2));
                split_recursive(
                    Rect::new(x, y, split_x - x, h),
                    depth + 1,
                    max_depth,
                    min_size,
                    rooms,
                    rand,
                );
                split_recursive(
                    Rect::new(split_x, y, w - (split_x - x), h),
                    depth + 1,
                    max_depth,
                    min_size,
                    rooms,
                    rand,
                );
            }
        }

        split_recursive(
            Rect::new(0, 0, width, height),
            0,
            max_depth,
            min_room_size,
            &mut rooms,
            &mut rand,
        );
        rooms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_maze_generation() {
        let mut maze = maze::Maze::new(10, 10);
        maze.generate_recursive_backtracking(42);

        // 验证所有单元格都被访问
        assert!(maze.cells.iter().all(|c| c.visited));
    }

    #[test]
    fn test_heightmap() {
        let mut hm = terrain::HeightMap::new(10, 10);
        hm.set(5, 5, 1.0);
        assert_eq!(hm.get(5, 5), 1.0);
    }

    #[test]
    fn test_cave_generation() {
        let cave = cave::generate_cellular_automata(50, 50, 0.45, 5, 42);
        assert_eq!(cave.len(), 50 * 50);
    }

    #[test]
    fn test_room_generation() {
        let rooms = room::generate_bsp_rooms(100, 100, 5, 4, 42);
        assert!(!rooms.is_empty());
    }
}
