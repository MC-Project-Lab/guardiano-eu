use crate::core::models::AssessmentOutcome;
use std::collections::HashMap;

#[derive(Clone, Copy)]
pub struct QuestionDef {
    pub id: &'static str,
    pub section: &'static str,
    pub text: &'static str,
    pub reference: &'static str,
    pub control: bool,
    pub high_only: bool,
    pub transparency_only: bool,
}

const fn question(
    id: &'static str,
    section: &'static str,
    text: &'static str,
    reference: &'static str,
) -> QuestionDef {
    QuestionDef {
        id,
        section,
        text,
        reference,
        control: false,
        high_only: false,
        transparency_only: false,
    }
}

const fn control(
    id: &'static str,
    section: &'static str,
    text: &'static str,
    reference: &'static str,
    high_only: bool,
    transparency_only: bool,
) -> QuestionDef {
    QuestionDef {
        id,
        section,
        text,
        reference,
        control: true,
        high_only,
        transparency_only,
    }
}

pub const QUESTIONS: &[QuestionDef] = &[
    question("eu_market", "A. Applicabilità", "Il sistema è offerto o usato nell'UE oppure produce effetti su persone nell'UE?", "Art. 2"),
    question("is_ai", "A. Applicabilità", "Il prodotto usa un sistema di intelligenza artificiale?", "Art. 3"),
    control("control_literacy", "B. Obbligo base", "Sono state adottate misure adeguate per sviluppare una conoscenza sufficiente dell'intelligenza artificiale tra chi usa o gestisce il sistema?", "Art. 4, modificato dal Reg. (UE) 2026/1744", false, false),
    question("harmful_manipulation", "C. Pratiche vietate", "Usa tecniche manipolative o ingannevoli capaci di causare un danno significativo?", "Art. 5"),
    question("exploit_vulnerability", "C. Pratiche vietate", "Sfrutta vulnerabilità legate a età, disabilità o condizione economica causando un danno?", "Art. 5"),
    question("social_scoring", "C. Pratiche vietate", "Attribuisce un punteggio sociale con conseguenze non pertinenti o sproporzionate?", "Art. 5"),
    question("crime_prediction", "C. Pratiche vietate", "Predice il rischio individuale di reato solo da profilazione o tratti personali?", "Art. 5"),
    question("face_scraping", "C. Pratiche vietate", "Raccoglie senza limiti immagini dal web o da telecamere per il riconoscimento facciale?", "Art. 5"),
    question("emotion_work_school", "C. Pratiche vietate", "Riconosce emozioni sul lavoro o a scuola fuori dalle eccezioni previste?", "Art. 5"),
    question("protected_biometric", "C. Pratiche vietate", "Deduce categorie protette attraverso dati biometrici?", "Art. 5"),
    question("realtime_biometric", "C. Pratiche vietate", "Usa identificazione biometrica remota in tempo reale in spazi pubblici per finalità di polizia?", "Art. 5"),
    question("non_consensual_intimate_content", "C. Pratiche vietate", "Genera o modifica contenuti intimi non consensuali o materiale di abuso sessuale su minori?", "Art. 5, modificato dal Reg. (UE) 2026/1744"),
    question("regulated_product", "D. Alto rischio", "È un prodotto o componente di sicurezza UE soggetto a valutazione di terzi?", "Art. 6(1), Allegato I"),
    question("high_biometric", "D. Alto rischio", "È usato per biometria o categorizzazione biometrica nei casi dell'Allegato III?", "Art. 6, Allegato III"),
    question("high_infrastructure", "D. Alto rischio", "Gestisce infrastrutture critiche con possibili rischi per salute o sicurezza?", "Art. 6, Allegato III"),
    question("high_education", "D. Alto rischio", "Influenza accesso, ammissione, valutazione o percorso nell'istruzione?", "Art. 6, Allegato III"),
    question("high_employment", "D. Alto rischio", "Influenza assunzione, selezione, gestione o cessazione del lavoro?", "Art. 6, Allegato III"),
    question("high_services", "D. Alto rischio", "Determina accesso a servizi essenziali, credito, assicurazioni o prestazioni pubbliche?", "Art. 6, Allegato III"),
    question("high_law", "D. Alto rischio", "È destinato a forze dell'ordine nei casi dell'Allegato III?", "Art. 6, Allegato III"),
    question("high_migration", "D. Alto rischio", "È usato per migrazione, asilo o controllo delle frontiere?", "Art. 6, Allegato III"),
    question("high_justice", "D. Alto rischio", "Assiste amministrazione della giustizia o processi democratici?", "Art. 6, Allegato III"),
    question("profiles_people", "D. Alto rischio", "Profila persone in uno degli ambiti ad alto rischio?", "Art. 6(3)"),
    control("control_risk", "E. Controlli", "Esiste un processo documentato di gestione dei rischi?", "Art. 9", true, false),
    control("control_data", "E. Controlli", "I dati usati sono pertinenti, rappresentativi e gestiti correttamente?", "Artt. 10, 26", true, false),
    control("control_docs", "E. Controlli", "Documentazione tecnica e istruzioni sono aggiornate?", "Artt. 11, 13", true, false),
    control("control_logs", "E. Controlli", "Le attività rilevanti vengono registrate e conservate?", "Artt. 12, 19, 26", true, false),
    control("control_human", "E. Controlli", "È definita una supervisione umana effettiva?", "Artt. 14, 26", true, false),
    control("control_security", "E. Controlli", "Precisione, affidabilità e sicurezza informatica sono verificate?", "Art. 15", true, false),
    control("control_inventory", "E. Controlli", "Sistema, scopo, titolare e fornitori sono registrati?", "Artt. 16, 26, 49", false, false),
    control("control_incident", "E. Controlli", "Esiste una procedura per rischi, malfunzionamenti e incidenti?", "Artt. 20, 26, 73", true, false),
    question("chatbot", "F. Trasparenza", "Il sistema conversa direttamente con persone, come un assistente virtuale o un avatar?", "Art. 50(1)"),
    question("generated_content", "F. Trasparenza", "Genera o modifica audio, immagini, video o testo destinati a persone?", "Art. 50(2)"),
    question("preexisting_generated_system", "F. Trasparenza", "Il sistema che genera o modifica contenuti è stato immesso sul mercato o messo in servizio prima del 2 agosto 2026?", "Art. 111(4), modificato dal Reg. (UE) 2026/1744"),
    question("emotion_biometric_notice", "F. Trasparenza", "Usa riconoscimento delle emozioni o categorizzazione biometrica su persone?", "Art. 50(3)"),
    question("deepfake", "F. Trasparenza", "Genera o modifica immagini, audio o video che possono sembrare autentici, come i deepfake?", "Art. 50(4)"),
    question("public_interest_text", "F. Trasparenza", "Pubblica testi creati o modificati dall'intelligenza artificiale per informare il pubblico su temi di interesse pubblico?", "Art. 50(4)"),
    question("public_interest_review", "F. Trasparenza", "Il testo è stato sottoposto a revisione umana sostanziale oppure a un controllo editoriale effettivo?", "Art. 50(4)"),
    question("editorial_responsibility", "F. Trasparenza", "Una persona o un'organizzazione assume la responsabilità editoriale finale della pubblicazione?", "Art. 50(4)"),
    control("control_disclosure", "F. Trasparenza", "Sono presenti le informazioni, le etichette o le marcature richieste per questo utilizzo?", "Art. 50(1)-(5)", false, true),
    question("gpai_provider", "G. Modelli GPAI", "L'organizzazione sviluppa o immette sul mercato un modello GPAI?", "Capo V"),
];
const ORIGINAL_PROHIBITED: &[&str] = &[
    "harmful_manipulation",
    "exploit_vulnerability",
    "social_scoring",
    "crime_prediction",
    "face_scraping",
    "emotion_work_school",
    "protected_biometric",
    "realtime_biometric",
];

