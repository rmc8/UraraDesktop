import { invoke } from "@tauri-apps/api/core";

export function translateText(
  text: string,
  targetLang: string,
): Promise<string> {
  return invoke<string>("translate_text", { text, targetLang });
}
