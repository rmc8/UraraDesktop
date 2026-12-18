<script lang="ts">
  import { onMount } from "svelte";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import SearchIcon from "@lucide/svelte/icons/search";
  import { env } from "$env/dynamic/public";
  import { Input } from "$lib/components/ui/input";
  import { t } from "$lib/state/i18n.svelte";

  interface GifFile {
    url?: string;
    width?: number;
    height?: number;
  }

  interface KlipyItem {
    id?: string | number;
    title?: string;
    file?: {
      xs?: { gif?: GifFile };
      sm?: { gif?: GifFile };
      md?: { gif?: GifFile };
      hd?: { gif?: GifFile };
    };
  }

  interface GifItem {
    id: string;
    preview: string;
    url: string;
    title: string;
  }

  let { onpick }: { onpick: (url: string) => void } = $props();

  const apiKey = (env.PUBLIC_KLIPY_API_KEY ?? "").trim();
  let term = $state("");
  let items = $state<GifItem[]>([]);
  let loading = $state(false);
  let error = $state("");
  let requestId = 0;

  function mapItem(item: KlipyItem, index: number): GifItem | null {
    const best =
      item.file?.md?.gif ?? item.file?.sm?.gif ?? item.file?.hd?.gif ?? item.file?.xs?.gif;
    const preview =
      item.file?.xs?.gif?.url ?? item.file?.sm?.gif?.url ?? best?.url;
    if (!best?.url || !preview) return null;
    return {
      id: String(item.id ?? index),
      preview,
      url: best.url,
      title: item.title ?? "",
    };
  }

  async function search(): Promise<void> {
    if (!apiKey) {
      error = t("compose.gifUnavailable");
      return;
    }
    const id = ++requestId;
    loading = true;
    error = "";
    try {
      const query = term.trim();
      const params = new URLSearchParams();
      params.set("per_page", "24");
      params.set("page", "1");
      if (query) params.set("q", query);
      const endpoint = `https://api.klipy.com/api/v1/${encodeURIComponent(apiKey)}/gifs/${query ? "search" : "trending"}?${params.toString()}`;
      const response = await fetch(endpoint);
      if (!response.ok) throw new Error(`HTTP ${response.status}`);
      const json: unknown = await response.json();
      if (id !== requestId) return;
      const data = (json as { data?: { data?: KlipyItem[] } }).data?.data ?? [];
      items = data
        .map(mapItem)
        .filter((item): item is GifItem => item !== null);
    } catch (fetchError) {
      if (id === requestId) {
        error = fetchError instanceof Error ? fetchError.message : String(fetchError);
      }
    } finally {
      if (id === requestId) loading = false;
    }
  }

  onMount(() => {
    void search();
  });
</script>

<div class="rounded-lg border border-line bg-panel p-2">
  <form
    onsubmit={(event) => {
      event.preventDefault();
      void search();
    }}
    class="relative flex items-center gap-2"
  >
    <div class="relative min-w-0 flex-1">
      <SearchIcon
        class="pointer-events-none absolute left-2.5 top-1/2 size-3.5 -translate-y-1/2 text-ink-faint"
      />
      <Input
        type="search"
        bind:value={term}
        placeholder={t("compose.gifPlaceholder")}
        aria-label={t("compose.gifPlaceholder")}
        class="h-8 rounded-lg border-line bg-panel-2 pl-8 pr-2 text-xs"
      />
    </div>
  </form>

  {#if loading}
    <div class="flex items-center justify-center gap-2 py-6 text-xs text-ink-faint">
      <LoaderCircle class="size-4 animate-spin" />
      {t("timeline.loading")}
    </div>
  {:else if error}
    <p class="px-1 py-4 text-xs leading-relaxed text-ink-faint">{error}</p>
  {:else if items.length === 0}
    <p class="px-1 py-4 text-xs text-ink-faint">{t("compose.gifEmpty")}</p>
  {:else}
    <div class="mt-2 grid max-h-56 grid-cols-3 gap-1 overflow-y-auto">
      {#each items as item (item.id)}
        <button
          type="button"
          onclick={() => onpick(item.url)}
          aria-label={item.title || t("compose.gifPick")}
          title={item.title}
          class="aspect-square overflow-hidden rounded-md bg-panel-2 transition-opacity hover:opacity-85"
        >
          <img
            src={item.preview}
            alt={item.title}
            loading="lazy"
            decoding="async"
            class="size-full object-cover"
          />
        </button>
      {/each}
    </div>
  {/if}
</div>
