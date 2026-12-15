use crate::project::{ElementKind, Project};
use std::{fs, io, path::Path};
fn copy_project_asset(project_root: &Path, destination: &Path, asset: &str) -> io::Result<()> {
    use std::path::Component;

    let relative = Path::new(asset);
    if relative.as_os_str().is_empty()
        || relative
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Caminho de asset inválido: {asset}"),
        ));
    }

    // Missing assets are tolerated so optional media does not block export.
    let root = match project_root.canonicalize() {
        Ok(path) => path,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    let source = match root.join(relative).canonicalize() {
        Ok(path) => path,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if !source.starts_with(&root) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Asset aponta para fora da pasta do projeto: {asset}"),
        ));
    }
    if !source.is_file() {
        return Ok(());
    }

    let destination_root = destination.canonicalize()?;
    let relative_parent = relative.parent().unwrap_or_else(|| Path::new(""));
    let target_parent = destination.join(relative_parent);
    fs::create_dir_all(&target_parent)?;
    let target_parent = target_parent.canonicalize()?;
    if !target_parent.starts_with(&destination_root) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Destino de asset aponta para fora da exportação: {asset}"),
        ));
    }

    let file_name = relative
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Nome de asset inválido"))?;
    let target = target_parent.join(file_name);
    if let Ok(metadata) = fs::symlink_metadata(&target) {
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("Destino de asset não é um arquivo regular: {asset}"),
            ));
        }
        if target.canonicalize()? == source {
            return Ok(());
        }
    }

    fs::copy(source, target)?;
    Ok(())
}

pub fn export_site(
    project: &Project,
    destination: impl AsRef<Path>,
    project_root: impl AsRef<Path>,
) -> io::Result<()> {
    let destination = destination.as_ref();
    fs::create_dir_all(destination)?;
    let project_root = project_root.as_ref();
    for asset in &project.assets {
        copy_project_asset(project_root, destination, asset)?;
    }
    let filenames = page_filenames(project);
    let mut nav = String::new();
    for (index, page) in project.pages.iter().enumerate() {
        nav.push_str(&format!(
            "<a href=\"{}\">{}</a>",
            escape_attr(&filenames[index]),
            escape_html(&page.name)
        ));
    }
    for (index, page) in project.pages.iter().enumerate() {
        let body = render_page_elements(&page.elements).join("\n    ");
        let page_height = page
            .elements
            .iter()
            .map(|e| {
                e.style.position_y.saturating_add(
                    e.style
                        .height
                        .trim()
                        .strip_suffix("px")
                        .and_then(|v| v.parse::<i32>().ok())
                        .unwrap_or(220),
                )
            })
            .max()
            .unwrap_or(0)
            .saturating_add(80)
            .max(900);
        let html = format!(
            r#"<!doctype html>
<html lang="pt-BR">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta name="generator" content="OpenWeb Editor"><title>{}</title><link rel="stylesheet" href="style.css"></head>
<body><header class="site-header"><a class="brand" href="index.html">{}</a><nav>{}</nav></header><main class="page" style="min-height:{}px">{}</main><footer class="site-footer">Criado com OpenWeb Editor</footer><script src="script.js"></script></body></html>
"#,
            escape_html(&format!("{} — {}", project.name, page.name)),
            escape_html(&project.name),
            nav,
            page_height,
            body
        );
        fs::write(destination.join(&filenames[index]), html)?;
    }
    let css = r#"*{box-sizing:border-box}html{scroll-behavior:smooth}body{margin:0;font-family:Inter,ui-sans-serif,system-ui,-apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif;color:#202b3a;background:#f5f7fb}.site-header{display:flex;align-items:center;justify-content:space-between;gap:24px;padding:18px max(24px,calc((100% - 1120px)/2));background:#fff;border-bottom:1px solid #e8edf4}.brand{font-weight:800;color:#172234;text-decoration:none}.site-header nav{display:flex;gap:18px;flex-wrap:wrap}.site-header nav a{color:#667085;text-decoration:none;font-size:14px} .page{position:relative;width:min(100% - 32px,1120px);min-height:1800px;margin:40px auto;padding:0;background:#fff;border:1px solid #e8edf4;border-radius:18px;box-shadow:0 16px 50px #18243a0b}.page h1{font-size:clamp(2rem,5vw,4rem);line-height:1.08;letter-spacing:-.04em}.page p{line-height:1.75;color:#596579}.page section{margin:24px 0;padding:24px;background:#f3f6fa;border-radius:12px}.page img{display:block;max-width:100%;height:auto;border-radius:10px}.owe-container{min-width:0;align-items:stretch}.owe-container>*{min-width:0;max-width:100%}.button{display:inline-flex;align-items:center;justify-content:center;padding:12px 20px;color:#fff;background:#536dfe;border-radius:8px;text-decoration:none;font-weight:650;transition:transform .15s,background .15s}.button:hover{background:#4058df;transform:translateY(-1px)}.divider{border:0;border-top:1px solid #e4e9f0;margin:24px 0}.spacer{height:32px}.site-footer{text-align:center;padding:28px;color:#8b95a5;font-size:13px}@media(max-width:640px){.site-header{align-items:flex-start;flex-direction:column} .page{margin:16px auto;padding:0;border-radius:12px}.owe-container{flex-direction:column!important;grid-template-columns:1fr!important}}
"#;
    fs::write(destination.join("style.css"), css)?;
    let js = if project.custom_js.trim().is_empty() {
        "document.documentElement.classList.add('js-ready');\n".to_string()
    } else {
        project.custom_js.clone()
    };
    fs::write(destination.join("script.js"), js)?;
    if !project.custom_css.trim().is_empty() {
        use std::io::Write;
        let mut file = fs::OpenOptions::new()
            .append(true)
            .open(destination.join("style.css"))?;
        file.write_all(b"\n/* Custom CSS from OpenWeb Editor */\n")?;
        file.write_all(project.custom_css.as_bytes())?;
    }
    Ok(())
}

