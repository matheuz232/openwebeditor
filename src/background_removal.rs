use std::{fs, path::Path, process::Command};

const WORKER: &str = include_str!("../tools/remove_background.py");

/// Runs the local BiRefNet worker. Model weights are downloaded by rembg on
/// first use and cached outside the project.
pub fn run(input: &Path, output: &Path, model: &str, refine_edges: bool, mask_expand: i32, mask_feather: i32) -> Result<(), String> {
    if !input.is_file() {
        return Err("A imagem selecionada não existe mais.".into());
    }
    if !matches!(model, "birefnet-general" | "birefnet-portrait" | "birefnet-general-lite") {
        return Err("Modelo de remoção de fundo desconhecido.".into());
    }

    let script = std::env::temp_dir().join(format!(
        "openwebeditor-remove-background-{}.py",
        std::process::id()
    ));
    fs::write(&script, WORKER)
        .map_err(|error| format!("Não foi possível preparar o mecanismo de IA: {error}"))?;

    #[cfg(windows)]
    let interpreters: &[(&str, bool)] = &[("py", true), ("python", false)];
    #[cfg(not(windows))]
    let interpreters: &[(&str, bool)] = &[("python3", false), ("python", false)];

    let mut last_error = None;
    for (program, launcher_flag) in interpreters {
        let mut command = Command::new(program);
        if *launcher_flag {
            command.arg("-3");
        }
        command.arg(&script).arg(input).arg(output).arg("--model").arg(model);
        if refine_edges {
            command.arg("--refine-edges");
        }
        command.arg("--mask-expand").arg(mask_expand.clamp(-40, 40).to_string());
        command.arg("--mask-feather").arg(mask_feather.clamp(0, 20).to_string());

        match command.output() {
            Ok(result) if result.status.success() && output.is_file() => {
                let _ = fs::remove_file(&script);
                return Ok(());
            }
            Ok(result) => {
                let stderr = String::from_utf8_lossy(&result.stderr).trim().to_string();
                let stdout = String::from_utf8_lossy(&result.stdout).trim().to_string();
                let detail = if !stderr.is_empty() { stderr } else { stdout };
                let _ = fs::remove_file(&script);
                return Err(if detail.is_empty() {
                    "O mecanismo de remoção de fundo terminou sem gerar uma imagem.".into()
                } else {
                    detail
                });
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                last_error = Some(error);
            }
            Err(error) => {
                let _ = fs::remove_file(&script);
                return Err(format!("Não foi possível iniciar o Python: {error}"));
            }
        }
    }
    let _ = fs::remove_file(&script);
    Err(format!(
        "Python 3 não encontrado. Instale Python 3.10 ou superior. {}",
        last_error.map(|error| error.to_string()).unwrap_or_default()
    ))
}


/// Applies normalized brush strokes to an existing transparent PNG without
/// rerunning the segmentation model. Each tuple is (x, y, radius, erase).
pub fn apply_mask_strokes(input: &Path, output: &Path, strokes: &[(i32, i32, i32, i32, bool, bool)]) -> Result<(), String> {
    if !input.is_file() { return Err("A imagem recortada não foi encontrada.".into()); }
    if strokes.is_empty() { return Err("Faça pelo menos um traço antes de aplicar.".into()); }
    let script = std::env::temp_dir().join(format!("openwebeditor-mask-{}.py", std::process::id()));
    let stroke_file = std::env::temp_dir().join(format!("openwebeditor-strokes-{}.json", std::process::id()));
    fs::write(&script, WORKER).map_err(|error| format!("Não foi possível preparar o editor de máscara: {error}"))?;
    let payload: Vec<serde_json::Value> = strokes.iter().map(|(x,y,brush_size,display_width,erase,start)| serde_json::json!({
        "x": x.clamp(0, 10000), "y": y.clamp(0, 10000),
        "brush_size": brush_size.clamp(1, 240), "display_width": display_width.max(1), "erase": erase, "start": start
    })).collect();
    fs::write(&stroke_file, serde_json::to_vec(&payload).map_err(|error| error.to_string())?)
        .map_err(|error| format!("Não foi possível salvar os traços: {error}"))?;

    #[cfg(windows)]
    let interpreters: &[(&str, bool)] = &[("py", true), ("python", false)];
    #[cfg(not(windows))]
    let interpreters: &[(&str, bool)] = &[("python3", false), ("python", false)];

    let mut last_error = None;
    for (program, launcher_flag) in interpreters {
        let mut command = Command::new(program);
        if *launcher_flag { command.arg("-3"); }
        command.arg(&script).arg(input).arg(output).arg("--mask-strokes").arg(&stroke_file);
        match command.output() {
            Ok(result) if result.status.success() && output.is_file() => {
                let _ = fs::remove_file(&script); let _ = fs::remove_file(&stroke_file);
                return Ok(());
            }
            Ok(result) => {
                let stderr = String::from_utf8_lossy(&result.stderr).trim().to_string();
                let _ = fs::remove_file(&script); let _ = fs::remove_file(&stroke_file);
                return Err(if stderr.is_empty() { "Não foi possível aplicar os traços à máscara.".into() } else { stderr });
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => last_error = Some(error),
            Err(error) => {
                let _ = fs::remove_file(&script); let _ = fs::remove_file(&stroke_file);
                return Err(format!("Não foi possível iniciar o Python: {error}"));
            }
        }
    }
    let _ = fs::remove_file(&script); let _ = fs::remove_file(&stroke_file);
    Err(format!("Python 3 não encontrado. {}", last_error.map(|e| e.to_string()).unwrap_or_default()))
}
