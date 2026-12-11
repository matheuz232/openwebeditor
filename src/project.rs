use serde::{Deserialize, Serialize};
use std::{fs, io, path::{Path, PathBuf}, sync::atomic::{AtomicU64, Ordering}};

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn next_id() -> u64 { NEXT_ID.fetch_add(1, Ordering::Relaxed) }

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ElementKind {
    Heading, Paragraph, Button, Section, Image, Link, Divider, Spacer, List, Container,
}

impl Default for ElementKind { fn default() -> Self { Self::Paragraph } }

impl ElementKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Heading => "Título", Self::Paragraph => "Parágrafo", Self::Button => "Botão",
            Self::Section => "Seção", Self::Image => "Imagem", Self::Link => "Link",
            Self::Divider => "Divisor", Self::Spacer => "Espaçador", Self::List => "Lista",
            Self::Container => "Container",
        }
    }
    pub fn tag(self) -> &'static str {
        match self {
            Self::Heading => "h1", Self::Paragraph => "p", Self::Button | Self::Link => "a",
            Self::Section | Self::Container => "section", Self::Image => "img",
            Self::Divider => "hr", Self::Spacer => "div", Self::List => "ul",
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
    pub margin: u16,
    pub padding: u16,
    pub border_radius: u16,
    pub width: String,
    pub height: String,
}

impl Default for ElementStyle {
    fn default() -> Self {
        Self { color: "#202b3a".into(), background: "transparent".into(), font_size: 16,
            font_weight: 400, text_align: "left".into(), margin: 8, padding: 8,
            border_radius: 0, width: "auto".into(), height: "auto".into() }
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
    pub visible: bool,
    pub style: ElementStyle,
}

impl Default for Element {
    fn default() -> Self { Self::new(ElementKind::Paragraph) }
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
        Self { id: next_id(), kind, name: name.into(), content: content.into(),
            href: "#".into(), asset_path: String::new(), visible: true, style: ElementStyle::default() }
    }
    pub fn label(&self) -> String {
        let preview = self.content.lines().next().unwrap_or("");
        if preview.is_empty() { format!("{}  ·  #{}", self.kind.label(), self.id) }
        else { format!("{}  ·  {}", self.kind.label(), preview.chars().take(42).collect::<String>()) }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Page {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub elements: Vec<Element>,
}

impl Page {
    pub fn new(name: &str) -> Self {
        let slug = slugify(name);
        Self { id: next_id(), name: name.into(), slug, elements: Vec::new() }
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
    pub custom_css: String,
    pub custom_js: String,
}

impl Default for Project {
    fn default() -> Self {
        let mut home = Page::new("Início");
        let mut hero = Element::new(ElementKind::Heading);
        hero.content = "Seu próximo grande projeto começa aqui.".into();
        hero.style.font_size = 40;
        home.elements.push(hero);
        let mut intro = Element::new(ElementKind::Paragraph);
        intro.content = "Crie uma experiência incrível para seus visitantes com um site moderno e responsivo.".into();
        intro.style.font_size = 18;
        intro.style.color = "#667085".into();
        home.elements.push(intro);
        let mut cta = Element::new(ElementKind::Button);
        cta.content = "Começar agora".into();
        cta.href = "#contato".into();
        home.elements.push(cta);
        Self { schema_version: 2, name: "Meu primeiro site".into(), pages: vec![home],
            active_page: 0, assets: Vec::new(), theme: "midnight".into(),
            custom_css: String::new(), custom_js: String::new() }
    }
}

impl Project {
    pub fn active_page(&self) -> Option<&Page> { self.pages.get(self.active_page) }
    pub fn active_page_mut(&mut self) -> Option<&mut Page> { self.pages.get_mut(self.active_page) }
    pub fn save(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() { if !parent.as_os_str().is_empty() { fs::create_dir_all(parent)?; } }
        let data = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
        fs::write(path, data)
    }
    pub fn load(path: impl AsRef<Path>) -> io::Result<Self> {
        let data = fs::read(path)?;
        let mut project: Self = serde_json::from_slice(&data).map_err(io::Error::other)?;
        if project.pages.is_empty() { project.pages.push(Page::new("Início")); }
        project.active_page = project.active_page.min(project.pages.len() - 1);
        Ok(project)
    }
    pub fn add_page(&mut self, name: &str) { self.pages.push(Page::new(name)); self.active_page = self.pages.len()-1; }
    pub fn remove_active_page(&mut self) {
        if self.pages.len() > 1 { self.pages.remove(self.active_page); self.active_page = self.active_page.min(self.pages.len()-1); }
    }
    pub fn import_asset(&mut self, source: &Path, project_file: Option<&Path>) -> io::Result<String> {
        let base = project_file.and_then(Path::parent).unwrap_or_else(|| Path::new("."));
        let asset_dir = base.join("assets");
        fs::create_dir_all(&asset_dir)?;
        let filename = source.file_name().ok_or_else(|| io::Error::other("Nome de arquivo inválido"))?;
        let mut target = asset_dir.join(filename);
        if target.exists() {
            let stem = source.file_stem().and_then(|s| s.to_str()).unwrap_or("asset");
            let ext = source.extension().and_then(|s| s.to_str()).unwrap_or("bin");
            target = asset_dir.join(format!("{stem}-{}.{}", next_id(), ext));
        }
        fs::copy(source, &target)?;
        let relative = target.strip_prefix(base).unwrap_or(&target).to_string_lossy().replace('\\', "/");
        self.assets.push(relative.clone());
        Ok(relative)
    }
}

pub fn slugify(value: &str) -> String {
    let slug = value.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else if c.is_whitespace() || c == '-' || c == '_' { '-' } else { ' ' })
        .collect::<String>();
    slug.split('-').filter(|part| !part.is_empty()).collect::<Vec<_>>().join("-")
}
