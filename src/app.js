import "./styles.css";
import { AI_ACT_MODULE, AI_ACT_QUESTIONS } from "./modules/ai-act.js";
import { assessAiAct } from "./core/assessment.js";
import { inspectEvent, parseInboxContent } from "./core/monitor.js";
import { consumeInbox, exportReport, getInboxPath, loadState, saveState } from "./core/storage.js";

const PRODUCT_NAME = "Guardiano EU";
const views = [
  ["dashboard", "Home"], ["assessment", "Controllo guidato"], ["monitor", "Monitoraggio"],
  ["register", "Registro"], ["modules", "Normativa"], ["guide", "Guida"]
];

let state = await loadState();
let currentView = "dashboard";
let inboxPath = await getInboxPath();
let pollBusy = false;

renderShell();
renderView();
setInterval(pollInbox, 2500);

function renderShell() {
  document.querySelector("#app").innerHTML = `
    <div class="shell">
      <aside class="sidebar">
        <div class="brand">
          <div class="brand-mark"><span class="shield">G</span><span>${PRODUCT_NAME.toUpperCase()}</span></div>
          <small>Controllo locale dei dati e delle regole.</small>
        </div>
        <nav class="nav">${views.map(([id, label]) => `<button data-view="${id}">${label}</button>`).join("")}</nav>
        <div class="side-status"><span class="status-dot"></span>Dati locali · nessun invio automatico</div>
      </aside>
      <main class="main" id="view"></main>
    </div>`;
  document.querySelectorAll("[data-view]").forEach(button => button.addEventListener("click", () => {
    currentView = button.dataset.view;
    renderView();
  }));
}

function renderView() {
  document.querySelectorAll("[data-view]").forEach(button => button.classList.toggle("active", button.dataset.view === currentView));
  const target = document.querySelector("#view");
  const renderers = { dashboard: dashboardView, assessment: assessmentView, monitor: monitorView, register: registerView, modules: modulesView, guide: guideView };
  target.innerHTML = renderers[currentView]();
  bindView();
}

function top(title, subtitle, action = "") {
  return `<header class="topbar"><div><div class="eyebrow">${AI_ACT_MODULE.regulation}</div><h1>${title}</h1><div class="muted">${subtitle}</div></div>${action}</header>`;
}

function dashboardView() {
  const last = state.assessments.at(-1);
  const blocked = state.events.filter(event => event.result?.blocked).length;
  const attention = state.events.filter(event => event.result?.verdict === "ATTENZIONE").length;
  return `${top("Controlli chiari. Risultati verificabili.", "Controllo guidato e verifica delle operazioni in un unico strumento locale.")}
    <section class="card hero"><div class="hero-content">
      <span class="pill good">Controllo AI Act disponibile</span>
      <h2 style="font-size:28px;margin-top:16px">Chi ha fatto cosa, su quali dati e contro quale regola.</h2>
      <p>${PRODUCT_NAME} trasforma le regole in controlli comprensibili, salva i risultati e indica cosa devono fare i progetti collegati.</p>
      <div class="actions"><button class="button primary" data-go="assessment">Avvia controllo guidato</button><button class="button" data-go="monitor">Apri monitoraggio</button></div>
    </div></section>
    <section class="grid cards">
      ${metric(state.projects.length, "Sistemi registrati")}
      ${metric(state.assessments.length, "Controlli salvati")}
      ${metric(state.events.length, "Operazioni controllate")}
      ${metric(blocked, "Operazioni bloccate", "severity-critical")}
    </section>
    <section class="grid two section">
      <div class="card"><h2>Ultimo controllo</h2>${last ? resultSummary(last.result) : `<div class="empty">Nessun controllo eseguito.</div>`}</div>
      <div class="card"><h2>Stato delle operazioni</h2>
        <div class="metric ${blocked ? "severity-critical" : "severity-low"}">${blocked ? "Intervento" : attention ? "Attenzione" : "Regolare"}</div>
        <p>${blocked} eventi da bloccare · ${attention} eventi da verificare.</p>
        <div class="notice">Una operazione viene bloccata realmente solo quando il progetto collegato rispetta la decisione di Guardiano EU.</div>
      </div>
    </section>`;
}

