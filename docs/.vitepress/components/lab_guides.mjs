import {curveGuides,curveFacts} from './curve_guides.mjs';
import {robotGuide,robotFacts} from './robot_guide.mjs';
// 只解释原算法合同；图形、残差和结果均从原回执读取。
import {constraintObservations} from './constraint_guides.mjs';
const guide = (question, observe, experiment) => ({ question, observe, experiment });
const specific = {
  'robot-position-ik':robotGuide,
  ...curveGuides,
  'curve-differentiation':guide('沿曲线移动时，方向和方向变化怎样计算？ / Curve derivatives',
    '灰线是原曲线，橙箭头是一阶导，紫箭头是二阶导；二者均为实际AD返回值乘箭头倍率，并非单位向量。下方同时显示原Curve解析Jet与AD之差。',
    '拖动参数位置，改曲线族、尺寸或有理权重。B样条使用原生域[2,5]。显式圆弧端点有保真平台，平台点的AD与内侧Jet可不同；接缝不提供可微证书。'),
  'constraint-curve-length':guide('求解器说成功，真实端点距离也正确吗？ / Verify the solved geometry',
    '灰线为初始几何，绿线为实际解。目标长度和端点距离分别显示；端点距离独立读取最终作者坐标，不复用弧长积分或收敛标志。',
    '修改初始/目标长度；勾选固定来源测试已正确的1米线段。固定长度不等于目标时应明确不收敛。CAD作者仍为f32，内部AD为f64。'),
  'topo-manifold-check':guide('两张面碰在一点，为什么不一定是流形？ / Vertex and edge manifoldness',
    '蓝绿边是原面，红色标记来自Topo真实拒绝。夹点只有原V0一个身份；勾选拆开夹点后，坐标仍重合但身份分成V0/V5。这里只检查所选壳的边use与顶点邻域；开放或多分量可以通过，不代表几何嵌入合法。',
    '先切夹点并切换独立身份，再看孔边被三面使用及坏引用。高度改变空间形状；翻面不会改变流形性。可展开JSON编辑原顶点、边start/end及面outer/holes（均为原边ID）。'),
  'topo-winding-check':guide('共边方向相同，为什么两个面不一致？ / Provided face winding',
    '蓝绿线段是原面，F编号后的n表示原环正法向，标记从真实材料面片起始；同向共边由Owner标红。孔环密集时只标外部顶点编号，全部原身份保留在JSON。反转第二面只改变原环次序。通过不代表实体外向、闭合、无自交或空腔包含。',
    '切换反转第二面，观察法向和真实通过/拒绝。孔壁预设可检查外环之外的共享边。尺寸、高度和种子均可改；原始索引与拒绝原因在回执内。'),
  'mesh-surface-properties':guide('凹口或偏心孔怎样改变面积与质心？ / Area and weighted centroid',
    '蓝边是材料轮廓，绿色十字是原Mesh核返回的面积质心；不是所有顶点的平均。直接修改宽高和切除比例，观察质心移动。',
    '六个情形各有独立页面。倾斜仍使用同一三维面积；可展开输入JSON改原顶点/三角索引，高级取消和坏索引保留拒绝。'),
  'mesh-mass-properties':guide('空腔怎样改变体积、质心和惯性？ / Volume and full inertia',
    '绿色十字是体积质心。切换偏心空腔并改变其位置，看质心偏向材料更多的一侧；回执提供完整3×3惯性张量。反向边界的有向体积变负，正体积和质量属性保持。',
    '修改三方向尺寸，或选择四面体作解析对照。开放边界和容量不足明确拒绝；任意作者网格须满足闭合、无自交和正确空腔嵌套前提。单位密度惯性为m⁵，不是已乘实际密度的kg·m²。'),

  'sampled-integral':guide('样本怎样变成积分估计？ / Integral from supplied samples',
    '灰线是函数参考，蓝点和竖线显示真实样本高度，绿线是原积分返回值除区间宽度后的平均高度。直接比较原核估计与解析值；改变点数、函数或区间方向。Sobol数字移位是确定性输入，不是独立随机数或误差证书。',
    '样本预设各有独立页面；自定样本在输入JSON中编辑[u,v]数组，积分只使用u。高级预算和取消会明确拒绝，不给成功值；零域不求值。'),
  'pi-estimate':guide('圆内样本比例怎样估计π？ / Sampling the unit disk',
    '灰色单位圆是参考，蓝点在圆内，橙点在圆外；原Stats返回4倍圆内比例。调整点数与数字移位观察结果变化；点更密不保证每次误差都更小。',
    '自定点保留原坐标，可在输入JSON中编辑。预算、空集、越界与取消分别显示原拒绝；浮点边界分类不是精确谓词，确定性点没有随机置信区间。'),
  'integration':guide('同一函数与分区，三种固定规则为什么有不同误差？ / Fixed quadrature',
    '曲线为同一原函数，填充只表示已成功的梯形近似；数值均来自Calculus原核。切到x⁸看五点Gauss的阶数优势，调等分数比较误差。解析值是参考，不是固定规则给出的误差证书。',
    '可改区间方向、等分数和每规则预算。零域不求值；零分区或奇数Simpson明确拒绝，其他合法规则仍返回自己的结果。高级预算恢复后重新计算；绘图采样单列，不伪装成操作求值次数。'),
  'polyline-turns':guide('转弯越急，顶点位移为什么变化？ / Turn-weighted displacement',
    '灰线是原折线，蓝线是Curve输出，橙线连接同序顶点。转角权重无量纲，不是连续曲率；开放端点使用单侧切向，首点重复才闭合。这里不修复自交或重建材料域。',
    '调整距离和转角权重，展开编辑XYZ或参考方向。比较开线、显式闭环、三维投影和自返尖点；输出预算恢复后应重新成功。'),
  'mesh-displacement':guide('凹面为何不能只取前三点法向？立方体变形为何不是壳偏移？ / Vertex deformation',
    '灰色是真实源面轮廓，蓝色是同序顶点变形，橙线为顶点位移。面填充调用Mesh三角化，但不显示渲染对角线。凹面用完整绕序；立方体沿顶点平均法向移动d，支撑面只移动d/√3。',
    '调整位移距离，展开编辑原顶点及面索引。比较凹面、立方体和孤立点；反向面相消、索引99或预算不足明确拒绝，修正后可恢复。不是布尔重建或等距实体壳。'),
  'sample-displacement':guide('逐点移动网格样本，为什么不能静默丢掉一列？ / Displace sample rows',
    '灰线是原采样行，蓝线是Surface核输出，橙线连接原点与对应结果。行可不等长或为空，但同一行的位移数必须匹配；这里只移动采样点，不承诺生成等距曲面或合法实体。',
    '调位移倍率、展开编辑原点和位移向量。比较空行、点数不匹配和预算不足；预算改回4096即可恢复，不用部分输出冒充成功。'),
  'curve-offset-planar':guide('曲线如何按左法向偏移，并在预算耗尽时停止？ / Planar sampled offset',
    '灰线是原曲线，蓝线为原核偏移，橙线/标注是三个实际样点的偏移向量和有向距离。符号沿normal×tangent，不是一律向外；这里不修复自交或生成净材料。',
    '调距离、控制点、策略和累计预算。固定点数无误差估计，自适应只核四分样点；大参数不可细分会拒绝。'),
  'curve-offset-spatial':guide('空间曲线如何按参考方向在切向正交平面中的投影偏移？ / Spatial offset',
    '完整三维计算，不投影到XY猜自交。参考与切向平行且距离非零时法向未定义，明确拒绝。',
    '编辑三维控制点和参考方向，旋转比较。将平行拒绝情形距离调到0，可保留原点；参考法不是Frenet标架。'),
  'curve-offset-variable':guide('偏移距离跨越零时，结果如何变化？ / Variable-distance offset',
    '每个原生参数处的距离由原Rust回调计算。蓝线读原核结果；前端不重写偏移算法。',
    '调距离基值、域内变化、弦差和最大深度；比较正负距离和深度耗尽，样点估计不是全区间证明。'),
  'polyline-fillet':guide('怎样用真实切圆替代折线尖角，并限制整个输出的点数？ / Rounded polyline',
    '灰线是原点片，蓝线完全来自Curve原恒半径圆角。首尾端点保留，不补闭环或消解自交；空间折线也可比较。',
    '调点坐标、半径、弦高和总点预算。预算不足或相邻圆角重叠会明确拒绝并保留原折线，不能将空输出当作成功。'),
  'boolean-housing':guide('已经有内腔和多方向圆孔的壳体，还能继续求交、切除和合并吗？ / Boolean on a compound solid',
    '灰色是真实材料，蓝线是原生边，橙色是刀具。先看加工步骤，再看复合体最终运算；圆孔接缝默认隐藏。回执保留每步来源、面/孔和体积。',
    '修改壁厚、半径、行列、整体尺度和最后操作；改变真实输入而非镜头。长度m，体积m³；f32几何/f64积分，不能把微小积分差当作精确算术。'),
  'boolean-copy-array':guide('一个刀具复制多份，能否真正加工出闭合多孔实体？ / Copied cutter array',
    '蓝线是底板，橙线是同一原型的刚体几何复制。每一步都执行原CAD差集；圆孔内壁是一张周期曲面，侧栏记录孔环、来源和真实体积。',
    '调行列、孔半径比例、间距与板厚，切换加工步骤；比较解析体积与边界积分误差。可停止重算，原型定义实例化属于App作者层，不由此例冒充。'),
  'boolean-precision':guide('作者写入的微小间隙，是否还存在于实际存储的模型里？ / Stored precision',
    '蓝线和橙线是两份真实方盒。直接比较作者间隙、原f32顶点的实际间隙与布尔结果；整体移到大原点可能丢失小特征。',
    '调正负间隙、整体原点和几何容差，尝试并/交/差/异或；空交集是合法结果。f64边界积分不能恢复输入存储时丢失的精度。'),
  'radical-inverse':guide('整数的数字反过来，怎样填入单位区间？ / Radical inverse',
    '蓝点是原Stats数字反转器的f64值，n标签是来源序号。基数2采用原生位反转；其它基数按整数数字反转后缩放，不在页面实现算法。',
    '比较基数2和3，修改起始序号及点数；0/1基数明确拒绝，超过32位序号不回绕。种子只生成调试输入，不是随机扰乱。'),
  'halton-2d':guide('互质基数2/3如何铺开二维样本？ / Halton 2D',
    '原Stats分别对同一来源序号计算基数2和3的数字反转，蓝点直接位于无量纲单位正方形。含第0点，但不是Sobol数字网。',
    '增加点数、改变来源片段；不要把任意片段当作独立随机样本或幂次网格平衡。越界片段明确拒绝。'),
  'halton-3d':guide('三维样本怎样覆盖单位立方体？ / Halton 3D',
    '灰线是单位立方体参考框，蓝点来自同一序号的基数2/3/5数字反转。三维结果直接使用原XYZ<f64>。',
    '改变点数和起始序号，旋转视角观察分布；固定种子可重放输入，输出没有Owen扰乱或随机性保证。'),
  'hammersley-2d':guide('为什么总点数变化会改变已有点的位置？ / Hammersley set',
    '横坐标index/N，纵坐标原基数2数字反转；N属于有限点集的定义。显示数量可以小于点集总数，但不能读取点集之外的来源。',
    '比较完整128点与256点集的前128点，再修改N；它不是能任意延长并保持旧坐标的Halton前缀。零总数明确拒绝。'),
  'hammersley-hemisphere':guide('如何把同一Hammersley点集铺到单位半球？ / Solid-angle sampling',
    '蓝点是原Stats返回的+Z单位方向，灰圈只标半球边界；按立体角均匀，不是余弦加权。没有在Three.js里重新计算方向。',
    '增加显示点数、修改总数或起始序号，再旋转视角；原始回执保留全部单位方向，超出有限点集明确拒绝。'),
  'registration-icp':guide('两个点云能否真正对齐？ / Point-to-point ICP',
    '蓝点是目标；求解前红点与求解后绿点都来自原始点云。点集不连成折线。原Algo通过复用空间索引、对应过滤和SVD更新真实刚体，停止状态、覆盖点数和RMS共同显示。',
    '改偏移、旋转、扰动和门限，再切换前后步骤。门限为0或初值很远时可能明确拒绝；只允许一次更新不等于收敛。已知采样ID误差是独立诊断，不是原核最近邻ID。'),
  'registration-ndt':guide('统计分布能否引导点云配准？ / Normal distributions transform',
    '蓝目标先构建高斯体素模型；红来源到绿候选由原Optim LM实际求解。每点保留在代价内，未覆盖点不会被悄悄丢弃。响应越大越好，驻点不是全局正确姿态认证。',
    '调整体素边长、来源旋转与扰动，看得分和采样ID误差变化；体素过细会没有足够统计点。比较远初值拒绝和单次预算；27邻格集合切换处目标分段光滑。'),
  'odometry-rigid':guide('前进再转弯，下一步沿哪个方向？ / Body-local odometry',
    '蓝线连接真实累计位置，绿短线是每步机体朝向。平移增量先按当前姿态旋转，再复合本次旋转，绝不是把所有位移都加到世界X。',
    '把每步转角从0调到π/2附近，比较直线与闭合转弯；改变步长和次数，原回执保留每步位置与最终矩阵。'),
  'gjk-spheres':guide('两个球体是接近、分离还是尚未判定？ / GJK spheres',
    '蓝球固定，红球移动；圆线只是球面大圆，不是GJK输入网格。status明确区分separated、within_tolerance和unresolved，解析球距只作独立核对。',
    '移动X/Y/Z或修改球半径；把查询预算设为0或1，观察未决不能当作不相交。接近容差不等于穿透深度。'),
  'gjk-boxes':guide('面、边、角接触和扁平盒怎样区分？ / GJK boxes',
    '蓝盒固定，红盒移动，显示十二条真实棱线；平面退化合法。回执保留原盒范围、解析间隙、次数与未决原因。',
    '分别打开面接触、边接触、角接触和扁平盒，再修改三轴偏移、尺寸和厚度比例。预算不足不会显示为分离。'),
  'topo-delete-leaf':guide('悬枝删除是否真的移除了点和边？ / Leaf removal',
    '蓝色是操作前，绿色是操作后；红点与V编号来自原顶点表。切换步骤观察悬枝消失，原回执包含完整旧新索引映射。',
    '调整宽高或按种子生成；max_entries不足时明确拒绝，原模型不变。派生环图编辑不是精确CAD曲面证书。'),
  'topo-join-faces':guide('删除共边后是否真正成为一个面？ / Join faces',
    '前后步骤显示两个面与共边变成一个面；开启内孔后，面填充仍绕开原孔。填充调用原Mesh三角化，棱线来自真实Topo边。',
    '调整宽高与内孔，对照faces、邻接和映射。此操作只证拓扑，不自动授予任意曲面几何合并资格。'),
  'topo-join-edges':guide('两条边如何合成一条，什么时候不能合并？ / Join edges',
    '共线时只移除中点；提高偏离比例后折线被直弦替代，几何确实改变。增加第三条支边会明确拒绝。',
    '比较真实端点、V编号与map；回执rejected不是编辑成功，来源必须保持不变。'),
  'topo-split-edge':guide('拆分共边会不会破坏相邻两个面？ / Split edge',
    '共享边出现真实中点，两个面环按各自方向增加一条边。红点来自新顶点表，不是假叠加图形。',
    '调整宽高或按种子生成，查看created身份与两个面环；max_entries是单快照逻辑记录上限。'),
  'adaptive-integration':guide('预算耗尽为什么不能算积分成功？ / Integration termination',
    '蓝线是exp(x)，绿色标积分域，红点是原核真实求值（最多显示1024点）。查看termination：estimated_converged只有误差估计，不是严格证书；DepthLimit或EvaluationBudget时value为空。',
    '调整epsilon、max_depth和max_evaluations，比较估计收敛与两种终止；原始回执保留失败状态，不用0或旧结果替代。'),
  'sobol-2d':guide('Sobol点怎样均匀覆盖单位正方形？ / Sobol digital net',
    '蓝点来自Stats原核，灰框是无量纲单位域。4×4计数来自Rust；64或256点完整前缀每格相等，63点不承诺平衡。数字移位是整数XOR，不是Owen扰乱。',
    '修改count与两维数字移位，按种子生成并重放；分别打开原点、移位和非2的幂情形。'),
  'interval-midpoint':guide('有限闭区间的中点会跑到区间外吗？ / Finite interval midpoint',
    '蓝线和端点表示原区间，绿点是Scalar原核中点。检查inside和f64位模式；最小正数的单点中点不能变成0，极大值也不应溢出。',
    '分别打开次正规单点、同号极大值和跨符号区间，修改端点或按种子生成同类输入。该数值合同直接支撑参数域索引和几何运算。'),
  'polygon-offset':guide('轮廓外扩、内缩，与线条加宽有什么不同？ / Offset or stroke?',
    '输入步骤蓝线是原材料/路径；结果步骤默认灰色叠加原轮廓，绿外环、红孔及填色是Rust净结果。正偏移外扩并缩孔，负偏移内缩并扩孔；线笔划用正半宽。构造步骤的橙色有向轮廓尚未裁剪，不能当作最后结果。圆连接按m弦高离散，不是解析BRep。',
    '比较孔消失、内缩分裂、外扩合并、自交及空集预设；切换四种连接和三种端帽，修改JSON路径并按种子重放。回执保留生成片到原路径、净边到生成片/原材料的来源链。'),
  'polygon-material':guide('相交、自交与孔怎样变成真正的材料区域？ / From contours to material',
    '输入步骤：蓝A、橙B。结果步骤：绿外环、红孔，填充只覆盖真实材料。点/边接触不造零面积面；空集是正常结果。回执保原边来源/参数、面积和工作数；不是精确曲线BRep布尔。',
    '先比较八种预设，再切换并/交/差/XOR与填充规则；可编辑JSON坐标、孔与多轮廓。生成输入按种子重放，查看输入/结果步骤、复制代码与原始回执。'),
  'constraint-point-on-curve':guide('指定位置的点能否准确落回复杂样条？ / Constrain a point to a spline',
    'point模式固定曲线和参数，只移动点；parameter模式固定曲线和目标点，反求原生参数，实际执行曲线AD。灰色为求解前，绿色为求解后；原始结果可查Jacobian/Hessian来源与降级次数。',
    '选择 bspline-open 检查未夹持端点，bspline-repeated 检查非均匀重复节点，bspline-large 检查64控制点；fraction沿原生域定位，0/1为两端。对比point/parameter与Newton/自动方法，再按种子重放。'),
  'parametric-native':guide('同一条曲线在大坐标、小尺寸下还能保留多少信息？ / Precision at world scale',
    '绿线为原生 f64，橙线为显式窄化 f32，蓝线为采样点单位切向。图形仅转到局部坐标；展开结果看原世界 m 数值。橙线消失会说明窄化后结构已退化，不会偷偷修复输入。',
    '先切换十种曲线，再改 origin_m、scale_m 与采样位置 fraction；BSpline 的原生域是 [2,5]。随机种子可重放；精度对比不代替独立正确性判定。'),
  'project-parametric-plate':guide('从尺寸设计到开槽加工，几何如何保持一致？ / From constrained design to machining',
    '先解算尺寸草图，再生成毛坯并逐次挖出长方形贯穿孔。布尔内核真正聚合共面分片，上下整面各自保留全部孔环；孔口、孔壁和外轮廓是真实拓扑边。默认三槽为18面、64边；共线边段仍保留身份，不额外焊接。',
    '改宽、高、厚度或槽数，重算后切换步骤，观察设计变化怎样传递到最终实体。'),
  'constraint-system-four-bar':guide('驱动一个铰点，闭环连杆怎样联动？ / Drive a closed linkage',
    '0、1是固定铰点；驱动点2，点3由原硬约束求解。三条杆长不变，不是独立旋转几根显示线。',
    '用驱动角滑块查看机构运动；再改连杆比例，比较同一驱动位置下的构型。'),
  'linear-solve':guide('从矩阵 A 与目标 b 求 x，如何判断答案正确？ / Solving Ax = b',
    '表格显示原输入 A、原生解 x、原生计算的 Ax 和目标 b；绿 Ax 与红 b 重合表示残差小，而不是“没有画出变化”。',
    '比较 SPD 与对角矩阵，再修改列主序 matrix 和 rhs；不要按行主序误填。'),
  'tensor-matmul':guide('矩阵乘法与逐元素相乘有什么不同？ / Matrix product versus elementwise product',
    '三个表格分别显示输入 A、B 与原生 A×B；图中高度来自结果各元素。张量数据为行主序，区别于 Mat3 列主序。',
    '比较一般乘积与单位矩阵；修改 a、b 中的元素，检查结果整行/整列怎样改变。'),
  'spatial-kd': guide('KD 树的近邻、半径查询与插入如何区别？ / KD nearest, radius and insertion',
    '橙色十字为查询点，绿色为半径内对象；KD 返回的近邻距离字段是距离平方。插入后的最近邻在独立回执字段中。',
    '改变 target、radius 和 insert_point；比较 nearest 与 after_insert_and_rebalance，不把未画出的新增点误当作没有插入。'),
  'spatial-vp': guide('按度量距离找邻居，和按盒范围找对象有什么不同？ / Metric neighbors versus bounds queries',
    '橙色是查询点，绿色连线连接半径内对象；VP 回执的 distance 是欧氏距离，不是 KD 的距离平方。',
    '修改查询点或半径；比较 k_nearest 的距离排序与 within_radius 的成员集合。'),
  segments: guide('三维中两段线真正相交，还是仅投影重叠？ / Intersection or projection overlap?', '蓝、红为原线段；绿线连接原核返回的最近点，长度为最近距离。', '依次比较相交、异面和点退化；旋转视角核对绿线的空间位置。'),
  polygons: guide('带孔、凹多边形如何生成可用三角网格？ / Triangulating concave regions and holes', '三角形覆盖材料区域，孔内应保持空白；轮廓边不是渲染三角边。', '比较凹多边形、单孔和双孔；完整 JSON 可调整每一圈顶点。'),
  transform: guide('同一组点经过齐次变换后如何移动？ / Homogeneous transforms', '蓝为输入、绿为输出；返回值保留 XYZW，显示不进行隐式 W 除法。', '比较平移与旋转，再修改矩阵或原始点。'),
  bezier: guide('控制点如何改变曲线形状？ / How control points shape a curve', '蓝折线是控制多边形，绿线是原核采样的曲线，不是折线平滑滤镜。', '比较平面拱形与空间曲线；修改控制点后旋转观察。'),
  bvh: guide('层次包围盒如何组织范围查询？ / Hierarchical bounds queries', '蓝框是对象，红框为命中，绿框是查询，灰框为内部节点。', '比较局部查询与无命中，再调整查询范围；候选不等于任意几何精确相交。'),
  roots: guide('重根和不同实根如何被隔离？ / Isolating distinct and repeated roots', '区间和深度来自原求根器回执；区间宽度反映隔离精度。', '比较三互异根和重复根，再改变精度与深度限制。'),
  'constraint-system-rectangle': guide('扰动的四个点如何恢复为指定尺寸矩形？ / Dimension-driven rectangle', '灰色为求解前、绿色为求解后；固定原点不动，宽、高与水平/垂直约束同时成立。', '独立改变宽或高，运行并勾选叠加；观察尺寸标签、剩余自由度和残差曲线。'),
  'constraint-system-local-region': guide('局部编辑会不会误改独立草图？ / Local solve isolation', '左侧为受影响矩形，右侧属于独立约束区域；右侧参数应保持不变。', '改变左侧尺寸或扰动，叠加前后；完整 JSON 可修改 affected_entities。'),
  'constraint-system-drag': guide('拖动目标如何服从硬距离约束？ / Guided dragging under a hard constraint', '硬距离保持不变；拖动目标是临时软目标，目标残差可能非零。', '修改 drag_target 到距离圆内外，比较最终位置与临时目标残差。'),
  'constraint-system-conflict': guide('互相矛盾的尺寸会怎样？ / Conflicting dimensions', '同一对点被要求满足两个不同距离，未收敛是本例预期诊断，不能伪装成成功。', '查看逐约束残差，再对比一致冗余案例。'),
  'constraint-system-redundant': guide('重复约束是否等于冲突？ / Redundancy versus conflict', '两个一致的距离约束可以满足；冗余方程与未满足的残差是不同信息。', '对比冲突案例的收敛状态与自由度分析。'),
  'constraint-system-budget': guide('迭代预算不足时如何识别和恢复？ / Solver budget and recovery', '低预算预设保留真实未收敛状态；残差曲线仅记录实际执行的迭代。', '比较单步预算和恢复预设，再增加 iterations。'),
  'constraint-system-trilateration': guide('三个距离如何定位三维点？ / 3D trilateration', '三个固定锚点到活动点的距离同时约束位置；镜像分支和初值需要区分。', '旋转视角检查三维距离连线，调整初值扰动后重算。'),
  'model-line-loop': guide('从线网到面的临界变化是什么？ / When strokes form a face', '前三条开放线不成面；闭合后原拓扑内核生成有面积的面，随后才能挤压。', '逐步选择画线、闭环、挤压；比较矩形与凹轮廓预设。'),
  'model-nested-loops': guide('嵌套圈如何重新划分材料区域？ / Nested region partitioning', '逐圈加入会产生内外分区；面数量变化与总覆盖面积要一起看。', '切换各次成圈步骤，比较面积与面数，避免把所有内圈直接解释成孔。'),
  'model-self-crossing': guide('自交线网如何分割并形成区域？ / Self-crossing arrangements', '原交点将线段截断并生成闭合区域；合法自交不是输入错误。', '逐条加入交叉线，观察何时出现新面、顶点与分割边。'),
  'model-cross-faces': guide('跨越旧面及边界的线如何改变拓扑？ / Strokes crossing multiple faces', '原面分割、外部悬挂线与闭圈成面来自同一拓扑计算；线不必完全落在旧面内。', '按步骤看新线跨过哪些面，总材料面积是否保持。'),
  'model-patch-pull': guide('在实体上画线后，局部推拉如何影响原体？ / Draw then push/pull a solid patch', '先切分顶面，再对局部面推拉；实体身份与体积变化来自原内核回执。', '比较向外、向内和贯穿预设；改变 distance 后查看体积与壳体。'),
  'model-scene-scope': guide('编辑一个几何作者会不会修改邻近对象？ / Modeling scope isolation', '活动作者发生变化，独立邻居应保持原拓扑；靠近或重叠不意味着自动跨作者合并。', '修改邻居位置，比较前后；合并对象需要显式布尔操作。'),
  'boolean-exact-relations': guide('相交、分离、包含和接触的布尔结果有什么区别？ / Boolean spatial relations', '先看两操作数，再看结果；空交集和相同实体相减得到空集都是合法结果。', '比较同一位置关系的并、交、差，再切换分离、包含与面接触。'),
  'boolean-exact-rotated': guide('旋转切体如何产生新的交边和面？ / Boolean with rotated operands', '结果边来自精确几何/拓扑；面内渲染三角边不应冒充真实边。', '改变 angle 并比较并、交、差；切换输入和输出步骤核对切口。'),
  'boolean-exact-cutters': guide('连续多刀切割如何累积拓扑变化？ / Sequential Boolean cutters', '每一步都消费上一步实体；体积、面数与来源关系随实际切割更新。', '比较一刀、两刀、三刀；逐步查看，而非仅看最终网格。'),
  'boolean-exact-cavity': guide('内部空腔是独立实体，还是同一实体的内壳？ / Cavity versus disconnected solid', '正确结果为一个材料实体及内外两壳；体积扣除封闭空腔。', '切换操作数与结果，结合实体/壳体计数检查，外表面本身看不到封闭内腔。'),
  'boolean-exact-cylinder': guide('圆柱切孔如何保留解析曲面？ / Analytic cylindrical Boolean', '原内核生成圆柱切孔及拓扑边，显示网格只是曲面的离散表达。', '比较差与交；旋转观察孔壁，核对面、壳和体积。'),
};
const family = {
  data: guide('这类数据结构如何表达状态和更新？ / State and updates', '标签对应原对象 ID；颜色和连线来自原回执，不以示意图推导计算结果。', '比较更新、删除、回滚或重复操作的预设，再修改完整输入。'),
  numerics: guide('数值输入变化如何影响计算结果？ / Numerical input and output', '同时核对图形与原始数值；近似误差、收敛条件和预算须分别看。', '比较预设和可重放随机输入；需要矩阵、区间等参数时展开完整 JSON。'),
  spatial: guide('原数据如何被查询及动态更新？ / Query and update', '框查询中橙色为查询域、绿色为命中、灰色为未命中，数字为稳定对象 ID。', '比较预设的查询范围与移动/删除结果；候选集和精确命中分别查看。'),
  constraints: guide('哪些几何关系被约束，求解改变了哪些自由度？ / Constrained geometric relations', '灰色是求解前，绿色是求解后；叠加位置后查看实际残差与剩余自由度。', '比较扰动输入与求解后形状；按此例的相切、角度或连续性预设检查不同分支。'),
  modeling: guide('几何操作怎样改变材料与拓扑？ / Geometry and topology changes', '实体、面、边、壳与体积是不同指标；曲面采样三角形不等于真实拓扑面。', '逐步切换原生快照，并比较不同操作预设。'),
};
export function labGuide(experiment) {
  const id = experiment.entry?.runtime?.case_id || experiment.id;
  if (specific[id]) return specific[id];
  const variant=experiment.entry?.constraint_variants?.[0];
  if(!id.startsWith('constraint-system-') && variant && constraintObservations[variant]) return guide(
    `${experiment.title} / ${experiment.entry.title_en}`,constraintObservations[variant],
    '先叠加灰色初值与绿色解，再比较预设分支、原生残差和剩余自由度。 / Overlay initial and solved geometry, compare branches, native residual and remaining DOF.');
  const group=family[experiment.entry?.navigation_group];
  return specific[id] || (group && {...group,question:`${experiment.title} / ${experiment.entry.title_en || ''}`,observe:experiment.description}) || guide(experiment.description,
    '图形只显示原计算返回值；结合结果和输入单位阅读。 / The view displays native receipts.',
    '比较典型预设，再用随机种子生成并重放输入。 / Compare presets, randomize and replay.');
}

