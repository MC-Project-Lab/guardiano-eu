import test from "node:test";
import assert from "node:assert/strict";
import { inspectEvent, parseInboxContent } from "../src/core/monitor.js";

test("blocca un'azione esplicitamente non autorizzata", () => {
  const result = inspectEvent({ actor: "agent-1", action: "read", authorized: false });
  assert.equal(result.verdict, "BLOCCARE");
  assert.ok(result.findings.some(item => item.id === "unauthorized"));
});

test("blocca un export verso una destinazione non approvata", () => {
  const result = inspectEvent({ actor: "mario", action: "export", approvedDestination: false });
  assert.equal(result.blocked, true);
});

test("segnala una decisione sulla persona senza supervisione", () => {
  const result = inspectEvent({ actor: "agent-2", action: "decision", affectsPerson: true, humanOversight: false });
  assert.equal(result.verdict, "ATTENZIONE");
  assert.equal(result.severity, "high");
});

test("lascia passare un evento legittimo completo", () => {
  const result = inspectEvent({ actor: "mario", system: "crm", action: "read", authorized: true });
  assert.equal(result.verdict, "CONSENTITO");
  assert.equal(result.findings.length, 0);
});

test("accetta nell'inbox sia un oggetto sia una lista", () => {
  assert.equal(parseInboxContent('{"actor":"a"}').length, 1);
  assert.equal(parseInboxContent('[{"actor":"a"},{"actor":"b"}]').length, 2);
});
