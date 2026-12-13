//! 公共Owner集成验收；独立空圆/方向/面积oracle不调用Spade验证器。
#[path = "delaunay2/build.rs"]
mod build;
#[path = "delaunay2/edit.rs"]
mod edit;
#[path = "delaunay2/oracle.rs"]
mod oracle;
#[path = "delaunay2/voronoi.rs"]
mod voronoi;
#[path = "delaunay2/voronoi_clip.rs"]
mod voronoi_clip;
