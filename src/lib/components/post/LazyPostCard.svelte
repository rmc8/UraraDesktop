<script lang="ts">
  import PostCard from "./PostCard.svelte";
  import type { TimelinePost } from "$lib/domain/post";

  let {
    post,
    compact = false,
    pinned = false,
    eager = false,
    active = true,
  }: {
    post: TimelinePost;
    compact?: boolean;
    pinned?: boolean;
    /** Render immediately instead of waiting for the viewport. */
    eager?: boolean;
    /** Whether the parent layout is currently visible. */
    active?: boolean;
  } = $props();

  let mounted = $state(false);
  let placeholder = $state<HTMLDivElement | null>(null);
  const estimateHeight = $derived(compact ? 152 : 188);

  $effect(() => {
    if (eager || typeof IntersectionObserver === "undefined") {
      mounted = true;
      return;
    }
    if (mounted || !active) return;
    const target = placeholder;
    if (!target) return;
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) {
          observer.disconnect();
          mounted = true;
        }
      },
      { rootMargin: "800px 0px" },
    );
    observer.observe(target);
    return () => observer.disconnect();
  });
</script>

{#if mounted}
  <PostCard {post} {compact} {pinned} />
{:else}
  <div
    bind:this={placeholder}
    data-post-id={post.id}
    aria-hidden="true"
    class="border-b border-line"
    style={`height:${estimateHeight}px;content-visibility:auto;contain-intrinsic-size:auto ${estimateHeight}px`}
  ></div>
{/if}
