//! 机构学稳定领域对象。

use alloc::{string::String, vec::Vec};

/// 广义坐标的物理维度。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoordinateKind {
    /// 线位移坐标。
    Linear,
    /// 角位移坐标。
    Angular,
}

/// 机构求解使用的一个广义坐标，内部单位为米、弧度和秒。
#[derive(Debug, Clone, PartialEq)]
pub struct GeneralizedCoordinate {
    /// 坐标稳定标识。
    pub id: String,
    /// 坐标的物理维度。
    pub kind: CoordinateKind,
    /// 当前位移或转角。
    pub position: f64,
    /// 当前线速度或角速度。
    pub velocity: f64,
    /// 当前线加速度或角加速度。
    pub acceleration: f64,
    /// 线性坐标为等效质量，角坐标为等效转动惯量，必须为正。
    pub effective_mass: f64,
}

/// 一个右手刚体位姿，四元数顺序为 `[x,y,z,w]`。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RigidPose {
    /// 世界坐标系中的平移。
    pub translation: [f64; 3],
    /// 世界坐标系中的单位旋转四元数。
    pub rotation: [f64; 4],
}

impl Default for RigidPose { fn default()->Self{Self{translation:[0.0;3],rotation:[0.0,0.0,0.0,1.0]}} }

/// 机构组件的当前位姿与接地状态。
#[derive(Debug, Clone, PartialEq)]
pub struct ComponentPose {
    /// 组件稳定标识。
    pub component_id: String,
    /// 组件当前刚体位姿。
    pub pose: RigidPose,
    /// 组件是否固定在世界坐标系。
    pub fixed: bool,
}

/// 组件局部坐标系中的刚体质量属性，采用 SI 单位。
#[derive(Debug, Clone, PartialEq)]
pub struct ComponentMassProperties {
    /// 组件稳定标识。
    pub component_id: String,
    /// 质量，单位千克。
    pub mass: f64,
    /// 局部坐标系中的质心，单位米。
    pub center_of_mass: [f64; 3],
    /// 质心处局部惯量张量，行主序，单位千克平方米。
    pub inertia_about_center_of_mass: [f64; 9],
}

/// 关节一侧的稳定局部坐标架引用和已解析数值基准。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JointFrame {
    #[doc = "坐标架所属组件的稳定标识。"] pub component_id: String,
    #[doc = "被引用几何或基准的稳定路径。"] pub reference: String,
    #[doc = "定点缩放后的局部原点。"] pub origin: [i64; 3],
    #[doc = "定点缩放后的局部 X 轴。"] pub x_axis: [i64; 3],
    #[doc = "定点缩放后的局部 Z 轴。"] pub z_axis: [i64; 3],
    #[doc = "定点坐标使用的正比例因子。"] pub scale: i64,
}

/// 运动副及其暴露的广义坐标。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JointKind {
    /// 不暴露自由度的固定副。
    Fixed,
    /// 单转角旋转副。
    Revolute { #[doc = "转角坐标标识。"] angle: String },
    /// 单位移移动副。
    Prismatic { #[doc = "位移坐标标识。"] displacement: String },
    /// 同轴转动和平移的圆柱副。
    Cylindrical {
        #[doc = "转角坐标标识。"] angle: String,
        #[doc = "轴向位移坐标标识。"] displacement: String,
    },
    /// 平面内两平移一转动的平面副。
    Planar {
        #[doc = "局部 X 向位移坐标标识。"] x: String,
        #[doc = "局部 Y 向位移坐标标识。"] y: String,
        #[doc = "平面法向转角坐标标识。"] angle: String,
    },
    /// 三转角球面副。
    Spherical {
        #[doc = "第一转角坐标标识。"] rx: String,
        #[doc = "第二转角坐标标识。"] ry: String,
        #[doc = "第三转角坐标标识。"] rz: String,
    },
    /// 两转角万向副。
    Universal {
        #[doc = "输入轴转角坐标标识。"] input_angle: String,
        #[doc = "输出轴转角坐标标识。"] output_angle: String,
    },
    /// 转角与轴向位移耦合的螺旋副。
    Helical {
        #[doc = "转角坐标标识。"] angle: String,
        #[doc = "轴向位移坐标标识。"] displacement: String,
    },
}

/// 两个组件之间的运动副。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Joint {
    /// 运动副稳定标识。
    pub id: String,
    /// 用户可编辑名称。
    pub name: String,
    /// 父侧局部坐标架。
    pub parent: JointFrame,
    /// 子侧局部坐标架。
    pub child: JointFrame,
    /// 运动副语义。
    pub kind: JointKind,
    /// 是否参与机构求解。
    pub enabled: bool,
}

