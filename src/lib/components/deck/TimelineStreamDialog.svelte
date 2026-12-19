<script lang="ts">
  import Radio from "@lucide/svelte/icons/radio";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import Unplug from "@lucide/svelte/icons/unplug";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { isTauriRuntime } from "$lib/state/auth.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import {
    closeTimelineStreamDialog,
    disconnectTimelineStream,
    refreshRealtimeFollows,
    timelineStreamState,
    timelineStreamUi,
  } from "$lib/state/timelineStream.svelte";

  const statusKey = $derived(`realtime.status.${timelineStreamState.status}`);
  const preview = $derived(!isTauriRuntime());
</script>

<Dialog.Root
  open={timelineStreamUi.open}
  onOpenChange={(open) => {
    if (!open) closeTimelineStreamDialog();
  }}
>
  <Dialog.Content class={settingsDialogClass("small")}>
    <Dialog.Header>
      <Dialog.Title>{t("realtime.listenersTitle")}</Dialog.Title>
      <Dialog.Description>{t("realtime.listenersDescription")}</Dialog.Description>
    </Dialog.Header>

    <div class="flex min-h-0 min-w-0 flex-1 flex-col gap-3 overflow-y-auto pr-1">
      <div class="flex flex-col gap-2 rounded-lg border border-line px-3 py-2.5">
        <div class="flex items-center justify-between gap-3">
          <span class="flex items-center gap-2 text-sm font-medium text-ink">
            <Radio class="size-4 shrink-0 text-ink-faint" aria-hidden="true" />
            {t(statusKey)}
          </span>
          <span class="truncate font-mono text-xs text-ink-faint">
            {timelineStreamState.host}
          </span>
        </div>
        <span class="text-xs tabular-nums text-ink-muted">
          {t("realtime.followsCount", {
            count: timelineStreamState.followCount,
          })}
        </span>
        {#if timelineStreamState.error}
          <p class="break-words text-xs text-ink-muted">
            {t("realtime.error", { detail: timelineStreamState.error })}
          </p>
        {/if}
      </div>
    </div>

    <Dialog.Footer>
      {#if preview}
        <p class="text-xs text-ink-faint">
          {t("realtime.previewUnavailable")}
        </p>
      {:else}
        <Button
          variant="outline"
          size="sm"
          onclick={() => void refreshRealtimeFollows()}
          class="h-8 gap-1.5 rounded-lg px-3 text-sm font-medium"
        >
          <RefreshCw data-icon="inline-start" />
          {t("realtime.reconnect")}
        </Button>
        <Button
          variant="outline"
          size="sm"
          onclick={() => void disconnectTimelineStream()}
          class="h-8 gap-1.5 rounded-lg px-3 text-sm font-medium"
        >
          <Unplug data-icon="inline-start" />
          {t("realtime.disconnect")}
        </Button>
      {/if}
      <Button
        variant="default"
        size="sm"
        onclick={closeTimelineStreamDialog}
        class="h-8 gap-1.5 rounded-lg px-3 text-sm font-medium"
      >
        {t("common.close")}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