const PROHIBITED: &[&str] = &[
    "harmful_manipulation",
    "exploit_vulnerability",
    "social_scoring",
    "crime_prediction",
    "face_scraping",
    "emotion_work_school",
    "protected_biometric",
    "realtime_biometric",
    "non_consensual_intimate_content",
];

const HIGH_RISK: &[&str] = &[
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
];

const TRANSPARENCY: &[&str] = &[
    "chatbot",
    "generated_content",
    "emotion_biometric_notice",
    "deepfake",
    "public_interest_text",
];

const PROHIBITIONS_AND_LITERACY_TS: u64 = 1_738_454_400;
const GPAI_APPLICATION_TS: u64 = 1_754_092_800;
const GENERAL_APPLICATION_TS: u64 = 1_785_628_800;
const NEW_PROHIBITION_AND_MARKING_TRANSITION_TS: u64 = 1_796_169_600;
const ANNEX_III_HIGH_RISK_TS: u64 = 1_827_705_600;
const REGULATED_PRODUCT_HIGH_RISK_TS: u64 = 1_848_787_200;
const DAY_SECONDS: u64 = 86_400;

pub fn deadline_status(now: u64) -> String {
    if now < GENERAL_APPLICATION_TS {
        let days = (GENERAL_APPLICATION_TS - now).div_ceil(DAY_SECONDS);
        if days <= 30 {
            format!("SCADENZA AI ACT · 02/08/2026 — {days} giorni rimanenti")
        } else {
            format!("SCADENZA AI ACT · 02/08/2026 — {days} giorni rimanenti")
        }
    } else if now < GENERAL_APPLICATION_TS + DAY_SECONDS {
        "SCADENZA AI ACT · 02/08/2026 — oggi".to_string()
    } else {
        let days = (now - GENERAL_APPLICATION_TS) / DAY_SECONDS;
        format!("SCADENZA AI ACT · 02/08/2026 — superata da {days} giorni; verifica il profilo applicabile")
    }
}

