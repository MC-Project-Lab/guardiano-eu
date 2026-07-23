use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub monitoring: bool,
    pub active_module: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Project {
    pub name: String,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Assessment {
    pub assessment_id: String,
    pub subject_name: String,
    pub project_name: String,
    pub role: String,
    pub compiler: String,
    pub responsible: String,
    pub participants: String,
    pub approver: String,
    pub created_at: u64,
    pub app_version: String,
    pub regulation_version: String,
    pub classification: String,
    pub operational_yes: bool,
    pub evidence_coverage: u8,
    pub answers: HashMap<String, bool>,
    pub report: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct EventInput {
    pub system: String,
    pub affects_person: Option<bool>,
    pub human_oversight: Option<bool>,
    pub ai_interaction: Option<bool>,
    pub disclosure: Option<bool>,
    pub public_ai_content: Option<bool>,
    pub labelled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct EventRecord {
    pub occurred_at: u64,
    pub source_file: String,
    pub input: EventInput,
    pub verdict: String,
    pub operational_yes: bool,
    pub severity: String,
    pub reasons: Vec<String>,
    pub report: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AppState {
    pub version: u8,
    pub settings: Settings,
    pub projects: Vec<Project>,
    pub assessments: Vec<Assessment>,
    pub events: Vec<EventRecord>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            version: 3,
            settings: Settings {
                monitoring: false,
                active_module: "ai-act".to_string(),
            },
            projects: Vec::new(),
            assessments: Vec::new(),
            events: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AssessmentOutcome {
    pub classification: String,
    pub operational_yes: bool,
    pub coverage: u8,
    pub report: String,
}

#[derive(Debug, Clone)]
pub struct EventOutcome {
    pub verdict: String,
    pub operational_yes: bool,
    pub severity: String,
    pub reasons: Vec<String>,
    pub report: String,
}
