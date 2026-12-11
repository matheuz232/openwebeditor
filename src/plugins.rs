//! Discovery and validation for declarative OpenWeb Editor extensions.
//!
//! Plugins are data packages, not native dynamic libraries. Discovery never runs
//! plugin code. CSS/JS actions are copied into the user's website project only
//! after the user explicitly invokes the corresponding action in the editor.
use serde::Deserialize;
use std::{collections::HashSet, fs, path::{Path, PathBuf}};

pub const EDITOR_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const PLUGIN_API_VERSION: u32 = 1;
const MAX_MANIFEST_BYTES: u64 = 1024 * 1024;
const MAX_ACTIONS: usize = 100;
const MAX_ACTION_TEXT: usize = 128 * 1024;
const MAX_LABEL: usize = 120;

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
struct PluginManifest {
    id: String, name: String, version: String, description: String,
    author: String, license: String, homepage: String, enabled: bool,
    api_version: u32, min_editor_version: String, categories: Vec<String>,
    tags: Vec<String>, permissions: Vec<String>, actions: Vec<PluginCommand>,
}
impl Default for PluginManifest {
    fn default() -> Self {
        Self {
            id: String::new(), name: String::new(), version: "0.0.0".into(),
            description: String::new(), author: String::new(), license: String::new(),
            homepage: String::new(), enabled: true, api_version: PLUGIN_API_VERSION,
            min_editor_version: "0.1.0".into(), categories: Vec::new(),
            tags: Vec::new(), permissions: Vec::new(), actions: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct PluginCommand {
    #[serde(skip)] pub plugin_name: String,
    #[serde(skip)] pub plugin_id: String,
    pub label: String, pub description: String, pub kind: String,
    pub name: String, pub content: String, pub href: String, pub css: String, pub js: String,
}

#[derive(Debug, Clone, Default)]
pub struct PluginInfo {
    pub id: String, pub name: String, pub version: String, pub description: String,
    pub author: String, pub license: String, pub homepage: String, pub path: PathBuf,
    pub enabled: bool, pub api_version: u32, pub min_editor_version: String,
    pub categories: Vec<String>, pub tags: Vec<String>,
    pub declared_permissions: Vec<String>, pub action_count: usize,
}
#[derive(Debug, Clone)]
pub struct PluginDiagnostic {
    pub plugin_id: String, pub path: PathBuf, pub message: String,
}
#[derive(Debug, Default)]
pub struct PluginRegistry {
    pub commands: Vec<PluginCommand>,
    pub installed: Vec<PluginInfo>,
    pub diagnostics: Vec<PluginDiagnostic>,
}

impl PluginRegistry {
    pub fn discover() -> Self {
        let mut registry = Self::default();
        let mut roots = plugin_roots();
        roots.dedup();
        let mut seen = HashSet::new();

        for root in roots {
            if !root.is_dir() { continue; }
            let Ok(entries) = fs::read_dir(&root) else {
                registry.diagnostics.push(diagnostic(&root, "", "Não foi possível ler a pasta de extensões."));
                continue;
            };
            let mut entries = entries.flatten().collect::<Vec<_>>();
            entries.sort_by_key(|entry| entry.file_name());

            for entry in entries {
                let folder = entry.path();
                if !folder.is_dir() { continue; }
                let manifest_path = folder.join("plugin.json");
                let metadata = match fs::metadata(&manifest_path) {
                    Ok(meta) if meta.is_file() => meta,
                    _ => continue,
                };
                if metadata.len() > MAX_MANIFEST_BYTES {
                    registry.diagnostics.push(diagnostic(&folder, "", "Manifesto excede o limite de 1 MiB e foi ignorado."));
                    continue;
                }
                let bytes = match fs::read(&manifest_path) {
                    Ok(bytes) => bytes,
                    Err(error) => {
                        registry.diagnostics.push(diagnostic(&folder, "", &format!("Falha ao ler manifesto: {error}")));
                        continue;
                    }
                };
                let manifest = match serde_json::from_slice::<PluginManifest>(&bytes) {
                    Ok(manifest) => manifest,
                    Err(error) => {
                        registry.diagnostics.push(diagnostic(&folder, "", &format!("plugin.json inválido: {error}")));
                        continue;
                    }
                };
                if !valid_plugin_id(&manifest.id) {
                    registry.diagnostics.push(diagnostic(&folder, &manifest.id, "ID inválido. Use letras minúsculas, números e hífens."));
                    continue;
                }
                if !seen.insert(manifest.id.clone()) {
                    registry.diagnostics.push(diagnostic(&folder, &manifest.id, "ID duplicado; a primeira extensão encontrada tem prioridade."));
                    continue;
                }
                if manifest.api_version > PLUGIN_API_VERSION {
                    registry.diagnostics.push(diagnostic(&folder, &manifest.id, &format!(
                        "Extensão requer API {}, mas esta versão suporta API {}.", manifest.api_version, PLUGIN_API_VERSION)));
                    continue;
                }
                if !compatible_version(&manifest.min_editor_version, EDITOR_VERSION) {
                    registry.diagnostics.push(diagnostic(&folder, &manifest.id, &format!(
                        "Requer OpenWeb Editor {} ou superior.", manifest.min_editor_version)));
                    continue;
                }
                if manifest.actions.len() > MAX_ACTIONS {
                    registry.diagnostics.push(diagnostic(&folder, &manifest.id, &format!(
                        "Limite de {MAX_ACTIONS} ações por extensão excedido.")));
                    continue;
                }

                let info = PluginInfo {
                    id: manifest.id.clone(),
                    name: if manifest.name.trim().is_empty() { manifest.id.clone() } else { manifest.name.clone() },
                    version: manifest.version.clone(), description: manifest.description.clone(),
                    author: manifest.author.clone(), license: manifest.license.clone(),
                    homepage: manifest.homepage.clone(), path: folder.clone(),
                    enabled: manifest.enabled, api_version: manifest.api_version,
                    min_editor_version: manifest.min_editor_version.clone(),
                    categories: manifest.categories.clone(), tags: manifest.tags.clone(),
                    declared_permissions: manifest.permissions.clone(), action_count: manifest.actions.len(),
                };
                registry.installed.push(info.clone());
                if !manifest.enabled { continue; }

                for mut action in manifest.actions {
                    if let Err(message) = validate_action(&action) {
                        registry.diagnostics.push(diagnostic(&folder, &manifest.id,
                            &format!("Ação '{}' ignorada: {message}", action.label)));
                        continue;
                    }
                    action.plugin_name = info.name.clone();
                    action.plugin_id = info.id.clone();
                    registry.commands.push(action);
                }
            }
        }
        registry
    }

    pub fn labels(&self) -> Vec<String> {
        self.commands.iter().map(|action| format!("{}  ·  {}", action.plugin_name, action.label)).collect()
    }
    pub fn get(&self, index: usize) -> Option<&PluginCommand> { self.commands.get(index) }
    pub fn plugin_count(&self) -> usize { self.installed.iter().filter(|plugin| plugin.enabled).count() }
    pub fn action_count(&self) -> usize { self.commands.len() }
}

fn plugin_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Ok(cwd) = std::env::current_dir() { roots.push(cwd.join("plugins")); }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() { roots.push(parent.join("plugins")); }
    }
    if let Some(path) = std::env::var_os("APPDATA") {
        roots.push(PathBuf::from(path).join("OpenWebEditor").join("plugins"));
    }
    if let Some(path) = std::env::var_os("XDG_DATA_HOME") {
        roots.push(PathBuf::from(path).join("OpenWebEditor").join("plugins"));
    } else if let Some(home) = std::env::var_os("HOME") {
        roots.push(PathBuf::from(home).join(".local/share/OpenWebEditor/plugins"));
    }
    roots
}
fn diagnostic(folder: &Path, id: &str, message: &str) -> PluginDiagnostic {
    PluginDiagnostic { plugin_id: id.to_string(), path: folder.to_path_buf(), message: message.to_string() }
}
fn valid_plugin_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.as_bytes()[0].is_ascii_lowercase()
        && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !id.ends_with('-') && !id.contains("--")
}
fn validate_action(action: &PluginCommand) -> Result<(), String> {
    if action.label.trim().is_empty() { return Err("o rótulo está vazio".into()); }
    if action.label.chars().count() > MAX_LABEL { return Err(format!("o rótulo ultrapassa {MAX_LABEL} caracteres")); }
    if action.name.len() > MAX_ACTION_TEXT || action.content.len() > MAX_ACTION_TEXT
        || action.href.len() > MAX_ACTION_TEXT || action.css.len() > MAX_ACTION_TEXT
        || action.js.len() > MAX_ACTION_TEXT {
        return Err("um campo de conteúdo ultrapassa 128 KiB".into());
    }
    match action.kind.as_str() {
        "heading" | "paragraph" | "button" | "section" | "link" | "image"
        | "divider" | "spacer" | "list" | "container" | "css" | "js" => Ok(()),
        _ => Err(format!("tipo de ação desconhecido: '{}'", action.kind)),
    }
}
fn compatible_version(required: &str, current: &str) -> bool {
    fn pair(value: &str) -> Option<(u64, u64)> {
        let mut parts = value.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor_text = parts.next().unwrap_or("0").split(['-', '+']).next()?;
        let minor = minor_text.parse().ok()?;
        Some((major, minor))
    }
    match (pair(required), pair(current)) {
        (Some((r_major, r_minor)), Some((c_major, c_minor))) =>
            c_major > r_major || (c_major == r_major && c_minor >= r_minor),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plugin_ids_are_restricted_to_safe_slugs() {
        assert!(valid_plugin_id("my-plugin-2"));
        assert!(!valid_plugin_id("../outside"));
        assert!(!valid_plugin_id("Uppercase"));
        assert!(!valid_plugin_id("double--dash"));
    }
    #[test]
    fn action_kinds_are_allowlisted() {
        let valid = PluginCommand { label: "Insert".into(), kind: "heading".into(), ..Default::default() };
        let invalid = PluginCommand { label: "Run".into(), kind: "shell".into(), ..Default::default() };
        assert!(validate_action(&valid).is_ok());
        assert!(validate_action(&invalid).is_err());
    }
    #[test]
    fn version_compatibility_rejects_newer_requirements() {
        assert!(compatible_version("0.1.0", "0.1.2"));
        assert!(compatible_version("0.1.0", "0.2.0"));
        assert!(!compatible_version("0.2.0", "0.1.9"));
        assert!(!compatible_version("not-a-version", "0.1.0"));
    }
}
