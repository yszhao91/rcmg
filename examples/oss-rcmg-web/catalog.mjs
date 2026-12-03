// 唯一 JSON 目录的只读投影；不在前端维护第二份状态或推断算法完成度。
const $=selector=>document.querySelector(selector);
const stageLabels={rust_compile:'原生编译',rust_native:'原生运行',wasm_compile:'WASM编译',wasm_run:'WASM运行',visual_interaction:'可视化',pages_online:'线上'};
const statusLabels={not_verified:'待验',passed:'通过',failed:'失败',blocked:'受阻',not_applicable:'不适用'};
const element=(tag,text,className)=>{const node=document.createElement(tag);node.textContent=text;if(className)node.className=className;return node;};
function sourceLink(source, exported) {
  const link=document.createElement('a');link.textContent='源码';
  const path=exported || source.path;
  link.href='https://github.com/yszhao91/rcmg/blob/HEAD/'+path.split('/').map(encodeURIComponent).join('/');
  return link;
}
function visualLink(path) {
  // catalog以站点根为基准；页面在demos/，只接受站点内相对入口。
  if(!/^demos\/[A-Za-z0-9_.\/#?=&-]+$/.test(path))throw new Error('目录包含非法演示URL');
  const link=document.createElement('a');link.href='./'+path.slice(6);link.textContent='打开可视化';return link;
}
try {
  const response=await fetch(document.querySelector('meta[name=rcmg-catalog]').content);
  if(!response.ok)throw new Error('目录 HTTP '+response.status);
  const catalog=await response.json();
  if(catalog.schema_version!==1||!Array.isArray(catalog.examples)||!Array.isArray(catalog.capability_groups))throw new Error('目录版本或结构不匹配');
  const ids=new Set();for(const item of catalog.examples){if(ids.has(item.id))throw new Error('重复示例ID');ids.add(item.id);}
  $('#build-checks pre').textContent=JSON.stringify(catalog.library_checks||{},null,2);
  const counts=[['示例',catalog.examples.length],['可视化已验',catalog.examples.filter(e=>e.checks.visual_interaction.status==='passed').length],
    ['线上已验',catalog.examples.filter(e=>e.checks.pages_online.status==='passed').length],['分类模块',catalog.capability_groups.length],
    ['缺直接示例模块',catalog.capability_groups.filter(g=>!g.example_ids.length).length]];
  for(const [label,count]of counts)$('#counts').append(element('p',`${label}：${count}`));
  const categories=[...new Set(catalog.examples.map(e=>e.category))];
  for(const category of categories){const option=element('option',category);option.value=category;$('#category').append(option);}
  const entries=[];
  for(const item of catalog.examples){
    const card=element('section','', 'catalog-card');card.dataset.example=item.id;
    card.append(element('h3',item.title),element('p',`${item.category} · ${item.modules.join(' / ')}`));
    if(item.description)card.append(element('p',item.description));
    const badges=element('div','','checks');
    for(const [stage,label]of Object.entries(stageLabels)){
      const check=item.checks[stage],badge=element('span',`${label}：${statusLabels[check.status]}`,'badge');
      badge.dataset.stage=stage;badge.dataset.state=check.status;badge.title=check.scope;badges.append(badge);
    }
    card.append(badges,element('p',item.web_adaptation||''));
    const links=element('p','');links.append(sourceLink(item.source,item.exported_source));
    if(item.visual_url){links.append(document.createTextNode(' · '),visualLink(item.visual_url));}
    card.append(links);
    const detail=document.createElement('details');detail.append(element('summary','阶段范围与验收依据'),element('pre',JSON.stringify(item.checks,null,2)));
    card.append(detail);$('#examples').append(card);
    entries.push({card,item,text:JSON.stringify(item).toLowerCase()});
  }
  for(const group of catalog.capability_groups){
    const card=document.createElement('article');card.dataset.module=group.id;
    card.append(element('h3',`${group.layer} · ${group.id}`),element('p',group.title),element('p','数据：'+group.data_structures),
      element('p','算法：'+group.algorithm_entrypoints),element('p',group.gap||`关联 ${group.example_ids.length} 个直接示例`),sourceLink(group.source));
    $('#modules').append(card);
  }
  function filter(){
    let visible=0;const text=$('#search').value.trim().toLowerCase(),category=$('#category').value,stage=$('#stage').value;
    for(const {card,item,text:search}of entries){
      const matches=(!text||search.includes(text))&&(!category||item.category===category)&&(!stage||
        (stage==='pending'?item.checks.visual_interaction.status!=='passed':item.checks[stage].status==='passed'));
      card.hidden=!matches;if(matches)visible++;
    }
    $('#visible-count').textContent=`显示 ${visible} / ${entries.length} 个示例`;
    document.querySelectorAll('[data-module]').forEach(card=>{card.hidden=!!text&&!card.textContent.toLowerCase().includes(text);});
  }
  for(const selector of ['#search','#category','#stage'])$(selector).addEventListener('input',filter);
  filter();$('#status').textContent=`目录更新日期 ${catalog.updated}；完整验收范围可展开每个示例查看。`;
  document.documentElement.dataset.catalog='loaded';
}catch(error){$('#status').textContent='目录加载失败：'+error;document.documentElement.dataset.catalog='failed';}
