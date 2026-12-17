<script lang="ts">
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import ChevronUp from "@lucide/svelte/icons/chevron-up";
  import Plus from "@lucide/svelte/icons/plus";
  import SlidersHorizontal from "@lucide/svelte/icons/sliders-horizontal";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import DeckColumnIcon from "./DeckColumnIcon.svelte";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import {
    closeDeckManage,
    deck,
    deckManageUi,
    moveColumn,
    openColumnSettings,
    openDeckAddDialog,
    removeColumn,
  } from "$lib/deck.svelte";
  import { deckColumnTitle } from "$lib/deckPresentation";
  import { SETTINGS_DIALOG_CLASS } from "$lib/dialogSize";
  import { t } from "$lib/i18n.svelte";
  import { loadSavedFeeds } from "$lib/savedFeeds.svelte";
  import { loadSavedLists } from "$lib/savedLists.svelte";

  $effect(() => {
    if (deckManageUi.open) {
      void loadSavedFeeds();
      void loadSavedLists();
    }
  });

  function openColumnFromManage(columnId: string) {
    closeDeckManage();
    openColumnSettings(columnId);
  }

  function addColumnFromManage() {
    closeDeckManage();
    openDeckAddDialog();
  }
</script>

<Dialog.Root
  open={deckManageUi.open}
  onOpenChange={(open) => {
    if (!open) closeDeckManage();
  }}
>
  <Dialog.Content class={SETTINGS_DIALOG_CLASS}>
    <Dialog.Header>
      <Dialog.Title>{t("deck.manageTitle")}</Dialog.Title>
      <Dialog.Description>{t("deck.manageDescription")}</Dialog.Description>
    </Dialog.Header>

    <div class="flex max-h-[60vh] flex-col gap-1 overflow-y-auto">
      {#each deck.columns as column, index (column.id)}
        <div
          class="flex h-10 items-center gap-1 rounded-lg border border-line pl-2.5 pr-1"
        >
          <span class="grid size-7 shrink-0 place-items-center text-ink-muted">
            <DeckColumnIcon kind={column.kind} />
          </span>
          <span class="min-w-0 flex-1 truncate text-sm text-ink">
            {deckColumnTitle(column)}
          </span>
          <Button
            variant="ghost"
            size="icon-sm"
            disabled={index === 0}
            aria-label={t("deck.moveUp")}
            title={t("deck.moveUp")}
            onclick={() => moveColumn(column.id, -1)}
            class="size-7 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
          >
            <ChevronUp />
          </Button>
          <Button
            variant="ghost"
            size="icon-sm"
            disabled={index === deck.columns.length - 1}
            aria-label={t("deck.moveDown")}
            title={t("deck.moveDown")}
            onclick={() => moveColumn(column.id, 1)}
            class="size-7 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
          >
            <ChevronDown />
          </Button>
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={t("deck.settingsTitle")}
            title={t("deck.settingsTitle")}
            onclick={() => openColumnFromManage(column.id)}
            class="size-7 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
          >
            <SlidersHorizontal />
          </Button>
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={t("deck.remove")}
            title={t("deck.remove")}
            onclick={() => removeColumn(column.id)}
            class="size-7 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-danger"
          >
            <Trash2 />
          </Button>
        </div>
      {/each}
    </div>

    <Dialog.Footer>
      <Button
        variant="outline"
        size="sm"
        onclick={addColumnFromManage}
        class="h-8 gap-1.5 rounded-lg px-3 text-sm font-medium"
      >
        <Plus data-icon="inline-start" />
        {t("deck.addColumn")}
      </Button>
      <Button
        variant="default"
        size="sm"
        onclick={closeDeckManage}
        class="h-8 rounded-lg px-3 text-sm font-medium"
      >
        {t("common.close")}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
