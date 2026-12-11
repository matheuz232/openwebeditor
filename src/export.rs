use crate::project::{ElementKind, Project};
use std::{fs, io, path::Path};

pub fn export_site(project: &Project, destination: impl AsRef<Path>) -> io::Result<()> {
    let destination = destination.as_ref();
    fs::create_dir_all(destination)?;

    let mut body = String::new();
    for element in &project.elements {
        let escaped = escape_html(&element.content);
        let markup = match element.kind {
            ElementKind::Heading => format!("<h1>{escaped}</h1>"),
            ElementKind::Paragraph => format!("<p>{escaped}</p>"),
            ElementKind::Button => format!("<a class=\"button\" href=\"#\">{escaped}</a>"),
            ElementKind::Section => format!("<section><h2>{escaped}</h2></section>"),
        };
        body.push_str("    ");
        body.push_str(&markup);
        body.push('\n');
    }

    let html = format!(r#"<!doctype html>
<html lang="pt-BR">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{}</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <main class="page">
{}
  </main>
</body>
</html>
"#, escape_html(&project.name), body);

    let css = r#"* { box-sizing: border-box; }
body { margin: 0; font-family: system-ui, sans-serif; color: #20242b; background: #f5f7fa; }
.page { width: min(100% - 32px, 960px); margin: 48px auto; padding: 40px; background: white; border-radius: 16px; }
h1 { font-size: clamp(2rem, 5vw, 3.5rem); }
p { line-height: 1.7; color: #525b68; }
section { margin: 24px 0; padding: 24px; background: #f1f4f8; border-radius: 12px; }
.button { display: inline-block; padding: 12px 20px; color: white; background: #2463eb; border-radius: 8px; text-decoration: none; }
"#;

    fs::write(destination.join("index.html"), html)?;
    fs::write(destination.join("style.css"), css)?;
    Ok(())
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
