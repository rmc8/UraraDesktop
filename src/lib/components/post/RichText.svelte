<script lang="ts">
    import { onDestroy } from "svelte";
  import Check from "@lucide/svelte/icons/check";
  import Copy from "@lucide/svelte/icons/copy";
  import Hash from "@lucide/svelte/icons/hash";
  import Pen from "@lucide/svelte/icons/pen";
  import { openUrl } from "$lib/api/opener";
  import * as ContextMenu from "$lib/components/ui/context-menu";
  import { copyToClipboard } from "$lib/domain/clipboard";
  import { isTauriRuntime } from "$lib/state/auth.svelte";
  import { openComposer } from "$lib/state/compose.svelte";
  import { t } from "$lib/state/i18n.svelte";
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

  let activeMenuKey = $state<string | null>(null);
  let copiedTag = $state<string | null>(null);
  let copyTimer: ReturnType<typeof setTimeout> | undefined;

  onDestroy(() => clearTimeout(copyTimer));

  function openTag(event: MouseEvent, key: string, tag: string) {
    event.preventDefault();
    event.stopPropagation();
    if (activeMenuKey === key) return;
    openTopicView(`#${tag}`);
  }

  async function copyTag(tag: string) {
    if (!(await copyToClipboard(`#${tag}`))) return;
    copiedTag = tag;
    clearTimeout(copyTimer);
    copyTimer = setTimeout(() => (copiedTag = null), 1500);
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
        aria-label={segment.text}
        class="break-words text-brand hover:underline"
        >{segment.text}</a
      >
    {:else if facet?.kind === "mention"}
      <button
        type="button"
        onclick={(event) => openMention(event, facet.did)}
        aria-label={segment.text}
        class="inline cursor-pointer text-brand hover:underline"
        >{segment.text}</button
      >
    {:else if facet?.kind === "tag"}
      {@const tagKey = segment.key}
      {@const tag = facet.tag}
      <ContextMenu.Root
        open={activeMenuKey === tagKey}
        onOpenChange={(open) => {
          if (open) activeMenuKey = tagKey;
          else if (activeMenuKey === tagKey) activeMenuKey = null;
        }}
      >
        <ContextMenu.Trigger>
          {#snippet child({ props })}
            <button
              {...props}
              type="button"
              tabindex="0"
              onclick={(event) => openTag(event, tagKey, tag)}
              aria-label={segment.text}
              class="inline cursor-pointer text-brand hover:underline"
            >
              {segment.text}
            </button>
          {/snippet}
        </ContextMenu.Trigger>
        <ContextMenu.Content class="w-52">
          <ContextMenu.Item
            onSelect={() => openTopicView(`#${tag}`)}
          >
            <Hash data-icon="inline-start" />
            {t("hashtag.open")}
          </ContextMenu.Item>
          <ContextMenu.Item
            onSelect={() => openComposer(`#${tag}`)}
          >
            <Pen data-icon="inline-start" />
            {t("hashtag.compose")}
          </ContextMenu.Item>
          <ContextMenu.Item onSelect={() => void copyTag(tag)}>
            {#if copiedTag === tag}
              <Check data-icon="inline-start" />
              {t("post.copied")}
            {:else}
              <Copy data-icon="inline-start" />
              {t("hashtag.copy")}
            {/if}
          </ContextMenu.Item>
        </ContextMenu.Content>
      </ContextMenu.Root>
    {:else}
      {segment.text}
    {/if}
  {/each}
  <span class="sr-only" aria-live="polite">
    {copiedTag ? t("post.copied") : ""}
  </span>
</p>
