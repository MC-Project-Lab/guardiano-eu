use crate::core::models::{AppState, Assessment, EventInput, EventRecord, Project};
use crate::core::{monitor, storage};
use crate::modules;
use crate::MainWindow;
use slint::{ComponentHandle, Timer, TimerMode};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

const DISPLAY_VERSION: &str = "1.00.02";
const REGULATION_VERSION: &str =
    "Regolamento (UE) 2024/1689, modificato dal Regolamento (UE) 2026/1744";

struct Runtime {
    root: PathBuf,
    state: AppState,
    answers: HashMap<String, bool>,
    current_question: usize,
    return_to_final_after_correction: bool,
    summary_report: String,
    rejection_log: String,
    evidence_dossier_path: Option<PathBuf>,
}

pub fn run() -> Result<(), slint::PlatformError> {
    let root = storage::app_root();
    let layout_warning = storage::ensure_layout(&root).err();
    let (mut state, state_warning) = storage::load_state(&root);
    state.version = 3;
    state.settings.monitoring = false;
    let rejection_log = format_rejection_log(storage::recent_rejections(&root, 10));
    let runtime = Rc::new(RefCell::new(Runtime {
        root,
        state,
        answers: HashMap::new(),
        current_question: 0,
        return_to_final_after_correction: false,
        summary_report: String::new(),
        rejection_log,
        evidence_dossier_path: None,
    }));

    let window = MainWindow::new()?;
    window.set_inbox_path(
        runtime
            .borrow()
            .root
            .join("inbox")
            .display()
            .to_string()
            .into(),
    );
    refresh_ui(&window, &runtime.borrow());
    if let Some(error) = layout_warning.or(state_warning) {
        window.set_status_message(format!("ATTENZIONE: {error}").into());
    }

    bind_navigation(&window);
    bind_quit(&window);
    bind_assessment_intro(&window);
    bind_edit_assessment(&window);
    bind_questionnaire(&window, &runtime);
    bind_assessment(&window, &runtime);
    bind_reset(&window, &runtime);
    bind_monitor_toggle(&window, &runtime);
    bind_manual_event(&window, &runtime);
    bind_exports(&window, &runtime);
    bind_evidence_dossier(&window, &runtime);
    bind_external_links(&window);

    window.show()?;
    window.window().set_maximized(true);
    let maximize_weak = window.as_weak();
    Timer::single_shot(Duration::from_millis(500), move || {
        if let Some(ui) = maximize_weak.upgrade() {
            ui.window().set_maximized(true);
        }
    });

    let timer = bind_inbox_timer(&window, &runtime);
    let result = window.run();
    drop(timer);
    result
}

fn bind_navigation(window: &MainWindow) {
    let weak = window.as_weak();
    window.on_navigate(move |page| {
        if let Some(ui) = weak.upgrade() {
            ui.set_report_saved(false);
            ui.set_current_page(page);
        }
    });
}

fn show_report_saved(ui: &MainWindow, path: &PathBuf) {
    ui.set_report_saved_path(format!("File: {}", path.display()).into());
    ui.set_report_saved(true);
    ui.set_status_message("Report salvato sul computer.".into());
}

fn bind_external_links(window: &MainWindow) {
    bind_external_link(
        window,
        "ai-act",
        "https://eur-lex.europa.eu/legal-content/IT/TXT/HTML/?uri=OJ:L_202401689",
    );
    bind_external_link(
        window,
        "calendar",
        "https://digital-strategy.ec.europa.eu/en/policies/regulatory-framework-ai",
    );
    bind_external_link(
        window,
        "omnibus",
        "https://eur-lex.europa.eu/eli/reg/2026/1744/oj",
    );
    bind_external_link(window, "transparency", "https://digital-strategy.ec.europa.eu/en/policies/guidelines-transparency-ai-generated-content");
    bind_external_link(
        window,
        "checker",
        "https://ai-act-service-desk.ec.europa.eu/it/controllo-di-conformita-della-legge-ue-sullia",
    );
    bind_external_link(
        window,
        "resources",
        "https://ai-act-service-desk.ec.europa.eu/en/resources",
    );
    bind_external_link(window, "code-signing", "https://digital-strategy.ec.europa.eu/en/faqs/signing-code-practice-transparency-ai-generated-content");
    bind_external_link(
        window,
        "feedback",
        "https://www.mcprojectlab.com/guardiano-eu-feedback.html",
    );
    bind_external_link(
        window,
        "enterprise",
        "https://www.mcprojectlab.com/guardiano-eu-aziende.html",
    );
}

fn bind_external_link(window: &MainWindow, kind: &str, url: &'static str) {
    let weak = window.as_weak();
    let open = move || {
        let Some(ui) = weak.upgrade() else { return };
        match open_external_url(url) {
            Ok(()) => ui.set_status_message("Pagina aperta nel browser.".into()),
            Err(error) => {
                ui.set_status_message(format!("Impossibile aprire la pagina: {error}").into())
            }
        }
    };
    match kind {
        "ai-act" => window.on_open_ai_act(open),
        "calendar" => window.on_open_ai_act_calendar(open),
        "omnibus" => window.on_open_ai_act_omnibus(open),
        "transparency" => window.on_open_ai_act_transparency(open),
        "checker" => window.on_open_ai_act_checker(open),
        "resources" => window.on_open_ai_act_resources(open),
        "code-signing" => window.on_open_ai_act_code_signing(open),
        "feedback" => window.on_open_feedback(open),
        "enterprise" => window.on_open_enterprise_request(open),
        _ => {}
    }
}

fn open_external_url(url: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("rundll32.exe")
            .arg("url.dll,FileProtocolHandler")
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string())
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string())
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = url;
        Err("sistema operativo non supportato".into())
    }
}

fn open_local_path(path: &std::path::Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer.exe")
            .arg(path)
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string())
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(path)
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string())
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = path;
        Err("sistema operativo non supportato".into())
    }
}

fn bind_quit(window: &MainWindow) {
    window.on_quit_app(|| {
        let _ = slint::quit_event_loop();
    });
}

fn bind_assessment_intro(window: &MainWindow) {
    let weak = window.as_weak();
    window.on_start_assessment(move || {
        let Some(ui) = weak.upgrade() else { return };
        if ui.get_project_name().trim().is_empty() {
            ui.set_assessment_error(
                "Scegli dal menu che cosa fa principalmente il sistema.".into(),
            );
            ui.set_status_message("Prima scegli l'uso previsto del sistema.".into());
            return;
        }
        if ui.get_role() == "Da definire" {
            ui.set_assessment_error("Compila il campo obbligatorio: ruolo.".into());
            ui.set_status_message("Prima scegli il ruolo previsto dall'articolo 3.".into());
            return;
        }
        ui.set_assessment_error("".into());
        ui.set_assessment_started(true);
        ui.set_status_message(
            "Percorso avviato: rispondi in base alla realtà del progetto.".into(),
        );
    });
}

