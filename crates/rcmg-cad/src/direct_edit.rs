//! 稳定语义面驱动的网格直接编辑内核。

extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_linalg::{NormalEquation3Options, solve_normal_equations_3};

/// 一个可直接编辑的语义面。
#[derive(Debug, Clone, PartialEq)]
pub struct DirectEditFace {
    /// 输入三角形索引。
    pub triangles: Vec<usize>,
    /// 面的外向单位法向。
    pub normal: XYZ<f32>,
}

/// 直接编辑后的网格和诊断。
#[derive(Debug, Clone, PartialEq)]
pub struct DirectEditResult {
    /// 输出顶点。
    pub vertices: Vec<XYZ<f32>>,
    /// 输出三角形。
    pub faces: Vec<[usize; 3]>,
    /// 实际移动的顶点数。
    pub moved_vertex_count: usize,
    /// 删除的输入三角形数。
    pub deleted_triangle_count: usize,
    /// 修补新增的三角形数。
    pub healed_triangle_count: usize,
}

/// 沿各自法向偏移选定语义面，同时保持相邻未选面的原平面约束。
pub fn offset_mesh_faces(
    vertices: &[XYZ<f32>], faces: &[[usize; 3]], semantic: &[DirectEditFace], selected: &[usize], distance: f32,
) -> Result<DirectEditResult, &'static str> {
    validate(vertices, faces, semantic, selected)?;
    if !distance.is_finite() || distance.abs() <= 1.0e-7 { return Err("偏移距离必须是非零有限数"); }
    let vertex_groups = vertex_groups(faces, semantic);
    let selected_set = selected.iter().copied().collect::<BTreeSet<_>>();
    let mut output = vertices.to_vec(); let mut moved = 0;
    for (vertex, groups) in vertex_groups.iter().enumerate() {
        if !groups.iter().any(|group| selected_set.contains(group)) { continue; }
        let equations = groups.iter().map(|group| (semantic[*group].normal, if selected_set.contains(group) { distance } else { 0.0 })).collect::<Vec<_>>();
        let delta = solve(&equations).ok_or("偏移面约束退化")?; output[vertex] += delta; moved += 1;
    }
    Ok(result(output, faces.to_vec(), moved, 0, 0))
}

/// 将选定语义面的全部控制顶点平移，邻接三角形随共享顶点连续变形。
pub fn move_mesh_faces(
    vertices: &[XYZ<f32>], faces: &[[usize; 3]], semantic: &[DirectEditFace], selected: &[usize], translation: XYZ<f32>,
) -> Result<DirectEditResult, &'static str> {
    validate(vertices, faces, semantic, selected)?;
    if ![translation.x,translation.y,translation.z].into_iter().all(f32::is_finite) || dot(translation,translation) <= 1.0e-14 { return Err("移动向量必须是非零有限向量"); }
    let mut targets=BTreeSet::new();for &group in selected{for &triangle in &semantic[group].triangles{targets.extend(faces[triangle]);}}
    let mut output=vertices.to_vec();for &vertex in &targets{output[vertex]+=translation;}
    Ok(result(output,faces.to_vec(),targets.len(),0,0))
}

/// 删除选定语义面；`heal` 为真时按每个边界环生成定向修补面。
pub fn delete_mesh_faces(
    vertices:&[XYZ<f32>],faces:&[[usize;3]],semantic:&[DirectEditFace],selected:&[usize],heal:bool,
) -> Result<DirectEditResult,&'static str>{
    validate(vertices,faces,semantic,selected)?;let removed=selected.iter().flat_map(|group|semantic[*group].triangles.iter().copied()).collect::<BTreeSet<_>>();
    let mut output_faces=faces.iter().enumerate().filter_map(|(index,face)|(!removed.contains(&index)).then_some(*face)).collect::<Vec<_>>();if !heal{return Ok(result(vertices.to_vec(),output_faces,0,removed.len(),0));}
    let mut usage=BTreeMap::<(usize,usize),(Option<(usize,usize)>,bool)>::new();for(index,face)in faces.iter().enumerate(){for edge in [(face[0],face[1]),(face[1],face[2]),(face[2],face[0])]{let key=canonical(edge.0,edge.1);let entry=usage.entry(key).or_insert((None,false));if removed.contains(&index){entry.0=Some(edge);}else{entry.1=true;}}}
    let boundary=usage.values().filter_map(|(removed_edge,kept)|(*kept).then_some(*removed_edge).flatten()).collect::<Vec<_>>();let loops=trace_loops(&boundary)?;let desired=unit(selected.iter().fold(XYZ::new(0.0,0.0,0.0),|sum,index|sum+semantic[*index].normal)).ok_or("删除面平均法向退化")?;
    let mut output_vertices=vertices.to_vec();let before=output_faces.len();for ring in loops{let center=ring.iter().fold(XYZ::new(0.0,0.0,0.0),|sum,index|sum+vertices[*index])*(1.0/ring.len()as f32);let center_index=output_vertices.len();output_vertices.push(center);for index in 0..ring.len(){let next=(index+1)%ring.len();output_faces.push(orient([center_index,ring[index],ring[next]],&output_vertices,desired));}}
    let healed_triangle_count = output_faces.len() - before;
    Ok(result(output_vertices,output_faces,0,removed.len(),healed_triangle_count))
}

