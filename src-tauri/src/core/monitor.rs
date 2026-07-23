use super::models::{EventInput, EventOutcome};

pub fn inspect(input: &EventInput) -> EventOutcome {
    let mut findings: Vec<(&str, &str, &str)> = Vec::new();

    if input.affects_person == Some(true) && input.human_oversight != Some(true) {
        findings.push((
            "high",
            "Decisione su una persona senza supervisione umana",
            "AI Act artt. 14 e 26",
        ));
    }
    if input.ai_interaction == Some(true) && input.disclosure == Some(false) {
        findings.push(("medium", "Interazione AI non dichiarata", "AI Act art. 50"));
    }
    if input.public_ai_content == Some(true) && input.labelled == Some(false) {
        findings.push((
            "high",
            "Contenuto AI pubblico non etichettato",
            "AI Act art. 50",
        ));
    }

    let rank = |severity: &str| match severity {
        "critical" => 4,
        "high" => 3,
        "medium" => 2,
        _ => 1,
    };
    findings.sort_by_key(|finding| std::cmp::Reverse(rank(finding.0)));

    let operational_yes = findings.is_empty();
    let severity = findings
        .first()
        .map(|item| item.0)
        .unwrap_or("low")
        .to_string();
    let verdict = if findings.iter().any(|item| item.0 == "critical") {
        "BLOCCARE"
    } else if findings.is_empty() {
        "CONSENTITO"
    } else {
        "ATTENZIONE"
    };
    let reasons: Vec<String> = findings
        .iter()
        .map(|item| format!("{} ({})", item.1, item.2))
        .collect();
    let reason = reasons
        .first()
        .cloned()
        .unwrap_or_else(|| "nessuna regola attiva violata".to_string());
    let action = if operational_yes {
        "salvare il controllo e procedere"
    } else if verdict == "BLOCCARE" {
        "non eseguire l'azione finché la causa non è risolta"
    } else {
        "verificare e correggere prima di procedere"
    };

    EventOutcome {
        verdict: verdict.into(),
        operational_yes,
        severity,
        reasons,
        report: format!(
            "RISULTATO: {}
DECISIONE: {}
Motivo: {reason}.
Azione: {action}.",
            if operational_yes { "SÌ" } else { "NO" },
            match verdict {
                "CONSENTITO" => "Operazione consentita",
                "ATTENZIONE" => "Operazione da verificare",
                "BLOCCARE" => "Operazione bloccata",
                _ => verdict,
            }
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_event_is_yes() {
        let input = EventInput::default();
        let result = inspect(&input);
        assert!(result.operational_yes);
        assert_eq!(result.verdict, "CONSENTITO");
    }

    #[test]
    fn missing_human_oversight_is_no() {
        let input = EventInput {
            affects_person: Some(true),
            human_oversight: Some(false),
            ..EventInput::default()
        };
        assert!(!inspect(&input).operational_yes);
    }
}
