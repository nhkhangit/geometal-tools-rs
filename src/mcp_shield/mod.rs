#![doc = include_str!("README.md")]

use crate::{Error, Result, hash_hmac::Hash, json_formatter};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Entry {
    Server(String),
    Tool { server: String, name: String },
}

#[derive(Debug, PartialEq, Eq)]
pub enum Review {
    SharedToolName(String),
    DirectionalText(Entry),
    MissingInputSchema(Entry),
    InlineEnvironment(Entry),
}

/// A local review record. It stores names, flags and fingerprints, not raw definitions.
#[derive(Debug)]
pub struct Snapshot {
    pub fingerprints: BTreeMap<Entry, String>,
    pub reviews: Vec<Review>,
    /// Size of the compact tool descriptions and schemas in UTF-8 bytes.
    pub tool_bytes: usize,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Changes {
    pub added: Vec<Entry>,
    pub removed: Vec<Entry>,
    pub modified: Vec<Entry>,
}

fn identifier(name: &str) -> Result<String> {
    if name.is_empty()
        || name.len() > 128
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
    {
        return Err(Error::invalid(
            "expected an ASCII server or tool identifier",
        ));
    }
    Ok(name.to_owned())
}

fn fingerprint(record: &Value) -> Result<(String, usize)> {
    let bytes = serde_json::to_vec(record)?;
    Ok((Hash::Sha256.hex(&bytes), bytes.len()))
}

fn directional(text: &str) -> bool {
    text.chars().any(|c| matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{200e}' | '\u{200f}'))
}

/// Accept tools/list, JSON-RPC result.tools and desktop mcpServers configuration.
/// This parser only inspects text. It never launches a server or calls a tool.
pub fn inspect(input: &str) -> Result<Snapshot> {
    let mut doc = json_formatter::parse(input)?;
    doc.sort_all_objects();
    let servers = doc.get("mcpServers");
    let tools = doc.get("tools").or_else(|| doc.pointer("/result/tools"));
    if servers.is_none() && tools.is_none() {
        return Err(Error::invalid("expected mcpServers, tools or result.tools"));
    }
    let mut fingerprints = BTreeMap::new();
    let mut reviews = Vec::new();
    if let Some(servers) = servers {
        for (name, config) in servers
            .as_object()
            .ok_or_else(|| Error::invalid("expected a server map"))?
        {
            let id = Entry::Server(identifier(name)?);
            let mut contract = config
                .as_object()
                .ok_or_else(|| Error::invalid("invalid MCP server"))?
                .clone();
            // Detect changed environment variable names without retaining or hashing their values.
            if let Some(env) = contract.get_mut("env") {
                let vars = env
                    .as_object_mut()
                    .ok_or_else(|| Error::invalid("invalid environment"))?;
                if !vars.is_empty() {
                    reviews.push(Review::InlineEnvironment(id.clone()));
                }
                for value in vars.values_mut() {
                    *value = Value::Null;
                }
            }
            fingerprints.insert(id, fingerprint(&Value::Object(contract))?.0);
        }
    }
    let mut tool_bytes = 0;
    let mut names = BTreeSet::new();
    if let Some(tools) = tools {
        for tool in tools
            .as_array()
            .ok_or_else(|| Error::invalid("expected a tool list"))?
        {
            let name = identifier(tool["name"].as_str().unwrap_or_default())?;
            let server = match tool.get("server") {
                None => String::new(),
                Some(value) => identifier(value.as_str().unwrap_or_default())?,
            };
            let id = Entry::Tool {
                server,
                name: name.clone(),
            };
            let (digest, size) = fingerprint(tool)?;
            if fingerprints.insert(id.clone(), digest).is_some() {
                return Err(Error::invalid("duplicate tool in the same server"));
            }
            tool_bytes += size;
            if !names.insert(name.clone()) {
                reviews.push(Review::SharedToolName(name));
            }
            if !tool["inputSchema"].is_object() {
                reviews.push(Review::MissingInputSchema(id.clone()));
            }
            if tool["description"].as_str().is_some_and(directional) {
                reviews.push(Review::DirectionalText(id));
            }
        }
    }
    Ok(Snapshot {
        fingerprints,
        reviews,
        tool_bytes,
    })
}

impl Snapshot {
    /// Compare against an explicit baseline, ignoring object member order.
    pub fn changes_since(&self, baseline: &Self) -> Changes {
        let mut changes = Changes::default();
        for (id, current) in &self.fingerprints {
            match baseline.fingerprints.get(id) {
                None => changes.added.push(id.clone()),
                Some(prior) if current != prior => changes.modified.push(id.clone()),
                Some(_) => {}
            }
        }
        for id in baseline.fingerprints.keys() {
            if !self.fingerprints.contains_key(id) {
                changes.removed.push(id.clone());
            }
        }
        changes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn object_order_and_rotated_environment_do_not_change_contract() {
        let left = inspect(r#"{"mcpServers":{"news":{"command":"news","env":{"CITY":"Hanoi"}}}}"#)
            .unwrap();
        let right =
            inspect(r#"{"mcpServers":{"news":{"env":{"CITY":"Hue"},"command":"news"}}}"#).unwrap();
        assert_eq!(right.changes_since(&left), Changes::default());
        assert_eq!(left.reviews.len(), 1);
        assert!(!format!("{left:?}").contains("Hanoi"));
    }

    #[test]
    fn flags_shared_names_and_invisible_directional_text() {
        let manifest = r#"{"result":{"tools":[
            {"name":"orders","server":"east","description":"a\u202eb","inputSchema":{}},
            {"name":"orders","server":"west","inputSchema":{}}
        ]}}"#;
        let snapshot = inspect(manifest).unwrap();
        assert_eq!(snapshot.reviews.len(), 2);
        assert!(inspect(&manifest.replace("west", "east")).is_err());
        assert_eq!(
            snapshot
                .changes_since(&inspect(r#"{"tools":[]}"#).unwrap())
                .added
                .len(),
            2
        );
    }
}
