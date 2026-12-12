//! Safe discovery for declarative OpenWeb Editor extensions.
use serde::Deserialize;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

pub const EDITOR_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const PLUGIN_API_VERSION: u32 = 1;
const MAX_MANIFEST_BYTES: u64 = 1024 * 1024;
const MAX_ACTIONS: usize = 100;
const MAX_ACTION_TEXT: usize = 128 * 1024;
const MAX_LABEL: usize = 120;

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
struct PluginManifest {
    id: String,
    name: String,
    version: String,
    description: String,
    author: String,
    license: String,
    homepage: String,
    enabled: bool,
    api_version: u32,
    min_editor_version: String,
    categories: Vec<String>,
    tags: Vec<String>,
    permissions: Vec<String>,
    actions: Vec<PluginCommand>,
}
impl Default for PluginManifest {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            version: "0.0.0".into(),
            description: String::new(),
            author: String::new(),
            license: String::new(),
            homepage: String::new(),
            enabled: true,
            api_version: PLUGIN_API_VERSION,
            min_editor_version: "0.1.0".into(),
            categories: Vec::new(),
            tags: Vec::new(),
            permissions: Vec::new(),
            actions: Vec::new(),
        }
    }
}
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct PluginCommand {
    #[serde(skip)]
    pub plugin_name: String,
    #[serde(skip)]
    pub plugin_id: String,
    pub label: String,
    pub description: String,
    pub kind: String,
    pub name: String,
    pub content: String,
    pub href: String,
    pub css: String,
    pub js: String,
}
#[derive(Debug, Clone, Default)]
pub struct PluginInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub license: String,
    pub homepage: String,
    pub path: PathBuf,
    pub enabled: bool,
    pub api_version: u32,
    pub min_editor_version: String,
    pub categories: Vec<String>,
    pub tags: Vec<String>,
    pub declared_permissions: Vec<String>,
    pub action_count: usize,
}
#[derive(Debug, Clone)]
pub struct PluginDiagnostic {
    pub plugin_id: String,
    pub path: PathBuf,
    pub message: String,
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
            if !root.is_dir() {
                continue;
            }
            let Ok(entries) = fs::read_dir(&root) else {
                registry.diagnostics.push(diagnostic(
                    &root,
                    "",
                    "Não foi possível ler a pasta de extensões.",
                ));
                continue;
            };
            let mut entries = entries.flatten().collect::<Vec<_>>();
            entries.sort_by_key(|entry| entry.file_name());
            for entry in entries {
                let folder = entry.path();
                if !folder.is_dir() {
                    continue;
                }
                let manifest_path = folder.join("plugin.json");
                let metadata = match fs::metadata(&manifest_path) {
                    Ok(m) if m.is_file() => m,
                    _ => continue,
                };
                if metadata.len() > MAX_MANIFEST_BYTES {
                    registry
                        .diagnostics
                        .push(diagnostic(&folder, "", "Manifesto excede 1 MiB."));
                    continue;
                }
                let bytes = match fs::read(&manifest_path) {
                    Ok(v) => v,
                    Err(e) => {
                        registry.diagnostics.push(diagnostic(
                            &folder,
                            "",
                            &format!("Falha ao ler manifesto: {e}"),
                        ));
                        continue;
                    }
                };
                let manifest = match serde_json::from_slice::<PluginManifest>(&bytes) {
                    Ok(v) => v,
                    Err(e) => {
                        registry.diagnostics.push(diagnostic(
                            &folder,
                            "",
                            &format!("plugin.json inválido: {e}"),
                        ));
                        continue;
                    }
                };
                if !valid_plugin_id(&manifest.id) {
                    registry.diagnostics.push(diagnostic(
                        &folder,
                        &manifest.id,
                        "ID inválido; use letras minúsculas, números e hífens.",
                    ));
                    continue;
                }
                if !seen.insert(manifest.id.clone()) {
                    registry.diagnostics.push(diagnostic(
                        &folder,
                        &manifest.id,
                        "ID duplicado; a primeira extensão encontrada tem prioridade.",
                    ));
                    continue;
                }
                if manifest.api_version > PLUGIN_API_VERSION {
                    registry.diagnostics.push(diagnostic(
                        &folder,
                        &manifest.id,
                        &format!(
                            "Requer API {}, suportada: {}.",
                            manifest.api_version, PLUGIN_API_VERSION
                        ),
                    ));
                    continue;
                }
                if !compatible_version(&manifest.min_editor_version, EDITOR_VERSION) {
                    registry.diagnostics.push(diagnostic(
                        &folder,
                        &manifest.id,
                        &format!(
                            "Requer OpenWeb Editor {} ou superior.",
                            manifest.min_editor_version
                        ),
                    ));
                    continue;
                }
                if manifest.actions.len() > MAX_ACTIONS {
                    registry.diagnostics.push(diagnostic(
                        &folder,
                        &manifest.id,
                        &format!("Limite de {MAX_ACTIONS} ações excedido."),
                    ));
                    continue;
                }
                let info = PluginInfo {
                    id: manifest.id.clone(),
                    name: if manifest.name.trim().is_empty() {
                        manifest.id.clone()
                    } else {
                        manifest.name.clone()
                    },
                    version: manifest.version.clone(),
                    description: manifest.description.clone(),
                    author: manifest.author.clone(),
                    license: manifest.license.clone(),
                    homepage: manifest.homepage.clone(),
                    path: folder.clone(),
                    enabled: manifest.enabled,
                    api_version: manifest.api_version,
                    min_editor_version: manifest.min_editor_version.clone(),
                    categories: manifest.categories.clone(),
                    tags: manifest.tags.clone(),
                    declared_permissions: manifest.permissions.clone(),
                    action_count: manifest.actions.len(),
                };
                registry.installed.push(info.clone());
                if !manifest.enabled {
                    continue;
                }
                for mut action in manifest.actions {
                    if let Err(message) = validate_action(&action) {
                        registry.diagnostics.push(diagnostic(
                            &folder,
                            &manifest.id,
                            &format!("Ação '{}' ignorada: {message}", action.label),
                        ));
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
    /// Installs a user-selected plugin folder into the per-user plugin directory.
    /// Only regular files are copied; symlinks are rejected.
    pub fn install_from_folder(source: &Path) -> Result<PathBuf, String> {
        let manifest_path = source.join("plugin.json");
        let metadata =
            fs::metadata(&manifest_path).map_err(|e| format!("plugin.json não encontrado: {e}"))?;
        if metadata.len() > MAX_MANIFEST_BYTES {
            return Err("Manifesto excede 1 MiB.".into());
        }
        let bytes = fs::read(&manifest_path).map_err(|e| format!("Falha ao ler manifesto: {e}"))?;
        let manifest: PluginManifest =
            serde_json::from_slice(&bytes).map_err(|e| format!("Manifesto inválido: {e}"))?;
        if !valid_plugin_id(&manifest.id) {
            return Err("ID inválido no manifesto.".into());
        }
        if manifest.api_version > PLUGIN_API_VERSION {
            return Err("O plugin exige uma API mais nova.".into());
        }
        if !compatible_version(&manifest.min_editor_version, EDITOR_VERSION) {
            return Err(format!(
                "O plugin exige a versão {} ou superior.",
                manifest.min_editor_version
            ));
        }
        if manifest.actions.len() > MAX_ACTIONS {
            return Err("O plugin excede o limite de ações.".into());
        }
        for action in &manifest.actions {
            validate_action(action).map_err(|e| format!("Ação inválida: {e}"))?;
        }
        let root = user_plugin_root()?;
        fs::create_dir_all(&root)
            .map_err(|e| format!("Não foi possível criar a pasta de plugins: {e}"))?;
        let destination = root.join(&manifest.id);
        if destination.exists() {
            return Err(
                "Já existe um plugin com esse ID. Remova a versão anterior primeiro.".into(),
            );
        }
        let mut copied = 0usize;
        let mut total_bytes = 0u64;
        if let Err(error) = copy_plugin_tree(source, &destination, &mut copied, &mut total_bytes, 0)
        {
            let _ = fs::remove_dir_all(&destination);
            return Err(error);
        }
        Ok(destination)
    }

    pub fn labels(&self) -> Vec<String> {
        self.commands
            .iter()
            .map(|a| format!("{}  ·  {}", a.plugin_name, a.label))
            .collect()
    }
    pub fn get(&self, index: usize) -> Option<&PluginCommand> {
        self.commands.get(index)
    }
    pub fn plugin_count(&self) -> usize {
        self.installed.iter().filter(|p| p.enabled).count()
    }
    pub fn action_count(&self) -> usize {
        self.commands.len()
    }
}

fn user_plugin_root() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("APPDATA") {
        return Ok(PathBuf::from(path).join("OpenWebEditor/plugins"));
    }
    if let Some(path) = std::env::var_os("XDG_DATA_HOME") {
        return Ok(PathBuf::from(path).join("OpenWebEditor/plugins"));
    }
    if let Some(home) = std::env::var_os("HOME") {
        return Ok(PathBuf::from(home).join(".local/share/OpenWebEditor/plugins"));
    }
    Err("Não foi possível localizar a pasta de dados do usuário.".into())
}
fn copy_plugin_tree(
    source: &Path,
    destination: &Path,
    copied: &mut usize,
    total_bytes: &mut u64,
    depth: usize,
) -> Result<(), String> {
    if depth > 12 {
        return Err("O pacote excede 12 níveis de pastas.".into());
    }
    fs::create_dir_all(destination).map_err(|e| format!("Falha ao criar pasta do plugin: {e}"))?;
    let entries = fs::read_dir(source).map_err(|e| format!("Falha ao ler pacote: {e}"))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("Falha ao ler item do pacote: {e}"))?;
        let kind = entry
            .file_type()
            .map_err(|e| format!("Falha ao inspecionar item: {e}"))?;
        if kind.is_symlink() {
            return Err("O pacote contém link simbólico; instalação bloqueada.".into());
        }
        let target = destination.join(entry.file_name());
        if kind.is_dir() {
            copy_plugin_tree(&entry.path(), &target, copied, total_bytes, depth + 1)?;
        } else if kind.is_file() {
            *copied += 1;
            if *copied > 500 {
                return Err("O pacote excede 500 arquivos.".into());
            }
            let size = entry.metadata().map_err(|e| e.to_string())?.len();
            if size > 20 * 1024 * 1024 {
                return Err("Um arquivo do pacote excede 20 MiB.".into());
            }
            *total_bytes = (*total_bytes).saturating_add(size);
            if *total_bytes > 100 * 1024 * 1024 {
                return Err("O pacote excede 100 MiB no total.".into());
            }
            fs::copy(entry.path(), target).map_err(|e| format!("Falha ao copiar arquivo: {e}"))?;
        }
    }
    Ok(())
}
fn plugin_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        roots.push(cwd.join("plugins"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            roots.push(parent.join("plugins"));
        }
    }
    if let Some(path) = std::env::var_os("APPDATA") {
        roots.push(PathBuf::from(path).join("OpenWebEditor/plugins"));
    }
    if let Some(path) = std::env::var_os("XDG_DATA_HOME") {
        roots.push(PathBuf::from(path).join("OpenWebEditor/plugins"));
    } else if let Some(home) = std::env::var_os("HOME") {
        roots.push(PathBuf::from(home).join(".local/share/OpenWebEditor/plugins"));
    }
    roots
}
fn diagnostic(folder: &Path, id: &str, message: &str) -> PluginDiagnostic {
    PluginDiagnostic {
        plugin_id: id.into(),
        path: folder.into(),
        message: message.into(),
    }
}
fn valid_plugin_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id.as_bytes()[0].is_ascii_lowercase()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !id.ends_with('-')
        && !id.contains("--")
}
fn validate_action(a: &PluginCommand) -> Result<(), String> {
    if a.label.trim().is_empty() {
        return Err("rótulo vazio".into());
    }
    if a.label.chars().count() > MAX_LABEL {
        return Err(format!("rótulo maior que {MAX_LABEL} caracteres"));
    }
    if [
        a.name.len(),
        a.content.len(),
        a.href.len(),
        a.css.len(),
        a.js.len(),
    ]
    .iter()
    .any(|n| *n > MAX_ACTION_TEXT)
    {
        return Err("campo maior que 128 KiB".into());
    }
    match a.kind.as_str() {
        "heading" | "paragraph" | "button" | "section" | "link" | "image" | "divider"
        | "spacer" | "list" | "container" | "css" | "js" => Ok(()),
        _ => Err(format!("tipo desconhecido: '{}'", a.kind)),
    }
}
fn compatible_version(required: &str, current: &str) -> bool {
    fn pair(v: &str) -> Option<(u64, u64)> {
        let mut p = v.split('.');
        let major = p.next()?.parse().ok()?;
        let minor = p
            .next()
            .unwrap_or("0")
            .split(['-', '+'])
            .next()?
            .parse()
            .ok()?;
        Some((major, minor))
    }
    match (pair(required), pair(current)) {
        (Some((rm, rn)), Some((cm, cn))) => cm > rm || (cm == rm && cn >= rn),
        _ => false,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plugin_ids_are_restricted() {
        assert!(valid_plugin_id("my-plugin-2"));
        assert!(!valid_plugin_id("../outside"));
        assert!(!valid_plugin_id("Uppercase"));
        assert!(!valid_plugin_id("double--dash"));
    }
    #[test]
    fn action_kinds_are_allowlisted() {
        let good = PluginCommand {
            label: "Insert".into(),
            kind: "heading".into(),
            ..Default::default()
        };
        let bad = PluginCommand {
            label: "Run".into(),
            kind: "shell".into(),
            ..Default::default()
        };
        assert!(validate_action(&good).is_ok());
        assert!(validate_action(&bad).is_err());
    }
    #[test]
    fn version_compatibility_is_checked() {
        assert!(compatible_version("0.1.0", "0.1.2"));
        assert!(compatible_version("0.1.0", "0.2.0"));
        assert!(!compatible_version("0.2.0", "0.1.9"));
        assert!(!compatible_version("invalid", "0.1.0"));
    }
}
