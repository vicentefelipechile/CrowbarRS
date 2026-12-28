use std::path::Path;

fn extract_paths(ev: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = ev.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let rest = &ev[i..];
        let prefix = if rest.starts_with("src/") {
            Some("src/")
        } else if rest.starts_with("tests/") {
            Some("tests/")
        } else {
            None
        };
        if let Some(p) = prefix {
            let mut j = i + p.len();
            while j < bytes.len() {
                let c = bytes[j] as char;
                if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/') {
                    j += 1;
                } else {
                    break;
                }
            }
            let tok = &ev[i..j];
            if tok.ends_with(".rs") && !tok.contains('*') {
                out.push(tok.to_string());
            }
            i = j.max(i + 1);
        } else {
            i += rest.chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        }
    }
    out
}

#[test]
fn audit_matrix_has_505_classes_with_valid_evidence() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let matrix_path = root.join("AUDIT.md");
    let text = std::fs::read_to_string(&matrix_path).expect("AUDIT.md missing");
    assert!(
        text.contains("Validacion: OK (505/505"),
        "AUDIT.md not validated:\n{}",
        text.lines().take(25).collect::<Vec<_>>().join("\n")
    );
    assert!(!text.contains("| pendiente |"), "pending classes in AUDIT.md");

    let allowed = [
        "implementada+testeada",
        "implementada",
        "UI-egui",
        "UI-WinForms",
        "datos/constantes",
        "bloqueada-externa",
    ];
    let mut rows = 0usize;
    let mut tested = 0usize;
    let mut ui_justified = 0usize;
    let mut blocked = 0usize;
    for line in text.lines() {
        if !line.starts_with("| `") {
            continue;
        }
        let parts: Vec<&str> = line.split('|').map(|s| s.trim()).collect();
        if parts.len() < 5 {
            continue;
        }
        let stem = parts[1].trim_matches('`');
        let status = parts[2];
        let evidence = parts[3];
        assert!(
            allowed.contains(&status),
            "{}: unexpected status {:?}",
            stem,
            status
        );
        assert!(!evidence.is_empty(), "{}: empty evidence", stem);
        let paths = extract_paths(evidence);
        match status {
            "implementada+testeada" => {
                let has_src = paths
                    .iter()
                    .any(|p| p.starts_with("src/") && root.join(p).is_file());
                let has_test = paths
                    .iter()
                    .any(|p| p.starts_with("tests/") && root.join(p).is_file());
                assert!(has_src, "{}: no existing src/*.rs in {:?}", stem, evidence);
                assert!(has_test, "{}: no existing tests/*.rs in {:?}", stem, evidence);
                tested += 1;
            }
            "implementada" => {
                assert!(
                    paths
                        .iter()
                        .any(|p| p.starts_with("src/") && root.join(p).is_file()),
                    "{}: no existing src/*.rs in {:?}",
                    stem,
                    evidence
                );
            }
            "UI-egui" | "UI-WinForms" | "datos/constantes" => {
                let low = evidence.to_lowercase();
                // Non-functional / UI-only classes need an explicit justification.
                let justified = !paths.is_empty()
                    || evidence.len() >= 15
                    || evidence.contains("justificacion");
                assert!(justified, "{}: weak justification {:?}", stem, evidence);
                match status {
                    "UI-egui" => assert!(
                        evidence.contains("gui.rs") || evidence.contains("justificacion"),
                        "{}: UI-egui without gui.rs/justification: {:?}",
                        stem,
                        evidence
                    ),
                    "UI-WinForms" => assert!(
                        low.contains("winforms puro") || low.contains("sin logica"),
                        "{}: UI-WinForms without explicit WinForms-only justification: {:?}",
                        stem,
                        evidence
                    ),
                    "datos/constantes" => assert!(
                        low.contains("solo campos")
                            || low.contains("constantes")
                            || low.contains("dto")
                            || low.contains("contenedor puro")
                            || low.contains("sin logica")
                            || low.contains("justificacion"),
                        "{}: data class without explicit container/constant justification: {:?}",
                        stem,
                        evidence
                    ),
                    _ => {}
                }
                ui_justified += 1;
            }
            "bloqueada-externa" => {
                blocked += 1;
            }
            _ => {}
        }
        rows += 1;
    }
    assert_eq!(rows, 505, "expected 505 class rows");
    assert_eq!(tested, 423, "implementada+testeada count changed");
    assert_eq!(ui_justified, 70, "UI/data classification count changed");
    assert_eq!(blocked, 12, "blocked count changed");
    assert!(text.contains("Contenedores verificados: 45 clases"));
    assert!(text.contains("WinForms puros justificados: 23 clases"));
    // Explicit no-logic justification for pure transform containers.
    assert!(text.contains("`SourceBoneTransform06`"));
    assert!(text.contains("sin metodos (solo campos)"));
    // Explicit sections documenting pure WinForms and data classes.
    assert!(text.contains("## Clases puramente WinForms"));
    assert!(text.contains("## Clases de datos/constantes sin lógica de dominio propia"));
}
