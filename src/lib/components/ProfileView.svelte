<script lang="ts">
  import { untrack } from "svelte";
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import Mail from "@lucide/svelte/icons/mail";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import PostCard from "./PostCard.svelte";
  import TimelineState from "./TimelineState.svelte";
  import { Button } from "$lib/components/ui/button";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/auth.svelte";
  import { openConvoWithMember } from "$lib/chat.svelte";
  import { i18n, t } from "$lib/i18n.svelte";
  import { goBack, navigate } from "$lib/navigation.svelte";
  import {
    loadMoreProfile,
    loadProfile,
    profileState,
  } from "$lib/profile.svelte";
  import { chatState } from "$lib/chat.svelte";

  let { actor }: { actor: string } = $props();
  let startingConvo = $state(false);
  let messageError = $state("");

  async function openMessage() {
    const profile = profileState.profile;
    if (!profile || startingConvo) return;
    startingConvo = true;
    messageError = "";
    const ok = await openConvoWithMember(profile.did);
    startingConvo = false;
    if (ok) {
      navigate({ kind: "messages" });
    } else {
      messageError = t("messages.startError", {
        detail: chatState.error?.detail ?? "",
      });
    }
  }

  const displayName = $derived(
    profileState.profile?.displayName?.trim() ||
      profileState.profile?.handle ||
      "",
  );
  const initial = $derived([...displayName][0]?.toUpperCase() || "U");

  function count(value: number): string {
    return value.toLocaleString(i18n.locale);
  }

  $effect(() => {
    const current = actor;
    const status = auth.status;
    void auth.selection;
    if (!isTauriRuntime() || status !== "ready") return;
    untrack(() => void loadProfile(current));
  });

  let sentinel = $state<HTMLDivElement | null>(null);

  $effect(() => {
    const target = sentinel;
    if (
      !target ||
      profileState.status !== "ready" ||
      !profileState.cursor ||
      profileState.loadingMore ||
      profileState.loadMoreError
    ) {
      return;
    }
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) {
          void loadMoreProfile();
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
      <div class="mx-auto flex h-full w-full max-w-[720px] items-center gap-1 px-4">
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
        <h1 class="text-sm font-medium">{t("profile.title")}</h1>
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("common.refresh")}
          title={t("common.refresh")}
          disabled={profileState.status === "loading" ||
            !isTauriRuntime() ||
            auth.status !== "ready"}
          onclick={() => void loadProfile(actor, true)}
          class="ml-auto size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
        >
          {#if profileState.status === "loading"}
            <LoaderCircle class="animate-spin" />
          {:else}
            <RefreshCw />
          {/if}
        </Button>
      </div>
    </header>

    <div class="flex-1 overflow-y-auto">
      <div class="mx-auto w-full max-w-[720px]">
        {#if !isTauriRuntime() ||
          (auth.status !== "ready" && !isAuthInProgress())}
          <TimelineState message={t("timeline.signedOut")} />
        {:else if auth.status !== "ready"}
          <TimelineState loading message={t("timeline.loading")} />
        {:else if profileState.status === "idle" ||
          profileState.status === "loading"}
          <TimelineState loading message={t("profile.loading")} />
        {:else if profileState.status === "error"}
          <TimelineState
            message={t("profile.error", {
              detail: profileState.error?.detail ?? "",
            })}
            onRetry={() => void loadProfile(actor, true)}
          />
        {:else if profileState.profile}
          {@const profile = profileState.profile}
          <div class="border-b border-line">
            {#if profile.banner}
              <div class="h-40 w-full overflow-hidden bg-panel-2">
                <img
                  src={profile.banner}
                  alt=""
                  loading="lazy"
                  class="block size-full object-cover"
                />
              </div>
            {/if}
            <div class="px-6 pb-5">
              <div
                class={profile.banner
                  ? "flex items-end justify-between gap-4 -mt-12"
                  : "flex items-end justify-between gap-4 pt-5"}
              >
                <div
                  class="size-20 shrink-0 overflow-hidden rounded-full border-4 border-canvas bg-brand-soft"
                >
                  {#if profile.avatar}
                    <img
                      src={profile.avatar}
                      alt=""
                      class="block size-full object-cover"
                    />
                  {:else}
                    <span
                      class="grid size-full place-items-center text-xl font-medium text-brand"
                    >
                      {initial}
                    </span>
                  {/if}
                </div>
                {#if auth.account?.did !== profile.did}
                  <div class="flex min-w-0 flex-col items-end gap-1 pb-1">
                    <Button
                      variant="outline"
                      size="sm"
                      disabled={startingConvo ||
                        !isTauriRuntime() ||
                        auth.status !== "ready"}
                      onclick={() => void openMessage()}
                      class="h-9 gap-2 rounded-lg border-line px-4 text-sm font-medium text-ink hover:border-line-strong hover:bg-panel-2"
                    >
                      {#if startingConvo}
                        <LoaderCircle
                          data-icon="inline-start"
                          class="animate-spin"
                        />
                      {:else}
                        <Mail data-icon="inline-start" />
                      {/if}
                      {t("profile.message")}
                    </Button>
                    {#if messageError}
                      <p class="max-w-[280px] text-right text-xs leading-relaxed text-danger">
                        {messageError}
                      </p>
                    {/if}
                  </div>
                {/if}
              </div>

              <div class="mt-3">
                <h2 class="truncate text-xl font-medium leading-tight text-ink">
                  {displayName}
                </h2>
                <p class="mt-1 truncate text-sm text-ink-muted">
                  @{profile.handle}
                </p>
                {#if profile.description}
                  <p
                    class="mt-3 max-w-[560px] whitespace-pre-wrap text-sm leading-relaxed text-ink"
                  >
                    {profile.description}
                  </p>
                {/if}
              </div>

              <div class="mt-4 flex items-center gap-8 border-t border-line pt-4">
                <div class="flex flex-col gap-0.5">
                  <span class="text-sm font-medium leading-tight tabular-nums text-ink">
                    {count(profile.posts)}
                  </span>
                  <span class="text-xs text-ink-muted">
                    {t("profile.posts")}
                  </span>
                </div>
                <div class="flex flex-col gap-0.5">
                  <span class="text-sm font-medium leading-tight tabular-nums text-ink">
                    {count(profile.follows)}
                  </span>
                  <span class="text-xs text-ink-muted">
                    {t("profile.follows")}
                  </span>
                </div>
                <div class="flex flex-col gap-0.5">
                  <span class="text-sm font-medium leading-tight tabular-nums text-ink">
                    {count(profile.followers)}
                  </span>
                  <span class="text-xs text-ink-muted">
                    {t("profile.followers")}
                  </span>
                </div>
              </div>
            </div>
          </div>

          {#if profileState.posts.length === 0}
            <p class="px-6 py-8 text-sm text-ink-faint">
              {t("profile.empty")}
            </p>
          {:else}
            <div>
              {#each profileState.posts as post (post.id)}
                <PostCard {post} />
              {/each}
            </div>
            {#if profileState.loadingMore ||
              profileState.loadMoreError ||
              profileState.cursor}
              <div class="flex flex-col items-center gap-2 px-6 py-4">
                <div bind:this={sentinel} class="h-px w-full" aria-hidden="true"></div>
                {#if profileState.loadingMore}
                  <span class="flex items-center gap-2 text-xs text-ink-faint">
                    <LoaderCircle class="animate-spin" />
                    {t("timeline.loadingMore")}
                  </span>
                {:else if profileState.loadMoreError}
                  <p class="text-xs text-ink-faint">
                    {t("profile.error", {
                      detail: profileState.loadMoreError.detail ?? "",
                    })}
                  </p>
                  <Button
                    variant="outline"
                    size="sm"
                    class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
                    onclick={() => void loadMoreProfile()}
                  >
                    {t("timeline.retry")}
                  </Button>
                {/if}
              </div>
            {/if}
          {/if}
        {:else}
          <TimelineState message={t("profile.empty")} />
        {/if}
      </div>
    </div>
  </section>
</main>
