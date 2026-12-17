<script lang="ts">
  import ArrowUpRight from "@lucide/svelte/icons/arrow-up-right";
  import Bookmark from "@lucide/svelte/icons/bookmark";
  import Ellipsis from "@lucide/svelte/icons/ellipsis";
  import Heart from "@lucide/svelte/icons/heart";
  import MessageSquare from "@lucide/svelte/icons/message-square";
  import Repeat2 from "@lucide/svelte/icons/repeat-2";
  import Share from "@lucide/svelte/icons/share";
  import StandardSiteLogo from "./StandardSiteLogo.svelte";
  import { Button } from "$lib/components/ui/button";
  import type { DemoPost } from "$lib/demo";
  import { t } from "$lib/i18n.svelte";
  import { cn } from "$lib/utils";

  let { post, compact = false }: { post: DemoPost; compact?: boolean } =
    $props();

  const avatarTones: Record<DemoPost["author"]["tone"], string> = {
    teal: "#2d7a73",
    amber: "#8f5a25",
    rose: "#99514f",
    ink: "#454b57",
  };

  let likedOverride = $state<boolean | null>(null);
  let repostedOverride = $state<boolean | null>(null);
  let bookmarkedOverride = $state<boolean | null>(null);
  let likesDelta = $state(0);
  let repostsDelta = $state(0);

  const liked = $derived(likedOverride ?? post.liked ?? false);
  const reposted = $derived(repostedOverride ?? post.reposted ?? false);
  const bookmarked = $derived(bookmarkedOverride ?? post.bookmarked ?? false);
  const likes = $derived(Math.max(0, post.stats.likes + likesDelta));
  const reposts = $derived(Math.max(0, post.stats.reposts + repostsDelta));

  function toggleLike() {
    const next = !liked;
    likedOverride = next;
    likesDelta += next ? 1 : -1;
  }

  function toggleRepost() {
    const next = !reposted;
    repostedOverride = next;
    repostsDelta += next ? 1 : -1;
  }
</script>

<article
  class={cn(
    "group border-b border-line transition-colors hover:bg-panel-2/60",
    compact ? "px-4 py-4" : "px-6 py-5",
  )}
>
  <div class="flex gap-3">
    <div class="shrink-0">
      <div
        class="grid size-10 place-items-center rounded-full text-sm font-medium text-white"
        style="background-color: {avatarTones[post.author.tone]};"
      >
        {post.author.initial}
      </div>
    </div>

    <div class="min-w-0 flex-1">
      <div class="flex items-baseline gap-2">
        <span class="truncate text-sm font-medium">{post.author.name}</span>
        <span class="truncate text-xs text-ink-faint">@{post.author.handle}</span>
        <span class="text-xs tabular-nums text-ink-faint">· {post.time}</span>
        <Button
          variant="ghost"
          size="icon-sm"
          class="ml-auto size-7 rounded-md text-ink-faint opacity-0 transition-[color,background-color,opacity] hover:bg-panel hover:text-ink focus-visible:opacity-100 group-hover:opacity-100 group-focus-within:opacity-100"
          aria-label={t("post.more")}
        >
          <Ellipsis />
        </Button>
      </div>

      <p class="mt-2 whitespace-pre-wrap text-sm leading-relaxed text-ink">
        {post.text}
      </p>

      {#if post.embed}
        <a
          href="#standard-site"
          class="mt-3 block overflow-hidden rounded-xl border border-line bg-panel transition-colors hover:border-line-strong"
        >
          <div class="flex items-start gap-3 px-4 pt-4">
            <span
              class="grid size-8 shrink-0 place-items-center rounded-lg bg-brand-soft text-brand"
            >
              <StandardSiteLogo />
            </span>
            <div class="min-w-0">
              <div class="text-xs text-ink-faint">{post.embed.site}</div>
              <div
                class={cn(
                  "mt-1 font-medium leading-snug text-ink",
                  compact ? "text-sm" : "text-lg",
                )}
              >
                {post.embed.title}
              </div>
            </div>
          </div>
          <p class="mt-3 px-4 text-sm leading-relaxed text-ink-muted">
            {post.embed.description}
          </p>
          <div
            class="mt-3 flex items-center justify-between border-t border-line px-4 py-2.5 text-xs text-ink-faint"
          >
            <span>{post.embed.meta}</span>
            <span class="flex items-center gap-1 font-medium text-brand">
              {t("post.read")}
              <ArrowUpRight />
            </span>
          </div>
        </a>
      {/if}

      <div class="mt-3 flex items-center gap-1 text-ink-faint">
        <Button
          variant="ghost"
          size="sm"
          class="h-8 gap-1.5 rounded-lg px-2 text-xs font-normal tabular-nums text-ink-faint hover:bg-panel-2 hover:text-ink"
        >
          <MessageSquare data-icon="inline-start" />
          {post.stats.replies}
        </Button>
        <Button
          variant="ghost"
          size="sm"
          onclick={toggleRepost}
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
          onclick={toggleLike}
          class={cn(
            "h-8 gap-1.5 rounded-lg px-2 text-xs font-normal tabular-nums transition-colors",
            liked
              ? "text-danger hover:text-danger"
              : "text-ink-faint hover:bg-panel-2 hover:text-ink",
          )}
        >
          <Heart data-icon="inline-start" />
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
          onclick={() => (bookmarkedOverride = !bookmarked)}
          class={cn(
            "ml-auto size-8 rounded-lg transition-colors",
            bookmarked
              ? "text-brand hover:text-brand"
              : "text-ink-faint hover:bg-panel-2 hover:text-ink",
          )}
          aria-label={t("post.bookmark")}
        >
          <Bookmark />
        </Button>
      </div>
    </div>
  </div>
</article>