function assessmentView() {
  const sections = [...new Set(AI_ACT_QUESTIONS.map(question => question.section))];
  return `${top("Controllo guidato AI Act", "35 domande per capire quali regole si applicano, cosa manca e cosa fare.")}
    <form id="assessment-form">
      <div class="card"><div class="field"><label>Sistema o utilizzo da controllare</label><input type="text" name="projectName" required placeholder="Es. Assistente clienti"></div></div>
      ${sections.map(section => `<section class="card form-section"><h3>${section}</h3>${AI_ACT_QUESTIONS.filter(q => q.section === section).map(questionHtml).join("")}</section>`).join("")}
      <div class="actions"><button class="button primary" type="submit">Analizza e salva</button><button class="button" type="reset">Azzera risposte</button></div>
    </form><section id="assessment-result" class="section"></section>`;
}

function questionHtml(question) {
  if (question.type === "select") {
    return `<div class="question"><div class="question-label">${question.label}<span class="ref">${question.ref}</span></div><select name="${question.id}" required>${question.options.map(([value, label]) => `<option value="${value}">${label}</option>`).join("")}</select></div>`;
  }
  return `<div class="question"><div class="question-label">${question.label}<span class="ref">${question.ref}</span></div><div class="choice"><label><input required type="radio" name="${question.id}" value="yes">Sì</label><label><input required type="radio" name="${question.id}" value="no">No</label></div></div>`;
}

function monitorView() {
  const latest = state.events.slice(-5).reverse();
  return `${top("Controllo delle operazioni", "Controlla eventi manuali o file JSON depositati dai progetti collegati.")}
    <section class="card toggle-row">
      <div><h2>Controllo continuo</h2><div class="muted">Quando è attivo, la cartella inbox viene verificata ogni 2,5 secondi.</div></div>
      <button id="monitor-toggle" class="toggle ${state.settings.monitoring ? "on" : ""}" aria-label="Attiva monitoraggio"></button>
    </section>
    <section class="card section"><h2>Cartella di integrazione</h2><p>Ogni progetto può depositare un file <code>.json</code>. I file validi vengono elaborati e archiviati; quelli non validi sono separati in <code>rejected</code>.</p><div class="path">${escapeHtml(inboxPath)}</div></section>
    <section class="card section"><h2>Verifica un evento</h2><form id="event-form" class="form-grid">
      ${textField("actor", "Chi opera", "utente, servizio o agente")}
      ${textField("system", "Sistema/progetto", "nome del progetto")}
      ${selectField("action", "Azione", [["read","Lettura"],["update","Modifica"],["decision","Decisione"],["publish","Pubblicazione"],["export","Esportazione"],["delete","Cancellazione"],["purge","Cancellazione massiva"]])}
      ${selectField("dataCategory", "Categoria dati", [["normal","Ordinari"],["sensitive","Particolari/sensibili"],["biometric","Biometrici"],["health","Salute"]])}
      ${textField("purpose", "Finalità", "perché viene eseguita")}
      ${triField("authorized", "Azione autorizzata?")}
      ${triField("approvedDestination", "Destinazione approvata?")}
      ${triField("affectsPerson", "Influenza una persona?")}
      ${triField("humanOversight", "Supervisione umana?")}
      ${triField("aiInteraction", "Interazione con AI?")}
      ${triField("disclosure", "AI dichiarata all'utente?")}
      ${triField("publicAiContent", "Contenuto AI pubblico?")}
      ${triField("labelled", "Contenuto etichettato?")}
      ${triField("confirmed", "Operazione confermata?")}
      <div class="span-3"><button class="button primary" type="submit">Controlla evento</button></div>
    </form></section>
    <section id="event-result" class="section"></section>
    <section class="card section"><h2>Ultimi eventi</h2>${eventsTable(latest)}</section>`;
}

function registerView() {
  return `${top("Registro dei controlli", "Controlli e operazioni conservati sul computer.", `<button id="export-all" class="button">Esporta registro JSON</button>`)}
    <section class="card"><h2>Operazioni controllate</h2>${eventsTable(state.events.slice().reverse())}</section>
    <section class="card section"><h2>Controlli guidati</h2>${state.assessments.length ? `<table><thead><tr><th>Data</th><th>Progetto</th><th>Tipo di situazione</th><th>Controlli presenti</th></tr></thead><tbody>${state.assessments.slice().reverse().map(item => `<tr><td>${formatDate(item.createdAt)}</td><td>${escapeHtml(item.projectName)}</td><td>${escapeHtml(plainClassification(item.result.classification))}</td><td>${item.result.evidenceCoverage}%</td></tr>`).join("")}</tbody></table>` : `<div class="empty">Nessun controllo.</div>`}</section>`;
}

