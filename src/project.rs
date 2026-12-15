use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

const CURRENT_SCHEMA_VERSION: u32 = 7;
static NEXT_ID: AtomicU64 = AtomicU64::new(1);
fn next_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ElementKind {
    Heading,
    Paragraph,
    Button,
    Section,
    Image,
    Link,
    Divider,
    Spacer,
    List,
    Container,
}
impl Default for ElementKind {
    fn default() -> Self {
        Self::Paragraph
    }
}
impl ElementKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Heading => "Título",
            Self::Paragraph => "Parágrafo",
            Self::Button => "Botão",
            Self::Section => "Seção",
            Self::Image => "Imagem",
            Self::Link => "Link",
            Self::Divider => "Divisor",
            Self::Spacer => "Espaçador",
            Self::List => "Lista",
            Self::Container => "Container",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ElementStyle {
    pub color: String,
    pub background: String,
    pub font_size: u16,
    pub font_weight: u16,
    pub text_align: String,
    pub font_family: String,
    pub font_italic: bool,
    pub margin: u16,
    pub padding: u16,
    pub border_radius: u16,
    pub width: String,
    pub height: String,
    pub position_x: i32,
    pub position_y: i32,
    pub layout_mode: String,
    pub flex_direction: String,
    pub layout_gap: u16,
    pub grid_columns: u8,
    pub filter_css: String,
    pub blend_mode: String,
    pub box_shadow: String,
    pub text_shadow: String,
}
impl Default for ElementStyle {
    fn default() -> Self {
        Self {
            color: "#202b3a".into(),
            background: "transparent".into(),
            font_size: 16,
            font_weight: 400,
            text_align: "left".into(),
            font_family: "system-ui, sans-serif".into(),
            font_italic: false,
            margin: 8,
            padding: 8,
            border_radius: 0,
            width: "auto".into(),
            height: "auto".into(),
            position_x: 0,
            position_y: 0,
            layout_mode: "flex".into(),
            flex_direction: "row".into(),
            layout_gap: 16,
            grid_columns: 2,
            filter_css: String::new(),
            blend_mode: "normal".into(),
            box_shadow: String::new(),
            text_shadow: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Element {
    pub id: u64,
    pub kind: ElementKind,
    pub name: String,
    pub content: String,
    pub href: String,
    pub asset_path: String,
    pub original_asset_path: String,
    pub visible: bool,
    pub locked: bool,
    pub style: ElementStyle,
    pub parent_id: Option<u64>,
    pub component_id: Option<u64>,
    pub component_instance_id: Option<u64>,
    pub component_part_id: Option<u64>,
}
impl Default for Element {
    fn default() -> Self {
        Self::new(ElementKind::Paragraph)
    }
}
impl Element {
    pub fn new(kind: ElementKind) -> Self {
        let (name, content) = match kind {
            ElementKind::Heading => ("Título", "Seu título aqui"),
            ElementKind::Paragraph => ("Parágrafo", "Digite seu texto aqui."),
            ElementKind::Button => ("Botão", "Clique aqui"),
            ElementKind::Section => ("Seção", "Nova seção"),
            ElementKind::Image => ("Imagem", "Descrição da imagem"),
            ElementKind::Link => ("Link", "Acessar página"),
            ElementKind::Divider => ("Divisor", ""),
            ElementKind::Spacer => ("Espaçador", ""),
            ElementKind::List => ("Lista", "Primeiro item\nSegundo item\nTerceiro item"),
            ElementKind::Container => ("Container", "Conteúdo do container"),
        };
        let mut style = ElementStyle::default();
        match kind {
            ElementKind::Heading => {
                style.font_size = 32;
                style.font_weight = 800;
            }
            ElementKind::Button => {
                style.color = "#ffffff".into();
                style.background = "#536dfe".into();
                style.font_weight = 700;
                style.border_radius = 7;
            }
            ElementKind::Section | ElementKind::Container => {
                style.padding = 24;
            }
            _ => {}
        }
        Self {
            id: next_id(),
            kind,
            name: name.into(),
            content: content.into(),
            href: "#".into(),
            asset_path: String::new(),
            original_asset_path: String::new(),
            visible: true,
            locked: false,
            style,
            parent_id: None,
            component_id: None,
            component_instance_id: None,
            component_part_id: None,
        }
    }
    pub fn label(&self) -> String {
        let preview = self.content.lines().next().unwrap_or("");
        if preview.is_empty() {
            format!("{} · #{}", self.kind.label(), self.id)
        } else {
            format!(
                "{} · {}",
                self.kind.label(),
                preview.chars().take(42).collect::<String>()
            )
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ReusableComponent {
    pub id: u64,
    pub name: String,
    pub elements: Vec<Element>,
}
impl Default for ReusableComponent {
    fn default() -> Self {
        Self {
            id: next_id(),
            name: "Componente".into(),
            elements: Vec::new(),
        }
    }
}
impl ReusableComponent {
    pub fn new(name: &str, elements: Vec<Element>) -> Self {
        Self {
            id: next_id(),
            name: name.into(),
            elements,
        }
    }
}
pub fn generate_id() -> u64 {
    next_id()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Page {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub elements: Vec<Element>,
}
impl Default for Page {
    fn default() -> Self {
        Self::new("Página")
    }
}
impl Page {
    pub fn new(name: &str) -> Self {
        Self {
            id: next_id(),
            name: name.into(),
            slug: slugify(name),
            elements: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Project {
    pub schema_version: u32,
    pub name: String,
    pub pages: Vec<Page>,
    pub active_page: usize,
    pub assets: Vec<String>,
    pub theme: String,
    pub animations_enabled: bool,
    pub custom_css: String,
    pub custom_js: String,
    pub components: Vec<ReusableComponent>,
}
impl Default for Project {
    fn default() -> Self {
        let mut home = Page::new("Início");
        let mut title = Element::new(ElementKind::Heading);
        title.content = "Seu próximo grande projeto começa aqui.".into();
        title.style.font_size = 40;
        title.style.position_y = 0;
        home.elements.push(title);
        let mut intro = Element::new(ElementKind::Paragraph);
        intro.content =
            "Crie uma experiência incrível para seus visitantes com um site moderno e responsivo."
                .into();
        intro.style.font_size = 18;
        intro.style.color = "#667085".into();
        intro.style.position_y = 120;
        home.elements.push(intro);
        let mut button = Element::new(ElementKind::Button);
        button.content = "Começar agora".into();
        button.href = "#contato".into();
        button.style.position_y = 240;
        home.elements.push(button);
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            name: "Meu primeiro site".into(),
            pages: vec![home],
            active_page: 0,
            assets: Vec::new(),
            theme: "midnight".into(),
            animations_enabled: true,
            custom_css: String::new(),
            custom_js: String::new(),
            components: Vec::new(),
        }
    }
}
impl Project {
    pub fn active_page(&self) -> Option<&Page> {
        self.pages.get(self.active_page)
    }
    pub fn active_page_mut(&mut self) -> Option<&mut Page> {
        self.pages.get_mut(self.active_page)
    }
    pub fn save(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        fs::write(
            path,
            serde_json::to_vec_pretty(self).map_err(io::Error::other)?,
        )
    }
    pub fn load(path: impl AsRef<Path>) -> io::Result<Self> {
        let data = fs::read(path)?;
        let value: serde_json::Value = serde_json::from_slice(&data).map_err(io::Error::other)?;
        let mut project: Self = if value.get("pages").is_some() {
            serde_json::from_value(value).map_err(io::Error::other)?
        } else {
            #[derive(Deserialize, Default)]
            #[serde(default)]
            struct LegacyProject {
                name: String,
                elements: Vec<Element>,
            }
            let legacy: LegacyProject = serde_json::from_value(value).map_err(io::Error::other)?;
            let mut page = Page::new("Início");
            page.elements = legacy.elements;
            Self {
                schema_version: 2,
                name: if legacy.name.is_empty() {
                    "Meu primeiro site".into()
                } else {
                    legacy.name
                },
                pages: vec![page],
                ..Self::default()
            }
        };
        if project.schema_version > CURRENT_SCHEMA_VERSION {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "Este projeto usa o formato {} e foi criado por uma versão mais nova do OpenWeb Editor (suportado: {}). Abra-o em uma versão compatível para evitar perda de dados.",
                    project.schema_version, CURRENT_SCHEMA_VERSION
                ),
            ));
        }
        if project.pages.is_empty() {
            project.pages.push(Page::new("Início"));
        }
        if project.schema_version < 3 {
            for page in &mut project.pages {
                if page.elements.len() > 1
                    && page.elements.iter().all(|element| {
                        element.style.position_x == 0 && element.style.position_y == 0
                    })
                {
                    for (index, element) in page.elements.iter_mut().enumerate() {
                        element.style.position_y = index as i32 * 120;
                    }
                }
            }
            project.schema_version = 3;
        }
        if project.schema_version < 4 {
            project.components = Vec::new();
            project.schema_version = 4;
        }
        if project.schema_version < 5 {
            project.schema_version = 5;
        }
        if project.schema_version < 6 {
            project.schema_version = 6;
        }
        if project.schema_version < 7 {
            project.schema_version = 7;
        }
        project.active_page = project.active_page.min(project.pages.len() - 1);
        let max_id = project
            .pages
            .iter()
            .flat_map(|page| {
                std::iter::once(page.id).chain(page.elements.iter().flat_map(|element| {
                    [
                        element.id,
                        element.parent_id.unwrap_or(0),
                        element.component_id.unwrap_or(0),
                        element.component_instance_id.unwrap_or(0),
                        element.component_part_id.unwrap_or(0),
                    ]
                }))
            })
            .chain(project.components.iter().flat_map(|component| {
                std::iter::once(component.id).chain(component.elements.iter().flat_map(|element| {
                    [
                        element.id,
                        element.parent_id.unwrap_or(0),
                        element.component_id.unwrap_or(0),
                        element.component_instance_id.unwrap_or(0),
                        element.component_part_id.unwrap_or(0),
                    ]
                }))
            }))
            .max()
            .unwrap_or(0);
        NEXT_ID.fetch_max(max_id.saturating_add(1), Ordering::Relaxed);
        Ok(project)
    }
    pub fn add_page(&mut self, name: &str) {
        let mut page = Page::new(name);
        let base = if page.slug.is_empty() {
            "pagina".to_string()
        } else {
            page.slug.clone()
        };
        let mut candidate = base.clone();
        let mut suffix = 2;
        while self.pages.iter().any(|p| p.slug == candidate) {
            candidate = format!("{base}-{suffix}");
            suffix += 1;
        }
        page.slug = candidate;
        self.pages.push(page);
        self.active_page = self.pages.len() - 1;
    }
    pub fn import_asset(
        &mut self,
        source: &Path,
        project_file: Option<&Path>,
    ) -> io::Result<String> {
        let base = project_file
            .and_then(Path::parent)
            .unwrap_or_else(|| Path::new("."));
        let dir = base.join("assets");
        fs::create_dir_all(&dir)?;
        let filename = source
            .file_name()
            .ok_or_else(|| io::Error::other("Nome de arquivo inválido"))?;
        let mut target = dir.join(filename);
        if target.exists() {
            let stem = source
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("asset");
            let ext = source.extension().and_then(|s| s.to_str()).unwrap_or("bin");
            target = dir.join(format!("{stem}-{}.{}", next_id(), ext));
        }
        let same_file = source
            .canonicalize()
            .ok()
            .zip(target.canonicalize().ok())
            .map(|(a, b)| a == b)
            .unwrap_or(false);
        if !same_file {
            fs::copy(source, &target)?;
        }
        let relative = target
            .strip_prefix(base)
            .unwrap_or(&target)
            .to_string_lossy()
            .replace('\\', "/");
        self.assets.push(relative.clone());
        Ok(relative)
    }
}
pub fn slugify(value: &str) -> String {
    let slug = value
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c
            } else if c.is_whitespace() || c == '-' || c == '_' {
                '-'
            } else {
                ' '
            }
        })
        .collect::<String>();
    slug.split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_project_has_home_page_and_starter_content() {
        let project = Project::default();
        assert_eq!(project.pages.len(), 1);
        assert_eq!(project.pages[0].name, "Início");
        assert_eq!(project.pages[0].elements.len(), 3);
        assert_eq!(project.schema_version, 7);
        assert_eq!(project.pages[0].elements[2].style.position_y, 240);
    }
    #[test]
    fn page_slugs_are_unique() {
        let mut project = Project::default();
        project.add_page("Contato");
        project.add_page("Contato");
        assert_eq!(project.pages[1].slug, "contato");
        assert_eq!(project.pages[2].slug, "contato-2");
    }
    #[test]
    fn legacy_single_page_projects_are_migrated() {
        let path = std::env::temp_dir().join(format!("owe-legacy-{}.json", std::process::id()));
        fs::write(&path,r#"{"name":"Antigo","elements":[{"id":7,"kind":"heading","name":"Título","content":"Olá"},{"id":8,"kind":"paragraph","name":"Parágrafo","content":"Texto"}]}"#).unwrap();
        let loaded = Project::load(&path).unwrap();
        assert_eq!(loaded.name, "Antigo");
        assert_eq!(loaded.pages[0].elements.len(), 2);
        assert_eq!(loaded.schema_version, 7);
        assert_eq!(loaded.pages[0].elements[1].style.position_y, 120);
        let new_element = Element::new(ElementKind::Paragraph);
        assert!(new_element.id > 7);
        let _ = fs::remove_file(path);
    }
    #[test]
    fn newer_project_schema_is_rejected_without_downgrading() {
        let path =
            std::env::temp_dir().join(format!("owe-future-schema-{}.owe", std::process::id()));
        let mut project = Project::default();
        project.schema_version = CURRENT_SCHEMA_VERSION + 1;
        project.save(&path).unwrap();
        let error = Project::load(&path).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn loading_reserves_ids_used_by_component_instance_references() {
        let path =
            std::env::temp_dir().join(format!("owe-id-reservation-{}.owe", std::process::id()));
        let mut project = Project::default();
        project.pages[0].elements[0].component_instance_id = Some(50_000);
        project.save(&path).unwrap();
        let _loaded = Project::load(&path).unwrap();
        let next = Element::new(ElementKind::Paragraph);
        assert!(next.id > 50_000);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn project_round_trip_preserves_pages() {
        let path = std::env::temp_dir().join(format!("owe-roundtrip-{}.owe", std::process::id()));
        let mut project = Project::default();
        project.add_page("Contato");
        project.save(&path).unwrap();
        let loaded = Project::load(&path).unwrap();
        assert_eq!(loaded.pages.len(), 2);
        assert_eq!(loaded.pages[1].slug, "contato");
        let _ = fs::remove_file(path);
    }
}
