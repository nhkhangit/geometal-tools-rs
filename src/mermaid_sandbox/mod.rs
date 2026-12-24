#![doc = include_str!("README.md")]

use crate::{Error, Result};
use resvg::{tiny_skia, usvg};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, fmt::Write, sync::LazyLock};

#[derive(Debug, Deserialize)]
pub struct Lesson {
    pub slug: String,
    pub english: Exercise,
    pub vietnamese: Exercise,
}

#[derive(Debug, Deserialize)]
pub struct Exercise {
    pub name: String,
    pub task: String,
    pub source: String,
}

/// Twelve bilingual exercises from the public Geometal tool.
pub fn lessons() -> &'static [Lesson] {
    static LESSONS: LazyLock<Vec<Lesson>> = LazyLock::new(|| {
        serde_json::from_str(include_str!("lessons.json")).expect("validated lesson catalog")
    });
    &LESSONS
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    Terminal,
    Process,
    Decision,
    Service,
    Database,
    Queue,
}

impl Shape {
    fn delimiters(self) -> (&'static str, &'static str) {
        match self {
            Self::Terminal => ("([", "])"),
            Self::Process => ("[", "]"),
            Self::Decision => ("{", "}"),
            Self::Service => ("[[", "]]"),
            Self::Database => ("[(", ")]"),
            Self::Queue => ("[/", "/]"),
        }
    }
}

/// Coordinates belong to the visual editor. Mermaid chooses its own layout.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Position {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Block {
    pub shape: Shape,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub id: String,
    pub position: Position,
    pub data: Block,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edge {
    pub source: String,
    pub target: String,
    pub label: String,
}

/// Editable model shared with the online board's JSON import and export.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Board {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

fn valid_label(label: &str) -> bool {
    label.encode_utf16().count() <= 80 && !label.chars().any(char::is_control)
}

fn quote(label: &str) -> String {
    let mut quoted = String::from("\"");
    for ch in label.chars() {
        if "#\"<>&|".contains(ch) {
            write!(quoted, "#{};", ch as u32).expect("writing to a String");
        } else {
            quoted.push(ch);
        }
    }
    quoted.push('"');
    quoted
}

impl Board {
    /// Validates IDs, shapes, coordinates, labels and links before returning a board.
    pub fn from_json(source: &str) -> Result<Self> {
        if source.len() > 500_000 {
            return Err(Error::invalid("drawing exceeds 500 KB"));
        }
        let board: Self = serde_json::from_str(source)?;
        board.validate()?;
        Ok(board)
    }

    pub fn validate(&self) -> Result<()> {
        if self.nodes.len() > 150 || self.edges.len() > 300 {
            return Err(Error::invalid("at most 150 blocks and 300 connections"));
        }
        let mut ids = HashSet::new();
        for node in &self.nodes {
            let valid_id = node.id.strip_prefix('n').is_some_and(|digits| {
                (1..=8).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit())
            });
            if !valid_id || !ids.insert(node.id.as_str()) {
                return Err(Error::invalid("invalid or duplicate node ID"));
            }
            if !valid_label(&node.data.label)
                || ![node.position.x, node.position.y]
                    .iter()
                    .all(|n| n.abs() <= 100_000.0)
            {
                return Err(Error::invalid("invalid coordinates or block label"));
            }
        }
        let mut pairs = HashSet::new();
        for edge in &self.edges {
            if !ids.contains(edge.source.as_str())
                || !ids.contains(edge.target.as_str())
                || !valid_label(&edge.label)
                || !pairs.insert((&edge.source, &edge.target))
            {
                return Err(Error::invalid("invalid, duplicate or dangling connection"));
            }
        }
        Ok(())
    }

    pub fn add(&mut self, shape: Shape, label: &str, x: f64, y: f64) -> Result<String> {
        let id = (1..=151)
            .map(|n| format!("n{n}"))
            .find(|id| self.nodes.iter().all(|node| &node.id != id))
            .ok_or_else(|| Error::invalid("no available node ID"))?;
        self.nodes.push(Node {
            id: id.clone(),
            position: Position { x, y },
            data: Block {
                shape,
                label: label.to_owned(),
            },
        });
        if let Err(error) = self.validate() {
            self.nodes.pop();
            return Err(error);
        }
        Ok(id)
    }

    pub fn connect(&mut self, source: &str, target: &str, label: &str) -> Result<()> {
        self.edges.push(Edge {
            source: source.to_owned(),
            target: target.to_owned(),
            label: label.to_owned(),
        });
        if let Err(error) = self.validate() {
            self.edges.pop();
            return Err(error);
        }
        Ok(())
    }

    pub fn remove(&mut self, id: &str) {
        self.nodes.retain(|node| node.id != id);
        self.edges
            .retain(|edge| edge.source != id && edge.target != id);
    }

    pub fn to_json(&self) -> Result<String> {
        self.validate()?;
        Ok(serde_json::to_string(self)?)
    }

    /// Export topology and labels in left-to-right flowchart notation.
    pub fn mermaid(&self) -> Result<String> {
        self.validate()?;
        let mut rows = vec![String::from("flowchart LR")];
        for node in &self.nodes {
            let (open, close) = node.data.shape.delimiters();
            let label = if node.data.label.is_empty() {
                &node.id
            } else {
                &node.data.label
            };
            rows.push(format!("  {}{open}{}{close}", node.id, quote(label)));
        }
        for edge in &self.edges {
            let caption = if edge.label.is_empty() {
                String::new()
            } else {
                format!("|{}|", quote(&edge.label))
            };
            rows.push(format!("  {} -->{caption} {}", edge.source, edge.target));
        }
        let source = rows.join("\n");
        if source.len() > 50_000 {
            return Err(Error::invalid("diagram exceeds 50000 bytes"));
        }
        Ok(source)
    }
}

