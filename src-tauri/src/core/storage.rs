use super::models::{AppState, EventInput};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Default)]
pub struct InboxBatch {
    pub events: Vec<(EventInput, String)>,
    pub rejected: Vec<(String, String)>,
}

pub fn app_root() -> PathBuf {
    #[cfg(target_os = "windows")]
    if let Some(base) = std::env::var_os("APPDATA") {
        return PathBuf::from(base)
            .join("eu.mcprojectlab.guardiano")
            .join("guardiano-eu");
    }

    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("eu.mcprojectlab.guardiano")
            .join("guardiano-eu");
    }

    std::env::temp_dir().join("guardiano-eu")
}

pub fn ensure_layout(root: &Path) -> Result<(), String> {
    for directory in [
        root.to_path_buf(),
        root.join("inbox"),
        root.join("inbox/processed"),
        root.join("inbox/rejected"),
    ] {
        fs::create_dir_all(&directory)
            .map_err(|error| format!("impossibile creare {}: {error}", directory.display()))?;
    }
    Ok(())
}

pub fn load_state(root: &Path) -> (AppState, Option<String>) {
    if let Err(error) = ensure_layout(root) {
        return (AppState::default(), Some(error));
    }
    let path = root.join("state.json");
    if !path.exists() {
        return (AppState::default(), None);
    }
    match fs::read_to_string(&path)
        .map_err(|error| error.to_string())
        .and_then(|content| serde_json::from_str(&content).map_err(|error| error.to_string()))
    {
        Ok(state) => (state, None),
        Err(error) => (
            AppState::default(),
            Some(format!("stato locale non leggibile: {error}")),
        ),
    }
}

pub fn save_state(root: &Path, state: &AppState) -> Result<(), String> {
    ensure_layout(root)?;
    let content = serde_json::to_vec_pretty(state).map_err(|error| error.to_string())?;
    atomic_write(&root.join("state.json"), &content)
}

pub fn consume_inbox(root: &Path) -> Result<InboxBatch, String> {
    ensure_layout(root)?;
    let inbox = root.join("inbox");
    let mut entries = fs::read_dir(&inbox)
        .map_err(|error| format!("impossibile leggere {}: {error}", inbox.display()))?
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().and_then(|value| value.to_str()) == Some("json"))
        .collect::<Vec<_>>();
    entries.sort_by_key(|entry| entry.file_name());

    let mut output = InboxBatch::default();
    for entry in entries {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        let parsed = fs::read_to_string(&path)
            .map_err(|error| format!("impossibile leggere {}: {error}", path.display()))
            .and_then(|content| parse_event_file(&content));
        let destination = if parsed.is_ok() {
            unique_destination(&inbox.join("processed"), &name)
        } else {
            unique_destination(&inbox.join("rejected"), &name)
        };
        fs::rename(&path, &destination).map_err(|error| {
            format!(
                "impossibile archiviare {} in {}: {error}",
                path.display(),
                destination.display()
            )
        })?;
        match parsed {
            Ok(events) => output
                .events
                .extend(events.into_iter().map(|event| (event, name.clone()))),
            Err(reason) => {
                let reason_path = destination.with_extension("reason.txt");
                atomic_write(&reason_path, reason.as_bytes())?;
                output.rejected.push((name, reason));
            }
        }
    }
    Ok(output)
}

pub fn recent_rejections(root: &Path, limit: usize) -> Vec<String> {
    let directory = root.join("inbox/rejected");
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut reasons = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().and_then(|value| value.to_str()) == Some("txt"))
        .filter_map(|entry| {
            let path = entry.path();
            let modified = entry.metadata().ok()?.modified().ok()?;
            let reason = fs::read_to_string(&path).ok()?;
            let name = path
                .file_stem()?
                .to_string_lossy()
                .trim_end_matches(".reason")
                .to_string();
            Some((modified, format!("{name} — {}", reason.trim())))
        })
        .collect::<Vec<_>>();
    reasons.sort_by_key(|(modified, _)| std::cmp::Reverse(*modified));
    reasons
        .into_iter()
        .take(limit)
        .map(|(_, line)| line)
        .collect()
}

pub fn parse_event_file(content: &str) -> Result<Vec<EventInput>, String> {
    let value: serde_json::Value =
        serde_json::from_str(content).map_err(|error| format!("JSON non valido: {error}"))?;
    let values = match value {
        serde_json::Value::Array(items) => items,
        item => vec![item],
    };
    values
        .into_iter()
        .map(|item| {
            serde_json::from_value(item).map_err(|error| format!("evento non valido: {error}"))
        })
        .collect()
}

pub fn export_file(filename: &str, content: &str) -> Result<PathBuf, String> {
    export_bytes(filename, content.as_bytes())
}

