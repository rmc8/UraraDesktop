<script lang="ts">
  import { onDestroy } from "svelte";
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import Copy from "@lucide/svelte/icons/copy";
  import Check from "@lucide/svelte/icons/check";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import Play from "@lucide/svelte/icons/play";
  import Square from "@lucide/svelte/icons/square";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { copyToClipboard } from "$lib/domain/clipboard";
  import { isTauriRuntime } from "$lib/state/auth.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import { goBack } from "$lib/state/navigation.svelte";
  import {
    clearExplorerEvents,
    disposeExplorerStream,
    explorerState,
    lookupCollection,
    lookupRecord,
    startExplorerStream,
    stopExplorerStream,
  } from "$lib/state/explorer.svelte";
  import { cn } from "$lib/domain/utils";

  type ExplorerMode = "record" | "collection" | "live";

  let mode = $state<ExplorerMode>("record");
  let uriDraft = $state("");
  let repoDraft = $state("");
  let collectionDraft = $state("");
  let liveCollection = $state("app.bsky.feed.post");
  let liveDid = $state("");
  let copiedUri = $state<string | null>(null);

  const recordJson = $derived(
    explorerState.record
      ? JSON.stringify(explorerState.record, null, 2)
      : "",
  );

  const modeButtons: { id: ExplorerMode; labelKey: string }[] = [
    { id: "record", labelKey: "explorer.record" },
    { id: "collection", labelKey: "explorer.collection" },
    { id: "live", labelKey: "explorer.live" },
  ];

  onDestroy(() => {
    void disposeExplorerStream();
  });

  async function copyUri(uri: string) {
    if (await copyToClipboard(uri)) {
      copiedUri = uri;
      setTimeout(() => {
        if (copiedUri === uri) copiedUri = null;
      }, 1500);
    }
  }

  function openRecordFromEvent(uri: string) {
    uriDraft = uri;
    mode = "record";
    void lookupRecord(uri);
  }

</script>

