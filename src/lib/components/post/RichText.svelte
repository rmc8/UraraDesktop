<script lang="ts">
  import { openUrl } from "$lib/api/opener";
  import { isTauriRuntime } from "$lib/state/auth.svelte";
  import { openProfileView, openTopicView } from "$lib/state/navigation.svelte";
  import type { PostFacet } from "$lib/domain/post";
  import { splitRichText } from "$lib/domain/richText";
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

  const segments = $derived.by(() => {
    const seen = new Map<string, number>();
    return splitRichText(text, facets).map((segment) => {
      const facet = segment.facet;
      const identity =
        facet?.kind === "link"
          ? `link:${facet.uri}`
          : facet?.kind === "mention"
            ? `mention:${facet.did}`
            : facet?.kind === "tag"
              ? `tag:${facet.tag}`
              : "text";
      const base = `${identity}:${segment.text}`;
      const count = seen.get(base) ?? 0;
      seen.set(base, count + 1);
      return { ...segment, key: `${base}#${count}` };
    });
  });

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
    openTopicView(`#${tag}`);
  }
</script>

<p
  class={cn(
    "whitespace-pre-wrap break-words text-sm leading-relaxed text-ink",
    className,
  )}
>
  {#each segments as segment (segment.key)}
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