pub fn export_bytes(filename: &str, content: &[u8]) -> Result<PathBuf, String> {
    let base = documents_dir().join("Guardiano EU");
    fs::create_dir_all(&base)
        .map_err(|error| format!("impossibile creare {}: {error}", base.display()))?;
    let path = base.join(filename);
    atomic_write(&path, content)?;
    Ok(path)
}

pub fn create_evidence_dossier(
    assessment_id: &str,
    report: &str,
    checklist: &str,
) -> Result<PathBuf, String> {
    create_evidence_dossier_in(
        &documents_dir().join("Guardiano EU").join("Fascicoli"),
        assessment_id,
        report,
        checklist,
    )
}

fn create_evidence_dossier_in(
    base: &Path,
    assessment_id: &str,
    report: &str,
    checklist: &str,
) -> Result<PathBuf, String> {
    let safe_id = assessment_id
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '-' | '_') {
                character
            } else {
                '_'
            }
        })
        .collect::<String>();
    let dossier = base.join(safe_id);
    let evidence_directory = dossier.join("Documenti da inserire");
    fs::create_dir_all(&evidence_directory).map_err(|error| {
        format!(
            "impossibile creare {}: {error}",
            evidence_directory.display()
        )
    })?;
    atomic_write(&dossier.join("report.txt"), report.as_bytes())?;
    atomic_write(&dossier.join("checklist-prove.txt"), checklist.as_bytes())?;
    Ok(dossier)
}

pub fn atomic_write(path: &Path, content: &[u8]) -> Result<(), String> {
    let temp = path.with_extension("tmp");
    let mut file = File::create(&temp)
        .map_err(|error| format!("impossibile creare {}: {error}", temp.display()))?;
    file.write_all(content)
        .map_err(|error| format!("impossibile scrivere {}: {error}", temp.display()))?;
    file.sync_all()
        .map_err(|error| format!("impossibile sincronizzare {}: {error}", temp.display()))?;
    drop(file);
    fs::rename(&temp, path)
        .map_err(|error| format!("impossibile finalizzare {}: {error}", path.display()))
}

fn unique_destination(directory: &Path, name: &str) -> PathBuf {
    let candidate = directory.join(name);
    if !candidate.exists() {
        return candidate;
    }
    directory.join(format!("{}-{name}", now()))
}

fn documents_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    if let Some(profile) = std::env::var_os("USERPROFILE") {
        return PathBuf::from(profile).join("Documents");
    }

    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join("Documents");
    }

    app_root().join("exports")
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inbox_accepts_object_and_array() {
        let one = parse_event_file(r#"{"system":"a"}"#).unwrap();
        let many = parse_event_file(r#"[{"system":"a"},{"system":"b"}]"#).unwrap();
        assert_eq!(one.len(), 1);
        assert_eq!(many.len(), 2);
    }

    #[test]
    fn invalid_json_is_rejected() {
        assert!(parse_event_file("{").is_err());
    }

    #[test]
    fn unknown_or_misspelled_fields_are_rejected() {
        assert!(parse_event_file(r#"{"actor":"a","authorised":true}"#).is_err());
        assert!(parse_event_file(r#"{"actor":"a","affects_person":true}"#).is_err());
    }

    #[test]
    fn rejected_file_keeps_the_reason() {
        let directory = std::env::temp_dir().join(format!("guardiano-eu-rejected-test-{}", now()));
        ensure_layout(&directory).unwrap();
        fs::write(
            directory.join("inbox/evento.json"),
            r#"{"system":"a","authorised":true}"#,
        )
        .unwrap();
        let batch = consume_inbox(&directory).unwrap();
        assert!(batch.events.is_empty());
        assert_eq!(batch.rejected.len(), 1);
        let recent = recent_rejections(&directory, 10);
        assert_eq!(recent.len(), 1);
        assert!(recent[0].contains("evento"));
        assert!(recent[0].contains("unknown field"));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn atomic_write_replaces_content() {
        let directory = std::env::temp_dir().join(format!("guardiano-eu-native-test-{}", now()));
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join("state.json");
        atomic_write(&path, br#"{"version":1}"#).unwrap();
        atomic_write(&path, br#"{"version":2}"#).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), r#"{"version":2}"#);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn evidence_dossier_contains_report_checklist_and_document_folder() {
        let directory = std::env::temp_dir().join(format!("guardiano-eu-dossier-test-{}", now()));
        let dossier = create_evidence_dossier_in(
            &directory,
            "GEU/TEST:50",
            "REPORT DI PROVA",
            "[ ] MANCANTE — prova",
        )
        .unwrap();
        assert_eq!(dossier.file_name().unwrap(), "GEU_TEST_50");
        assert_eq!(
            fs::read_to_string(dossier.join("report.txt")).unwrap(),
            "REPORT DI PROVA"
        );
        assert!(fs::read_to_string(dossier.join("checklist-prove.txt"))
            .unwrap()
            .contains("MANCANTE"));
        assert!(dossier.join("Documenti da inserire").is_dir());
        fs::remove_dir_all(directory).unwrap();
    }
}
