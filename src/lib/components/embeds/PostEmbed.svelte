<script lang="ts">
  import EmbedMedia from "./EmbedMedia.svelte";
  import QuoteEmbed from "./QuoteEmbed.svelte";
  import type { PostEmbed as PostEmbedModel } from "$lib/domain/post";

  let {
    embed,
    quotedCid = null,
  }: {
    embed: PostEmbedModel;
    quotedCid?: string | null;
  } = $props();
</script>

{#if embed.kind === "external" || embed.kind === "images" || embed.kind === "video"}
  <EmbedMedia {embed} />
{:else if embed.kind === "record"}
  <QuoteEmbed
    record={embed.record}
    collection={embed.collection}
    unavailable={embed.unavailable}
    {quotedCid}
  />
{:else}
  <div class="flex flex-col gap-2">
    <EmbedMedia embed={embed.media} />
    <QuoteEmbed
      record={embed.record}
      collection={embed.collection}
      unavailable={embed.unavailable}
      {quotedCid}
    />
  </div>
{/if}
