<script lang="ts">
  import Command from "@lucide/svelte/icons/command";
  import Search from "@lucide/svelte/icons/search";
  import {
    Card,
    CardContent,
    CardHeader,
    CardTitle,
  } from "$lib/components/ui/card";
  import { Input } from "$lib/components/ui/input";
  import { t } from "$lib/state/i18n.svelte";
  import { openSearchView } from "$lib/state/navigation.svelte";
  import { runColumnSearch, runSearch, searchState } from "$lib/state/search.svelte";
  import { openShortcutsDialog, visibleShortcuts } from "$lib/state/shortcuts.svelte";

  const shortcuts = $derived(visibleShortcuts());

  function submitSearch(event: SubmitEvent) {
    event.preventDefault();
    if (!searchState.query.trim()) return;
    const columnId = openSearchView();
    if (columnId) void runColumnSearch(columnId, searchState.query);
    else void runSearch();
  }
</script>

<aside
  class="hidden h-full w-[336px] shrink-0 flex-col gap-4 overflow-y-auto px-6 py-5 lg:flex"
>
  <form onsubmit={submitSearch} class="relative shrink-0">
    <Search
      class="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 text-ink-faint"
    />
    <Input
      type="search"
      bind:value={searchState.query}
      placeholder={t("search.placeholder")}
      aria-label={t("search.placeholder")}
      class="h-10 rounded-lg border-line bg-panel-2 pl-9 pr-14 text-sm text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
    />
    <kbd
      class="pointer-events-none absolute right-3 top-1/2 -translate-y-1/2 rounded-[5px] border border-line bg-panel px-1.5 py-0.5 font-mono text-xs leading-none text-ink-faint"
    >
      ⌘K
    </kbd>
  </form>

  <Card class="shrink-0 gap-0 py-0 ring-line">
    <CardHeader class="flex flex-row items-center justify-between px-4 pb-0 pt-4">
      <CardTitle class="text-sm">{t("shortcuts.title")}</CardTitle>
      <button
        type="button"
        aria-label={t("shortcuts.list")}
        title={t("shortcuts.list")}
        onclick={openShortcutsDialog}
        class="grid size-6 place-items-center rounded-md text-ink-faint transition-colors hover:bg-panel-2 hover:text-ink"
      >
        <Command />
      </button>
    </CardHeader>
    <CardContent class="px-4 pb-4 pt-3">
      <ul class="flex flex-col gap-2">
        {#each shortcuts as shortcut}
          <li
            class="flex h-7 items-center justify-between text-sm text-ink-muted"
          >
            <span>{t(shortcut.labelKey)}</span>
            <span class="flex items-center gap-1">
              {#each shortcut.keys as key}
                <kbd
                  class="inline-flex h-6 min-w-6 items-center justify-center rounded-[5px] border border-line bg-panel px-1.5 font-mono text-xs text-ink-faint"
                >
                  {key}
                </kbd>
              {/each}
            </span>
          </li>
        {/each}
      </ul>
    </CardContent>
  </Card>
</aside>