fn page_filenames(project: &Project) -> Vec<String> {
    let mut used = std::collections::HashSet::from(["index.html".to_string()]);
    project
        .pages
        .iter()
        .enumerate()
        .map(|(index, page)| {
            if index == 0 {
                return "index.html".to_string();
            }
            let slug = page.slug.trim().to_ascii_lowercase();
            let safe: String = slug
                .chars()
                .filter(|character| character.is_ascii_alphanumeric() || *character == '-')
                .collect();
            let base = safe.trim_matches('-');
            let base = if base.is_empty() {
                format!("pagina-{}", index + 1)
            } else {
                base.to_string()
            };
            let mut candidate = format!("{base}.html");
            let mut suffix = 2usize;
            while !used.insert(candidate.clone()) {
                candidate = format!("{base}-{suffix}.html");
                suffix += 1;
            }
            candidate
        })
        .collect()
}

fn render_page_elements(elements: &[crate::project::Element]) -> Vec<String> {
    fn render_children(
        elements: &[crate::project::Element],
        parent_id: Option<u64>,
        nested: bool,
        visited: &mut std::collections::HashSet<u64>,
    ) -> Vec<String> {
        let mut rendered = Vec::new();
        for element in elements {
            if !element.visible
                || element.parent_id != parent_id
                || visited.contains(&element.id)
            {
                continue;
            }
            visited.insert(element.id);
            let children = if element.kind == ElementKind::Container {
                render_children(elements, Some(element.id), true, visited).join("\\n")
            } else {
                String::new()
            };
            rendered.push(render_element(element, &children, nested));
        }
        rendered
    }

    let mut visited = std::collections::HashSet::new();
    let mut rendered = render_children(elements, None, false, &mut visited);
    // Recover orphaned or cyclic imported nodes instead of silently dropping them.
    for element in elements {
        if !element.visible || visited.contains(&element.id) {
            continue;
        }
        visited.insert(element.id);
        let children = if element.kind == ElementKind::Container {
            render_children(elements, Some(element.id), true, &mut visited).join("\\n")
        } else {
            String::new()
        };
        rendered.push(render_element(element, &children, false));
    }
    rendered
}
fn render_element(element: &crate::project::Element, children: &str, nested: bool) -> String {
    let s = &element.style;
    let element_width = if s.width == "auto" {
        if nested {
            "auto".to_string()
        } else {
            "calc(100% - 56px)".to_string()
        }
    } else {
        css_dimension(&s.width)
    };
    let positioning = if nested {
        "position:relative;left:auto;top:auto".to_string()
    } else {
        format!(
            "position:absolute;left:{}px;top:{}px",
            s.position_x, s.position_y
        )
    };
    let layout = if element.kind == ElementKind::Container {
        if s.layout_mode == "grid" {
            format!(
                "display:grid;grid-template-columns:repeat({},minmax(0,1fr));",
                s.grid_columns.clamp(1, 12)
            )
        } else {
            format!(
                "display:flex;flex-direction:{};",
                if s.flex_direction == "column" {
                    "column"
                } else {
                    "row"
                }
            )
        }
    } else {
        String::new()
    };
    let style = format!(
        "color:{};background:{};font-size:{}px;font-weight:{};font-family:{};font-style:{};text-align:{};margin:{}px;padding:{}px;border-radius:{}px;width:{};height:{};{};{}gap:{}px;filter:{};mix-blend-mode:{};box-shadow:{};text-shadow:{}",
        css_value(&s.color),
        css_value(&s.background),
        s.font_size,
        s.font_weight,
        css_value(&s.font_family),
        if s.font_italic { "italic" } else { "normal" },
        css_align(&s.text_align),
        s.margin,
        s.padding,
        s.border_radius,
        element_width,
        css_dimension(&s.height),
        positioning,
        layout,
        s.layout_gap,
        safe_filter(&s.filter_css),
        safe_blend_mode(&s.blend_mode),
        safe_effect_value(&s.box_shadow),
        safe_effect_value(&s.text_shadow)
    );
    let content = escape_html(&element.content);
    match element.kind {
        ElementKind::Heading => format!("<h1 style=\"{}\">{}</h1>", style, content),
        ElementKind::Paragraph => format!(
            "<p style=\"{}\">{}</p>",
            style,
            content.replace('\n', "<br>")
        ),
        ElementKind::Button => format!(
            "<a class=\"button\" style=\"{}\" href=\"{}\">{}</a>",
            style,
            escape_attr(&safe_href(&element.href)),
            content
        ),
        ElementKind::Link => format!(
            "<a style=\"{}\" href=\"{}\">{}</a>",
            style,
            escape_attr(&safe_href(&element.href)),
            content
        ),
        ElementKind::Container => format!(
            "<div class=\"owe-container\" style=\"{}\">{}</div>",
            style, children
        ),
        ElementKind::Section => format!("<section style=\"{}\">{}</section>", style, content),
        ElementKind::Image => format!(
            "<figure style=\"{}\"><img src=\"{}\" alt=\"{}\" style=\"width:100%;height:100%;object-fit:contain\"></figure>",
            style,
            escape_attr(&safe_asset_path(&element.asset_path)),
            content
        ),
        ElementKind::Divider => format!("<hr class=\"divider\" style=\"{}\">", style),
        ElementKind::Spacer => {
            let height = if s.height == "auto" {
                "32px".to_string()
            } else {
                css_dimension(&s.height)
            };
            format!(
                "<div class=\"spacer\" style=\"{};height:{}\" aria-hidden=\"true\"></div>",
                style, height
            )
        }
        ElementKind::List => {
            let items = element
                .content
                .lines()
                .map(|line| format!("<li>{}</li>", escape_html(line)))
                .collect::<String>();
            format!("<ul style=\"{}\">{}</ul>", style, items)
        }
    }
}