fn bind_edit_assessment(window: &MainWindow) {
    let weak = window.as_weak();
    window.on_edit_assessment(move || {
        let Some(ui) = weak.upgrade() else { return };
        ui.set_assessment_result("".into());
        ui.set_status_message(
            "Risposte conservate: modificale e premi di nuovo Calcola risultato e salva.".into(),
        );
    });
}
fn bind_questionnaire(window: &MainWindow, runtime: &Rc<RefCell<Runtime>>) {
    let weak = window.as_weak();
    let runtime_next = runtime.clone();
    window.on_answer_and_next(move |answer| {
        let Some(ui) = weak.upgrade() else { return };
        let mut data = runtime_next.borrow_mut();
        let index = data
            .current_question
            .min(modules::ai_act::QUESTIONS.len() - 1);
        let question = &modules::ai_act::QUESTIONS[index];
        data.answers.insert(question.id.to_string(), answer);
        if data.return_to_final_after_correction
            && data.answers.len() == modules::ai_act::QUESTIONS.len()
        {
            data.return_to_final_after_correction = false;
            data.current_question = modules::ai_act::QUESTIONS.len() - 1;
            ui.set_status_message(
                "Correzione registrata. Le altre risposte sono state conservate: puoi terminare e ricalcolare il report.".into(),
            );
        } else if index + 1 < modules::ai_act::QUESTIONS.len() {
            data.current_question += 1;
            ui.set_status_message(
                format!(
                    "Risposta {} di {} registrata.",
                    index + 1,
                    modules::ai_act::QUESTIONS.len()
                )
                .into(),
            );
        } else {
            ui.set_status_message("Percorso completo. Ora premi Termina, calcola e salva il report.".into());
        }
        refresh_question(&ui, &data);
    });

    let weak = window.as_weak();
    let runtime_previous = runtime.clone();
    window.on_previous_question(move || {
        let Some(ui) = weak.upgrade() else { return };
        let mut data = runtime_previous.borrow_mut();
        if data.current_question > 0 {
            data.current_question -= 1;
        }
        refresh_question(&ui, &data);
    });
}
fn bind_assessment(window: &MainWindow, runtime: &Rc<RefCell<Runtime>>) {
    let weak = window.as_weak();
    let runtime = runtime.clone();
    window.on_evaluate_assessment(move || {
        let Some(ui) = weak.upgrade() else { return };
        let project_name = ui.get_project_name().trim().to_string();
        if project_name.is_empty() {
            ui.set_status_message("Completa i campi obbligatori.".into());
            return;
        }

        let role = ui.get_role().to_string();
        let mut data = runtime.borrow_mut();
        if data.answers.len() < modules::ai_act::QUESTIONS.len() {
            ui.set_status_message(
                format!(
                    "Completa il percorso: {} risposte su {}.",
                    data.answers.len(),
                    modules::ai_act::QUESTIONS.len()
                )
                .into(),
            );
            return;
        }
        if let Some((question_index, message)) = first_answer_inconsistency(&data.answers) {
            data.current_question = question_index;
            data.return_to_final_after_correction = true;
            ui.set_assessment_error(
                format!("RISPOSTE INCONGRUENTI: {message} Correggi la risposta indicata e completa nuovamente il percorso.").into(),
            );
            ui.set_status_message("Il controllo non è stato salvato: correggi le risposte incongruenti.".into());
            refresh_question(&ui, &data);
            return;
        }
        ui.set_assessment_error("".into());
        let outcome = modules::ai_act::assess(&data.answers, &role);
        let timestamp = storage::now();
        let assessment_id = format!("GEU-{timestamp}-{:04}", data.state.assessments.len() + 1);
        let saved_answers = data.answers.clone();
        let report = build_full_assessment_report(
            &assessment_id,
            &project_name,
            &role,
            timestamp,
            &saved_answers,
            &outcome,
        );

        if !data
            .state
            .projects
            .iter()
            .any(|project| project.name.eq_ignore_ascii_case(&project_name))
        {
            data.state.projects.push(Project {
                name: project_name.clone(),
                created_at: timestamp,
            });
        }

        data.state.assessments.push(Assessment {
            assessment_id,
            subject_name: String::new(),
            project_name,
            role,
            compiler: String::new(),
            responsible: String::new(),
            participants: String::new(),
            approver: String::new(),
            created_at: timestamp,
            app_version: DISPLAY_VERSION.into(),
            regulation_version: format!("{REGULATION_VERSION} · fonti verificate 26/07/2026"),
            classification: outcome.classification.clone(),
            operational_yes: outcome.operational_yes,
            evidence_coverage: outcome.coverage,
            answers: saved_answers,
            report: report.clone(),
        });
        data.summary_report = report.clone();

        match storage::save_state(&data.root, &data.state) {
            Ok(()) => {
                ui.set_status_message("Controllo e report completo salvati sul computer.".into())
            }
            Err(error) => ui.set_status_message(format!("ERRORE: {error}").into()),
        }
        ui.set_assessment_result(report.into());
        ui.set_evidence_coverage(outcome.coverage as i32);
        refresh_ui(&ui, &data);
    });
}
fn bind_reset(window: &MainWindow, runtime: &Rc<RefCell<Runtime>>) {
    let weak = window.as_weak();
    let runtime = runtime.clone();
    window.on_reset_assessment(move || {
        let mut data = runtime.borrow_mut();
        data.answers.clear();
        data.current_question = 0;
        data.return_to_final_after_correction = false;
        data.summary_report.clear();
        data.evidence_dossier_path = None;
        if let Some(ui) = weak.upgrade() {
            ui.set_assessment_result("".into());
            ui.set_evidence_dossier_path("".into());
            ui.set_evidence_coverage(0);
            ui.set_assessment_started(false);
            ui.set_project_name("".into());
            ui.set_role("Da definire".into());
            ui.set_status_message(
                "Percorso azzerato. Rivedi l'introduzione prima di ripartire.".into(),
            );
            refresh_question(&ui, &data);
        }
    });
}
fn bind_monitor_toggle(window: &MainWindow, runtime: &Rc<RefCell<Runtime>>) {
    let weak = window.as_weak();
    let runtime = runtime.clone();
    window.on_toggle_monitoring(move || {
        let Some(ui) = weak.upgrade() else { return };
        let mut data = runtime.borrow_mut();
        data.state.settings.monitoring = !data.state.settings.monitoring;
        let message = if data.state.settings.monitoring {
            "Controllo automatico attivato: Guardiano EU ora aspetta file dai progetti collegati."
        } else {
            "Controllo automatico disattivato."
        };
        match storage::save_state(&data.root, &data.state) {
            Ok(()) => ui.set_status_message(message.into()),
            Err(error) => ui.set_status_message(format!("ERRORE: {error}").into()),
        }
        refresh_ui(&ui, &data);
    });
}

fn bind_manual_event(window: &MainWindow, runtime: &Rc<RefCell<Runtime>>) {
    let weak = window.as_weak();
    let runtime = runtime.clone();
    window.on_inspect_event(move || {
        let Some(ui) = weak.upgrade() else { return };
        if ui.get_event_system().trim().is_empty() {
            ui.set_status_message(
                "Inserisci il nome del sistema prima di ottenere il risultato.".into(),
            );
            return;
        }
        if !ui.get_event_affects_person()
            && !ui.get_event_ai_interaction()
            && !ui.get_event_public_ai_content()
        {
            ui.set_status_message(
                "Seleziona almeno una voce in Cosa fa l'operazione prima di ottenere il risultato."
                    .into(),
            );
            return;
        }
        let input = EventInput {
            system: ui.get_event_system().trim().to_string(),
            affects_person: Some(ui.get_event_affects_person()),
            human_oversight: Some(ui.get_event_human_oversight()),
            ai_interaction: Some(ui.get_event_ai_interaction()),
            disclosure: Some(ui.get_event_disclosure()),
            public_ai_content: Some(ui.get_event_public_ai_content()),
            labelled: Some(ui.get_event_labelled()),
        };
        let outcome = monitor::inspect(&input);
        let mut data = runtime.borrow_mut();
        data.state.events.push(EventRecord {
            occurred_at: storage::now(),
            source_file: "inserimento manuale".into(),
            input,
            verdict: outcome.verdict.clone(),
            operational_yes: outcome.operational_yes,
            severity: outcome.severity,
            reasons: outcome.reasons,
            report: outcome.report.clone(),
        });
        trim_events(&mut data.state.events);

        let next_action = match outcome.verdict.as_str() {
            "CONSENTITO" => "PUOI PROCEDERE",
            "BLOCCARE" => "NON PROCEDERE",
            _ => "CONTROLLA PRIMA",
        };
        match storage::save_state(&data.root, &data.state) {
            Ok(()) => ui.set_status_message(
                format!("{next_action} — operazione controllata e registrata.").into(),
            ),
            Err(error) => ui.set_status_message(format!("ERRORE: {error}").into()),
        }
        ui.set_event_next_action(next_action.into());
        ui.set_event_result(outcome.report.into());
        refresh_ui(&ui, &data);
    });
}