function modulesView() {
  return `${top("Normative", "Le regole e le scadenze di ogni normativa sono separate e aggiornabili.")}
    <section class="grid two">
      <div class="card"><span class="pill good">Attivo · v${AI_ACT_MODULE.version}</span><h2 style="margin-top:16px">AI Act</h2><p>${AI_ACT_MODULE.regulation}. Tipo di rischio, controlli, informazioni alle persone e verifica delle operazioni.</p><div class="muted">Fonti verificate il ${formatDate(AI_ACT_MODULE.verifiedAt)}</div></div>
      ${["GDPR", "NIS2", "Cyber Resilience Act"].map(name => `<div class="card"><span class="pill">Non installato</span><h2 style="margin-top:16px">${name}</h2><p>Normativa predisposta per una versione successiva, senza modificare le regole già attive.</p></div>`).join("")}
    </section>
    <section class="card section"><h2>Calendario AI Act</h2><div class="timeline">${AI_ACT_MODULE.timeline.map(item => `<div class="timeline-item"><strong>${item.date}</strong><span>${item.text}</span></div>`).join("")}</div></section>
    <section class="card section"><h2>Fonti</h2>${AI_ACT_MODULE.sources.map(source => `<p><a href="${source.url}" target="_blank" rel="noreferrer">${source.label}</a></p>`).join("")}</section>`;
}

function guideView() {
  return `${top("Guida operativa", "Come usare il controllo guidato e il monitoraggio.")}
    <section class="grid two">
      <div class="card"><h2>1. Controllo guidato</h2><p>Descrivi il sistema, il ruolo, il caso d'uso e i controlli presenti. Il risultato indica segnali di rischio, obblighi potenziali e prove mancanti.</p><p>La percentuale indica quanti controlli risultano presenti nelle risposte. Non è una certificazione.</p></div>
      <div class="card"><h2>2. Monitoraggio</h2><p>Attiva il controllo continuo e collega i progetti depositando eventi JSON nella cartella inbox indicata. Ogni operazione riceve un risultato e viene registrata.</p><p>Per bloccare realmente un'operazione, il progetto collegato deve rispettare il risultato <strong>Operazione bloccata</strong>.</p></div>
      <div class="card"><h2>Formato evento minimo</h2><pre class="path">{
  "actor": "agente-01",
  "system": "progetto",
  "action": "export",
  "dataCategory": "sensitive",
  "purpose": "assistenza cliente",
  "authorized": true,
  "approvedDestination": false
}</pre></div>
      <div class="card"><h2>Privacy e sicurezza</h2><p>I dati restano sul computer. Non sono presenti account, servizi online, raccolta automatica di dati, collegamenti esterni o chiavi. WebView2 viene avviato con le comunicazioni automatiche in background disabilitate. Solo un clic volontario su una fonte ufficiale può aprire un collegamento Internet.</p><p>Le cartelle processed e rejected mantengono separati gli eventi elaborati e gli input non validi.</p></div>
    </section>
    <section class="notice section">Guardiano EU aiuta a gestire e documentare il sistema. Le decisioni giuridiche restano alle persone, agli enti responsabili e ai professionisti competenti.</section>`;
}

function bindView() {
  document.querySelectorAll("[data-go]").forEach(button => button.addEventListener("click", () => { currentView = button.dataset.go; renderView(); }));
  document.querySelector("#assessment-form")?.addEventListener("submit", handleAssessment);
  document.querySelector("#event-form")?.addEventListener("submit", handleEvent);
  document.querySelector("#monitor-toggle")?.addEventListener("click", toggleMonitor);
  document.querySelector("#export-all")?.addEventListener("click", exportAll);
}

