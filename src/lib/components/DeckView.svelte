<script lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import DeckAddColumnDialog from "./DeckAddColumnDialog.svelte";
  import DeckColumn from "./DeckColumn.svelte";
  import { Button } from "$lib/components/ui/button";
  import { deck } from "$lib/deck.svelte";
  import { t } from "$lib/i18n.svelte";

  let { preview = false }: { preview?: boolean } = $props();

  let pickerOpen = $state(false);
</script>

<section class="flex min-w-0 flex-1 overflow-x-auto">
  {#each deck.columns as column, index (column.id)}
    <DeckColumn {column} {index} {preview} />
  {/each}

  <div
    class="flex w-[340px] min-w-[340px] shrink-0 flex-col border-r border-line last:border-r-0"
  >
    <header
      class="flex h-11 shrink-0 items-center border-b border-line bg-canvas px-4"
    >
      <h2 class="text-sm font-medium text-ink-muted">{t("deck.addColumn")}</h2>
    </header>
    <div class="p-4">
      <Button
        variant="outline"
        onclick={() => (pickerOpen = true)}
        class="h-10 w-full justify-center gap-2 rounded-xl border-dashed border-line bg-transparent text-sm font-normal text-ink-muted hover:bg-panel-2 hover:text-ink"
      >
        <Plus data-icon="inline-start" />
        {t("deck.addColumn")}
      </Button>
    </div>
  </div>
</section>

<DeckAddColumnDialog bind:open={pickerOpen} {preview} />
