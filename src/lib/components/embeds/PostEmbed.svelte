<script lang="ts">
  import EmbedMedia from "./EmbedMedia.svelte";
  import QuoteEmbed from "./QuoteEmbed.svelte";
  import type { PostEmbed } from "$lib/domain/post";

  let { embed }: { embed: PostEmbed } = $props();
</script>

{#if embed.kind === "external" || embed.kind === "images" || embed.kind === "video"}
  <EmbedMedia {embed} />
{:else if embed.kind === "record"}
  <QuoteEmbed
    record={embed.record}
    collection={embed.collection}
    unavailable={embed.unavailable}
  />
{:else}
  <div class="flex flex-col gap-2">
    <EmbedMedia embed={embed.media} />
    <QuoteEmbed
      record={embed.record}
      collection={embed.collection}
      unavailable={embed.unavailable}
    />
  </div>
{/if}
