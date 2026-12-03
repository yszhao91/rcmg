use super::input;
use crate::model::*;
use rcmg::core::graph::{SegmentTreeSchedule, SegmentTreeScheduleVisitor};
use serde_json::{Value, json};

struct Visit {
    active: Vec<usize>,
    states: Vec<Vec<usize>>,
}
impl SegmentTreeScheduleVisitor<usize> for Visit {
    type Checkpoint = usize;
    type Error = core::convert::Infallible;
    fn checkpoint(&mut self) -> usize {
        self.active.len()
    }
    fn apply(&mut self, value: &usize) -> Result<(), Self::Error> {
        self.active.push(*value);
        Ok(())
    }
    fn visit_leaf(&mut self, index: usize) -> Result<(), Self::Error> {
        self.states[index] = self.active.clone();
        Ok(())
    }
    fn rollback(&mut self, checkpoint: usize) -> Result<(), Self::Error> {
        self.active.truncate(checkpoint);
        Ok(())
    }
}
/// 半开区间经原时间段树分派；实际叶状态由原遍历和回滚驱动。
pub fn schedule(v: &Value) -> Result<Output, String> {
    let n = count(v, "domain", 2, 32)?;
    let entries = input::rows(v, "intervals", 3)?;
    let mut tree = SegmentTreeSchedule::new(n).map_err(|e| format!("{e:?}"))?;
    for row in entries {
        tree.insert(
            input::index(&row[0], n)?..input::index(&row[1], n)?,
            input::index(&row[2], 100)?,
        )
        .map_err(|e| format!("{e:?}"))?;
    }
    let mut visitor = Visit {
        active: vec![],
        states: vec![vec![]; n],
    };
    tree.traverse(&mut visitor).map_err(|e| format!("{e:?}"))?;
    let points = visitor
        .states
        .iter()
        .enumerate()
        .map(|(i, s)| [i as f64, s.len() as f64, 0.])
        .collect();
    Ok(Output::plot(
        json!({"states":visitor.states,"items":tree.item_count(),"state_after_traversal":visitor.active,"interval_convention":"[start,end)"}),
        vec![line(points, "#148563")],
    ))
}
