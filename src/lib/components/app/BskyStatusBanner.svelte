<script lang="ts">
  import TriangleAlert from "@lucide/svelte/icons/triangle-alert";
  import X from "@lucide/svelte/icons/x";
  import { openUrl } from "$lib/api/opener";
  import { isTauriRuntime } from "$lib/state/auth.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import {
    bskyStatusState,
    dismissBskyStatus,
  } from "$lib/state/status.svelte";

  const visible = $derived(
    Boolean(
      bskyStatusState.incident &&
        bskyStatusState.incident.id !== bskyStatusState.dismissedId,
    ),
  );

  async function openStatus() {
    const url = bskyStatusState.incident?.url ?? "https://status.bsky.app/";
    if (isTauriRuntime()) {
      try {
        await openUrl(url);
        return;
      } catch {
        // Fall through to window.open.
      }
    }
    window.open(url, "_blank", "noopener,noreferrer");
  }
</script>

{#if visible && bskyStatusState.incident}
  <div
    role="status"
    aria-live="polite"
    class="fixed left-1/2 top-3 z-50 flex max-w-[calc(100vw-32px)] -translate-x-1/2 items-center gap-3 rounded-xl border border-line bg-panel px-3 py-2 text-xs shadow-lg"
  >
    <TriangleAlert class="size-4 shrink-0 text-danger" aria-hidden="true" />
    <div class="min-w-0">
      <p class="text-ink">{t("status.incident")}</p>
      {#if bskyStatusState.incident.title}
        <p class="truncate text-ink-faint">
          {bskyStatusState.incident.title}
        </p>
      {/if}
    </div>
    <button
      type="button"
      onclick={() => void openStatus()}
      class="shrink-0 rounded-md bg-danger px-2.5 py-1 text-xs font-medium text-white"
    >
      {t("status.details")}
    </button>
    <button
      type="button"
      onclick={dismissBskyStatus}
      aria-label={t("status.dismiss")}
      title={t("status.dismiss")}
      class="grid size-7 shrink-0 place-items-center rounded-md text-ink-faint transition-colors hover:bg-panel-2 hover:text-ink"
    >
      <X />
    </button>
  </div>
{/if}
