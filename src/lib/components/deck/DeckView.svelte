<script lang="ts">
  import { untrack } from "svelte";
  import Plus from "@lucide/svelte/icons/plus";
  import DeckColumn from "./DeckColumn.svelte";
  import MessagesColumn from "../messages/MessagesColumn.svelte";
  import NotificationsColumn from "../notifications/NotificationsColumn.svelte";
  import ProfileColumn from "../profile/ProfileColumn.svelte";
  import SearchColumn from "../search/SearchColumn.svelte";
  import TopicColumn from "../search/TopicColumn.svelte";
  import ThreadColumn from "../thread/ThreadColumn.svelte";
  import { Button } from "$lib/components/ui/button";
  import { auth } from "$lib/state/auth.svelte";
  import {
    DECK_COLUMN_WIDTH_DEFAULT,
    isDeckFeedColumn,
  } from "$lib/domain/deckModel";
import { deckUi, openDeckAddDialog } from "$lib/state/deckUi.svelte";
import { deck, deckDisplay } from "$lib/state/deck.svelte";
  import { deckDrag } from "$lib/state/deckDrag.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import { accountScrollKey, scrollMemory } from "$lib/domain/scrollMemory";

  let { preview = false }: { preview?: boolean } = $props();
  const addColumnWidth = DECK_COLUMN_WIDTH_DEFAULT;

  let scroller = $state<HTMLElement | null>(null);
  const deckScrollKey = $derived(
    accountScrollKey(auth.account?.did, "deck:horizontal"),
  );

  $effect(() => {
    const id = deckUi.focusColumnId;
    const el = scroller;
    if (!id || !el) return;
    const target = [...el.querySelectorAll<HTMLElement>("[data-column-id]")].find(
      (node) => node.dataset.columnId === id,
    );
    if (!target) return;
    deckUi.activeColumnId = id;
    target.scrollIntoView({ inline: "nearest", block: "nearest" });
    untrack(() => {
      deckUi.focusColumnId = null;
    });
  });

  $effect(() => {
    const columns = deck.columns;
    if (columns.length === 0) {
      if (deckUi.activeColumnId !== null) deckUi.activeColumnId = null;
      return;
    }
    if (
      !deckUi.activeColumnId ||
      !columns.some((column) => column.id === deckUi.activeColumnId)
    ) {
      deckUi.activeColumnId = columns[0]!.id;
    }
  });

  function selectColumnFromEvent(event: PointerEvent | FocusEvent): void {
    const target = event.target;
    if (!(target instanceof Element)) return;
    const node = target.closest<HTMLElement>("[data-column-id]");
    const id = node?.dataset.columnId;
    if (id && deck.columns.some((column) => column.id === id)) {
      deckUi.activeColumnId = id;
    }
  }
</script>

<section
  bind:this={scroller}
  data-deck-scroller
  data-deck-display={deckDisplay.mode}
  aria-label={t("layout.deck")}
  {@attach scrollMemory({ key: deckScrollKey, axis: "x" })}
  onpointerdown={selectColumnFromEvent}
  onfocusin={selectColumnFromEvent}
  class={deckDisplay.mode === "tiles"
    ? "deck-tiles relative grid min-w-0 flex-1 grid-cols-[repeat(auto-fit,minmax(320px,1fr))] items-stretch overflow-y-auto overflow-x-hidden"
    : "relative flex min-w-0 flex-1 overflow-x-auto overflow-y-hidden"}
>
  {#each deck.columns as column, index (`${auth.selection}:${column.id}`)}
    {#if column.kind === "profile"}
      <ProfileColumn {column} {index} {preview} />
    {:else if column.kind === "thread"}
      <ThreadColumn {column} {index} {preview} />
    {:else if column.kind === "notifications"}
      <NotificationsColumn {column} {index} {preview} />
    {:else if column.kind === "messages"}
      <MessagesColumn {column} {index} {preview} />
    {:else if column.kind === "search"}
      <SearchColumn {column} {index} {preview} />
    {:else if column.kind === "topic"}
      <TopicColumn {column} {index} {preview} />
    {:else if isDeckFeedColumn(column)}
      <DeckColumn {column} {index} {preview} />
    {/if}
  {/each}

  <div
    class="flex shrink-0 flex-col border-r border-line last:border-r-0"
    style={`width:${addColumnWidth}px;min-width:${addColumnWidth}px`}
  >
    <header
      class="flex h-11 shrink-0 items-center border-b border-line bg-canvas px-4"
    >
      <h2 class="text-sm font-medium text-ink-muted">{t("deck.addColumn")}</h2>
    </header>
    <div class="p-4">
      <Button
        variant="outline"
        onclick={openDeckAddDialog}
        class="h-10 w-full justify-center gap-2 rounded-xl border-dashed border-line bg-transparent text-sm font-normal text-ink-muted hover:bg-panel-2 hover:text-ink"
      >
        <Plus data-icon="inline-start" />
        {t("deck.addColumn")}
      </Button>
    </div>
  </div>

  {#if deckDrag.dropX !== null && deckDisplay.mode !== "tiles"}
    <div
      class="pointer-events-none absolute inset-y-0 z-10 w-0.5 -translate-x-1/2 rounded-full bg-brand"
      style={`left:${deckDrag.dropX}px`}
      aria-hidden="true"
    ></div>
  {/if}
</section>

<style>
  :global(.deck-tiles > *) {
    width: auto !important;
    min-width: 0 !important;
    height: 100dvh;
    min-height: 0;
  }

  :global(.deck-tiles > * > header) {
    border-top: 0;
  }
</style>
