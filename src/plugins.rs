use serde::Deserialize;
use std::{collections::HashSet, fs, path::{Path, PathBuf}};

#[derive(Debug, Deserialize)]
#[serde(default)]
struct PluginManifest {
    id: String,
    name: String,
    version: String,
    enabled: bool,
    actions: Vec<PluginCommand>,
}
impl Default for PluginManifest {
    fn default() -> Self { Self { id:String::new(), name:String::new(), version:"1.0.0".into(), enabled:true, actions:Vec::new() } }
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct PluginCommand {
    pub plugin_name: String,
    pub label: String,
    pub kind: String,
    pub name: String,
    pub content: String,
    pub href: String,
    pub css: String,
    pub js: String,
}

#[derive(Debug, Default)]
pub struct PluginRegistry {
    pub commands: Vec<PluginCommand>,
    pub plugin_count: usize,
}

impl PluginRegistry {
    pub fn discover() -> Self {
        let mut roots=Vec::new();
        if let Ok(cwd)=std::env::current_dir(){roots.push(cwd.join("plugins"));}
        if let Ok(exe)=std::env::current_exe(){if let Some(parent)=exe.parent(){roots.push(parent.join("plugins"));}}
        let config=if let Some(path)=std::env::var_os("APPDATA"){Some(PathBuf::from(path).join("OpenWebEditor").join("plugins"))}
            else{std::env::var_os("HOME").map(|p|PathBuf::from(p).join(".local").join("share").join("OpenWebEditor").join("plugins"))};
        if let Some(path)=config{roots.push(path);}
        let mut seen=HashSet::new();
        let mut registry=Self::default();
        for root in roots {
            if !root.is_dir(){continue;}
            let Ok(entries)=fs::read_dir(&root) else{continue;};
            for entry in entries.flatten() {
                let folder=entry.path();
                if !folder.is_dir(){continue;}
                let manifest_path=folder.join("plugin.json");
                let Ok(bytes)=fs::read(&manifest_path) else{continue;};
                let Ok(manifest)=serde_json::from_slice::<PluginManifest>(&bytes) else{continue;};
                if !manifest.enabled || manifest.id.is_empty() || !seen.insert(manifest.id.clone()){continue;}
                registry.plugin_count+=1;
                for mut action in manifest.actions {
                    if action.label.trim().is_empty(){continue;}
                    action.plugin_name=if manifest.name.is_empty(){manifest.id.clone()}else{manifest.name.clone()};
                    registry.commands.push(action);
                }
            }
        }
        registry
    }

    pub fn labels(&self)->Vec<String>{
        self.commands.iter().map(|action|format!("{}  ·  {}",action.plugin_name,action.label)).collect()
    }

    pub fn get(&self,index:usize)->Option<&PluginCommand>{self.commands.get(index)}
}

pub fn plugin_roots_documentation()->&'static Path { Path::new("plugins") }
