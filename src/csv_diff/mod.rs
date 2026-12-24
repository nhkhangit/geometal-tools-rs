#![doc = include_str!("README.md")]

use crate::{Error, Result, csv_json::Table};
use std::collections::BTreeMap;

/// Data rows are one-based. Unchanged rows contribute only to the count.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report<'a> {
    pub added: BTreeMap<&'a str, usize>,
    pub removed: BTreeMap<&'a str, usize>,
    pub changed: BTreeMap<&'a str, RowEdit<'a>>,
    pub unchanged: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct RowEdit<'a> {
    pub old_row: usize,
    pub new_row: usize,
    /// Header -> (previous value, current value).
    pub fields: BTreeMap<&'a str, (&'a str, &'a str)>,
}

fn index<'a>(table: &'a Table, key: &str, side: &str) -> Result<BTreeMap<&'a str, usize>> {
    let key_column = table.column(key)?;
    let mut map = BTreeMap::new();
    for (row, values) in table.rows().iter().enumerate() {
        let id = values[key_column].as_str();
        if id.trim().is_empty() {
            return Err(Error::invalid(format!(
                "{side}: empty key in row {}",
                row + 1
            )));
        }
        if let Some(first) = map.insert(id, row) {
            return Err(Error::invalid(format!(
                "{side}: duplicate key in rows {} and {}",
                first + 1,
                row + 1
            )));
        }
    }
    Ok(map)
}

/// Align both schemas by header, then join by exact key. Results borrow the two tables.
pub fn compare<'a>(old: &'a Table, new: &'a Table, key: &str) -> Result<Report<'a>> {
    if old.headers().len() != new.headers().len() {
        return Err(Error::invalid("different CSV schemas"));
    }
    let offsets = old
        .headers()
        .iter()
        .map(|name| new.column(name))
        .collect::<Result<Vec<_>>>()?;
    let left = index(old, key, "before")?;
    let mut right = index(new, key, "after")?;
    let mut report = Report::default();
    for (id, i) in left {
        let Some(j) = right.remove(id) else {
            report.removed.insert(id, i + 1);
            continue;
        };
        let mut fields = BTreeMap::new();
        for (col, &other) in offsets.iter().enumerate() {
            let before = old.rows()[i][col].as_str();
            let after = new.rows()[j][other].as_str();
            if before != after {
                fields.insert(old.headers()[col].as_str(), (before, after));
            }
        }
        if fields.is_empty() {
            report.unchanged += 1;
        } else {
            report.changed.insert(
                id,
                RowEdit {
                    old_row: i + 1,
                    new_row: j + 1,
                    fields,
                },
            );
        }
    }
    report.added = right.into_iter().map(|(key, row)| (key, row + 1)).collect();
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::csv_json::Delimiter::Comma;

    #[test]
    fn refuses_ambiguous_joins_and_accepts_header_only_snapshot() {
        let empty = Table::from_csv("id,value", Comma).unwrap();
        for before in ["id,value\n,0", "id,value\n1,0\n1,1", "id,wrong\n1,0"] {
            let bad = Table::from_csv(before, Comma).unwrap();
            assert!(compare(&bad, &empty, "id").is_err());
            assert!(compare(&empty, &bad, "id").is_err());
        }
        let old = Table::from_csv("id,value\nX,1", Comma).unwrap();
        assert_eq!(compare(&old, &empty, "id").unwrap().removed["X"], 1);
    }
}
