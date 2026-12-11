use crate::project::{Element, Project};
use std::{fs, io, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

#[derive(Default)]
pub struct EditorState {
    pub project: Project,
    pub selected_element: Option<u64>,
    pub selected_elements: Vec<u64>,
    transform_active: bool,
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
            self.selected_element = None; self.selected_elements.clear(); self.dirty = true; true
        } else { false }
    }
    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo.pop() {
            self.undo.push(self.project.clone()); self.project = next;
            self.selected_element = None; self.selected_elements.clear(); self.dirty = true; true
        } else { false }
    }
    pub fn add_element(&mut self, element: Element) {
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() {
            let mut element = element;
            if element.style.position_x == 0 && element.style.position_y == 0 && !page.elements.is_empty() {
                element.style.position_y = page.elements.iter().map(|item| item.style.position_y).max().unwrap_or(0).saturating_add(120);
            }
            let id = element.id; page.elements.push(element); self.selected_element = Some(id); self.selected_elements = vec![id];
        }
    }
    pub fn add_elements(&mut self, mut elements: Vec<Element>) {
        if elements.is_empty() { return; }
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() {
            let base_y = page.elements.iter().map(|item| item.style.position_y.saturating_add(
                item.style.height.trim().strip_suffix("px").and_then(|v| v.parse::<i32>().ok()).unwrap_or(100)
            )).max().unwrap_or(-100).saturating_add(80).max(0);
            for element in &mut elements { element.style.position_y = element.style.position_y.saturating_add(base_y); }
            let ids = elements.iter().map(|element| element.id).collect::<Vec<_>>();
            page.elements.extend(elements);
            self.selected_elements = ids;
            self.selected_element = self.selected_elements.last().copied();
        }
    }
    pub fn selected(&self) -> Option<&Element> {
        let id = self.selected_element?;
        self.project.active_page()?.elements.iter().find(|e| e.id == id)
    }
    pub fn selected_mut(&mut self) -> Option<&mut Element> {
        let id = self.selected_element?;
        self.project.active_page_mut()?.elements.iter_mut().find(|e| e.id == id)
    }
    pub fn select(&mut self, id: Option<u64>) {
        self.selected_element = id;
        self.selected_elements = id.into_iter().collect();
    }
    pub fn toggle_selection(&mut self, id: u64) {
        if self.selected_elements.contains(&id) {
            self.selected_elements.retain(|selected| *selected != id);
            self.selected_element = self.selected_elements.last().copied();
        } else {
            self.selected_elements.push(id);
            self.selected_element = Some(id);
        }
    }
    pub fn select_all(&mut self) {
        self.selected_elements = self.project.active_page().map(|page| page.elements.iter().filter(|e| e.visible).map(|e| e.id).collect()).unwrap_or_default();
        self.selected_element = self.selected_elements.last().copied();
    }
    pub fn clear_selection(&mut self) {
        self.selected_elements.clear();
        self.selected_element = None;
    }
    pub fn move_selection_drag(&mut self, dx: i32, dy: i32) {
        let ids = self.selected_elements.clone();
        if ids.is_empty() { return; }
        if !self.transform_active { self.checkpoint(); self.transform_active = true; }
        if let Some(page) = self.project.active_page_mut() {
            for element in page.elements.iter_mut().filter(|element| ids.contains(&element.id)) {
                element.style.position_x = element.style.position_x.saturating_add(dx).clamp(-4000, 4000);
                element.style.position_y = element.style.position_y.saturating_add(dy).clamp(-4000, 4000);
            }
        }
    }
    pub fn finish_transform(&mut self) { self.transform_active = false; }
    pub fn move_selection(&mut self, dx: i32, dy: i32) {
        let ids = self.selected_elements.clone();
        if ids.is_empty() { return; }
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() {
            for element in page.elements.iter_mut().filter(|element| ids.contains(&element.id)) {
                element.style.position_x = element.style.position_x.saturating_add(dx).clamp(-4000, 4000);
                element.style.position_y = element.style.position_y.saturating_add(dy).clamp(-4000, 4000);
            }
        }
    }
    pub fn align_selection(&mut self, mode: &str) {
        let ids = self.selected_elements.clone();
        if ids.len() < 2 { return; }
        let Some(page) = self.project.active_page() else { return; };
        let selected: Vec<(u64, i32, i32, i32, i32)> = page.elements.iter()
            .filter(|element| ids.contains(&element.id))
            .map(|element| {
                let width = element.style.width.trim().strip_suffix("px").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
                let height = element.style.height.trim().strip_suffix("px").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
                (element.id, element.style.position_x, element.style.position_y, width, height)
            }).collect();
        if selected.len() < 2 { return; }
        let left = selected.iter().map(|e| e.1).min().unwrap_or(0);
        let right = selected.iter().map(|e| e.1 + e.3).max().unwrap_or(0);
        let top = selected.iter().map(|e| e.2).min().unwrap_or(0);
        let bottom = selected.iter().map(|e| e.2 + e.4).max().unwrap_or(0);
        let center_x = selected.iter().map(|e| e.1 + e.3 / 2).sum::<i32>() / selected.len() as i32;
        let center_y = selected.iter().map(|e| e.2 + e.4 / 2).sum::<i32>() / selected.len() as i32;
        let mut ordered_x = selected.clone();
        let mut ordered_y = selected.clone();
        ordered_x.sort_by_key(|entry| entry.1);
        ordered_y.sort_by_key(|entry| entry.2);
        let total_width = ordered_x.iter().map(|entry| entry.3).sum::<i32>();
        let total_height = ordered_y.iter().map(|entry| entry.4).sum::<i32>();
        let gap_x = if ordered_x.len() > 1 { ((right - left - total_width) / (ordered_x.len() as i32 - 1)).max(0) } else { 0 };
        let gap_y = if ordered_y.len() > 1 { ((bottom - top - total_height) / (ordered_y.len() as i32 - 1)).max(0) } else { 0 };
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() {
            for element in page.elements.iter_mut().filter(|element| ids.contains(&element.id)) {
                let width = element.style.width.trim().strip_suffix("px").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
                let height = element.style.height.trim().strip_suffix("px").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
                match mode {
                    "left" => element.style.position_x = left,
                    "center-x" => element.style.position_x = center_x - width / 2,
                    "right" => element.style.position_x = right - width,
                    "top" => element.style.position_y = top,
                    "center-y" => element.style.position_y = center_y - height / 2,
                    "bottom" => element.style.position_y = bottom - height,
                    "distribute-x" => {
                        let index = ordered_x.iter().position(|entry| entry.0 == element.id).unwrap_or(0);
                        let offset = ordered_x.iter().take(index).map(|entry| entry.3 + gap_x).sum::<i32>();
                        element.style.position_x = left + offset;
                    }
                    "distribute-y" => {
                        let index = ordered_y.iter().position(|entry| entry.0 == element.id).unwrap_or(0);
                        let offset = ordered_y.iter().take(index).map(|entry| entry.4 + gap_y).sum::<i32>();
                        element.style.position_y = top + offset;
                    }
                    _ => {}
                }
            }
        }
    }
    pub fn resize_selected_drag(&mut self, width_delta: i32, height_delta: i32, canvas_width: i32, canvas_height: i32) {
        if self.selected().is_none() { return; }
        if !self.transform_active { self.checkpoint(); self.transform_active = true; }
        if let Some(element) = self.selected_mut() {
            let current_width = element.style.width.trim().strip_suffix("px").and_then(|v| v.parse::<i32>().ok()).unwrap_or(canvas_width.max(24));
            let current_height = element.style.height.trim().strip_suffix("px").and_then(|v| v.parse::<i32>().ok()).unwrap_or(canvas_height.max(24));
            element.style.width = format!("{}px", current_width.saturating_add(width_delta).clamp(24, 4000));
            element.style.height = format!("{}px", current_height.saturating_add(height_delta).clamp(24, 4000));
        }
    }
    pub fn delete_selection(&mut self) {
        let ids = self.selected_elements.clone();
        if ids.is_empty() { return; }
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() { page.elements.retain(|element| !ids.contains(&element.id)); }
        self.clear_selection();
    }
    pub fn duplicate_selection(&mut self) {
        let ids = self.selected_elements.clone();
        if ids.is_empty() { return; }
        let originals: Vec<_> = self.project.active_page().map(|page| page.elements.iter().filter(|element| ids.contains(&element.id)).cloned().collect()).unwrap_or_default();
        if originals.is_empty() { return; }
        self.checkpoint();
        let mut copies = Vec::new();
        for mut copy in originals {
            copy.id = crate::project::Page::new("temporary").id;
            copy.name.push_str(" (cópia)");
            copy.style.position_x = copy.style.position_x.saturating_add(16);
            copy.style.position_y = copy.style.position_y.saturating_add(16);
            copies.push(copy);
        }
        let new_ids = copies.iter().map(|element| element.id).collect::<Vec<_>>();
        if let Some(page) = self.project.active_page_mut() {
            let insert_at = page.elements.iter().rposition(|element| ids.contains(&element.id)).map(|index| index + 1).unwrap_or(page.elements.len());
            for (offset, element) in copies.into_iter().enumerate() { page.elements.insert(insert_at + offset, element); }
        }
        self.selected_elements = new_ids;
        self.selected_element = self.selected_elements.last().copied();
    }
    pub fn update_selected(&mut self, edit: impl FnOnce(&mut Element)) {
        if self.selected().is_none() { return; }
        self.checkpoint();
        if let Some(element) = self.selected_mut() { edit(element); }
    }
    pub fn delete_selected(&mut self) {
        if self.selected_elements.len() > 1 { self.delete_selection(); return; }
        let Some(id) = self.selected_element else { return; };
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() { page.elements.retain(|e| e.id != id); }
        self.clear_selection();
    }
    pub fn duplicate_selected(&mut self) {
        if self.selected_elements.len() > 1 { self.duplicate_selection(); return; }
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
        self.selected_elements = vec![copy.id];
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
        self.clear_selection();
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
        if index < self.project.pages.len() { self.project.active_page = index; self.clear_selection(); }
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
        self.project = loaded; self.project_path = Some(path); self.clear_selection();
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
    fn multi_selection_moves_and_aligns_elements() {
        let mut state=EditorState::new(Project::default());
        let ids=state.project.active_page().unwrap().elements.iter().map(|e|e.id).collect::<Vec<_>>();
        state.select(Some(ids[0]));
        state.toggle_selection(ids[1]);
        state.move_selection(20, 30);
        let page=state.project.active_page().unwrap();
        assert_eq!(page.elements[0].style.position_x,20);
        assert_eq!(page.elements[1].style.position_y,30);
        state.align_selection("left");
        let page=state.project.active_page().unwrap();
        assert_eq!(page.elements[0].style.position_x,page.elements[1].style.position_x);
    }
    #[test]
    fn multi_selection_duplicates_and_deletes_as_a_group() {
        let mut state=EditorState::new(Project::default());
        let ids=state.project.active_page().unwrap().elements.iter().map(|e|e.id).take(2).collect::<Vec<_>>();
        state.select(Some(ids[0]));
        state.toggle_selection(ids[1]);
        state.duplicate_selection();
        assert_eq!(state.selected_elements.len(),2);
        assert_eq!(state.project.active_page().unwrap().elements.len(),5);
        state.delete_selection();
        assert_eq!(state.project.active_page().unwrap().elements.len(),3);
    }
    #[test]
    fn canvas_drag_is_one_undoable_operation() {
        let mut state=EditorState::new(Project::default());
        let ids=state.project.active_page().unwrap().elements.iter().map(|e|e.id).take(2).collect::<Vec<_>>();
        state.select(Some(ids[0]));
        state.toggle_selection(ids[1]);
        state.move_selection_drag(5, 0);
        state.move_selection_drag(7, 0);
        state.finish_transform();
        assert_eq!(state.project.active_page().unwrap().elements[0].style.position_x,12);
        assert!(state.undo());
        assert_eq!(state.project.active_page().unwrap().elements[0].style.position_x,0);
    }
    #[test]
    fn resize_uses_current_canvas_bounds_and_is_undoable() {
        let mut state=EditorState::new(Project::default());
        let id=state.project.active_page().unwrap().elements[0].id;
        state.select(Some(id));
        state.resize_selected_drag(12, 8, 500, 100);
        state.finish_transform();
        let selected=state.selected().unwrap();
        assert_eq!(selected.style.width,"512px");
        assert_eq!(selected.style.height,"108px");
        assert!(state.undo());
        assert_eq!(state.project.active_page().unwrap().elements[0].style.width,"auto");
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
