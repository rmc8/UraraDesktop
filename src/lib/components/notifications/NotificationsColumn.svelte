<script lang="ts">
  import { untrack } from "svelte";
  import { Spinner } from "$lib/components/ui/spinner";
  import DeckColumnHeader from "../deck/DeckColumnHeader.svelte";
  import NotificationFilterBar from "./NotificationFilterBar.svelte";
  import NotificationRow from "./NotificationRow.svelte";
  import TimelineState from "../post/TimelineState.svelte";
  import { Button } from "$lib/components/ui/button";
  import { Skeleton } from "$lib/components/ui/skeleton";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/state/auth.svelte";
  import { isRendered } from "$lib/domain/visibility";
  import { columnWidth, type DeckUtilityColumn } from "$lib/domain/deckModel";
  import { t } from "$lib/state/i18n.svelte";
  import { accountScrollKey, scrollMemory } from "$lib/domain/scrollMemory";
  import { openProfileView, openThreadView } from "$lib/state/navigation.svelte";
  import {
    loadMoreNotifications,
    loadNotifications,
    notificationFilter,
    notificationsState,
  } from "$lib/state/notifications.svelte";
  import {
    filterNotifications,
    groupNotifications,
    notificationTarget,
    type GroupedNotification,
  } from "$lib/domain/notificationGroups";

  let {
    column,
    index,
    preview = false,
  }: { column: DeckUtilityColumn; index: number; preview?: boolean } = $props();

  const SKELETON_ROWS = ["a", "b", "c", "d", "e", "f"] as const;

  const width = $derived(columnWidth(column));
  const scrollKey = $derived(
    accountScrollKey(auth.account?.did, `column:${column.id}`),
  );

  const groups = $derived.by(() => {
    let items = filterNotifications(
      notificationsState.items,
      notificationFilter.value,
    );
    if (column.settings?.onlyShowUnread) {
      const unreadIds = new Set(notificationsState.unreadIds);
      items = items.filter((item) => !item.isRead || unreadIds.has(item.id));
    }
    return groupNotifications(items);
  });

  function openNotification(group: GroupedNotification) {
    const target = notificationTarget(group);
    if (!target) return;
    if (target.kind === "thread") openThreadView(target.uri);
    else openProfileView(target.actor);
  }

  $effect(() => {
    const ready = auth.status === "ready" && Boolean(auth.account);
    // Track status so the reset on account switch triggers a reload.
    const status = notificationsState.status;
    const priority = Boolean(column.settings?.notificationPriority);
    void auth.selection;
    if (preview || !ready || !isTauriRuntime()) return;
    if (status === "loading") return;
    if (status === "ready" && notificationsState.priority === priority) return;
    untrack(() => void loadNotifications(status === "ready", priority));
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
        if (
          entries.some((entry) => entry.isIntersecting) &&
          isRendered(target)
        ) {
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
    count={column.settings?.hideCounts
      ? null
      : notificationsState.status === "ready"
        ? notificationsState.items.length
        : null}
    {preview}
    refresh={() => void loadNotifications(true, Boolean(column.settings?.notificationPriority))}
    refreshing={notificationsState.status === "loading"}
  />

  <NotificationFilterBar compact />

  <div
    {@attach scrollMemory(scrollKey)}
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
      <div class="flex flex-col gap-3 px-4 py-4">
        {#each SKELETON_ROWS as row (row)}
          <div class="flex items-start gap-3">
            <Skeleton class="size-7 rounded-full" />
            <div class="flex flex-1 flex-col gap-2">
              <Skeleton class="h-3 w-3/4" />
              <Skeleton class="h-3 w-1/2" />
            </div>
          </div>
        {/each}
      </div>
    {:else if notificationsState.status === "error"}
      <TimelineState
        message={t("notifications.error", {
          detail: notificationsState.error?.detail ?? "",
        })}
        onRetry={() => void loadNotifications(true)}
      />
    {:else if groups.length === 0}
      {#if notificationFilter.value !== "all" && notificationsState.cursor}
        <div class="flex flex-col items-center gap-2 px-4 py-5">
          <p class="text-xs text-ink-faint">
            {t("notifications.emptyMentions")}
          </p>
          <Button
            variant="outline"
            size="sm"
            disabled={notificationsState.loadingMore}
            class="h-8 rounded-lg border-line px-3 text-xs text-ink-muted hover:text-ink"
            onclick={() => void loadMoreNotifications()}
          >
            {notificationsState.loadingMore
              ? t("timeline.loadingMore")
              : t("common.loadMore")}
          </Button>
        </div>
      {:else}
        <TimelineState
          message={notificationFilter.value === "all"
            ? t("notifications.empty")
            : notificationFilter.value === "mentions"
              ? t("notifications.emptyMentions")
              : t("notifications.emptyFiltered")}
        />
      {/if}
    {:else}
      <div>
        {#each groups as group (group.id)}
          <NotificationRow {group} compact onopen={openNotification} />
        {/each}
      </div>
      {#if notificationsState.loadingMore ||
        notificationsState.loadMoreError ||
        notificationsState.cursor}
        <div class="flex flex-col items-center gap-2 px-4 py-3">
          <div bind:this={sentinel} class="h-px w-full" aria-hidden="true"></div>
          {#if notificationsState.loadingMore}
            <span class="flex items-center gap-2 text-xs text-ink-faint">
              <Spinner class="animate-spin" />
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
              class="h-8 rounded-lg border-line px-3 text-xs text-ink-muted hover:text-ink"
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