/// 齿轮啮合方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GearMesh {
    /// 两个外齿轮反向转动。
    External,
    /// 内齿轮与外齿轮同向转动。
    Internal,
}

/// 凸轮位移轮廓采样点。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProfilePoint {
    /// 凸轮转角。
    pub angle: f64,
    /// 对应的从动件位移。
    pub displacement: f64,
}

/// 凸轮解析或离散位移轮廓。
#[derive(Debug, Clone, PartialEq)]
pub enum CamProfile {
    /// 采用简谐规律的解析轮廓。
    Harmonic {
        #[doc = "基圆对应的初始位移。"] base: f64,
        #[doc = "总升程。"] lift: f64,
        #[doc = "升程开始角。"] start_angle: f64,
        #[doc = "完成升程的转角范围。"] sweep_angle: f64,
    },
    /// 按转角排序的离散轮廓。
    Table {
        #[doc = "轮廓采样点。"] samples: Vec<ProfilePoint>,
        #[doc = "是否按首尾角度周期重复。"] periodic: bool,
    },
}

/// 广义坐标间的原生传动关系。
#[derive(Debug, Clone, PartialEq)]
pub enum TransmissionKind {
    /// 两个转角坐标之间的齿轮传动。
    Gear {
        #[doc = "主动齿轮转角坐标。"] input_angle: String,
        #[doc = "从动齿轮转角坐标。"] output_angle: String,
        #[doc = "主动齿轮齿数。"] input_teeth: u32,
        #[doc = "从动齿轮齿数。"] output_teeth: u32,
        #[doc = "内啮合或外啮合方式。"] mesh: GearMesh,
        #[doc = "零位相位偏移。"] phase: f64,
        #[doc = "允许的角向回程间隙。"] backlash: f64,
    },
    /// 转角与线位移之间的齿条齿轮传动。
    RackPinion {
        #[doc = "小齿轮转角坐标。"] angle: String,
        #[doc = "齿条位移坐标。"] displacement: String,
        #[doc = "小齿轮节圆半径。"] pitch_radius: f64,
        #[doc = "位移方向符号。"] direction: f64,
        #[doc = "零位位移偏移。"] offset: f64,
        #[doc = "允许的线向回程间隙。"] backlash: f64,
    },
    /// 转角与线位移之间的丝杠传动。
    Screw {
        #[doc = "丝杠转角坐标。"] angle: String,
        #[doc = "螺母位移坐标。"] displacement: String,
        #[doc = "每转轴向导程。"] lead: f64,
        #[doc = "是否为右旋丝杠。"] right_handed: bool,
        #[doc = "零位位移偏移。"] offset: f64,
        #[doc = "允许的线向回程间隙。"] backlash: f64,
    },
    /// 两个带轮之间的皮带传动。
    Belt {
        #[doc = "主动轮转角坐标。"] driver_angle: String,
        #[doc = "从动轮转角坐标。"] driven_angle: String,
        #[doc = "主动轮工作半径。"] driver_radius: f64,
        #[doc = "从动轮工作半径。"] driven_radius: f64,
        #[doc = "是否采用交叉皮带。"] crossed: bool,
        #[doc = "零位相位偏移。"] phase: f64,
        #[doc = "两轮中心距。"] center_distance: f64,
        #[doc = "皮带名义长度。"] nominal_length: f64,
        #[doc = "预紧量。"] preload: f64,
        #[doc = "介于零和一之间的滑移率。"] slip_ratio: f64,
    },
    /// 两个链轮之间的链条传动。
    Chain {
        #[doc = "主动链轮转角坐标。"] driver_angle: String,
        #[doc = "从动链轮转角坐标。"] driven_angle: String,
        #[doc = "主动链轮齿数。"] driver_teeth: u32,
        #[doc = "从动链轮齿数。"] driven_teeth: u32,
        #[doc = "是否反向传动。"] reverse: bool,
        #[doc = "零位相位偏移。"] phase: f64,
        #[doc = "链条节距。"] pitch: f64,
        #[doc = "可选链节总数。"] link_count: Option<u32>,
        #[doc = "允许的松边间隙。"] slack: f64,
    },
    /// 两轴交角固定的万向节传动。
    Universal {
        #[doc = "输入轴转角坐标。"] input_angle: String,
        #[doc = "输出轴转角坐标。"] output_angle: String,
        #[doc = "两轴夹角。"] shaft_angle: f64,
        #[doc = "零位相位偏移。"] phase: f64,
    },
    /// 太阳轮、齿圈和行星架之间的行星传动。
    Planetary {
        #[doc = "太阳轮转角坐标。"] sun_angle: String,
        #[doc = "齿圈转角坐标。"] ring_angle: String,
        #[doc = "行星架转角坐标。"] carrier_angle: String,
        #[doc = "太阳轮齿数。"] sun_teeth: u32,
        #[doc = "齿圈齿数。"] ring_teeth: u32,
        #[doc = "零位相位偏移。"] phase: f64,
    },
    /// 开放式差速器：两侧输出平均角等于输入角乘主减速比并叠加相位。
    Differential {
        #[doc = "输入转角坐标。"] input_angle: String,
        #[doc = "左侧输出转角坐标。"] left_output_angle: String,
        #[doc = "右侧输出转角坐标。"] right_output_angle: String,
        #[doc = "主减速传动比。"] final_drive_ratio: f64,
        #[doc = "零位相位偏移。"] phase: f64,
    },
    /// 两个线性广义坐标之间的比例耦合。
    LinearCoupler {
        #[doc = "输入位移坐标。"] input: String,
        #[doc = "输出位移坐标。"] output: String,
        #[doc = "输出相对输入的比例。"] ratio: f64,
        #[doc = "输出零位偏移。"] offset: f64,
    },
    /// 凸轮转角与从动件位移之间的轮廓耦合。
    CamFollower {
        #[doc = "凸轮转角坐标。"] cam_angle: String,
        #[doc = "从动件位移坐标。"] follower: String,
        #[doc = "凸轮位移轮廓。"] profile: CamProfile,
        #[doc = "从动件零位偏移。"] offset: f64,
    },
}

