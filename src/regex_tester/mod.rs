#![doc = include_str!("README.md")]

use crate::{Error, Result};
use regex::RegexBuilder;
use std::ops::Range;

/// Byte offsets into the original UTF-8 input. Group zero covers the whole match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit<'a> {
    pub span: Range<usize>,
    pub groups: Vec<Option<&'a str>>,
}

#[derive(Debug)]
pub struct Matches<'a> {
    pub group_names: Vec<Option<String>>,
    pub hits: Vec<Hit<'a>>,
    pub truncated: bool,
}

/// Collect a bounded preview. Rust regex syntax accepts inline flags such as (?im).
pub fn find<'a>(pattern: &str, sample: &'a str, limit: usize) -> Result<Matches<'a>> {
    if !(1..=1_000).contains(&limit) || sample.len() > 1_000_000 || pattern.len() > 8192 {
        return Err(Error::invalid(
            "expected 1–1000 hits, at most 1 MB of input and an 8 KiB pattern",
        ));
    }
    let regex = RegexBuilder::new(pattern)
        .size_limit(2_000_000)
        .build()
        .map_err(|e| Error::invalid(e.to_string()))?;
    if regex.captures_len() > 101 {
        return Err(Error::invalid("at most 100 capture groups"));
    }
    let mut captures = regex.captures_iter(sample);
    let hits = captures
        .by_ref()
        .take(limit)
        .map(|capture| Hit {
            span: capture.get(0).expect("whole match").range(),
            groups: capture
                .iter()
                .map(|part| part.map(|m| m.as_str()))
                .collect(),
        })
        .collect();
    Ok(Matches {
        group_names: regex
            .capture_names()
            .map(|name| name.map(str::to_owned))
            .collect(),
        hits,
        truncated: captures.next().is_some(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_offsets_optional_groups_and_limits() {
        let hits = find(r"(?P<id>[0-9]+)(x)?", "Đ1 2x", 1).unwrap();
        assert_eq!(hits.hits[0].span, 2..3);
        assert_eq!(hits.hits[0].groups, [Some("1"), Some("1"), None]);
        assert_eq!(hits.group_names[1].as_deref(), Some("id"));
        assert!(hits.truncated);
        assert!(find("(", "", 1).is_err());
        assert_eq!(find("", "Đ", 5).unwrap().hits.len(), 2);
    }
}
