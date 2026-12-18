export const SETTINGS_KEY_PREFIX = "urara-desktop.";
const KEY_PATTERN = /^urara-desktop\.[A-Za-z0-9._-]+$/;
const MAX_ENTRY_BYTES = 5 * 1024 * 1024;

export interface SettingsBackup {
  version: 1;
  exportedAt: string;
  values: Record<string, string>;
}

type BackupStorage = Pick<Storage, "length" | "key" | "getItem" | "setItem">;

/** Collect all `urara-desktop.*` local storage entries for backup. */
export function collectSettingsBackup(storage: BackupStorage): SettingsBackup {
  const values: Record<string, string> = {};
  for (let index = 0; index < storage.length; index += 1) {
    const key = storage.key(index);
    if (!key || !KEY_PATTERN.test(key)) continue;
    const value = storage.getItem(key);
    if (typeof value === "string") values[key] = value;
  }
  return {
    version: 1,
    exportedAt: new Date().toISOString(),
    values,
  };
}

export function serializeSettingsBackup(storage: BackupStorage): string {
  return JSON.stringify(collectSettingsBackup(storage), null, 2);
}

export function parseSettingsBackup(raw: string): SettingsBackup | null {
  try {
    const parsed: unknown = JSON.parse(raw);
    if (!parsed || typeof parsed !== "object") return null;
    const data = parsed as Record<string, unknown>;
    if (data.version !== 1) return null;
    if (!data.values || typeof data.values !== "object" || Array.isArray(data.values)) {
      return null;
    }
    const values: Record<string, string> = {};
    for (const [key, value] of Object.entries(data.values)) {
      if (!KEY_PATTERN.test(key) || typeof value !== "string") continue;
      if (value.length > MAX_ENTRY_BYTES) continue;
      values[key] = value;
    }
    return {
      version: 1,
      exportedAt:
        typeof data.exportedAt === "string"
          ? data.exportedAt
          : new Date().toISOString(),
      values,
    };
  } catch {
    return null;
  }
}

/** Apply backup entries to storage; returns the number of entries written. */
export function applySettingsBackup(
  backup: SettingsBackup,
  storage: BackupStorage,
): number {
  let applied = 0;
  for (const [key, value] of Object.entries(backup.values)) {
    if (!KEY_PATTERN.test(key)) continue;
    try {
      storage.setItem(key, value);
      applied += 1;
    } catch {
      // ignore entries that cannot be stored
    }
  }
  return applied;
}

