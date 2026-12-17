// 仅暴露预设实际消费的参数。自定义折线和环按 MCP 数组合同提供。
export function sweepControls(formalId,input,number,select){
  if(formalId==='cad-sweep')return [
    {...select('join','外角连接 / Join',['round','square','bevel','miter']),optionLabels:{round:'圆角 Round',square:'等距方切 Square',bevel:'直切 Bevel',miter:'尖角 Miter'}},
    number('turn_deg','转向角（°） / Turn',-130,130,1),number('wall_m','壁厚（m） / Wall',.15,.9,.01),
    ...(input.join==='round'?[number('arc_tolerance_m','外弧弦高（m） / Chord error',.0001,.1,.0001)]:[]),
    ...(input.join==='miter'?[number('miter_limit','尖长比上限 / Miter limit',1,8,.1)]:[]),
  ];
  return [
    {...select('mode','转角 / Corner',['round','fillet','mixed','square','bevel','miter']),optionLabels:{
      round:'外圆角 Round Join',fillet:'相切弯道 Fillet Sweep',mixed:'混合 Round + Fillet',square:'等距方切 Square',bevel:'直切 Bevel',miter:'尖角 Miter'
    }},
    number('rise_m','末段抬升（m） / Rise',3,8,.1),number('wall_m','壁厚（m） / Wall',.15,.9,.01),
    ...(['fillet','mixed'].includes(input.mode)?[number('radius_m','中心线半径（m） / Radius',4,6,.1)]:[]),
    ...(input.mode==='miter'?[number('miter_limit','尖长比上限 / Miter limit',1,8,.1)]:[]),
  ];
}
