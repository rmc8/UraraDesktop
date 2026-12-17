<script lang="ts">
  import EmbedMedia from "./EmbedMedia.svelte";
  import PostAvatar from "./PostAvatar.svelte";
  import { t } from "$lib/i18n.svelte";
  import { navigate } from "$lib/navigation.svelte";
  import { formatRelativeTime } from "$lib/time";
  import type { QuotedPost, QuoteUnavailable } from "$lib/post";

  let {
    record = null,
    unavailable = null,
  }: {
    record?: QuotedPost | null;
    unavailable?: QuoteUnavailable | null;
  } = $props();

  const reason = $derived(unavailable ?? (record ? null : "unsupported"));

  function openQuoted() {
    if (record?.uri) navigate({ kind: "thread", uri: record.uri });
  }
</script>

{#if record}
  <div class="overflow-hidden rounded-xl border border-line bg-panel-2/60">
    <div class="p-3.5">
      <button
        type="button"
        onclick={openQuoted}
        class="group flex w-full items-center gap-2 text-left"
      >
        <PostAvatar author={record.author} class="size-5 text-[10px]" />
        <span
          class="min-w-0 truncate text-sm font-medium text-ink group-hover:underline"
        >
          {record.author.name}
        </span>
        <span class="min-w-0 truncate text-xs text-ink-faint">
          @{record.author.handle}
        </span>
        {#if record.createdAt}
          <span class="ml-auto shrink-0 text-xs text-ink-faint">
            {formatRelativeTime(record.createdAt)}
          </span>
        {/if}
      </button>
      {#if record.text}
        <button
          type="button"
          onclick={openQuoted}
          class="mt-2 block w-full text-left"
        >
          <p class="line-clamp-6 whitespace-pre-wrap text-sm leading-relaxed text-ink">
            {record.text}
          </p>
        </button>
      {/if}
    </div>
    {#if record.media}
      <div class="px-3.5 pb-3.5">
        <EmbedMedia embed={record.media} compact />
      </div>
    {/if}
  </div>
{:else}
  <div
    class="rounded-xl border border-line bg-panel-2/60 px-4 py-3 text-sm text-ink-muted"
  >
    {t(`embed.quote.${reason ?? "unsupported"}`)}
  </div>
{/if}
