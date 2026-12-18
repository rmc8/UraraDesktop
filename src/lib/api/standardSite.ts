import { invoke } from "@tauri-apps/api/core";

export function toggleStandardSiteReaction(
  subjectUri: string,
  publication: boolean,
  currentUri: string | null,
): Promise<string | null> {
  return invoke<string | null>("toggle_standard_site_reaction", {
    subjectUri,
    publication,
    currentUri,
  });
}
