#![doc = include_str!("README.md")]

use serde::Deserialize;
use std::sync::LazyLock;

/// Field notes from the bilingual Geometal HTTP reference.
#[derive(Debug, Deserialize)]
pub struct Status {
    pub code: u16,
    pub name: String,
    #[serde(rename = "note")]
    pub vi: String,
    pub en: String,
}

static CATALOG: LazyLock<Vec<Status>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("statuses.json")).expect("validated status catalog")
});

pub fn lookup(code: u16) -> Option<&'static Status> {
    CATALOG.iter().find(|status| status.code == code)
}

/// Search a status code, English reason phrase or note in either language.
pub fn search(query: &str) -> Vec<&'static Status> {
    let term = query.trim().to_lowercase();
    CATALOG
        .iter()
        .filter(|status| {
            status.code.to_string().contains(&term)
                || [&status.name, &status.vi, &status.en]
                    .iter()
                    .any(|s| s.to_lowercase().contains(&term))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn curated_catalog_is_unique_and_bilingual() {
        let all = search("");
        assert_eq!(all.len(), 46);
        assert_eq!(
            all.iter().map(|s| s.code).collect::<HashSet<_>>().len(),
            all.len()
        );
        assert!(all.iter().all(|s| !s.vi.is_empty() && !s.en.is_empty()));
        assert!(search("xác thực").iter().any(|s| s.code == 401));
        assert!(lookup(700).is_none());
    }
}
