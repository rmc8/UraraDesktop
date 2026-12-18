<script lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { formatRelativeTime } from "$lib/domain/time";
  import { cn } from "$lib/domain/utils";
  import type { DraftEntry } from "$lib/state/drafts.svelte";
  import { t } from "$lib/state/i18n.svelte";

  let {
    open = $bindable(false),
    items = [],
    activeId = null,
    onOpenDraft,
    onDeleteDraft,
    onNewDraft,
  }: {
    open?: boolean;
    items?: DraftEntry[];
    activeId?: string | null;
    onOpenDraft: (entry: DraftEntry) => void;
    onDeleteDraft: (id: string) => void;
    onNewDraft: () => void;
  } = $props();

  const sortedItems = $derived(
    [...items]
      .filter(
        (entry) =>
          entry.text.trim().length > 0 ||
          (entry.images?.length ?? 0) > 0 ||
          Boolean(entry.poll),
      )
      .sort((a, b) => b.updatedAt - a.updatedAt),
  );

  function preview(entry: DraftEntry): string {
    const text = entry.text.trim();
    if (text) return text;
    if ((entry.images?.length ?? 0) > 0) return t("compose.draftImageOnly");
    return t("compose.draftPollOnly");
  }
</script>

<Dialog.Root bind:open>
  <Dialog.Content class={settingsDialogClass("small")}>
    <Dialog.Header>
      <Dialog.Title>{t("compose.drafts")}</Dialog.Title>
      <Dialog.Description>{t("compose.draftsDescription")}</Dialog.Description>
    </Dialog.Header>

    <div class="flex min-h-0 min-w-0 flex-1 flex-col gap-2 overflow-y-auto pr-1">
      {#if sortedItems.length === 0}
        <p class="py-6 text-center text-sm text-ink-faint">
          {t("compose.draftEmpty")}
        </p>
      {:else}
        {#each sortedItems as entry (entry.id)}
          <div
            class={cn(
              "flex items-start gap-2 rounded-lg border px-3 py-2",
              entry.id === activeId
                ? "border-brand/40 bg-panel-2/40"
                : "border-line",
            )}
          >
            <Button
              variant="ghost"
              size="sm"
              onclick={() => {
                open = false;
                onOpenDraft(entry);
              }}
              class="h-auto min-w-0 flex-1 flex-col items-start justify-center gap-0.5 whitespace-normal rounded-lg px-2 py-1 text-left font-normal"
            >
              <span class="line-clamp-2 break-words text-sm text-ink">
                {preview(entry)}
              </span>
              <span class="block text-xs tabular-nums text-ink-faint">
                {formatRelativeTime(new Date(entry.updatedAt).toISOString())}
              </span>
            </Button>
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={t("compose.draftDelete")}
              title={t("compose.draftDelete")}
              onclick={() => onDeleteDraft(entry.id)}
              class="size-7 shrink-0 rounded-md text-ink-faint hover:bg-panel-2 hover:text-danger"
            >
              <Trash2 />
            </Button>
          </div>
        {/each}
      {/if}
    </div>

    <Dialog.Footer>
      <Button
        variant="outline"
        size="sm"
        onclick={() => {
          onNewDraft();
          open = false;
        }}
        class="h-8 gap-1.5 rounded-lg px-3 text-sm font-medium"
      >
        <Plus data-icon="inline-start" />
        {t("compose.draftNew")}
      </Button>
      <Button
        variant="default"
        size="sm"
        onclick={() => (open = false)}
        class="h-8 rounded-lg px-3 text-sm font-medium"
      >
        {t("common.close")}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
