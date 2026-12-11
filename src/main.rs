mod export;
mod project;

use project::{Element, ElementKind, Project};
use slint::{Model, ModelRc, SharedString, VecModel};
use std::{cell::RefCell, rc::Rc};

slint::include_modules!();

fn refresh_elements(ui: &MainWindow, project: &Project) {
    let labels: Vec<SharedString> = project
        .elements
        .iter()
        .map(|element| element.label().into())
        .collect();
    ui.set_elements(ModelRc::new(VecModel::from(labels)));
    ui.set_status(format!("{} elemento(s) no projeto", project.elements.len()).into());
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    let project = Rc::new(RefCell::new(Project::default()));

    {
        let ui_weak = ui.as_weak();
        let project = project.clone();
        ui.on_add_heading(move || {
            project.borrow_mut().elements.push(Element::new(
                ElementKind::Heading,
                "Meu título",
                "Crie algo incrível",
            ));
            if let Some(ui) = ui_weak.upgrade() {
                refresh_elements(&ui, &project.borrow());
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let project = project.clone();
        ui.on_add_paragraph(move || {
            project.borrow_mut().elements.push(Element::new(
                ElementKind::Paragraph,
                "Meu parágrafo",
                "Clique para editar este texto.",
            ));
            if let Some(ui) = ui_weak.upgrade() {
                refresh_elements(&ui, &project.borrow());
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let project = project.clone();
        ui.on_add_button(move || {
            project.borrow_mut().elements.push(Element::new(
                ElementKind::Button,
                "Botão",
                "Saiba mais",
            ));
            if let Some(ui) = ui_weak.upgrade() {
                refresh_elements(&ui, &project.borrow());
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let project = project.clone();
        ui.on_add_section(move || {
            project.borrow_mut().elements.push(Element::new(
                ElementKind::Section,
                "Seção",
                "Nova seção",
            ));
            if let Some(ui) = ui_weak.upgrade() {
                refresh_elements(&ui, &project.borrow());
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let project = project.clone();
        ui.on_save_project(move || {
            let result = project.borrow().save("openwebeditor-project.json");
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_status(match result {
                    Ok(()) => "Projeto salvo em openwebeditor-project.json".into(),
                    Err(error) => format!("Erro ao salvar: {error}").into(),
                });
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let project = project.clone();
        ui.on_export_site(move || {
            let result = export::export_site(&project.borrow(), "site-export");
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_status(match result {
                    Ok(()) => "Site exportado para a pasta site-export".into(),
                    Err(error) => format!("Erro na exportação: {error}").into(),
                });
            }
        });
    }

    refresh_elements(&ui, &project.borrow());
    ui.run()
}
