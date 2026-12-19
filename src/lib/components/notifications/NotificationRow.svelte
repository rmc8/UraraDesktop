<script lang="ts">
  import AtSign from "@lucide/svelte/icons/at-sign";
  import Bell from "@lucide/svelte/icons/bell";
  import Heart from "@lucide/svelte/icons/heart";
  import MessageCircle from "@lucide/svelte/icons/message-circle";
  import Quote from "@lucide/svelte/icons/quote";
  import Repeat from "@lucide/svelte/icons/repeat";
  import UserPlus from "@lucide/svelte/icons/user-plus";
  import type { GroupedNotification } from "$lib/domain/notificationGroups";
  import { notificationText } from "$lib/domain/notificationFormat";
  import { formatRelativeTime } from "$lib/domain/time";

  let {
    group,
    compact = false,
    onopen,
  }: {
    group: GroupedNotification;
    compact?: boolean;
    onopen: (group: GroupedNotification) => void;
  } = $props();

  const maxAvatars = 3;
  const shownActors = $derived(group.actors.slice(0, maxAvatars));
</script>

<button
  type="button"
  onclick={() => onopen(group)}
  class={[
    "flex w-full items-start border-b border-line text-left transition-colors hover:bg-ink/5",
    compact ? "gap-2.5 px-4 py-3" : "gap-3 px-6 py-4",
  ]}
>
  <span
    class={[
      "relative mt-0.5 grid shrink-0 place-items-center rounded-full bg-panel-2 text-ink-muted",
      compact ? "size-7" : "size-8",
    ]}
    aria-hidden="true"
  >
    {#if group.reason === "like"}
      <Heart class="text-ink-muted" />
    {:else if group.reason === "repost"}
      <Repeat class="text-ink-muted" />
    {:else if group.reason === "follow"}
      <UserPlus class="text-ink-muted" />
    {:else if group.reason === "mention"}
      <AtSign class="text-ink-muted" />
    {:else if group.reason === "reply"}
      <MessageCircle class="text-ink-muted" />
    {:else if group.reason === "quote"}
      <Quote class="text-ink-muted" />
    {:else}
      <Bell class="text-ink-muted" />
    {/if}
    {#if !group.isRead}
      <span
        class="absolute -right-0.5 -top-0.5 size-2 rounded-full bg-brand ring-2 ring-canvas"
        aria-hidden="true"
      ></span>
    {/if}
  </span>

  <span class="min-w-0 flex-1">
    <span class="flex items-center justify-between gap-3">
      <span class="flex min-w-0 items-center">
        {#each shownActors as actor, index (group.actorIds[index])}
          <span
            class={[
              "relative inline-grid shrink-0 place-items-center overflow-hidden rounded-full bg-panel-2 text-xs font-medium text-ink-muted ring-2 ring-canvas",
              compact ? "size-6" : "size-7",
              index > 0 ? "-ml-2" : "",
            ]}
          >
            {#if actor.avatar}
              <img
                src={actor.avatar}
                alt=""
                loading="lazy"
                class="size-full object-cover"
              />
            {:else}
              {actor.initial}
            {/if}
          </span>
        {/each}
      </span>
      <span class="shrink-0 text-xs tabular-nums text-ink-faint">
        {formatRelativeTime(group.latestIndexedAt)}
      </span>
    </span>

    <span
      class={[
        "mt-1.5 block line-clamp-2 text-pretty text-sm leading-relaxed [word-break:auto-phrase]",
        group.isRead ? "text-ink" : "font-medium text-ink",
      ]}
    >
      {notificationText(group)}
    </span>

    {#if group.previewText}
      <span
        class={[
          "mt-0.5 block break-words text-ink-muted",
          compact
            ? "line-clamp-2 text-xs leading-relaxed"
            : "line-clamp-3 text-sm leading-relaxed",
        ]}
      >
        {group.previewText}
      </span>
    {/if}
  </span>
</button>
