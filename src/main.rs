mod background_removal;
mod editor;
mod export;
mod library;
mod plugins;
mod project;
mod theme;

use background_removal::{apply_mask_strokes, run as run_background_removal};
use editor::EditorState;
use library::build_preset;
use plugins::PluginRegistry;
use project::{Element, ElementKind, Project};
use slint::{Color, Image, ModelRc, SharedString, VecModel};
use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
};

slint::include_modules!();

fn refresh_ui(ui: &MainWindow, state: &EditorState) {
    let query = ui.get_layer_query().to_lowercase();
    let mut elements: Vec<SharedString> = Vec::new();
    let mut element_drag_ids: Vec<SharedString> = Vec::new();
    let mut element_indices: Vec<i32> = Vec::new();
    let mut element_visibility: Vec<bool> = Vec::new();
    let mut element_locked: Vec<bool> = Vec::new();
    let mut element_selected: Vec<bool> = Vec::new();
    let mut element_is_container: Vec<bool> = Vec::new();
    let mut element_collapsed: Vec<bool> = Vec::new();
    if let Some(page) = state.project.active_page() {
        for (index, element) in page.elements.iter().enumerate() {
            let preview = element.content.lines().next().unwrap_or("").trim();
            let label = if element.name.trim().is_empty() {
                element.label()
            } else if preview.is_empty() || preview == element.name {
                element.name.clone()
            } else {
                format!(
                    "{} · {}",
                    element.name,
                    preview.chars().take(32).collect::<String>()
                )
            };
            // Render the flat element array as a readable hierarchy while keeping
            // the original page index for every layer action.
            let mut depth = 0usize;
            let mut ancestor = element.parent_id;
            while let Some(parent_id) = ancestor {
                if depth >= 32 {
                    break;
                }
                if let Some(parent) = page
                    .elements
                    .iter()
                    .find(|candidate| candidate.id == parent_id)
                {
                    depth += 1;
                    ancestor = parent.parent_id;
                } else {
                    break;
                }
            }
            let mut hidden_by_collapsed_ancestor = false;
            let mut ancestor = element.parent_id;
            let mut visited = 0usize;
            while let Some(parent_id) = ancestor {
                if state.is_container_collapsed(parent_id) {
                    hidden_by_collapsed_ancestor = true;
                    break;
                }
                if visited >= 32 {
                    break;
                }
                ancestor = page
                    .elements
                    .iter()
                    .find(|candidate| candidate.id == parent_id)
                    .and_then(|parent| parent.parent_id);
                visited += 1;
            }
            if hidden_by_collapsed_ancestor && query.is_empty() {
                continue;
            }
            let marker = if element.kind == crate::project::ElementKind::Container {
                if state.is_container_collapsed(element.id) {
                    "▸ "
                } else {
                    "▾ "
                }
            } else if depth > 0 {
                "↳ "
            } else {
                "• "
            };
            let label = format!("{}{}{}", "  ".repeat(depth.min(12)), marker, label);
            let matches_query = query.is_empty()
                || label.to_lowercase().contains(&query)
                || element.name.to_lowercase().contains(&query)
                || element.content.to_lowercase().contains(&query);
            if matches_query {
                elements.push(label.into());
                element_drag_ids.push(element.id.to_string().into());
                element_indices.push(index as i32);
                element_visibility.push(element.visible);
                element_locked.push(element.locked);
                element_selected.push(state.selected_elements.contains(&element.id));
                element_is_container.push(element.kind == crate::project::ElementKind::Container);
                element_collapsed.push(state.is_container_collapsed(element.id));
            }
        }
    }
    ui.set_elements(ModelRc::new(VecModel::from(elements)));
    ui.set_element_drag_ids(ModelRc::new(VecModel::from(element_drag_ids)));
    ui.set_element_indices(ModelRc::new(VecModel::from(element_indices)));
    ui.set_element_visibility(ModelRc::new(VecModel::from(element_visibility)));
    ui.set_element_locked(ModelRc::new(VecModel::from(element_locked)));
    ui.set_element_selected(ModelRc::new(VecModel::from(element_selected)));
    ui.set_element_is_container(ModelRc::new(VecModel::from(element_is_container)));
    ui.set_element_collapsed(ModelRc::new(VecModel::from(element_collapsed)));
    ui.set_selection_count(state.selected_elements.len() as i32);
    ui.set_snap_enabled(state.snap_enabled);
    ui.set_snap_grid_size(state.snap_grid_size);
    let visible: Vec<&Element> = state
        .project
        .active_page()
        .map(|p| p.elements.iter().collect())
        .unwrap_or_default();
    let preview_texts: Vec<SharedString> =
        visible.iter().map(|e| e.content.clone().into()).collect();
    let preview_visibility: Vec<bool> = visible.iter().map(|e| e.visible).collect();
    let preview_selected: Vec<bool> = visible
        .iter()
        .map(|e| state.selected_elements.contains(&e.id))
        .collect();
    let preview_x: Vec<i32> = visible.iter().map(|e| e.style.position_x).collect();
    let preview_y: Vec<i32> = visible.iter().map(|e| e.style.position_y).collect();
    let preview_canvas_height = visible
        .iter()
        .map(|e| {
            e.style
                .position_y
                .saturating_add(dimension_px(&e.style.height).max(220))
        })
        .max()
        .unwrap_or(0)
        .saturating_add(80)
        .clamp(900, 6000);
    let preview_colors: Vec<Color> = visible
        .iter()
        .map(|e| parse_css_color(&e.style.color))
        .collect();
    let preview_backgrounds: Vec<Color> = visible
        .iter()
        .map(|e| parse_css_color(&e.style.background))
        .collect();
    let preview_font_sizes: Vec<i32> = visible.iter().map(|e| e.style.font_size as i32).collect();
    let preview_font_weights: Vec<i32> =
        visible.iter().map(|e| e.style.font_weight as i32).collect();
    let preview_italics: Vec<bool> = visible.iter().map(|e| e.style.font_italic).collect();
    let preview_font_families: Vec<SharedString> = visible
        .iter()
        .map(|e| e.style.font_family.clone().into())
        .collect();
    let preview_paddings: Vec<i32> = visible.iter().map(|e| e.style.padding as i32).collect();
    let preview_margins: Vec<i32> = visible.iter().map(|e| e.style.margin as i32).collect();
    let preview_widths: Vec<i32> = visible
        .iter()
        .map(|e| dimension_px(&e.style.width))
        .collect();
    let preview_heights: Vec<i32> = visible
        .iter()
        .map(|e| dimension_px(&e.style.height))
        .collect();
    let preview_radii: Vec<i32> = visible
        .iter()
        .map(|e| e.style.border_radius as i32)
        .collect();
    let preview_aligns: Vec<SharedString> = visible
        .iter()
        .map(|e| e.style.text_align.clone().into())
        .collect();
    let preview_kinds: Vec<SharedString> = visible.iter().map(|e| e.kind.label().into()).collect();
    let root_path = state
        .project_path
        .as_deref()
        .and_then(|p| p.parent())
        .unwrap_or_else(|| std::path::Path::new("."));
    let preview_images: Vec<Image> = visible
        .iter()
        .map(|e| {
            if e.asset_path.is_empty() {
                Image::default()
            } else {
                Image::load_from_path(&root_path.join(&e.asset_path)).unwrap_or_default()
            }
        })
        .collect();
    ui.set_preview_texts(ModelRc::new(VecModel::from(preview_texts)));
    ui.set_preview_visibility(ModelRc::new(VecModel::from(preview_visibility)));
    ui.set_preview_selected(ModelRc::new(VecModel::from(preview_selected)));
    ui.set_preview_x(ModelRc::new(VecModel::from(preview_x)));
    ui.set_preview_y(ModelRc::new(VecModel::from(preview_y)));
    ui.set_preview_canvas_height(preview_canvas_height);
    ui.set_preview_colors(ModelRc::new(VecModel::from(preview_colors)));
    ui.set_preview_backgrounds(ModelRc::new(VecModel::from(preview_backgrounds)));
    ui.set_preview_font_sizes(ModelRc::new(VecModel::from(preview_font_sizes)));
    ui.set_preview_font_weights(ModelRc::new(VecModel::from(preview_font_weights)));
    ui.set_preview_italics(ModelRc::new(VecModel::from(preview_italics)));
    ui.set_preview_font_families(ModelRc::new(VecModel::from(preview_font_families)));
    ui.set_preview_paddings(ModelRc::new(VecModel::from(preview_paddings)));
    ui.set_preview_margins(ModelRc::new(VecModel::from(preview_margins)));
    ui.set_preview_widths(ModelRc::new(VecModel::from(preview_widths)));
    ui.set_preview_heights(ModelRc::new(VecModel::from(preview_heights)));
    ui.set_preview_radii(ModelRc::new(VecModel::from(preview_radii)));
    ui.set_preview_aligns(ModelRc::new(VecModel::from(preview_aligns)));
    ui.set_preview_kinds(ModelRc::new(VecModel::from(preview_kinds)));
    ui.set_preview_images(ModelRc::new(VecModel::from(preview_images)));
    let preview_selected = state
        .selected()
        .and_then(|selected| {
            state
                .project
                .active_page()
                .and_then(|p| p.elements.iter().position(|e| e.id == selected.id))
                .map(|i| i as i32)
        })
        .unwrap_or(-1);
    ui.set_preview_selected_index(preview_selected);
    let pages: Vec<SharedString> = state
        .project
        .pages
        .iter()
        .map(|p| p.name.clone().into())
        .collect();
    ui.set_pages(ModelRc::new(VecModel::from(pages)));
    let assets: Vec<SharedString> = state
        .project
        .assets
        .iter()
        .cloned()
        .map(Into::into)
        .collect();
    ui.set_assets(ModelRc::new(VecModel::from(assets)));
    let reusable_components: Vec<SharedString> = state
        .project
        .components
        .iter()
        .map(|component| component.name.clone().into())
        .collect();
    ui.set_reusable_components(ModelRc::new(VecModel::from(reusable_components)));
    let selected_component_index = ui.get_selected_component_index();
    if let Some(component) = state
        .project
        .components
        .get(selected_component_index.max(0) as usize)
        .filter(|_| selected_component_index >= 0)
    {
        ui.set_selected_component_name(component.name.clone().into());
    } else {
        ui.set_selected_component_index(-1);
        ui.set_selected_component_name("".into());
    }
    ui.set_active_page(state.project.active_page as i32);
    ui.set_project_name(state.project.name.clone().into());
    ui.set_active_page_name(
        state
            .project
            .active_page()
            .map(|p| p.name.clone())
            .unwrap_or_default()
            .into(),
    );
    let palette = theme::get(&state.project.theme);
    ui.set_theme_dark(palette.dark);
    ui.set_theme_name(palette.name.into());
    ui.set_theme_accent(parse_css_color(palette.accent));
    ui.set_theme_background(parse_css_color(palette.background));
    ui.set_theme_surface(parse_css_color(palette.surface));
    ui.set_theme_text(parse_css_color(palette.text));
    ui.set_animations_enabled(state.project.animations_enabled);
    ui.set_custom_css(state.project.custom_css.clone().into());
    ui.set_custom_js(state.project.custom_js.clone().into());
    if let Some(e) = state.selected() {
        let index = state
            .project
            .active_page()
            .and_then(|p| p.elements.iter().position(|x| x.id == e.id))
            .unwrap_or(0);
        ui.set_selected_element_index(index as i32);
        ui.set_selected_text(e.content.clone().into());
        ui.set_selected_href(e.href.clone().into());
        ui.set_selected_color(e.style.color.clone().into());
        ui.set_selected_background(e.style.background.clone().into());
        ui.set_selected_font_size(e.style.font_size as i32);
        ui.set_selected_align(e.style.text_align.clone().into());
        ui.set_selected_margin(e.style.margin as i32);
        ui.set_selected_padding(e.style.padding as i32);
        ui.set_selected_radius(e.style.border_radius as i32);
        ui.set_selected_width(e.style.width.clone().into());
        ui.set_selected_height(e.style.height.clone().into());
        ui.set_selected_x(e.style.position_x);
        ui.set_selected_y(e.style.position_y);
        ui.set_selected_layout_mode(e.style.layout_mode.clone().into());
        ui.set_selected_flex_direction(e.style.flex_direction.clone().into());
        ui.set_selected_layout_gap(e.style.layout_gap as i32);
        ui.set_selected_grid_columns(e.style.grid_columns as i32);
        ui.set_selected_filter_css(e.style.filter_css.clone().into());
        ui.set_selected_blend_mode(e.style.blend_mode.clone().into());
        ui.set_selected_box_shadow(e.style.box_shadow.clone().into());
        ui.set_selected_text_shadow(e.style.text_shadow.clone().into());
        ui.set_selected_visible(e.visible);
        ui.set_selected_name(e.name.clone().into());
        ui.set_selected_original_available(!e.original_asset_path.is_empty());
        ui.set_selected_cutout_available(
            !e.original_asset_path.is_empty() && e.asset_path != e.original_asset_path,
        );
        ui.set_selected_kind(e.kind.label().into());
        ui.set_selected_font_family(e.style.font_family.clone().into());
        ui.set_selected_bold(e.style.font_weight >= 600);
        ui.set_selected_italic(e.style.font_italic);
    } else {
        ui.set_selected_element_index(-1);
        ui.set_selected_filter_css("".into());
        ui.set_selected_blend_mode("normal".into());
        ui.set_selected_box_shadow("".into());
        ui.set_selected_text_shadow("".into());
        ui.set_selected_text("".into());
        ui.set_selected_href("".into());
        ui.set_selected_color("#202b3a".into());
        ui.set_selected_background("transparent".into());
        ui.set_selected_font_size(16);
        ui.set_selected_align("left".into());
        ui.set_selected_name("".into());
        ui.set_selected_original_available(false);
        ui.set_selected_cutout_available(false);
        ui.set_selected_kind("Nenhum elemento selecionado".into());
        ui.set_selected_x(0);
        ui.set_selected_y(0);
        ui.set_selected_font_family("system-ui".into());
        ui.set_selected_bold(false);
        ui.set_selected_italic(false);
    }
    let page_name = state
        .project
        .active_page()
        .map(|p| p.name.as_str())
        .unwrap_or("Sem página");
    ui.set_status(
        format!(
            "{}  •  {} elemento(s)  •  {}",
            if state.dirty {
                "Alterações não salvas"
            } else {
                "Tudo salvo"
            },
            state
                .project
                .active_page()
                .map(|p| p.elements.len())
                .unwrap_or(0),
            page_name
        )
        .into(),
    );
}
fn dimension_px(value: &str) -> i32 {
    value
        .trim()
        .strip_suffix("px")
        .and_then(|v| v.trim().parse::<i32>().ok())
        .unwrap_or(0)
        .clamp(0, 4000)
}
fn parse_css_color(value: &str) -> Color {
    let value = value.trim();
    if value == "transparent" {
        return Color::from_argb_u8(0, 0, 0, 0);
    }
    if let Some(hex) = value.strip_prefix('#') {
        if hex.len() == 6 {
            if let Ok(rgb) = u32::from_str_radix(hex, 16) {
                return Color::from_rgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8);
            }
        }
        if hex.len() == 3 {
            let mut chars = hex.chars();
            if let (Some(r), Some(g), Some(b)) = (chars.next(), chars.next(), chars.next()) {
                if let (Some(r), Some(g), Some(b)) =
                    (r.to_digit(16), g.to_digit(16), b.to_digit(16))
                {
                    return Color::from_rgb_u8((r * 17) as u8, (g * 17) as u8, (b * 17) as u8);
                }
            }
        }
    }
    match value.to_ascii_lowercase().as_str() {
        "white" => Color::from_rgb_u8(255, 255, 255),
        "black" => Color::from_rgb_u8(0, 0, 0),
        "red" => Color::from_rgb_u8(255, 0, 0),
        "blue" => Color::from_rgb_u8(0, 0, 255),
        "green" => Color::from_rgb_u8(0, 128, 0),
        _ => Color::from_rgb_u8(39, 52, 73),
    }
}

