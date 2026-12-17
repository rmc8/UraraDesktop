<script lang="ts">
  import { untrack } from "svelte";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import DeckColumnHeader from "./DeckColumnHeader.svelte";
  import TimelineState from "./TimelineState.svelte";
  import { Button } from "$lib/components/ui/button";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/auth.svelte";
  import { columnWidth, type DeckUtilityColumn } from "$lib/deck.svelte";
  import { t } from "$lib/i18n.svelte";
  import { accountScrollKey, scrollMemory } from "$lib/scrollMemory";
  import { openProfileView, openThreadView } from "$lib/navigation.svelte";
  import {
    loadMoreNotifications,
    loadNotifications,
    notificationsState,
    type NotificationItem,
  } from "$lib/notifications.svelte";
  import { formatRelativeTime } from "$lib/time";

  let {
    column,
    index,
    preview = false,
  }: { column: DeckUtilityColumn; index: number; preview?: boolean } = $props();

  const width = $derived(columnWidth(column));
  const scrollKey = $derived(
    accountScrollKey(auth.account?.did, `column:${column.id}`),
  );

  const knownReasons = new Set([
    "like",
    "repost",
    "follow",
    "mention",
    "reply",
    "quote",
  ]);

  function openNotification(item: NotificationItem) {
    if (item.reason === "like" || item.reason === "repost") {
      if (item.reasonSubject) {
        openThreadView(item.reasonSubject);
        return;
      }
    } else if (
      item.reason === "mention" ||
      item.reason === "reply" ||
      item.reason === "quote"
    ) {
      openThreadView(item.id);
      return;
    }
    if (item.author.did) {
      openProfileView(item.author.did);
    }
  }

  function notificationText(item: NotificationItem): string {
    const reason = knownReasons.has(item.reason) ? item.reason : "other";
    return t(`notifications.reason.${reason}`, { name: item.author.name });
  }

  $effect(() => {
    const ready = auth.status === "ready" && Boolean(auth.account);
    void auth.selection;
    if (preview || !ready || !isTauriRuntime()) return;
    untrack(() => {
      if (notificationsState.status === "idle") void loadNotifications();
    });
  });

  let sentinel = $state<HTMLDivElement | null>(null);

  $effect(() => {
    const target = sentinel;
    if (
      !target ||
      notificationsState.status !== "ready" ||
      !notificationsState.cursor ||
      notificationsState.loadingMore ||
      notificationsState.loadMoreError
    ) {
      return;
    }
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) {
          void loadMoreNotifications();
        }
      },
      { rootMargin: "400px 0px" },
    );
    observer.observe(target);
    return () => observer.disconnect();
  });
</script>

<div
  data-column-id={column.id}
  style={`width:${width}px;min-width:${width}px`}
  class="flex shrink-0 flex-col border-r border-line last:border-r-0"
>
  <DeckColumnHeader
    {column}
    {index}
    title={t("notifications.title")}
    count={notificationsState.status === "ready"
      ? notificationsState.items.length
      : null}
    {preview}
    refresh={() => void loadNotifications(true)}
    refreshing={notificationsState.status === "loading"}
  />

  <div
    use:scrollMemory={scrollKey}
    class="min-h-0 flex-1 overflow-x-hidden overflow-y-auto"
  >
    {#if preview ||
      !isTauriRuntime() ||
      (auth.status !== "ready" && !isAuthInProgress())}
      <TimelineState message={t("timeline.signedOut")} />
    {:else if auth.status !== "ready"}
      <TimelineState loading message={t("timeline.loading")} />
    {:else if notificationsState.status === "idle" ||
      notificationsState.status === "loading"}
      <TimelineState loading message={t("notifications.loading")} />
    {:else if notificationsState.status === "error"}
      <TimelineState
        message={t("notifications.error", {
          detail: notificationsState.error?.detail ?? "",
        })}
        onRetry={() => void loadNotifications(true)}
      />
    {:else if notificationsState.items.length === 0}
      <TimelineState message={t("notifications.empty")} />
    {:else}
      <div>
        {#each notificationsState.items as item (item.id)}
          <button
            type="button"
            onclick={() => openNotification(item)}
            class="flex w-full items-start gap-2.5 border-b border-line px-4 py-3 text-left transition-colors hover:bg-panel-2/60"
          >
            <span class="relative shrink-0">
              {#if item.author.avatar}
                <img
                  src={item.author.avatar}
                  alt=""
                  loading="lazy"
                  class="size-9 rounded-full bg-panel-2 object-cover"
                />
              {:else}
                <span
                  class="grid size-9 place-items-center rounded-full bg-panel-2 text-sm font-medium text-ink-muted"
                >
                  {item.author.initial}
                </span>
              {/if}
              {#if !item.isRead}
                <span
                  class="absolute -right-0.5 -top-0.5 size-2 rounded-full bg-brand ring-2 ring-canvas"
                  aria-hidden="true"
                ></span>
              {/if}
            </span>
            <span class="min-w-0 flex-1">
              <span class="flex items-baseline justify-between gap-2">
                <span class="text-sm leading-relaxed text-ink">
                  {notificationText(item)}
                </span>
                <span class="shrink-0 text-xs tabular-nums text-ink-faint">
                  {formatRelativeTime(item.indexedAt)}
                </span>
              </span>
              {#if item.text}
                <span
                  class="mt-0.5 block line-clamp-2 break-words text-xs leading-relaxed text-ink-muted"
                >
                  {item.text}
                </span>
              {/if}
            </span>
          </button>
        {/each}
      </div>
      {#if notificationsState.loadingMore ||
        notificationsState.loadMoreError ||
        notificationsState.cursor}
        <div class="flex flex-col items-center gap-2 px-4 py-3">
          <div bind:this={sentinel} class="h-px w-full" aria-hidden="true"></div>
          {#if notificationsState.loadingMore}
            <span class="flex items-center gap-2 text-xs text-ink-faint">
              <LoaderCircle class="animate-spin" />
              {t("timeline.loadingMore")}
            </span>
          {:else if notificationsState.loadMoreError}
            <p class="text-xs text-ink-faint">
              {t("notifications.error", {
                detail: notificationsState.loadMoreError.detail ?? "",
              })}
            </p>
            <Button
              variant="outline"
              size="sm"
              class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
              onclick={() => void loadMoreNotifications()}
            >
              {t("timeline.retry")}
            </Button>
          {/if}
        </div>
      {/if}
    {/if}
  </div>
</div>