fn validate(vertices:&[XYZ<f32>],faces:&[[usize;3]],semantic:&[DirectEditFace],selected:&[usize])->Result<(),&'static str>{if vertices.is_empty()||faces.is_empty()||selected.is_empty()||selected.iter().any(|index|*index>=semantic.len())||faces.iter().flatten().any(|index|*index>=vertices.len())||semantic.iter().flat_map(|face|&face.triangles).any(|index|*index>=faces.len()){Err("直接编辑输入或引用无效")}else{Ok(())}}
fn vertex_groups(faces:&[[usize;3]],semantic:&[DirectEditFace])->Vec<Vec<usize>>{let count=faces.iter().flatten().copied().max().map_or(0,|value|value+1);let mut output=vec![Vec::new();count];for(group,face)in semantic.iter().enumerate(){for &triangle in &face.triangles{for vertex in faces[triangle]{if !output[vertex].contains(&group){output[vertex].push(group);}}}}output}
fn solve(equations:&[(XYZ<f32>,f32)])->Option<XYZ<f32>>{let constraints=equations.iter().map(|(normal,distance)|([normal.x,normal.y,normal.z],*distance)).collect::<Vec<_>>();let report=solve_normal_equations_3(&constraints,NormalEquation3Options{diagonal_regularization:1.0e-7,pivot_tolerance:1.0e-12}).ok()?;Some(XYZ::new(report.solution[0],report.solution[1],report.solution[2]))}
fn trace_loops(edges:&[(usize,usize)])->Result<Vec<Vec<usize>>,&'static str>{let mut adjacency=BTreeMap::<usize,Vec<usize>>::new();for&(a,b)in edges{adjacency.entry(a).or_default().push(b);adjacency.entry(b).or_default().push(a);}if adjacency.values().any(|items|items.len()!=2){return Err("删除面边界不是闭合流形环");}let mut unused=edges.iter().map(|edge|canonical(edge.0,edge.1)).collect::<BTreeSet<_>>();let mut output=Vec::new();while let Some(&(start,next))=unused.iter().next(){unused.remove(&canonical(start,next));let mut ring=vec![start];let(mut previous,mut current)=(start,next);while current!=start{ring.push(current);let candidate=*adjacency[&current].iter().find(|value|**value!=previous).ok_or("删除面边界断裂")?;unused.remove(&canonical(current,candidate));previous=current;current=candidate;if ring.len()>edges.len()+1{return Err("删除面边界循环异常");}}if ring.len()<3{return Err("删除面修补环退化");}output.push(ring);}Ok(output)}
fn result(vertices:Vec<XYZ<f32>>,faces:Vec<[usize;3]>,moved_vertex_count:usize,deleted_triangle_count:usize,healed_triangle_count:usize)->DirectEditResult{DirectEditResult{vertices,faces,moved_vertex_count,deleted_triangle_count,healed_triangle_count}}fn canonical(a:usize,b:usize)->(usize,usize){if a<=b{(a,b)}else{(b,a)}}fn dot(a:XYZ<f32>,b:XYZ<f32>)->f32{a.x*b.x+a.y*b.y+a.z*b.z}fn cross(a:XYZ<f32>,b:XYZ<f32>)->XYZ<f32>{XYZ::new(a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x)}fn unit(value:XYZ<f32>)->Option<XYZ<f32>>{let length=dot(value,value).sqrt();(length>1.0e-8).then(||value*(1.0/length))}fn orient(mut face:[usize;3],vertices:&[XYZ<f32>],desired:XYZ<f32>)->[usize;3]{if dot(cross(vertices[face[1]]-vertices[face[0]],vertices[face[2]]-vertices[face[0]]),desired)<0.0{face.swap(1,2);}face}