fn event_schema_json() -> &'static str {
    r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Guardiano EU event input",
  "type": "object",
  "additionalProperties": false,
  "required": ["system"],
  "properties": {
    "system": { "type": "string", "minLength": 1 },
    "affectsPerson": { "type": "boolean" },
    "humanOversight": { "type": "boolean" },
    "aiInteraction": { "type": "boolean" },
    "disclosure": { "type": "boolean" },
    "publicAiContent": { "type": "boolean" },
    "labelled": { "type": "boolean" }
  }
}"#
}

fn bind_exports(window: &MainWindow, runtime: &Rc<RefCell<Runtime>>) {
    let weak = window.as_weak();
    let runtime_json = runtime.clone();
    window.on_export_register(move || {
        let Some(ui) = weak.upgrade() else { return };
        let data = runtime_json.borrow();
        match serde_json::to_string_pretty(&data.state)
            .map_err(|error| error.to_string())
            .and_then(|content| storage::export_file("guardiano-eu-registro.json", &content))
        {
            Ok(path) => {
                match storage::export_file("guardiano-eu-event-schema.json", event_schema_json()) {
                    Ok(schema_path) => ui.set_status_message(
                        format!(
                            "Registro esportato: {}. Schema esportato: {}",
                            path.display(),
                            schema_path.display()
                        )
                        .into(),
                    ),
                    Err(error) => ui.set_status_message(
                        format!(
                            "Registro esportato: {}. ERRORE schema: {error}",
                            path.display()
                        )
                        .into(),
                    ),
                }
            }
            Err(error) => {
                ui.set_status_message(format!("Errore durante il salvataggio: {error}").into())
            }
        }
    });

    let weak = window.as_weak();
    let runtime_text = runtime.clone();
    window.on_export_summary(move || {
        let Some(ui) = weak.upgrade() else { return };
        let data = runtime_text.borrow();
        if data.summary_report.is_empty() {
            ui.set_status_message("Nessun report disponibile.".into());
            return;
        }
        match storage::export_file("guardiano-eu-report.txt", &data.summary_report) {
            Ok(path) => show_report_saved(&ui, &path),
            Err(error) => {
                ui.set_status_message(format!("Errore durante il salvataggio: {error}").into())
            }
        }
    });

    let weak = window.as_weak();
    let runtime_event_text = runtime.clone();
    window.on_export_event_report(move || {
        let Some(ui) = weak.upgrade() else { return };
        let data = runtime_event_text.borrow();
        let Some(event) = data.state.events.last() else {
            ui.set_status_message("Prima controlla un'operazione.".into());
            return;
        };
        match storage::export_file("guardiano-eu-report-monitoraggio.txt", &event.report) {
            Ok(path) => show_report_saved(&ui, &path),
            Err(error) => {
                ui.set_status_message(format!("Errore durante il salvataggio: {error}").into())
            }
        }
    });

    let weak = window.as_weak();
    let runtime_connection = runtime.clone();
    window.on_export_connection_kit(move || {
        let Some(ui) = weak.upgrade() else { return };
        let data = runtime_connection.borrow();
        let instructions = format!(
            "GUARDIANO EU — COLLEGAMENTO AUTOMATICO\n\nCartella inbox: {}\n\n1. Configurare il software affinché salvi un file JSON in questa cartella per ogni operazione.\n2. Usare il formato definito nel file guardiano-eu-event-schema.json.\n3. Avviare prima una prova con un solo file.\n4. Attivare il controllo automatico in Guardiano EU.\n\nEsempio:\n{{\n  \"system\": \"assistente-clienti\",\n  \"affectsPerson\": true,\n  \"humanOversight\": true,\n  \"aiInteraction\": true,\n  \"disclosure\": true,\n  \"publicAiContent\": false,\n  \"labelled\": false\n}}",
            data.root.join("inbox").display()
        );
        match storage::export_file("guardiano-eu-istruzioni-collegamento.txt", &instructions) {
            Ok(path) => match storage::export_file("guardiano-eu-event-schema.json", event_schema_json()) {
                Ok(_) => {
                    show_report_saved(&ui, &path);
                    ui.set_status_message("Collegamento preparato: istruzioni e formato esportati.".into());
                }
                Err(error) => ui.set_status_message(format!("Errore durante il salvataggio: {error}").into()),
            },
            Err(error) => ui.set_status_message(format!("Errore durante il salvataggio: {error}").into()),
        }
    });
    let weak = window.as_weak();
    let runtime_word = runtime.clone();
    window.on_export_word(move || {
        let Some(ui) = weak.upgrade() else { return };
        let data = runtime_word.borrow();
        if data.summary_report.is_empty() {
            ui.set_status_message("Nessun report disponibile.".into());
            return;
        }
        match storage::export_file(
            "guardiano-eu-report.rtf",
            &report_as_rtf(&data.summary_report),
        ) {
            Ok(path) => show_report_saved(&ui, &path),
            Err(error) => {
                ui.set_status_message(format!("Errore durante il salvataggio: {error}").into())
            }
        }
    });

    let weak = window.as_weak();
    let runtime_pdf = runtime.clone();
    window.on_export_pdf(move || {
        let Some(ui) = weak.upgrade() else { return };
        let data = runtime_pdf.borrow();
        if data.summary_report.is_empty() {
            ui.set_status_message("Nessun report disponibile.".into());
            return;
        }
        match export_styled_pdf(&data.summary_report) {
            Ok(path) => show_report_saved(&ui, &path),
            Err(error) => {
                ui.set_status_message(format!("Errore durante il salvataggio: {error}").into())
            }
        }
    });
}

fn bind_evidence_dossier(window: &MainWindow, runtime: &Rc<RefCell<Runtime>>) {
    let weak = window.as_weak();
    let runtime_create = runtime.clone();
    window.on_create_evidence_dossier(move || {
        let Some(ui) = weak.upgrade() else { return };
        let mut data = runtime_create.borrow_mut();
        let Some(assessment) = data.state.assessments.last() else {
            ui.set_status_message("Prima completa e salva un controllo.".into());
            return;
        };
        let checklist = build_evidence_checklist(assessment);
        match storage::create_evidence_dossier(
            &assessment.assessment_id,
            &assessment.report,
            &checklist,
        ) {
            Ok(path) => {
                data.evidence_dossier_path = Some(path.clone());
                ui.set_evidence_dossier_path(path.display().to_string().into());
                match open_local_path(&path) {
                    Ok(()) => ui.set_status_message(
                        "Fascicolo creato e aperto. Inserisci le prove nella cartella Documenti da inserire."
                            .into(),
                    ),
                    Err(error) => ui.set_status_message(
                        format!("Fascicolo creato, ma non è stato possibile aprirlo: {error}")
                            .into(),
                    ),
                }
            }
            Err(error) => ui.set_status_message(
                format!("Errore durante la creazione del fascicolo: {error}").into(),
            ),
        }
    });

    let weak = window.as_weak();
    let runtime_open = runtime.clone();
    window.on_open_evidence_dossier(move || {
        let Some(ui) = weak.upgrade() else { return };
        let data = runtime_open.borrow();
        let Some(path) = data.evidence_dossier_path.as_ref() else {
            ui.set_status_message("Prima crea il fascicolo delle prove.".into());
            return;
        };
        match open_local_path(path) {
            Ok(()) => ui.set_status_message("Fascicolo aperto.".into()),
            Err(error) => {
                ui.set_status_message(format!("Impossibile aprire il fascicolo: {error}").into())
            }
        }
    });
}

