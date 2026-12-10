//! 地图模块
//!
//! 提供高精地图、栅格地图等数据结构。

use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;

/// 车道线类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaneMarkingType {
    /// 实线
    Solid,
    /// 虚线
    Dashed,
    /// 双实线
    DoubleSolid,
    /// 双虚线
    DoubleDashed,
}

/// 车道线
#[derive(Debug, Clone)]
pub struct LaneMarking {
    /// 类型
    pub marking_type: LaneMarkingType,
    /// 颜色（0=白色，1=黄色）
    pub color: u8,
    /// 中心线点
    pub points: Vec<XYZ<f64>>,
}

impl LaneMarking {
    /// 创建新的车道线
    pub fn new(marking_type: LaneMarkingType, color: u8, points: Vec<XYZ<f64>>) -> Self {
        Self {
            marking_type,
            color,
            points,
        }
    }
}

/// 车道
#[derive(Debug, Clone)]
pub struct Lane {
    /// 车道 ID
    pub id: u64,
    /// 左边界
    pub left_boundary: LaneMarking,
    /// 右边界
    pub right_boundary: LaneMarking,
    /// 中心线
    pub centerline: Vec<XYZ<f64>>,
    /// 速度限制（m/s）
    pub speed_limit: f64,
}

impl Lane {
    /// 创建新的车道
    pub fn new(
        id: u64,
        left_boundary: LaneMarking,
        right_boundary: LaneMarking,
        centerline: Vec<XYZ<f64>>,
        speed_limit: f64,
    ) -> Self {
        Self {
            id,
            left_boundary,
            right_boundary,
            centerline,
            speed_limit,
        }
    }

    /// 获取车道宽度（近似）
    pub fn width(&self) -> f64 {
        if self.left_boundary.points.is_empty() || self.right_boundary.points.is_empty() {
            return 0.0;
        }

        let left = &self.left_boundary.points[0];
        let right = &self.right_boundary.points[0];

        let dx = left.x - right.x;
        let dy = left.y - right.y;
        (dx * dx + dy * dy).sqrt()
    }
}

/// 占用栅格地图
#[derive(Debug, Clone)]
pub struct OccupancyGrid {
    /// 宽度（格子数）
    pub width: usize,
    /// 高度（格子数）
    pub height: usize,
    /// 分辨率（米/格子）
    pub resolution: f64,
    /// 原点
    pub origin: XYZ<f64>,
    /// 数据（0-100，表示占用概率）
    data: Vec<u8>,
}

impl OccupancyGrid {
    /// 创建新的占用栅格地图
    pub fn new(width: usize, height: usize, resolution: f64, origin: XYZ<f64>) -> Self {
        Self {
            width,
            height,
            resolution,
            origin,
            data: vec![0; width * height],
        }
    }

    /// 设置格子占用概率
    pub fn set_cell(&mut self, x: usize, y: usize, probability: u8) {
        if x < self.width && y < self.height {
            self.data[y * self.width + x] = probability.min(100);
        }
    }

    /// 获取格子占用概率
    pub fn get_cell(&self, x: usize, y: usize) -> u8 {
        if x < self.width && y < self.height {
            self.data[y * self.width + x]
        } else {
            100 // 边界视为完全占用
        }
    }

    /// 世界坐标转栅格坐标
    pub fn world_to_grid(&self, world_pos: &XYZ<f64>) -> (usize, usize) {
        let x = ((world_pos.x - self.origin.x) / self.resolution) as usize;
        let y = ((world_pos.y - self.origin.y) / self.resolution) as usize;
        (x, y)
    }

    /// 栅格坐标转世界坐标
    pub fn grid_to_world(&self, grid_x: usize, grid_y: usize) -> XYZ<f64> {
        let x = self.origin.x + (grid_x as f64 + 0.5) * self.resolution;
        let y = self.origin.y + (grid_y as f64 + 0.5) * self.resolution;
        XYZ::new(x, y, 0.0)
    }

    /// 更新占用概率（对数几率更新）
    pub fn update_cell(&mut self, x: usize, y: usize, observation: bool) {
        if x >= self.width || y >= self.height {
            return;
        }

        let idx = y * self.width + x;
        let current = self.data[idx];

        // 对数几率更新
        let log_odds_current = Self::probability_to_log_odds(current as f64 / 100.0);
        let log_odds_observation = if observation { 0.85 } else { -0.4 };
        let log_odds_new = log_odds_current + log_odds_observation;

        let prob_new = Self::log_odds_to_probability(log_odds_new);
        self.data[idx] = (prob_new * 100.0) as u8;
    }

    fn probability_to_log_odds(p: f64) -> f64 {
        let p = p.clamp(0.01, 0.99);
        (p / (1.0 - p)).ln()
    }

    fn log_odds_to_probability(l: f64) -> f64 {
        let exp_l = l.exp();
        exp_l / (1.0 + exp_l)
    }
}

/// 高精地图
#[derive(Debug, Clone)]
pub struct HdMap {
    /// 车道列表
    pub lanes: Vec<Lane>,
    /// 占用栅格地图
    pub occupancy_grid: OccupancyGrid,
}

impl HdMap {
    /// 创建新的高精地图
    pub fn new(occupancy_grid: OccupancyGrid) -> Self {
        Self {
            lanes: Vec::new(),
            occupancy_grid,
        }
    }

    /// 添加车道
    pub fn add_lane(&mut self, lane: Lane) {
        self.lanes.push(lane);
    }

