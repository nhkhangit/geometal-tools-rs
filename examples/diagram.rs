//! Render a bundled exercise to stdout. Direct the output to a local SVG file.
use geometal_tools::mermaid_sandbox::{lessons, svg};
use std::{env, error::Error};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let slug = args.next().unwrap_or_else(|| "webhook".into());
    let lesson = lessons()
        .iter()
        .find(|lesson| lesson.slug == slug)
        .ok_or_else(|| {
            let names: Vec<_> = lessons()
                .iter()
                .map(|lesson| lesson.slug.as_str())
                .collect();
            format!("Choose a lesson from {}", names.join(", "))
        })?;
    let exercise = match args.next().as_deref() {
        None | Some("en") => &lesson.english,
        Some("vi") => &lesson.vietnamese,
        _ => return Err("Choose en or vi".into()),
    };
    eprintln!("{}\n{}", exercise.name, exercise.task);
    let markup = svg(&exercise.source)?;
    assert!(markup.contains("<svg"));
    println!("{markup}");
    Ok(())
}
