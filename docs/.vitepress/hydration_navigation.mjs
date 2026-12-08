// 初始SSR文档尚未接管时保留原生链接导航，避免竞争的SPA加载替换待接管页面。
export function guardHydrationNavigation(router,{currentHref,navigate}){
 const previous=router.onBeforeRouteChange;let first=true,hydrated=false;
 const guard=async href=>{
  const initial=first;first=false;
  if(await previous?.call(router,href)===false)return false;
  if(!initial&&!hydrated){
   const current=new URL(currentHref()),target=new URL(href,current);
   if(target.href!==current.href){navigate(target.href);return false;}
  }
 };
 router.onBeforeRouteChange=guard;
 return ()=>{
  hydrated=true;
  // 不覆盖后来安装的路由职责；正常热路径恢复原来的钩子。
  if(router.onBeforeRouteChange===guard)router.onBeforeRouteChange=previous;
 };
}
