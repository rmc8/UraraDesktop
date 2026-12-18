<script lang="ts">
  import { avatarColor, type PostAuthor } from "$lib/domain/post";
  import { cn } from "$lib/domain/utils";

  let {
    author,
    class: className = "",
  }: { author: PostAuthor; class?: string } = $props();
</script>

<div
  class={cn("shrink-0 overflow-hidden rounded-full", className)}
  style="background-color: {avatarColor(author.tone)};"
>
  {#if author.avatar}
    <img
      src={author.avatar}
      alt=""
      loading="lazy"
            decoding="async"
      class="block size-full object-cover"
    />
  {:else}
    <span class="grid size-full place-items-center font-medium text-white">
      {author.initial}
    </span>
  {/if}
</div>
