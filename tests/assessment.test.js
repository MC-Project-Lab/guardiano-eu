import test from "node:test";
import assert from "node:assert/strict";
import { assessAiAct } from "../src/core/assessment.js";

function base(overrides = {}) {
  return {
    is_ai: true,
    eu_market: true,
    role: "deployer",
    control_literacy: true,
    control_inventory: true,
    ...overrides
  };
}

test("non assegna un livello quando il campo di applicazione non è confermato", () => {
  const result = assessAiAct({ is_ai: false, eu_market: true });
  assert.equal(result.level, "unknown");
  assert.equal(result.classification, "APPLICABILITÀ DA VERIFICARE");
});

test("porta una pratica vietata al livello massimo", () => {
  const result = assessAiAct(base({ social_scoring: true }));
  assert.equal(result.level, "prohibited");
  assert.equal(result.findings[0].ref, "Art. 5");
});

test("classifica gli indicatori dell'Allegato III come alto rischio potenziale", () => {
  const result = assessAiAct(base({ high_employment: true }));
  assert.equal(result.level, "high");
  assert.ok(result.obligations.some(item => item.ref === "Artt. 9-10"));
  assert.ok(result.findings.some(item => item.ref.includes("Art. 9")));
});

test("calcola la copertura sulle sole evidenze pertinenti", () => {
  const result = assessAiAct(base({ chatbot: true, control_disclosure: true }));
  assert.equal(result.level, "transparency");
  assert.equal(result.evidenceCoverage, 100);
});
