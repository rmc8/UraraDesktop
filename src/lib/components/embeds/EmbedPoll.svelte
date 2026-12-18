<script lang="ts">
  import { untrack } from "svelte";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { invoke } from "@tauri-apps/api/core";
  import { Button } from "$lib/components/ui/button";
  import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
  import type { PollUrlInfo } from "$lib/domain/embedProviders";
  import { toAppError, type AppError } from "$lib/domain/errors";
  import { i18n, t } from "$lib/state/i18n.svelte";
  import { cn } from "$lib/domain/utils";

  interface PollAuthor {
    did: string;
    handle: string;
    displayName?: string | null;
  }

  interface PollRecordView {
    uri: string;
    cid: string;
    author?: PollAuthor | null;
    options: string[];
    title?: string | null;
    createdAt: string;
    endsAt: string;
  }

  interface PollOptionView {
    index: number;
    text: string;
    count: number;
  }

  interface TokimekiPoll {
    poll: PollRecordView;
    options: PollOptionView[];
    totalVotes: number;
    isEnded: boolean;
    myVote?: number | null;
    myVoteUri?: string | null;
  }

  let {
    info,
    title = "",
    url,
  }: { info: PollUrlInfo; title?: string; url: string } = $props();

  let poll = $state<TokimekiPoll | null>(null);
  let loading = $state(true);
  let loadError = $state<AppError | null>(null);
  let actionError = $state<AppError | null>(null);
  let selected = $state<number | null>(null);
  let submitting = $state(false);

  const heading = $derived(
    poll?.poll.title?.trim() || title.trim() || t("poll.title"),
  );
  const isAuthor = $derived(
    Boolean(poll?.poll.author?.did) && poll?.poll.author?.did === auth.account?.did,
  );
  const canVote = $derived(
    Boolean(poll) && poll?.myVote == null && !poll?.isEnded,
  );
  const showResults = $derived(
    Boolean(poll) &&
      (poll?.myVote != null || Boolean(poll?.isEnded) || isAuthor),
  );

  function formatRemaining(endsAt: string): string {
    const target = Date.parse(endsAt);
    if (!Number.isFinite(target)) return "";
    const diff = target - Date.now();
    if (diff <= 0) return t("poll.ended");
    const minutes = Math.max(1, Math.floor(diff / 60_000));
    const formatter = new Intl.RelativeTimeFormat(i18n.locale, {
      numeric: "auto",
      style: "short",
    });
    if (minutes >= 1440) return formatter.format(Math.floor(minutes / 1440), "day");
    if (minutes >= 60) return formatter.format(Math.floor(minutes / 60), "hour");
    return formatter.format(minutes, "minute");
  }

  async function loadPoll(uri: string, selection: number) {
    loading = true;
    poll = null;
    selected = null;
    loadError = null;
    actionError = null;
    try {
      const data = await invoke<TokimekiPoll>("get_tokimeki_poll", {
        pollUri: uri,
      });
      if (auth.selection !== selection) return;
      poll = data;
      selected = data.myVote ?? null;
    } catch (error) {
      if (auth.selection !== selection) return;
      loadError = toAppError(error, "poll");
    } finally {
      if (auth.selection === selection) loading = false;
    }
  }

  $effect(() => {
    const uri = info.uri;
    const selection = auth.selection;
    const status = auth.status;
    if (status !== "ready" || !isTauriRuntime()) {
      loading = false;
      return;
    }
    untrack(() => void loadPoll(uri, selection));
  });

  async function submitVote() {
    if (
      !poll ||
      selected === null ||
      submitting ||
      poll.myVote != null ||
      poll.isEnded
    ) {
      return;
    }
    const selection = auth.selection;
    const index = selected;
    const pollUri = poll.poll.uri;
    const pollCid = poll.poll.cid;
    if (!pollUri || !pollCid) return;
    submitting = true;
    actionError = null;
    try {
      const voteUri = await invoke<string>("vote_tokimeki_poll", {
        pollUri,
        pollCid,
        optionIndex: index,
      });
      if (auth.selection !== selection) return;
      poll = {
        ...poll,
        totalVotes: poll.totalVotes + 1,
        options: poll.options.map((option) =>
          option.index === index
            ? { ...option, count: option.count + 1 }
            : option,
        ),
        myVote: index,
        myVoteUri: voteUri,
      };
    } catch (error) {
      if (auth.selection === selection) {
        actionError = toAppError(error, "poll");
      }
    } finally {
      if (auth.selection === selection) submitting = false;
    }
  }

  async function removeVote() {
    if (!poll || poll.myVote == null || !poll.myVoteUri || submitting) return;
    const selection = auth.selection;
    const index = poll.myVote;
    const voteUri = poll.myVoteUri;
    submitting = true;
    actionError = null;
    try {
      await invoke("unvote_tokimeki_poll", { voteUri });
      if (auth.selection !== selection) return;
      poll = {
        ...poll,
        totalVotes: Math.max(0, poll.totalVotes - 1),
        options: poll.options.map((option) =>
          option.index === index
            ? { ...option, count: Math.max(0, option.count - 1) }
            : option,
        ),
        myVote: undefined,
        myVoteUri: undefined,
      };
      selected = null;
    } catch (error) {
      if (auth.selection === selection) {
        actionError = toAppError(error, "poll");
      }
    } finally {
      if (auth.selection === selection) submitting = false;
    }
  }

  async function openPoll(event: MouseEvent) {
    event.preventDefault();
    if (isTauriRuntime()) {
      try {
        await openUrl(url);
        return;
      } catch {
        // Fall through to window.open for preview/web contexts.
      }
    }
    window.open(url, "_blank", "noopener,noreferrer");
  }
