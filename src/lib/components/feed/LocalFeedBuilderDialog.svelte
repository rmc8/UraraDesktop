<script lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { QUICK_FILTERS, type QuickFilterId } from "$lib/domain/quickFilter";
  import { t } from "$lib/state/i18n.svelte";
  import {
    applyLocalFeed,
    closeLocalFeedBuilder,
    createLocalFeed,
    localFeedUi,
    localFeedsState,
    removeLocalFeed,
  } from "$lib/state/localFeeds.svelte";

  let name = $state("");
  let selected = $state<QuickFilterId[]>([]);

  function toggleFilter(id: QuickFilterId) {
    selected = selected.includes(id)
      ? selected.filter((item) => item !== id)
      : [...selected, id];
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    const feed = createLocalFeed(name, selected);
    if (!feed) return;
    name = "";
    selected = [];
    applyLocalFeed(feed.id);
    closeLocalFeedBuilder();
  }
</script>

<Dialog.Root
  open={localFeedUi.open}
  onOpenChange={(open) => {
    if (!open) closeLocalFeedBuilder();
  }}
>
  <Dialog.Content class={settingsDialogClass("small")}>
    <Dialog.Header>
      <Dialog.Title>{t("localFeeds.builderTitle")}</Dialog.Title>
      <Dialog.Description>{t("localFeeds.description")}</Dialog.Description>
    </Dialog.Header>

    <div class="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto pr-1">
      <form onsubmit={submit} class="flex flex-col gap-3">
        <label class="flex flex-col gap-1 text-xs text-ink-muted">
          <span>{t("localFeeds.name")}</span>
          <Input
            bind:value={name}
            maxlength={60}
            placeholder={t("localFeeds.namePlaceholder")}
            class="h-9 rounded-lg border-line bg-panel-2 text-sm text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
          />
        </label>
        <div class="flex flex-col gap-2">
          <span class="text-xs font-medium text-ink-muted">
            {t("localFeeds.filters")}
          </span>
          <div class="grid grid-cols-2 gap-1.5">
            {#each QUICK_FILTERS as filter (filter.id)}
              {@const active = selected.includes(filter.id)}
              <button
                type="button"
                aria-pressed={active}
                onclick={() => toggleFilter(filter.id)}
                class="h-8 rounded-lg border px-2.5 text-left text-xs transition-colors"
                class:border-brand={active}
                class:bg-brand-soft={active}
                class:text-brand={active}
                class:border-line={!active}
                class:bg-panel={!active}
                class:text-ink-muted={!active}
                class:hover:text-ink={!active}
              >
                {t(filter.labelKey)}
              </button>
            {/each}
          </div>
        </div>
        <Button
          type="submit"
          size="sm"
          disabled={!name.trim()}
          class="h-8 gap-1.5 self-end rounded-lg px-3 text-sm font-medium"
        >
          <Plus data-icon="inline-start" />
          {t("localFeeds.create")}
        </Button>
      </form>

      <section class="flex flex-col gap-2">
        <h2 class="text-xs font-medium text-ink-muted">
          {t("localFeeds.saved")}
        </h2>
        {#if localFeedsState.items.length === 0}
          <p class="text-xs text-ink-faint">{t("localFeeds.empty")}</p>
        {:else}
          <div class="flex flex-col gap-1">
            {#each localFeedsState.items as feed (feed.id)}
              <div
                class="flex items-center justify-between gap-2 rounded-lg border border-line px-3 py-2"
              >
                <button
                  type="button"
                  onclick={() => {
                    applyLocalFeed(feed.id);
                    closeLocalFeedBuilder();
                  }}
                  class="min-w-0 flex-1 text-left"
                >
                  <span class="block truncate text-sm text-ink">
                    {feed.name}
                  </span>
                  <span class="block truncate text-xs text-ink-faint">
                    {feed.filters.length === 0
                      ? t("localFeeds.noFilters")
                      : feed.filters
                          .map((id) => {
                            const filter = QUICK_FILTERS.find(
                              (item) => item.id === id,
                            );
                            return filter ? t(filter.labelKey) : id;
                          })
                          .join(" · ")}
                  </span>
                </button>
                <Button
                  variant="ghost"
                  size="icon-sm"
                  aria-label={t("localFeeds.delete")}
                  title={t("localFeeds.delete")}
                  onclick={() => removeLocalFeed(feed.id)}
                  class="size-7 shrink-0 rounded-md text-ink-faint hover:bg-panel-2 hover:text-danger"
                >
                  <Trash2 />
                </Button>
              </div>
            {/each}
          </div>
        {/if}
      </section>
    </div>

    <Dialog.Footer>
      <Button
        variant="outline"
        size="sm"
        onclick={closeLocalFeedBuilder}
        class="h-8 rounded-lg px-3 text-sm font-medium"
      >
        {t("common.close")}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