/// 一个可启用、可诊断的传动约束。
#[derive(Debug, Clone, PartialEq)]
pub struct Transmission {
    #[doc = "传动稳定标识。"] pub id: String,
    #[doc = "用户可编辑名称。"] pub name: String,
    #[doc = "是否参与机构求解。"] pub enabled: bool,
    #[doc = "传动关系语义。"] pub kind: TransmissionKind,
}

/// 表格驱动在定义域外的行为。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableExtrapolation {
    /// 保持首尾端点值。
    Hold,
    /// 按端点区间斜率线性外推。
    Linear,
    /// 按表格时间跨度周期重复。
    Repeat,
}

/// 表格时律在相邻采样点之间的插值方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableInterpolation {
    /// 保持左侧采样值。
    Step,
    /// 线性插值。
    Linear,
    /// 使用采样切线的三次 Hermite 插值。
    CubicHermite,
}

/// 时间和值组成的驱动采样点。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeSample {
    #[doc = "样本时间。"] pub time: f64,
    #[doc = "样本位置值。"] pub value: f64,
    #[doc = "从左侧进入样本的切线。"] pub in_tangent: f64,
    #[doc = "从样本向右离开的切线。"] pub out_tangent: f64,
}

/// 广义坐标驱动时律。冲量不属于时律，必须使用 `DynamicLoad`。
#[derive(Debug, Clone, PartialEq)]
pub enum MotionLaw {
    /// 恒定位置。
    Position { #[doc = "目标位置。"] value: f64 },
    /// 指定起始时刻后的恒定速度运动。
    ConstantVelocity {
        #[doc = "起始位置。"] initial: f64,
        #[doc = "恒定速度。"] velocity: f64,
        #[doc = "运动开始时间。"] start_time: f64,
    },
    /// 指定起始时刻后的恒定加速度运动。
    ConstantAcceleration {
        #[doc = "起始位置。"] initial: f64,
        #[doc = "起始速度。"] initial_velocity: f64,
        #[doc = "恒定加速度。"] acceleration: f64,
        #[doc = "运动开始时间。"] start_time: f64,
    },
    /// 加速、匀速和减速三段式运动。
    Trapezoidal {
        #[doc = "起始位置。"] start: f64,
        #[doc = "总位移。"] distance: f64,
        #[doc = "运动开始时间。"] start_time: f64,
        #[doc = "加速段时长。"] acceleration_time: f64,
        #[doc = "匀速段时长。"] cruise_time: f64,
        #[doc = "减速段时长。"] deceleration_time: f64,
    },
    /// 起止速度和加速度均为零的五次 S 曲线。
    QuinticSCurve {
        #[doc = "起始位置。"] start: f64,
        #[doc = "总位移。"] distance: f64,
        #[doc = "运动开始时间。"] start_time: f64,
        #[doc = "运动总时长。"] duration: f64,
    },
    /// 简谐运动。
    Harmonic {
        #[doc = "中心位置偏移。"] offset: f64,
        #[doc = "振幅。"] amplitude: f64,
        #[doc = "角频率。"] angular_frequency: f64,
        #[doc = "初始相位。"] phase: f64,
    },
    /// 离散时间表驱动。
    Table {
        #[doc = "按时间严格递增的采样点。"] samples: Vec<TimeSample>,
        #[doc = "定义域外行为。"] extrapolation: TableExtrapolation,
        #[doc = "相邻样本间插值方式。"] interpolation: TableInterpolation,
    },
    /// 在事件时刻发生值跳变的阶跃。
    Step {
        #[doc = "事件前位置。"] before: f64,
        #[doc = "事件后位置。"] after: f64,
        #[doc = "阶跃发生时间。"] event_time: f64,
    },
    /// 在有限时间窗内叠加幅值的矩形脉冲。
    Pulse {
        #[doc = "脉冲外基准值。"] base: f64,
        #[doc = "脉冲幅值。"] amplitude: f64,
        #[doc = "脉冲开始时间。"] start_time: f64,
        #[doc = "脉冲持续时间。"] duration: f64,
    },
}

/// 一个坐标的主动驱动。
#[derive(Debug, Clone, PartialEq)]
pub struct Driver {
    #[doc = "驱动稳定标识。"] pub id: String,
    #[doc = "被驱动的广义坐标标识。"] pub coordinate_id: String,
    #[doc = "是否参与求解。"] pub enabled: bool,
    #[doc = "驱动时律。"] pub law: MotionLaw,
}

/// 接触、限位和离散结合关系。
#[derive(Debug, Clone, PartialEq)]
pub enum ContactKind {
    /// 广义坐标双边范围限位。
    JointLimit {
        #[doc = "被限位的坐标标识。"] coordinate_id: String,
        #[doc = "最小允许位置。"] minimum: f64,
        #[doc = "最大允许位置。"] maximum: f64,
        #[doc = "碰撞恢复系数。"] restitution: f64,
    },
    /// 只限制一个方向运动的单边挡块。
    UnilateralStop {
        #[doc = "被限制的坐标标识。"] coordinate_id: String,
        #[doc = "最小允许间隙。"] minimum_gap: f64,
    },
    /// 两个坐标之间的回程间隙。
    Backlash {
        #[doc = "第一坐标标识。"] first: String,
        #[doc = "第二坐标标识。"] second: String,
        #[doc = "允许的间隙宽度。"] clearance: f64,
    },
    /// 可接合或分离的离合器。
    Clutch {
        #[doc = "输入坐标标识。"] input: String,
        #[doc = "输出坐标标识。"] output: String,
        #[doc = "接合时的传动比。"] ratio: f64,
        #[doc = "当前是否接合。"] engaged: bool,
    },
    /// 接合时把一个广义坐标锁止在给定位置。
    Brake {
        #[doc = "被锁止的坐标标识。"] coordinate_id: String,
        #[doc = "接合时的锁止位置。"] lock_position: f64,
        #[doc = "当前是否接合。"] engaged: bool,
    },
    /// 作用于一个广义坐标的库仑摩擦。
    CoulombFriction {
        #[doc = "受摩擦作用的坐标标识。"] coordinate_id: String,
        #[doc = "静摩擦系数。"] static_coefficient: f64,
        #[doc = "动摩擦系数。"] dynamic_coefficient: f64,
    },
}

/// 一个可按活动集激活的接触条件。
#[derive(Debug, Clone, PartialEq)]
pub struct ContactCondition {
    #[doc = "接触条件稳定标识。"] pub id: String,
    #[doc = "是否参与求解。"] pub enabled: bool,
    #[doc = "接触或离散结合语义。"] pub kind: ContactKind,
}

/// 动力学载荷。运动学求解只保留并报告这些对象，不消费其数值。
#[derive(Debug, Clone, PartialEq)]
pub enum DynamicLoad {
    /// 恒定广义力或转矩。
    GeneralizedForce {
        #[doc = "载荷稳定标识。"] id: String,
        #[doc = "受载广义坐标标识。"] coordinate_id: String,
        #[doc = "恒定载荷值。"] value: f64,
    },
    /// 由统一时律驱动并带可选饱和限制的广义力或转矩执行器。
    GeneralizedEffort {
        #[doc = "执行器稳定标识。"] id: String,
        #[doc = "受载广义坐标标识。"] coordinate_id: String,
        #[doc = "输出值时律。"] law: MotionLaw,
        #[doc = "可选最小输出。"] minimum: Option<f64>,
        #[doc = "可选最大输出。"] maximum: Option<f64>,
    },
    /// 目标时律驱动的闭环广义坐标伺服器。
    GeneralizedServo {
        #[doc = "伺服器稳定标识。"] id: String,
        #[doc = "受控广义坐标标识。"] coordinate_id: String,
        #[doc = "目标运动时律。"] target: MotionLaw,
        #[doc = "位置误差比例增益。"] proportional_gain: f64,
        #[doc = "速度误差微分增益。"] derivative_gain: f64,
        #[doc = "目标加速度前馈增益。"] acceleration_feedforward_gain: f64,
        #[doc = "可选最小输出。"] minimum: Option<f64>,
        #[doc = "可选最大输出。"] maximum: Option<f64>,
    },
    /// 施加于单个广义坐标的瞬时冲量。
    GeneralizedImpulse {
        #[doc = "冲量稳定标识。"] id: String,
        #[doc = "受载广义坐标标识。"] coordinate_id: String,
        #[doc = "冲量值。"] impulse: f64,
        #[doc = "冲量发生时间。"] event_time: f64,
    },
    /// 单自由度弹簧阻尼器。
    SpringDamper {
        #[doc = "载荷稳定标识。"] id: String,
        #[doc = "受载广义坐标标识。"] coordinate_id: String,
        #[doc = "弹簧平衡位置。"] rest: f64,
        #[doc = "刚度。"] stiffness: f64,
        #[doc = "阻尼系数。"] damping: f64,
    },
    /// 施加于组件指定点的世界坐标系力。
    BodyForce {
        #[doc = "载荷稳定标识。"] id: String,
        #[doc = "受载组件标识。"] component_id: String,
        #[doc = "世界坐标系力向量。"] force: [f64; 3],
        #[doc = "世界坐标系作用点。"] point: [f64; 3],
    },
    /// 施加于组件的世界坐标系自由力矩。
    BodyTorque {
        #[doc = "载荷稳定标识。"] id: String,
        #[doc = "受载组件标识。"] component_id: String,
        #[doc = "世界坐标系力矩向量。"] torque: [f64; 3],
    },
    /// 世界坐标系中的组合空间扳手，`amplitude` 作为统一标量幅值时律。
    BodyWrench {
        #[doc = "载荷稳定标识。"] id: String,
        #[doc = "受载组件标识。"] component_id: String,
        #[doc = "单位幅值下的力向量。"] force: [f64; 3],
        #[doc = "单位幅值下的自由力矩向量。"] torque: [f64; 3],
        #[doc = "世界坐标系作用点。"] point: [f64; 3],
        #[doc = "扳手标量幅值时律。"] amplitude: MotionLaw,
    },
    /// 作用于全部有质量组件的重力场。
    Gravity {
        #[doc = "载荷稳定标识。"] id: String,
        #[doc = "世界坐标系重力加速度。"] acceleration: [f64; 3],
    },
    /// 施加于组件指定点的线冲量。
    Impulse {
        #[doc = "冲量稳定标识。"] id: String,
        #[doc = "受载组件标识。"] component_id: String,
        #[doc = "世界坐标系冲量向量。"] impulse: [f64; 3],
        #[doc = "世界坐标系作用点。"] point: [f64; 3],
        #[doc = "冲量发生时间。"] event_time: f64,
    },
    /// 施加于组件的角冲量。
    AngularImpulse {
        #[doc = "冲量稳定标识。"] id: String,
        #[doc = "受载组件标识。"] component_id: String,
        #[doc = "世界坐标系角冲量向量。"] impulse: [f64; 3],
        #[doc = "冲量发生时间。"] event_time: f64,
    },
}

/// 一个装配机构的独立求解域。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MechanismSystem {
    /// 机构组件当前位姿。
    pub component_poses: Vec<ComponentPose>,
    /// 组件刚体质量属性。
    pub component_mass_properties: Vec<ComponentMassProperties>,
    /// 机构广义坐标。
    pub coordinates: Vec<GeneralizedCoordinate>,
    /// 组件间运动副。
    pub joints: Vec<Joint>,
    /// 广义坐标间传动关系。
    pub transmissions: Vec<Transmission>,
    /// 主动运动驱动。
    pub drivers: Vec<Driver>,
    /// 接触、限位和离散结合条件。
    pub contacts: Vec<ContactCondition>,
    /// 动力学载荷。
    pub loads: Vec<DynamicLoad>,
}
