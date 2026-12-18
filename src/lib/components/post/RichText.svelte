<script lang="ts">
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { isTauriRuntime } from "$lib/state/auth.svelte";
  import { openProfileView, openSearchView } from "$lib/state/navigation.svelte";
  import type { PostFacet } from "$lib/domain/post";
  import { splitRichText } from "$lib/domain/richText";
  import { runColumnSearch, runSearch } from "$lib/state/search.svelte";
  import { cn } from "$lib/domain/utils";

  let {
    text,
    facets = null,
    class: className = "",
  }: {
    text: string;
    facets?: PostFacet[] | null;
    class?: string;
  } = $props();

  const segments = $derived(splitRichText(text, facets));

  async function openLink(event: MouseEvent, uri: string) {
    event.preventDefault();
    event.stopPropagation();
    if (isTauriRuntime()) {
      try {
        await openUrl(uri);
        return;
      } catch {
        // Fall through to window.open for preview/web contexts.
      }
    }
    window.open(uri, "_blank", "noopener,noreferrer");
  }

  function openMention(event: MouseEvent, did: string) {
    event.preventDefault();
    event.stopPropagation();
    openProfileView(did);
  }

  function openTag(event: MouseEvent, tag: string) {
    event.preventDefault();
    event.stopPropagation();
    const columnId = openSearchView();
    if (columnId) void runColumnSearch(columnId, `#${tag}`);
    else void runSearch(`#${tag}`);
  }
</script>

<p
  class={cn(
    "whitespace-pre-wrap break-words text-sm leading-relaxed text-ink",
    className,
  )}
>
  {#each segments as segment, index (index)}
    {@const facet = segment.facet}
    {#if facet?.kind === "link"}
      <a
        href={facet.uri}
        onclick={(event) => void openLink(event, facet.uri)}
        class="break-words text-brand hover:underline"
        >{segment.text}</a
      >
    {:else if facet?.kind === "mention"}
      <button
        type="button"
        onclick={(event) => openMention(event, facet.did)}
        class="inline cursor-pointer text-brand hover:underline"
        >{segment.text}</button
      >
    {:else if facet?.kind === "tag"}
      <button
        type="button"
        onclick={(event) => openTag(event, facet.tag)}
        class="inline cursor-pointer text-brand hover:underline"
        >{segment.text}</button
      >
    {:else}
      {segment.text}
    {/if}
  {/each}
</p>
