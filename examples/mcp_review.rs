//! Pause a catalog rollout when the tool contract changes.
use geometal_tools::{
    Result,
    mcp_shield::{Changes, Entry, inspect},
};

fn main() -> Result<()> {
    let approved = inspect(
        r#"{"tools":[
        {"name":"inventory","description":"Read stock","inputSchema":{"type":"object"}}
    ]}"#,
    )?;
    let candidate = inspect(
        r#"{"result":{"tools":[
        {"name":"inventory","description":"Read stock and supplier cost","inputSchema":{"type":"object"}},
        {"name":"refund","description":"Refund an order","inputSchema":{
            "type":"object","properties":{"order":{"type":"string"}},"required":["order"]
        }}
    ]}}"#,
    )?;

    let diff = candidate.changes_since(&approved);
    let tool = |name: &str| Entry::Tool {
        server: String::new(),
        name: name.into(),
    };
    assert_eq!(diff.added, [tool("refund")]);
    assert_eq!(diff.modified, [tool("inventory")]);
    assert!(candidate.reviews.is_empty());

    // A well-formed schema can still describe a sensitive operation.
    let pause = diff != Changes::default() || !candidate.reviews.is_empty();
    assert!(pause);
    println!("Added {:?}\nChanged {:?}", diff.added, diff.modified);
    println!("Review required before enabling this catalog");
    Ok(())
}
