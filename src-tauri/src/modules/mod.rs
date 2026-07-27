pub mod ai_act;

pub struct ModuleInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub version: &'static str,
    pub regulation: &'static str,
    pub published_on: Option<&'static str>,
    pub effective_on: Option<&'static str>,
    pub next_applicable_on: Option<&'static str>,
    pub verified_on: Option<&'static str>,
    pub enabled: bool,
}

pub const REGISTRY: &[ModuleInfo] = &[
    ModuleInfo {
        id: "ai-act",
        name: "AI Act",
        version: "1.00.02",
        regulation: "Regolamenti (UE) 2024/1689 e 2026/1744",
        published_on: Some("2024-07-12"),
        effective_on: Some("2024-08-01"),
        next_applicable_on: Some("2026-08-02"),
        verified_on: Some("2026-07-26"),
        enabled: true,
    },
    ModuleInfo {
        id: "gdpr",
        name: "GDPR",
        version: "non installato",
        regulation: "Regolamento (UE) 2016/679",
        published_on: None,
        effective_on: None,
        next_applicable_on: None,
        verified_on: None,
        enabled: false,
    },
    ModuleInfo {
        id: "nis2",
        name: "NIS2",
        version: "non installato",
        regulation: "Direttiva (UE) 2022/2555",
        published_on: None,
        effective_on: None,
        next_applicable_on: None,
        verified_on: None,
        enabled: false,
    },
    ModuleInfo {
        id: "cra",
        name: "Cyber Resilience Act",
        version: "non installato",
        regulation: "Regolamento (UE) 2024/2847",
        published_on: None,
        effective_on: None,
        next_applicable_on: None,
        verified_on: None,
        enabled: false,
    },
];

pub fn active_module() -> &'static ModuleInfo {
    REGISTRY
        .iter()
        .find(|module| module.enabled)
        .expect("deve esistere almeno un modulo attivo")
}
