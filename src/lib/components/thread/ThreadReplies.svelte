<script lang="ts">
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import PostCard from "../post/PostCard.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import type { ThreadReply } from "$lib/domain/threadModel";

  let { replies }: { replies: ThreadReply[] } = $props();

  const VISIBLE_LIMIT = 3;

  let collapsed = $state<Record<string, boolean>>({});
  let expanded = $state<Record<string, boolean>>({});

  function toggleCollapsed(id: string): void {
    collapsed = { ...collapsed, [id]: !collapsed[id] };
  }

  function expandAll(id: string): void {
    expanded = { ...expanded, [id]: true };
  }
</script>

{#snippet replyTree(reply: ThreadReply, level: number)}
  {@const id = reply.post.id}
  {@const isCollapsed = Boolean(collapsed[id])}
  {@const isExpanded = Boolean(expanded[id])}
  {@const visibleReplies = isExpanded
    ? reply.replies
    : reply.replies.slice(0, VISIBLE_LIMIT)}
  <div class={level > 0 ? "ml-2 border-l border-line pl-1" : ""}>
    <PostCard post={reply.post} compact />
    {#if reply.replies.length > 0}
      <div class="flex items-center gap-1 py-1 pl-2 text-xs text-ink-faint">
        <button
          type="button"
          aria-expanded={!isCollapsed}
          onclick={() => toggleCollapsed(id)}
          class="inline-flex items-center gap-1 rounded-md px-1.5 py-0.5 transition-colors hover:bg-panel-2 hover:text-ink"
        >
          {#if isCollapsed}
            <ChevronRight />
          {:else}
            <ChevronDown />
          {/if}
          {isCollapsed
            ? t("thread.showReplies", { count: reply.replies.length })
            : t("thread.hideReplies")}
        </button>
      </div>
    {/if}
    {#if !isCollapsed}
      {#each visibleReplies as child (child.post.id)}
        {@render replyTree(child, level + 1)}
      {/each}
      {#if !isExpanded && reply.replies.length > VISIBLE_LIMIT}
        <button
          type="button"
          onclick={() => expandAll(id)}
          class="my-1 ml-2 rounded-md px-1.5 py-0.5 text-xs text-brand transition-colors hover:bg-panel-2"
        >
          {t("thread.showMoreReplies", {
            count: reply.replies.length - VISIBLE_LIMIT,
          })}
        </button>
      {/if}
    {/if}
  </div>
{/snippet}

<div>
  {#each replies as reply (reply.post.id)}
    {@render replyTree(reply, 0)}
  {/each}
</div>