pub fn deadline_reached(now: u64) -> bool {
    now >= GENERAL_APPLICATION_TS
}

pub fn help_for(id: &str) -> &'static str {
    match id {
        "eu_market" => "Rispondi SÌ se il sistema è venduto, usato o produce effetti su persone che si trovano nell'Unione europea.",
        "is_ai" => "Un sistema di intelligenza artificiale riceve dati e produce contenuti, previsioni, consigli o decisioni con un certo grado di autonomia.",
        "control_literacy" => "Le misure devono essere adatte alle conoscenze delle persone, al contesto d'uso e ai possibili effetti del sistema. Possono comprendere formazione, istruzioni e aggiornamenti.",
        "harmful_manipulation" => "Riguarda tecniche che alterano il comportamento di una persona in modo ingannevole e possono provocare un danno significativo.",
        "exploit_vulnerability" => "Riguarda lo sfruttamento di fragilità dovute, per esempio, a età, disabilità o condizione economica.",
        "social_scoring" => "È una valutazione complessiva della persona usata per attribuire trattamenti sfavorevoli non pertinenti o sproporzionati.",
        "crime_prediction" => "Riguarda la previsione del rischio che una persona commetta un reato basata soltanto su profilo o caratteristiche personali.",
        "face_scraping" => "È la raccolta massiva e indiscriminata di immagini da internet o videosorveglianza per creare archivi di volti.",
        "emotion_work_school" => "È il riconoscimento automatico delle emozioni di lavoratori o studenti, salvo specifiche eccezioni.",
        "protected_biometric" => "È l'uso di caratteristiche biometriche per dedurre dati sensibili, come origine etnica, opinioni o orientamento.",
        "realtime_biometric" => "È l'identificazione a distanza e in tempo reale di persone presenti in spazi accessibili al pubblico.",
        "non_consensual_intimate_content" => "Il divieto riguarda sistemi progettati per creare o modificare materiale intimo senza il consenso della persona rappresentata oppure materiale di abuso sessuale su minori. Si applica dal 2 dicembre 2026.",
        "regulated_product" => "Esempi: dispositivo medico, macchina o altro prodotto regolato in cui l'intelligenza artificiale è un componente di sicurezza e serve una valutazione esterna.",
        "high_biometric" => "Riguarda sistemi biometrici usati per identificare o categorizzare persone nei casi indicati dall'Allegato III.",
        "high_infrastructure" => "Esempi: energia, acqua, traffico o altre infrastrutture essenziali in cui un errore può mettere a rischio salute o sicurezza.",
        "high_education" => "Include ammissione, valutazione, orientamento o decisioni che incidono sul percorso scolastico o formativo.",
        "high_employment" => "Include selezione del personale, promozioni, assegnazione dei compiti, controllo delle prestazioni o licenziamento.",
        "high_services" => "Include decisioni su credito, assicurazioni, prestazioni pubbliche o altri servizi essenziali.",
        "high_law" => "Riguarda gli impieghi dell'intelligenza artificiale da parte delle forze dell'ordine previsti dall'Allegato III.",
        "high_migration" => "Include valutazioni e decisioni relative a visti, asilo, migrazione e controllo delle frontiere.",
        "high_justice" => "Include assistenza a giudici o autorità nell'interpretazione dei fatti e del diritto o influenza sui processi democratici.",
        "profiles_people" => "Profilare significa analizzare dati personali per valutare o prevedere comportamento, affidabilità, preferenze o prestazioni.",
        "control_risk" => "Deve esistere un processo scritto per identificare, valutare, ridurre e riesaminare i rischi del sistema.",
        "control_data" => "I dati usati devono essere adeguati allo scopo, controllati, documentati e privi di errori o distorsioni evitabili.",
        "control_docs" => "Devono esistere documenti aggiornati che descrivano funzionamento, limiti, uso corretto e responsabilità.",
        "control_logs" => "Il sistema deve conservare registrazioni utili a ricostruire operazioni, anomalie e decisioni rilevanti.",
        "control_human" => "Una persona competente deve poter comprendere, sorvegliare e, quando necessario, fermare o correggere il sistema.",
        "control_security" => "Prestazioni, resistenza agli errori e protezione da attacchi devono essere provate e documentate.",
        "control_inventory" => "Il sistema deve essere censito con nome, scopo, responsabile, fornitori e versione utilizzata.",
        "control_incident" => "Deve essere definito chi interviene, cosa registra e come si reagisce a errori, rischi o incidenti.",
        "chatbot" => "Rispondi SÌ quando il sistema svolge uno scambio diretto e reciproco con una persona. Non comprende i sistemi che lavorano soltanto in background o tra macchine.",
        "generated_content" => "Riguarda audio, immagini, video o testo creati o modificati dall'intelligenza artificiale ed esposti a persone. Il normale editing, il codice sorgente e alcuni usi interni possono essere esclusi.",
        "preexisting_generated_system" => "Rispondi SÌ soltanto se il sistema generativo era già stato immesso sul mercato o messo in servizio prima del 2 agosto 2026. La transizione riguarda soltanto gli obblighi di marcatura dell'articolo 50(2) e termina il 2 dicembre 2026.",
        "emotion_biometric_notice" => "Rispondi SÌ se persone sono esposte a sistemi che riconoscono emozioni o le inseriscono in categorie usando dati biometrici, anche dopo la raccolta dei dati.",
        "deepfake" => "È un'immagine, un audio o un video creato o modificato dall'intelligenza artificiale che assomiglia a persone, oggetti, luoghi, entità o eventi esistenti e può sembrare autentico.",
        "public_interest_text" => "Riguarda testi pubblicati per informare il pubblico su temi di interesse generale, come notizie, report o analisi.",
        "public_interest_review" => "La revisione deve riguardare il significato complessivo del testo. Non basta una semplice correzione ortografica, grammaticale o formale.",
        "editorial_responsibility" => "Una persona o un'organizzazione deve avere il potere e la responsabilità finale di approvare, modificare o respingere la pubblicazione.",
        "control_disclosure" => "Per i fornitori può servire informare sull'interazione e applicare marcature leggibili dalle macchine. Per chi usa il sistema professionalmente può servire informare le persone o etichettare deepfake e determinati testi di interesse pubblico.",
        "gpai_provider" => "GPAI significa General-Purpose AI: un modello capace di svolgere molti compiti diversi e integrabile in numerosi prodotti o sistemi.",
        _ => "Rispondi in base al funzionamento reale e ai documenti disponibili.",
    }
}
pub fn assess(answers: &HashMap<String, bool>, role: &str) -> AssessmentOutcome {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default();
    assess_at(answers, role, now)
}

