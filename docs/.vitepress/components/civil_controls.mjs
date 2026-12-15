// 仅描述输入域。几何关联与截面尺寸由 CAD 核验和求解。
export function civilControls(id,input,number,select){
  if(id==='civil-railway')return [
    number('height_m','墩高 m / Pier height',5,14,.1),
    number('body_width_m','墩身横宽 m / Width',5.6,6.6,.05),
    number('body_depth_m','墩身纵厚 m / Depth',1.8,2.4,.05),
    number('transition_m','内凹弧段高 m / Flare height',2.4,4.3,.05),
    number('pad_spacing_m','垫石轴距 m / Plinth spacing',4.2,5,.05),
    number('pile_stub_m','桩段展示长度 m / Pile stubs',0,5,.05)];
  if(id==='civil-portal')return [
    {...select('portal_type','洞门形式 / Portal',['oblique','three_center','twin','facade','ribbed','wing']),optionLabels:{oblique:'斜切式三心拱',three_center:'直切式三心拱',twin:'双洞连拱端墙',facade:'单洞檐口端墙',ribbed:'明洞加强肋',wing:'单洞翼墙'}},
    ...(['oblique','three_center'].includes(input.portal_type)?[number('shoulder_ratio','肩弧半径 / 半净宽',.35,.8,.01)]:[]),
    ...(input.portal_type==='oblique'?[number('cut_slope','退距 / 高度',.15,.85,.01)]:[]),
    number('clear_width_m','净宽 m / Clear width',5,14,.1),number('wall_height_m','起拱高度 m / Spring height',2,6,.1),
    number('lining_m','衬砌厚度 m / Lining',.25,.85,.05),number('length_m','洞身长度 m / Length',3,12,.1),
    number('collar_m','端环加厚 m / Collar',.2,.7,.05)];
  if(id==='civil-pier'||id==='civil-viaduct')return [
    {...select('pier_type','墩型 / Pier',['trestle','hammerhead','v_frame','twin']),optionLabels:{trestle:'双柱系梁墩',hammerhead:'花瓶形独柱墩',v_frame:'V 形分叉墩',twin:'双柱墩'}},
    ...(id==='civil-viaduct'?[
      {...select('bridge_type','上部结构 / Superstructure',['through_arch','truss','box_girder','girder']),optionLabels:{through_arch:'下承式拱桥',truss:'双侧桁架桥',box_girder:'双室箱梁桥',girder:'工字梁桥'}},
      ...(['through_arch','truss'].includes(input.bridge_type)?[number('rise_ratio','矢跨比或桁高跨比 / Rise ratio',.16,.35,.01)]:[]),
      number('span_count','跨数 / Spans',1,3,1),number('span_m','跨径 m / Span',8,22,.1)]:[]),
    number('column_spacing_m','外支座轴距 m / Spacing',3,7,.1),number('height_m','墩高 m / Height',3,10,.1),
    number('shaft_m',input.pier_type==='v_frame'?'斜腿名义宽 m / Leg':'圆端直径 m / Diameter',.7,1.5,.05),
    ...(input.pier_type==='hammerhead'?[number('shaft_flat_m','中间直段 m / Flat',.5,1.8,.05),number('flare_m','每侧展开量 m / Flare',.35,1.2,.01)]:[]),
    number('overhang_m','柱轴外悬挑 m / Overhang',1.4,3,.1),
    number('cap_depth_m','盖梁高度 m / Cap depth',.7,1.6,.05)];
  return [];
}
