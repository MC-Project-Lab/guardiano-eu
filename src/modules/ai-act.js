export const AI_ACT_MODULE = {
  id: "ai-act",
  name: "AI Act",
  version: "0.1.0",
  verifiedAt: "2026-07-16",
  regulation: "Regolamento (UE) 2024/1689",
  sources: [
    {
      label: "Testo del Regolamento",
      url: "https://eur-lex.europa.eu/eli/reg/2024/1689/oj?locale=it"
    },
    {
      label: "Quadro e calendario della Commissione europea",
      url: "https://digital-strategy.ec.europa.eu/en/policies/regulatory-framework-ai"
    },
    {
      label: "Guida pratica della Commissione europea",
      url: "https://digital-strategy.ec.europa.eu/en/faqs/navigating-ai-act"
    }
  ],
  timeline: [
    { date: "02/02/2025", text: "Pratiche vietate, definizioni e formazione sull'intelligenza artificiale applicabili." },
    { date: "02/08/2025", text: "Gestione e obblighi per i modelli GPAI applicabili." },
    { date: "02/08/2026", text: "Data generale di applicazione e obblighi di trasparenza dell'art. 50." },
    { date: "Variabile", text: "Le scadenze per alcuni sistemi ad alto rischio sono soggette al calendario normativo aggiornato." }
  ]
};

export const AI_ACT_QUESTIONS = [
  { id: "is_ai", section: "Applicabilità", label: "Il prodotto usa un sistema di intelligenza artificiale?", ref: "Art. 3" },
  { id: "eu_market", section: "Applicabilità", label: "Il sistema è offerto o utilizzato nell'Unione europea, oppure produce effetti su persone nell'UE?", ref: "Art. 2" },
  {
    id: "role", section: "Applicabilità", label: "Qual è il ruolo principale?", type: "select", ref: "Art. 3",
    options: [
      ["unknown", "Da definire"], ["provider", "Fornitore"], ["deployer", "Utilizzatore"],
      ["importer", "Importatore"], ["distributor", "Distributore"], ["product_manufacturer", "Fabbricante di prodotto"]
    ]
  },
  { id: "gpai_provider", section: "Applicabilità", label: "L'organizzazione sviluppa o immette sul mercato un modello di IA per finalità generali (GPAI)?", ref: "Capo V" },

  { id: "harmful_manipulation", section: "Pratiche vietate", label: "Usa tecniche manipolative o ingannevoli capaci di causare un danno significativo?", ref: "Art. 5" },
  { id: "exploit_vulnerability", section: "Pratiche vietate", label: "Sfrutta vulnerabilità legate a età, disabilità o situazione socio-economica causando un danno significativo?", ref: "Art. 5" },
  { id: "social_scoring", section: "Pratiche vietate", label: "Attribuisce un punteggio sociale con conseguenze sfavorevoli non pertinenti o sproporzionate?", ref: "Art. 5" },
  { id: "crime_prediction", section: "Pratiche vietate", label: "Predice il rischio individuale di reato basandosi esclusivamente su profilazione o tratti personali?", ref: "Art. 5" },
  { id: "face_scraping", section: "Pratiche vietate", label: "Raccoglie indiscriminatamente immagini dal web o da CCTV per creare banche dati di riconoscimento facciale?", ref: "Art. 5" },
  { id: "emotion_work_school", section: "Pratiche vietate", label: "Riconosce emozioni sul luogo di lavoro o negli istituti di istruzione, fuori dalle eccezioni previste?", ref: "Art. 5" },
  { id: "protected_biometric", section: "Pratiche vietate", label: "Deduce categorie protette attraverso dati biometrici?", ref: "Art. 5" },
  { id: "realtime_biometric", section: "Pratiche vietate", label: "Effettua identificazione biometrica remota in tempo reale in spazi pubblici per finalità di polizia?", ref: "Art. 5" },

  { id: "regulated_product", section: "Rischio alto", label: "È un prodotto o componente di sicurezza disciplinato dalla normativa di armonizzazione UE e soggetto a valutazione di terzi?", ref: "Art. 6(1), Allegato I" },
  { id: "high_biometric", section: "Rischio alto", label: "È usato per biometria o categorizzazione biometrica nei casi dell'Allegato III?", ref: "Art. 6, Allegato III" },
  { id: "high_infrastructure", section: "Rischio alto", label: "Gestisce o protegge infrastrutture critiche con possibili rischi per salute o sicurezza?", ref: "Art. 6, Allegato III" },
  { id: "high_education", section: "Rischio alto", label: "Influenza accesso, ammissione, valutazione o percorso nell'istruzione?", ref: "Art. 6, Allegato III" },
  { id: "high_employment", section: "Rischio alto", label: "Influenza assunzione, selezione, gestione o cessazione dei rapporti di lavoro?", ref: "Art. 6, Allegato III" },
  { id: "high_services", section: "Rischio alto", label: "Determina accesso a servizi essenziali, credito, assicurazioni o prestazioni pubbliche?", ref: "Art. 6, Allegato III" },
  { id: "high_law", section: "Rischio alto", label: "È destinato a forze dell'ordine nei casi dell'Allegato III?", ref: "Art. 6, Allegato III" },
  { id: "high_migration", section: "Rischio alto", label: "È usato per migrazione, asilo o controllo delle frontiere?", ref: "Art. 6, Allegato III" },
  { id: "high_justice", section: "Rischio alto", label: "Assiste amministrazione della giustizia o processi democratici?", ref: "Art. 6, Allegato III" },
  { id: "profiles_people", section: "Rischio alto", label: "Esegue profilazione di persone in uno degli ambiti ad alto rischio?", ref: "Art. 6(3)" },

  { id: "chatbot", section: "Trasparenza", label: "Interagisce direttamente con persone, per esempio come chatbot o assistente?", ref: "Art. 50" },
  { id: "generated_content", section: "Trasparenza", label: "Genera o manipola audio, immagini, video o testo?", ref: "Art. 50" },
  { id: "deepfake", section: "Trasparenza", label: "Genera o manipola contenuti assimilabili a deepfake?", ref: "Art. 50" },
  { id: "public_interest_text", section: "Trasparenza", label: "Pubblica testo generato o manipolato dall'AI per informare il pubblico su temi di interesse pubblico?", ref: "Art. 50" },

  { id: "control_literacy", section: "Controlli", label: "Esiste una formazione adeguata sull'intelligenza artificiale per chi usa il sistema?", ref: "Art. 4", control: true },
  { id: "control_inventory", section: "Controlli", label: "Il sistema, lo scopo, il titolare e i fornitori sono registrati?", ref: "Artt. 16, 26, 49", control: true },
  { id: "control_risk", section: "Controlli", label: "Esiste un processo documentato di gestione dei rischi?", ref: "Art. 9", control: true, highOnly: true },
  { id: "control_data", section: "Controlli", label: "I dati usati sono pertinenti, rappresentativi e gestiti correttamente?", ref: "Artt. 10, 26", control: true, highOnly: true },
  { id: "control_docs", section: "Controlli", label: "Sono disponibili documentazione tecnica e istruzioni d'uso aggiornate?", ref: "Artt. 11, 13", control: true, highOnly: true },
  { id: "control_logs", section: "Controlli", label: "Le attività rilevanti vengono registrate e conservate?", ref: "Artt. 12, 19, 26", control: true, highOnly: true },
  { id: "control_human", section: "Controlli", label: "È definita una supervisione umana effettiva con potere di intervento?", ref: "Artt. 14, 26", control: true, highOnly: true },
  { id: "control_security", section: "Controlli", label: "Accuratezza, robustezza e cybersicurezza sono verificate?", ref: "Art. 15", control: true, highOnly: true },
  { id: "control_incident", section: "Controlli", label: "Esiste una procedura per rischi, malfunzionamenti e incidenti gravi?", ref: "Artt. 20, 26, 73", control: true, highOnly: true },
  { id: "control_disclosure", section: "Controlli", label: "Le persone sono informate quando interagiscono con l'AI e i contenuti sono etichettati quando richiesto?", ref: "Art. 50", control: true, transparencyOnly: true }
];

