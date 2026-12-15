//! 参数以 m 表示，数量无量纲。范围用于限定建模精度和资源开销，不代表设计规范。
use serde::{Deserialize, Serialize};

/// 洞门形式，各拱的净宽独立计量。
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "snake_case")]
pub enum PortalType {
    /// 单洞翼墙。
    #[default]
    Wing,
    /// 端墙、附壁柱与檐口。
    Facade,
    /// 分离式双洞，共用洞门和中央墙。
    Twin,
    /// 明洞加强肋与两侧扶壁。
    Ribbed,
    /// 三心拱直切。
    ThreeCenter,
    /// 三心拱斜切。
    Oblique,
}
/// 盖梁下部形式。柱距在独柱形式下表示两侧支座轴距。
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "snake_case")]
pub enum PierType {
    /// 双柱墩。
    #[default]
    Twin,
    /// 花瓶形独柱。
    Hammerhead,
    /// 分叉斜腿。
    VFrame,
    /// 带上下横系梁的双柱。
    Trestle,
}
/// 桥梁上部装配。
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "snake_case")]
pub enum BridgeType {
    /// 三道工字梁。
    #[default]
    Girder,
    /// 双室箱梁。
    BoxGirder,
    /// 下承式拱桥。
    ThroughArch,
    /// 双侧桁架。
    Truss,
}
/// 工程参数化几何输入。Y 为高度，Z 为纵向，原点在横断面中心地坪或承台顶。
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(tag = "family", rename_all = "snake_case", deny_unknown_fields)]
pub enum CivilDesign {
    /// 铁路双线圆端形实体墩。
    Railway(super::RailwayPier),
    /// 直墙半圆拱洞口。
    Portal {
        /// 洞门形式。
        #[serde(default)]
        portal_type: PortalType,
        /// 单孔净宽 5–14 m。
        clear_width_m: f32,
        /// 墙高 2–6 m。
        wall_height_m: f32,
        /// 衬砌厚度 0.25–0.85 m。
        lining_m: f32,
        /// 洞身长度 3–12 m。
        length_m: f32,
        /// 端环加厚 0.2–0.7 m。
        collar_m: f32,
        /// 肩圆半径与半净宽之比，三心拱可取 0.35–0.80。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        shoulder_ratio: Option<f32>,
        /// 斜切面纵向退距与高度之比，0.15–0.85。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cut_slope: Option<f32>,
    },
    /// 单墩或重复布置的多跨桥。未传上部结构时生成单墩。
    Bridge {
        /// 下部形式。
        #[serde(default)]
        pier_type: PierType,
        /// 支座外轴距 3–7 m。
        column_spacing_m: f32,
        /// 承台顶面至盖梁底高度 3–10 m。
        height_m: f32,
        /// 杆件名义宽度 0.7–1.5 m。
        shaft_m: f32,
        /// 独柱圆端截面的中间矩形长度 0.5–1.8 m。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        shaft_flat_m: Option<f32>,
        /// 独柱内凹段在每侧的展开量 0.35–1.20 m。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        flare_m: Option<f32>,
        /// 最外侧支点至盖梁端 1.4–3 m。
        overhang_m: f32,
        /// 盖梁高度 0.7–1.6 m。
        cap_depth_m: f32,
        /// 多跨桥的上部结构与布置。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        deck: Option<Deck>,
    },
}
/// 等跨上部结构，最多 3 跨，控制最大实体与曲边数。
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deck {
    /// 梁型。
    #[serde(default)]
    pub bridge_type: BridgeType,
    /// 跨数 1–3。
    pub span_count: usize,
    /// 跨径 8–22 m。
    pub span_m: f32,
    /// 拱矢跨比或桁架高跨比 0.16–0.35，无量纲。其余梁型不接受该字段。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rise_ratio: Option<f32>,
}
pub(super) fn dimension(key: &str, x: f32, lo: f32, hi: f32) -> Result<f32, String> {
    if !(lo..=hi).contains(&x) {
        return Err(format!("{key} outside [{lo},{hi}]"));
    }
    Ok(x)
}
impl CivilDesign {
    /// 验证全部输入后生成独立闭合实体。失败时丢弃此次装配，返回失败参数或构件名。
    pub fn build(self) -> Result<super::CivilAssembly, String> {
        match self {
            Self::Railway(design) => design.build(),
            Self::Portal {
                portal_type,
                clear_width_m,
                wall_height_m,
                lining_m,
                length_m,
                collar_m,
                shoulder_ratio,
                cut_slope,
            } => super::portal::portal(
                portal_type,
                clear_width_m,
                wall_height_m,
                lining_m,
                length_m,
                collar_m,
                (shoulder_ratio, cut_slope),
            ),
            Self::Bridge {
                pier_type,
                column_spacing_m,
                height_m,
                shaft_m,
                shaft_flat_m,
                flare_m,
                overhang_m,
                cap_depth_m,
                deck,
            } => super::pier::bridge(
                pier_type,
                column_spacing_m,
                height_m,
                (shaft_m, shaft_flat_m, flare_m),
                overhang_m,
                cap_depth_m,
                deck,
            ),
        }
    }
}
