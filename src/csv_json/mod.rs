#![doc = include_str!("README.md")]

use crate::{Error, Result, json_formatter};
use csv::{ReaderBuilder, WriterBuilder};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug)]
pub enum Delimiter {
    Comma,
    Tab,
    Semicolon,
}

impl Delimiter {
    fn byte(self) -> u8 {
        match self {
            Self::Comma => b',',
            Self::Tab => b'\t',
            Self::Semicolon => b';',
        }
    }

    /// Count delimiters outside quotes on the first logical record.
    pub fn detect(source: &str) -> Self {
        let mut quoted = false;
        let mut counts = [0; 3];
        for b in source.bytes() {
            match b {
                b'"' => quoted = !quoted,
                b'\r' | b'\n' if !quoted => break,
                b',' if !quoted => counts[0] += 1,
                b'\t' if !quoted => counts[1] += 1,
                b';' if !quoted => counts[2] += 1,
                _ => {}
            }
        }
        if counts[1] > counts[0] && counts[1] >= counts[2] {
            Self::Tab
        } else if counts[2] > counts[0] {
            Self::Semicolon
        } else {
            Self::Comma
        }
    }
}

/// A rectangular table with unique non-blank headers. Cell values stay textual.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
}

/// Data rows are numbered from 1, excluding the header.
#[derive(Debug, PartialEq, Eq)]
pub struct Profile {
    pub blanks: Vec<usize>,
    /// Each pair holds the first appearance and a later repetition.
    pub repeats: Vec<(usize, usize)>,
    pub distinct: usize,
}

fn check_size(columns: usize, rows: usize) -> Result<()> {
    if !(1..=200).contains(&columns) || rows > 50_000 || rows * columns > 100_000 {
        return Err(Error::invalid(
            "expected 1–200 columns, up to 50000 rows and 100000 cells",
        ));
    }
    Ok(())
}

fn cell(value: Option<&Value>) -> Result<String> {
    match value {
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::String(s)) => Ok(s.clone()),
        Some(v @ (Value::Number(_) | Value::Bool(_))) => Ok(v.to_string()),
        _ => Err(Error::invalid(
            "flatten nested objects and arrays before CSV export",
        )),
    }
}

impl Table {
    pub fn from_csv(text: &str, delimiter: Delimiter) -> Result<Self> {
        if text.len() > 8_000_000 {
            return Err(Error::invalid("CSV exceeds 8 MB"));
        }
        let mut reader = ReaderBuilder::new()
            .delimiter(delimiter.byte())
            .from_reader(text.as_bytes());
        let headers: Vec<_> = reader.headers()?.iter().map(str::to_owned).collect();
        check_size(headers.len(), 0)?;
        let mut seen = HashSet::new();
        if headers
            .iter()
            .any(|h| h.trim().is_empty() || !seen.insert(h))
        {
            return Err(Error::invalid("blank or duplicate CSV header"));
        }
        let mut rows = Vec::new();
        for item in reader.records() {
            check_size(headers.len(), rows.len() + 1)?;
            rows.push(item?.iter().map(str::to_owned).collect());
        }
        Ok(Self { headers, rows })
    }

    /// Union of fields in first-seen order. Null and missing values map to empty cells.
    pub fn from_json(source: &str) -> Result<Self> {
        let document = json_formatter::parse(source)?;
        let records = document
            .as_array()
            .filter(|records| !records.is_empty())
            .ok_or_else(|| Error::invalid("expected a non-empty array of records"))?;
        let mut headers = Vec::new();
        let mut seen = HashSet::new();
        for record in records {
            let fields = record
                .as_object()
                .ok_or_else(|| Error::invalid("each row must be an object"))?;
            for name in fields.keys() {
                if name.trim().is_empty() {
                    return Err(Error::invalid("blank column name"));
                }
                if seen.insert(name) {
                    headers.push(name.clone());
                    check_size(headers.len(), records.len())?;
                }
            }
        }
        check_size(headers.len(), records.len())?;
        let rows = records
            .iter()
            .map(|record| {
                headers
                    .iter()
                    .map(|name| cell(record.get(name)))
                    .collect::<Result<Vec<_>>>()
            })
            .collect::<Result<_>>()?;
        Ok(Self { headers, rows })
    }

    pub fn headers(&self) -> &[String] {
        &self.headers
    }

    pub fn rows(&self) -> &[Vec<String>] {
        &self.rows
    }

    pub fn column(&self, name: &str) -> Result<usize> {
        self.headers
            .iter()
            .position(|h| h == name)
            .ok_or_else(|| Error::invalid(format!("missing column {name:?}")))
    }

    pub fn profile(&self, name: &str) -> Result<Profile> {
        let column = self.column(name)?;
        let mut first = HashMap::new();
        let mut blanks = Vec::new();
        let mut repeats = Vec::new();
        for (index, row) in self.rows.iter().enumerate() {
            let value = &row[column];
            if value.trim().is_empty() {
                blanks.push(index + 1);
                continue;
            }
            let earlier = *first.entry(value).or_insert(index + 1);
            if earlier != index + 1 {
                repeats.push((earlier, index + 1));
            }
        }
        Ok(Profile {
            blanks,
            repeats,
            distinct: first.len(),
        })
    }

    pub fn to_json(&self) -> Result<Value> {
        let key_bytes: usize = self.headers.iter().map(String::len).sum();
        if key_bytes.saturating_mul(self.rows.len()) > 8_000_000 {
            return Err(Error::invalid("repeated JSON keys would exceed 8 MB"));
        }
        Ok(Value::Array(
            self.rows
                .iter()
                .map(|row| {
                    let fields = self
                        .headers
                        .iter()
                        .cloned()
                        .zip(row.iter().cloned().map(Value::String));
                    Value::Object(fields.collect())
                })
                .collect(),
        ))
    }

    pub fn to_csv(&self, delimiter: Delimiter) -> Result<String> {
        let mut writer = WriterBuilder::new()
            .delimiter(delimiter.byte())
            .from_writer(Vec::new());
        writer.write_record(&self.headers)?;
        for row in &self.rows {
            writer.write_record(row)?;
        }
        let bytes = writer
            .into_inner()
            .map_err(|_| Error::invalid("could not finish CSV"))?;
        String::from_utf8(bytes).map_err(|_| Error::invalid("invalid CSV output"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_delimiters_and_multiline_cells() {
        let raw = "\u{feff}item;\"a,b,c\"\r\n001;\"trà\n\"\"xanh\"\"\"\r\n";
        let table = Table::from_csv(raw, Delimiter::detect(raw)).unwrap();
        assert_eq!(table.rows()[0], ["001", "trà\n\"xanh\""]);
        let json = table.to_json().unwrap();
        assert_eq!(Table::from_json(&json.to_string()).unwrap(), table);
        let tsv = table.to_csv(Delimiter::Tab).unwrap();
        assert_eq!(Table::from_csv(&tsv, Delimiter::Tab).unwrap(), table);
    }

    #[test]
    fn flat_rows_with_late_columns() {
        let raw = r#"[{"id":"001","inStock":false},{"id":123456789012345678901,"sku":null}]"#;
        assert_eq!(
            Table::from_json(raw)
                .unwrap()
                .to_csv(Delimiter::Comma)
                .unwrap(),
            "id,inStock,sku\n001,false,\n123456789012345678901,,\n"
        );
        for invalid in ["", "a,a\n1,2", "a,\n1,2", "a,b\n1"] {
            assert!(Table::from_csv(invalid, Delimiter::Comma).is_err());
        }
        assert!(Table::from_json(r#"[{"children":[]}]"#).is_err());
    }
}
