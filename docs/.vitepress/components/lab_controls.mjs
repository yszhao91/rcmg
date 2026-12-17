import {civilControls} from './civil_controls.mjs';
// 控件只修改真实输入字段；不在浏览器实现求解或几何运算。
import {robotControls} from './robot_guide.mjs';
const number = (key,label,min,max,step) => ({key,label,min,max,step,type:'number'});
const select = (key,label,options) => ({key,label,options,type:'select'});
const joinFamilies=['line','circle','arc','ellipse','elliptic-arc','parabola','hyperbola','bezier','rational','bspline'];
const joinNames={line:'直线段',circle:'圆',arc:'圆弧',ellipse:'椭圆','elliptic-arc':'椭圆弧',parabola:'抛物线',hyperbola:'双曲线',bezier:'贝塞尔',rational:'有理二次曲线',bspline:'有理 B 样条'};
const controls = [
  {...select('curve_a','基准曲线 / A',joinFamilies),optionLabels:joinNames},
  {...select('curve_b','移动接点 / B',joinFamilies),optionLabels:joinNames},
  number('scale','整体尺度 / Scale',.25,4,.05),
  number('target_width_m','矩形宽 m / Width',.25,8,.1), number('target_height_m','矩形高 m / Height',.25,8,.1),
  number('perturbation','初值扰动比例 / Perturbation',.01,.35,.01),
  number('iterations','迭代预算 / Iterations',1,400,1), number('angle','角度 rad / Angle',.15,6.1,.05),
  number('distance','推拉基值 m（乘 scale） / Pull × scale',-1,2,.05),number('cutters','切割次数 / Cutters',1,3,1),
  number('radius','圆柱半径 m（乘 scale） / Radius × scale',.15,.6,.01),
  select('operation','集合操作 / Operation',['union','intersection','difference']),
  select('relation','位置关系 / Relation',['overlap','disjoint','contained','equal','touching']),
  select('method','求解方法 / Solver',['auto','lm','dogleg','gauss-newton','newton','gradient']),
  select('branch','角度分支 / Branch',['minor','reflex','ccw','cw']),
  select('continuity','连续性 / Continuity',['G0','G1','G2']),
  select('side','距离所在侧 / Distance side',['left','right','unsigned']),
  select('mode','相切方式 / Tangency',['internal','external']),
  select('alignment','切向关系 / Tangent alignment',['same','opposite','any']),
  select('curve','曲线表示 / Curve',['line','circle','arc','parabola','hyperbola','rational','ellipse','elliptic-arc','bezier','bspline','bspline-open','bspline-repeated','bspline-large']),
  {...number('fraction','域内相对位置 / Fraction',0,1,.01),type:'range'},
  select('solve_for','求解对象 / Solve for',['point','parameter']),
];
// 旧统一输入包含其它案例的字段；条件过滤后的无关字段不能被通用表单重新加入。
export function conditionalParameter(experiment,key){
 const id=experiment.entry?.runtime?.case_id||experiment.id;
 if(id==='cad-sweep'&&['arc_tolerance_m','miter_limit'].includes(key))return true;
 if(['planar-offset-api','planar-stroke-api'].includes(id)&&['shape','cap','miter_limit'].includes(key))return true;
 if(id==='analytic-circular-offset'&&['clockwise','end_angle_degrees'].includes(key))return true;
 if(['topo-manifold-check','topo-winding-check'].includes(id)&&['shape','scale_m','height_m','split_vertex','reverse_second','normal_length_m'].includes(key))return true;
 if(['mesh-surface-properties','mesh-mass-properties'].includes(id)&&['width_m','height_m','depth_m','shift_m','tilt_degrees','cut_ratio','cavity_offset','shape','max_vertices','max_work','cancel_after'].includes(key))return true;
 if(['sampled-integral','pi-estimate'].includes(id)&&['count','seed','a','b','function','max_samples','cancel_after'].includes(key))return true;
 return /^(constraint-|model-|boolean-exact-)/.test(id)&&controls.some(control=>control.key===key);
}
export function inputControls(experiment, input) {
  const formalId=experiment.entry?.runtime?.case_id||experiment.id;
  if(formalId==='cad-sweep')return [
    {...select('join','外角连接 / Join',['round','square','bevel','miter']),optionLabels:{round:'圆角 Round',square:'等距方切 Square',bevel:'直切 Bevel',miter:'尖角 Miter'}},
    number('turn_deg','转向角（°） / Turn',-130,130,1),number('wall_m','壁厚（m） / Wall',.15,.9,.01),
    ...(input.join==='round'?[number('arc_tolerance_m','外弧弦高（m） / Chord error',.0001,.1,.0001)]:[]),
    ...(input.join==='miter'?[number('miter_limit','尖长比上限 / Miter limit',1,8,.1)]:[]),
  ];
  if(['planar-offset-api','planar-stroke-api'].includes(formalId))return [
    number('distance_m','材料偏移 m',-2,2,.05),number('half_width_m','笔划半宽 m',.05,2,.05),
    {...select('join','拐角连接',[0,1,2,3]),optionLabels:{0:'尖角 Miter',1:'斜角 Bevel',2:'方角 Square',3:'圆角 Round'}},
    {...select('cap','开放端帽',[0,1,2]),optionLabels:{0:'平端 Butt',1:'方端 Square',2:'圆端 Round'}},
    {key:'closed',label:'闭线笔划（环带）',type:'checkbox'},
    number('width_m','作者宽 m',.5,40,.1),number('height_m','作者高 m',.5,20,.1),
    number('neck_width_m','窄颈宽 m',.1,3,.05),number('gap_m','岛间隙 m',.1,2,.05),
    number('hole_width_m','原孔宽 m',.1,3,.05),number('columns','每行孔数',1,8,1),number('rows','孔行数',1,8,1),
    number('miter_limit','尖长比上限',1,10,.1),
    {...number('arc_tolerance_m','圆弧弦高 m',1e-5,.05,.0001),advanced:true},
    {...number('tolerance_m','材料容差 m',1e-12,1e-3,1e-9),advanced:true},
    {...number('max_work','全阶段工作预算',0,10000000,10000),advanced:true},
    {...number('max_output_bytes','全部返回数组字节',0,16777216,1024),advanced:true},
  ].filter(c=>Object.hasOwn(input,c.key)&&(c.key!=='cap'||!input.closed)&&(c.key!=='miter_limit'||input.join===0));
  if((experiment.entry?.runtime?.case_id||experiment.id)==='planar-boolean-api')return [
    {...select('operation','布尔操作 / Operation',[0,1,2,3]),optionLabels:{0:'并 Union',1:'交 Intersection',2:'差 A−B',3:'异或 Xor'}},
    number('columns','每行孔数',1,6,1),number('rows','孔行数',1,4,1),number('hole_width_m','孔宽 m',.1,2.8,.1),
    number('cutter_width_m','刀具宽 m',.1,4,.1),number('cutter_shift_m','刀具平移 m',-10,10,.1),
    {...number('tolerance_m','绝对容差 m',1e-12,1e-3,1e-9),advanced:true},
    {...number('max_work','布尔工作预算',0,10000000,10000),advanced:true},
    {...number('max_output_bytes','结果数组字节预算',0,16777216,1024),advanced:true}];
  const lengthId=experiment.entry?.runtime?.case_id||experiment.id;
  if(lengthId==='pointcloud-normal')return [number('slope_x','X坡度 m/m / Slope X',-4,4,.1),number('slope_y','Y坡度 m/m / Slope Y',-4,4,.1)];
  if(lengthId==='robot-position-ik')return robotControls();
  if(lengthId==='constraint-curve-length')return [number('initial_length_m','初始长度 m / Initial',.01,16,.01),number('target_length_m','目标长度 m / Target',.01,16,.01),{key:'fixed_source',label:'固定原曲线 / Fixed source',type:'checkbox'},select('method','求解方法 / Solver',['auto','lm','dogleg','gauss-newton','newton','gradient']),number('iterations','迭代预算 / Iterations',1,400,1)];
  const id = experiment.entry?.runtime?.case_id || experiment.id;
  if(id==='linear-domains')return [
    select('first_domain','蓝色来源',['segment','ray','infinite']),select('second_domain','灰色来源',['segment','ray','infinite']),
    number('angle_degrees','灰线方向 °',0,180,1),number('origin_x_ratio','灰线原点 X',-2,2,.05),number('origin_y_ratio','灰线原点 Y',-2,2,.05),
    {...number('scale_exponent','尺寸10^指数 m',-12,12,1),advanced:true},
    {...number('tolerance_ratio','容差 ÷ scale',1e-8,.001,1e-6),advanced:true}];
  if(id==='curve-linear-query')return [
    select('domain','查询线域',['segment','ray','infinite']),number('line_height_ratio','直线高度',-1,2,.05),
    number('origin_x_ratio','直线原点 X',-2,2,.05),select('family','曲线类型',['bezier','circle']),
    {...number('scale_exponent','尺寸10^指数 m',-12,12,1),advanced:true},
    {...number('tolerance_ratio','容差 ÷ scale',1e-8,.001,1e-6),advanced:true},
    {...number('segments','只影响绘图',32,256,1),advanced:true}];
  if(id==='planar-self-query')return [
    number('end_x_ratio','末端位置X / End X',0,22,.1),number('return_x_ratio','回折控点X / Return X',-3,15,.1),
    {key:'show_controls',label:'显示控制线 / Control polygon',type:'checkbox'},
    {...number('height_ratio','高度 ÷ scale / Height',.5,5,.1),advanced:true},
    {...number('scale_exponent','尺寸10^指数 m / Scale',-12,12,1),advanced:true},
    {...number('tolerance_ratio','容差 ÷ scale / Tolerance',1e-8,.001,1e-6),advanced:true},
    {...number('z_slope_ratio','原Z梯度（只投影XY） / Source Z',-5,5,.5),advanced:true},
    {key:'reverse',label:'反向原曲线 / Reverse source',type:'checkbox',advanced:true},
    {...number('segments','只影响绘图 / Display segments',32,256,1),advanced:true}];
  if(['planar-line-query','planar-bezier-query'].includes(id))return [
    ...(id==='planar-line-query'?[number('angle_degrees','第二线角度 ° / Angle',0,180,.1),number('offset_x_ratio','第二线中心X ÷ scale / Offset X',-2,2,.05),number('offset_y_ratio','第二线中心Y ÷ scale / Offset Y',-2,2,.05)]:[number('bend_ratio','弯曲程度 / Bend',-1,5,.05),number('cut_x_ratio','查询线X ÷ scale / Query X',-2,2,.05)]),
    {...number('scale_exponent','尺寸10^指数 m / Scale',-12,12,1),advanced:true},
    {...number('tolerance_ratio','容差 ÷ scale / Tolerance',1e-12,.01,1e-6),advanced:true},
    {key:'reverse',label:'反向第二来源 / Reverse second',type:'checkbox',advanced:true},
    {...number('z_offset_ratio','原Z ÷ scale（只投影XY） / Source Z',-20,20,.5),advanced:true},
    {...number('segments','只影响绘图 / Display segments',16,256,1),advanced:true}];
  if(['analytic-line-offset','analytic-circular-offset'].includes(id))return [
    ...(id==='analytic-circular-offset'?[select('family','原解析类型 / Curve',['circle','arc'])]:[number('angle_degrees','直线方向 ° / Angle',-180,180,5)]),
    number('distance_ratio','左偏移 ÷ scale / Signed offset',-1.5,1.5,.05),
    ...(id==='analytic-circular-offset'&&input.family==='arc'?[{key:'clockwise',label:'顺时针参数 / Clockwise',type:'checkbox'},number('end_angle_degrees','弧端角 ° / End angle',30,300,5)]:[]),
    {key:'reverse',label:id==='analytic-line-offset'?'反向直线 / Reverse line':'反向法向 / Reverse normal',type:'checkbox'},
    {...select('precision','原生精度 / Precision',['f32','f64']),advanced:true},
    {...number('scale_exponent','尺寸 10^指数 m / Scale',input.precision==='f32'?-30:-300,input.precision==='f32'?30:300,1),advanced:true},
    {...number('pick_x_ratio','拾取X ÷ scale / Probe X',-3,3,.1),advanced:true},{...number('pick_y_ratio','拾取Y ÷ scale / Probe Y',-3,3,.1),advanced:true},
    {...number('segments','显示线段 / Display segments',16,256,1),advanced:true}];
  if(['topo-manifold-check','topo-winding-check'].includes(id))return [
   ...(!Array.isArray(input.vertices_m)?[
    select('shape','关联情形 / Incidence',id==='topo-manifold-check'?['pair','pinched','hole_overuse','bad_reference']:['pair','hole_pair']),
    number('scale_m','平面尺寸 m / Planar size',.05,6,.05),number('height_m','折面高度 m / Fold height',.02,6,.05),
    ...(input.shape==='pinched'?[{key:'split_vertex',label:'拆开夹点（独立身份） / Split vertex identity',type:'checkbox'}]:[]),
    ...(input.shape==='pair'||input.shape==='hole_pair'?[{key:'reverse_second',label:'反转第二面 / Reverse second face',type:'checkbox'}]:[])]:[]),
   {...number('normal_length_m','法向标记长度 m / Normal marker',.001,2,.01),advanced:true}];
  if(['mesh-surface-properties','mesh-mass-properties'].includes(id))return [
    ...(!Array.isArray(input.vertices_m)?[
      select('shape','形状 / Shape',id==='mesh-surface-properties'?['u','hole','triangle']:['cube','tetrahedron','cavity','reversed','open']),
      number('width_m','宽 m / Width',.05,8,.05),number('height_m','高 m / Height',.05,8,.05),
      ...(id==='mesh-mass-properties'?[number('depth_m','深 m / Depth',.05,8,.05)]:[number('tilt_degrees','平面倾斜 ° / Tilt',-80,80,1)]),
      number('shift_m','整体平移 m / Translation',-10,10,.1),
      ...((id==='mesh-surface-properties'&&input.shape!=='triangle')||input.shape==='cavity'?[number('cut_ratio','切除尺寸比例 / Cut ratio',.1,.8,.01)]:[]),
      ...(input.shape==='cavity'?[number('cavity_offset','空腔位置比例 / Cavity position',.1,.9,.01)]:[])]:[]),
    ...['max_vertices','max_work','cancel_after'].map(key=>({...number(key,key==='max_vertices'?'顶点预算 / Vertices':key==='max_work'?'累计工作预算 / Work':'取消检查点 / Cancel after',0,key==='max_vertices'?512:1000000,1),advanced:true}))];
  if(['sampled-integral','pi-estimate'].includes(id))return [
    ...(id==='sampled-integral'?[select('function','被积函数 / Function',['square','sin']),number('a','起点 / Start',-8,8,.05),number('b','终点 / End',-8,8,.05)]:[]),
    ...(!Array.isArray(input.samples)?[number('count','样本点数 / Samples',0,1024,1),number('seed','数字移位种子 / Digital shift seed',0,4294967295,1)]:[]),
    {...number('max_samples','样本容量预算 / Sample budget',0,4096,1),advanced:true},
    {...number('cancel_after','处理多少样本后取消 / Cancel after',0,4096,1),advanced:true}];
  if(id==='integration')return [select('function','同一被积函数 / Function',['square','degree8','sin']),number('a','区间起点 / Start',-4,4,.05),number('b','区间终点 / End',-4,4,.05),number('intervals','等分数（Simpson须正偶数） / Intervals',0,128,1),{...number('max_evaluations','每规则求值预算 / Evaluations per rule',0,8192,1),advanced:true}];
  if(id==='mesh-displacement')return [number('distance_m','顶点位移距离 m / Vertex displacement',-1,1,.01),...['max_vertices','max_faces','max_corners','max_face_corners'].map(key=>({...number(key,'记录预算 / '+key,0,8192,1),advanced:true}))];
  if(id==='polyline-turns')return [number('distance_m','位移基值 m / Base displacement',-1,1,.01),number('turn_gain','转角权重（非曲率） / Turn gain',-2,2,.05),select('normal_policy','法向策略 / Normal policy',['cross','projected']),{...number('max_output_points','输出点预算 / Point budget',0,1024,1),advanced:true}];
  if(id==='sample-displacement')return [number('factor','位移倍率（无量纲） / Displacement factor',-2,2,.05),{...number('max_records','累计行与点记录预算 / Records',0,4096,1),advanced:true}];
  if(id.startsWith('curve-offset-'))return [number('distance_m','偏移基值 m / Distance',-1,1,.01),
    ...(id==='curve-offset-variable'?[number('distance_change_m','域内距离变化 m / Distance change',-1,1,.01)]:[]),
    select('sampling','采样策略 / Sampling',['adaptive','uniform']),
    ...(input.sampling==='uniform'?[number('sample_points','固定点数 / Sample points',0,8192,1)]:[
      {...number('chord_tolerance_m','样点弦差 m（非连续证书） / Sample tolerance',1e-6,.02,.0001),advanced:false},{...number('initial_segments','初始段数 / Seed segments',1,32,1),advanced:true},{...number('max_depth','最大细分深度 / Depth',0,32,1),advanced:true}]),
    {...number('max_output_points','累计输出点预算 / Output budget',0,8192,1),advanced:true},{...number('max_evaluations','累计求值预算 / Evaluation budget',0,65536,1),advanced:true}];
  if(id==='polyline-fillet')return [number('radius_m','圆角半径 m / Radius',0,1,.01),number('chord_tolerance_m','弦高 m / Chord tolerance',1e-6,.02,.0001),number('max_output_points','总输出点预算 / Point budget',0,8192,1)];
  if(id.startsWith('civil-'))return civilControls(id,input,number,select);
  if(id==='boolean-flange')return [
    ...(Object.hasOwn(input,'slot_width_m')?[
      number('slot_width_m','槽宽 m / Slot width',.12,.38,.01),
      number('slot_pitch_m','两圆心距 m / Center distance',.24,.64,.01)]:[]),
    select('operation','集合操作 / Operation',['difference','intersection','union']),
    number('teeth','法兰齿数 / Teeth',8,24,1),number('holes','环形阵列孔数 / Bolts',3,10,1),
    number('bolt_radius_m','螺栓孔半径 m / Bolt radius',.04,.13,.005),
    number('thickness_m','法兰厚度 m / Thickness',.15,.5,.01)];
  if(id==='boolean-housing')return [number('scale','整体尺度 / Scale',.5,2,.05),
    number('wall_m','基准壁厚 m（乘scale） / Wall',.15,.35,.01),number('radius_m','基准孔半径 m（乘scale） / Radius',.08,.25,.01),
    number('rows','底孔行数 / Rows',1,3,1),number('columns','底孔列数 / Columns',1,3,1),
    {key:'side_ports',label:'贯穿两侧壁 / Side ports',type:'checkbox'},select('finish','复合实体再运算 / Finish',['none','intersection','difference','union']),
    {...number('geometric_tolerance_m','请求几何容差 m（不随scale） / Tolerance',1e-6,1e-4,1e-6),advanced:true}];
  if(id==='boolean-copy-array')return [select('shape','刀具原型 / Prototype',['cylinder','rectangle']),
    number('rows','行数 / Rows',1,3,1),number('columns','列数 / Columns',1,3,1),
    number('pitch_m','阵列间距 m / Pitch',.3,3,.1),number('thickness_m','板厚 m / Thickness',.05,.5,.05),
    number('radius_fraction',input.shape==='rectangle'?'孔半宽占间距比例 / Half-width ratio':'孔半径占间距比例 / Radius ratio',.1,.35,.01)];
  if(id==='boolean-precision')return [select('operation','操作 / Operation',['union','intersection','difference','xor']),
    number('gap_m','间隙（负数为重叠）m / Gap',-.1,.1,.0001),number('origin_x_m','整体原点 X m / Origin',-1e5,1e5,1000),
    number('scale_m','基准尺寸 m / Size',.5,4,.1),number('geometric_tolerance_m','布尔几何容差 m / Tolerance',1e-8,1e-3,1e-6)];
  if(['radical-inverse','halton-2d','halton-3d','hammersley-2d','hammersley-hemisphere'].includes(id))return [
    number('count','显示点数 / Display count',1,2048,1),number('start_index','来源起始序号 / First index',0,4294967296,1),
    ...(id==='radical-inverse'?[number('base','基数（0/1明确拒绝） / Base',0,4294967295,1)]:[]),
    ...(id.startsWith('hammersley-')?[number('set_size','有限点集总数 / Total set size',0,4294967296,1)]:[]),
  ];
  if(id.startsWith('registration-'))return [
    select('shape','目标形状 / Target shape',['room','landmarks']),
    number('offset_x_m','来源 X 偏移 m / Source X',-2,2,.01),number('offset_y_m','来源 Y 偏移 m / Source Y',-2,2,.01),number('offset_z_m','来源 Z 偏移 m / Source Z',-2,2,.01),
    number('yaw_rad','来源旋转 rad / Source yaw',-.15,.15,.005),number('scale_m','模型基准长度 m / Model size',.01,100,.01),
    number('noise_m','来源采样扰动 m / Source noise',0,.03,.0005),number('layers','每轴采样层数 / Sample layers',3,12,1),
    number('initial_x_m','配准初值 X m / Initial guess',-100,100,.05),
    number('maximum_iterations','真实迭代预算 / Iteration budget',1,200,1),
    ...(id==='registration-icp'?[number('gate_m','对应距离门限 m / Distance gate',0,10,.01)]:[number('resolution_m','目标体素边长 m / Voxel size',.01,10,.05)]),
  ];
  if(id==='odometry-rigid')return [number('steps','累计次数 / Steps',1,60,1),number('forward_m','每步机体前进 m / Body advance',.01,2,.01),number('turn_rad','每步转角 rad / Turn',-Math.PI,Math.PI,.01)];
  if(id.startsWith('gjk-'))return [
    number('offset_x_m','移动体 X（m） / Offset X',-6,6,.05),number('offset_y_m','移动体 Y（m） / Offset Y',-6,6,.05),number('offset_z_m','移动体 Z（m） / Offset Z',-6,6,.05),
    number('size_m','球半径或盒半宽（m） / Radius or half-width',.01,2,.01),
    ...(id==='gjk-boxes'?[number('thickness_ratio','盒厚度比例（0为平面） / Thickness ratio',0,1,.05)]:[]),
    number('tolerance_m','接近容差（m） / Proximity tolerance',0,1,.000001),number('maximum_iterations','支撑查询预算 / Query budget',0,256,1),
  ];
  if(id==='polygon-offset')return [
    select('mode','材料偏移或线笔划 / Mode',['offset','open-stroke','closed-stroke']),
    number('distance_m',input.mode==='offset'?'有符号偏移 m / Signed offset':'笔划半宽 m（正值） / Positive half-width',input.mode==='offset'?-5:.01,5,.05),
    select('join','角点连接 / Join',['miter','bevel','square','round']),
    select('cap','开放端帽 / Open cap',['butt','square','round']),
    number('miter_limit','尖长/半宽比上限 / Miter limit',1,20,.1),
    number('arc_tolerance_m','圆弧弦高 m / Arc chord error',1e-6,.1,.0001),
    select('fill_rule','原材料填充 / Fill rule',['evenodd','nonzero']),
    number('max_work','总工作预算 / Total work budget',1,10000000,1),
  ].filter(c=>c.key!=='cap'||input.mode==='open-stroke')
   .filter(c=>c.key!=='miter_limit'||input.join==='miter')
   .filter(c=>c.key!=='arc_tolerance_m'||input.join==='round'||(input.mode==='open-stroke'&&input.cap==='round'))
   .filter(c=>c.key!=='fill_rule'||input.mode==='offset');
  if(id==='polygon-material')return [
    select('operation','材料集合操作 / Set operation',['union','intersection','difference','xor']),
    select('fill_rule','轮廓填充规则 / Fill rule',['evenodd','nonzero','positive','negative']),
    number('tolerance_m','焊接容差 m / Weld tolerance',1e-14,.001,1e-9),
    number('max_work','工作预算 / Work budget',1,10000000,1),
  ];
  if(id==='native-domain-mapping')return [{...select('precision','原生精度 / Precision',['f64','f32']),optionLabels:{f64:'f64 双精度',f32:'f32 单精度'}},number('native_parameter','原生参数 t / Native t',0,5,.1),number('last_x_m','终控制点 x m / Last control',2,8,.1),{key:'closed',label:'周期回绕 / Periodic',type:'checkbox',advanced:false},{...number('start_exponent','原生起点 -10^n / Start exponent',2,20,1),advanced:true},{...number('segments','显示采样段 / Display segments',16,128,1),advanced:true}];
  if(id==='curve-plane-search')return [
    {...select('family','曲线 / Curve',['bezier','nurbs','tangent']),optionLabels:{bezier:'同侧端点Bezier',nurbs:'原生域NURBS',tangent:'相切二次Bezier'}},
    number('plane_height_ratio','平面高度/尺度 / Plane height',-2,2,.05),
    {...number('tolerance_ratio','几何容差/尺度 / Tolerance ratio',1e-12,.1,1e-6),advanced:false},
    {...number('maximum_regions','访问区域预算 / Region budget',1,32768,1),advanced:false},
    {...number('scale_exponent','名义尺度 10^n m / Size',-100,100,1),advanced:true},
    {key:'provide_bounds',label:'提供完整保守界 / Conservative bounds',type:'checkbox',advanced:true},
    {...number('parameter_resolution','参数阈值/原生域 / Parameter resolution',0,1,.01),advanced:true},
    {...number('normal_exponent','法向尺度 10^n / Normal scale',-100,100,1),advanced:true},
    {...number('maximum_depth','细分深度 / Depth budget',1,80,1),advanced:true},
    {...number('maximum_iterations','每域候选细分预算 / Candidate iterations',1,64,1),advanced:true},
    {...number('segments','显示采样段 / Display segments',16,128,1),advanced:true}];
  if(id==='curve-coincidence-proof')return [{...select('kind','同一性情形 / Scenario',['same-bezier','reverse-line','different-nurbs','rounded-alias']),optionLabels:{'same-bezier':'同表示Bezier','reverse-line':'精确反向Line','different-nurbs':'不同NURBS','rounded-alias':'世界点舍入别名'}},number('first_fraction','A起点比例 / A start',0,1,.01),number('last_fraction','A终点比例 / A end',0,1,.01),number('other_first_fraction','B起点比例 / B start',0,1,.01),number('other_last_fraction','B终点比例 / B end',0,1,.01),number('display_separation','分开显示倍率 / Display gap',0,1,.01),{...number('origin_m','世界X原点 m / Origin',-1e16,1e16,.125),advanced:true},{...number('scale_m','名义尺度 m / Size',1e-8,1e4,.1),advanced:true},...(input.kind==='different-nurbs'?[{...number('second_bend','B弯曲倍率 / B bend',.25,2,.05),advanced:true}]:[]),{...number('segments','显示采样段 / Display segments',16,128,1),advanced:true}];
  if(id==='curve-planar-degeneracy')return [{...select('kind','XY区间情形 / Scenario',['line','closed-bezier','vertical-nurbs','held-arc']),optionLabels:{line:'直线直径','closed-bezier':'端点闭合Bezier','vertical-nurbs':'XY恒定NURBS','held-arc':'显式弧端点平台'}},number('first_fraction','起点比例 / Start',0,1,.01),number('last_fraction','终点比例 / End',0,1,.01),number('scale_exponent','名义尺度 10^n m / Size exponent',-200,200,1),{...number('tolerance_ratio','容差/名义尺度 / Tolerance ratio',1e-16,4,.01),advanced:false},{...number('segments','显示采样段 / Display segments',16,128,1),advanced:true}];
  if(id==='atan2-differentiation')return [number('x','X系数 / X coefficient',-4,4,.05),number('y','Y系数 / Y coefficient',-4,4,.05),number('x_exponent','X尺度 10^n / X exponent',-200,200,1),number('y_exponent','Y尺度 10^n / Y exponent',-200,200,1),{...select('differentiate','求导变量 / Differentiate',['parameters','world']),optionLabels:{parameters:'无量纲参数 / Parameters',world:'世界坐标 m / World'}},{...select('order','微分阶数 / Order',['first','second']),optionLabels:{first:'一阶 / First',second:'二阶 / Second'}}];
  if(id==='cubic-offset-fit')return [
    select('family','曲线族 / Curve',['line','sloped-line','circle','circular-arc','parabola','hyperbola','rational-quadratic','ellipse','elliptic-arc','bezier','bspline']),
    number('distance_m','左向偏移 m / Distance',-1e4,1e4,.01),
    {...number('tolerance_m','样点误差请求 m / Sample tolerance',1e-16,1e3,.00001),advanced:false},
    {...number('origin_m','世界 X 原点 m / X origin',-1e9,1e9,.125),advanced:true},number('scale_m','特征尺寸 m / Size',1e-8,1e4,.0001),
    ...(input.family==='circle'?[]:[number('shape_ratio','形状比例 / Shape ratio',.25,3,.05)]),
    ...(['bspline','rational-quadratic'].includes(input.family)?[number('weight','中间权重 / Weight',.01,10,.05)]:[]),
    {key:'show_controls',label:'显示Bezier控制多边形 / Controls',type:'checkbox'},
    {...number('max_output_points','控制点总预算 / Control points',4,65536,4),advanced:true},{...number('max_evaluations','Jet累计预算 / Evaluations',1,100000,1),advanced:true},{...number('max_depth','细分深度 / Depth',0,32,1),advanced:true}, {...number('segments','显示采样段数 / Display segments',16,128,1),advanced:true}];
  if(['curve-split','curve-trim'].includes(id))return [
    select('family','曲线族 / Curve',['line','circle','circular-arc','parabola','hyperbola','rational-quadratic','ellipse','elliptic-arc','bezier','bspline']),
    {...number('first_fraction',id==='curve-split'?'切分位置 / Split fraction':'截取起点 / Trim start',.01,.99,.01),type:'range'},
    ...((id==='curve-trim'||['circle','ellipse'].includes(input.family))?[{...number('second_fraction','第二位置 / Second fraction',.01,.99,.01),type:'range'}]:[]),
    number('origin_m','世界 X 原点 m / X origin',-1e9,1e9,.125),number('scale_m','特征尺寸 m / Size',1e-8,1e4,.0001),
    ...(['bspline','rational-quadratic'].includes(input.family)?[number('weight','中间权重 / Weight',.01,10,.05)]:[]),
    ...(id==='curve-split'?[{...number('display_separation','仅绘图分开 / Display gap',0,2,.05),type:'range'}]:[])];
  if(['parametric-native','curve-differentiation'].includes(id))return [
    select('family','曲线族 / Curve',['line','circle','circular-arc','parabola','hyperbola','rational-quadratic','ellipse','elliptic-arc','bezier','bspline']),
    number('origin_m','世界 X 原点 m / X origin',-1e9,1e9,.125),number('scale_m','特征尺寸 m / Size',1e-8,1e4,.0001),
    {...number('fraction','域内相对位置 / Fraction',0,1,.01),type:'range'},
    ...(['bspline','rational-quadratic'].includes(input.family)?[number('weight','中间权重 / Weight',.01,10,.05)]:[]),
    ...(id==='curve-differentiation'?[number('arrow_scale','导数箭头倍率 / Arrow scale',.01,1,.01)]:[])];
  if(id==='project-parametric-plate')return [number('width_m','底板宽 m / Width',.4,2,.01),number('height_m','底板高 m / Height',.3,1.5,.01),
    number('thickness_m','厚度 m / Thickness',.01,.1,.001),number('slot_count','加工槽数 / Slots',1,4,1),
    number('border_fraction','边框比例 / Border',.1,.25,.01),number('slot_width_fraction','槽宽比例 / Slot width',.03,.08,.01)];
  if(id==='constraint-curve-weight')return [
    number('rise_m','中点高度 m / Rise',.25,1.6,.01),{key:'spline',type:'checkbox',label:'二次 NURBS / Quadratic NURBS'},
    ...controls.filter(c=>['method','iterations'].includes(c.key))];
  if(id==='constraint-normal-axis')return [
    number('tilt_rad','法向倾角 rad / Tilt',-1.45,1.45,.01),...controls.filter(c=>['method','iterations'].includes(c.key))];
  if(id==='constraint-curve-direction')return [
    number('angle_rad','切向角 rad / Angle',.25,1.35,.01),...controls.filter(c=>['method','iterations'].includes(c.key))];
  if(id==='constraint-equal-angle-points')return [
    number('reference_rad','基准夹角 rad / Reference',.3,2.5,.01),
    {key:'mirror',type:'checkbox',label:'镜像 / Mirror'},...controls.filter(c=>['method','iterations'].includes(c.key))];
  if(id==='constraint-curve-length-relation')return [
    number('radius_m','参考弧半径 m / Radius',.5,1.5,.01),number('ratio','弧长倍率 / Ratio',.5,2,.01),
    number('offset_m','长度差 m / Offset',-.25,.5,.01),...controls.filter(c=>['method','iterations'].includes(c.key))];
  if(id==='constraint-distance-relation-points')return [
    number('base_m','基准长度 m / Base',.6,1.5,.01),number('ratio','长度比 / Ratio',.5,2,.01),
    number('offset_m','长度差 m / Offset',-.25,.5,.01),...controls.filter(c=>['method','iterations'].includes(c.key))];
  if(id==='constraint-arc-sagitta-points'||id==='constraint-system-chord-sagitta')return [
    number('chord_m','弦长 m / Chord',.6,2,.01),number('sagitta_m','弓高 m / Sagitta',.25,1.5,.01),
    {...select('bulge','凸向 / Bulge',['up','down']),optionLabels:{up:'向上',down:'向下'}},
    ...(id==='constraint-arc-sagitta-points'?[]:[number('probe_x_m','查询点 X m / Probe X',-1.5,1.5,.01),number('probe_y_m','查询点 Y m / Probe Y',-1.5,1.5,.01)]),
    ...controls.filter(c=>['method','iterations'].includes(c.key))];
  if(id==='constraint-system-four-bar')return [{...number('drive_angle_rad','驱动角 rad / Drive angle',.3,1.3,.01),type:'range'},
    number('coupler_ratio','连杆长度比例 / Coupler ratio',2.5,3.8,.01),number('scale','基准长度 m / Base length',.25,4,.05)];
  if(id === 'integration') return [number('a','区间起点 / Start',-100,100,.1),number('b','区间终点 / End',-100,100,.1),
    number('intervals','梯形/Simpson 分区数（偶数） / Intervals',2,4096,2)];
  // 同名字段在不同内核具有不同预算，不能把通用上限硬套给无关案例。
  if (!id.startsWith('constraint-') && !id.startsWith('model-') && !id.startsWith('boolean-exact-')) return [];
  // 自由配对的两个曲线、连续阶次和切向关系必须能在同一组直接切换。
  const active=id==='constraint-curve-continuity' && input.curve_a
    ? controls.map(c=>c.key==='method'?{...c,advanced:true}:c) : controls;
  return active.filter(control => Object.hasOwn(input,control.key)
    && (control.key !== 'angle' || /(?:^|-)angle(?:-|$)|-arc-|rotated/.test(id))
    && (control.key !== 'method' || id.startsWith('constraint-'))
    && (control.key !== 'iterations' || id.startsWith('constraint-'))
    && (control.key !== 'cutters' || id === 'boolean-exact-cutters')
    && (control.key !== 'radius' || id === 'boolean-exact-cylinder')
    && (control.key !== 'relation' || id === 'boolean-exact-relations')
    && (control.key !== 'branch' || /(?:^|-)angle(?:-|$)|-arc-/.test(id))
    && (!['curve_a','curve_b'].includes(control.key) || id==='constraint-curve-continuity')
    && (control.key !== 'continuity' || id === 'constraint-curve-continuity')
    && (control.key !== 'side' || ['constraint-point-line-distance-points','constraint-parallel-distance-points','constraint-point-on-line-points','constraint-point-on-ray-points','constraint-midpoint-points'].includes(id))
    && (control.key !== 'mode' || ['constraint-circle-tangent','constraint-tangent-circles-points','constraint-equal-radius','constraint-concentric'].includes(id))
    && (control.key !== 'alignment' || ['constraint-curve-coincident','constraint-curve-tangent','constraint-curve-continuity'].includes(id))
    && (!['curve','fraction','solve_for'].includes(control.key) || id === 'constraint-point-on-curve'
      || (id==='constraint-curve-tangent' && control.key==='curve')
      || (id==='constraint-point-curve-distance' && control.key!=='solve_for'))
    && (control.key !== 'distance' || ['model-line-loop','model-patch-pull','model-scene-scope'].includes(id)))
    .map(control => control.key==='scale' && id==='constraint-system-rectangle' ? {...control,label:'初值尺度 / Initial scale'}
      : control.key==='curve' && id==='constraint-curve-tangent' ? {...control,label:'接头 / Join',options:['bezier','arc-line','arc-arc'],optionLabels:{bezier:'直线接贝塞尔','arc-line':'圆弧接直线','arc-arc':'圆弧接圆弧'}}
      : control.key==='curve' && id==='constraint-point-curve-distance' ? {...control,options:joinFamilies,optionLabels:joinNames}
      : control.key==='angle' && id.startsWith('constraint-arc-') && input.branch==='minor' ? {...control,max:Math.PI,step:.01}
      : control.key==='angle' && id.startsWith('constraint-arc-') && input.branch==='reflex' ? {...control,min:Math.PI,step:.01}
      : control.key==='angle' && id==='boolean-exact-rotated' ? {...control,max:1}
      : control.key==='scale' && id.startsWith('boolean-exact-') ? {...control,min:.5,max:2} : control);
}