fn command_catalog() -> Vec<&'static str> {
    vec![
        "Adicionar título",
        "Adicionar parágrafo",
        "Adicionar botão",
        "Adicionar seção",
        "Adicionar link",
        "Adicionar imagem",
        "Adicionar lista",
        "Adicionar container",
        "Criar página",
        "Salvar projeto",
        "Salvar projeto como",
        "Exportar site",
        "Desfazer",
        "Refazer",
        "Duplicar seleção",
        "Excluir seleção",
        "Mover camada para cima",
        "Mover camada para baixo",
        "Mostrar/recolher inspetor",
        "Alternar tema",
        "Abrir Code Studio",
        "Abrir Marketplace",
        "Gerenciar plugins",
        "Inserir hero / destaque",
        "Inserir grade de recursos",
        "Inserir indicadores",
        "Inserir depoimentos",
        "Inserir planos e preços",
        "Inserir perguntas frequentes",
        "Inserir chamada para ação",
        "Inserir contato",
        "Inserir newsletter",
        "Inserir rodapé",
        "Criar componente reutilizável da seleção",
        "Inserir último componente da biblioteca",
    ]
}
fn filtered_commands(query: &str) -> Vec<SharedString> {
    let needle = query.trim().to_lowercase();
    command_catalog()
        .into_iter()
        .filter(|label| needle.is_empty() || label.to_lowercase().contains(&needle))
        .map(SharedString::from)
        .collect()
}

#[cfg(test)]
mod command_palette_tests {
    use super::*;

    #[test]
    fn command_search_filters_case_insensitively() {
        let results = filtered_commands("EXPORTAR");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].as_str(), "Exportar site");
    }

    #[test]
    fn empty_command_search_returns_full_catalog() {
        assert_eq!(filtered_commands("").len(), command_catalog().len());
    }

    #[test]
    fn command_search_can_find_editor_panels() {
        let results = filtered_commands("inspetor");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].as_str(), "Mostrar/recolher inspetor");
    }
}

fn autosave(state: &mut EditorState) {
    state.sync_linked_components();
    if let Err(error) = state.autosave() {
        eprintln!("Autosave: {error}");
    }
}

