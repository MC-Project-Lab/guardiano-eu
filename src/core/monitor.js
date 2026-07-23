import { MONITOR_RULES } from "../modules/ai-act.js";

const rank = { critical: 4, high: 3, medium: 2, low: 1, info: 0 };

export function inspectEvent(event = {}) {
  const findings = MONITOR_RULES
    .filter(rule => safeMatch(rule, event))
    .map(({ match, ...finding }) => finding)
    .sort((a, b) => rank[b.severity] - rank[a.severity]);

  const maximum = findings[0]?.severity || "low";
  const verdict = rank[maximum] >= 4 ? "BLOCCARE" : rank[maximum] >= 2 ? "ATTENZIONE" : "CONSENTITO";

  return {
    verdict,
    severity: maximum,
    blocked: verdict === "BLOCCARE",
    findings,
    inspectedAt: new Date().toISOString()
  };
}

function safeMatch(rule, event) {
  try {
    return Boolean(rule.match(event));
  } catch {
    return true;
  }
}

export function parseInboxContent(content) {
  const parsed = JSON.parse(content);
  return Array.isArray(parsed) ? parsed : [parsed];
}
