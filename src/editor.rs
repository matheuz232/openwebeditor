use crate::project::{Element, Project};
use std::{
    collections::HashSet,
    fs, io,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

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
    collapsed_containers: HashSet<u64>,
    selection_anchor: Option<u64>,
    pub snap_enabled: bool,
    pub snap_grid_size: i32,
    transform_raw_x: i32,
    transform_raw_y: i32,
    transform_applied_x: i32,
    transform_applied_y: i32,
    transform_base_x: Option<i32>,
    transform_base_y: Option<i32>,
    transform_base_width: Option<i32>,
    transform_base_height: Option<i32>,
}

impl EditorState {
    pub fn new(project: Project) -> Self {
        Self {
            project,
            snap_enabled: true,
            snap_grid_size: 8,
            ..Self::default()
        }
    }
    pub fn set_snap_enabled(&mut self, enabled: bool) {
        self.snap_enabled = enabled;
    }
    pub fn set_snap_grid_size(&mut self, size: i32) {
        self.snap_grid_size = size.clamp(2, 128);
    }
    pub fn apply_selected_appearance_to_selection(&mut self) -> bool {
        let Some(source_id) = self.selected_element else {
            return false;
        };
        let Some(source) = self
            .project
            .active_page()
            .and_then(|page| page.elements.iter().find(|element| element.id == source_id))
            .cloned()
        else {
            return false;
        };
        let ids = self
            .selected_elements
            .iter()
            .copied()
            .filter(|id| *id != source_id)
            .collect::<Vec<_>>();
        let Some(page) = self.project.active_page() else {
            return false;
        };
        let targets = page
            .elements
            .iter()
            .filter(|element| ids.contains(&element.id) && !element.locked)
            .count();
        if targets == 0 {
            return false;
        }
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() {
            for element in page
                .elements
                .iter_mut()
                .filter(|element| ids.contains(&element.id) && !element.locked)
            {
                element.style.color = source.style.color.clone();
                element.style.background = source.style.background.clone();
                element.style.font_size = source.style.font_size;
                element.style.font_weight = source.style.font_weight;
                element.style.text_align = source.style.text_align.clone();
                element.style.font_family = source.style.font_family.clone();
                element.style.font_italic = source.style.font_italic;
                element.style.margin = source.style.margin;
                element.style.padding = source.style.padding;
                element.style.border_radius = source.style.border_radius;
                element.style.filter_css = source.style.filter_css.clone();
                element.style.blend_mode = source.style.blend_mode.clone();
                element.style.box_shadow = source.style.box_shadow.clone();
                element.style.text_shadow = source.style.text_shadow.clone();
            }
        }
        true
    }
    fn checkpoint(&mut self) {
        self.undo.push(self.project.clone());
        if self.undo.len() > 100 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.dirty = true;
    }
    pub fn undo(&mut self) -> bool {
        if let Some(previous) = self.undo.pop() {
            self.redo.push(self.project.clone());
            self.project = previous;
            self.selected_element = None;
            self.selected_elements.clear();
            self.selection_anchor = None;
            self.dirty = true;
            true
        } else {
            false
        }
    }
    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo.pop() {
            self.undo.push(self.project.clone());
            self.project = next;
            self.selected_element = None;
            self.selected_elements.clear();
            self.selection_anchor = None;
            self.dirty = true;
            true
        } else {
            false
        }
    }
    pub fn add_element(&mut self, element: Element) {
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() {
            let mut element = element;
            if element.style.position_x == 0
                && element.style.position_y == 0
                && !page.elements.is_empty()
            {
                element.style.position_y = page
                    .elements
                    .iter()
                    .map(|item| item.style.position_y)
                    .max()
                    .unwrap_or(0)
                    .saturating_add(120);
            }
            let id = element.id;
            page.elements.push(element);
            self.selected_element = Some(id);
            self.selected_elements = vec![id];
            self.selection_anchor = Some(id);
        }
    }
    pub fn add_elements(&mut self, mut elements: Vec<Element>) {
        if elements.is_empty() {
            return;
        }
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() {
            let base_y = page
                .elements
                .iter()
                .map(|item| {
                    item.style.position_y.saturating_add(
                        item.style
                            .height
                            .trim()
                            .strip_suffix("px")
                            .and_then(|v| v.parse::<i32>().ok())
                            .unwrap_or(100),
                    )
                })
                .max()
                .unwrap_or(-100)
                .saturating_add(80)
                .max(0);
            for element in &mut elements {
                element.style.position_y = element.style.position_y.saturating_add(base_y);
            }
            let ids = elements
                .iter()
                .map(|element| element.id)
                .collect::<Vec<_>>();
            page.elements.extend(elements);
            self.selected_elements = ids;
            self.selected_element = self.selected_elements.last().copied();
            self.selection_anchor = self.selected_elements.first().copied();
        }
    }
    pub fn wrap_selection_in_container(&mut self) -> bool {
        let ids = self.selected_elements.clone();
        if ids.is_empty() {
            return false;
        }
        let Some(page) = self.project.active_page() else {
            return false;
        };
        let selected = page
            .elements
            .iter()
            .filter(|element| ids.contains(&element.id) && !element.locked)
            .cloned()
            .collect::<Vec<_>>();
        if selected.len() < 2
            || selected.len()
                != ids
                    .iter()
                    .filter(|id| {
                        page.elements
                            .iter()
                            .any(|element| element.id == **id && !element.locked)
                    })
                    .count()
        {
            return false;
        }
        let common_parent = selected[0].parent_id;
        if selected
            .iter()
            .any(|element| element.parent_id != common_parent)
        {
            return false;
        }
        let min_x = selected
            .iter()
            .map(|element| element.style.position_x)
            .min()
            .unwrap_or(0);
        let min_y = selected
            .iter()
            .map(|element| element.style.position_y)
            .min()
            .unwrap_or(0);
        let max_x = selected
            .iter()
            .map(|element| {
                element.style.position_x.saturating_add(
                    element
                        .style
                        .width
                        .trim()
                        .strip_suffix("px")
                        .and_then(|v| v.parse::<i32>().ok())
                        .unwrap_or(240),
                )
            })
            .max()
            .unwrap_or(min_x + 240);
        let max_y = selected
            .iter()
            .map(|element| {
                element.style.position_y.saturating_add(
                    element
                        .style
                        .height
                        .trim()
                        .strip_suffix("px")
                        .and_then(|v| v.parse::<i32>().ok())
                        .unwrap_or(80),
                )
            })
            .max()
            .unwrap_or(min_y + 80);
        let mut container = Element::new(crate::project::ElementKind::Container);
        container.name = "Grupo".into();
        container.content.clear();
        container.parent_id = common_parent;
        container.style.position_x = min_x;
        container.style.position_y = min_y;
        container.style.width = format!("{}px", (max_x - min_x).max(240));
        container.style.height = format!("{}px", (max_y - min_y).max(100));
        container.style.padding = 16;
        container.style.margin = 0;
        container.style.background = "transparent".into();
        let container_id = container.id;
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() {
            let insert_at = page
                .elements
                .iter()
                .position(|element| ids.contains(&element.id))
                .unwrap_or(page.elements.len());
            for element in page
                .elements
                .iter_mut()
                .filter(|element| ids.contains(&element.id) && !element.locked)
            {
                element.parent_id = Some(container_id);
            }
            page.elements.insert(insert_at, container);
        }
        self.select(Some(container_id));
        self.dirty = true;
        true
    }
    pub fn toggle_container_collapsed(&mut self, index: usize) -> bool {
        let Some(element) = self
            .project
            .active_page()
            .and_then(|page| page.elements.get(index))
        else {
            return false;
        };
        if element.kind != crate::project::ElementKind::Container {
            return false;
        }
        let id = element.id;
        if !self.collapsed_containers.remove(&id) {
            self.collapsed_containers.insert(id);
        }
        true
    }
    pub fn is_container_collapsed(&self, id: u64) -> bool {
        self.collapsed_containers.contains(&id)
    }
    pub fn ungroup_selected_container(&mut self) -> bool {
        let Some(container) = self.selected().cloned() else {
            return false;
        };
        if container.kind != crate::project::ElementKind::Container || container.locked {
            return false;
        }
        let Some(page) = self.project.active_page() else {
            return false;
        };
        let children = page
            .elements
            .iter()
            .filter(|element| element.parent_id == Some(container.id))
            .map(|element| element.id)
            .collect::<Vec<_>>();
        if children.is_empty() {
            return false;
        }
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() {
            for element in page
                .elements
                .iter_mut()
                .filter(|element| element.parent_id == Some(container.id))
            {
                element.parent_id = container.parent_id;
            }
            page.elements.retain(|element| element.id != container.id);
        }
        self.selected_elements = children;
        self.selected_element = self.selected_elements.last().copied();
        self.dirty = true;
        true
    }
    pub fn set_selected_container_layout(&mut self, mode: &str) -> bool {
        if !matches!(mode, "flex" | "grid") {
            return false;
        }
        if !self
            .selected()
            .is_some_and(|element| element.kind == crate::project::ElementKind::Container)
        {
            return false;
        }
        self.update_selected(|element| element.style.layout_mode = mode.into());
        true
    }
    pub fn set_selected_container_direction(&mut self, direction: &str) -> bool {
        if !matches!(direction, "row" | "column") {
            return false;
        }
        if !self
            .selected()
            .is_some_and(|element| element.kind == crate::project::ElementKind::Container)
        {
            return false;
        }
        self.update_selected(|element| element.style.flex_direction = direction.into());
        true
    }
    pub fn set_selected_container_gap(&mut self, gap: u16) -> bool {
        if !self
            .selected()
            .is_some_and(|element| element.kind == crate::project::ElementKind::Container)
        {
            return false;
        }
        self.update_selected(|element| element.style.layout_gap = gap.min(200));
        true
    }
    pub fn set_selected_container_columns(&mut self, columns: u8) -> bool {
        if !self
            .selected()
            .is_some_and(|element| element.kind == crate::project::ElementKind::Container)
        {
            return false;
        }
        self.update_selected(|element| element.style.grid_columns = columns.clamp(1, 12));
        true
    }
    pub fn create_component_from_selection(&mut self) -> bool {
        let ids = self.selected_elements.clone();
        if ids.is_empty() {
            return false;
        }
        let Some(page) = self.project.active_page() else {
            return false;
        };
        let mut templates = page
            .elements
            .iter()
            .filter(|element| ids.contains(&element.id))
            .cloned()
            .collect::<Vec<_>>();
        let template_ids = templates
            .iter()
            .map(|element| element.id)
            .collect::<Vec<_>>();
        for template in &mut templates {
            if template
                .parent_id
                .is_some_and(|parent_id| !template_ids.contains(&parent_id))
            {
                template.parent_id = None;
            }
            template.component_id = None;
            template.component_instance_id = None;
            template.component_part_id = None;
        }
        if templates.is_empty() {
            return false;
        }
        self.checkpoint();
        let name = format!("Componente {}", self.project.components.len() + 1);
        let component = crate::project::ReusableComponent::new(&name, templates.clone());
        let component_id = component.id;
        let instance_id = crate::project::generate_id();
        for template in &templates {
            if let Some(element) = self
                .project
                .active_page_mut()
                .and_then(|page| page.elements.iter_mut().find(|item| item.id == template.id))
            {
                element.component_id = Some(component_id);
                element.component_instance_id = Some(instance_id);
                element.component_part_id = Some(template.id);
            }
        }
        self.project.components.push(component);
        self.dirty = true;
        true
    }
    pub fn insert_last_component(&mut self) -> bool {
        let Some(component) = self.project.components.last().cloned() else {
            return false;
        };
        self.insert_component(component.id)
    }
    pub fn insert_component(&mut self, component_id: u64) -> bool {
        let Some(component) = self
            .project
            .components
            .iter()
            .find(|component| component.id == component_id)
            .cloned()
        else {
            return false;
        };
        if component.elements.is_empty() {
            return false;
        }
        let Some(base_y) = self.project.active_page().map(|page| {
            page.elements
                .iter()
                .map(|element| {
                    let height = element
                        .style
                        .height
                        .trim()
                        .strip_suffix("px")
                        .and_then(|v| v.parse::<i32>().ok())
                        .unwrap_or(100);
                    element.style.position_y.saturating_add(height)
                })
                .max()
                .unwrap_or(-100)
                .saturating_add(80)
                .max(0)
        }) else {
            return false;
        };
        self.checkpoint();
        let instance_id = crate::project::generate_id();
        let id_map = component
            .elements
            .iter()
            .map(|template| (template.id, crate::project::generate_id()))
            .collect::<std::collections::HashMap<_, _>>();
        let mut inserted = Vec::with_capacity(component.elements.len());
        for template in component.elements {
            let part_id = template.id;
            let mut element = template;
            element.id = id_map[&part_id];
            element.parent_id = element
                .parent_id
                .and_then(|parent_id| id_map.get(&parent_id).copied());
            element.style.position_y = element.style.position_y.saturating_add(base_y);
            element.component_id = Some(component_id);
            element.component_instance_id = Some(instance_id);
            element.component_part_id = Some(part_id);
            inserted.push(element);
        }
        let ids = inserted
            .iter()
            .map(|element| element.id)
            .collect::<Vec<_>>();
        let Some(page) = self.project.active_page_mut() else {
            return false;
        };
        page.elements.extend(inserted);
        self.selected_elements = ids;
        self.selected_element = self.selected_elements.last().copied();
        self.dirty = true;
        true
    }
    pub fn rename_component(&mut self, component_id: u64, name: &str) -> bool {
        let name = name.trim();
        if name.is_empty() {
            return false;
        }
        let Some(component) = self
            .project
            .components
            .iter()
            .find(|component| component.id == component_id)
        else {
            return false;
        };
        if component.name == name {
            return true;
        }
        self.checkpoint();
        if let Some(component) = self
            .project
            .components
            .iter_mut()
            .find(|component| component.id == component_id)
        {
            component.name = name.to_string();
        }
        self.dirty = true;
        true
    }
    pub fn delete_component(&mut self, component_id: u64) -> bool {
        if !self
            .project
            .components
            .iter()
            .any(|component| component.id == component_id)
        {
            return false;
        }
        self.checkpoint();
        self.project
            .components
            .retain(|component| component.id != component_id);
        // Existing instances remain on the page, but become independent elements.
        for page in &mut self.project.pages {
            for element in &mut page.elements {
                if element.component_id == Some(component_id) {
                    element.component_id = None;
                    element.component_instance_id = None;
                    element.component_part_id = None;
                }
            }
        }
        self.dirty = true;
        true
    }
    pub fn sync_linked_components(&mut self) {
        let Some(selected_id) = self.selected_element else {
            return;
        };
        let Some(source) = self
            .project
            .active_page()
            .and_then(|page| {
                page.elements
                    .iter()
                    .find(|element| element.id == selected_id)
            })
            .cloned()
        else {
            return;
        };
        let (Some(component_id), Some(part_id)) = (source.component_id, source.component_part_id)
        else {
            return;
        };
        let Some(component) = self
            .project
            .components
            .iter_mut()
            .find(|component| component.id == component_id)
        else {
            return;
        };
        let Some(template) = component
            .elements
            .iter_mut()
            .find(|element| element.id == part_id)
        else {
            return;
        };
        template.kind = source.kind;
        template.name = source.name.clone();
        template.content = source.content.clone();
        template.href = source.href.clone();
        template.asset_path = source.asset_path.clone();
        template.visible = source.visible;
        let x = template.style.position_x;
        let y = template.style.position_y;
        template.style = source.style.clone();
        template.style.position_x = x;
        template.style.position_y = y;
        let updated = template.clone();
        for page in &mut self.project.pages {
            for element in &mut page.elements {
                if element.component_id == Some(component_id)
                    && element.component_part_id == Some(part_id)
                {
                    let x = element.style.position_x;
                    let y = element.style.position_y;
                    element.kind = updated.kind;
                    element.name = updated.name.clone();
                    element.content = updated.content.clone();
                    element.href = updated.href.clone();
                    element.asset_path = updated.asset_path.clone();
                    element.visible = updated.visible;
                    element.style = updated.style.clone();
                    element.style.position_x = x;
                    element.style.position_y = y;
                }
            }
        }
        self.dirty = true;
    }
    pub fn selected(&self) -> Option<&Element> {
        let id = self.selected_element?;
        self.project
            .active_page()?
            .elements
            .iter()
            .find(|e| e.id == id)
    }
    pub fn selected_mut(&mut self) -> Option<&mut Element> {
        let id = self.selected_element?;
        self.project
            .active_page_mut()?
            .elements
            .iter_mut()
            .find(|e| e.id == id)
    }
    pub fn select(&mut self, id: Option<u64>) {
        self.selected_element = id;
        self.selected_elements = id.into_iter().collect();
        self.selection_anchor = id;
    }
    pub fn toggle_selection(&mut self, id: u64) {
        if self.selected_elements.contains(&id) {
            self.selected_elements.retain(|selected| *selected != id);
            self.selected_element = self.selected_elements.last().copied();
        } else {
            self.selected_elements.push(id);
            self.selected_element = Some(id);
            if self.selection_anchor.is_none() {
                self.selection_anchor = Some(id);
            }
        }
    }
    pub fn select_range(&mut self, id: u64) -> bool {
        let Some(page) = self.project.active_page() else {
            return false;
        };
        let Some(target) = page.elements.iter().position(|element| element.id == id) else {
            return false;
        };
        let anchor_id = self
            .selection_anchor
            .or(self.selected_element)
            .unwrap_or(id);
        let Some(anchor) = page
            .elements
            .iter()
            .position(|element| element.id == anchor_id)
        else {
            self.selection_anchor = Some(id);
            self.select(Some(id));
            return true;
        };
        let start = anchor.min(target);
        let end = anchor.max(target);
        self.selected_elements = page.elements[start..=end]
            .iter()
            .filter(|element| element.visible)
            .map(|element| element.id)
            .collect();
        self.selected_element = Some(id);
        true
    }
    pub fn move_selected_into_container(&mut self, container_index: usize) -> bool {
        let Some(page) = self.project.active_page() else {
            return false;
        };
        let Some(target) = page.elements.get(container_index) else {
            return false;
        };
        if target.kind != crate::project::ElementKind::Container || target.locked {
            return false;
        }
        let target_id = target.id;
        let selected_ids = if self.selected_elements.is_empty() {
            self.selected_element.into_iter().collect::<Vec<_>>()
        } else {
            self.selected_elements.clone()
        };
        if selected_ids.is_empty() || selected_ids.contains(&target_id) {
            return false;
        }
        let mut roots = Vec::new();
        for id in &selected_ids {
            let Some(element) = page.elements.iter().find(|element| element.id == *id) else {
                continue;
            };
            if element.locked {
                continue;
            }
            let mut ancestor = element.parent_id;
            let mut nested_in_selection = false;
            let mut depth = 0usize;
            while let Some(ancestor_id) = ancestor {
                if selected_ids.contains(&ancestor_id) {
                    nested_in_selection = true;
                    break;
                }
                ancestor = page
                    .elements
                    .iter()
                    .find(|candidate| candidate.id == ancestor_id)
                    .and_then(|candidate| candidate.parent_id);
                depth += 1;
                if depth >= 64 {
                    break;
                }
            }
            if nested_in_selection {
                continue;
            }
            let mut target_ancestor = Some(target_id);
            let mut depth = 0usize;
            while let Some(ancestor_id) = target_ancestor {
                if ancestor_id == *id {
                    return false;
                }
                target_ancestor = page
                    .elements
                    .iter()
                    .find(|candidate| candidate.id == ancestor_id)
                    .and_then(|candidate| candidate.parent_id);
                depth += 1;
                if depth >= 64 {
                    break;
                }
            }
            if element.parent_id != Some(target_id) {
                roots.push(*id);
            }
        }
        if roots.is_empty() {
            return false;
        }
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() {
            for element in page
                .elements
                .iter_mut()
                .filter(|element| roots.contains(&element.id))
            {
                element.parent_id = Some(target_id);
            }
        }
        self.dirty = true;
        true
    }
    pub fn move_selected_out_of_container(&mut self) -> bool {
        let Some(page) = self.project.active_page() else {
            return false;
        };
        let selected_ids = if self.selected_elements.is_empty() {
            self.selected_element.into_iter().collect::<Vec<_>>()
        } else {
            self.selected_elements.clone()
        };
        if selected_ids.is_empty() {
            return false;
        }
        let mut moves = Vec::new();
        for id in &selected_ids {
            let Some(element) = page.elements.iter().find(|element| element.id == *id) else {
                continue;
            };
            if element.locked {
                continue;
            }
            let Some(parent_id) = element.parent_id else {
                continue;
            };
            let Some(parent) = page
                .elements
                .iter()
                .find(|candidate| candidate.id == parent_id)
            else {
                continue;
            };
            if parent.locked {
                continue;
            }
            let mut ancestor = parent.parent_id;
            let mut nested_in_selection = false;
            let mut depth = 0usize;
            while let Some(ancestor_id) = ancestor {
                if selected_ids.contains(&ancestor_id) {
                    nested_in_selection = true;
                    break;
                }
                ancestor = page
                    .elements
                    .iter()
                    .find(|candidate| candidate.id == ancestor_id)
                    .and_then(|candidate| candidate.parent_id);
                depth += 1;
                if depth >= 64 {
                    break;
                }
            }
            if !nested_in_selection {
                moves.push((*id, parent.parent_id));
            }
        }
        if moves.is_empty() {
            return false;
        }
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() {
            for (id, new_parent) in moves {
                if let Some(element) = page.elements.iter_mut().find(|element| element.id == id) {
                    element.parent_id = new_parent;
                }
            }
        }
        self.dirty = true;
        true
    }
    pub fn select_all(&mut self) {
        self.selected_elements = self
            .project
            .active_page()
            .map(|page| {
                page.elements
                    .iter()
                    .filter(|e| e.visible)
                    .map(|e| e.id)
                    .collect()
            })
            .unwrap_or_default();
        self.selected_element = self.selected_elements.last().copied();
        self.selection_anchor = self.selected_elements.first().copied();
    }
    pub fn clear_selection(&mut self) {
        self.selected_elements.clear();
        self.selected_element = None;
        self.selection_anchor = None;
    }
    pub fn move_selection_drag(&mut self, dx: i32, dy: i32) {
        let ids = self.selected_elements.clone();
        if ids.is_empty()
            || !self.project.active_page().is_some_and(|page| {
                page.elements
                    .iter()
                    .any(|element| ids.contains(&element.id) && !element.locked)
            })
        {
            return;
        }
        if !self.transform_active {
            let Some((base_x, base_y)) = self.project.active_page().and_then(|page| {
                page.elements
                    .iter()
                    .filter(|element| ids.contains(&element.id) && !element.locked)
                    .min_by_key(|element| (element.style.position_y, element.style.position_x))
                    .map(|element| (element.style.position_x, element.style.position_y))
            }) else {
                return;
            };
            self.checkpoint();
            self.transform_active = true;
            self.transform_raw_x = 0;
            self.transform_raw_y = 0;
            self.transform_applied_x = 0;
            self.transform_applied_y = 0;
            self.transform_base_x = Some(base_x);
            self.transform_base_y = Some(base_y);
            self.transform_base_width = None;
            self.transform_base_height = None;
        }
        self.transform_raw_x = self.transform_raw_x.saturating_add(dx);
        self.transform_raw_y = self.transform_raw_y.saturating_add(dy);
        let grid = self.snap_grid_size.max(2);
        let snap_enabled = self.snap_enabled;
        let snap = |value: i32| {
            if snap_enabled {
                (((value as f64 / grid as f64).round() as i32).saturating_mul(grid))
            } else {
                value
            }
        };
        let base_x = self.transform_base_x.unwrap_or(0);
        let base_y = self.transform_base_y.unwrap_or(0);
        let next_x = snap(base_x.saturating_add(self.transform_raw_x)).saturating_sub(base_x);
        let next_y = snap(base_y.saturating_add(self.transform_raw_y)).saturating_sub(base_y);
        let applied_dx = next_x.saturating_sub(self.transform_applied_x);
        let applied_dy = next_y.saturating_sub(self.transform_applied_y);
        self.transform_applied_x = next_x;
        self.transform_applied_y = next_y;
        if applied_dx == 0 && applied_dy == 0 {
            return;
        }
        if let Some(page) = self.project.active_page_mut() {
            for element in page
                .elements
                .iter_mut()
                .filter(|element| ids.contains(&element.id) && !element.locked)
            {
                element.style.position_x = element
                    .style
                    .position_x
                    .saturating_add(applied_dx)
                    .clamp(-4000, 4000);
                element.style.position_y = element
                    .style
                    .position_y
                    .saturating_add(applied_dy)
                    .clamp(-4000, 4000);
            }
        }
    }
    pub fn finish_transform(&mut self) {
        self.transform_active = false;
        self.transform_raw_x = 0;
        self.transform_raw_y = 0;
        self.transform_applied_x = 0;
        self.transform_applied_y = 0;
        self.transform_base_x = None;
        self.transform_base_y = None;
        self.transform_base_width = None;
        self.transform_base_height = None;
    }
    pub fn move_selection(&mut self, dx: i32, dy: i32) {
        let ids = self.selected_elements.clone();
        let movable = self
            .project
            .active_page()
            .map(|page| {
                page.elements
                    .iter()
                    .any(|element| ids.contains(&element.id) && !element.locked)
            })
            .unwrap_or(false);
        if !movable {
            return;
        }
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() {
            for element in page
                .elements
                .iter_mut()
                .filter(|element| ids.contains(&element.id) && !element.locked)
            {
                element.style.position_x = element
                    .style
                    .position_x
                    .saturating_add(dx)
                    .clamp(-4000, 4000);
                element.style.position_y = element
                    .style
                    .position_y
                    .saturating_add(dy)
                    .clamp(-4000, 4000);
            }
        }
    }
    pub fn align_selection(&mut self, mode: &str) {
        let ids = self.selected_elements.clone();
        if ids.len() < 2 {
            return;
        }
        let Some(page) = self.project.active_page() else {
            return;
        };
        let selected: Vec<(u64, i32, i32, i32, i32)> = page
            .elements
            .iter()
            .filter(|element| ids.contains(&element.id) && !element.locked)
            .map(|element| {
                let width = element
                    .style
                    .width
                    .trim()
                    .strip_suffix("px")
                    .and_then(|v| v.parse::<i32>().ok())
                    .unwrap_or(0);
                let height = element
                    .style
                    .height
                    .trim()
                    .strip_suffix("px")
                    .and_then(|v| v.parse::<i32>().ok())
                    .unwrap_or(0);
                (
                    element.id,
                    element.style.position_x,
                    element.style.position_y,
                    width,
                    height,
                )
            })
            .collect();
        if selected.len() < 2 {
            return;
        }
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
        let gap_x = if ordered_x.len() > 1 {
            ((right - left - total_width) / (ordered_x.len() as i32 - 1)).max(0)
        } else {
            0
        };
        let gap_y = if ordered_y.len() > 1 {
            ((bottom - top - total_height) / (ordered_y.len() as i32 - 1)).max(0)
        } else {
            0
        };
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() {
            for element in page
                .elements
                .iter_mut()
                .filter(|element| ids.contains(&element.id) && !element.locked)
            {
                let width = element
                    .style
                    .width
                    .trim()
                    .strip_suffix("px")
                    .and_then(|v| v.parse::<i32>().ok())
                    .unwrap_or(0);
                let height = element
                    .style
                    .height
                    .trim()
                    .strip_suffix("px")
                    .and_then(|v| v.parse::<i32>().ok())
                    .unwrap_or(0);
                match mode {
                    "left" => element.style.position_x = left,
                    "center-x" => element.style.position_x = center_x - width / 2,
                    "right" => element.style.position_x = right - width,
                    "top" => element.style.position_y = top,
                    "center-y" => element.style.position_y = center_y - height / 2,
                    "bottom" => element.style.position_y = bottom - height,
                    "distribute-x" => {
                        let index = ordered_x
                            .iter()
                            .position(|entry| entry.0 == element.id)
                            .unwrap_or(0);
                        let offset = ordered_x
                            .iter()
                            .take(index)
                            .map(|entry| entry.3 + gap_x)
                            .sum::<i32>();
                        element.style.position_x = left + offset;
                    }
                    "distribute-y" => {
                        let index = ordered_y
                            .iter()
                            .position(|entry| entry.0 == element.id)
                            .unwrap_or(0);
                        let offset = ordered_y
                            .iter()
                            .take(index)
                            .map(|entry| entry.4 + gap_y)
                            .sum::<i32>();
                        element.style.position_y = top + offset;
                    }
                    _ => {}
                }
            }
        }
    }
    pub fn resize_selected_drag(
        &mut self,
        width_delta: i32,
        height_delta: i32,
        canvas_width: i32,
        canvas_height: i32,
    ) {
        if self.selected().map_or(true, |element| element.locked) {
            return;
        }
        if !self.transform_active {
            let Some(element) = self.selected() else {
                return;
            };
            let base_width = element
                .style
                .width
                .trim()
                .strip_suffix("px")
                .and_then(|v| v.parse::<i32>().ok())
                .unwrap_or(canvas_width.max(24));
            let base_height = element
                .style
                .height
                .trim()
                .strip_suffix("px")
                .and_then(|v| v.parse::<i32>().ok())
                .unwrap_or(canvas_height.max(24));
            self.checkpoint();
            self.transform_active = true;
            self.transform_raw_x = 0;
            self.transform_raw_y = 0;
            self.transform_applied_x = 0;
            self.transform_applied_y = 0;
            self.transform_base_x = None;
            self.transform_base_y = None;
            self.transform_base_width = Some(base_width);
            self.transform_base_height = Some(base_height);
        }
        self.transform_raw_x = self.transform_raw_x.saturating_add(width_delta);
        self.transform_raw_y = self.transform_raw_y.saturating_add(height_delta);
        let grid = self.snap_grid_size.max(2);
        let snap_enabled = self.snap_enabled;
        let snap = |value: i32| {
            if snap_enabled {
                (((value as f64 / grid as f64).round() as i32).saturating_mul(grid))
            } else {
                value
            }
        };
        let base_width = self.transform_base_width.unwrap_or(canvas_width.max(24));
        let base_height = self.transform_base_height.unwrap_or(canvas_height.max(24));
        let next_width = snap(base_width.saturating_add(self.transform_raw_x)).clamp(24, 4000);
        let next_height = snap(base_height.saturating_add(self.transform_raw_y)).clamp(24, 4000);
        self.transform_applied_x = next_width.saturating_sub(base_width);
        self.transform_applied_y = next_height.saturating_sub(base_height);
        if let Some(element) = self.selected_mut() {
            element.style.width = format!("{}px", next_width);
            element.style.height = format!("{}px", next_height);
        }
    }
    pub fn delete_selection(&mut self) {
        let ids = self.selected_elements.clone();
        let ids = self
            .project
            .active_page()
            .map(|page| {
                page.elements
                    .iter()
                    .filter(|element| ids.contains(&element.id) && !element.locked)
                    .map(|element| element.id)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if ids.is_empty() {
            return;
        }
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() {
            let removed_parents = page
                .elements
                .iter()
                .filter(|element| ids.contains(&element.id))
                .map(|element| (element.id, element.parent_id))
                .collect::<Vec<_>>();
            for element in page
                .elements
                .iter_mut()
                .filter(|element| !ids.contains(&element.id))
            {
                while let Some(parent_id) = element.parent_id {
                    if let Some((_, grandparent_id)) = removed_parents
                        .iter()
                        .find(|(removed_id, _)| *removed_id == parent_id)
                    {
                        element.parent_id = *grandparent_id;
                    } else {
                        break;
                    }
                }
            }
            page.elements.retain(|element| !ids.contains(&element.id));
        }
        self.clear_selection();
    }
    pub fn duplicate_selection(&mut self) {
        let ids = self.selected_elements.clone();
        if ids.is_empty() {
            return;
        }
        let originals: Vec<_> = self
            .project
            .active_page()
            .map(|page| {
                page.elements
                    .iter()
                    .filter(|element| ids.contains(&element.id) && !element.locked)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        if originals.is_empty() {
            return;
        }
        self.checkpoint();
        let mut copies = Vec::new();
        let mut id_map = std::collections::HashMap::new();
        for mut copy in originals {
            let original_id = copy.id;
            copy.id = crate::project::Page::new("temporary").id;
            id_map.insert(original_id, copy.id);
            copy.name.push_str(" (cópia)");
            copy.style.position_x = copy.style.position_x.saturating_add(16);
            copy.style.position_y = copy.style.position_y.saturating_add(16);
            copies.push(copy);
        }
        for copy in &mut copies {
            copy.parent_id = copy
                .parent_id
                .and_then(|parent_id| id_map.get(&parent_id).copied().or(Some(parent_id)));
        }
        let new_ids = copies.iter().map(|element| element.id).collect::<Vec<_>>();
        if let Some(page) = self.project.active_page_mut() {
            let insert_at = page
                .elements
                .iter()
                .rposition(|element| ids.contains(&element.id))
                .map(|index| index + 1)
                .unwrap_or(page.elements.len());
            for (offset, element) in copies.into_iter().enumerate() {
                page.elements.insert(insert_at + offset, element);
            }
        }
        self.selected_elements = new_ids;
        self.selected_element = self.selected_elements.last().copied();
    }
    pub fn toggle_layer_visibility(&mut self, index: usize) -> bool {
        let Some(id) = self
            .project
            .active_page()
            .and_then(|page| page.elements.get(index))
            .map(|element| element.id)
        else {
            return false;
        };
        self.checkpoint();
        if let Some(element) = self
            .project
            .active_page_mut()
            .and_then(|page| page.elements.iter_mut().find(|element| element.id == id))
        {
            element.visible = !element.visible;
            self.dirty = true;
            return element.visible;
        }
        false
    }
    pub fn toggle_layer_lock(&mut self, index: usize) -> bool {
        let Some(element) = self
            .project
            .active_page()
            .and_then(|page| page.elements.get(index))
        else {
            return false;
        };
        let id = element.id;
        self.checkpoint();
        if let Some(element) = self
            .project
            .active_page_mut()
            .and_then(|page| page.elements.iter_mut().find(|element| element.id == id))
        {
            element.locked = !element.locked;
            if element.locked && self.selected_elements.contains(&id) {
                self.transform_active = false;
            }
            self.dirty = true;
            return element.locked;
        }
        false
    }
    pub fn update_selected(&mut self, edit: impl FnOnce(&mut Element)) {
        if self.selected().is_none_or(|element| element.locked) {
            return;
        }
        self.checkpoint();
        if let Some(element) = self.selected_mut() {
            edit(element);
        }
    }
    pub fn delete_selected(&mut self) {
        if self.selected_elements.len() > 1 {
            self.delete_selection();
            return;
        }
        let Some(id) = self.selected_element else {
            return;
        };
        if self.selected().map_or(true, |element| element.locked) {
            return;
        }
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() {
            let parent_id = page
                .elements
                .iter()
                .find(|element| element.id == id)
                .and_then(|element| element.parent_id);
            for child in page
                .elements
                .iter_mut()
                .filter(|element| element.parent_id == Some(id))
            {
                child.parent_id = parent_id;
            }
            page.elements.retain(|element| element.id != id);
        }
        self.clear_selection();
    }
    pub fn duplicate_selected(&mut self) {
        if self.selected_elements.len() > 1 {
            self.duplicate_selection();
            return;
        }
        let Some(id) = self.selected_element else {
            return;
        };
        let Some(original) = self
            .project
            .active_page()
            .and_then(|p| p.elements.iter().find(|e| e.id == id))
            .cloned()
        else {
            return;
        };
        self.checkpoint();
        let mut copy = original;
        copy.id = crate::project::Page::new("temporary").id;
        copy.name.push_str(" (cópia)");
        if let Some(page) = self.project.active_page_mut() {
            let at = page
                .elements
                .iter()
                .position(|e| e.id == id)
                .unwrap_or(page.elements.len());
            page.elements.insert(at + 1, copy.clone());
        }
        self.selected_element = Some(copy.id);
        self.selected_elements = vec![copy.id];
    }
    pub fn move_selected(&mut self, delta: isize) {
        let Some(id) = self.selected_element else {
            return;
        };
        let Some(page) = self.project.active_page() else {
            return;
        };
        let Some(selected) = page.elements.iter().find(|element| element.id == id) else {
            return;
        };
        if selected.locked {
            return;
        }
        let parent_id = selected.parent_id;
        let siblings = page
            .elements
            .iter()
            .filter(|element| element.parent_id == parent_id)
            .map(|element| element.id)
            .collect::<Vec<_>>();
        let Some(position) = siblings.iter().position(|sibling_id| *sibling_id == id) else {
            return;
        };
        let target = (position as isize + delta).clamp(0, siblings.len().saturating_sub(1) as isize)
            as usize;
        if target == position {
            return;
        }

        let mut ordered = siblings;
        ordered.swap(position, target);
        let rank = ordered
            .iter()
            .enumerate()
            .map(|(index, sibling_id)| (*sibling_id, index))
            .collect::<std::collections::HashMap<_, _>>();
        let mut positions = Vec::new();
        let mut reordered = Vec::new();
        for (index, element) in page.elements.iter().enumerate() {
            let mut root = element;
            let mut depth = 0usize;
            while root.parent_id != parent_id && depth < 64 {
                let Some(parent) = root.parent_id.and_then(|parent_id| {
                    page.elements
                        .iter()
                        .find(|candidate| candidate.id == parent_id)
                }) else {
                    break;
                };
                root = parent;
                depth += 1;
            }
            if rank.contains_key(&root.id) {
                positions.push(index);
                reordered.push((rank[&root.id], element.clone()));
            }
        }
        if positions.len() < 2 {
            return;
        }
        reordered.sort_by_key(|(order, _)| *order);
        self.checkpoint();
        if let Some(page) = self.project.active_page_mut() {
            for (index, (_, element)) in positions.into_iter().zip(reordered) {
                page.elements[index] = element;
            }
        }
    }
    pub fn reorder_layer(&mut self, source_index: usize, target_index: usize) -> bool {
        let Some(page) = self.project.active_page() else {
            return false;
        };
        let Some(source) = page.elements.get(source_index) else {
            return false;
        };
        let Some(target) = page.elements.get(target_index) else {
            return false;
        };
        if source.id == target.id || source.locked || source.parent_id != target.parent_id {
            return false;
        }
        let source_id = source.id;
        let parent_id = source.parent_id;
        let siblings = page
            .elements
            .iter()
            .filter(|element| element.parent_id == parent_id)
            .map(|element| element.id)
            .collect::<Vec<_>>();
        let Some(from) = siblings.iter().position(|id| *id == source_id) else {
            return false;
        };
        let Some(to) = siblings.iter().position(|id| *id == target.id) else {
            return false;
        };
        if from == to {
            return false;
        }
        self.select(Some(source_id));
        self.move_selected(to as isize - from as isize);
        true
    }
    pub fn duplicate_active_page(&mut self) -> bool {
        let Some(source) = self.project.active_page().cloned() else {
            return false;
        };
        self.checkpoint();

        let mut duplicate = crate::project::Page::new(&format!("{} (cópia)", source.name));
        let mut id_map = std::collections::HashMap::with_capacity(source.elements.len());
        for element in &source.elements {
            id_map.insert(element.id, crate::project::generate_id());
        }

        let mut instance_map = std::collections::HashMap::new();
        for element in &source.elements {
            if let Some(instance_id) = element.component_instance_id {
                instance_map
                    .entry(instance_id)
                    .or_insert_with(crate::project::generate_id);
            }
        }

        duplicate.elements = source
            .elements
            .into_iter()
            .map(|mut element| {
                element.id = id_map[&element.id];
                element.parent_id = element
                    .parent_id
                    .and_then(|parent_id| id_map.get(&parent_id).copied());
                element.component_instance_id = element
                    .component_instance_id
                    .map(|instance_id| instance_map[&instance_id]);
                element
            })
            .collect();

        let base = if duplicate.slug.is_empty() {
            "pagina".to_string()
        } else {
            duplicate.slug.clone()
        };
        let mut candidate = base.clone();
        let mut suffix = 2;
        while self.project.pages.iter().any(|page| page.slug == candidate) {
            candidate = format!("{base}-{suffix}");
            suffix += 1;
        }
        duplicate.slug = candidate;
        self.project.pages.push(duplicate);
        self.project.active_page = self.project.pages.len() - 1;
        self.clear_selection();
        self.dirty = true;
        true
    }
    pub fn add_page(&mut self, name: &str) {
        self.checkpoint();
        self.project.add_page(name);
    }
    pub fn remove_active_page(&mut self) {
        if self.project.pages.len() <= 1 {
            return;
        }
        self.checkpoint();
        let index = self.project.active_page;
        self.project.pages.remove(index);
        self.project.active_page = index.min(self.project.pages.len() - 1);
        self.clear_selection();
    }
    pub fn rename_active_page(&mut self, name: &str) {
        if self.project.active_page().is_none() {
            return;
        }
        self.checkpoint();
        let index = self.project.active_page;
        let mut slug = crate::project::slugify(name);
        if slug.is_empty() {
            slug = format!("pagina-{}", index + 1);
        }
        let base = slug.clone();
        let mut suffix = 2;
        while self
            .project
            .pages
            .iter()
            .enumerate()
            .any(|(i, p)| i != index && p.slug == slug)
        {
            slug = format!("{base}-{suffix}");
            suffix += 1;
        }
        if let Some(page) = self.project.active_page_mut() {
            page.name = name.to_string();
            page.slug = slug;
        }
    }
    pub fn select_page(&mut self, index: usize) {
        if index < self.project.pages.len() {
            self.project.active_page = index;
            self.clear_selection();
        }
    }
    pub fn save(&mut self) -> io::Result<()> {
        let path = self
            .project_path
            .clone()
            .unwrap_or_else(|| PathBuf::from("openwebeditor-project.owe"));
        backup_existing(&path)?;
        self.project.save(&path)?;
        self.project_path = Some(path);
        self.dirty = false;
        Ok(())
    }
    pub fn save_as(&mut self, path: PathBuf) -> io::Result<()> {
        backup_existing(&path)?;
        self.project.save(&path)?;
        self.project_path = Some(path);
        self.dirty = false;
        Ok(())
    }
    pub fn open(&mut self, path: PathBuf) -> io::Result<()> {
        let loaded = Project::load(&path)?;
        self.project = loaded;
        self.project_path = Some(path);
        self.clear_selection();
        self.undo.clear();
        self.redo.clear();
        self.dirty = false;
        Ok(())
    }
    pub fn autosave(&self) -> io::Result<()> {
        let path = autosave_path();
        self.project.save(&path)?;
        let mut sidecar = path.clone();
        sidecar.set_extension("path");
        if let Some(project_path) = &self.project_path {
            fs::write(&sidecar, project_path.to_string_lossy().as_bytes())?;
        } else {
            let _ = fs::remove_file(&sidecar);
        }
        Ok(())
    }
    pub fn restore_autosave() -> io::Result<Self> {
        let path = autosave_path();
        if path.is_file() {
            let project = Project::load(&path)?;
            let mut state = Self::new(project);
            let mut sidecar = path;
            sidecar.set_extension("path");
            if let Ok(saved_path) = fs::read_to_string(sidecar) {
                let candidate = PathBuf::from(saved_path);
                if candidate.is_file() {
                    state.project_path = Some(candidate);
                }
            }
            Ok(state)
        } else {
            Err(io::Error::new(
                io::ErrorKind::NotFound,
                "Nenhum autosave disponível",
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{Element, ElementKind};
    #[test]
    fn add_undo_and_redo_work() {
        let mut state = EditorState::new(Project::default());
        let initial = state.project.active_page().unwrap().elements.len();
        state.add_element(Element::new(ElementKind::Heading));
        assert_eq!(
            state.project.active_page().unwrap().elements.len(),
            initial + 1
        );
        assert!(state.undo());
        assert_eq!(state.project.active_page().unwrap().elements.len(), initial);
        assert!(state.redo());
        assert_eq!(
            state.project.active_page().unwrap().elements.len(),
            initial + 1
        );
    }
    #[test]
    fn duplicate_and_delete_selected_work() {
        let mut state = EditorState::new(Project::default());
        let id = state.project.active_page().unwrap().elements[0].id;
        state.select(Some(id));
        state.duplicate_selected();
        assert_eq!(state.project.active_page().unwrap().elements.len(), 4);
        state.delete_selected();
        assert_eq!(state.project.active_page().unwrap().elements.len(), 3);
    }
    #[test]
    fn multi_selection_moves_and_aligns_elements() {
        let mut state = EditorState::new(Project::default());
        let ids = state
            .project
            .active_page()
            .unwrap()
            .elements
            .iter()
            .map(|e| e.id)
            .collect::<Vec<_>>();
        let original_positions = state
            .project
            .active_page()
            .unwrap()
            .elements
            .iter()
            .take(2)
            .map(|element| (element.style.position_x, element.style.position_y))
            .collect::<Vec<_>>();
        state.select(Some(ids[0]));
        state.toggle_selection(ids[1]);
        state.move_selection(20, 30);
        let page = state.project.active_page().unwrap();
        assert_eq!(
            page.elements[0].style.position_x,
            original_positions[0].0 + 20
        );
        assert_eq!(
            page.elements[1].style.position_y,
            original_positions[1].1 + 30
        );
        state.align_selection("left");
        let page = state.project.active_page().unwrap();
        assert_eq!(
            page.elements[0].style.position_x,
            page.elements[1].style.position_x
        );
    }
    #[test]
    fn multi_selection_duplicates_and_deletes_as_a_group() {
        let mut state = EditorState::new(Project::default());
        let ids = state
            .project
            .active_page()
            .unwrap()
            .elements
            .iter()
            .map(|e| e.id)
            .take(2)
            .collect::<Vec<_>>();
        state.select(Some(ids[0]));
        state.toggle_selection(ids[1]);
        state.duplicate_selection();
        assert_eq!(state.selected_elements.len(), 2);
        assert_eq!(state.project.active_page().unwrap().elements.len(), 5);
        state.delete_selection();
        assert_eq!(state.project.active_page().unwrap().elements.len(), 3);
    }
    #[test]
    fn canvas_drag_is_one_undoable_operation() {
        let mut state = EditorState::new(Project::default());
        state.snap_enabled = false;
        let ids = state
            .project
            .active_page()
            .unwrap()
            .elements
            .iter()
            .map(|e| e.id)
            .take(2)
            .collect::<Vec<_>>();
        state.select(Some(ids[0]));
        state.toggle_selection(ids[1]);
        state.move_selection_drag(5, 0);
        state.move_selection_drag(7, 0);
        state.finish_transform();
        assert_eq!(
            state.project.active_page().unwrap().elements[0]
                .style
                .position_x,
            12
        );
        assert!(state.undo());
        assert_eq!(
            state.project.active_page().unwrap().elements[0]
                .style
                .position_x,
            0
        );
    }
    #[test]
    fn resize_uses_current_canvas_bounds_and_is_undoable() {
        let mut state = EditorState::new(Project::default());
        let id = state.project.active_page().unwrap().elements[0].id;
        state.select(Some(id));
        state.resize_selected_drag(12, 8, 500, 100);
        state.finish_transform();
        let selected = state.selected().unwrap();
        assert_eq!(selected.style.width, "512px");
        assert_eq!(selected.style.height, "112px");
        assert!(state.undo());
        assert_eq!(
            state.project.active_page().unwrap().elements[0].style.width,
            "auto"
        );
    }
    #[test]
    fn reusable_component_instances_sync_across_pages_but_keep_local_positions() {
        let mut state = EditorState::new(Project::default());
        let ids = state
            .project
            .active_page()
            .unwrap()
            .elements
            .iter()
            .take(2)
            .map(|element| element.id)
            .collect::<Vec<_>>();
        state.select(Some(ids[0]));
        state.toggle_selection(ids[1]);
        assert!(state.create_component_from_selection());
        let component_id = state.project.components[0].id;
        let first_instance = state
            .project
            .active_page()
            .unwrap()
            .elements
            .iter()
            .filter(|element| element.component_id == Some(component_id))
            .map(|element| element.id)
            .collect::<Vec<_>>();
        assert_eq!(first_instance.len(), 2);
        state.add_page("Sobre");
        assert!(state.insert_component(component_id));
        let second_instance = state
            .project
            .active_page()
            .unwrap()
            .elements
            .iter()
            .filter(|element| element.component_id == Some(component_id))
            .map(|element| element.id)
            .collect::<Vec<_>>();
        assert_eq!(second_instance.len(), 2);
        let second_y = state
            .project
            .active_page()
            .unwrap()
            .elements
            .iter()
            .find(|element| element.id == second_instance[0])
            .unwrap()
            .style
            .position_y;
        let part_id = state.project.pages[1]
            .elements
            .iter()
            .find(|element| element.id == second_instance[0])
            .unwrap()
            .component_part_id
            .unwrap();
        state.select(Some(second_instance[0]));
        state.update_selected(|element| element.content = "Conteúdo sincronizado".into());
        state.sync_linked_components();
        assert!(
            state.project.pages[0]
                .elements
                .iter()
                .filter(|element| element.component_id == Some(component_id)
                    && element.component_part_id == Some(part_id))
                .all(|element| element.content == "Conteúdo sincronizado")
        );
        assert!(
            state.project.pages[1]
                .elements
                .iter()
                .filter(|element| element.component_id == Some(component_id)
                    && element.component_part_id == Some(part_id))
                .all(|element| element.content == "Conteúdo sincronizado")
        );
        assert_eq!(
            state.project.pages[1]
                .elements
                .iter()
                .find(|element| element.id == second_instance[0])
                .unwrap()
                .style
                .position_y,
            second_y
        );
    }
    #[test]
    fn duplicating_page_regenerates_element_and_parent_ids() {
        let mut state = EditorState::new(Project::default());
        let original = state.project.pages[0].elements.clone();
        assert!(state.duplicate_active_page());
        assert_eq!(state.project.pages.len(), 2);
        assert_eq!(state.project.active_page, 1);
        let copied = &state.project.pages[1].elements;
        assert_eq!(copied.len(), original.len());
        for (source, copy) in original.iter().zip(copied) {
            assert_ne!(source.id, copy.id);
            if let Some(parent_id) = source.parent_id {
                assert_eq!(
                    copy.parent_id,
                    copied
                        .iter()
                        .find(|item| item.id == copy.parent_id.unwrap())
                        .map(|item| item.id)
                );
                assert_ne!(Some(parent_id), copy.parent_id);
            }
        }
        assert_ne!(state.project.pages[0].slug, state.project.pages[1].slug);
        assert!(state.undo());
        assert_eq!(state.project.pages.len(), 1);
    }

    #[test]
    fn reusable_component_can_be_renamed_and_deleted_without_removing_instances() {
        let mut state = EditorState::new(Project::default());
        let source_id = state.project.active_page().unwrap().elements[0].id;
        state.select(Some(source_id));
        assert!(state.create_component_from_selection());
        let component_id = state.project.components[0].id;
        assert!(state.rename_component(component_id, "Cabeçalho global"));
        assert_eq!(state.project.components[0].name, "Cabeçalho global");
        assert!(state.delete_component(component_id));
        assert!(state.project.components.is_empty());
        let source = state
            .project
            .active_page()
            .unwrap()
            .elements
            .iter()
            .find(|element| element.id == source_id)
            .unwrap();
        assert_eq!(source.component_id, None);
    }
    #[test]
    fn selected_elements_can_be_wrapped_in_a_grid_container() {
        let mut state = EditorState::new(Project::default());
        let ids = state
            .project
            .active_page()
            .unwrap()
            .elements
            .iter()
            .take(2)
            .map(|element| element.id)
            .collect::<Vec<_>>();
        state.select(Some(ids[0]));
        state.toggle_selection(ids[1]);
        assert!(state.wrap_selection_in_container());
        let container = state.selected().unwrap();
        assert_eq!(container.kind, crate::project::ElementKind::Container);
        let container_id = container.id;
        assert_eq!(
            state
                .project
                .active_page()
                .unwrap()
                .elements
                .iter()
                .filter(|element| element.parent_id == Some(container_id))
                .count(),
            2
        );
        assert!(state.set_selected_container_layout("grid"));
        assert!(state.set_selected_container_columns(3));
        let container = state.selected().unwrap();
        assert_eq!(container.style.layout_mode, "grid");
        assert_eq!(container.style.grid_columns, 3);
        state.delete_selected();
        assert!(
            state
                .project
                .active_page()
                .unwrap()
                .elements
                .iter()
                .all(|element| element.parent_id != Some(container_id))
        );
    }
    #[test]
    fn reordering_a_container_moves_its_descendants_as_a_block() {
        let mut state = EditorState::new(Project::default());
        let mut container = Element::new(crate::project::ElementKind::Container);
        let container_id = container.id;
        let mut child_a = Element::new(crate::project::ElementKind::Paragraph);
        child_a.parent_id = Some(container_id);
        let mut child_b = Element::new(crate::project::ElementKind::Button);
        child_b.parent_id = Some(container_id);
        let other = Element::new(crate::project::ElementKind::Heading);
        let other_id = other.id;
        container.name = "Grupo".into();
        let page = state.project.active_page_mut().unwrap();
        page.elements = vec![container, child_a.clone(), other, child_b.clone()];
        state.select(Some(other_id));
        state.move_selected(-1);
        let elements = &state.project.active_page().unwrap().elements;
        assert_eq!(elements[0].id, other_id);
        assert_eq!(elements[1].id, container_id);
        assert_eq!(elements[2].id, child_a.id);
        assert_eq!(elements[3].id, child_b.id);
        assert_eq!(elements[2].parent_id, Some(container_id));
        assert_eq!(elements[3].parent_id, Some(container_id));
    }

    #[test]
    fn drag_reordering_keeps_container_children_attached() {
        let mut state = EditorState::new(Project::default());
        let mut container = Element::new(crate::project::ElementKind::Container);
        let container_id = container.id;
        let mut child = Element::new(crate::project::ElementKind::Paragraph);
        child.parent_id = Some(container_id);
        let other = Element::new(crate::project::ElementKind::Heading);
        let other_id = other.id;
        state.project.active_page_mut().unwrap().elements = vec![container, child.clone(), other];
        assert!(state.reorder_layer(2, 0));
        let elements = &state.project.active_page().unwrap().elements;
        assert_eq!(elements[0].id, other_id);
        assert_eq!(elements[1].id, container_id);
        assert_eq!(elements[2].id, child.id);
        assert_eq!(elements[2].parent_id, Some(container_id));
    }

    #[test]
    fn selected_element_can_be_reordered() {
        let mut state = EditorState::new(Project::default());
        let id = state.project.active_page().unwrap().elements[0].id;
        state.select(Some(id));
        state.move_selected(1);
        assert_eq!(state.project.active_page().unwrap().elements[1].id, id);
    }
    #[test]
    fn clearing_selection_resets_range_anchor_and_redo_clears_it_too() {
        let mut state = EditorState::new(Project::default());
        let id = state.project.active_page().unwrap().elements[0].id;
        state.select(Some(id));
        state.clear_selection();
        assert!(state.selection_anchor.is_none());
        state.add_element(Element::new(crate::project::ElementKind::Paragraph));
        assert!(state.undo());
        assert!(state.redo());
        assert!(state.selection_anchor.is_none());
    }

    #[test]
    fn range_selection_includes_anchor_and_target_in_document_order() {
        let mut state = EditorState::new(Project::default());
        let ids = state
            .project
            .active_page()
            .unwrap()
            .elements
            .iter()
            .map(|element| element.id)
            .collect::<Vec<_>>();
        state.select(Some(ids[0]));
        assert!(state.select_range(ids[2]));
        assert_eq!(state.selected_elements, ids);
        assert!(state.select_range(ids[1]));
        assert_eq!(state.selected_elements, vec![ids[0], ids[1]]);
    }

    #[test]
    fn multiple_selected_layers_move_into_a_container_without_flattening_nested_children() {
        let mut state = EditorState::new(Project::default());
        let mut target = Element::new(crate::project::ElementKind::Container);
        let target_id = target.id;
        let mut group = Element::new(crate::project::ElementKind::Container);
        let group_id = group.id;
        let mut child = Element::new(crate::project::ElementKind::Paragraph);
        child.parent_id = Some(group_id);
        let sibling = Element::new(crate::project::ElementKind::Button);
        let sibling_id = sibling.id;
        let page = state.project.active_page_mut().unwrap();
        page.elements
            .extend([target, group, child.clone(), sibling]);
        state.select(Some(group_id));
        state.toggle_selection(child.id);
        state.toggle_selection(sibling_id);
        let target_index = state
            .project
            .active_page()
            .unwrap()
            .elements
            .iter()
            .position(|element| element.id == target_id)
            .unwrap();
        assert!(state.move_selected_into_container(target_index));
        let page = state.project.active_page().unwrap();
        assert_eq!(
            page.elements
                .iter()
                .find(|element| element.id == group_id)
                .unwrap()
                .parent_id,
            Some(target_id)
        );
        assert_eq!(
            page.elements
                .iter()
                .find(|element| element.id == sibling_id)
                .unwrap()
                .parent_id,
            Some(target_id)
        );
        assert_eq!(
            page.elements
                .iter()
                .find(|element| element.id == child.id)
                .unwrap()
                .parent_id,
            Some(group_id)
        );
    }

    #[test]
    fn nesting_a_container_inside_its_descendant_is_rejected() {
        let mut state = EditorState::new(Project::default());
        let mut parent = Element::new(crate::project::ElementKind::Container);
        let parent_id = parent.id;
        let mut child = Element::new(crate::project::ElementKind::Container);
        let child_id = child.id;
        child.parent_id = Some(parent_id);
        let page = state.project.active_page_mut().unwrap();
        page.elements.push(parent);
        page.elements.push(child);
        state.select(Some(parent_id));
        let child_index = state
            .project
            .active_page()
            .unwrap()
            .elements
            .iter()
            .position(|element| element.id == child_id)
            .unwrap();
        assert!(!state.move_selected_into_container(child_index));
        assert_eq!(
            state
                .project
                .active_page()
                .unwrap()
                .elements
                .iter()
                .find(|element| element.id == parent_id)
                .unwrap()
                .parent_id,
            None
        );
    }

    #[test]
    fn selected_layer_can_be_nested_and_unnested_safely() {
        let mut state = EditorState::new(Project::default());
        let ids = state
            .project
            .active_page()
            .unwrap()
            .elements
            .iter()
            .map(|element| element.id)
            .collect::<Vec<_>>();
        let mut container = Element::new(crate::project::ElementKind::Container);
        let container_id = container.id;
        state
            .project
            .active_page_mut()
            .unwrap()
            .elements
            .push(container);
        state.select(Some(ids[0]));
        let container_index = state
            .project
            .active_page()
            .unwrap()
            .elements
            .iter()
            .position(|element| element.id == container_id)
            .unwrap();
        assert!(state.move_selected_into_container(container_index));
        assert_eq!(
            state
                .project
                .active_page()
                .unwrap()
                .elements
                .iter()
                .find(|element| element.id == ids[0])
                .unwrap()
                .parent_id,
            Some(container_id)
        );
        assert!(state.move_selected_out_of_container());
        assert_eq!(
            state
                .project
                .active_page()
                .unwrap()
                .elements
                .iter()
                .find(|element| element.id == ids[0])
                .unwrap()
                .parent_id,
            None
        );
    }

    #[test]
    fn applying_appearance_to_selection_preserves_geometry_and_skips_locked_layers() {
        let mut state = EditorState::new(Project::default());
        let ids = state
            .project
            .active_page()
            .unwrap()
            .elements
            .iter()
            .take(3)
            .map(|element| element.id)
            .collect::<Vec<_>>();
        state.select(Some(ids[0]));
        state.update_selected(|element| {
            element.style.color = "#ff0000".into();
            element.style.background = "#112233".into();
            element.style.font_size = 28;
            element.style.border_radius = 12;
        });
        state.select(Some(ids[0]));
        state.toggle_selection(ids[1]);
        state.toggle_selection(ids[2]);
        state.project.active_page_mut().unwrap().elements[2].locked = true;
        state.selected_element = Some(ids[0]);
        let original_x = state.project.active_page().unwrap().elements[1]
            .style
            .position_x;
        let original_width = state.project.active_page().unwrap().elements[1]
            .style
            .width
            .clone();
        assert!(state.apply_selected_appearance_to_selection());
        let page = state.project.active_page().unwrap();
        let target = page
            .elements
            .iter()
            .find(|element| element.id == ids[1])
            .unwrap();
        assert_eq!(target.style.color, "#ff0000");
        assert_eq!(target.style.background, "#112233");
        assert_eq!(target.style.font_size, 28);
        assert_eq!(target.style.border_radius, 12);
        assert_eq!(target.style.position_x, original_x);
        assert_eq!(target.style.width, original_width);
        assert_ne!(
            page.elements
                .iter()
                .find(|element| element.id == ids[2])
                .unwrap()
                .style
                .color,
            "#ff0000"
        );
        assert!(state.undo());
        assert_ne!(
            state.project.active_page().unwrap().elements[1].style.color,
            "#ff0000"
        );
    }

    #[test]
    fn repeated_small_pointer_deltas_accumulate_before_grid_snapping() {
        let mut state = EditorState::new(Project::default());
        let id = state.project.active_page().unwrap().elements[0].id;
        state.select(Some(id));
        for _ in 0..8 {
            state.move_selection_drag(1, 0);
        }
        state.finish_transform();
        assert_eq!(
            state.project.active_page().unwrap().elements[0]
                .style
                .position_x,
            8
        );
        state.resize_selected_drag(1, 0, 500, 100);
        for _ in 1..8 {
            state.resize_selected_drag(1, 0, 500, 100);
        }
        state.finish_transform();
        assert_eq!(
            state.project.active_page().unwrap().elements[0].style.width,
            "512px"
        );
    }

    #[test]
    fn canvas_drag_snaps_to_grid_and_keeps_group_offsets() {
        let mut state = EditorState::new(Project::default());
        state.snap_grid_size = 16;
        let ids = state
            .project
            .active_page()
            .unwrap()
            .elements
            .iter()
            .take(2)
            .map(|element| element.id)
            .collect::<Vec<_>>();
        state.select(Some(ids[0]));
        state.toggle_selection(ids[1]);
        state.move_selection_drag(7, 9);
        state.finish_transform();
        let page = state.project.active_page().unwrap();
        assert_eq!(page.elements[0].style.position_x, 0);
        assert_eq!(page.elements[0].style.position_y, 16);
        assert_eq!(page.elements[1].style.position_y, 136);
        state.move_selection_drag(10, 0);
        state.finish_transform();
        let page = state.project.active_page().unwrap();
        assert_eq!(page.elements[0].style.position_x, 16);
        assert_eq!(page.elements[0].style.position_y, 16);
        assert_eq!(page.elements[1].style.position_y, 136);
    }

    #[test]
    fn container_collapse_state_can_be_toggled_without_changing_project_content() {
        let mut state = EditorState::new(Project::default());
        let ids = state
            .project
            .active_page()
            .unwrap()
            .elements
            .iter()
            .take(2)
            .map(|element| element.id)
            .collect::<Vec<_>>();
        state.select(Some(ids[0]));
        state.toggle_selection(ids[1]);
        assert!(state.wrap_selection_in_container());
        let container_id = state.selected().unwrap().id;
        let index = state
            .project
            .active_page()
            .unwrap()
            .elements
            .iter()
            .position(|element| element.id == container_id)
            .unwrap();
        assert!(!state.is_container_collapsed(container_id));
        assert!(state.toggle_container_collapsed(index));
        assert!(state.is_container_collapsed(container_id));
        assert!(state.toggle_container_collapsed(index));
        assert!(!state.is_container_collapsed(container_id));
    }
}

fn autosave_path() -> PathBuf {
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("USERPROFILE")
                .map(|home| PathBuf::from(home).join("AppData").join("Roaming"))
        })
        .unwrap_or_else(std::env::temp_dir);

    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|home| {
            PathBuf::from(home)
                .join("Library")
                .join("Application Support")
        })
        .unwrap_or_else(std::env::temp_dir);

    #[cfg(all(unix, not(target_os = "macos")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local").join("share"))
        })
        .unwrap_or_else(std::env::temp_dir);

    #[cfg(not(any(windows, unix)))]
    let base = std::env::temp_dir();

    base.join("OpenWebEditor").join("autosave.owe")
}
fn backup_existing(path: &PathBuf) -> io::Result<()> {
    if !path.is_file() {
        return Ok(());
    }
    let parent = path.parent().unwrap_or_else(|| std::path::Path::new("."));
    let backup_dir = parent.join("backups");
    fs::create_dir_all(&backup_dir)?;
    let filename = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("project");
    let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("owe");
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    fs::copy(
        path,
        backup_dir.join(format!("{filename}-{stamp}.{extension}")),
    )?;
    Ok(())
}
