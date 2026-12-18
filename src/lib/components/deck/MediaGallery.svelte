<script lang="ts">
  import Play from "@lucide/svelte/icons/play";
  import { t } from "$lib/state/i18n.svelte";
  import { openThreadView } from "$lib/state/navigation.svelte";
  import type { PostEmbed, TimelinePost } from "$lib/domain/post";

  let {
    posts,
    columns = 3,
  }: { posts: TimelinePost[]; columns?: number } = $props();

  interface GalleryMedia {
    url: string;
    alt: string;
    video: boolean;
  }

  function mediaFromEmbed(embed: PostEmbed | null | undefined): GalleryMedia | null {
    if (!embed) return null;
    if (embed.kind === "images") {
      const image = embed.images[0];
      return image ? { url: image.url, alt: image.alt, video: false } : null;
    }
    if (embed.kind === "video") {
      return embed.thumbnail
        ? { url: embed.thumbnail, alt: embed.alt?.trim() ?? "", video: true }
        : null;
    }
    if (embed.kind === "recordWithMedia") {
      const media = embed.media;
      if (media.kind === "images") {
        const image = media.images[0];
        return image ? { url: image.url, alt: image.alt, video: false } : null;
      }
      if (media.kind === "video") {
        return media.thumbnail
          ? { url: media.thumbnail, alt: media.alt?.trim() ?? "", video: true }
          : null;
      }
    }
    return null;
  }

  const items = $derived(
    posts
      .map((post) => ({ post, media: mediaFromEmbed(post.embed) }))
      .filter(
        (
          item,
        ): item is { post: TimelinePost; media: GalleryMedia } =>
          item.media !== null,
      ),
  );
  const gridColumns = $derived(Math.min(3, Math.max(1, Math.trunc(columns))));
</script>

<div
  class="grid gap-0.5 p-0.5"
  style={`grid-template-columns: repeat(${gridColumns}, minmax(0, 1fr));`}
>
  {#each items as { post, media } (post.id)}
    <button
      type="button"
      onclick={() => openThreadView(post.id)}
      aria-label={t("deck.openMediaPost", {
        name: post.author.name,
      })}
      title={media.alt || post.text}
      class="group relative block aspect-square cursor-pointer overflow-hidden bg-panel-2"
    >
      <img
        src={media.url}
        alt={media.alt}
        loading="lazy"
        decoding="async"
        class="block size-full object-cover transition-opacity group-hover:opacity-90"
      />
      {#if media.video}
        <span
          class="absolute right-1.5 top-1.5 grid size-6 place-items-center rounded-full bg-black/60 text-white"
          aria-hidden="true"
        >
          <Play class="size-3" fill="currentColor" />
        </span>
      {/if}
    </button>
  {/each}
</div>