fn safe_filter(value: &str) -> String {
    let value = value.trim();
    if value.is_empty() || value == "none" {
        return "none".into();
    }
    let allowed = [
        "blur",
        "brightness",
        "contrast",
        "drop-shadow",
        "grayscale",
        "hue-rotate",
        "invert",
        "opacity",
        "saturate",
        "sepia",
    ];
    if !value
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "#(),.% -+".contains(c))
    {
        return "none".into();
    }
    for part in value.split(')').filter(|part| !part.trim().is_empty()) {
        let Some((name, args)) = part.trim().split_once('(') else {
            return "none".into();
        };
        if !allowed.contains(&name.trim()) || args.trim().is_empty() {
            return "none".into();
        }
    }
    value.into()
}
fn safe_blend_mode(value: &str) -> &'static str {
    match value {
        "multiply" => "multiply",
        "screen" => "screen",
        "overlay" => "overlay",
        "darken" => "darken",
        "lighten" => "lighten",
        "color-dodge" => "color-dodge",
        "color-burn" => "color-burn",
        "hard-light" => "hard-light",
        "soft-light" => "soft-light",
        "difference" => "difference",
        "exclusion" => "exclusion",
        "hue" => "hue",
        "saturation" => "saturation",
        "color" => "color",
        "luminosity" => "luminosity",
        _ => "normal",
    }
}
fn safe_effect_value(value: &str) -> String {
    if value
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "#(),.% -+".contains(c))
    {
        value.into()
    } else {
        "none".into()
    }
}