<main class="flex min-w-0 flex-1">
  <section class="flex min-w-0 flex-1 flex-col border-r border-line">
    <header class="shrink-0 border-b border-line bg-canvas">
      <div class="mx-auto flex h-11 w-full max-w-content items-center gap-1 px-6">
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("profile.back")}
          title={t("profile.back")}
          onclick={goBack}
          class="size-8 rounded-lg text-ink-muted hover:bg-panel-2 hover:text-ink"
        >
          <ArrowLeft />
        </Button>
        <h1 class="min-w-0 flex-1 truncate text-sm font-semibold">
          {t("explorer.title")}
        </h1>
      </div>
    </header>

    <div class="flex-1 overflow-y-auto">
      <div class="mx-auto flex w-full max-w-content flex-col gap-4 px-6 py-5">
        <div
          class="grid grid-cols-3 gap-1 rounded-lg border border-line bg-panel-2 p-1"
          role="group"
          aria-label={t("explorer.tabsLabel")}
        >
          {#each modeButtons as item (item.id)}
            <button
              type="button"
              aria-pressed={mode === item.id}
              onclick={() => (mode = item.id)}
              class={cn(
                "h-8 rounded-md px-2 text-xs transition-colors",
                mode === item.id
                  ? "bg-brand-soft font-medium text-brand"
                  : "text-ink-muted hover:bg-canvas hover:text-ink",
              )}
            >
              {t(item.labelKey)}
            </button>
          {/each}
        </div>

        {#if mode === "record"}
          <form
            onsubmit={(event) => {
              event.preventDefault();
              void lookupRecord(uriDraft);
            }}
            class="flex flex-col gap-2"
          >
            <p class="text-xs leading-relaxed text-ink-faint">
              {t("explorer.recordHint")}
            </p>
            <div class="flex items-center gap-2">
              <Input
                bind:value={uriDraft}
                placeholder="at://did:plc:.../app.bsky.feed.post/..."
                aria-label={t("explorer.uriPlaceholder")}
                class="h-9 rounded-lg border-line bg-panel-2 font-mono text-xs text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
              />
              <Button
                type="submit"
                size="sm"
                disabled={!isTauriRuntime() ||
                  explorerState.recordStatus === "loading" ||
                  !uriDraft.trim()}
                class="h-9 shrink-0 rounded-lg px-3 text-sm"
              >
                {t("explorer.lookup")}
              </Button>
            </div>
          </form>

          {#if explorerState.recordStatus === "loading"}
            <div class="flex items-center gap-2 py-8 text-xs text-ink-faint">
              <LoaderCircle class="size-4 animate-spin" />
              {t("timeline.loading")}
            </div>
          {:else if explorerState.recordStatus === "error"}
            <p class="text-xs leading-relaxed text-danger">
              {t("explorer.recordError", {
                detail: explorerState.recordError?.detail ?? "",
              })}
            </p>
          {:else if explorerState.record}
            {@const record = explorerState.record}
            <div class="rounded-lg border border-line">
              <div
                class="flex items-center justify-between gap-2 border-b border-line px-3 py-2"
              >
                <span class="min-w-0 truncate font-mono text-xs text-ink-muted">
                  {record.uri}
                </span>
                <Button
                  variant="ghost"
                  size="icon-sm"
                  aria-label={t("explorer.copy")}
                  title={t("explorer.copy")}
                  onclick={() => void copyUri(record.uri)}
                  class="size-7 shrink-0 rounded-md text-ink-faint hover:bg-panel-2 hover:text-ink"
                >
                  {#if copiedUri === record.uri}
                    <Check />
                  {:else}
                    <Copy />
                  {/if}
                </Button>
              </div>
              {#if record.cid}
                <div class="border-b border-line px-3 py-2 font-mono text-xs text-ink-faint">
                  {t("inspector.cid")}: {record.cid}
                </div>
              {/if}
              <pre class="max-h-[60vh] overflow-auto px-3 py-2 font-mono text-xs leading-relaxed text-ink-muted">{recordJson}</pre>
            </div>
          {/if}
        {:else if mode === "collection"}
          <form
            onsubmit={(event) => {
              event.preventDefault();
              void lookupCollection(repoDraft, collectionDraft, null);
            }}
            class="flex flex-col gap-2"
          >
            <p class="text-xs leading-relaxed text-ink-faint">
              {t("explorer.collectionHint")}
            </p>
            <Input
              bind:value={repoDraft}
              placeholder={t("explorer.repoPlaceholder")}
              aria-label={t("explorer.repoPlaceholder")}
              class="h-9 rounded-lg border-line bg-panel-2 font-mono text-xs text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
            />
            <div class="flex items-center gap-2">
              <Input
                bind:value={collectionDraft}
                placeholder={t("explorer.collectionPlaceholder")}
                aria-label={t("explorer.collectionPlaceholder")}
                class="h-9 rounded-lg border-line bg-panel-2 font-mono text-xs text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
              />
              <Button
                type="submit"
                size="sm"
                disabled={!isTauriRuntime() ||
                  explorerState.collectionStatus === "loading" ||
                  !repoDraft.trim() ||
                  !collectionDraft.trim()}
                class="h-9 shrink-0 rounded-lg px-3 text-sm"
              >
                {t("explorer.lookup")}
              </Button>
            </div>
          </form>

          {#if explorerState.collectionStatus === "loading" && !explorerState.page}
            <div class="flex items-center gap-2 py-8 text-xs text-ink-faint">
              <LoaderCircle class="size-4 animate-spin" />
              {t("timeline.loading")}
            </div>
          {:else if explorerState.collectionStatus === "error"}
            <p class="text-xs leading-relaxed text-danger">
              {t("explorer.collectionError", {
                detail: explorerState.collectionError?.detail ?? "",
              })}
            </p>
          {:else if explorerState.page}
            {@const page = explorerState.page}
            {#if page.records.length === 0}
              <p class="py-8 text-center text-sm text-ink-faint">
                {t("explorer.collectionEmpty")}
              </p>
            {:else}
              <div class="flex flex-col gap-2">
                {#each page.records as item (item.uri)}
                  <details class="rounded-lg border border-line">
                    <summary
                      class="cursor-pointer truncate px-3 py-2 font-mono text-xs text-ink-muted"
                    >
                      {item.uri}
                    </summary>
                    <pre class="max-h-72 overflow-auto border-t border-line px-3 py-2 font-mono text-xs leading-relaxed text-ink-muted">{JSON.stringify(item.value, null, 2)}</pre>
                  </details>
                {/each}
              </div>
              {#if page.cursor}
                <Button
                  variant="outline"
                  size="sm"
                  disabled={explorerState.collectionStatus === "loading"}
                  onclick={() =>
                    void lookupCollection(repoDraft, collectionDraft, page.cursor)}
                  class="h-8 self-center rounded-lg border-line px-3 text-xs"
                >
                  {t("common.loadMore")}
                </Button>
              {/if}
            {/if}
          {/if}
        {:else}
          <div class="flex flex-col gap-3">
            <p class="text-xs leading-relaxed text-ink-faint">
              {t("explorer.liveHint")}
            </p>
            <div class="grid gap-2 sm:grid-cols-2">
              <label class="flex flex-col gap-1 text-xs text-ink-muted">
                <span>{t("explorer.collectionLabel")}</span>
                <Input
                  bind:value={liveCollection}
                  disabled={explorerState.streamRunning}
                  placeholder="app.bsky.feed.post"
                  class="h-9 rounded-lg border-line bg-panel-2 font-mono text-xs text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
                />
              </label>
              <label class="flex flex-col gap-1 text-xs text-ink-muted">
                <span>{t("explorer.didLabel")}</span>
                <Input
                  bind:value={liveDid}
                  disabled={explorerState.streamRunning}
                  placeholder="did:plc:..."
                  class="h-9 rounded-lg border-line bg-panel-2 font-mono text-xs text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
                />
              </label>
            </div>
            <div class="flex flex-wrap items-center gap-2">
              {#if explorerState.streamRunning}
                <Button
                  variant="outline"
                  size="sm"
                  onclick={() => void stopExplorerStream()}
                  class="h-8 gap-1.5 rounded-lg border-line px-3 text-xs"
                >
                  <Square data-icon="inline-start" />
                  {t("explorer.stop")}
                </Button>
                <span class="flex items-center gap-1.5 text-xs text-brand">
                  <span class="size-2 rounded-full bg-brand" aria-hidden="true"></span>
                  {t("explorer.running")}
                </span>
              {:else}
                <Button
                  size="sm"
                  disabled={!isTauriRuntime()}
                  onclick={() =>
                    void startExplorerStream(liveCollection, liveDid)}
                  class="h-8 gap-1.5 rounded-lg px-3 text-xs"
                >
                  <Play data-icon="inline-start" />
                  {t("explorer.start")}
                </Button>
              {/if}
              {#if explorerState.events.length > 0}
                <Button
                  variant="ghost"
                  size="sm"
                  onclick={clearExplorerEvents}
                  class="h-8 rounded-lg px-2 text-xs text-ink-muted hover:text-ink"
                >
                  {t("explorer.clear")}
                </Button>
              {/if}
              {#if explorerState.streamError}
                <p class="w-full text-xs leading-relaxed text-danger">
                  {explorerState.streamError}
                </p>
              {/if}
            </div>
            {#if explorerState.events.length === 0}
              <p class="py-8 text-center text-sm text-ink-faint">
                {t("explorer.eventsEmpty")}
              </p>
            {:else}
              <div class="overflow-hidden rounded-lg border border-line">
                {#each explorerState.events as event (`${event.uri}:${event.seq}`)}
                  <button
                    type="button"
                    onclick={() => openRecordFromEvent(event.uri)}
                    class="flex w-full items-start gap-2 border-b border-line px-3 py-2 text-left transition-colors last:border-b-0 hover:bg-panel-2"
                  >
                    <span
                      class={cn(
                        "mt-0.5 shrink-0 rounded px-1.5 py-0.5 font-mono text-[10px] uppercase",
                        event.operation === "create"
                          ? "bg-brand-soft text-brand"
                          : event.operation === "delete"
                            ? "bg-danger/15 text-danger"
                            : "bg-panel-2 text-ink-muted",
                      )}
                    >
                      {event.operation}
                    </span>
                    <span class="min-w-0 flex-1">
                      <span class="block truncate font-mono text-xs text-ink">
                        {event.collection}
                      </span>
                      <span class="block truncate font-mono text-[11px] text-ink-faint">
                        {event.did} · {event.rkey}
                      </span>
                    </span>
                  </button>
                {/each}
              </div>
            {/if}
          </div>
        {/if}
      </div>
    </div>
  </section>
</main>
