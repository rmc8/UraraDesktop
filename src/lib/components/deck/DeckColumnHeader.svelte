<script lang="ts">
  import ChevronLeft from "@lucide/svelte/icons/chevron-left";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import GripVertical from "@lucide/svelte/icons/grip-vertical";
  import { Spinner } from "$lib/components/ui/spinner";
  import MoreHorizontal from "@lucide/svelte/icons/more-horizontal";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import SlidersHorizontal from "@lucide/svelte/icons/sliders-horizontal";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import { Button } from "$lib/components/ui/button";
  import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
  import { isDeckFeedColumn, type DeckColumn } from "$lib/domain/deckModel";
  import { deckUi, openColumnSettings } from "$lib/state/deckUi.svelte";
  import { layout } from "$lib/state/layout.svelte";
  import {
    deck,
    moveColumn,
    removeColumn,
    updateColumnSettings,
  } from "$lib/state/deck.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import { startColumnDrag } from "$lib/state/deckDrag.svelte";
  import DeckColumnIcon from "./DeckColumnIcon.svelte";

  let {
    column,
    index,
    title,
    count = null,
    refresh,
    refreshing = false,
    preview = false,
  }: {
    column: DeckColumn;
    index: number;
    title: string;
    count?: string | number | null;
    refresh?: () => void;
    refreshing?: boolean;
    preview?: boolean;
  } = $props();

  const active = $derived(
    !preview && layout.mode === "deck" && deckUi.activeColumnId === column.id,
  );
</script>

<header
  class={[
    "flex h-11 shrink-0 items-center gap-1 border-b border-line pl-2 pr-2 transition-colors",
    active ? "bg-panel" : "bg-canvas",
  ]}
>
  {#if !preview && deck.columns.length > 1}
    <button
      type="button"
      aria-label={`${t("deck.dragColumn")}: ${title}`}
      title={t("deck.dragColumn")}
      class="grid size-7 shrink-0 cursor-grab touch-none place-items-center rounded-lg text-ink-faint transition-colors hover:bg-panel-2 hover:text-ink active:cursor-grabbing"
      onpointerdown={(event) => startColumnDrag(event, column.id)}
    >
      <GripVertical />
    </button>
  {/if}
  <span
    class={[
      "grid size-7 shrink-0 place-items-center rounded-lg transition-colors",
      active ? "text-brand" : "text-ink-muted",
    ]}
    aria-hidden="true"
  >
    <DeckColumnIcon kind={column.kind} icon={column.settings?.icon ?? null} />
  </span>
  <h2
    class={[
      "min-w-0 flex-1 truncate text-sm font-semibold transition-colors",
      active ? "text-ink" : "text-ink-muted",
    ]}
  >
    {title}
  </h2>
  {#if count !== null && count !== undefined}
    <span
      class={[
        "font-mono text-xs tabular-nums",
        active ? "text-ink-muted" : "text-ink-faint",
      ]}
    >
      {count}
    </span>
  {/if}
  <DropdownMenu.Root>
    <DropdownMenu.Trigger>
      {#snippet child({ props })}
        <Button
          {...props}
          variant="ghost"
          size="icon-sm"
          aria-label={t("deck.columnMenu")}
          title={t("deck.columnMenu")}
          class="size-7 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
        >
          <MoreHorizontal />
        </Button>
      {/snippet}
    </DropdownMenu.Trigger>
    <DropdownMenu.Content align="end" class="w-44">
      <DropdownMenu.Item onSelect={() => openColumnSettings(column.id)}>
        <SlidersHorizontal data-icon="inline-start" />
        {t("deck.settingsTitle")}
      </DropdownMenu.Item>
      {#if isDeckFeedColumn(column)}
        <DropdownMenu.Separator />
        <DropdownMenu.CheckboxItem
          checked={column.settings?.hideReply
            ? column.settings.hideReply === "me"
            : Boolean(column.settings?.hideReplies)}
          disabled={preview}
          onCheckedChange={(checked) =>
            updateColumnSettings(column.id, {
              hideReply: checked ? "me" : "all",
              hideReplies: undefined,
            })}
        >
          {t("deck.hideReplies")}
        </DropdownMenu.CheckboxItem>
        <DropdownMenu.CheckboxItem
          checked={column.settings?.hideRepost
            ? column.settings.hideRepost === "none"
            : Boolean(column.settings?.hideReposts)}
          disabled={preview}
          onCheckedChange={(checked) =>
            updateColumnSettings(column.id, {
              hideRepost: checked ? "none" : "all",
              hideReposts: undefined,
            })}
        >
          {t("deck.hideReposts")}
        </DropdownMenu.CheckboxItem>
      {/if}
      <DropdownMenu.Separator />
      <DropdownMenu.Item
        disabled={preview || refreshing || !refresh}
        onSelect={() => refresh?.()}
      >
        {#if refreshing}
          <Spinner data-icon="inline-start" class="animate-spin" />
        {:else}
          <RefreshCw data-icon="inline-start" />
        {/if}
        {t("common.refresh")}
      </DropdownMenu.Item>
      <DropdownMenu.Item
        disabled={index === 0}
        onSelect={() => moveColumn(column.id, -1)}
      >
        <ChevronLeft data-icon="inline-start" />
        {t("deck.moveLeft")}
      </DropdownMenu.Item>
      <DropdownMenu.Item
        disabled={index === deck.columns.length - 1}
        onSelect={() => moveColumn(column.id, 1)}
      >
        <ChevronRight data-icon="inline-start" />
        {t("deck.moveRight")}
      </DropdownMenu.Item>
      <DropdownMenu.Separator />
      <DropdownMenu.Item
        variant="destructive"
        onSelect={() => removeColumn(column.id)}
      >
        <Trash2 data-icon="inline-start" />
        {t("deck.remove")}
      </DropdownMenu.Item>
    </DropdownMenu.Content>
  </DropdownMenu.Root>
</header>