const names = { normalized_residual:'归一残差 / Residual', residual:'残差 / Residual', error:'误差 / Error', iterations:'迭代次数 / Iterations',
  dof_status:'自由度状态 / DOF', termination:'终止原因 / Termination', region_count:'求解区域 / Regions',
  volume:'体积 / Volume', volume_m3:'体积 m³ / Volume', faces:'面 / Faces', solids:'实体 / Solids', shells:'壳 / Shells',
  vertices:'顶点 / Vertices', edges:'边 / Edges', area_m2:'面积 m² / Area', converged:'收敛 / Converged' };
Object.assign(names,{trapezoid:'梯形积分 / Trapezoid',simpson:'Simpson 积分',gauss5:'Gauss 5 积分',analytic:'解析积分 / Analytic',
  trapezoid_error:'梯形绝对误差 / Trapezoid error',simpson_error:'Simpson 绝对误差',gauss5_error:'Gauss 绝对误差',intervals:'分区数 / Intervals'});
Object.assign(names,{midpoint:'中点 / Midpoint',inside:'位于区间内 / Inside',midpoint_bits_hex:'f64位模式 / Bits',regions:'材料区域 / Regions',holes:'孔 / Holes',input_vertices:'输入点 / Input vertices',
  output_vertices:'结果点 / Output vertices',work_units:'工作数 / Work',operation:'操作 / Operation',fill_rule:'填充规则 / Fill rule'});
