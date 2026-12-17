<script lang="ts">
  import Bookmark from "@lucide/svelte/icons/bookmark";
  import Ellipsis from "@lucide/svelte/icons/ellipsis";
  import Heart from "@lucide/svelte/icons/heart";
  import MessageSquare from "@lucide/svelte/icons/message-square";
  import Repeat2 from "@lucide/svelte/icons/repeat-2";
  import Share from "@lucide/svelte/icons/share";
  import PostAvatar from "./PostAvatar.svelte";
  import PostEmbed from "./PostEmbed.svelte";
  import { Button } from "$lib/components/ui/button";
  import { t } from "$lib/i18n.svelte";
  import { navigate } from "$lib/navigation.svelte";
  import type { TimelinePost } from "$lib/post";
  import {
    actionFor,
    toggleBookmark,
    toggleLike,
    toggleRepost,
  } from "$lib/postActions.svelte";
  import { formatRelativeTime } from "$lib/time";
  import { cn } from "$lib/utils";

  let { post, compact = false }: { post: TimelinePost; compact?: boolean } =
    $props();

  const action = $derived(actionFor(post));
  const liked = $derived(action.liked);
  const reposted = $derived(action.reposted);
  const bookmarked = $derived(action.bookmarked);
  const likes = $derived(
    Math.max(0, post.stats.likes + (liked ? 1 : 0) - (post.liked ? 1 : 0)),
  );
  const reposts = $derived(
    Math.max(
      0,
      post.stats.reposts + (reposted ? 1 : 0) - (post.reposted ? 1 : 0),
    ),
  );

  function openThread() {
    navigate({ kind: "thread", uri: post.id });
  }

  function openProfile() {
    const did = post.author.did;
    if (did) navigate({ kind: "profile", actor: did });
  }
</script>

<article
  class={cn(
    "group border-b border-line transition-colors hover:bg-panel-2/60",
    compact ? "px-4 py-4" : "px-6 py-5",
  )}
>
  <div class="flex items-start gap-3">
    <button
      type="button"
      disabled={!post.author.did}
      onclick={openProfile}
      aria-label={post.author.name}
      class="block size-10 shrink-0 overflow-hidden rounded-full cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand/55 disabled:cursor-default"
    >
      <PostAvatar author={post.author} class="size-full text-sm" />
    </button>

    <div class="min-w-0 flex-1">
      <div class="flex items-baseline gap-2">
        <button
          type="button"
          disabled={!post.author.did}
          onclick={openProfile}
          class="flex min-w-0 items-baseline gap-2 text-left hover:underline disabled:cursor-default disabled:no-underline"
        >
          <span class="truncate text-sm font-medium">{post.author.name}</span>
          <span class="truncate text-xs text-ink-faint">
            @{post.author.handle}
          </span>
        </button>
        <button
          type="button"
          onclick={openThread}
          class="shrink-0 text-xs tabular-nums text-ink-faint hover:underline"
        >
          · {formatRelativeTime(post.createdAt)}
        </button>
        {#if post.via}
          <span class="min-w-0 truncate text-xs text-ink-faint">
            {t("post.via", { client: post.via })}
          </span>
        {/if}
        <Button
          variant="ghost"
          size="icon-sm"
          class="ml-auto size-7 rounded-md text-ink-faint opacity-0 transition-[color,background-color,opacity] hover:bg-panel hover:text-ink focus-visible:opacity-100 group-hover:opacity-100 group-focus-within:opacity-100"
          aria-label={t("post.more")}
        >
          <Ellipsis />
        </Button>
      </div>

      {#if post.text}
        <p class="mt-2 whitespace-pre-wrap text-sm leading-relaxed text-ink">
          {post.text}
        </p>
      {/if}

      {#if post.embed}
        <div class="mt-3">
          <PostEmbed embed={post.embed} />
        </div>
      {/if}

      <div class="mt-3 flex items-center gap-1 text-ink-faint">
        <Button
          variant="ghost"
          size="sm"
          aria-label={t("thread.open")}
          onclick={openThread}
          class="h-8 gap-1.5 rounded-lg px-2 text-xs font-normal tabular-nums text-ink-faint hover:bg-panel-2 hover:text-ink"
        >
          <MessageSquare data-icon="inline-start" />
          {post.stats.replies}
        </Button>
        <Button
          variant="ghost"
          size="sm"
          disabled={action.pendingRepost}
          onclick={() => void toggleRepost(post)}
          class={cn(
            "h-8 gap-1.5 rounded-lg px-2 text-xs font-normal tabular-nums transition-colors",
            reposted
              ? "text-brand hover:text-brand"
              : "text-ink-faint hover:bg-panel-2 hover:text-ink",
          )}
        >
          <Repeat2 data-icon="inline-start" />
          {reposts}
        </Button>
        <Button
          variant="ghost"
          size="sm"
          disabled={action.pendingLike}
          aria-pressed={liked}
          onclick={() => void toggleLike(post)}
          class={cn(
            "h-8 gap-1.5 rounded-lg px-2 text-xs font-normal tabular-nums transition-colors",
            liked
              ? "text-danger hover:text-danger"
              : "text-ink-faint hover:bg-panel-2 hover:text-ink",
          )}
        >
          <Heart
            data-icon="inline-start"
            fill={liked ? "currentColor" : "none"}
          />
          {likes}
        </Button>
        <Button
          variant="ghost"
          size="icon-sm"
          class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
          aria-label={t("post.share")}
        >
          <Share />
        </Button>
        <Button
          variant="ghost"
          size="icon-sm"
          disabled={action.pendingBookmark}
          aria-pressed={bookmarked}
          onclick={() => void toggleBookmark(post)}
          class={cn(
            "ml-auto size-8 rounded-lg transition-colors",
            bookmarked
              ? "text-brand hover:text-brand"
              : "text-ink-faint hover:bg-panel-2 hover:text-ink",
          )}
          aria-label={t("post.bookmark")}
        >
          <Bookmark fill={bookmarked ? "currentColor" : "none"} />
        </Button>
      </div>
      {#if action.error}
        <p class="mt-1 text-xs leading-relaxed text-danger">
          {t("action.error", { detail: action.error.detail ?? "" })}
        </p>
      {/if}
    </div>
  </div>
</article>