/// Render a local Mermaid document with a strict parser and native Rust layout.
pub fn svg(source: &str) -> Result<String> {
    if source.len() > 50_000 || source.lines().count() > 1000 || source.trim().is_empty() {
        return Err(Error::invalid(
            "expected 1–50000 bytes of Mermaid and at most 1000 lines",
        ));
    }
    // Use SVG text labels so the same source can also be rasterized without a DOM.
    let directive = r#"%%{init: {
        "htmlLabels": false,
        "flowchart": {"htmlLabels": false},
        "themeCSS": ".edgeLabel rect {opacity: 1; fill: white;}"
    }}%%"#;
    let configured = format!("{directive}\n{source}");
    oxmaid::render(&configured).map_err(|e| Error::invalid(format!("Mermaid: {e}")))
}

/// Render PNG bytes in memory using installed fonts, with external images disabled.
pub fn png(source: &str) -> Result<Vec<u8>> {
    rasterize(&svg(source)?)
}

fn rasterize(document: &str) -> Result<Vec<u8>> {
    use usvg::fontdb::{Database, Family, Query};

    // Minimal Linux images often lack the default Arial and Times New Roman
    // aliases. Resolve a real font before rendering to avoid dropping labels.
    let mut db = Database::new();
    db.load_system_fonts();
    let preferred = [
        "Arial",
        "Liberation Sans",
        "Noto Sans",
        "DejaVu Sans",
        "Helvetica",
        "Roboto",
    ];
    let face = db
        .query(&Query {
            families: &preferred.map(Family::Name),
            ..Default::default()
        })
        .and_then(|id| db.face(id))
        .or_else(|| db.faces().next())
        .and_then(|face| face.families.first())
        .ok_or_else(|| Error::invalid("install a system font for PNG labels"))?;
    let family = face.0.clone();
    db.set_sans_serif_family(&family);
    db.set_serif_family(&family);
    let options = usvg::Options {
        font_family: family,
        ..Default::default()
    };
    let fonts = usvg::FontdbResolver::new(move || db);
    let resolvers = usvg::Resolvers {
        font: &fonts,
        image_href: usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _, _| None),
            resolve_string: Box::new(|_, _, _| None),
        },
    };
    let tree = usvg::Tree::from_str(document, &options, &resolvers)
        .map_err(|_| Error::invalid("invalid diagram SVG"))?;
    let size = tree.size().to_int_size();
    if u64::from(size.width()) * u64::from(size.height()) > 16_000_000 {
        return Err(Error::invalid("PNG exceeds 16 megapixels"));
    }
    let mut image = tiny_skia::Pixmap::new(size.width(), size.height())
        .ok_or_else(|| Error::invalid("invalid image dimensions"))?;
    image.fill(tiny_skia::Color::WHITE);
    resvg::render(&tree, tiny_skia::Transform::identity(), &mut image.as_mut());
    image
        .encode_png()
        .map_err(|_| Error::invalid("PNG encoding failed"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_lessons_render_in_both_languages() {
        assert_eq!(lessons().len(), 12);
        for lesson in lessons() {
            assert_ne!(lesson.english.source, lesson.vietnamese.source);
            for exercise in [&lesson.english, &lesson.vietnamese] {
                let markup =
                    svg(&exercise.source).unwrap_or_else(|e| panic!("{}: {e}", lesson.slug));
                assert!(
                    markup.contains("<svg") && markup.contains("<text"),
                    "{}",
                    lesson.slug
                );
            }
        }
    }

    #[test]
    fn png_contains_text_even_without_browser_fonts() {
        let source = svg("flowchart LR\n a[111] --> b[API]").unwrap();
        let renamed = source.replace(">111<", ">222<");
        assert_ne!(source, renamed);
        // Layout, dimensions and paths are identical. Only glyphs can change.
        assert_ne!(rasterize(&source).unwrap(), rasterize(&renamed).unwrap());
    }

    #[test]
    fn editing_is_atomic_and_edges_follow_nodes() {
        let mut board = Board::default();
        let a = board
            .add(Shape::Decision, "Có \"hàng\"?", 0.0, 80.0)
            .unwrap();
        let b = board.add(Shape::Queue, "Ship", 200.0, 0.0).unwrap();
        board.connect(&a, &b, "A|B").unwrap();
        let before = board.to_json().unwrap();
        assert!(board.connect(&a, &b, "").is_err());
        assert!(board.connect("n42", &b, "").is_err());
        assert_eq!(board.to_json().unwrap(), before);
        let source = board.mermaid().unwrap();
        assert!(source.contains("#124;") && source.contains("#34;"));
        assert!(png(&source).unwrap().starts_with(b"\x89PNG\r\n\x1a\n"));
        board.remove(&a);
        assert!(board.edges.is_empty());
        assert!(Board::from_json(&before.replace("\"n1\"", "\"n1 bad\"")).is_err());
    }
}