async function handleAssessment(event) {
  event.preventDefault();
  const data = new FormData(event.currentTarget);
  const projectName = String(data.get("projectName") || "").trim();
  const answers = {};
  for (const question of AI_ACT_QUESTIONS) {
    const value = data.get(question.id);
    answers[question.id] = question.type === "select" ? value : value === "yes";
  }
  const result = assessAiAct(answers);
  const assessment = { id: uid(), projectName, answers, result, moduleVersion: AI_ACT_MODULE.version, createdAt: new Date().toISOString() };
  state.assessments.push(assessment);
  if (!state.projects.some(project => project.name.toLowerCase() === projectName.toLowerCase())) state.projects.push({ id: uid(), name: projectName, createdAt: assessment.createdAt });
  state = await saveState(state);
  document.querySelector("#assessment-result").innerHTML = resultDetail(result);
  document.querySelector("#assessment-result").scrollIntoView({ behavior: "smooth" });
  toast("Controllo salvato sul computer.");
}

async function handleEvent(event) {
  event.preventDefault();
  const raw = Object.fromEntries(new FormData(event.currentTarget));
  const item = normalizeEvent(raw);
  await processEvent(item);
  document.querySelector("#event-result").innerHTML = eventDetail(state.events.at(-1));
  toast("Evento controllato e registrato.");
}

async function processEvent(event) {
  const item = { ...event, id: event.id || uid(), occurredAt: event.occurredAt || new Date().toISOString() };
  item.result = inspectEvent(item);
  state.events.push(item);
  if (state.events.length > 5000) state.events = state.events.slice(-5000);
  state = await saveState(state);
  return item;
}

async function toggleMonitor() {
  state.settings.monitoring = !state.settings.monitoring;
  state = await saveState(state);
  renderView();
  if (state.settings.monitoring) await pollInbox();
  toast(state.settings.monitoring ? "Monitoraggio attivato." : "Monitoraggio sospeso.");
}

async function pollInbox() {
  if (!state.settings.monitoring || pollBusy) return;
  pollBusy = true;
  try {
    const files = await consumeInbox();
    let count = 0;
    for (const file of files) {
      for (const event of parseInboxContent(file.content)) {
        await processEvent({ ...event, sourceFile: file.name });
        count += 1;
      }
    }
    if (count && ["dashboard", "monitor", "register"].includes(currentView)) renderView();
    if (count) toast(`${count} eventi ricevuti dalla cartella inbox.`);
  } catch (error) {
    toast(`Monitoraggio fermato: ${error}`, true);
    state.settings.monitoring = false;
    await saveState(state);
  } finally {
    pollBusy = false;
  }
}

async function exportAll() {
  const payload = { product: PRODUCT_NAME, exportedAt: new Date().toISOString(), module: AI_ACT_MODULE, projects: state.projects, assessments: state.assessments, events: state.events };
  try {
    const path = await exportReport(`guardiano-eu-registro-${new Date().toISOString().slice(0, 10)}.json`, JSON.stringify(payload, null, 2));
    toast(`Registro esportato: ${path}`);
  } catch (error) { toast(String(error), true); }
}

function normalizeEvent(raw) {
  const tri = value => value === "true" ? true : value === "false" ? false : undefined;
  return {
    actor: raw.actor?.trim(), system: raw.system?.trim(), action: raw.action,
    dataCategory: raw.dataCategory, purpose: raw.purpose?.trim(),
    authorized: tri(raw.authorized), approvedDestination: tri(raw.approvedDestination),
    affectsPerson: tri(raw.affectsPerson), humanOversight: tri(raw.humanOversight),
    aiInteraction: tri(raw.aiInteraction), disclosure: tri(raw.disclosure),
    publicAiContent: tri(raw.publicAiContent), labelled: tri(raw.labelled), confirmed: tri(raw.confirmed)
  };
}

function resultSummary(result) {
  return `<div class="metric ${levelClass(result.level)}" style="font-size:21px">${escapeHtml(plainClassification(result.classification))}</div><p>${escapeHtml(result.summary)}</p><div class="scorebar"><span style="width:${result.evidenceCoverage}%"></span></div><div class="muted">Controlli presenti: ${result.evidenceCoverage}%</div>`;
}

function resultDetail(result) {
  return `<div class="card verdict ${result.level}"><div class="eyebrow">Risultato del controllo</div>${resultSummary(result)}</div>
    <div class="grid two section"><div class="card"><h2>Criticità e azioni</h2>${findingsHtml(result.findings)}</div><div class="card"><h2>Obblighi potenziali</h2>${result.obligations.length ? result.obligations.map(item => `<div class="finding"><span class="badge severity-info">${item.ref}</span><div><strong>${item.title}</strong></div></div>`).join("") : `<div class="empty">Nessun obbligo specifico determinato.</div>`}</div></div>`;
}

