#![doc = include_str!("README.md")]

use crate::{Error, Result, json_formatter};
use regex::Regex;
use serde::Deserialize;
use serde_json::Value;
use std::sync::LazyLock;

/// In PostgreSQL EXPLAIN ANALYZE, actual rows are a per-loop average.
#[derive(Debug, Deserialize, PartialEq)]
pub struct PlanNode {
    #[serde(rename = "Node Type")]
    pub operation: String,
    #[serde(rename = "Relation Name")]
    pub relation: Option<String>,
    #[serde(rename = "Plan Rows")]
    pub estimated: Option<f64>,
    #[serde(rename = "Actual Rows")]
    pub actual: Option<f64>,
    #[serde(rename = "Actual Loops")]
    pub loops: Option<u64>,
}

impl PlanNode {
    pub fn produced_rows(&self) -> Option<f64> {
        Some(self.actual? * self.loops? as f64)
    }

    /// Compare like units. A zero estimate or an unexecuted node has no useful ratio.
    pub fn estimate_ratio(&self) -> Option<f64> {
        let estimate = self.estimated?;
        if estimate == 0.0 || self.loops == Some(0) {
            return None;
        }
        Some(self.actual? / estimate)
    }
}

fn collect(node: &mut Value, output: &mut Vec<PlanNode>) -> Result<()> {
    let object = node
        .as_object_mut()
        .ok_or_else(|| Error::invalid("expected a plan node"))?;
    let children = object.remove("Plans");
    let metrics: PlanNode = serde_json::from_value(node.take())?;
    if metrics.operation.is_empty()
        || [metrics.estimated, metrics.actual]
            .into_iter()
            .flatten()
            .any(|v| !v.is_finite() || v < 0.0)
    {
        return Err(Error::invalid("invalid plan metrics"));
    }
    output.push(metrics);
    if let Some(mut children) = children {
        for child in children
            .as_array_mut()
            .ok_or_else(|| Error::invalid("expected an array of child plans"))?
        {
            collect(child, output)?;
        }
    }
    Ok(())
}

/// Read a JSON EXPLAIN response or common English plain-text plan rows.
pub fn explain(source: &str) -> Result<Vec<PlanNode>> {
    let input = source.trim();
    if input.len() > 8_000_000 {
        return Err(Error::invalid("plan exceeds 8 MB"));
    }
    let mut nodes = Vec::new();
    if input.starts_with(['[', '{']) {
        match json_formatter::parse(input)? {
            Value::Array(mut statements) => {
                for statement in &mut statements {
                    let plan = statement
                        .get_mut("Plan")
                        .ok_or_else(|| Error::invalid("missing Plan"))?;
                    collect(plan, &mut nodes)?;
                }
            }
            mut root => {
                if let Some(plan) = root.get_mut("Plan") {
                    collect(plan, &mut nodes)?;
                } else {
                    collect(&mut root, &mut nodes)?;
                }
            }
        }
    } else {
        for line in input.lines() {
            if let Some(node) = plain_node(line)? {
                nodes.push(node);
            }
        }
    }
    if nodes.is_empty() {
        return Err(Error::invalid("no EXPLAIN plan nodes found"));
    }
    Ok(nodes)
}

fn plain_node(line: &str) -> Result<Option<PlanNode>> {
    static PLAN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^\s*(?:->\s*)?(.+?)\s+\(cost=[^)]*?rows=([0-9]+)[^)]*\)").unwrap()
    });
    static ACTUAL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\(actual [^)]*?rows=([0-9.]+) loops=([0-9]+)\)").unwrap());
    let Some(captures) = PLAN.captures(line) else {
        return Ok(None);
    };
    let label = &captures[1];
    let (operation, relation) = match label.split_once(" on ") {
        Some((op, name)) => (op, Some(name.to_owned())),
        None => (label, None),
    };
    let number = |s: &str| {
        s.parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .ok_or_else(|| Error::invalid("invalid plan row count"))
    };
    let (actual, loops) = if let Some(metrics) = ACTUAL.captures(line) {
        let loops = metrics[2]
            .parse()
            .map_err(|_| Error::invalid("invalid loops"))?;
        (Some(number(&metrics[1])?), Some(loops))
    } else if line.contains("(never executed)") {
        (None, Some(0))
    } else {
        (None, None)
    };
    Ok(Some(PlanNode {
        operation: operation.to_owned(),
        relation,
        estimated: Some(number(&captures[2])?),
        actual,
        loops,
    }))
}

#[derive(Debug, PartialEq, Eq)]
pub struct Queue {
    pub arrivals: u64,
    pub occupied: u64,
    pub waiting_for_pool: u64,
}

/// Model a period during which all arriving requests need a blocked relation.
/// Supply the connections still available to these arrivals, after existing sessions.
pub fn lock_queue(rps: u32, blocked_ms: u32, free_connections: u32) -> Queue {
    let arrivals = (u64::from(rps) * u64::from(blocked_ms)).div_ceil(1000);
    let occupied = arrivals.min(u64::from(free_connections));
    Queue {
        arrivals,
        occupied,
        waiting_for_pool: arrivals - occupied,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_nested_plans_missing_timings_and_zero_loops() {
        let nodes = explain(
            r#"[{"Plan":{"Node Type":"Limit","Plans":[
            {"Node Type":"Seq Scan","Relation Name":"orders","Actual Rows":1,"Actual Loops":3},
            {"Node Type":"Sort","Plan Rows":1,"Actual Rows":0,"Actual Loops":0}]}}]"#,
        )
        .unwrap();
        assert_eq!(nodes.len(), 3);
        assert_eq!(nodes[1].produced_rows(), Some(3.0));
        assert_eq!(nodes[2].estimate_ratio(), None);
        assert!(explain("[]").is_err());
        assert!(explain("Execution Time: 40 ms").is_err());
        assert!(explain(r#"{"Node Type":"Scan","Plan Rows":-5}"#).is_err());
        assert_eq!(lock_queue(9, 1, 0).waiting_for_pool, 1);
    }

    #[test]
    fn reads_plain_plan() {
        let source = "Sort  (cost=10..20 rows=12 width=64)\n ->  Seq Scan on orders  (cost=0.00..950.00 rows=1200 width=64) (actual time=0.12..165.00 rows=45000 loops=1)";
        let nodes = explain(source).unwrap();
        assert_eq!(nodes[0].actual, None);
        assert_eq!(nodes[1].relation.as_deref(), Some("orders"));
        assert_eq!(nodes[1].estimate_ratio(), Some(37.5));
    }
}
