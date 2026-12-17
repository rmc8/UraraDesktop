<script lang="ts">
  import Icon from "./Icon.svelte";
  import type { DemoPost } from "$lib/demo";

  let { post }: { post: DemoPost } = $props();

  const avatarTones: Record<DemoPost["author"]["tone"], string> = {
    teal: "linear-gradient(135deg, #3f8f88, #79c9c0)",
    amber: "linear-gradient(135deg, #d89a5b, #f0c58f)",
    rose: "linear-gradient(135deg, #c67674, #e8a7a1)",
    ink: "linear-gradient(135deg, #4a4f5a, #7b8491)",
  };

  const embedTones: Record<NonNullable<DemoPost["embed"]>["tone"], string> = {
    teal: "linear-gradient(135deg, #2d7a73 0%, #5fb1a8 58%, #f0c58f 130%)",
    amber: "linear-gradient(135deg, #c07c3e 0%, #e7b07a 60%, #f3d7b6 120%)",
    ink: "linear-gradient(135deg, #2e3440 0%, #5b6474 62%, #8d97a8 120%)",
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
  class="group border-b border-line px-6 py-5 transition-colors hover:bg-panel-2/55"
>
  <div class="flex gap-3.5">
    <div class="relative shrink-0">
      <div
        class="grid h-10 w-10 place-items-center rounded-full text-[13px] font-semibold text-white shadow-sm"
        style="background: {avatarTones[post.author.tone]};"
      >
        {post.author.initial}
      </div>
    </div>

    <div class="min-w-0 flex-1">
      <div class="flex items-baseline gap-2">
        <span class="truncate text-[13.5px] font-semibold">{post.author.name}</span>
        <span class="truncate text-[12px] text-ink-faint">@{post.author.handle}</span>
        <span class="text-[11px] text-ink-faint">· {post.time}</span>
        <button
          type="button"
          class="ml-auto rounded-lg p-1.5 text-ink-faint opacity-0 transition hover:bg-panel hover:text-ink group-hover:opacity-100"
          aria-label="その他"
        >
          <Icon name="more" size={16} />
        </button>
      </div>

      <p class="mt-1.5 whitespace-pre-wrap text-[14px] leading-[1.75] text-ink/90">
        {post.text}
      </p>

      {#if post.embed}
        <a
          href="#standard-site"
          class="mt-3.5 block overflow-hidden rounded-2xl border border-line bg-panel-2 transition hover:border-line-strong hover:shadow-sm"
        >
          <div
            class="relative h-[104px] px-4 py-3"
            style="background: {embedTones[post.embed.tone]};"
          >
            <div class="flex items-center gap-1.5 text-[10.5px] font-medium text-white/85">
              <Icon name="file" size={13} />
              {post.embed.site}
            </div>
            <div class="mt-3 max-w-[92%] font-display text-[18px] leading-snug text-white">
              {post.embed.title}
            </div>
            <div
              class="absolute -bottom-7 -right-5 h-24 w-24 rounded-full border border-white/20 bg-white/10"
            ></div>
            <div
              class="absolute -bottom-12 right-10 h-24 w-24 rounded-full border border-white/15 bg-white/10"
            ></div>
          </div>
          <div class="px-4 py-3">
            <p class="text-[12.5px] leading-relaxed text-ink-muted">
              {post.embed.description}
            </p>
            <div class="mt-2 flex items-center justify-between text-[11px] text-ink-faint">
              <span>{post.embed.meta}</span>
              <span class="flex items-center gap-1 text-brand">
                読む
                <Icon name="arrow-up-right" size={13} />
              </span>
            </div>
          </div>
        </a>
      {/if}

      <div class="mt-3.5 flex items-center gap-1 text-ink-faint">
        <button
          type="button"
          class="flex items-center gap-1.5 rounded-lg px-2 py-1.5 text-[11.5px] transition hover:bg-brand-soft hover:text-brand"
        >
          <Icon name="reply" size={16} />
          {post.stats.replies}
        </button>
        <button
          type="button"
          onclick={toggleRepost}
          class="flex items-center gap-1.5 rounded-lg px-2 py-1.5 text-[11.5px] transition hover:bg-brand-soft hover:text-brand
            {reposted ? 'text-brand' : ''}"
        >
          <Icon name="repost" size={16} />
          {reposts}
        </button>
        <button
          type="button"
          onclick={toggleLike}
          class="flex items-center gap-1.5 rounded-lg px-2 py-1.5 text-[11.5px] transition
            {liked ? 'text-[#d4695a]' : 'hover:bg-brand-soft hover:text-brand'}"
        >
          <Icon name="heart" size={16} />
          {likes}
        </button>
        <button
          type="button"
          class="flex items-center gap-1.5 rounded-lg px-2 py-1.5 text-[11.5px] transition hover:bg-brand-soft hover:text-brand"
        >
          <Icon name="share" size={16} />
        </button>
        <button
          type="button"
          onclick={() => (bookmarkedOverride = !bookmarked)}
          class="ml-auto rounded-lg p-2 transition hover:bg-brand-soft hover:text-brand
            {bookmarked ? 'text-brand' : ''}"
          aria-label="ブックマーク"
        >
          <Icon name="bookmark" size={16} />
        </button>
      </div>
    </div>
  </div>
</article>
