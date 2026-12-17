<script lang="ts">
  import { untrack } from "svelte";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import TimelineState from "./TimelineState.svelte";
  import { Button } from "$lib/components/ui/button";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/auth.svelte";
  import { t } from "$lib/i18n.svelte";
  import { navigate } from "$lib/navigation.svelte";
  import {
    loadMoreNotifications,
    loadNotifications,
    notificationsState,
    type NotificationItem,
  } from "$lib/notifications.svelte";
  import { formatRelativeTime } from "$lib/time";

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
        navigate({ kind: "thread", uri: item.reasonSubject });
        return;
      }
    } else if (
      item.reason === "mention" ||
      item.reason === "reply" ||
      item.reason === "quote"
    ) {
      navigate({ kind: "thread", uri: item.id });
      return;
    }
    if (item.author.did) {
      navigate({ kind: "profile", actor: item.author.did });
    }
  }

  function notificationText(item: NotificationItem): string {
    const reason = knownReasons.has(item.reason) ? item.reason : "other";
    return t(`notifications.reason.${reason}`, { name: item.author.name });
  }

  $effect(() => {
    const ready = auth.status === "ready" && Boolean(auth.account);
    void auth.selection;
    if (!ready || !isTauriRuntime()) return;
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

<main class="flex min-w-0 flex-1">
  <section class="flex min-w-0 flex-1 flex-col border-r border-line">
    <header
      class="flex h-11 shrink-0 items-center justify-between border-b border-line bg-canvas px-5"
    >
      <h1 class="text-sm font-medium">{t("notifications.title")}</h1>
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label={t("common.refresh")}
        title={t("common.refresh")}
        disabled={notificationsState.status === "loading" ||
          !isTauriRuntime() ||
          auth.status !== "ready"}
        onclick={() => void loadNotifications(true)}
        class="size-7 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
      >
        {#if notificationsState.status === "loading"}
          <LoaderCircle class="animate-spin" />
        {:else}
          <RefreshCw />
        {/if}
      </Button>
    </header>

    <div class="flex-1 overflow-y-auto">
      <div class="mx-auto w-full max-w-[720px]">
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
        {:else if notificationsState.items.length === 0}
          <TimelineState message={t("notifications.empty")} />
        {:else}
          <div>
            {#each notificationsState.items as item (item.id)}
              <button
                type="button"
                onclick={() => openNotification(item)}
                class="flex w-full items-start gap-3 border-b border-line px-5 py-4 text-left transition-colors hover:bg-panel-2/60"
              >
                <span class="relative shrink-0">
                  {#if item.author.avatar}
                    <img
                      src={item.author.avatar}
                      alt=""
                      loading="lazy"
                      class="size-10 rounded-full bg-panel-2 object-cover"
                    />
                  {:else}
                    <span
                      class="grid size-10 place-items-center rounded-full bg-panel-2 text-sm font-medium text-ink-muted"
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
                  <span class="flex items-baseline justify-between gap-3">
                    <span class="text-sm leading-relaxed text-ink">
                      {notificationText(item)}
                    </span>
                    <span
                      class="shrink-0 text-xs tabular-nums text-ink-faint"
                    >
                      {formatRelativeTime(item.indexedAt)}
                    </span>
                  </span>
                  {#if item.text}
                    <span
                      class="mt-1 block line-clamp-3 text-sm leading-relaxed text-ink-muted"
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