pub fn public_interest_exception(answers: &HashMap<String, bool>) -> bool {
    let yes = |id: &str| answers.get(id).copied().unwrap_or(false);
    yes("public_interest_text") && yes("public_interest_review") && yes("editorial_responsibility")
}

pub fn disclosure_required(answers: &HashMap<String, bool>, role: &str) -> bool {
    let yes = |id: &str| answers.get(id).copied().unwrap_or(false);
    match role {
        "Fornitore" => yes("chatbot") || yes("generated_content"),
        "Utilizzatore" => {
            yes("emotion_biometric_notice")
                || yes("deepfake")
                || (yes("public_interest_text") && !public_interest_exception(answers))
        }
        _ => false,
    }
}

pub fn compliance_alert(answers: &HashMap<String, bool>, role: &str, now: u64) -> Option<String> {
    let yes = |id: &str| answers.get(id).copied().unwrap_or(false);
    if !yes("is_ai") || !yes("eu_market") {
        return None;
    }

    let mut expired_terms = Vec::new();
    if now >= PROHIBITIONS_AND_LITERACY_TS && ORIGINAL_PROHIBITED.iter().any(|id| yes(id)) {
        expired_terms.push("pratiche vietate, applicabili dal 02/02/2025");
    }
    if now >= NEW_PROHIBITION_AND_MARKING_TRANSITION_TS && yes("non_consensual_intimate_content") {
        expired_terms.push("divieto relativo a contenuti intimi non consensuali o materiale di abuso sessuale su minori, applicabile dal 02/12/2026");
    }
    if now >= PROHIBITIONS_AND_LITERACY_TS && !yes("control_literacy") {
        expired_terms.push("misure per sviluppare una conoscenza sufficiente dell'intelligenza artificiale, applicabili dal 02/02/2025");
    }
    if now >= GPAI_APPLICATION_TS && yes("gpai_provider") {
        expired_terms.push("obblighi GPAI, applicabili dal 02/08/2025");
    }

    let deployer_disclosure = yes("emotion_biometric_notice")
        || yes("deepfake")
        || (yes("public_interest_text") && !public_interest_exception(answers));
    let immediate_transparency = match role {
        "Fornitore" => yes("chatbot"),
        "Utilizzatore" => deployer_disclosure,
        _ => false,
    };
    let generated_marking_immediate =
        role == "Fornitore" && yes("generated_content") && !yes("preexisting_generated_system");
    if now >= GENERAL_APPLICATION_TS
        && (!yes("control_inventory")
            || ((immediate_transparency || generated_marking_immediate)
                && !yes("control_disclosure")))
    {
        expired_terms.push("obblighi generali o di informazione, applicabili dal 02/08/2026");
    }
    if now >= NEW_PROHIBITION_AND_MARKING_TRANSITION_TS
        && role == "Fornitore"
        && yes("generated_content")
        && yes("preexisting_generated_system")
        && !yes("control_disclosure")
    {
        expired_terms.push("obbligo di marcatura per il sistema generativo già esistente, applicabile dal 02/12/2026");
    }

    let high_controls_missing = [
        "control_risk",
        "control_data",
        "control_docs",
        "control_logs",
        "control_human",
        "control_security",
        "control_incident",
    ]
    .iter()
    .any(|id| !yes(id));
    let annex_iii = HIGH_RISK
        .iter()
        .filter(|id| **id != "regulated_product")
        .any(|id| yes(id));
    if annex_iii && high_controls_missing && now >= ANNEX_III_HIGH_RISK_TS {
        expired_terms
            .push("obblighi ad alto rischio dell'Allegato III, applicabili dal 02/12/2027");
    }
    if yes("regulated_product") && high_controls_missing && now >= REGULATED_PRODUCT_HIGH_RISK_TS {
        expired_terms
            .push("obblighi per prodotti regolati ad alto rischio, applicabili dal 02/08/2028");
    }

    if expired_terms.is_empty() {
        None
    } else {
        Some(format!(
            "AVVISO INTERNO: POTENZIALE NON CONFORMITÀ — {}. Verificare prima di procedere.",
            expired_terms.join("; ")
        ))
    }
}