function eventDetail(event) {
  return `<div class="card verdict ${event.result.blocked ? "block" : event.result.verdict === "ATTENZIONE" ? "attention" : ""}"><div class="eyebrow">Risultato dell'operazione</div><div class="metric severity-${event.result.severity}">${plainVerdict(event.result.verdict)}</div><p>${event.result.findings.length ? `${event.result.findings.length} regole richiedono intervento.` : "Nessuna regola attiva è stata violata."}</p></div><div class="card section"><h2>Controlli attivati</h2>${findingsHtml(event.result.findings)}</div>`;
}

function findingsHtml(findings) {
  return findings.length ? findings.map(item => `<div class="finding"><span class="badge severity-${item.severity}">${item.severity}</span><div><strong>${escapeHtml(item.title)} <span class="ref">${escapeHtml(item.ref)}</span></strong><p>${escapeHtml(item.action)}</p></div></div>`).join("") : `<div class="empty">Nessuna criticità rilevata dalle regole attive.</div>`;
}

function eventsTable(events) {
  if (!events.length) return `<div class="empty">Nessun evento registrato.</div>`;
  return `<table><thead><tr><th>Data</th><th>Chi</th><th>Cosa</th><th>Sistema</th><th>Risultato</th></tr></thead><tbody>${events.map(event => `<tr><td>${formatDate(event.occurredAt)}</td><td>${escapeHtml(event.actor || "n.d.")}</td><td>${escapeHtml(event.action || "n.d.")}</td><td>${escapeHtml(event.system || "n.d.")}</td><td class="severity-${event.result?.severity || "info"}">${escapeHtml(plainVerdict(event.result?.verdict || "n.d."))}</td></tr>`).join("")}</tbody></table>`;
}

function plainClassification(value) {
  const labels = {
    "APPLICABILITÀ DA VERIFICARE": "Applicabilità da verificare",
    "POTENZIALE PRATICA VIETATA": "Possibile uso vietato",
    "POTENZIALE ALTO RISCHIO": "Possibile rischio alto",
    "OBBLIGHI DI TRASPARENZA POTENZIALI": "Informazioni alle persone da verificare",
    "RISCHIO MINIMO O LIMITATO": "Rischio minimo o limitato"
  };
  return labels[value] || value;
}
function plainVerdict(value) {
  return { CONSENTITO: "Operazione consentita", ATTENZIONE: "Operazione da verificare", BLOCCARE: "Operazione bloccata" }[value] || value;
}

function metric(value, label, className = "") { return `<div class="card"><div class="metric ${className}">${value}</div><div class="metric-label">${label}</div></div>`; }
function textField(name, label, placeholder) { return `<div class="field"><label>${label}</label><input type="text" name="${name}" placeholder="${placeholder}"></div>`; }
function selectField(name, label, options) { return `<div class="field"><label>${label}</label><select name="${name}">${options.map(([value, text]) => `<option value="${value}">${text}</option>`).join("")}</select></div>`; }
function triField(name, label) { return selectField(name, label, [["unknown","Non pertinente / n.d."],["true","Sì"],["false","No"]]); }
function levelClass(level) { return level === "prohibited" ? "severity-critical" : level === "high" ? "severity-high" : level === "transparency" ? "severity-medium" : "severity-low"; }
function uid() { return globalThis.crypto?.randomUUID?.() || `${Date.now()}-${Math.random().toString(16).slice(2)}`; }
function formatDate(value) { return value ? new Intl.DateTimeFormat("it-IT", { dateStyle: "short", timeStyle: value.includes?.("T") ? "short" : undefined }).format(new Date(value)) : "n.d."; }
function escapeHtml(value) { return String(value ?? "").replace(/[&<>'"]/g, char => ({ "&":"&amp;", "<":"&lt;", ">":"&gt;", "'":"&#39;", '"':"&quot;" })[char]); }
function toast(message, error = false) { document.querySelector(".toast")?.remove(); const node = document.createElement("div"); node.className = `toast${error ? " error" : ""}`; node.textContent = message; document.body.append(node); setTimeout(() => node.remove(), 4200); }