export const PROHIBITED_IDS = [
  "harmful_manipulation", "exploit_vulnerability", "social_scoring", "crime_prediction",
  "face_scraping", "emotion_work_school", "protected_biometric", "realtime_biometric"
];

export const HIGH_RISK_IDS = [
  "regulated_product", "high_biometric", "high_infrastructure", "high_education", "high_employment",
  "high_services", "high_law", "high_migration", "high_justice", "profiles_people"
];

export const TRANSPARENCY_IDS = ["chatbot", "generated_content", "deepfake", "public_interest_text"];

export const MONITOR_RULES = [
  {
    id: "actor-missing", severity: "high", ref: "Identificazione",
    match: event => !clean(event.actor),
    title: "Autore dell'azione non identificato",
    action: "Associare l'evento a una persona, servizio o agente verificabile."
  },
  {
    id: "unauthorized", severity: "critical", ref: "Controllo accessi",
    match: event => event.authorized === false,
    title: "Azione non autorizzata",
    action: "Bloccare l'operazione e verificare identità, ruolo e autorizzazione."
  },
  {
    id: "sensitive-purpose", severity: "high", ref: "AI Act artt. 9-10 · GDPR",
    match: event => ["sensitive", "biometric", "health"].includes(event.dataCategory) && !clean(event.purpose),
    title: "Dati sensibili senza finalità dichiarata",
    action: "Definire finalità, necessità e regole applicabili prima del trattamento."
  },
  {
    id: "external-export", severity: "critical", ref: "Gestione dei dati",
    match: event => event.action === "export" && event.approvedDestination === false,
    title: "Esportazione verso destinazione non approvata",
    action: "Interrompere l'esportazione e approvare esplicitamente destinatario e trasferimento."
  },
  {
    id: "human-oversight", severity: "high", ref: "AI Act artt. 14 e 26",
    match: event => event.affectsPerson === true && event.humanOversight === false,
    title: "Decisione su una persona senza supervisione umana",
    action: "Sospendere l'esito automatico e assegnare una revisione umana effettiva."
  },
  {
    id: "interaction-disclosure", severity: "medium", ref: "AI Act art. 50",
    match: event => event.aiInteraction === true && event.disclosure === false,
    title: "Interazione AI non dichiarata",
    action: "Informare chiaramente la persona che sta interagendo con un sistema di intelligenza artificiale."
  },
  {
    id: "content-label", severity: "high", ref: "AI Act art. 50",
    match: event => event.publicAiContent === true && event.labelled === false,
    title: "Contenuto AI pubblico senza etichetta richiesta",
    action: "Applicare marcatura ed etichetta prima della pubblicazione."
  },
  {
    id: "destructive", severity: "critical", ref: "Conferma",
    match: event => ["delete", "purge"].includes(event.action) && event.confirmed === false,
    title: "Cancellazione senza conferma esplicita",
    action: "Bloccare e richiedere conferma nominativa con motivazione."
  }
];

function clean(value) {
  return typeof value === "string" && value.trim().length > 0;
}