fn collect_code_files(root: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 5 || out.len() >= 500 {
        return;
    }
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    let mut entries = entries.filter_map(Result::ok).collect::<Vec<_>>();
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        if out.len() >= 500 {
            break;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
            if !name.starts_with('.')
                && !matches!(
                    name.as_str(),
                    "target" | "node_modules" | "dist" | "build" | "vendor"
                )
            {
                collect_code_files(&path, depth + 1, out);
            }
        } else {
            let allowed = [
                "html", "htm", "css", "scss", "js", "mjs", "ts", "tsx", "jsx", "json", "md", "txt",
                "rs", "toml", "yaml", "yml", "xml", "svg", "sql", "py", "sh",
            ];
            if path
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| allowed.contains(&ext.to_ascii_lowercase().as_str()))
                .unwrap_or(false)
            {
                out.push(path);
            }
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    ui.set_command_results(ModelRc::new(VecModel::from(filtered_commands(""))));
    let code_window = CodeEditorWindow::new()?;
    let plugin_manager = PluginManagerWindow::new()?;
    let marketplace_window = MarketplaceWindow::new()?;
    let code_path = Rc::new(RefCell::new(None::<PathBuf>));
    let code_buffer = Rc::new(RefCell::new(String::new()));
    let code_root = Rc::new(RefCell::new(None::<PathBuf>));
    let code_paths = Rc::new(RefCell::new(Vec::<PathBuf>::new()));
    {
        let weak = code_window.as_weak();
        let root = code_root.clone();
        let paths = code_paths.clone();
        code_window.on_choose_code_workspace(move || {
            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                let mut files = Vec::new();
                collect_code_files(&folder, 0, &mut files);
                let labels: Vec<SharedString> = files
                    .iter()
                    .map(|path| {
                        path.strip_prefix(&folder)
                            .unwrap_or(path)
                            .to_string_lossy()
                            .replace('\\', "/")
                            .into()
                    })
                    .collect();
                *root.borrow_mut() = Some(folder);
                *paths.borrow_mut() = files;
                if let Some(window) = weak.upgrade() {
                    window.set_code_files(ModelRc::new(VecModel::from(labels)));
                    window.set_code_status("Pasta de trabalho carregada".into());
                }
            }
        });
    }
    {
        let weak = code_window.as_weak();
        let paths = code_paths.clone();
        let path = code_path.clone();
        let buffer = code_buffer.clone();
        code_window.on_select_code_file(move |index| {
            let selected = paths.borrow().get(index as usize).cloned();
            if let Some(selected) = selected {
                match fs::read_to_string(&selected) {
                    Ok(contents) => {
                        *path.borrow_mut() = Some(selected.clone());
                        *buffer.borrow_mut() = contents.clone();
                        if let Some(window) = weak.upgrade() {
                            window.set_code_file_name(
                                selected
                                    .file_name()
                                    .and_then(|s| s.to_str())
                                    .unwrap_or("Arquivo")
                                    .into(),
                            );
                            window.set_code_text(contents.into());
                            window.set_code_status("Arquivo aberto no workspace".into());
                        }
                    }
                    Err(error) => {
                        if let Some(window) = weak.upgrade() {
                            window
                                .set_code_status(format!("Não foi possível abrir: {error}").into());
                        }
                    }
                }
            }
        });
    }
    {
        let weak = code_window.as_weak();
        let main_weak = ui.as_weak();
        let path = code_path.clone();
        let buffer = code_buffer.clone();
        code_window.on_open_code_file(move || {
            if let Some(selected) = rfd::FileDialog::new().pick_file() {
                match fs::read_to_string(&selected) {
                    Ok(contents) => {
                        *path.borrow_mut() = Some(selected.clone());
                        *buffer.borrow_mut() = contents.clone();
                        if let Some(window) = weak.upgrade() {
                            window.set_code_file_name(
                                selected
                                    .file_name()
                                    .and_then(|s| s.to_str())
                                    .unwrap_or("Arquivo")
                                    .into(),
                            );
                            window.set_code_text(contents.into());
                            window.set_code_status("Arquivo carregado".into());
                        }
                    }
                    Err(error) => {
                        if let Some(window) = weak.upgrade() {
                            window.set_code_status(format!("Falha ao abrir: {error}").into());
                        }
                    }
                }
            }
            let _ = &main_weak;
        });
    }
    {
        let buffer = code_buffer.clone();
        code_window.on_update_code_text(move |value| {
            *buffer.borrow_mut() = value.to_string();
        });
    }
    {
        let weak = code_window.as_weak();
        let main_weak = ui.as_weak();
        let path = code_path.clone();
        let buffer = code_buffer.clone();
        code_window.on_save_code_file(move || {
            let current = path.borrow().clone();
            let target = if current.is_some() {
                current
            } else {
                rfd::FileDialog::new()
                    .set_file_name("index.html")
                    .save_file()
            };
            if let Some(target) = target {
                match fs::write(&target, buffer.borrow().as_bytes()) {
                    Ok(()) => {
                        *path.borrow_mut() = Some(target.clone());
                        if let Some(window) = weak.upgrade() {
                            window.set_code_file_name(
                                target
                                    .file_name()
                                    .and_then(|s| s.to_str())
                                    .unwrap_or("Arquivo")
                                    .into(),
                            );
                            window.set_code_status("Arquivo salvo".into());
                        }
                        if let Some(main) = main_weak.upgrade() {
                            main.set_status("Arquivo de código salvo".into());
                        }
                    }
                    Err(error) => {
                        if let Some(window) = weak.upgrade() {
                            window.set_code_status(format!("Falha ao salvar: {error}").into());
                        }
                    }
                }
            }
        });
    }
    {
        let weak = code_window.as_weak();
        ui.on_open_code_editor(move || {
            if let Some(window) = weak.upgrade() {
                let _ = window.show();
            }
        });
    }
    let restored = EditorState::restore_autosave();
    let recovered = restored.is_ok();
    let state = Rc::new(RefCell::new(
        restored.unwrap_or_else(|_| EditorState::new(Project::default())),
    ));
    let plugins = Rc::new(RefCell::new(PluginRegistry::discover()));
    let plugin_labels: Vec<SharedString> = plugins
        .borrow()
        .labels()
        .into_iter()
        .map(Into::into)
        .collect();
    ui.set_plugins(ModelRc::new(VecModel::from(plugin_labels)));
    let initial_plugins: Vec<SharedString> = plugins
        .borrow()
        .installed
        .iter()
        .map(|p| {
            format!(
                "{}  ·  v{}  ·  {}",
                p.name,
                p.version,
                if p.enabled { "Ativo" } else { "Desativado" }
            )
            .into()
        })
        .collect();
    let initial_diagnostics: Vec<SharedString> = plugins
        .borrow()
        .diagnostics
        .iter()
        .map(|d| {
            format!(
                "{} — {}",
                if d.plugin_id.is_empty() {
                    "Pacote".to_string()
                } else {
                    d.plugin_id.clone()
                },
                d.message
            )
            .into()
        })
        .collect();
    plugin_manager.set_installed_plugins(ModelRc::new(VecModel::from(initial_plugins)));
    plugin_manager.set_plugin_diagnostics(ModelRc::new(VecModel::from(initial_diagnostics)));
    plugin_manager.set_plugin_summary(
        format!(
            "{} extensões · {} ações disponíveis",
            plugins.borrow().plugin_count(),
            plugins.borrow().action_count()
        )
        .into(),
    );
    {
        let manager_weak = plugin_manager.as_weak();
        let registry = plugins.clone();
        let ui_weak = ui.as_weak();
        let install = move || {
            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                let result = PluginRegistry::install_from_folder(&folder);
                let refreshed = PluginRegistry::discover();
                let installed: Vec<SharedString> = refreshed
                    .installed
                    .iter()
                    .map(|p| {
                        format!(
                            "{}  ·  v{}  ·  {}",
                            p.name,
                            p.version,
                            if p.enabled { "Ativo" } else { "Desativado" }
                        )
                        .into()
                    })
                    .collect();
                let diagnostics: Vec<SharedString> = refreshed
                    .diagnostics
                    .iter()
                    .map(|d| {
                        format!(
                            "{} — {}",
                            if d.plugin_id.is_empty() {
                                "Pacote".to_string()
                            } else {
                                d.plugin_id.clone()
                            },
                            d.message
                        )
                        .into()
                    })
                    .collect();
                if let Some(manager) = manager_weak.upgrade() {
                    manager.set_installed_plugins(ModelRc::new(VecModel::from(installed)));
                    manager.set_plugin_diagnostics(ModelRc::new(VecModel::from(diagnostics)));
                    manager.set_plugin_summary(
                        format!(
                            "{} extensões · {} ações disponíveis",
                            refreshed.plugin_count(),
                            refreshed.action_count()
                        )
                        .into(),
                    );
                    manager.set_plugin_status(match result {
                        Ok(path) => format!("Instalado em {}", path.display()).into(),
                        Err(error) => format!("Instalação não concluída: {error}").into(),
                    });
                }
                *registry.borrow_mut() = refreshed;
                if let Some(main) = ui_weak.upgrade() {
                    let labels: Vec<SharedString> = registry
                        .borrow()
                        .labels()
                        .into_iter()
                        .map(Into::into)
                        .collect();
                    main.set_plugins(ModelRc::new(VecModel::from(labels)));
                    main.set_status("Catálogo local de extensões atualizado".into());
                }
            }
        };
        let manager_weak = plugin_manager.as_weak();
        plugin_manager.on_install_plugin(install);
        let registry = plugins.clone();
        let main_weak = ui.as_weak();
        plugin_manager.on_reload_plugins(move || {
            let refreshed = PluginRegistry::discover();
            let installed: Vec<SharedString> = refreshed
                .installed
                .iter()
                .map(|p| {
                    format!(
                        "{}  ·  v{}  ·  {}",
                        p.name,
                        p.version,
                        if p.enabled { "Ativo" } else { "Desativado" }
                    )
                    .into()
                })
                .collect();
            let diagnostics: Vec<SharedString> = refreshed
                .diagnostics
                .iter()
                .map(|d| {
                    format!(
                        "{} — {}",
                        if d.plugin_id.is_empty() {
                            "Pacote".to_string()
                        } else {
                            d.plugin_id.clone()
                        },
                        d.message
                    )
                    .into()
                })
                .collect();
            if let Some(manager) = manager_weak.upgrade() {
                manager.set_installed_plugins(ModelRc::new(VecModel::from(installed)));
                manager.set_plugin_diagnostics(ModelRc::new(VecModel::from(diagnostics)));
                manager.set_plugin_summary(
                    format!(
                        "{} extensões · {} ações disponíveis",
                        refreshed.plugin_count(),
                        refreshed.action_count()
                    )
                    .into(),
                );
                manager.set_plugin_status("Catálogo recarregado".into());
            }
            *registry.borrow_mut() = refreshed;
            if let Some(main) = main_weak.upgrade() {
                let labels: Vec<SharedString> = registry
                    .borrow()
                    .labels()
                    .into_iter()
                    .map(Into::into)
                    .collect();
                main.set_plugins(ModelRc::new(VecModel::from(labels)));
            }
        });
    }
    {
        let manager_weak = plugin_manager.as_weak();
        ui.on_open_plugin_manager(move || {
            if let Some(manager) = manager_weak.upgrade() {
                let _ = manager.show();
            }
        });
    }

    {
        let market_weak = marketplace_window.as_weak();
        let manager_for_open = plugin_manager.as_weak();
        let manager_for_import = plugin_manager.as_weak();
        let ui_weak = ui.as_weak();
        let registry = plugins.clone();
        marketplace_window.on_open_plugin_manager(move || {
            if let Some(manager) = manager_for_open.upgrade() {
                let _ = manager.show();
            }
        });
        marketplace_window.on_import_plugin(move || {
            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                let result = PluginRegistry::install_from_folder(&folder);
                let refreshed = PluginRegistry::discover();
                let labels: Vec<SharedString> =
                    refreshed.labels().into_iter().map(Into::into).collect();
                let installed: Vec<SharedString> = refreshed
                    .installed
                    .iter()
                    .map(|p| {
                        format!(
                            "{}  ·  v{}  ·  {}",
                            p.name,
                            p.version,
                            if p.enabled { "Ativo" } else { "Desativado" }
                        )
                        .into()
                    })
                    .collect();
                let diagnostics: Vec<SharedString> = refreshed
                    .diagnostics
                    .iter()
                    .map(|d| {
                        format!(
                            "{} — {}",
                            if d.plugin_id.is_empty() {
                                "Pacote".to_string()
                            } else {
                                d.plugin_id.clone()
                            },
                            d.message
                        )
                        .into()
                    })
                    .collect();
                let status = match result {
                    Ok(path) => format!("Pacote instalado: {}", path.display()),
                    Err(error) => format!("Instalação não concluída: {error}"),
                };
                if let Some(market) = market_weak.upgrade() {
                    market.set_market_status(status.clone().into());
                }
                if let Some(manager) = manager_for_import.upgrade() {
                    manager.set_installed_plugins(ModelRc::new(VecModel::from(installed)));
                    manager.set_plugin_diagnostics(ModelRc::new(VecModel::from(diagnostics)));
                    manager.set_plugin_summary(
                        format!(
                            "{} extensões · {} ações disponíveis",
                            refreshed.plugin_count(),
                            refreshed.action_count()
                        )
                        .into(),
                    );
                    manager.set_plugin_status(status.clone().into());
                }
                *registry.borrow_mut() = refreshed;
                if let Some(main) = ui_weak.upgrade() {
                    main.set_plugins(ModelRc::new(VecModel::from(labels)));
                    main.set_status(status.into());
                }
            }
        });
    }
    {
        let market_weak = marketplace_window.as_weak();
        ui.on_open_marketplace(move || {
            if let Some(window) = market_weak.upgrade() {
                let _ = window.show();
            }
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_search_commands(move |query| {
            if let Some(window) = weak.upgrade() {
                window.set_command_results(ModelRc::new(VecModel::from(filtered_commands(
                    query.as_str(),
                ))));
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_search_layers(move |_query| {
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state.borrow());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_select_component(move |index| {
            if let Some(window) = weak.upgrade() {
                let state = state.borrow();
                if let Some(component) = state.project.components.get(index as usize) {
                    window.set_selected_component_index(index);
                    window.set_selected_component_name(component.name.clone().into());
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_update_component_name(move |name| {
            if let Some(window) = weak.upgrade() {
                let mut state = state.borrow_mut();
                let index = window.get_selected_component_index();
                let component_id = state
                    .project
                    .components
                    .get(index.max(0) as usize)
                    .filter(|_| index >= 0)
                    .map(|component| component.id);
                if let Some(id) = component_id {
                    if state.rename_component(id, name.as_str()) {
                        autosave(&mut state);
                        refresh_ui(&window, &state);
                        window.set_status("Componente renomeado".into());
                    }
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_insert_component(move |index| {
            let mut state = state.borrow_mut();
            let component_id = state
                .project
                .components
                .get(index as usize)
                .map(|component| component.id);
            if let Some(id) = component_id {
                if state.insert_component(id) {
                    autosave(&mut state);
                    if let Some(window) = weak.upgrade() {
                        refresh_ui(&window, &state);
                        window.set_status("Instância vinculada inserida".into());
                    }
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_delete_component(move |index| {
            let mut state = state.borrow_mut();
            let component_id = state
                .project
                .components
                .get(index as usize)
                .map(|component| component.id);
            if let Some(id) = component_id {
                if state.delete_component(id) {
                    autosave(&mut state);
                    if let Some(window) = weak.upgrade() {
                        window.set_selected_component_index(-1);
                        refresh_ui(&window, &state);
                        window.set_status(
                            "Componente removido; instâncias existentes foram preservadas".into(),
                        );
                    }
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let code_weak = code_window.as_weak();
        let manager_weak = plugin_manager.as_weak();
        let market_weak = marketplace_window.as_weak();
        ui.on_run_command(move |command| {
            let label = command.as_str();
            match label {
                "Adicionar título"
                | "Adicionar parágrafo"
                | "Adicionar botão"
                | "Adicionar seção"
                | "Adicionar link"
                | "Adicionar imagem"
                | "Adicionar lista"
                | "Adicionar container" => {
                    let kind = match label {
                        "Adicionar título" => ElementKind::Heading,
                        "Adicionar parágrafo" => ElementKind::Paragraph,
                        "Adicionar botão" => ElementKind::Button,
                        "Adicionar seção" => ElementKind::Section,
                        "Adicionar link" => ElementKind::Link,
                        "Adicionar imagem" => ElementKind::Image,
                        "Adicionar lista" => ElementKind::List,
                        _ => ElementKind::Container,
                    };
                    if label == "Adicionar imagem" {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Imagens", &["png", "jpg", "jpeg", "gif", "webp", "svg"])
                            .pick_file()
                        {
                            let mut state = state.borrow_mut();
                            let project_path = state.project_path.clone();
                            if let Ok(relative) =
                                state.project.import_asset(&path, project_path.as_deref())
                            {
                                let mut element = Element::new(ElementKind::Image);
                                element.asset_path = relative;
                                element.content = path
                                    .file_stem()
                                    .and_then(|s| s.to_str())
                                    .unwrap_or("Imagem")
                                    .to_string();
                                state.add_element(element);
                            }
                            autosave(&mut state);
                            if let Some(window) = weak.upgrade() {
                                refresh_ui(&window, &state);
                            }
                        }
                    } else {
                        let mut state = state.borrow_mut();
                        state.add_element(Element::new(kind));
                        autosave(&mut state);
                        if let Some(window) = weak.upgrade() {
                            refresh_ui(&window, &state);
                        }
                    }
                }
                "Inserir hero / destaque"
                | "Inserir grade de recursos"
                | "Inserir indicadores"
                | "Inserir depoimentos"
                | "Inserir planos e preços"
                | "Inserir perguntas frequentes"
                | "Inserir chamada para ação"
                | "Inserir contato"
                | "Inserir newsletter"
                | "Inserir rodapé" => {
                    let preset_id = match label {
                        "Inserir hero / destaque" => "hero",
                        "Inserir grade de recursos" => "features",
                        "Inserir indicadores" => "stats",
                        "Inserir depoimentos" => "testimonials",
                        "Inserir planos e preços" => "pricing",
                        "Inserir perguntas frequentes" => "faq",
                        "Inserir chamada para ação" => "cta",
                        "Inserir contato" => "contact",
                        "Inserir newsletter" => "newsletter",
                        _ => "footer",
                    };
                    if let Some(elements) = build_preset(preset_id) {
                        let mut state = state.borrow_mut();
                        state.add_elements(elements);
                        autosave(&mut state);
                        if let Some(window) = weak.upgrade() {
                            refresh_ui(&window, &state);
                        }
                    }
                }
                "Criar componente reutilizável da seleção" => {
                    let mut state = state.borrow_mut();
                    if state.create_component_from_selection() {
                        autosave(&mut state);
                        if let Some(window) = weak.upgrade() {
                            refresh_ui(&window, &state);
                            window.set_status("Componente reutilizável criado".into());
                        }
                    } else if let Some(window) = weak.upgrade() {
                        window.set_status("Selecione um ou mais elementos primeiro".into());
                    }
                }
                "Inserir último componente da biblioteca" => {
                    let mut state = state.borrow_mut();
                    if state.insert_last_component() {
                        autosave(&mut state);
                        if let Some(window) = weak.upgrade() {
                            refresh_ui(&window, &state);
                            window.set_status("Instância vinculada inserida".into());
                        }
                    } else if let Some(window) = weak.upgrade() {
                        window.set_status("A biblioteca ainda não tem componentes".into());
                    }
                }
                "Criar página" => {
                    let mut state = state.borrow_mut();
                    let next = state.project.pages.len() + 1;
                    state.add_page(&format!("Página {}", next));
                    autosave(&mut state);
                    if let Some(window) = weak.upgrade() {
                        refresh_ui(&window, &state);
                    }
                }
                "Salvar projeto" | "Salvar projeto como" => {
                    let mut state = state.borrow_mut();
                    let result = if label == "Salvar projeto como" || state.project_path.is_none() {
                        rfd::FileDialog::new()
                            .add_filter("Projeto OpenWeb", &["owe"])
                            .set_file_name("meu-site.owe")
                            .save_file()
                            .map(|path| state.save_as(path))
                    } else {
                        Some(state.save())
                    };
                    if let Some(window) = weak.upgrade() {
                        match result {
                            Some(Ok(())) => {
                                autosave(&mut state);
                                refresh_ui(&window, &state);
                                window.set_status("Projeto salvo pelo Command Menu".into());
                            }
                            Some(Err(error)) => {
                                window.set_status(format!("Falha ao salvar: {error}").into())
                            }
                            None => window.set_status("Salvamento cancelado".into()),
                        }
                    }
                }
                "Exportar site" => {
                    if let Some(folder) = rfd::FileDialog::new().set_directory(".").pick_folder() {
                        let state = state.borrow();
                        let root = state
                            .project_path
                            .as_deref()
                            .and_then(|p| p.parent())
                            .unwrap_or_else(|| Path::new("."));
                        let result = export::export_site(&state.project, folder, root);
                        if let Some(window) = weak.upgrade() {
                            window.set_status(match result {
                                Ok(()) => "Site exportado com sucesso".into(),
                                Err(error) => format!("Falha na exportação: {error}").into(),
                            });
                        }
                    }
                }
                "Desfazer"
                | "Refazer"
                | "Duplicar seleção"
                | "Excluir seleção"
                | "Mover camada para cima"
                | "Mover camada para baixo" => {
                    let mut state = state.borrow_mut();
                    match label {
                        "Desfazer" => {
                            state.undo();
                        }
                        "Refazer" => {
                            state.redo();
                        }
                        "Duplicar seleção" => state.duplicate_selected(),
                        "Excluir seleção" => state.delete_selected(),
                        "Mover camada para cima" => state.move_selected(-1),
                        _ => state.move_selected(1),
                    }
                    autosave(&mut state);
                    if let Some(window) = weak.upgrade() {
                        refresh_ui(&window, &state);
                    }
                }
                "Mostrar/recolher inspetor" => {
                    if let Some(window) = weak.upgrade() {
                        window.set_show_inspector(!window.get_show_inspector());
                    }
                }
                "Alternar tema" => {
                    let mut state = state.borrow_mut();
                    let current = theme::get(&state.project.theme);
                    state.project.theme = if current.dark {
                        "daylight".into()
                    } else {
                        "midnight".into()
                    };
                    state.dirty = true;
                    autosave(&mut state);
                    if let Some(window) = weak.upgrade() {
                        refresh_ui(&window, &state);
                    }
                }
                "Abrir Code Studio" => {
                    if let Some(window) = code_weak.upgrade() {
                        let _ = window.show();
                    }
                }
                "Abrir Marketplace" => {
                    if let Some(window) = market_weak.upgrade() {
                        let _ = window.show();
                    }
                }
                "Gerenciar plugins" => {
                    if let Some(window) = manager_weak.upgrade() {
                        let _ = window.show();
                    }
                }
                _ => {}
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_duplicate_layer(move |index| {
            let mut state = state.borrow_mut();
            let id = state
                .project
                .active_page()
                .and_then(|page| page.elements.get(index as usize))
                .map(|element| element.id);
            if let Some(id) = id {
                state.select(Some(id));
                state.duplicate_selected();
                autosave(&mut state);
            }
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_delete_layer(move |index| {
            let mut state = state.borrow_mut();
            let id = state
                .project
                .active_page()
                .and_then(|page| page.elements.get(index as usize))
                .map(|element| element.id);
            if let Some(id) = id {
                state.select(Some(id));
                state.delete_selected();
                autosave(&mut state);
            }
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_toggle_layer_collapse(move |index| {
            let mut state = state.borrow_mut();
            if state.toggle_container_collapsed(index as usize) {
                if let Some(window) = weak.upgrade() {
                    refresh_ui(&window, &state);
                }
            }
        });
    }

    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_toggle_layer_lock(move |index| {
            let mut state = state.borrow_mut();
            state.toggle_layer_lock(index as usize);
            autosave(&mut state);
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }

    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_toggle_layer_visibility(move |index| {
            let mut state = state.borrow_mut();
            if state.toggle_layer_visibility(index as usize) {
                autosave(&mut state);
            }
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }

    let dnd = ui.global::<EditorDnd>();
    dnd.on_string_to_transfer(|text| slint::DataTransfer::from(text));
    dnd.on_transfer_to_string(|data| {
        if let Ok(text) = data.plain_text() {
            text
        } else if let Ok(mut paths) = data.file_paths() {
            paths
                .next()
                .map(|p| p.to_string_lossy().to_string().into())
                .unwrap_or_default()
        } else {
            SharedString::default()
        }
    });
    dnd.on_can_drop(|data| data.has_plain_text() || data.has_file_paths());

    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_drop_tool(move |kind| {
            let mut state = state.borrow_mut();
            if PathBuf::from(kind.as_str()).is_file() {
                let source = PathBuf::from(kind.as_str());
                let project_path = state.project_path.clone();
                if let Ok(relative) = state.project.import_asset(&source, project_path.as_deref()) {
                    let mut element = Element::new(ElementKind::Image);
                    element.asset_path = relative;
                    element.content = source
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Imagem")
                        .to_string();
                    state.add_element(element);
                }
            } else {
                let kind = match kind.as_str() {
                    "heading" => Some(ElementKind::Heading),
                    "paragraph" => Some(ElementKind::Paragraph),
                    "button" => Some(ElementKind::Button),
                    "section" => Some(ElementKind::Section),
                    "link" => Some(ElementKind::Link),
                    "image" => Some(ElementKind::Image),
                    "divider" => Some(ElementKind::Divider),
                    "spacer" => Some(ElementKind::Spacer),
                    "list" => Some(ElementKind::List),
                    "container" => Some(ElementKind::Container),
                    _ => None,
                };
                if let Some(kind) = kind {
                    state.add_element(Element::new(kind));
                }
            }
            autosave(&mut state);
            if let Some(ui) = weak.upgrade() {
                refresh_ui(&ui, &state);
            }
        });
    }

    {
        let weak = ui.as_weak();
        let state = state.clone();
        let plugins = plugins.clone();
        ui.on_run_plugin(move |index| {
            let Some(command) = plugins.borrow().get(index as usize).cloned() else {
                return;
            };
            let mut state = state.borrow_mut();
            let kind = match command.kind.as_str() {
                "heading" => Some(ElementKind::Heading),
                "paragraph" => Some(ElementKind::Paragraph),
                "button" => Some(ElementKind::Button),
                "section" => Some(ElementKind::Section),
                "link" => Some(ElementKind::Link),
                "image" => Some(ElementKind::Image),
                "divider" => Some(ElementKind::Divider),
                "spacer" => Some(ElementKind::Spacer),
                "list" => Some(ElementKind::List),
                "container" => Some(ElementKind::Container),
                _ => None,
            };
            if let Some(kind) = kind {
                let mut element = Element::new(kind);
                if !command.name.is_empty() {
                    element.name = command.name;
                }
                if !command.content.is_empty() {
                    element.content = command.content;
                }
                if !command.href.is_empty() {
                    element.href = command.href;
                }
                state.add_element(element);
            }
            if !command.css.is_empty() {
                state.project.custom_css.push_str("\n");
                state.project.custom_css.push_str(&command.css);
                state.dirty = true;
            }
            if !command.js.is_empty() {
                state.project.custom_js.push_str("\n");
                state.project.custom_js.push_str(&command.js);
                state.dirty = true;
            }
            autosave(&mut state);
            if let Some(ui) = weak.upgrade() {
                refresh_ui(&ui, &state);
                ui.set_status(format!("Extensão executada: {}", command.label).into());
            }
        });
    }

    macro_rules! add_element_callback {
        ($callback:ident, $kind:expr) => {{
            let weak = ui.as_weak();
            let state = state.clone();
            ui.$callback(move || {
                let mut state = state.borrow_mut();
                state.add_element(Element::new($kind));
                autosave(&mut state);
                if let Some(ui) = weak.upgrade() {
                    refresh_ui(&ui, &state);
                }
            });
        }};
    }
    add_element_callback!(on_add_heading, ElementKind::Heading);
    add_element_callback!(on_add_paragraph, ElementKind::Paragraph);
    add_element_callback!(on_add_button, ElementKind::Button);
    add_element_callback!(on_add_section, ElementKind::Section);
    add_element_callback!(on_add_link, ElementKind::Link);
    add_element_callback!(on_add_divider, ElementKind::Divider);
    add_element_callback!(on_add_spacer, ElementKind::Spacer);
    add_element_callback!(on_add_list, ElementKind::List);
    add_element_callback!(on_add_container, ElementKind::Container);

    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_insert_asset(move |index| {
            let mut state = state.borrow_mut();
            if let Some(path) = state.project.assets.get(index as usize).cloned() {
                let mut element = Element::new(ElementKind::Image);
                element.asset_path = path.clone();
                element.content = PathBuf::from(&path)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Imagem")
                    .to_string();
                state.add_element(element);
                autosave(&mut state);
            }
            if let Some(ui) = weak.upgrade() {
                refresh_ui(&ui, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let background_timer = Rc::new(RefCell::new(slint::Timer::default()));
        ui.on_remove_background(move |model: SharedString, expand: SharedString, feather: SharedString| {
            let (source, selected_id, original_asset_path) = {
                let state = state.borrow();
                let selected = state.selected();
                let selected_id = selected.map(|element| element.id);
                let original_asset_path = selected.map(|element| if element.original_asset_path.is_empty() { element.asset_path.clone() } else { element.original_asset_path.clone() }).unwrap_or_default();
                let source = selected.and_then(|element| {
                    if element.kind != ElementKind::Image || element.asset_path.is_empty() {
                        None
                    } else {
                        let root = state.project_path.as_deref()
                            .and_then(Path::parent).unwrap_or_else(|| Path::new("."));
                        Some(root.join(&element.asset_path))
                    }
                });
                (source, selected_id, original_asset_path)
            };
            let source = source.or_else(|| rfd::FileDialog::new()
                .add_filter("Imagens", &["png", "jpg", "jpeg", "webp", "bmp", "tif", "tiff"])
                .pick_file());
            let Some(source) = source else { return; };

            let output = std::env::temp_dir().join(format!(
                "owe-cutout-{}-{}.png",
                std::process::id(),
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                    .map(|duration| duration.as_nanos()).unwrap_or(0)
            ));
            let mask_expand = expand.parse::<i32>().unwrap_or(0).clamp(-40, 40);
            let mask_feather = feather.parse::<i32>().unwrap_or(0).clamp(0, 20);
            let model_id = match model.as_str() {
                "Retrato • cabelo" => "birefnet-portrait",
                "Lite • rápido" => "birefnet-general-lite",
                _ => "birefnet-general",
            };

            if let Some(window) = weak.upgrade() {
                window.set_status("Remoção de fundo em andamento… você pode continuar editando.".into());
                window.set_background_removal_running(true);
            }

            // A inferência roda fora da thread da interface. O Timer consome o
            // resultado no thread do Slint, onde o estado do editor pode ser alterado.
            let result_slot = std::sync::Arc::new(std::sync::Mutex::new(None::<Result<(), String>>));
            let worker_result = result_slot.clone();
            let worker_source = source.clone();
            let original_source = source.clone();
            let original_asset_path = original_asset_path.clone();
            let worker_output = output.clone();
            let worker_model = model_id.to_string();
            std::thread::spawn(move || {
                let result = run_background_removal(&worker_source, &worker_output, &worker_model, true, mask_expand, mask_feather);
                if let Ok(mut slot) = worker_result.lock() {
                    *slot = Some(result);
                }
            });

            let weak_window = weak.clone();
            let editor_state = state.clone();
            let timer_handle = background_timer.clone();
            let result_output = output.clone();
            let target_element_id = selected_id;
            background_timer.borrow_mut().start(
                slint::TimerMode::Repeated,
                std::time::Duration::from_millis(150),
                move || {
                    let completed = result_slot.lock().ok().and_then(|mut slot| slot.take());
                    let Some(result) = completed else { return; };
                    timer_handle.borrow_mut().stop();
                    if let Some(window) = weak_window.upgrade() { window.set_background_removal_running(false); }

                    match result {
                        Ok(()) => {
                            let mut state = editor_state.borrow_mut();
                            let still_selected = target_element_id
                                .map(|id| state.selected().map(|element| element.id) == Some(id))
                                .unwrap_or(false);
                            if !still_selected {
                                if let Some(window) = weak_window.upgrade() {
                                    window.set_status("Fundo removido, mas a seleção mudou. Selecione a imagem original para aplicar o resultado.".into());
                                }
                            } else {
                                let project_path = state.project_path.clone();
                                let preserved_original = if original_asset_path.is_empty() {
                                    state.project.import_asset(&original_source, project_path.as_deref())
                                } else { Ok(original_asset_path.clone()) };
                                match preserved_original {
                                    Ok(original_relative) => match state.project.import_asset(&result_output, project_path.as_deref()) {
                                    Ok(relative) => {
                                        state.update_selected(|element| {
                                            if element.kind == ElementKind::Image {
                                                element.original_asset_path = original_relative;
                                                element.asset_path = relative;
                                            }
                                        });
                                        autosave(&mut state);
                                        if let Some(window) = weak_window.upgrade() {
                                            refresh_ui(&window, &state);
                                            window.set_status("Fundo removido! PNG transparente aplicado à imagem.".into());
                                        }
                                    }
                                    Err(error) => {
                                        if let Some(window) = weak_window.upgrade() {
                                            window.set_status(format!("Fundo removido, mas não foi possível importar o PNG: {error}").into());
                                        }
                                    }
                                },
                                    Err(error) => if let Some(window) = weak_window.upgrade() {
                                        window.set_status(format!("Não foi possível preservar a imagem original: {error}").into());
                                    }
                                }
                            }
                        }
                        Err(error) => {
                            if let Some(window) = weak_window.upgrade() {
                                refresh_ui(&window, &editor_state.borrow());
                                window.set_status(format!("Falha ao remover fundo: {error}").into());
                            }
                        }
                    }
                    let _ = fs::remove_file(&result_output);
                },
            );
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_restore_original_background(move || {
            let mut state = state.borrow_mut();
            let original = state
                .selected()
                .filter(|element| element.kind == ElementKind::Image)
                .map(|element| element.original_asset_path.clone())
                .filter(|path| !path.is_empty());
            if let Some(original) = original {
                state.update_selected(|element| {
                    if element.kind == ElementKind::Image {
                        element.asset_path = original;
                    }
                });
                autosave(&mut state);
                if let Some(window) = weak.upgrade() {
                    refresh_ui(&window, &state);
                    window.set_status(
                        "Imagem original restaurada. O recorte continua salvo nos assets.".into(),
                    );
                }
            }
        });
    }
    {
        type MaskPoint = (i32, i32, i32, i32, bool, bool);
        let strokes = Rc::new(RefCell::new(Vec::<Vec<MaskPoint>>::new()));
        let redo_strokes = Rc::new(RefCell::new(Vec::<Vec<MaskPoint>>::new()));
        let stroke_target = Rc::new(RefCell::new(None::<u64>));
        let stroke_state = state.clone();
        let target_for_points = stroke_target.clone();
        let stroke_buffer = strokes.clone();
        let redo_buffer = redo_strokes.clone();
        let weak = ui.as_weak();
        ui.on_mask_brush_point(move |x, y, brush_size, display_width, erase, start| {
            let selected_id = stroke_state.borrow().selected().map(|element| element.id);
            if start {
                *target_for_points.borrow_mut() = selected_id;
            }
            let point = (
                x.clamp(0, 10000),
                y.clamp(0, 10000),
                brush_size.clamp(1, 240),
                display_width.max(1),
                erase,
                start,
            );
            let mut history = stroke_buffer.borrow_mut();
            if start || history.is_empty() {
                history.push(Vec::new());
            }
            if let Some(active) = history.last_mut() {
                active.push(point);
            }
            redo_buffer.borrow_mut().clear();
            if let Some(window) = weak.upgrade() {
                window.set_mask_undo_count(history.len() as i32);
                window.set_mask_redo_count(0);
            }
        });
        let clear_buffer = strokes.clone();
        let clear_redo = redo_strokes.clone();
        let clear_target = stroke_target.clone();
        let weak = ui.as_weak();
        ui.on_clear_mask_brush(move || {
            clear_buffer.borrow_mut().clear();
            clear_redo.borrow_mut().clear();
            *clear_target.borrow_mut() = None;
            if let Some(window) = weak.upgrade() {
                window.set_mask_undo_count(0);
                window.set_mask_redo_count(0);
                window.set_status("Traços descartados.".into());
            }
        });
        let undo_buffer = strokes.clone();
        let undo_redo = redo_strokes.clone();
        let weak = ui.as_weak();
        ui.on_undo_mask_stroke(move || {
            if let Some(stroke) = undo_buffer.borrow_mut().pop() {
                undo_redo.borrow_mut().push(stroke);
            }
            let undo_count = undo_buffer.borrow().len() as i32;
            let redo_count = undo_redo.borrow().len() as i32;
            if let Some(window) = weak.upgrade() {
                window.set_mask_undo_count(undo_count);
                window.set_mask_redo_count(redo_count);
                window.set_status("Último traço desfeito.".into());
            }
        });
        let redo_buffer_strokes = strokes.clone();
        let redo_redo = redo_strokes.clone();
        let weak = ui.as_weak();
        ui.on_redo_mask_stroke(move || {
            if let Some(stroke) = redo_redo.borrow_mut().pop() {
                redo_buffer_strokes.borrow_mut().push(stroke);
            }
            let undo_count = redo_buffer_strokes.borrow().len() as i32;
            let redo_count = redo_redo.borrow().len() as i32;
            if let Some(window) = weak.upgrade() {
                window.set_mask_undo_count(undo_count);
                window.set_mask_redo_count(redo_count);
                window.set_status("Último traço refeito.".into());
            }
        });
        let weak = ui.as_weak();
        let state = state.clone();
        let apply_buffer = strokes.clone();
        let apply_redo_buffer = redo_strokes.clone();
        let apply_target = stroke_target.clone();
        let mask_timer = Rc::new(RefCell::new(slint::Timer::default()));
        ui.on_apply_mask_brush(move || {
            let (source, target_id) = {
                let state=state.borrow();
                let Some(element)=state.selected().filter(|element| element.kind==ElementKind::Image && !element.asset_path.is_empty()) else { return; };
                let root=state.project_path.as_deref().and_then(Path::parent).unwrap_or_else(||Path::new("."));
                (root.join(&element.asset_path), element.id)
            };
            if *apply_target.borrow() != Some(target_id) {
                if let Some(window)=weak.upgrade(){window.set_status("A seleção mudou. Descarte os traços ou volte à imagem em que começou a pintar.".into());}
                return;
            }
            let pending: Vec<MaskPoint>=apply_buffer.borrow().iter().flat_map(|stroke|stroke.iter().copied()).collect();
            if pending.is_empty() {
                if let Some(window)=weak.upgrade(){window.set_status("Faça traços no canvas antes de aplicar.".into());}
                return;
            }
            let output=std::env::temp_dir().join(format!("owe-mask-{}-{}.png",std::process::id(),
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d|d.as_nanos()).unwrap_or(0)));
            if let Some(window)=weak.upgrade(){
                window.set_background_removal_running(true);
                window.set_status("Aplicando pincel à máscara…".into());
            }
            let result_slot=std::sync::Arc::new(std::sync::Mutex::new(None::<Result<(),String>>));
            let worker_slot=result_slot.clone();
            let worker_source=source.clone();
            let worker_output=output.clone();
            std::thread::spawn(move || {
                let result=apply_mask_strokes(&worker_source,&worker_output,&pending);
                if let Ok(mut slot)=worker_slot.lock(){*slot=Some(result);}
            });
            let weak_window=weak.clone();
            let editor_state=state.clone();
            let timer=mask_timer.clone();
            let stroke_buffer=apply_buffer.clone();
            let redo_stroke_buffer=apply_redo_buffer.clone();
            let applied_target=apply_target.clone();
            mask_timer.borrow_mut().start(slint::TimerMode::Repeated,std::time::Duration::from_millis(150),move || {
                let completed=result_slot.lock().ok().and_then(|mut slot|slot.take());
                let Some(result)=completed else{return;};
                timer.borrow_mut().stop();
                if let Some(window)=weak_window.upgrade(){window.set_background_removal_running(false);}
                match result {
                    Ok(())=>{
                        let mut state=editor_state.borrow_mut();
                        let still_selected=state.selected().map(|element|element.id)==Some(target_id);
                        if still_selected {
                            let project_path=state.project_path.clone();
                            match state.project.import_asset(&output,project_path.as_deref()) {
                                Ok(relative)=>{
                                    state.update_selected(|element|if element.kind==ElementKind::Image{element.asset_path=relative;});
                                    autosave(&mut state);
                                    stroke_buffer.borrow_mut().clear();
                                    redo_stroke_buffer.borrow_mut().clear();
                                    *applied_target.borrow_mut() = None;
                                    if let Some(window)=weak_window.upgrade(){
                                        window.set_mask_undo_count(0);
                                        window.set_mask_redo_count(0);
                                        window.set_mask_brush_enabled(false);
                                        refresh_ui(&window,&state);
                                        window.set_status("Máscara atualizada. A imagem original continua preservada.".into());
                                    }
                                }
                                Err(error)=>if let Some(window)=weak_window.upgrade(){window.set_status(format!("Falha ao importar máscara: {error}").into());}
                            }
                        } else if let Some(window)=weak_window.upgrade(){window.set_status("Máscara processada, mas a seleção mudou; resultado não aplicado.".into());}
                    }
                    Err(error)=>if let Some(window)=weak_window.upgrade(){window.set_status(format!("Falha ao aplicar pincel: {error}").into());}
                }
                let _=fs::remove_file(&output);
            });
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_add_image(move || {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Imagens", &["png", "jpg", "jpeg", "gif", "webp", "svg"])
                .pick_file()
            {
                let mut state = state.borrow_mut();
                let project_path = state.project_path.clone();
                match state.project.import_asset(&path, project_path.as_deref()) {
                    Ok(relative) => {
                        let mut element = Element::new(ElementKind::Image);
                        element.asset_path = relative;
                        element.content = path
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("Imagem")
                            .to_string();
                        state.add_element(element);
                        autosave(&mut state);
                    }
                    Err(error) => eprintln!("Importação de imagem: {error}"),
                }
                if let Some(ui) = weak.upgrade() {
                    refresh_ui(&ui, &state);
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_select_element(move |index| {
            let mut state = state.borrow_mut();
            let id = state
                .project
                .active_page()
                .and_then(|p| p.elements.get(index as usize))
                .map(|e| e.id);
            state.select(id);
            if let Some(ui) = weak.upgrade() {
                refresh_ui(&ui, &state);
            }
        });
    }

    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_toggle_selection(move |index| {
            let mut state = state.borrow_mut();
            let id = state
                .project
                .active_page()
                .and_then(|page| page.elements.get(index as usize))
                .map(|element| element.id);
            if let Some(id) = id {
                state.toggle_selection(id);
            }
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_drop_layer(move |payload, target_index| {
            let mut state = state.borrow_mut();
            let source_id = payload
                .as_str()
                .strip_prefix("layer:")
                .and_then(|value| value.parse::<u64>().ok());
            let source_index = source_id.and_then(|id| {
                state
                    .project
                    .active_page()
                    .and_then(|page| page.elements.iter().position(|element| element.id == id))
            });
            let mut changed = false;
            if let (Some(source_id), Some(source_index)) = (source_id, source_index) {
                let target_is_container = state
                    .project
                    .active_page()
                    .and_then(|page| page.elements.get(target_index as usize))
                    .is_some_and(|element| element.kind == crate::project::ElementKind::Container);
                if target_is_container {
                    state.select(Some(source_id));
                    changed = state.move_selected_into_container(target_index as usize);
                } else {
                    changed = state.reorder_layer(source_index, target_index as usize);
                }
            }
            if changed {
                autosave(&mut state);
            }
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_select_range_element(move |index| {
            let mut state = state.borrow_mut();
            let id = state
                .project
                .active_page()
                .and_then(|page| page.elements.get(index as usize))
                .map(|element| element.id);
            if let Some(id) = id {
                state.select_range(id);
            }
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_move_selected_into_container(move |index| {
            let mut state = state.borrow_mut();
            if state.move_selected_into_container(index as usize) {
                autosave(&mut state);
            }
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_move_selected_out_of_container(move || {
            let mut state = state.borrow_mut();
            if state.move_selected_out_of_container() {
                autosave(&mut state);
            }
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_select_all_elements(move || {
            let mut state = state.borrow_mut();
            state.select_all();
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_clear_selection(move || {
            let mut state = state.borrow_mut();
            state.clear_selection();
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_move_selection(move |dx, dy| {
            let mut state = state.borrow_mut();
            state.move_selection(dx, dy);
            autosave(&mut state);
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_align_selection(move |mode| {
            let mut state = state.borrow_mut();
            state.align_selection(mode.as_str());
            autosave(&mut state);
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_delete_selection(move || {
            let mut state = state.borrow_mut();
            state.delete_selection();
            autosave(&mut state);
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_duplicate_selection(move || {
            let mut state = state.borrow_mut();
            state.duplicate_selection();
            autosave(&mut state);
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_move_layer(move |index, delta| {
            let mut state = state.borrow_mut();
            let id = state
                .project
                .active_page()
                .and_then(|p| p.elements.get(index as usize))
                .map(|e| e.id);
            if let Some(id) = id {
                state.select(Some(id));
                state.move_selected(delta as isize);
                autosave(&mut state);
            }
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_apply_selected_appearance(move || {
            let mut state = state.borrow_mut();
            if state.apply_selected_appearance_to_selection() {
                autosave(&mut state);
            }
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_set_snap_enabled(move |enabled| {
            let mut state = state.borrow_mut();
            state.set_snap_enabled(enabled);
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_set_snap_grid_size(move |size| {
            let mut state = state.borrow_mut();
            state.set_snap_grid_size(size);
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_resize_selected(move |dx, dy, w, h| {
            let mut state = state.borrow_mut();
            state.resize_selected_drag(dx, dy, w, h);
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_move_canvas_selection(move |dx, dy| {
            let mut state = state.borrow_mut();
            if state.selected_elements.is_empty() {
                return;
            }
            state.move_selection_drag(dx, dy);
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_finish_drag(move || {
            let mut state = state.borrow_mut();
            state.finish_transform();
            autosave(&mut state);
            if let Some(ui) = weak.upgrade() {
                refresh_ui(&ui, &state);
            }
        });
    }
    macro_rules! update_selected {
        ($callback:ident, $body:expr) => {{
            let weak = ui.as_weak();
            let state = state.clone();
            ui.$callback(move |value| {
                let mut state = state.borrow_mut();
                state.update_selected(|e| ($body)(e, &value));
                autosave(&mut state);
                if let Some(ui) = weak.upgrade() {
                    refresh_ui(&ui, &state);
                }
            });
        }};
    }
    update_selected!(
        on_update_selected_name,
        |e: &mut Element, v: &SharedString| e.name = v.to_string()
    );
    update_selected!(
        on_update_selected_text,
        |e: &mut Element, v: &SharedString| e.content = v.to_string()
    );
    update_selected!(
        on_update_selected_href,
        |e: &mut Element, v: &SharedString| e.href = v.to_string()
    );
    update_selected!(
        on_update_selected_color,
        |e: &mut Element, v: &SharedString| e.style.color = v.to_string()
    );
    update_selected!(
        on_update_selected_background,
        |e: &mut Element, v: &SharedString| e.style.background = v.to_string()
    );
    update_selected!(on_update_selected_font_size, |e: &mut Element, v: &i32| e
        .style
        .font_size =
        (*v).clamp(8, 120) as u16);
    update_selected!(
        on_update_selected_font_family,
        |e: &mut Element, v: &SharedString| e.style.font_family = v.to_string()
    );
    update_selected!(
        on_update_selected_align,
        |e: &mut Element, v: &SharedString| {
            e.style.text_align = match v.as_str() {
                "center" | "right" | "justify" => v.to_string(),
                _ => "left".into(),
            };
        }
    );
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_toggle_selected_bold(move || {
            let mut state = state.borrow_mut();
            state.update_selected(|e| {
                e.style.font_weight = if e.style.font_weight >= 600 { 400 } else { 700 }
            });
            autosave(&mut state);
            if let Some(ui) = weak.upgrade() {
                refresh_ui(&ui, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_toggle_selected_italic(move || {
            let mut state = state.borrow_mut();
            state.update_selected(|e| e.style.font_italic = !e.style.font_italic);
            autosave(&mut state);
            if let Some(ui) = weak.upgrade() {
                refresh_ui(&ui, &state);
            }
        });
    }
    update_selected!(on_update_selected_margin, |e: &mut Element, v: &i32| e
        .style
        .margin =
        (*v).clamp(0, 200) as u16);
    update_selected!(on_update_selected_padding, |e: &mut Element, v: &i32| e
        .style
        .padding =
        (*v).clamp(0, 200) as u16);
    update_selected!(on_update_selected_radius, |e: &mut Element, v: &i32| e
        .style
        .border_radius =
        (*v).clamp(0, 100) as u16);
    update_selected!(
        on_update_selected_filter,
        |e: &mut Element, v: &SharedString| e.style.filter_css = v.to_string()
    );
    update_selected!(
        on_update_selected_blend_mode,
        |e: &mut Element, v: &SharedString| e.style.blend_mode = v.to_string()
    );
    update_selected!(
        on_update_selected_box_shadow,
        |e: &mut Element, v: &SharedString| e.style.box_shadow = v.to_string()
    );
    update_selected!(
        on_update_selected_text_shadow,
        |e: &mut Element, v: &SharedString| e.style.text_shadow = v.to_string()
    );
    update_selected!(
        on_update_selected_width,
        |e: &mut Element, v: &SharedString| e.style.width = v.to_string()
    );
    update_selected!(
        on_update_selected_height,
        |e: &mut Element, v: &SharedString| e.style.height = v.to_string()
    );
    update_selected!(on_update_selected_x, |e: &mut Element, v: &i32| e
        .style
        .position_x =
        (*v).clamp(-4000, 4000));
    update_selected!(on_update_selected_y, |e: &mut Element, v: &i32| e
        .style
        .position_y =
        (*v).clamp(-4000, 4000));
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_wrap_selection_in_container(move || {
            let mut state = state.borrow_mut();
            if state.wrap_selection_in_container() {
                autosave(&mut state);
            }
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
                window.set_status("Seleção agrupada em um container".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_ungroup_selected_container(move || {
            let mut state = state.borrow_mut();
            let changed = state.ungroup_selected_container();
            if changed {
                autosave(&mut state);
            }
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
                window.set_status(if changed {
                    "Container desagrupado".into()
                } else {
                    "Selecione um container com elementos".into()
                });
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_set_container_layout(move |mode| {
            let mut state = state.borrow_mut();
            state.set_selected_container_layout(mode.as_str());
            autosave(&mut state);
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_set_container_direction(move |direction| {
            let mut state = state.borrow_mut();
            state.set_selected_container_direction(direction.as_str());
            autosave(&mut state);
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_set_container_gap(move |gap| {
            let mut state = state.borrow_mut();
            state.set_selected_container_gap(gap.clamp(0, 200) as u16);
            autosave(&mut state);
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_set_container_columns(move |columns| {
            let mut state = state.borrow_mut();
            state.set_selected_container_columns(columns.clamp(1, 12) as u8);
            autosave(&mut state);
            if let Some(window) = weak.upgrade() {
                refresh_ui(&window, &state);
            }
        });
    }

    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_toggle_element_visibility(move || {
            let mut state = state.borrow_mut();
            state.update_selected(|e| e.visible = !e.visible);
            autosave(&mut state);
            if let Some(ui) = weak.upgrade() {
                refresh_ui(&ui, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_update_custom_css(move |value| {
            let mut state = state.borrow_mut();
            state.project.custom_css = value.to_string();
            state.dirty = true;
            autosave(&mut state);
            if let Some(ui) = weak.upgrade() {
                ui.set_status("CSS personalizado atualizado".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_update_custom_js(move |value| {
            let mut state = state.borrow_mut();
            state.project.custom_js = value.to_string();
            state.dirty = true;
            autosave(&mut state);
            if let Some(ui) = weak.upgrade() {
                ui.set_status("JavaScript personalizado atualizado".into());
            }
        });
    }

    macro_rules! state_action {
        ($callback:ident, $action:expr) => {{
            let weak = ui.as_weak();
            let state = state.clone();
            ui.$callback(move || {
                let mut state = state.borrow_mut();
                ($action)(&mut state);
                autosave(&mut state);
                if let Some(ui) = weak.upgrade() {
                    refresh_ui(&ui, &state);
                }
            });
        }};
    }
    state_action!(on_delete_selected, |s: &mut EditorState| s
        .delete_selected());
    state_action!(on_duplicate_selected, |s: &mut EditorState| s
        .duplicate_selected());
    state_action!(on_move_up, |s: &mut EditorState| s.move_selected(-1));
    state_action!(on_move_down, |s: &mut EditorState| s.move_selected(1));
    state_action!(on_undo, |s: &mut EditorState| {
        s.undo();
    });
    state_action!(on_redo, |s: &mut EditorState| {
        s.redo();
    });

    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_add_page(move || {
            let mut state = state.borrow_mut();
            let next = state.project.pages.len() + 1;
            state.add_page(&format!("Página {}", next));
            autosave(&mut state);
            if let Some(ui) = weak.upgrade() {
                refresh_ui(&ui, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_duplicate_page(move || {
            let mut state = state.borrow_mut();
            if state.duplicate_active_page() {
                autosave(&mut state);
            }
            if let Some(ui) = weak.upgrade() {
                refresh_ui(&ui, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_delete_page(move || {
            let mut state = state.borrow_mut();
            if state.project.pages.len() > 1 {
                state.remove_active_page();
                autosave(&mut state);
            }
            if let Some(ui) = weak.upgrade() {
                refresh_ui(&ui, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_update_page_name(move |value| {
            let mut state = state.borrow_mut();
            state.rename_active_page(value.as_str());
            autosave(&mut state);
            if let Some(ui) = weak.upgrade() {
                refresh_ui(&ui, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_select_page(move |index| {
            let mut state = state.borrow_mut();
            state.select_page(index as usize);
            if let Some(ui) = weak.upgrade() {
                refresh_ui(&ui, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_toggle_theme(move || {
            let mut state = state.borrow_mut();
            let current = theme::get(&state.project.theme);
            state.project.theme = if current.dark {
                "daylight".into()
            } else {
                "midnight".into()
            };
            state.dirty = true;
            autosave(&mut state);
            if let Some(ui) = weak.upgrade() {
                refresh_ui(&ui, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_select_theme(move |id| {
            let mut state = state.borrow_mut();
            let id = id.to_string();
            if theme::THEMES.iter().any(|entry| entry.id == id.as_str()) {
                state.project.theme = id;
                state.dirty = true;
                autosave(&mut state);
            }
            if let Some(ui) = weak.upgrade() {
                refresh_ui(&ui, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_toggle_animations(move || {
            let mut state = state.borrow_mut();
            state.project.animations_enabled = !state.project.animations_enabled;
            state.dirty = true;
            autosave(&mut state);
            if let Some(ui) = weak.upgrade() {
                refresh_ui(&ui, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_save_project(move || {
            let mut state = state.borrow_mut();
            let result = if state.project_path.is_some() {
                state.save()
            } else if let Some(path) = rfd::FileDialog::new()
                .add_filter("Projeto OpenWeb", &["owe"])
                .set_file_name("meu-site.owe")
                .save_file()
            {
                state.save_as(path)
            } else {
                return;
            };
            if result.is_ok() {
                autosave(&mut state);
            }
            let message = match result {
                Ok(()) => "Projeto salvo com sucesso".to_string(),
                Err(e) => format!("Erro ao salvar: {e}"),
            };
            if let Some(ui) = weak.upgrade() {
                refresh_ui(&ui, &state);
                ui.set_status(message.into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_save_project_as(move || {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Projeto OpenWeb", &["owe"])
                .set_file_name("meu-site.owe")
                .save_file()
            {
                let mut state = state.borrow_mut();
                let result = state.save_as(path);
                if result.is_ok() {
                    autosave(&mut state);
                }
                if let Some(ui) = weak.upgrade() {
                    refresh_ui(&ui, &state);
                    ui.set_status(match result {
                        Ok(()) => "Projeto salvo em novo local".into(),
                        Err(e) => format!("Erro: {e}").into(),
                    });
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_open_project(move || {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Projeto OpenWeb", &["owe", "json"])
                .pick_file()
            {
                let mut state = state.borrow_mut();
                let result = state.open(path);
                if result.is_ok() {
                    autosave(&mut state);
                }
                if let Some(ui) = weak.upgrade() {
                    refresh_ui(&ui, &state);
                    if let Err(e) = result {
                        ui.set_status(format!("Não foi possível abrir: {e}").into());
                    }
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_new_project(move || {
            let mut state = state.borrow_mut();
            state.project = Project::default();
            state.project_path = None;
            state.selected_element = None;
            state.undo.clear();
            state.redo.clear();
            state.dirty = false;
            autosave(&mut state);
            if let Some(ui) = weak.upgrade() {
                refresh_ui(&ui, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_update_project_name(move |value| {
            let mut state = state.borrow_mut();
            state.project.name = value.to_string();
            state.dirty = true;
            autosave(&mut state);
            if let Some(ui) = weak.upgrade() {
                ui.set_status("Nome do projeto atualizado".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_export_site(move || {
            if let Some(path) = rfd::FileDialog::new().set_directory(".").pick_folder() {
                let state = state.borrow();
                let root = state
                    .project_path
                    .as_deref()
                    .and_then(|p| p.parent())
                    .unwrap_or_else(|| std::path::Path::new("."));
                let result = export::export_site(&state.project, path, root);
                if let Some(ui) = weak.upgrade() {
                    ui.set_status(match result {
                        Ok(()) => "Site exportado com HTML, CSS e JavaScript".into(),
                        Err(e) => format!("Erro na exportação: {e}").into(),
                    });
                }
            }
        });
    }
    refresh_ui(&ui, &state.borrow());
    if recovered {
        ui.set_status("Projeto recuperado do salvamento automático".into());
    }
    ui.run()
}
