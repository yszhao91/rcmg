// 解释真实Owner回执；不在网页实现IK或伪造收敛。
export const robotGuide={
 question:'改变目标和初值，机械臂能否真正到达？ / Position inverse kinematics',
 observe:'灰线是初始姿态，绿线是实际求解姿态，红十字是目标。结果只有真实FK位置误差小于容差才成功；不只看迭代器的收敛标志。',
 experiment:'先拖动目标X/Y，再修改初始角度。比较同一(2,0)目标的直臂奇异初值与弯曲初值。3m目标超过2.5m外部可达界；其它未收敛不代表无解。位置IK不约束末端姿态，也不处理碰撞或关节限位。'
};
export function robotControls(){return [
 {key:'target_x_m',label:'目标 X m / Target X',type:'number',min:-3,max:3,step:.05},
 {key:'target_y_m',label:'目标 Y m / Target Y',type:'number',min:-3,max:3,step:.05},
 {key:'max_iterations',label:'迭代预算 / Iteration budget',type:'number',min:1,max:400,step:1,advanced:true},
 {key:'tolerance_m',label:'位置容差 m / Position tolerance',type:'number',min:1e-9,max:.01,step:1e-6,advanced:true},
 {key:'initial_damping',label:'LM初始阻尼 / Initial damping',type:'number',min:0,max:10,step:.01,advanced:true}
];}
export function robotFacts(s){return [
 {label:'真实位置结果 / Position',value:s.status==='converged'?'到达 / Reached':'未收敛 / Unresolved'},
 {label:'位置误差 m / Residual',value:s.position_residual_m===null?'无已验解 / No verified solution':s.position_residual_m.toExponential(3)},
 {label:'初始误差 m / Initial residual',value:Number(s.initial_residual_m.toPrecision(5))},
 {label:'外部可达界 / Outer bound',value:s.outside_outer_reach?'目标超界 / Outside':`半径 ${s.outer_reach_m} m（内部不保证可达）`}
];}
