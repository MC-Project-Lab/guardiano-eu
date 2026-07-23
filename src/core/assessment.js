import {
  AI_ACT_QUESTIONS,
  HIGH_RISK_IDS,
  PROHIBITED_IDS,
  TRANSPARENCY_IDS
} from "../modules/ai-act.js";

const YES = value => value === true || value === "yes";

export function assessAiAct(answers = {}) {
  const findings = [];
  const obligations = [];

  if (!YES(answers.is_ai) || !YES(answers.eu_market)) {
    return {
      classification: "APPLICABILITÀ DA VERIFICARE",
      level: "unknown",
      summary: "Le risposte non confermano che si tratti di un sistema di intelligenza artificiale usato nell'Unione europea o con effetti su persone nell'Unione europea.",
      evidenceCoverage: 0,
      findings: [{
        severity: "info",
        title: "Applicabilità non determinata",
        ref: "Artt. 2-3",
        action: "Verificare definizione del sistema, mercato, utilizzatori ed effetti nell'Unione europea."
      }],
      obligations: [],
      answered: countAnswered(answers),
      total: AI_ACT_QUESTIONS.length
    };
  }

  const prohibited = PROHIBITED_IDS.filter(id => YES(answers[id]));
  const highRisk = HIGH_RISK_IDS.filter(id => YES(answers[id]));
  const transparency = TRANSPARENCY_IDS.filter(id => YES(answers[id]));
  const isHigh = highRisk.length > 0;
  const hasTransparency = transparency.length > 0;

  let classification = "RISCHIO MINIMO O LIMITATO";
  let level = "minimal";
  let summary = "Non emergono indicatori di pratica vietata o di alto rischio dalle risposte fornite.";

  if (prohibited.length) {
    classification = "POTENZIALE PRATICA VIETATA";
    level = "prohibited";
    summary = "È presente almeno un indicatore riconducibile alle pratiche vietate. Serve verifica immediata prima dell'uso.";
    findings.push({
      severity: "critical", title: "Indicatore di pratica vietata", ref: "Art. 5",
      action: "Sospendere il caso d'uso interessato e sottoporlo a verifica qualificata."
    });
  } else if (isHigh) {
    classification = "POTENZIALE ALTO RISCHIO";
    level = "high";
    summary = "Il caso d'uso presenta indicatori dell'art. 6 o degli allegati dedicati ai sistemi ad alto rischio.";
  } else if (hasTransparency) {
    classification = "OBBLIGHI DI TRASPARENZA POTENZIALI";
    level = "transparency";
    summary = "Il sistema interagisce con persone o genera contenuti per i quali possono applicarsi obblighi di trasparenza.";
  }

  obligations.push({ title: "Formazione sull'intelligenza artificiale", ref: "Art. 4" });
  if (answers.role === "provider") obligations.push({ title: "Obblighi del fornitore", ref: "Artt. 16-21" });
  if (answers.role === "deployer") obligations.push({ title: "Obblighi dell'utilizzatore", ref: "Art. 26" });
  if (YES(answers.gpai_provider)) obligations.push({ title: "Obblighi per fornitori GPAI", ref: "Capo V" });
  if (isHigh) obligations.push(
    { title: "Gestione dei rischi e dei dati", ref: "Artt. 9-10" },
    { title: "Documentazione, registri e informazioni", ref: "Artt. 11-13" },
    { title: "Supervisione umana, accuratezza e sicurezza", ref: "Artt. 14-15" }
  );
  if (hasTransparency) obligations.push({ title: "Informazione, marcatura ed etichettatura", ref: "Art. 50" });

  const requiredControls = AI_ACT_QUESTIONS.filter(question => {
    if (!question.control) return false;
    if (question.highOnly && !isHigh) return false;
    if (question.transparencyOnly && !hasTransparency) return false;
    return true;
  });

  for (const control of requiredControls) {
    if (!YES(answers[control.id])) {
      findings.push({
        severity: control.id === "control_literacy" ? "medium" : "high",
        title: control.label,
        ref: control.ref,
        action: "Preparare i documenti e applicare questo controllo."
      });
    }
  }

  const covered = requiredControls.filter(control => YES(answers[control.id])).length;
  const evidenceCoverage = requiredControls.length ? Math.round((covered / requiredControls.length) * 100) : 0;

  return {
    classification, level, summary, evidenceCoverage, findings, obligations,
    signals: { prohibited, highRisk, transparency },
    answered: countAnswered(answers), total: AI_ACT_QUESTIONS.length
  };
}

function countAnswered(answers) {
  return Object.values(answers).filter(value => value !== null && value !== undefined && value !== "").length;
}
