<script lang="ts">
  import { untrack } from "svelte";
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import Reply from "@lucide/svelte/icons/reply";
  import PostCard from "../post/PostCard.svelte";
  import TimelineState from "../post/TimelineState.svelte";
  import { Button } from "$lib/components/ui/button";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/state/auth.svelte";
  import { openReply } from "$lib/state/compose.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import { goBack } from "$lib/state/navigation.svelte";
  import {
    loadThread,
    threadState,
  } from "$lib/state/thread.svelte";
  import type { ThreadReply } from "$lib/domain/threadModel";

  let { uri }: { uri: string } = $props();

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

{#snippet replyTree(reply: ThreadReply, depth: number)}
  <div class={depth > 0 ? "ml-3 border-l border-line pl-1" : ""}>
    <PostCard post={reply.post} compact />
    {#each reply.replies as child (child.post.id)}
      {@render replyTree(child, depth + 1)}
    {/each}
  </div>
{/snippet}

<main class="flex min-w-0 flex-1">
  <section class="flex min-w-0 flex-1 flex-col border-r border-line">
    <header class="flex h-11 shrink-0 items-center border-b border-line bg-canvas">
      <div
        class="mx-auto flex h-full w-full max-w-content items-center gap-1 px-6"
      >
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("profile.back")}
          title={t("profile.back")}
          onclick={goBack}
          class="size-8 rounded-lg text-ink-muted hover:bg-panel-2 hover:text-ink"
        >
          <ArrowLeft />
        </Button>
        <h1 class="text-sm font-semibold">{t("thread.title")}</h1>
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("post.reply")}
          title={t("post.reply")}
          disabled={!threadState.focus?.cid || auth.status !== "ready"}
          onclick={() => {
            if (threadState.focus) openReply(threadState.focus);
          }}
          class="ml-auto size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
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
            <LoaderCircle class="animate-spin" />
          {:else}
            <RefreshCw />
          {/if}
        </Button>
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
              {#each threadState.replies as reply (reply.post.id)}
                {@render replyTree(reply, 0)}
              {/each}
            </div>
          {/if}
        {:else}
          <TimelineState message={t("thread.unavailable")} />
        {/if}
      </div>
    </div>
  </section>
</main>