fn build_evidence_checklist(assessment: &Assessment) -> String {
    let section = assessment
        .report
        .split_once("7. DOCUMENTI E PROVE DA CONSERVARE\n")
        .and_then(|(_, rest)| rest.split_once("\n\n8. COSA FARE\n"))
        .map(|(content, _)| content.trim())
        .unwrap_or("Nessuna prova elencata nel report.");
    let mut lines = section
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let status = if line.contains("MANCANTE") {
                "MANCANTE"
            } else if line.contains("PRESENTE SECONDO LE RISPOSTE") {
                "DA CONSERVARE"
            } else {
                "DA VERIFICARE"
            };
            format!("[ ] {status} — {}", line.trim())
        })
        .collect::<Vec<_>>();

    let yes = |id: &str| assessment.answers.get(id).copied().unwrap_or(false);
    let disclosure_status = if yes("control_disclosure") {
        "DA CONSERVARE"
    } else {
        "MANCANTE"
    };
    let public_interest_exception = modules::ai_act::public_interest_exception(&assessment.answers);
    let mut article_50 = Vec::new();
    if assessment.role == "Fornitore" && yes("chatbot") {
        article_50.push(format!("[ ] {disclosure_status} — Prova dell'avviso chiaro al primo contatto con il sistema di intelligenza artificiale."));
        article_50.push(format!("[ ] {disclosure_status} — Nei contesti a rischio, prova dei richiami periodici o legati al contesto."));
        article_50.push("[ ] DA VERIFICARE — Se opera un agente, prova che dichiari la propria natura artificiale e per conto di chi agisce.".to_string());
    }
    if assessment.role == "Fornitore" && yes("generated_content") {
        article_50.push(format!("[ ] {disclosure_status} — Prova della marcatura leggibile dalle macchine dei contenuti generati o modificati."));
    }
    if assessment.role == "Utilizzatore" && yes("emotion_biometric_notice") {
        article_50.push(format!("[ ] {disclosure_status} — Prova dell'informazione alle persone esposte a riconoscimento delle emozioni o categorizzazione biometrica."));
    }
    if assessment.role == "Utilizzatore" && yes("deepfake") {
        article_50.push(format!("[ ] {disclosure_status} — Prova dell'etichetta visibile o udibile del deepfake al primo contatto con il contenuto."));
    }
    if assessment.role == "Utilizzatore" && yes("public_interest_text") {
        if public_interest_exception {
            article_50.push("[ ] DA CONSERVARE — Prova della revisione umana sostanziale o del controllo editoriale effettivo sul testo di interesse pubblico.".to_string());
            article_50.push("[ ] DA CONSERVARE — Prova della responsabilità editoriale finale della pubblicazione.".to_string());
        } else {
            article_50.push(format!(
                "[ ] {disclosure_status} — Prova dell'etichetta del testo di interesse pubblico."
            ));
        }
    }
    if !article_50.is_empty() {
        lines.push(String::new());
        lines.push("PROVE SPECIFICHE — ARTICOLO 50".to_string());
        lines.extend(article_50);
    }

    format!(
        "GUARDIANO EU — CHECKLIST DELLE PROVE\n\nID controllo: {}\nUso previsto: {}\n\n{}\n\nInserisci i documenti effettivi nella cartella 'Documenti da inserire'.\nFonte articolo 50: https://digital-strategy.ec.europa.eu/en/library/guidelines-transparency-obligations-providers-and-deployers-ai-systems\n",
        assessment.assessment_id,
        assessment.project_name,
        lines.join("\n")
    )
}

fn export_styled_pdf(report: &str) -> Result<PathBuf, String> {
    let html_path =
        storage::export_file("guardiano-eu-report-stampa.html", &report_as_html(report))?;
    let pdf_path = html_path.with_file_name("guardiano-eu-report.pdf");

    #[cfg(target_os = "windows")]
    {
        let candidates = [
            std::env::var_os("ProgramFiles(x86)")
                .map(|base| PathBuf::from(base).join("Microsoft/Edge/Application/msedge.exe")),
            std::env::var_os("ProgramFiles")
                .map(|base| PathBuf::from(base).join("Microsoft/Edge/Application/msedge.exe")),
        ];
        if let Some(edge) = candidates.into_iter().flatten().find(|path| path.exists()) {
            let source = format!(
                "file:///{}",
                html_path
                    .to_string_lossy()
                    .replace('\\', "/")
                    .replace(' ', "%20")
            );
            let status = std::process::Command::new(edge)
                .arg("--headless=new")
                .arg("--disable-gpu")
                .arg("--no-pdf-header-footer")
                .arg(format!("--print-to-pdf={}", pdf_path.display()))
                .arg(source)
                .status()
                .map_err(|error| format!("impossibile avviare il generatore PDF: {error}"))?;
            if status.success() && pdf_path.exists() {
                let _ = std::fs::remove_file(&html_path);
                return Ok(pdf_path);
            }
        }
    }

    let path = storage::export_bytes("guardiano-eu-report.pdf", &report_as_pdf(report))?;
    let _ = std::fs::remove_file(html_path);
    Ok(path)
}

