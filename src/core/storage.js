const DEFAULT_STATE = {
  version: 1,
  settings: { monitoring: false, activeModule: "ai-act" },
  projects: [],
  assessments: [],
  events: [],
  modules: [{ id: "ai-act", enabled: true }]
};

function hasTauri() {
  return Boolean(globalThis.__TAURI_INTERNALS__);
}

export async function loadState() {
  try {
    if (hasTauri()) {
      const { invoke } = await import("@tauri-apps/api/core");
      const raw = await invoke("load_state");
      return normalize(JSON.parse(raw));
    }
    return normalize(JSON.parse(localStorage.getItem("il-guardiano-state") || "{}"));
  } catch {
    return structuredClone(DEFAULT_STATE);
  }
}

export async function saveState(state) {
  const normalized = normalize(state);
  if (hasTauri()) {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("save_state", { state: JSON.stringify(normalized, null, 2) });
  } else {
    localStorage.setItem("il-guardiano-state", JSON.stringify(normalized));
  }
  return normalized;
}

export async function consumeInbox() {
  if (!hasTauri()) return [];
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke("consume_inbox");
}

export async function getInboxPath() {
  if (!hasTauri()) return "Disponibile nell'app installata";
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke("get_inbox_path");
}

export async function exportReport(filename, content) {
  if (hasTauri()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke("export_report", { filename, content });
  }
  const blob = new Blob([content], { type: "application/json;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  anchor.click();
  URL.revokeObjectURL(url);
  return filename;
}

function normalize(value) {
  return {
    ...structuredClone(DEFAULT_STATE),
    ...value,
    settings: { ...DEFAULT_STATE.settings, ...(value?.settings || {}) },
    projects: Array.isArray(value?.projects) ? value.projects : [],
    assessments: Array.isArray(value?.assessments) ? value.assessments : [],
    events: Array.isArray(value?.events) ? value.events : [],
    modules: Array.isArray(value?.modules) ? value.modules : structuredClone(DEFAULT_STATE.modules)
  };
}
