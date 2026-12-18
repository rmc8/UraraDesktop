<script lang="ts">
  import TriangleAlert from "@lucide/svelte/icons/triangle-alert";
  import X from "@lucide/svelte/icons/x";
  import * as Alert from "$lib/components/ui/alert";
  import { Button } from "$lib/components/ui/button";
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
    class="fixed left-1/2 top-3 z-50 max-w-[calc(100vw-32px)] -translate-x-1/2"
  >
    <Alert.Root class="flex w-auto items-center gap-3 px-3 py-2 text-xs shadow-lg">
      <TriangleAlert class="shrink-0 text-danger" aria-hidden="true" />
      <div class="min-w-0">
        <Alert.Title class="text-xs text-ink">
          {t("status.incident")}
        </Alert.Title>
        {#if bskyStatusState.incident.title}
          <Alert.Description class="truncate text-xs text-ink-faint">
            {bskyStatusState.incident.title}
          </Alert.Description>
        {/if}
      </div>
      <div class="flex shrink-0 items-center gap-1">
        <Button
          variant="destructive"
          size="sm"
          onclick={() => void openStatus()}
        >
          {t("status.details")}
        </Button>
        <Button
          variant="ghost"
          size="icon-sm"
          onclick={dismissBskyStatus}
          aria-label={t("status.dismiss")}
          title={t("status.dismiss")}
        >
          <X />
        </Button>
      </div>
    </Alert.Root>
  </div>
{/if}
