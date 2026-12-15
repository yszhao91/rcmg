// 只保存成功生成的参数。失败、撤销中断和过期回执不能改变当前位置。
export function slotHistory(limit=32){
  const entries=[];
  let index=-1;
  return {
    get undo(){return index>0;},
    get redo(){return index+1<entries.length;},
    get current(){return entries[index];},
    adjacent(step){return Math.abs(step)===1 ? entries[index+step] : undefined;},
    accept(snapshot,step=0){
      if(step){
        if(this.adjacent(step)!==snapshot)throw new Error('目标版本已经变化');
        index+=step;
        return;
      }
      if(snapshot===this.current)return;
      entries.splice(index+1);
      entries.push(snapshot);
      if(entries.length>limit)entries.shift();
      index=entries.length-1;
    },
  };
}