</script>

<div class="rounded-xl border border-line bg-panel p-4">
  <div class="flex items-start justify-between gap-3">
    <h3 class="text-sm font-medium leading-snug text-ink">{heading}</h3>
    {#if poll}
      <span class="shrink-0 text-xs text-ink-faint">
        {formatRemaining(poll.poll.endsAt)}
      </span>
    {/if}
  </div>

  {#if !isTauriRuntime() || (auth.status !== "ready" && !poll)}
    <div class="mt-3">
      <a
        href={url}
        onclick={openPoll}
        class="text-xs font-medium text-brand hover:underline"
      >
        {t("poll.open")}
      </a>
    </div>
  {:else if loading}
    <div class="mt-4 flex items-center gap-2 text-xs text-ink-muted">
      <LoaderCircle class="animate-spin" />
      {t("poll.loading")}
    </div>
  {:else if loadError}
    <div class="mt-3 flex flex-col items-start gap-2">
      <p class="text-xs leading-relaxed text-ink-muted">
        {t("poll.error", { detail: loadError.detail ?? "" })}
      </p>
      <a
        href={url}
        onclick={openPoll}
        class="text-xs font-medium text-brand hover:underline"
      >
        {t("poll.open")}
      </a>
    </div>
  {:else if poll}
    <div class="mt-3 flex flex-col gap-1.5">
      {#each poll.options as option (option.index)}
        {@const percent =
          poll.totalVotes > 0
            ? Math.round((option.count / poll.totalVotes) * 100)
            : 0}
        {@const mine = poll.myVote === option.index}
        {@const picked = selected === option.index}
        <button
          type="button"
          disabled={!canVote || submitting}
          aria-pressed={picked}
          onclick={() => {
            if (canVote) selected = option.index;
          }}
          class={cn(
            "relative block w-full overflow-hidden rounded-lg border px-3 py-2.5 text-left text-sm transition-colors",
            mine || picked
              ? "border-brand bg-brand-soft/50"
              : "border-line bg-panel-2",
            canVote ? "cursor-pointer hover:border-line-strong" : "cursor-default",
          )}
        >
          {#if showResults}
            <span
              class="absolute inset-y-0 left-0 bg-brand-soft"
              style="width: {percent}%;"
              aria-hidden="true"
            ></span>
          {/if}
          <span class="relative flex items-center justify-between gap-3">
            <span class="flex min-w-0 items-center gap-2">
              {#if canVote && !showResults}
                <span
                  class={cn(
                    "grid size-4 shrink-0 place-items-center rounded-full border",
                    picked ? "border-brand" : "border-line-strong",
                  )}
                >
                  {#if picked}
                    <span class="size-2 rounded-full bg-brand"></span>
                  {/if}
                </span>
              {/if}
              <span class="min-w-0 truncate text-ink">{option.text}</span>
              {#if mine}
                <span class="shrink-0 text-xs font-medium text-brand">
                  {t("poll.voted")}
                </span>
              {/if}
            </span>
            {#if showResults}
              <span class="shrink-0 text-xs tabular-nums text-ink-muted">
                {percent}%
              </span>
            {/if}
          </span>
        </button>
      {/each}
    </div>

    <div
      class="mt-3 flex flex-wrap items-center justify-between gap-2 border-t border-line pt-3"
    >
      <span class="text-xs tabular-nums text-ink-muted">
        {t("poll.votes", { count: poll.totalVotes })}
      </span>
      <div class="flex items-center gap-2">
        {#if canVote}
          <Button
            size="sm"
            disabled={selected === null || submitting}
            onclick={() => void submitVote()}
            class="h-8 rounded-lg px-3 text-xs font-medium"
          >
            {submitting ? t("poll.submitting") : t("poll.vote")}
          </Button>
        {:else if poll.myVote != null && !poll.isEnded && poll.myVoteUri}
          <Button
            variant="ghost"
            size="sm"
            disabled={submitting}
            onclick={() => void removeVote()}
            class="h-8 rounded-lg px-2 text-xs text-ink-muted hover:bg-panel-2 hover:text-ink"
          >
            {t("poll.remove")}
          </Button>
        {/if}
      </div>
    </div>

    {#if actionError}
      <p class="mt-2 text-xs leading-relaxed text-danger">
        {t("poll.actionError", { detail: actionError.detail ?? "" })}
      </p>
    {/if}
  {/if}
</div>
