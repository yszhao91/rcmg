// 只消费Topo原角色标记；不能靠坐标、角度或线段方向猜测并隐藏真实棱线。
export function displayedScene(scene,{partitions=false,seams=false,joins=false}={}){
 return {...scene,lines:scene.lines.filter(line=>(partitions||!line.surface_partition)&&(seams||!line.parameter_seam)&&(joins||!line.tangent_join))};
}
