// 可复现输入熵来自平台SHA-256；只生成调试数据，不实现随机算法内核。
export async function seedWords(id,seed,count=64){
 if(!Number.isInteger(seed)||seed<0||seed>0xffffffff)throw new Error('Seed must be a u32');
 if(!Number.isInteger(count)||count<0||count>8192)throw new Error('Input generation budget exceeded');
 const result=[];
 for(let block=0;result.length<count;block++){
  const digest=await globalThis.crypto.subtle.digest('SHA-256',new TextEncoder().encode(`rcmg-example-input-v1:${id}:${seed}:${block}`));
  const words=new DataView(digest);
  for(let offset=0;offset<32&&result.length<count;offset+=4)result.push(words.getUint32(offset,true)/4294967296);
 }
 return result;
}
