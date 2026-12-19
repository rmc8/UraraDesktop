<script lang="ts">
  import { untrack } from "svelte";
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import Bell from "@lucide/svelte/icons/bell";
  import Plus from "@lucide/svelte/icons/plus";
  import BellOff from "@lucide/svelte/icons/bell-off";
  import { Spinner } from "$lib/components/ui/spinner";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import Reply from "@lucide/svelte/icons/reply";
  import PostCard from "../post/PostCard.svelte";
  import ThreadReplies from "./ThreadReplies.svelte";
  import TimelineState from "../post/TimelineState.svelte";
  import { Button } from "$lib/components/ui/button";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/state/auth.svelte";
  import { openReply } from "$lib/state/compose.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import { openThreadColumn } from "$lib/state/deck.svelte";
  import { closeDeckWindow } from "$lib/state/deckWindow.svelte";
  import { layout, setLayout } from "$lib/state/layout.svelte";
  import {
    focusDeckColumn,
    goBack,
    selectView,
  } from "$lib/state/navigation.svelte";
  import {
    loadThread,
    threadState,
  } from "$lib/state/thread.svelte";
  import {
    isThreadMuted,
    threadMuteState,
    toggleThreadMute,
  } from "$lib/state/threadMute.svelte";
  import { errorText } from "$lib/state/errorText";

  let {
    uri,
    inWindow = false,
    onClose,
  }: {
    uri: string;
    inWindow?: boolean;
    onClose?: () => void;
  } = $props();

  function handleBack() {
    if (inWindow && onClose) onClose();
    else goBack();
  }

  function addThreadToDeck() {
    closeDeckWindow();
    if (layout.mode !== "deck") setLayout("deck");
    selectView({ kind: "home" });
    const id = openThreadColumn(uri);
    if (id) focusDeckColumn(id);
  }

  const rootUri = $derived(
    threadState.parents[0]?.id ?? threadState.focus?.id ?? uri,
  );
  const muted = $derived(isThreadMuted(rootUri));

  $effect(() => {
    const current = uri;
    const status = auth.status;
    // Track the loaded uri and state so the reset on account switch reloads.
    const loadedUri = threadState.uri;
    const threadStatus = threadState.status;
    void auth.selection;
    if (!isTauriRuntime() || status !== "ready") return;
    if (loadedUri === current && threadStatus !== "idle") return;
    untrack(() => void loadThread(current));
  });
</script>

<main class="flex min-h-0 min-w-0 flex-1">
  <section
    class={inWindow
      ? "flex min-w-0 flex-1 flex-col"
      : "flex min-w-0 flex-1 flex-col border-r border-line"}
  >
    <header class="flex h-11 shrink-0 items-center border-b border-line bg-canvas">
      <div
        class="mx-auto flex h-full w-full max-w-content items-center gap-1 px-6"
      >
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("profile.back")}
          title={t("profile.back")}
          onclick={handleBack}
          class="size-8 rounded-lg text-ink-muted hover:bg-panel-2 hover:text-ink"
        >
          <ArrowLeft />
        </Button>
        <h1 class="text-sm font-semibold">{t("thread.title")}</h1>
        <div class="ml-auto flex items-center gap-1">
          {#if inWindow}
            <Button
              variant="outline"
              size="sm"
              aria-label={t("deck.addToDeck")}
              title={t("deck.addToDeck")}
              onclick={addThreadToDeck}
              class="h-8 gap-1.5 rounded-lg border-line px-2.5 text-xs"
            >
              <Plus class="size-3.5" />
              {t("deck.addToDeck")}
            </Button>
          {/if}
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={muted ? t("thread.unmute") : t("thread.mute")}
            title={muted ? t("thread.unmute") : t("thread.mute")}
            disabled={!threadState.focus ||
              threadMuteState.pending === rootUri ||
              auth.status !== "ready"}
            onclick={() => void toggleThreadMute(rootUri)}
            class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
          >
            {#if muted}
              <Bell />
            {:else}
              <BellOff />
            {/if}
          </Button>
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={t("post.reply")}
            title={threadState.focus?.replyDisabled
              ? t("thread.replyNotAllowed")
              : t("post.reply")}
            disabled={!threadState.focus?.cid ||
              threadState.focus?.replyDisabled ||
              auth.status !== "ready"}
            onclick={() => {
              if (threadState.focus && !threadState.focus.replyDisabled) {
                openReply(threadState.focus);
              }
            }}
            class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
          >
            <Reply />
          </Button>
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={t("common.refresh")}
            title={t("common.refresh")}
            disabled={threadState.status === "loading" ||
              !isTauriRuntime() ||
              auth.status !== "ready"}
            onclick={() => void loadThread(uri, true)}
            class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
          >
            {#if threadState.status === "loading"}
              <Spinner class="animate-spin" />
            {:else}
              <RefreshCw />
            {/if}
          </Button>
        </div>
      </div>
    </header>

    <div class="flex-1 overflow-y-auto">
      <div class="mx-auto w-full max-w-content">
        {#if !isTauriRuntime() ||
          (auth.status !== "ready" && !isAuthInProgress())}
          <TimelineState message={t("timeline.signedOut")} />
        {:else if auth.status !== "ready"}
          <TimelineState loading message={t("timeline.loading")} />
        {:else if threadState.status === "idle" ||
          threadState.status === "loading"}
          <TimelineState loading message={t("thread.loading")} />
        {:else if threadState.status === "error"}
          <TimelineState
            message={t("thread.error", {
              detail: threadState.error?.detail ?? "",
            })}
            onRetry={() => void loadThread(uri, true)}
          />
        {:else if threadState.focus}
          {#if muted}
            <div
              class="flex items-center justify-between gap-3 border-b border-line bg-panel-2/60 px-6 py-2 text-xs text-ink-muted"
            >
              <span>{t("thread.muted")}</span>
              <button
                type="button"
                disabled={threadMuteState.pending === rootUri}
                onclick={() => void toggleThreadMute(rootUri)}
                class="rounded-md px-1.5 py-0.5 text-xs text-ink-muted transition-colors hover:text-ink"
              >
                {t("thread.unmute")}
              </button>
            </div>
          {/if}
          {#if threadMuteState.error}
            <p class="border-b border-line px-6 py-2 text-xs text-danger">
              {errorText("thread.muteError", threadMuteState.error)}
            </p>
          {/if}
          {#if threadState.parents.length > 0}
            <div class="border-b border-line">
              {#each threadState.parents as parent (parent.id)}
                <PostCard post={parent} compact />
              {/each}
            </div>
          {/if}
          <div class="border-b border-line bg-panel-2/30">
            <PostCard post={threadState.focus} />
          </div>
          {#if threadState.replies.length > 0}
            <div>
              <h2
                class="border-b border-line px-6 py-3 text-xs font-medium text-ink-faint"
              >
                {t("thread.replies")}
              </h2>
              <ThreadReplies replies={threadState.replies} />
            </div>
          {/if}
        {:else}
          <TimelineState message={t("thread.unavailable")} />
        {/if}
      </div>
    </div>
  </section>
</main>
