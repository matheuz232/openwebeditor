use crate::project::{Element, Project};
use std::{fs, io, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

#[derive(Default)]
pub struct EditorState {
    pub project: Project,
    pub selected_element: Option<u64>,
    pub project_path: Option<PathBuf>,
    pub undo: Vec<Project>,
    pub redo: Vec<Project>,
    pub dirty: bool,
}

impl EditorState {
    pub fn new(project: Project) -> Self { Self { project, ..Self::default() } }
    fn checkpoint(&mut self) {
        self.undo.push(self.project.clone());
        if self.undo.len() > 100 { self.undo.remove(0); }
        self.redo.clear(); self.dirty = true;
    }
    pub fn undo(&mut self) -> bool {
        if let Some(previous) = self.undo.pop() {
            self.redo.push(self.project.clone()); self.project = previous;
            self.selected_element = None; self.dirty = true; true
        } else { false }
    }
    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo.pop() {
            self.undo.push(self.project.clone()); self.project = next;
            self.selected_element = None; self.dirty = true; true
        } else { false }
    }
    pub fn add_element(&mut self, element: Element) {
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() { let id = element.id; page.elements.push(element); self.selected_element = Some(id); }
    }
    pub fn selected(&self) -> Option<&Element> {
        let id = self.selected_element?;
        self.project.active_page()?.elements.iter().find(|e| e.id == id)
    }
    pub fn selected_mut(&mut self) -> Option<&mut Element> {
        let id = self.selected_element?;
        self.project.active_page_mut()?.elements.iter_mut().find(|e| e.id == id)
    }
    pub fn select(&mut self, id: Option<u64>) { self.selected_element = id; }
    pub fn update_selected(&mut self, edit: impl FnOnce(&mut Element)) {
        if self.selected().is_none() { return; }
        self.checkpoint();
        if let Some(element) = self.selected_mut() { edit(element); }
    }
    pub fn delete_selected(&mut self) {
        let Some(id) = self.selected_element else { return; };
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() { page.elements.retain(|e| e.id != id); }
        self.selected_element = None;
    }
    pub fn duplicate_selected(&mut self) {
        let Some(id) = self.selected_element else { return; };
        let Some(original) = self.project.active_page().and_then(|p| p.elements.iter().find(|e| e.id == id)).cloned() else { return; };
        self.checkpoint();
        let mut copy = original;
        copy.id = crate::project::Page::new("temporary").id;
        copy.name.push_str(" (cópia)");
        if let Some(page) = self.project.active_page_mut() {
            let at = page.elements.iter().position(|e| e.id == id).unwrap_or(page.elements.len());
            page.elements.insert(at + 1, copy.clone());
        }
        self.selected_element = Some(copy.id);
    }
    pub fn move_selected(&mut self, delta: isize) {
        let Some(id) = self.selected_element else { return; };
        let Some(page) = self.project.active_page() else { return; };
        let Some(from) = page.elements.iter().position(|e| e.id == id) else { return; };
        let to = (from as isize + delta).clamp(0, page.elements.len().saturating_sub(1) as isize) as usize;
        if from == to { return; }
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() {
            let element = page.elements.remove(from); page.elements.insert(to, element);
        }
    }
    pub fn add_page(&mut self, name: &str) { self.checkpoint(); self.project.add_page(name); }
    pub fn remove_active_page(&mut self) {
        if self.project.pages.len() <= 1 { return; }
        self.checkpoint(); let index=self.project.active_page;
        self.project.pages.remove(index); self.project.active_page=index.min(self.project.pages.len()-1);
        self.selected_element=None;
    }
    pub fn rename_active_page(&mut self, name: &str) {
        if self.project.active_page().is_none() { return; }
        self.checkpoint();
        let index=self.project.active_page;
        let mut slug=crate::project::slugify(name);
        if slug.is_empty(){slug=format!("pagina-{}",index+1);}
        let base=slug.clone();let mut suffix=2;
        while self.project.pages.iter().enumerate().any(|(i,p)|i!=index && p.slug==slug){slug=format!("{base}-{suffix}");suffix+=1;}
        if let Some(page)=self.project.active_page_mut(){page.name=name.to_string();page.slug=slug;}
    }
    pub fn select_page(&mut self, index: usize) {
        if index < self.project.pages.len() { self.project.active_page = index; self.selected_element = None; }
    }
    pub fn save(&mut self) -> io::Result<()> {
        let path = self.project_path.clone().unwrap_or_else(|| PathBuf::from("openwebeditor-project.owe"));
        backup_existing(&path)?;
        self.project.save(&path)?; self.project_path = Some(path); self.dirty = false; Ok(())
    }
    pub fn save_as(&mut self, path: PathBuf) -> io::Result<()> {
        backup_existing(&path)?;
        self.project.save(&path)?; self.project_path = Some(path); self.dirty = false; Ok(())
    }
    pub fn open(&mut self, path: PathBuf) -> io::Result<()> {
        let loaded = Project::load(&path)?;
        self.project = loaded; self.project_path = Some(path); self.selected_element = None;
        self.undo.clear(); self.redo.clear(); self.dirty = false; Ok(())
    }
    pub fn autosave(&self) -> io::Result<()> {
        let path=autosave_path(); self.project.save(&path)?;
        let mut sidecar=path.clone(); sidecar.set_extension("path");
        if let Some(project_path)=&self.project_path { fs::write(&sidecar,project_path.to_string_lossy().as_bytes())?; }
        else { let _=fs::remove_file(&sidecar); }
        Ok(())
    }
    pub fn restore_autosave() -> io::Result<Self> {
        let path=autosave_path();
        if path.is_file() {
            let project=Project::load(&path)?; let mut state=Self::new(project);
            let mut sidecar=path; sidecar.set_extension("path");
            if let Ok(saved_path)=fs::read_to_string(sidecar) { let candidate=PathBuf::from(saved_path); if candidate.is_file(){state.project_path=Some(candidate);} }
            Ok(state)
        } else { Err(io::Error::new(io::ErrorKind::NotFound,"Nenhum autosave disponível")) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{ElementKind, Element};
    #[test]
    fn add_undo_and_redo_work() {
        let mut state=EditorState::new(Project::default());
        let initial=state.project.active_page().unwrap().elements.len();
        state.add_element(Element::new(ElementKind::Heading));
        assert_eq!(state.project.active_page().unwrap().elements.len(),initial+1);
        assert!(state.undo());
        assert_eq!(state.project.active_page().unwrap().elements.len(),initial);
        assert!(state.redo());
        assert_eq!(state.project.active_page().unwrap().elements.len(),initial+1);
    }
    #[test]
    fn duplicate_and_delete_selected_work() {
        let mut state=EditorState::new(Project::default());
        let id=state.project.active_page().unwrap().elements[0].id;
        state.select(Some(id));state.duplicate_selected();
        assert_eq!(state.project.active_page().unwrap().elements.len(),4);
        state.delete_selected();
        assert_eq!(state.project.active_page().unwrap().elements.len(),3);
    }
    #[test]
    fn selected_element_can_be_reordered() {
        let mut state=EditorState::new(Project::default());
        let id=state.project.active_page().unwrap().elements[0].id;
        state.select(Some(id));state.move_selected(1);
        assert_eq!(state.project.active_page().unwrap().elements[1].id,id);
    }
}

fn autosave_path() -> PathBuf {
    let base=if let Some(path)=std::env::var_os("APPDATA"){PathBuf::from(path)}
        else if let Some(path)=std::env::var_os("HOME"){PathBuf::from(path).join(".local").join("share")}
        else{std::env::temp_dir()};
    base.join("OpenWebEditor").join("autosave.owe")
}
fn backup_existing(path:&PathBuf)->io::Result<()> {
    if !path.is_file(){return Ok(());}
    let parent=path.parent().unwrap_or_else(||std::path::Path::new("."));
    let backup_dir=parent.join("backups");fs::create_dir_all(&backup_dir)?;
    let filename=path.file_stem().and_then(|s|s.to_str()).unwrap_or("project");
    let extension=path.extension().and_then(|s|s.to_str()).unwrap_or("owe");
    let stamp=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    fs::copy(path,backup_dir.join(format!("{filename}-{stamp}.{extension}")))?;
    Ok(())
}
