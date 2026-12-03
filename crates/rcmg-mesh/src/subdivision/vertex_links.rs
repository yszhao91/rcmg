//! Loop与Catmull–Clark共用的顶点一环连通性规则。
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec,
    vec::Vec,
};

// 多边形允许合法的二价内部顶点；两个面的同端点link必须保留重数。
type VertexLink = BTreeMap<usize, Vec<usize>>;

pub(super) fn add_link(links: &mut [VertexLink], vertex: usize, first: usize, second: usize) {
    links[vertex].entry(first).or_default().push(second);
    links[vertex].entry(second).or_default().push(first);
}

pub(super) fn validate_vertex_links(
    links: &[VertexLink],
    boundary_neighbors: &[Vec<usize>],
) -> Result<(), usize> {
    for (vertex, link) in links.iter().enumerate() {
        if link.is_empty() {
            continue;
        }
        let boundary = &boundary_neighbors[vertex];
        if !boundary.is_empty() && boundary.len() != 2 {
            return Err(vertex);
        }
        let mut degree_one = BTreeSet::new();
        for (neighbor, adjacent) in link {
            let degree = adjacent.len();
            match (boundary.is_empty(), degree) {
                (true, 2) | (false, 2) => {}
                (false, 1) => {
                    degree_one.insert(*neighbor);
                }
                _ => return Err(vertex),
            }
        }
        if (boundary.is_empty() && !degree_one.is_empty())
            || (!boundary.is_empty()
                && (degree_one.len() != 2
                    || boundary
                        .iter()
                        .any(|neighbor| !degree_one.contains(neighbor))))
        {
            return Err(vertex);
        }
        if !link_is_connected(link) {
            return Err(vertex);
        }
    }
    Ok(())
}

fn link_is_connected(link: &VertexLink) -> bool {
    let Some(start) = link.keys().next().copied() else {
        return true;
    };
    let mut pending = vec![start];
    let mut visited = BTreeSet::new();
    while let Some(current) = pending.pop() {
        if !visited.insert(current) {
            continue;
        }
        if let Some(neighbors) = link.get(&current) {
            for neighbor in neighbors {
                if !visited.contains(neighbor) {
                    pending.push(*neighbor);
                }
            }
        }
    }
    visited.len() == link.len()
}