fn report_as_html(report: &str) -> String {
    let logo = base64_encode(include_bytes!("../ui/guardiano-eu-logo.png"));
    let mut body = String::new();
    for (index, line) in report.lines().enumerate() {
        let escaped = html_escape(line);
        let trimmed = line.trim();
        if index == 0 {
            body.push_str(&format!(
                "<header><img src=\"data:image/png;base64,{logo}\" alt=\"Guardiano EU\"><h1>{escaped}</h1></header>"
            ));
        } else if is_report_section_heading(trimmed) {
            body.push_str(&format!("<h2>{escaped}</h2>"));
        } else if trimmed.starts_with("RISULTATO:") {
            let class = if trimmed.ends_with("SÌ") {
                "result yes"
            } else {
                "result no"
            };
            body.push_str(&format!("<div class=\"{class}\">{escaped}</div>"));
        } else if trimmed == "MCProjectLab" {
            body.push_str("<footer>MCProjectLab</footer>");
        } else if trimmed.is_empty() {
            body.push_str("<div class=\"space\"></div>");
        } else {
            body.push_str(&format!("<div class=\"line\">{escaped}</div>"));
        }
    }
    format!(
        r#"<!doctype html><html lang="it"><head><meta charset="utf-8"><style>
@page {{ size: A4; margin: 17mm 16mm 18mm; }}
* {{ box-sizing: border-box; }}
body {{ margin: 0; color: #101828; font-family: "Segoe UI", Arial, sans-serif; font-size: 9.5pt; line-height: 1.42; }}
header {{ display: flex; align-items: center; gap: 14px; margin: 0 0 18px; padding: 12px 18px; color: #fff; background: #003399; border-bottom: 5px solid #ffcc00; }}
header img {{ width: 58px; height: 58px; object-fit: contain; flex: 0 0 58px; }}
h1 {{ margin: 0; color: #fff; font-size: 19pt; line-height: 1.2; }}
h2 {{ margin: 18px 0 8px; padding: 7px 10px; color: #003399; background: #eef4ff; border-left: 4px solid #ffcc00; font-size: 12.5pt; page-break-after: avoid; }}
.line {{ margin: 2px 0; overflow-wrap: anywhere; }}
.space {{ height: 5px; }}
.result {{ margin: 8px 0; padding: 10px 12px; font-size: 13pt; font-weight: 700; border: 2px solid; }}
.result.yes {{ color: #087443; background: #eaf8f0; }}
.result.no {{ color: #b42318; background: #fff0ef; }}
footer {{ position: fixed; right: 0; bottom: -10mm; left: 0; padding-top: 5px; color: #003399; border-top: 1px solid #9db6df; font-size: 8.5pt; font-weight: 700; text-align: right; }}
</style></head><body>{body}</body></html>"#
    )
}

fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let first = chunk[0];
        let second = chunk.get(1).copied().unwrap_or(0);
        let third = chunk.get(2).copied().unwrap_or(0);
        output.push(TABLE[(first >> 2) as usize] as char);
        output.push(TABLE[(((first & 0x03) << 4) | (second >> 4)) as usize] as char);
        output.push(if chunk.len() > 1 {
            TABLE[(((second & 0x0f) << 2) | (third >> 6)) as usize] as char
        } else {
            '='
        });
        output.push(if chunk.len() > 2 {
            TABLE[(third & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    output
}

fn is_report_section_heading(value: &str) -> bool {
    let Some((number, title)) = value.split_once(". ") else {
        return false;
    };
    !number.is_empty()
        && number.chars().all(|character| character.is_ascii_digit())
        && !title.chars().any(|character| character.is_lowercase())
}

fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn report_as_rtf(report: &str) -> String {
    let mut output = String::from("{\\rtf1\\ansi\\deff0{\\fonttbl{\\f0 Calibri;}}\\fs20\n");
    for character in report.chars() {
        match character {
            '\\' => output.push_str("\\\\"),
            '{' => output.push_str("\\{"),
            '}' => output.push_str("\\}"),
            '\n' => output.push_str("\\par\n"),
            value if value.is_ascii() => output.push(value),
            value => {
                let code = value as i32;
                let signed = if code > 32767 { code - 65536 } else { code };
                output.push_str(&format!("\\u{signed}?"));
            }
        }
    }
    output.push('}');
    output
}

fn report_as_pdf(report: &str) -> Vec<u8> {
    let mut lines = Vec::new();
    for source_line in report.lines() {
        let mut current = String::new();
        for word in source_line.split_whitespace() {
            if !current.is_empty() && current.chars().count() + word.chars().count() + 1 > 100 {
                lines.push(current);
                current = String::new();
            }
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(word);
        }
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }

    let pages = lines.chunks(58).collect::<Vec<_>>();
    let mut objects: Vec<(usize, Vec<u8>)> = Vec::new();
    objects.push((1, b"<< /Type /Catalog /Pages 2 0 R >>".to_vec()));
    let kids = (0..pages.len())
        .map(|index| format!("{} 0 R", 4 + index * 2))
        .collect::<Vec<_>>()
        .join(" ");
    objects.push((
        2,
        format!("<< /Type /Pages /Count {} /Kids [{}] >>", pages.len(), kids).into_bytes(),
    ));
    objects.push((
        3,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    ));

    for (index, page_lines) in pages.iter().enumerate() {
        let page_id = 4 + index * 2;
        let content_id = page_id + 1;
        objects.push((page_id, format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R >> >> /Contents {content_id} 0 R >>").into_bytes()));
        let mut stream = b"BT\n/F1 8 Tf\n40 805 Td\n12 TL\n".to_vec();
        for line in *page_lines {
            stream.push(b'(');
            stream.extend(pdf_text(line));
            stream.extend_from_slice(b") Tj\nT*\n");
        }
        stream.extend_from_slice(b"ET\n");
        let mut content = format!("<< /Length {} >>\nstream\n", stream.len()).into_bytes();
        content.extend(stream);
        content.extend_from_slice(b"endstream");
        objects.push((content_id, content));
    }

    objects.sort_by_key(|(id, _)| *id);
    let max_id = objects.last().map(|(id, _)| *id).unwrap_or(3);
    let mut pdf = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = vec![0usize; max_id + 1];
    for (id, content) in objects {
        offsets[id] = pdf.len();
        pdf.extend_from_slice(format!("{id} 0 obj\n").as_bytes());
        pdf.extend(content);
        pdf.extend_from_slice(b"\nendobj\n");
    }
    let xref = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", max_id + 1).as_bytes());
    for offset in offsets.iter().skip(1) {
        pdf.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            max_id + 1
        )
        .as_bytes(),
    );
    pdf
}

fn pdf_text(value: &str) -> Vec<u8> {
    let mut output = Vec::new();
    for character in value.chars() {
        let byte = match character {
            '€' => 0x80,
            '‘' => 0x91,
            '’' => 0x92,
            '“' => 0x93,
            '”' => 0x94,
            '–' => 0x96,
            '—' => 0x97,
            value if (value as u32) <= 0xFF => value as u8,
            _ => b'?',
        };
        if matches!(byte, b'(' | b')' | b'\\') {
            output.push(b'\\');
        }
        output.push(byte);
    }
    output
}

fn bind_inbox_timer(window: &MainWindow, runtime: &Rc<RefCell<Runtime>>) -> Timer {
    let timer = Timer::default();
    let weak = window.as_weak();
    let runtime = runtime.clone();
    timer.start(
        TimerMode::Repeated,
        Duration::from_millis(2500),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let mut data = runtime.borrow_mut();
            if !data.state.settings.monitoring {
                return;
            }

            match storage::consume_inbox(&data.root) {
                Ok(batch) => {
                    let count = batch.events.len();
                    let rejected_count = batch.rejected.len();
                    for (input, source_file) in batch.events {
                        let outcome = monitor::inspect(&input);
                        data.state.events.push(EventRecord {
                            occurred_at: storage::now(),
                            source_file,
                            input,
                            verdict: outcome.verdict,
                            operational_yes: outcome.operational_yes,
                            severity: outcome.severity,
                            reasons: outcome.reasons,
                            report: outcome.report,
                        });
                    }
                    trim_events(&mut data.state.events);
                    if rejected_count > 0 {
                        data.rejection_log =
                            format_rejection_log(storage::recent_rejections(&data.root, 10));
                    }
                    if count > 0 || rejected_count > 0 {
                        if let Err(error) = storage::save_state(&data.root, &data.state) {
                            data.state.settings.monitoring = false;
                            ui.set_status_message(
                                format!("Controllo automatico fermato: {error}").into(),
                            );
                        } else {
                            let message = match (count, rejected_count) {
                                (0, rejected) => format!(
                                    "{rejected} file rifiutati: controlla il motivo qui sotto."
                                ),
                                (accepted, 0) => format!(
                                    "{accepted} operazioni verificate dalla cartella inbox."
                                ),
                                (accepted, rejected) => format!(
                                    "{accepted} operazioni verificate; {rejected} file rifiutati."
                                ),
                            };
                            ui.set_status_message(message.into());
                        }
                        refresh_ui(&ui, &data);
                    }
                }
                Err(error) => {
                    data.state.settings.monitoring = false;
                    let _ = storage::save_state(&data.root, &data.state);
                    ui.set_status_message(format!("Controllo automatico fermato: {error}").into());
                    refresh_ui(&ui, &data);
                }
            }
        },
    );
    timer
}

fn build_full_assessment_report(
    assessment_id: &str,
    project_name: &str,
    role: &str,
    timestamp: u64,
    answers: &HashMap<String, bool>,
    outcome: &crate::core::models::AssessmentOutcome,
) -> String {
    let yes = |id: &str| answers.get(id).copied().unwrap_or(false);
    let high_risk = [
        "regulated_product",
        "high_biometric",
        "high_infrastructure",
        "high_education",
        "high_employment",
        "high_services",
        "high_law",
        "high_migration",
        "high_justice",
        "profiles_people",
    ]
    .iter()
    .any(|id| yes(id));

    let disclosure_required = modules::ai_act::disclosure_required(answers, role);
    let public_interest_exception = modules::ai_act::public_interest_exception(answers);
    let in_scope = yes("is_ai") && yes("eu_market");

    let applicable_controls = modules::ai_act::QUESTIONS
        .iter()
        .filter(|question| {
            in_scope
                && question.control
                && (!question.high_only || high_risk)
                && (!question.transparency_only || disclosure_required)
        })
        .collect::<Vec<_>>();

    let mut obligations = Vec::new();
    if !in_scope {
        obligations.push(
            "Artt. 2-3 | DA VERIFICARE | Confermare che sia un sistema di intelligenza artificiale usato nell'Unione europea o con effetti su persone nell'Unione europea"
                .to_string(),
        );
    }
    for question in &applicable_controls {
        obligations.push(format!(
            "{} | {} | {}",
            question.reference,
            if yes(question.id) {
                "PRESENTE SECONDO LE RISPOSTE"
            } else {
                "CONTROLLO MANCANTE O DA VERIFICARE"
            },
            question.text
        ));
    }
    if in_scope && yes("gpai_provider") {
        obligations.push(
            "Capo V, artt. 53-55 | DA VERIFICARE | Obblighi del fornitore di modello GPAI"
                .to_string(),
        );
    }
    if obligations.is_empty() {
        obligations.push("Nessun obbligo specifico aggiuntivo rilevato dalle risposte.".into());
    }

    let response_questions = if in_scope {
        modules::ai_act::QUESTIONS
    } else {
        &modules::ai_act::QUESTIONS[..2]
    };
    let responses = response_questions
        .iter()
        .enumerate()
        .map(|(index, question)| {
            format!(
                "{}. [{}] {} — RISPOSTA: {}",
                index + 1,
                question.reference,
                question.text,
                if yes(question.id) { "SÌ" } else { "NO" }
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let mut gaps = Vec::new();
    if !in_scope {
        gaps.push("Applicabilità dell'AI Act non confermata: raccogliere descrizione tecnica, utilizzi, utenti, fornitori e paesi coinvolti.".to_string());
    }
    for question in &applicable_controls {
        if !yes(question.id) {
            gaps.push(format!(
                "{} | Documento o prova mancante: {}",
                question.reference, question.text
            ));
        }
    }
    for question in modules::ai_act::QUESTIONS.iter().filter(|question| {
        in_scope && question.section == "C. Pratiche vietate" && yes(question.id)
    }) {
        gaps.push(format!(
            "{} | INDICATORE CRITICO: {}",
            question.reference, question.text
        ));
    }
    if in_scope && yes("gpai_provider") {
        gaps.push(
            "Capo V | Documentazione e obblighi GPAI da verificare con percorso dedicato.".into(),
        );
    }
    if gaps.is_empty() {
        gaps.push(
            "Non risultano elementi mancanti dalle risposte. Conservare e verificare i documenti."
                .into(),
        );
    }

    let evidence = applicable_controls
        .iter()
        .map(|question| {
            format!(
                "{} | {} | {}",
                question.reference,
                if yes(question.id) {
                    "PRESENTE SECONDO LE RISPOSTE — conservare il documento o la prova"
                } else {
                    "MANCANTE — preparare e approvare"
                },
                question.text
            )
        })
        .collect::<Vec<_>>();
    let evidence = if evidence.is_empty() {
        "Non è possibile indicare documenti specifici finché non è chiaro se l'AI Act si applica."
            .to_string()
    } else {
        evidence.join("\n")
    };

    let mut actions = Vec::new();
    if !in_scope {
        actions.push("Verificare se l'AI Act si applica | PRIORITÀ: ALTA | SCADENZA: prima di concludere il controllo".to_string());
    }
    for question in modules::ai_act::QUESTIONS.iter().filter(|question| {
        in_scope && question.section == "C. Pratiche vietate" && yes(question.id)
    }) {
        actions.push(format!(
            "Sospendere e verificare il caso d'uso: {} | PRIORITÀ: IMMEDIATA | SCADENZA: prima di ogni utilizzo",
            question.text
        ));
    }
    for question in &applicable_controls {
        if !yes(question.id) {
            actions.push(format!(
                "Predisporre e documentare: {} [{}] | PRIORITÀ: ALTA | SCADENZA: prima dell'uso o del termine applicabile",
                question.text, question.reference
            ));
        }
    }
    if in_scope && yes("gpai_provider") {
        actions.push("Eseguire la verifica dedicata GPAI [artt. 53-55] | PRIORITÀ: ALTA | SCADENZA: prima dell'immissione sul mercato".into());
    }
    if in_scope && disclosure_required {
        actions.push("Applicare e documentare le informazioni, etichette o marcature richieste dall'articolo 50. Valutare separatamente l'adesione volontaria al Code of Practice | PRIORITÀ: ALTA | SCADENZA: prima dell'uso o della pubblicazione".into());
    }
    if in_scope && public_interest_exception {
        actions.push("Conservare la prova della revisione umana sostanziale o del controllo editoriale effettivo e della responsabilità editoriale finale [art. 50(4)] | PRIORITÀ: ALTA | SCADENZA: prima della pubblicazione".into());
    }
    if actions.is_empty() {
        actions.push("Conservare documenti e prove e ripetere il controllo a ogni modifica | PRIORITÀ: ORDINARIA | SCADENZA: controllo periodico".into());
    }
    let action_plan = actions
        .iter()
        .enumerate()
        .map(|(index, action)| format!("{}. {}", index + 1, action))
        .collect::<Vec<_>>()
        .join("\n");

    let deadline_note = if in_scope {
        modules::ai_act::compliance_alert(answers, role, timestamp).unwrap_or_else(|| {
            "Nessun termine già applicabile risulta violato dalle risposte.".to_string()
        })
    } else {
        "Non valutabile finché l'applicabilità dell'AI Act non è confermata.".to_string()
    };

    let conclusion = if !in_scope {
        "APPLICABILITÀ DA VERIFICARE: confermare le risposte agli articoli 2 e 3 prima di valutare gli altri obblighi."
    } else if outcome.operational_yes {
        "RISULTATO SÌ: mantenere attivi i controlli dichiarati, conservare i documenti e ripetere il controllo dopo modifiche rilevanti."
    } else {
        "RISULTATO NO: completare e documentare le azioni indicate, modificare le risposte e ripetere il controllo."
    };

    format!(
        "GUARDIANO EU — REPORT COMPLETO DEL CONTROLLO AI ACT\n\n\
1. DATI DEL CONTROLLO\n\
ID controllo: {assessment_id}\n\
Uso previsto del sistema: {project_name}\n\
Ruolo rispetto al sistema: {role}\n\
Data del controllo: {}\n\
Versione Guardiano EU: {}\n\
Normativa: {regulation_version}\n\n\
2. RISULTATO\n\
RISULTATO: {}\n\
Tipo di situazione: {}\n\
Controlli richiesti già presenti: {}%\nAvviso scadenze: {}\n\n\
3. APPLICABILITÀ\n\
Presenza di un sistema di intelligenza artificiale: {}\n\
Uso o effetti nell'Unione europea: {}\n\
Ruolo indicato: {role}\n\n\
4. REGOLE E CONTROLLI DA RISPETTARE\n{}\n\n\
5. RISPOSTE ALLE {question_count} DOMANDE\n{}\n\n\
6. COSA MANCA\n{}\n\n\
7. DOCUMENTI E PROVE DA CONSERVARE\n{}\n\n\
8. COSA FARE\n{}\n\n\
9. CONCLUSIONE\n{}\n\n\
10. DATI DEL REPORT E FONTI\n\
Applicazione: Guardiano EU {}\n\
Regola di riferimento: {regulation_version}\n\
Fonti verificate: 26/07/2026\n\
Testo ufficiale: https://eur-lex.europa.eu/legal-content/IT/TXT/HTML/?uri=OJ:L_202401689\n\
Calendario ufficiale della Commissione europea: https://digital-strategy.ec.europa.eu/en/policies/regulatory-framework-ai\n\
Linee guida della Commissione europea sull'articolo 50: https://digital-strategy.ec.europa.eu/en/policies/guidelines-transparency-ai-generated-content\n\
Compliance Checker ufficiale: https://ai-act-service-desk.ec.europa.eu/it/controllo-di-conformita-della-legge-ue-sullia\n\
Risorse ufficiali AI Act: https://ai-act-service-desk.ec.europa.eu/en/resources\n\
Code of Practice e adesione volontaria: https://digital-strategy.ec.europa.eu/en/faqs/signing-code-practice-transparency-ai-generated-content\n\
Digital Omnibus sull'IA — Regolamento (UE) 2026/1744: https://eur-lex.europa.eu/eli/reg/2026/1744/oj\n\
Metodo: il risultato è calcolato dalle risposte con regole fisse; nessun dato viene inviato fuori dal computer.\n\
Nota: il report documenta il controllo, ma non rende automaticamente il sistema conforme. Devi completare e conservare anche le azioni e le prove indicate. Non è una certificazione, un parere legale o una decisione di un'autorità.\n\n\
MCProjectLab",
        format_utc_timestamp(timestamp),
        DISPLAY_VERSION,
        if outcome.operational_yes { "SÌ" } else { "NO" },
        plain_classification(&outcome.classification),
        outcome.coverage,
        deadline_note,
       if yes("is_ai") { "SÌ" } else { "NO" },
        if yes("eu_market") { "SÌ" } else { "NO" },
        obligations.join("\n"),
        responses,
        gaps.join("\n"),
        evidence,
        action_plan,
        conclusion,
        DISPLAY_VERSION,
        regulation_version = REGULATION_VERSION,
        question_count = modules::ai_act::QUESTIONS.len(),
    )
}

fn first_answer_inconsistency(answers: &HashMap<String, bool>) -> Option<(usize, String)> {
    let yes = |id: &str| answers.get(id).copied().unwrap_or(false);
    let question_index = |id: &str| {
        modules::ai_act::QUESTIONS
            .iter()
            .position(|question| question.id == id)
            .unwrap_or(0)
    };

    if !yes("is_ai")
        && modules::ai_act::QUESTIONS
            .iter()
            .skip(2)
            .any(|question| yes(question.id))
    {
        return Some((
            question_index("is_ai"),
            "alla domanda 2 hai risposto NO, ma almeno una risposta successiva descrive un sistema di intelligenza artificiale.".into(),
        ));
    }
    if yes("deepfake") && !yes("generated_content") {
        return Some((
            question_index("generated_content"),
            "hai indicato la presenza di deepfake, ma hai risposto NO alla generazione o modifica di contenuti.".into(),
        ));
    }
    if yes("non_consensual_intimate_content") && !yes("generated_content") {
        return Some((
            question_index("generated_content"),
            "hai indicato contenuti intimi non consensuali o materiale di abuso sessuale su minori, ma hai risposto NO alla generazione o modifica di contenuti.".into(),
        ));
    }
    if yes("preexisting_generated_system") && !yes("generated_content") {
        return Some((
            question_index("generated_content"),
            "hai indicato un sistema generativo già esistente prima del 2 agosto 2026, ma hai risposto NO alla generazione o modifica di contenuti.".into(),
        ));
    }
    if yes("public_interest_text") && !yes("generated_content") {
        return Some((
            question_index("generated_content"),
            "hai indicato testi generati su temi di interesse pubblico, ma hai risposto NO alla generazione o modifica di contenuti.".into(),
        ));
    }
    if (yes("public_interest_review") || yes("editorial_responsibility"))
        && !yes("public_interest_text")
    {
        return Some((
            question_index("public_interest_text"),
            "hai indicato revisione o responsabilità editoriale per un testo di interesse pubblico, ma hai risposto NO alla presenza di quel testo.".into(),
        ));
    }
    if yes("profiles_people")
        && ![
            "high_biometric",
            "high_infrastructure",
            "high_education",
            "high_employment",
            "high_services",
            "high_law",
            "high_migration",
            "high_justice",
        ]
        .iter()
        .any(|id| yes(id))
    {
        return Some((
            question_index("profiles_people"),
            "hai indicato profilazione in un ambito ad alto rischio, ma nessun ambito ad alto rischio è stato selezionato.".into(),
        ));
    }
    None
}

fn plain_classification(value: &str) -> &str {
    match value {
        "APPLICABILITÀ DA VERIFICARE" => "Applicabilità da verificare",
        "POTENZIALE PRATICA VIETATA" => {
            "Attenzione: dalle risposte risulta un uso che può essere vietato"
        }
        "FORNITORE DI MODELLO GPAI — VERIFICA CAPO V" => {
            "Obblighi per modello GPAI da verificare"
        }
        "POTENZIALE ALTO RISCHIO" => "Possibile rischio alto",
        "OBBLIGHI DI TRASPARENZA POTENZIALI" => "Informazioni alle persone da verificare",
        "RISCHIO MINIMO O LIMITATO" => "Rischio minimo o limitato",
        _ => value,
    }
}

fn plain_verdict(value: &str) -> &str {
    match value {
        "CONSENTITO" => "Operazione consentita",
        "ATTENZIONE" => "Operazione da verificare",
        "BLOCCARE" => "Operazione bloccata",
        _ => value,
    }
}

fn format_utc_timestamp(timestamp: u64) -> String {
    let seconds_per_day = 86_400_u64;
    let days = (timestamp / seconds_per_day) as i64;
    let day_seconds = timestamp % seconds_per_day;
    let hour = day_seconds / 3_600;
    let minute = (day_seconds % 3_600) / 60;

    let shifted = days + 719_468;
    let era = if shifted >= 0 {
        shifted
    } else {
        shifted - 146_096
    } / 146_097;
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    if month <= 2 {
        year += 1;
    }
    format!("{day:02}/{month:02}/{year:04} {hour:02}:{minute:02} UTC")
}
fn refresh_question(ui: &MainWindow, data: &Runtime) {
    let index = data
        .current_question
        .min(modules::ai_act::QUESTIONS.len() - 1);
    let question = &modules::ai_act::QUESTIONS[index];
    ui.set_question_number((index + 1) as i32);
    ui.set_question_total(modules::ai_act::QUESTIONS.len() as i32);
    ui.set_question_section(question.section.into());
    ui.set_question_reference(question.reference.into());
    ui.set_question_text(question.text.into());
    ui.set_question_help(modules::ai_act::help_for(question.id).into());
    match data.answers.get(question.id) {
        Some(answer) => {
            ui.set_question_answered(true);
            ui.set_question_answer(*answer);
        }
        None => {
            ui.set_question_answered(false);
            ui.set_question_answer(false);
        }
    }
}
fn refresh_ui(ui: &MainWindow, data: &Runtime) {
    refresh_question(ui, data);
    ui.set_project_count(data.state.projects.len() as i32);
    ui.set_assessment_count(data.state.assessments.len() as i32);
    ui.set_event_count(data.state.events.len() as i32);

    let blocked = data
        .state
        .events
        .iter()
        .filter(|event| event.verdict == "BLOCCARE")
        .count();
    ui.set_blocked_count(blocked as i32);

    ui.set_monitoring(data.state.settings.monitoring);
    let now = storage::now();
    ui.set_deadline_status(modules::ai_act::deadline_status(now).into());
    ui.set_deadline_reached(modules::ai_act::deadline_reached(now));

    ui.set_last_assessment(
        data.state
            .assessments
            .last()
            .map(|assessment| {
                format!(
                    "{} — RISULTATO {} — protezioni presenti secondo le risposte {}%",
                    plain_classification(&assessment.classification),
                    if assessment.operational_yes {
                        "SÌ"
                    } else {
                        "NO"
                    },
                    assessment.evidence_coverage
                )
            })
            .unwrap_or_else(|| "Nessun controllo eseguito.".to_string())
            .into(),
    );
    ui.set_event_register(format_event_register(&data.state.events).into());
    ui.set_assessment_register(format_assessment_register(&data.state.assessments).into());
    ui.set_summary_report(data.summary_report.clone().into());
    ui.set_rejection_log(data.rejection_log.clone().into());
}

fn format_rejection_log(lines: Vec<String>) -> String {
    if lines.is_empty() {
        "Nessun file rifiutato.".into()
    } else {
        lines.join("\n")
    }
}

fn format_event_register(events: &[EventRecord]) -> String {
    if events.is_empty() {
        return "Nessuna operazione registrata.".into();
    }
    events
        .iter()
        .rev()
        .take(100)
        .map(|event| {
            format!(
                "{} | {} | RISULTATO {} ({})",
                event.occurred_at,
                fallback(&event.input.system),
                if event.operational_yes { "SÌ" } else { "NO" },
                plain_verdict(&event.verdict)
            )
        })
        .collect::<Vec<_>>()
        .join(
            "
",
        )
}

fn format_assessment_register(assessments: &[Assessment]) -> String {
    if assessments.is_empty() {
        return "Nessun controllo registrato.".into();
    }
    assessments
        .iter()
        .rev()
        .take(100)
        .map(|assessment| {
            format!(
                "{} | {} | {} | RISULTATO {} | protezioni presenti secondo le risposte {}%",
                assessment.created_at,
                fallback(&assessment.project_name),
                plain_classification(&assessment.classification),
                if assessment.operational_yes {
                    "SÌ"
                } else {
                    "NO"
                },
                assessment.evidence_coverage
            )
        })
        .collect::<Vec<_>>()
        .join(
            "
",
        )
}

fn fallback(value: &str) -> &str {
    if value.trim().is_empty() {
        "n.d."
    } else {
        value
    }
}

fn trim_events(events: &mut Vec<EventRecord>) {
    if events.len() > 5000 {
        events.drain(0..events.len() - 5000);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_has_ai_act_and_future_modules() {
        assert_eq!(modules::active_module().id, "ai-act");
        assert!(modules::REGISTRY.len() >= 4);
        assert!(modules::REGISTRY.iter().any(|item| item.id == "gdpr"));
    }

    #[test]
    fn event_register_is_synthetic() {
        let events = vec![EventRecord {
            occurred_at: 1,
            input: EventInput {
                system: "p".into(),
                ..EventInput::default()
            },
            verdict: "CONSENTITO".into(),
            operational_yes: true,
            ..EventRecord::default()
        }];
        assert!(format_event_register(&events).contains("RISULTATO SÌ"));
    }

    #[test]
    fn rejection_log_has_an_empty_state_and_reasons() {
        assert_eq!(format_rejection_log(Vec::new()), "Nessun file rifiutato.");
        let log = format_rejection_log(vec!["evento.json — campo non valido".into()]);
        assert!(log.contains("evento.json"));
        assert!(log.contains("campo non valido"));
    }

    #[test]
    fn full_report_contains_required_sections_and_people() {
        let answers = modules::ai_act::QUESTIONS
            .iter()
            .map(|question| (question.id.to_string(), false))
            .collect::<HashMap<_, _>>();
        let outcome = modules::ai_act::assess_at(&answers, "Utilizzatore", 1_784_000_000);
        let report = build_full_assessment_report(
            "GEU-TEST-0001",
            "Assistente clienti",
            "Utilizzatore",
            1_784_000_000,
            &answers,
            &outcome,
        );
        for section in [
            "1. DATI DEL CONTROLLO",
            "4. REGOLE E CONTROLLI DA RISPETTARE",
            "5. RISPOSTE ALLE 40 DOMANDE",
            "7. DOCUMENTI E PROVE DA CONSERVARE",
            "8. COSA FARE",
            "10. DATI DEL REPORT E FONTI",
            "MCProjectLab",
        ] {
            assert!(report.contains(section), "sezione mancante: {section}");
        }
        println!("REPORT_PREVIEW_START\n{report}\nREPORT_PREVIEW_END");
        if let Ok(path) = std::env::var("GUARDIANO_REPORT_PREVIEW") {
            std::fs::write(path, &report).expect("scrittura anteprima report");
        }
        assert!(!report.contains("Compilatore:"));
    }

    #[test]
    fn out_of_scope_report_ignores_later_random_answers() {
        let mut answers = modules::ai_act::QUESTIONS
            .iter()
            .map(|question| (question.id.to_string(), true))
            .collect::<HashMap<_, _>>();
        answers.insert("is_ai".into(), false);
        let outcome = modules::ai_act::assess_at(&answers, "Fornitore", 1_784_000_000);
        let report = build_full_assessment_report(
            "GEU-TEST-SCOPE",
            "Chatbot o assistente virtuale",
            "Fornitore",
            1_784_000_000,
            &answers,
            &outcome,
        );
        assert!(report.contains("Applicabilità da verificare"));
        assert!(report.contains("Non valutabile finché l'applicabilità"));
        assert!(!report.contains("INDICATORE CRITICO"));
        assert!(!report.contains("Sospendere e verificare"));
        assert!(!report.contains("Obblighi del fornitore di modello GPAI"));
        assert!(!report.contains("3. [Art. 4]"));
    }

    #[test]
    fn inconsistent_answers_are_detected_before_saving() {
        let mut answers = modules::ai_act::QUESTIONS
            .iter()
            .map(|question| (question.id.to_string(), false))
            .collect::<HashMap<_, _>>();
        answers.insert("chatbot".into(), true);
        let inconsistency = first_answer_inconsistency(&answers).expect("incongruenza attesa");
        assert_eq!(inconsistency.0, 1);
        assert!(inconsistency.1.contains("domanda 2"));
    }

    #[test]
    fn report_exports_are_valid_rtf_and_pdf_documents() {
        let report = "GUARDIANO EU — REPORT COMPLETO\n\n1. DATI DEL CONTROLLO\nRISULTATO: SÌ\n\nMCProjectLab";
        let rtf = report_as_rtf(report);
        let pdf = report_as_pdf(report);
        let html = report_as_html(report);
        assert!(rtf.starts_with("{\\rtf1"));
        assert!(rtf.contains("\\u204?"));
        assert!(pdf.starts_with(b"%PDF-1.4"));
        assert!(pdf.ends_with(b"%%EOF\n"));
        assert!(html.contains("data:image/png;base64,"));
        assert!(html.contains("<header>"));
        assert!(html.contains("<footer>MCProjectLab</footer>"));
    }

    #[test]
    fn evidence_checklist_contains_statuses_and_article_50_proofs() {
        let mut assessment = Assessment {
            assessment_id: "GEU-TEST-50".into(),
            project_name: "Assistente virtuale".into(),
            role: "Fornitore".into(),
            report: "7. DOCUMENTI E PROVE DA CONSERVARE\nArt. 50 | MANCANTE — preparare e approvare | Informazione alle persone\nArt. 4 | PRESENTE SECONDO LE RISPOSTE — conservare il documento o la prova | Formazione\n\n8. COSA FARE\n1. Completare".into(),
            ..Assessment::default()
        };
        assessment.answers.insert("chatbot".into(), true);
        assessment.answers.insert("generated_content".into(), true);
        assessment
            .answers
            .insert("control_disclosure".into(), false);

        let checklist = build_evidence_checklist(&assessment);
        assert!(checklist.contains("[ ] MANCANTE"));
        assert!(checklist.contains("[ ] DA CONSERVARE"));
        assert!(checklist.contains("PROVE SPECIFICHE — ARTICOLO 50"));
        assert!(checklist.contains("primo contatto"));
        assert!(checklist.contains("per conto di chi agisce"));
        assert!(checklist.contains("marcatura leggibile dalle macchine"));
    }

    #[test]
    fn public_interest_exception_lists_both_required_proofs() {
        let mut assessment = Assessment {
            assessment_id: "GEU-TEST-PUBLIC".into(),
            project_name: "Testo di interesse pubblico".into(),
            role: "Utilizzatore".into(),
            report: "7. DOCUMENTI E PROVE DA CONSERVARE\nArt. 4 | PRESENTE SECONDO LE RISPOSTE — conservare il documento o la prova | Conoscenza\n\n8. COSA FARE\n1. Conservare".into(),
            ..Assessment::default()
        };
        for id in [
            "public_interest_text",
            "public_interest_review",
            "editorial_responsibility",
        ] {
            assessment.answers.insert(id.into(), true);
        }

        let checklist = build_evidence_checklist(&assessment);
        assert!(checklist.contains("revisione umana sostanziale"));
        assert!(checklist.contains("responsabilità editoriale finale"));
        assert!(!checklist.contains("Prova dell'etichetta del testo"));
    }
    #[test]
    fn navigation_buttons_open_expected_pages() {
        let ui = include_str!("../ui/app.slint");
        for (label, page) in [
            ("Home", 0),
            ("Controllo guidato", 1),
            ("Controlla operazione", 2),
            ("Controllo automatico", 3),
            ("Registro", 4),
            ("Normativa", 5),
            ("Guida", 6),
            ("Feedback", 7),
        ] {
            let button = format!("Button {{ text: \"{label}\"");
            let navigation = format!("root.navigate({page});");
            let line = ui
                .lines()
                .find(|line| line.contains(&button))
                .unwrap_or_else(|| panic!("pulsante mancante: {label}"));
            assert!(
                line.contains(&navigation),
                "il pulsante {label} non apre la pagina {page}"
            );
        }
        assert!(ui.contains(
            "Button { text: \"Avvia controllo guidato\"; clicked => { root.reset-assessment(); root.navigate(1); } }"
        ));
        assert!(
            ui.contains("Button { text: \"Controllo guidato\"; clicked => { root.navigate(1); } }")
        );
        assert!(ui.contains("root.export-event-report();"));
        assert!(ui.contains("root.export-connection-kit();"));
        assert!(include_str!("app.rs").contains("guardiano-eu-report-monitoraggio.txt"));
    }
}