pub fn assess_at(answers: &HashMap<String, bool>, role: &str, now: u64) -> AssessmentOutcome {
    let mut outcome = assess_core(answers, role);
    if let Some(alert) = compliance_alert(answers, role, now) {
        outcome.report.push_str("\n");
        outcome.report.push_str(&alert);
    }
    outcome.report.push_str("\n\nMCProjectLab");
    outcome
}

fn assess_core(answers: &HashMap<String, bool>, role: &str) -> AssessmentOutcome {
    let yes = |id: &str| answers.get(id).copied().unwrap_or(false);

    if !yes("is_ai") || !yes("eu_market") {
        return AssessmentOutcome {
            classification: "APPLICABILITÀ DA VERIFICARE".into(),
            operational_yes: false,
            coverage: 0,
            report: "RISULTATO: NO
Tipo di situazione: applicabilità da verificare
Motivo: non è confermato che si tratti di un sistema di intelligenza artificiale usato nell'Unione europea o con effetti su persone nell'Unione europea.
COSA FARE:
1. Verificare applicabilità, soggetti ed effetti prima di procedere.
Riferimento: artt. 2-3 AI Act
COME ADEGUARSI ADESSO:
1. Assegnare a una persona interna la verifica iniziale.
2. Raccogliere descrizione tecnica, utilizzi, utenti, fornitori e paesi coinvolti.
3. Non considerare concluso il controllo finché non è chiaro se l'AI Act si applica.
4. Correggere le risposte sulla base dei documenti raccolti e ripetere il controllo.
5. Esportare il report e conservarlo nel fascicolo del sistema."
                .into(),
        };
    }

    let prohibited = PROHIBITED.iter().any(|id| yes(id));
    let high = HIGH_RISK.iter().any(|id| yes(id));
    let transparency = TRANSPARENCY.iter().any(|id| yes(id));
    let disclosure_required = disclosure_required(answers, role);
    let gpai = yes("gpai_provider");

    let classification = if prohibited {
        "POTENZIALE PRATICA VIETATA"
    } else if gpai {
        "FORNITORE DI MODELLO GPAI — VERIFICA CAPO V"
    } else if high {
        "POTENZIALE ALTO RISCHIO"
    } else if transparency {
        "OBBLIGHI DI TRASPARENZA POTENZIALI"
    } else {
        "RISCHIO MINIMO O LIMITATO"
    };

    let required: Vec<&QuestionDef> = QUESTIONS
        .iter()
        .filter(|item| {
            item.control
                && (!item.high_only || high)
                && (!item.transparency_only || disclosure_required)
        })
        .collect();
    let covered = required.iter().filter(|item| yes(item.id)).count();
    let coverage = if required.is_empty() {
        0
    } else {
        ((covered * 100 + required.len() / 2) / required.len()) as u8
    };
    let missing: Vec<&QuestionDef> = required
        .iter()
        .copied()
        .filter(|item| !yes(item.id))
        .collect();
    let operational_yes = !prohibited && !gpai && missing.is_empty();

    let reason = if prohibited {
        "rilevato almeno un indicatore dell'art. 5"
    } else if gpai {
        "il profilo di fornitore GPAI richiede una verifica dedicata degli obblighi del Capo V"
    } else if !missing.is_empty() {
        "mancano controlli richiesti dal profilo rilevato"
    } else if high {
        "profilo potenzialmente ad alto rischio con controlli dichiarati presenti"
    } else if transparency {
        "obblighi di trasparenza individuati e controllo dichiarato presente"
    } else {
        "nessun blocco rilevato dalle risposte fornite"
    };
    let mut action_items = Vec::new();
    if prohibited {
        action_items
            .push("Sospendere il caso d'uso e sottoporlo a verifica qualificata".to_string());
    }
    if gpai {
        action_items.push("Verificare documentazione tecnica, politica sul diritto d'autore, sintesi dei contenuti di addestramento ed eventuali rischi sistemici [artt. 53-55]".to_string());
    }
    if disclosure_required {
        action_items.push("Applicare e documentare le misure di trasparenza richieste dall'articolo 50. L'adesione al Code of Practice è volontaria e va valutata separatamente".to_string());
    }
    if public_interest_exception(answers) {
        action_items.push("Conservare la prova della revisione umana sostanziale o del controllo editoriale effettivo e della responsabilità editoriale finale [art. 50(4)]".to_string());
    }
    for item in &missing {
        action_items.push(format!(
            "Predisporre e documentare: {} [{}]",
            item.text, item.reference
        ));
    }
    if action_items.is_empty() {
        action_items.push("Completare le azioni indicate, conservare documenti e prove e ripetere il controllo a ogni modifica".to_string());
    }
    let actions = action_items
        .iter()
        .enumerate()
        .map(|(index, item)| format!("{}. {}", index + 1, item))
        .collect::<Vec<_>>()
        .join("\n");
    let role_line = match role {
        "Fornitore" => "Ruolo: fornitore — verificare artt. 16-21",
        "Utilizzatore" => "Ruolo: utilizzatore/deployer — verificare art. 26",
        _ => "Ruolo: da definire",
    };
    let proceed_step = if operational_yes {
        "3. Procedere mantenendo i controlli attivi e riesaminare il sistema a ogni modifica."
    } else {
        "3. Non considerare completato il percorso di adeguamento finché le azioni operative non sono state documentate."
    };

    AssessmentOutcome {
        classification: classification.into(),
        operational_yes,
        coverage,
        report: format!(
            "RISULTATO: {}
Tipo di situazione: {classification}
Motivo: {reason}.
COSA FARE:
{actions}
Protezioni richieste dichiarate presenti: {coverage}% (non è un punteggio di conformità)
{role_line}
COME ADEGUARSI ADESSO:
1. Assegnare un responsabile interno a ogni azione operativa.
2. Preparare e conservare i documenti che dimostrano il controllo.
{proceed_step}
4. Dopo gli interventi, usare Modifica risposte e rianalizzare.
5. Esportare il report e approvarlo secondo le responsabilità aziendali.",
            if operational_yes { "SÌ" } else { "NO" }
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn selected(ids: &[&str]) -> HashMap<String, bool> {
        ids.iter().map(|id| ((*id).to_string(), true)).collect()
    }

    #[test]
    fn no_scope_is_no() {
        assert!(!assess(&HashMap::new(), "Altro").operational_yes);
    }

    #[test]
    fn prohibited_is_no() {
        let result = assess(
            &selected(&[
                "is_ai",
                "eu_market",
                "harmful_manipulation",
                "control_literacy",
                "control_inventory",
            ]),
            "Fornitore",
        );
        assert!(!result.operational_yes);
        assert_eq!(result.classification, "POTENZIALE PRATICA VIETATA");
    }

    #[test]
    fn new_intimate_content_prohibition_is_no() {
        let result = assess(
            &selected(&[
                "is_ai",
                "eu_market",
                "non_consensual_intimate_content",
                "control_literacy",
                "control_inventory",
            ]),
            "Fornitore",
        );
        assert!(!result.operational_yes);
        assert_eq!(result.classification, "POTENZIALE PRATICA VIETATA");
    }

    #[test]
    fn complete_minimal_is_yes() {
        let result = assess(
            &selected(&[
                "is_ai",
                "eu_market",
                "control_literacy",
                "control_inventory",
            ]),
            "Utilizzatore",
        );
        assert!(result.operational_yes);
        assert_eq!(result.coverage, 100);
    }

    #[test]
    fn high_risk_without_controls_is_no() {
        let result = assess(
            &selected(&[
                "is_ai",
                "eu_market",
                "high_employment",
                "control_literacy",
                "control_inventory",
            ]),
            "Fornitore",
        );
        assert!(!result.operational_yes);
        assert!(result.report.contains("COSA FARE:"));
        assert!(result.report.contains("[Art. 9]"));
        assert!(result.report.contains("COME ADEGUARSI ADESSO:"));
        assert!(result.report.contains("responsabile interno"));
    }

    #[test]
    fn deadline_counts_remaining_days() {
        assert_eq!(
            deadline_status(GENERAL_APPLICATION_TS - 17 * DAY_SECONDS),
            "SCADENZA AI ACT · 02/08/2026 — 17 giorni rimanenti"
        );
    }

    #[test]
    fn deadline_turns_red_from_due_date() {
        assert!(!deadline_reached(GENERAL_APPLICATION_TS - 1));
        assert!(deadline_reached(GENERAL_APPLICATION_TS));
        assert!(deadline_reached(GENERAL_APPLICATION_TS + DAY_SECONDS));
    }

    #[test]
    fn expired_deadline_adds_internal_alert_to_no_result() {
        let result = assess_at(
            &selected(&["is_ai", "eu_market"]),
            "Altro",
            GENERAL_APPLICATION_TS + DAY_SECONDS,
        );
        assert!(result.report.contains("POTENZIALE NON CONFORMITÀ"));
    }

    #[test]
    fn out_of_scope_never_gets_non_compliance_alert() {
        let result = assess_at(
            &HashMap::new(),
            "Altro",
            GENERAL_APPLICATION_TS + DAY_SECONDS,
        );
        assert!(!result.report.contains("POTENZIALE NON CONFORMITÀ"));
    }

    #[test]
    fn gpai_help_explains_the_term() {
        assert!(help_for("gpai_provider").contains("General-Purpose AI"));
    }

    #[test]
    fn gpai_provider_requires_chapter_five_verification() {
        let result = assess(
            &selected(&[
                "is_ai",
                "eu_market",
                "control_literacy",
                "control_inventory",
                "gpai_provider",
            ]),
            "Fornitore",
        );
        assert!(!result.operational_yes);
        assert!(result.classification.contains("GPAI"));
        assert!(result.report.contains("artt. 53-55"));
    }

    #[test]
    fn emotion_or_biometric_use_requires_transparency_control() {
        let result = assess(
            &selected(&[
                "is_ai",
                "eu_market",
                "control_literacy",
                "control_inventory",
                "emotion_biometric_notice",
            ]),
            "Utilizzatore",
        );
        assert!(!result.operational_yes);
        assert_eq!(result.classification, "OBBLIGHI DI TRASPARENZA POTENZIALI");
        assert!(result.report.contains("Art. 50(1)-(5)"));
    }
    #[test]
    fn public_interest_exception_requires_review_and_editorial_responsibility() {
        let complete_exception = selected(&[
            "is_ai",
            "eu_market",
            "control_literacy",
            "control_inventory",
            "generated_content",
            "public_interest_text",
            "public_interest_review",
            "editorial_responsibility",
        ]);
        let complete = assess(&complete_exception, "Utilizzatore");
        assert!(complete.operational_yes);
        assert!(public_interest_exception(&complete_exception));
        assert!(complete.report.contains("Conservare la prova"));

        let review_only = selected(&[
            "is_ai",
            "eu_market",
            "control_literacy",
            "control_inventory",
            "generated_content",
            "public_interest_text",
            "public_interest_review",
        ]);
        assert!(!assess(&review_only, "Utilizzatore").operational_yes);
        assert!(!public_interest_exception(&review_only));
    }

    #[test]
    fn article_50_obligations_follow_the_selected_role() {
        let answers = selected(&[
            "is_ai",
            "eu_market",
            "control_literacy",
            "control_inventory",
            "generated_content",
        ]);
        assert!(!assess(&answers, "Fornitore").operational_yes);
        assert!(assess(&answers, "Utilizzatore").operational_yes);
    }

    #[test]
    fn completed_public_interest_exception_has_no_disclosure_alert() {
        let answers = selected(&[
            "is_ai",
            "eu_market",
            "control_literacy",
            "control_inventory",
            "generated_content",
            "public_interest_text",
            "public_interest_review",
            "editorial_responsibility",
        ]);
        assert!(compliance_alert(
            &answers,
            "Utilizzatore",
            GENERAL_APPLICATION_TS + DAY_SECONDS,
        )
        .is_none());
    }
    #[test]
    fn compliance_alert_waits_for_annex_three_before_2027() {
        let answers = selected(&[
            "is_ai",
            "eu_market",
            "high_employment",
            "control_literacy",
            "control_inventory",
        ]);
        assert!(compliance_alert(
            &answers,
            "Utilizzatore",
            GENERAL_APPLICATION_TS + DAY_SECONDS
        )
        .is_none());
    }

    #[test]
    fn compliance_alert_flags_annex_three_after_2027() {
        let answers = selected(&[
            "is_ai",
            "eu_market",
            "high_employment",
            "control_literacy",
            "control_inventory",
        ]);
        let alert = compliance_alert(
            &answers,
            "Utilizzatore",
            ANNEX_III_HIGH_RISK_TS + DAY_SECONDS,
        )
        .expect("expected annex III alert");
        assert!(alert.contains("alto rischio"));
        assert!(alert.contains("02/12/2027"));
    }

    #[test]
    fn preexisting_generative_system_uses_marking_transition() {
        let answers = selected(&[
            "is_ai",
            "eu_market",
            "generated_content",
            "preexisting_generated_system",
            "control_literacy",
            "control_inventory",
        ]);
        assert!(
            compliance_alert(&answers, "Fornitore", GENERAL_APPLICATION_TS + DAY_SECONDS).is_none()
        );
        let alert = compliance_alert(
            &answers,
            "Fornitore",
            NEW_PROHIBITION_AND_MARKING_TRANSITION_TS + DAY_SECONDS,
        )
        .expect("expected marking alert after transition");
        assert!(alert.contains("02/12/2026"));
    }

    #[test]
    fn new_prohibition_alert_starts_on_december_2026() {
        let answers = selected(&[
            "is_ai",
            "eu_market",
            "non_consensual_intimate_content",
            "control_literacy",
            "control_inventory",
        ]);
        assert!(
            compliance_alert(&answers, "Fornitore", GENERAL_APPLICATION_TS + DAY_SECONDS).is_none()
        );
        let alert = compliance_alert(
            &answers,
            "Fornitore",
            NEW_PROHIBITION_AND_MARKING_TRANSITION_TS + DAY_SECONDS,
        )
        .expect("expected new prohibition alert");
        assert!(alert.contains("02/12/2026"));
    }

    #[test]
    fn compliance_alert_flags_regulated_product_after_2028() {
        let answers = selected(&[
            "is_ai",
            "eu_market",
            "regulated_product",
            "control_literacy",
            "control_inventory",
        ]);
        let alert = compliance_alert(
            &answers,
            "Fornitore",
            REGULATED_PRODUCT_HIGH_RISK_TS + DAY_SECONDS,
        )
        .expect("expected regulated-product alert");
        assert!(alert.contains("prodotti regolati"));
        assert!(alert.contains("02/08/2028"));
    }
}