export function resultFacts(summary) {
  if(summary?.demo==='robot-position-ik')return robotFacts(summary);
  const edit=curveFacts(summary);if(edit)return edit;
  if(summary?.demo==='curve-differentiation')return [
    {label:'原生参数 / Parameter',value:summary.parameter},
    {label:'一阶导 / First',value:summary.first_m_per_parameter.map(x=>Number(x.toPrecision(6))).join(', ')},
    {label:'二阶导 / Second',value:summary.second_m_per_parameter2.map(x=>Number(x.toPrecision(6))).join(', ')},
    {label:'AD与Jet最大差 / Difference',value:summary.max_derivative_difference}];
  if(summary?.constraint==='CurveLength')return [
    {label:'求解 / Solve',value:summary.converged?'收敛 / Converged':'未收敛 / Not converged'},
    {label:'目标 m / Target',value:summary.target_length_m},
    {label:'实际端点距离 m / Actual',value:summary.actual_endpoint_distance_m},
    {label:'距离误差 m / Error',value:summary.endpoint_distance_error_m}];
  if(['topo-manifold-check','topo-winding-check'].includes(summary?.operation))return [
    {label:'所选检查 / Check',value:summary.operation==='topo-manifold-check'?'流形 / Manifold':'局部绕序 / Winding'},
    {label:'结果 / Result',value:summary.accepted?'通过 / Pass':'拒绝 / Rejected'},
    ...(summary.error?[{label:'原始拒绝 / Owner error',value:summary.error}]:[]),
    {label:'原顶点 / Vertices',value:summary.source.vertices_m.length},
    {label:'所选面 / Selected faces',value:summary.shell_faces.length}];
  if (!summary) return [];
  if(['sampled-integral','pi-estimate'].includes(summary.demo))return [
    {label:'原核结果 / Result',value:summary.status==='rejected'?'明确拒绝 / '+summary.error_reason:Number(summary.value.toPrecision(8))},
    {label:'输入样本 / Samples',value:summary.sample_count},
    ...(summary.demo==='sampled-integral'?[{label:'已计算函数值 / Function values',value:summary.evaluations}]:[]),
    ...(summary.status==='rejected'?[]:[{label:'与解析参考的差（非证书） / Difference',value:Number(summary.absolute_difference.toPrecision(5))}])];
  if(summary.demo==='fixed-quadrature')return [
    ...summary.rules.map(r=>({label:({trapezoid:'梯形 / Trapezoid',simpson:'Simpson',gauss5:'五点 Gauss'})[r.method],value:r.status==='rejected'?'明确拒绝 / '+r.error_reason:`${Number(r.value.toPrecision(8))} (${r.evaluations} 次求值)`})),
    {label:'解析参考（非误差证书） / Analytic',value:Number(summary.analytic.toPrecision(8))},
    {label:'预算 / Budget',value:'对每种规则分别计数 / Per rule'}];
  if(['polyline-turns','mesh-displacement'].includes(summary.demo))return [
    {label:'原核状态 / Status',value:summary.status==='rejected'?'明确拒绝 / Rejected':'已位移 / Displaced'},
    ...(summary.error_reason?[{label:'原因 / Reason',value:summary.error_reason}]:[
      {label:'位移基值 m / Displacement',value:summary.distance_m},
      {label:'保留顶点数 / Vertices',value:(summary.result_points_m||summary.result_vertices_m).length},
      ...(summary.demo==='polyline-turns'?[{label:'转角权重（非曲率） / Gain',value:summary.turn_gain}]:[])]),
    {label:'作者及索引 / Original author',value:summary.source_unchanged?'未改写 / Unchanged':'已改变 / Changed'}];
  if(summary.demo==='sample-displacement')return [
      {label:'原核状态 / Status',value:summary.status==='rejected'?'明确拒绝 / Rejected':'已位移 / Displaced'},
      ...(summary.error_reason?[{label:'原因 / Reason',value:summary.error_reason}]:[{label:'保留点数 / Points',value:summary.output_points}]),
      {label:'原作者未改变 / Source unchanged',value:summary.source_unchanged?'是 / Yes':'否 / No'}];
    if(summary.demo==='curve-offset')return [
    {label:'原核状态 / Status',value:summary.status==='rejected'?'明确拒绝 / Rejected':'已采样 / Sampled'},
    ...(summary.error_reason?[{label:'原因 / Reason',value:summary.error_reason}]:[
      {label:'输出点数 / Points',value:summary.output_points},{label:'累计求值 / Evaluations',value:summary.evaluations},
      {label:'实测样点弦差 m / Sample deviation',value:summary.max_sampled_deviation_m===null?'固定点数，无误差估计':Number(summary.max_sampled_deviation_m.toPrecision(5))}]),
    {label:'灰线来源 / Source',value:summary.source_preview==='source_curve'?'原曲线采样':'仅作者控制多边形（域分辨率受限）'}];
  if(summary.demo==='polyline-fillet')return [
    {label:'原核状态 / Status',value:summary.status==='rejected'?'明确拒绝 / '+summary.error_reason:summary.output_points===0?'合法空结果 / Empty':'已圆整 / Rounded'},
    {label:'输出点数 / Points',value:`${summary.output_points}/${summary.max_output_points}`},
    {label:'半径 m / Radius',value:summary.radius_m},{label:'弦高 m / Chord tolerance',value:summary.chord_tolerance_m}];
  const precise=value=>Number(value.toPrecision(6));
  if(summary.demo==='boolean-housing')return [
    {label:'底孔 / Floor holes',value:summary.floor_holes},{label:'原生面 / Faces',value:summary.final.faces},
    {label:'实际体积 m³ / Volume',value:precise(summary.final.volume_m3)},{label:'积分与解析差 m³ / Difference',value:precise(summary.final.volume_error_m3)},
    {label:'请求容差 m / Tolerance',value:precise(summary.geometric_tolerance_m)},{label:'顶点f32间距 m / Spacing',value:precise(summary.f32_vertex_spacing_m)}];
  if(summary.demo==='boolean-copy-array')return [
    {label:'实际复制数 / Copies',value:summary.copy_count},{label:'圆柱内壁面 / Cylindrical faces',value:summary.final.cylindrical_faces},
    {label:'体积 m³ / Volume',value:precise(summary.final.volume_m3)},{label:'积分与解析差 m³ / Difference',value:precise(summary.final.volume_error_m3)}];
  if(summary.demo==='boolean-precision')return [
    {label:'作者 → 存储间隙 m / Gap',value:`${precise(summary.authored_gap_m)} → ${precise(summary.stored_gap_m)}`},
    {label:'局部 f32 间距 m / Spacing',value:precise(summary.f32_spacing_m)},
    {label:'结果实体 / Solids',value:summary.final.solids||'空集 / Empty'},
    {label:'体积 m³ / Volume',value:precise(summary.final.volume_m3)}];
  if(summary.scope?.startsWith('dimensionless; f64 output')||summary.scope?.startsWith('explicit Owner rejection'))return [
    {label:'采样结果 / Sampling',value:summary.status==='rejected'?'拒绝 / '+summary.error:'已返回原点值 / Returned'},
    {label:'显示点数 / Count',value:summary.count},{label:'起始序号 / Index',value:summary.start_index},
    ...(summary.set_size?[{label:'点集总数 / Total',value:summary.set_size}]:[])];
  if(summary.inputs?.source_count)return [
    {label:'结果 / Result',value:summary.status==='rejected'?'拒绝 / '+summary.error:'局部候选 / Local candidate'},
    ...(summary.status==='rejected'?[]:[
    {label:'采样ID RMS m / Authored pairs',value:`${Number(summary.initial_known_pair_rms_m.toPrecision(5))} → ${Number(summary.known_pair_rms_m.toPrecision(5))}`},
    {label:'停止原因 / Termination',value:summary.termination},
    ...(summary.mean_response===undefined?[{label:'对应 RMS m / Correspondence RMS',value:Number(summary.rms_m.toPrecision(5))}]:[{label:'平均响应 / Mean response',value:Number(summary.mean_response.toPrecision(5))}]),
    {label:'迭代次数 / Iterations',value:summary.iterations},
    {label:'覆盖点数 / Covered points',value:`${summary.matched_points}/${summary.source_points}`}])];
  if(Number.isInteger(summary.steps)&&Array.isArray(summary.positions_m))return [
    {label:'累计步数 / Steps',value:summary.steps},
    {label:'最终位置 m / Position',value:summary.positions_m.at(-1).map(x=>Number(x.toPrecision(5))).join(', ')}];
  if(typeof summary.analytic_within_tolerance==='boolean'&&['sphere','aabb'].includes(summary.shapes?.kind)){
    const state={separated:'分离 / Separated',within_tolerance:'容差内 / Within tolerance',unresolved:'尚未判定 / Unresolved'};
    const reason={IterationLimit:'预算耗尽 / Budget exhausted',Stalled:'数值停滞 / Stalled',NumericRange:'数值域未决 / Numeric range'};
    return [{label:'接近状态 / Proximity',value:state[summary.status]},
      {label:'解析间隙 m / Analytic gap',value:Number(summary.analytic_gap_m.toPrecision(6))},
      {label:'支撑查询次数 / Support queries',value:summary.iterations},
      ...(summary.stop_reason?[{label:'未决原因 / Stop reason',value:reason[summary.stop_reason]}]:[])];
  }
  if(summary.precision==='native f64' && summary.f32_comparison)return [
    {label:'曲线族 / Curve',value:summary.family},
    {label:'尺寸 m / Size',value:summary.scale_m},
    {label:'原生参数 / Parameter',value:summary.parameter},
    {label:'f32 结构 / Structure',value:summary.f32_comparison.valid?'有效 / Valid':'窄化退化 / Degenerate'},
    {label:'窄化坐标差 m / Difference',value:summary.f32_comparison.point_difference_m?.join(', ') || '—'}];
  if(summary.parameter_dof)return [
    {label:'剩余自由度 / DOF',value:summary.parameter_dof.remaining},
    {label:'迭代次数 / Iterations',value:summary.iterations},
    {label:'残差 / Residual',value:Number(summary.normalized_residual.toPrecision(5))}];
  const source = summary.final || (Array.isArray(summary.steps)?summary.steps.at(-1):null) || summary;
  const items = Object.keys(names).filter(key => source[key] !== undefined && typeof source[key] !== 'object')
    .map(key => ({ label:names[key], value:typeof source[key] === 'number' ? Number(source[key].toPrecision(6)) : String(source[key]) }));
  for(const [key,label] of Object.entries({initial_overlap:'初始命中 ID / Initial hits',after_move:'移动后 ID / After move',after_remove_last:'删除后 ID / After removal'})) {
    if(Array.isArray(summary[key]) && summary[key].every(value=>Number.isInteger(value))) items.push({label,value:summary[key].length?summary[key].slice(0,12).join(', '):'∅'});
  }
  return items.slice(0,8);
}
