<script lang="ts">
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import ChevronUp from "@lucide/svelte/icons/chevron-up";
  import GripVertical from "@lucide/svelte/icons/grip-vertical";
  import Plus from "@lucide/svelte/icons/plus";
  import SlidersHorizontal from "@lucide/svelte/icons/sliders-horizontal";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import DeckColumnIcon from "./DeckColumnIcon.svelte";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { closeDeckManage, deckManageUi, openColumnSettings, openDeckAddDialog } from "$lib/state/deckUi.svelte";
import { deck, moveColumn, removeColumn } from "$lib/state/deck.svelte";
  import { deckColumnTitle } from "$lib/domain/deckPresentation";
  import {
    manageColumnDrag,
    startManageColumnDrag,
  } from "$lib/state/deckDrag.svelte";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { t } from "$lib/state/i18n.svelte";
  import { loadSavedFeeds } from "$lib/state/savedFeeds.svelte";
  import { loadSavedLists } from "$lib/state/savedLists.svelte";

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
  <Dialog.Content class={settingsDialogClass("large")}>
    <Dialog.Header>
      <Dialog.Title>{t("deck.manageTitle")}</Dialog.Title>
      <Dialog.Description>{t("deck.manageDescription")}</Dialog.Description>
    </Dialog.Header>

    <div class="min-h-0 flex-1 overflow-y-auto" data-manage-columns>
      <div class="relative flex flex-col gap-1" data-manage-column-list>
        {#each deck.columns as column, index (column.id)}
          <div
            data-manage-column-id={column.id}
            class="flex h-11 items-center gap-1 rounded-lg border border-line pl-1.5 pr-1"
          >
            <button
              type="button"
              aria-label={t("deck.dragColumn")}
              title={t("deck.dragColumn")}
              class="grid size-7 shrink-0 cursor-grab touch-none place-items-center rounded-md text-ink-faint transition-colors hover:bg-panel-2 hover:text-ink active:cursor-grabbing"
              onpointerdown={(event) =>
                startManageColumnDrag(event, column.id)}
            >
              <GripVertical />
            </button>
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
              class="size-7 rounded-md text-ink-faint hover:bg-panel-2 hover:text-ink"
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
              class="size-7 rounded-md text-ink-faint hover:bg-panel-2 hover:text-ink"
            >
              <ChevronDown />
            </Button>
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={t("deck.settingsTitle")}
              title={t("deck.settingsTitle")}
              onclick={() => openColumnFromManage(column.id)}
              class="size-7 rounded-md text-ink-faint hover:bg-panel-2 hover:text-ink"
            >
              <SlidersHorizontal />
            </Button>
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={t("deck.remove")}
              title={t("deck.remove")}
              onclick={() => removeColumn(column.id)}
              class="size-7 rounded-md text-ink-faint hover:bg-panel-2 hover:text-danger"
            >
              <Trash2 />
            </Button>
          </div>
        {/each}
        {#if manageColumnDrag.dropY !== null}
          <div
            class="pointer-events-none absolute left-1 right-1 z-10 h-0.5 -translate-y-1/2 rounded-full bg-brand"
            style={`top:${manageColumnDrag.dropY}px`}
            aria-hidden="true"
          ></div>
        {/if}
      </div>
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
