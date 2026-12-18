<script lang="ts">
  import * as Dialog from "$lib/components/ui/dialog";
  import { Button } from "$lib/components/ui/button";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { t } from "$lib/state/i18n.svelte";
  import { shortcutsUi, visibleShortcuts } from "$lib/state/shortcuts.svelte";

  const shortcuts = $derived(visibleShortcuts());
</script>

<Dialog.Root bind:open={shortcutsUi.open}>
  <Dialog.Content class={settingsDialogClass("small")}>
    <Dialog.Header>
      <Dialog.Title>{t("shortcuts.title")}</Dialog.Title>
    </Dialog.Header>

    <div class="flex min-h-0 flex-1 flex-col gap-1.5 overflow-y-auto">
      {#each shortcuts as item (item.labelKey)}
        <div
          class="flex min-h-10 items-center justify-between gap-3 rounded-lg border border-line bg-panel px-3 py-1.5 text-sm text-ink-muted"
        >
          <span class="min-w-0 truncate">{t(item.labelKey)}</span>
          <span class="flex shrink-0 items-center gap-1">
            {#each item.keys as key}
              <kbd
                class="inline-flex h-6 min-w-6 items-center justify-center rounded-[5px] border border-line bg-panel-2 px-1.5 font-mono text-xs text-ink-faint"
              >
                {key}
              </kbd>
            {/each}
          </span>
        </div>
      {/each}
    </div>

    <Dialog.Footer>
      <Button
        variant="outline"
        size="sm"
        onclick={() => (shortcutsUi.open = false)}
        class="h-8 rounded-lg px-3 text-sm font-medium"
      >
        {t("common.close")}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