fn css_value(value: &str) -> String {
    if value
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "#(),.% -".contains(c))
    {
        value.into()
    } else {
        "inherit".into()
    }
}
fn css_align(value: &str) -> &'static str {
    match value {
        "center" => "center",
        "right" => "right",
        "justify" => "justify",
        _ => "left",
    }
}
fn css_dimension(value: &str) -> String {
    if value == "auto" || value == "100%" || value == "100vw" {
        value.into()
    } else if let Some(number) = value.strip_suffix("px").and_then(|v| v.parse::<u32>().ok()) {
        format!("{}px", number)
    } else {
        "auto".into()
    }
}
fn safe_href(value: &str) -> String {
    let value = value.trim();
    let lower = value.to_ascii_lowercase();
    let has_unsafe_characters = value
        .chars()
        .any(|character| character.is_control() || character == '\\');
    if has_unsafe_characters {
        return "#".into();
    }
    let allowed_scheme = lower.starts_with("https://")
        || lower.starts_with("http://")
        || lower.starts_with("mailto:")
        || lower.starts_with("tel:");
    let relative_reference = !value.contains(':') && !value.starts_with("//");
    if allowed_scheme || value.starts_with('#') || relative_reference {
        value.to_string()
    } else {
        "#".into()
    }
}
fn safe_asset_path(value: &str) -> String {
    if value.starts_with("assets/") && !value.contains("..") {
        value.to_string()
    } else {
        String::new()
    }
}
fn escape_attr(value: &str) -> String {
    escape_html(value)
}
fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_rejects_asset_paths_that_escape_the_project_root() {
        let base = std::env::temp_dir().join(format!("owe-asset-traversal-{}", std::process::id()));
        let root = base.join("project");
        let output = base.join("output");
        fs::create_dir_all(&root).unwrap();
        fs::write(base.join("outside.txt"), "must not be exported").unwrap();

        let mut project = Project::default();
        project.assets.push("../outside.txt".into());

        let error = export_site(&project, &output, &root).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert!(!output.join("outside.txt").exists());
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn export_generates_pages_css_and_js() {
        let base = std::env::temp_dir().join(format!("owe-export-{}", std::process::id()));
        let output = base.join("public");
        let root = base.join("project");
        fs::create_dir_all(root.join("assets")).unwrap();
        fs::write(root.join("assets/demo.svg"), "<svg></svg>").unwrap();
        let mut project = Project::default();
        project.assets.push("assets/demo.svg".into());
        project.custom_css = ".custom { color: red; }".into();
        project.custom_js = "console.log('ready');".into();
        project.add_page("Contato");
        export_site(&project, &output, &root).unwrap();
        assert!(output.join("index.html").is_file());
        assert!(output.join("contato.html").is_file());
        assert!(output.join("assets/demo.svg").is_file());
        assert!(
            fs::read_to_string(output.join("style.css"))
                .unwrap()
                .contains(".custom")
        );
        assert!(
            fs::read_to_string(output.join("script.js"))
                .unwrap()
                .contains("console.log")
        );
        let _ = fs::remove_dir_all(base);
    }
    #[test]
    fn export_nests_children_inside_grid_container() {
        let mut project = Project::default();
        let mut container = crate::project::Element::new(ElementKind::Container);
        container.style.layout_mode = "grid".into();
        container.style.grid_columns = 3;
        container.style.position_x = 24;
        container.style.position_y = 32;
        let container_id = container.id;
        for element in &mut project.pages[0].elements {
            element.parent_id = Some(container_id);
        }
        project.pages[0].elements.insert(0, container);
        let output = std::env::temp_dir().join(format!("owe-grid-export-{}", std::process::id()));
        export_site(&project, &output, &output).unwrap();
        let html = fs::read_to_string(output.join("index.html")).unwrap();
        assert!(html.contains("display:grid;grid-template-columns:repeat(3,minmax(0,1fr))"));
        assert!(html.contains(r#"<div class="owe-container""#));
        assert!(html.contains("position:relative;left:auto;top:auto"));
        let _ = fs::remove_dir_all(output);
    }
    #[test]
    fn export_sanitizes_page_slugs_and_keeps_filenames_unique() {
        let mut project = Project::default();
        project.add_page("Contato");
        project.pages[1].slug = "../index".into();
        project.add_page("Outra");
        project.pages[2].slug = "index".into();
        let output = std::env::temp_dir().join(format!("owe-safe-pages-{}", std::process::id()));
        export_site(&project, &output, &output).unwrap();
        assert!(output.join("index.html").is_file());
        assert!(output.join("index-2.html").is_file());
        assert!(output.join("index-3.html").is_file());
        let _ = fs::remove_dir_all(output);
    }

    #[test]
    fn export_recovers_elements_with_broken_or_cyclic_parent_links() {
        let mut project = Project::default();
        let first = project.pages[0].elements[0].id;
        let second = project.pages[0].elements[1].id;
        project.pages[0].elements[0].parent_id = Some(second);
        project.pages[0].elements[1].parent_id = Some(first);
        let output = std::env::temp_dir().join(format!("owe-cyclic-export-{}", std::process::id()));
        export_site(&project, &output, &output).unwrap();
        let html = fs::read_to_string(output.join("index.html")).unwrap();
        assert!(html.contains("Seu próximo grande projeto começa aqui."));
        assert!(html.contains("Crie uma experiência incrível"));
        let _ = fs::remove_dir_all(output);
    }

    #[test]
    fn visual_effect_values_are_restricted_to_supported_css() {
        assert_eq!(
            safe_filter("blur(4px) saturate(140%)"),
            "blur(4px) saturate(140%)"
        );
        assert_eq!(safe_filter("url(javascript:alert(1))"), "none");
        assert_eq!(safe_blend_mode("multiply"), "multiply");
        assert_eq!(safe_blend_mode("expression"), "normal");
    }
    #[test]
    fn unsafe_link_schemes_and_backslash_network_paths_are_rejected() {
        assert_eq!(safe_href("javascript:alert(1)"), "#");
        assert_eq!(safe_href(r"\\\\example.com\\path"), "#");
        assert_eq!(
            safe_href("https://example.com/page"),
            "https://example.com/page"
        );
        assert_eq!(safe_href("../contato.html"), "../contato.html");
        assert_eq!(safe_href("#sobre"), "#sobre");
    }

    #[test]
    fn export_escapes_text_content() {
        let mut project = Project::default();
        project.pages[0].elements.clear();
        let mut paragraph = crate::project::Element::new(ElementKind::Paragraph);
        paragraph.content = "<script>alert(1)</script>".into();
        paragraph.style.position_x = 36;
        paragraph.style.position_y = -12;
        project.pages[0].elements.push(paragraph);
        let mut button = crate::project::Element::new(ElementKind::Button);
        button.href = "javascript:alert(1)".into();
        project.pages[0].elements.push(button);
        let base = std::env::temp_dir().join(format!("owe-escape-{}", std::process::id()));
        export_site(&project, &base, &base).unwrap();
        let html = fs::read_to_string(base.join("index.html")).unwrap();
        assert!(html.contains("&lt;script&gt;"));
        assert!(html.contains("position:absolute;left:36px;top:-12px"));
        assert!(html.contains("href=\"#\""));
        assert!(!html.contains("javascript:"));
        let _ = fs::remove_dir_all(base);
    }
}
