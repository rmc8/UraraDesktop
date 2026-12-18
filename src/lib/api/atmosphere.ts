import { invoke } from "@tauri-apps/api/core";

export interface AtmosphereApp {
  id: string;
  title: string;
  description?: string | null;
  logo?: string | null;
  banner?: string | null;
  url: string;
  category?: string | null;
  profileDid?: string | null;
  profileHandle?: string | null;
  profileName?: string | null;
  profileAvatar?: string | null;
}

export function getAtmosphereApps(
  category?: string,
): Promise<AtmosphereApp[]> {
  return invoke<AtmosphereApp[]>("get_atmosphere_apps", {
    category: category ?? null,
  });
}
