<script lang="ts">
  import { untrack } from "svelte";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import NotificationFilterBar from "./NotificationFilterBar.svelte";
  import NotificationRow from "./NotificationRow.svelte";
  import TimelineState from "../post/TimelineState.svelte";
  import { Button } from "$lib/components/ui/button";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/state/auth.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import { navigate } from "$lib/state/navigation.svelte";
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

  const groups = $derived(
    groupNotifications(
      filterNotifications(notificationsState.items, notificationFilter.value),
    ),
  );

  function openNotification(group: GroupedNotification) {
    const target = notificationTarget(group);
    if (!target) return;
    if (target.kind === "thread") navigate({ kind: "thread", uri: target.uri });
    else navigate({ kind: "profile", actor: target.actor });
  }

  $effect(() => {
    const ready = auth.status === "ready" && Boolean(auth.account);
    // Track status so the reset on account switch triggers a reload.
    const status = notificationsState.status;
    void auth.selection;
    if (!ready || !isTauriRuntime()) return;
    if (status !== "idle") return;
    untrack(() => void loadNotifications());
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

<main class="flex min-w-0 flex-1">
  <section class="flex min-w-0 flex-1 flex-col border-r border-line">
    <header class="flex h-11 shrink-0 items-center border-b border-line bg-canvas">
      <div
        class="mx-auto flex h-full w-full max-w-content items-center justify-between px-6"
      >
        <h1 class="text-sm font-semibold">{t("notifications.title")}</h1>
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("common.refresh")}
          title={t("common.refresh")}
          disabled={notificationsState.status === "loading" ||
            !isTauriRuntime() ||
            auth.status !== "ready"}
          onclick={() => void loadNotifications(true)}
          class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
        >
          {#if notificationsState.status === "loading"}
            <LoaderCircle class="animate-spin" />
          {:else}
            <RefreshCw />
          {/if}
        </Button>
      </div>
    </header>

    <NotificationFilterBar />

    <div class="flex-1 overflow-y-auto">
      <div class="mx-auto w-full max-w-content">
        {#if !isTauriRuntime() ||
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
        {:else if groups.length === 0}
          {#if notificationFilter.value !== "all" && notificationsState.cursor}
            <div class="flex flex-col items-center gap-3 px-6 py-6">
              <p class="text-sm text-ink-faint">
                {t("notifications.emptyMentions")}
              </p>
              <Button
                variant="outline"
                size="sm"
                disabled={notificationsState.loadingMore}
                class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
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
              <NotificationRow {group} onopen={openNotification} />
            {/each}
          </div>
          {#if notificationsState.loadingMore ||
            notificationsState.loadMoreError ||
            notificationsState.cursor}
            <div class="flex flex-col items-center gap-2 px-6 py-4">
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
  </section>
</main>