    /// 根据位置查找最近的车道
    pub fn find_nearest_lane(&self, position: &XYZ<f64>) -> Option<&Lane> {
        let mut nearest_lane = None;
        let mut min_distance = f64::INFINITY;

        for lane in &self.lanes {
            for point in &lane.centerline {
                let dx = point.x - position.x;
                let dy = point.y - position.y;
                let distance = (dx * dx + dy * dy).sqrt();

                if distance < min_distance {
                    min_distance = distance;
                    nearest_lane = Some(lane);
                }
            }
        }

        nearest_lane
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lane_marking_creation() {
        let marking = LaneMarking::new(
            LaneMarkingType::Solid,
            0,
            vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(10.0, 0.0, 0.0)],
        );
        assert_eq!(marking.marking_type, LaneMarkingType::Solid);
        assert_eq!(marking.color, 0);
        assert_eq!(marking.points.len(), 2);
    }

    #[test]
    fn test_lane_creation() {
        let left = LaneMarking::new(
            LaneMarkingType::Solid,
            0,
            vec![XYZ::new(0.0, 2.0, 0.0), XYZ::new(10.0, 2.0, 0.0)],
        );
        let right = LaneMarking::new(
            LaneMarkingType::Dashed,
            0,
            vec![XYZ::new(0.0, -2.0, 0.0), XYZ::new(10.0, -2.0, 0.0)],
        );
        let centerline = vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(10.0, 0.0, 0.0)];

        let lane = Lane::new(1, left, right, centerline, 13.89);
        assert_eq!(lane.id, 1);
        assert!((lane.speed_limit - 13.89).abs() < 1e-10);
    }

    #[test]
    fn test_lane_width() {
        let left = LaneMarking::new(LaneMarkingType::Solid, 0, vec![XYZ::new(0.0, 2.0, 0.0)]);
        let right = LaneMarking::new(LaneMarkingType::Dashed, 0, vec![XYZ::new(0.0, -2.0, 0.0)]);
        let centerline = vec![XYZ::new(0.0, 0.0, 0.0)];

        let lane = Lane::new(1, left, right, centerline, 13.89);
        let width = lane.width();
        assert!((width - 4.0).abs() < 1e-10);
    }

    #[test]
    fn test_occupancy_grid_creation() {
        let grid = OccupancyGrid::new(10, 10, 0.5, XYZ::new(0.0, 0.0, 0.0));
        assert_eq!(grid.width, 10);
        assert_eq!(grid.height, 10);
        assert_eq!(grid.get_cell(0, 0), 0);
    }

    #[test]
    fn test_occupancy_grid_set_get() {
        let mut grid = OccupancyGrid::new(10, 10, 0.5, XYZ::new(0.0, 0.0, 0.0));
        grid.set_cell(5, 5, 80);
        assert_eq!(grid.get_cell(5, 5), 80);
        assert_eq!(grid.get_cell(4, 4), 0);
    }

    #[test]
    fn test_occupancy_grid_coordinate_conversion() {
        let grid = OccupancyGrid::new(10, 10, 1.0, XYZ::new(0.0, 0.0, 0.0));

        let world_pos = XYZ::new(2.5, 3.5, 0.0);
        let (gx, gy) = grid.world_to_grid(&world_pos);
        assert_eq!(gx, 2);
        assert_eq!(gy, 3);

        let world_back = grid.grid_to_world(gx, gy);
        assert!((world_back.x - 2.5).abs() < 1e-10);
        assert!((world_back.y - 3.5).abs() < 1e-10);
    }

    #[test]
    fn test_occupancy_grid_update() {
        let mut grid = OccupancyGrid::new(10, 10, 0.5, XYZ::new(0.0, 0.0, 0.0));

        // 多次观测到占用
        for _ in 0..10 {
            grid.update_cell(5, 5, true);
        }

        let prob = grid.get_cell(5, 5);
        assert!(prob > 50); // 应该增加占用概率
    }

    #[test]
    fn test_hd_map_creation() {
        let grid = OccupancyGrid::new(100, 100, 0.1, XYZ::new(0.0, 0.0, 0.0));
        let map = HdMap::new(grid);
        assert_eq!(map.lanes.len(), 0);
    }

    #[test]
    fn test_hd_map_add_lane() {
        let grid = OccupancyGrid::new(100, 100, 0.1, XYZ::new(0.0, 0.0, 0.0));
        let mut map = HdMap::new(grid);

        let left = LaneMarking::new(LaneMarkingType::Solid, 0, vec![]);
        let right = LaneMarking::new(LaneMarkingType::Dashed, 0, vec![]);
        let centerline = vec![XYZ::new(0.0, 0.0, 0.0)];
        let lane = Lane::new(1, left, right, centerline, 13.89);

        map.add_lane(lane);
        assert_eq!(map.lanes.len(), 1);
    }

    #[test]
    fn test_hd_map_find_nearest_lane() {
        let grid = OccupancyGrid::new(100, 100, 0.1, XYZ::new(0.0, 0.0, 0.0));
        let mut map = HdMap::new(grid);

        let left = LaneMarking::new(LaneMarkingType::Solid, 0, vec![]);
        let right = LaneMarking::new(LaneMarkingType::Dashed, 0, vec![]);
        let centerline = vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(10.0, 0.0, 0.0)];
        let lane = Lane::new(1, left, right, centerline, 13.89);

        map.add_lane(lane);

        let nearest = map.find_nearest_lane(&XYZ::new(5.0, 0.5, 0.0));
        assert!(nearest.is_some());
        assert_eq!(nearest.unwrap().id, 1);
    }
}
