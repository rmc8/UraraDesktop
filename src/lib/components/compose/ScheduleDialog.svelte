<script lang="ts">
  import Clock from "@lucide/svelte/icons/clock";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import {
    formatScheduleInput,
    parseScheduleInput,
  } from "$lib/domain/scheduleModel";
  import { i18n, t } from "$lib/state/i18n.svelte";
  import {
    removeScheduledPost,
    retryScheduledPost,
    scheduledState,
  } from "$lib/state/scheduledPosts.svelte";
  import { cn } from "$lib/domain/utils";

  let {
    open = $bindable(false),
    onSchedule,
  }: {
    open?: boolean;
    onSchedule: (dueAt: number) => void;
  } = $props();

  let value = $state(formatScheduleInput(new Date(Date.now() + 60 * 60_000)));
  let error = $state("");

  const sortedItems = $derived(
    [...scheduledState.items].sort((a, b) => a.dueAt - b.dueAt),
  );

  function formatDue(dueAt: number): string {
    try {
      return new Intl.DateTimeFormat(i18n.locale, {
        dateStyle: "medium",
        timeStyle: "short",
      }).format(new Date(dueAt));
    } catch {
      return new Date(dueAt).toLocaleString();
    }
  }

  function preview(text: string, images: number, poll: boolean): string {
    const trimmed = text.trim();
    if (trimmed) return trimmed;
    if (images > 0) return t("compose.draftImageOnly");
    if (poll) return t("compose.draftPollOnly");
    return t("compose.draftEmpty");
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    const dueAt = parseScheduleInput(value);
    if (dueAt === null) {
      error = t("compose.scheduleInvalid");
      return;
    }
    if (dueAt <= Date.now()) {
      error = t("compose.schedulePast");
      return;
    }
    error = "";
    onSchedule(dueAt);
    open = false;
  }
</script>

<Dialog.Root bind:open>
  <Dialog.Content class={settingsDialogClass("small")}>
    <Dialog.Header>
      <Dialog.Title>{t("compose.scheduleTitle")}</Dialog.Title>
      <Dialog.Description>
        {t("compose.scheduleDescription")}
      </Dialog.Description>
    </Dialog.Header>

    <form onsubmit={submit} class="flex shrink-0 flex-col gap-2">
      <label class="flex flex-col gap-1 text-xs text-ink-muted">
        <span>{t("compose.scheduleInput")}</span>
        <Input
          type="datetime-local"
          bind:value
          aria-label={t("compose.scheduleInput")}
          class="h-9 rounded-lg border-line bg-panel-2 text-sm text-ink focus-visible:border-line-strong focus-visible:ring-brand/15"
        />
      </label>
      {#if error}
        <p class="text-xs leading-relaxed text-danger">{error}</p>
      {/if}
      <div class="flex justify-end">
        <Button
          type="submit"
          size="sm"
          class="h-8 gap-1.5 rounded-lg px-3 text-sm font-medium"
        >
          <Clock data-icon="inline-start" />
          {t("compose.scheduleConfirm")}
        </Button>
      </div>
    </form>

    <div class="flex min-h-0 min-w-0 flex-1 flex-col gap-2 overflow-y-auto pr-1">
      <h2 class="text-xs font-medium text-ink-muted">
        {t("compose.scheduledList")}
      </h2>
      {#if sortedItems.length === 0}
        <p class="py-4 text-center text-xs text-ink-faint">
          {t("compose.scheduleEmpty")}
        </p>
      {:else}
        {#each sortedItems as item (item.id)}
          <div
            class={cn(
              "flex flex-col gap-1 rounded-lg border px-3 py-2",
              item.error ? "border-danger/40 bg-panel-2/40" : "border-line",
            )}
          >
            <div class="flex items-start gap-2">
              <div class="min-w-0 flex-1">
                <p class="line-clamp-2 break-words text-sm text-ink">
                  {preview(
                    item.draft.text,
                    item.draft.images?.length ?? 0,
                    Boolean(item.draft.poll?.options?.length),
                  )}
                </p>
                <p class="mt-1 text-xs tabular-nums text-ink-faint">
                  {t("compose.scheduleDue", { time: formatDue(item.dueAt) })}
                </p>
              </div>
              <Button
                variant="ghost"
                size="icon-sm"
                aria-label={t("compose.scheduleRemove")}
                title={t("compose.scheduleRemove")}
                onclick={() => removeScheduledPost(item.id)}
                class="size-7 shrink-0 rounded-md text-ink-faint hover:bg-panel-2 hover:text-danger"
              >
                <Trash2 />
              </Button>
            </div>
            {#if item.error}
              <p class="text-xs leading-relaxed text-danger">
                {t("compose.scheduleFailed", { detail: item.error })}
              </p>
              <div>
                <Button
                  variant="outline"
                  size="sm"
                  onclick={() => retryScheduledPost(item.id)}
                  class="h-7 rounded-md border-line px-2 text-xs"
                >
                  {t("compose.scheduleRetry")}
                </Button>
              </div>
            {/if}
          </div>
        {/each}
      {/if}
    </div>

    <Dialog.Footer>
      <Button
        variant="outline"
        size="sm"
        onclick={() => (open = false)}
        class="h-8 rounded-lg px-3 text-sm font-medium"
      >
        {t("common.close")}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
