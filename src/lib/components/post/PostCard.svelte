<script lang="ts">
  import { onDestroy } from "svelte";
  import { openUrl } from "$lib/api/opener";
  import Ban from "@lucide/svelte/icons/ban";
  import Bookmark from "@lucide/svelte/icons/bookmark";
  import Check from "@lucide/svelte/icons/check";
  import Copy from "@lucide/svelte/icons/copy";
  import Ellipsis from "@lucide/svelte/icons/ellipsis";
  import ExternalLink from "@lucide/svelte/icons/external-link";
  import Flag from "@lucide/svelte/icons/flag";
  import Heart from "@lucide/svelte/icons/heart";
  import History from "@lucide/svelte/icons/history";
  import Info from "@lucide/svelte/icons/info";
  import Pencil from "@lucide/svelte/icons/pencil";
  import Languages from "@lucide/svelte/icons/languages";
  import Link from "@lucide/svelte/icons/link";
  import MessageSquare from "@lucide/svelte/icons/message-square";
  import Pin from "@lucide/svelte/icons/pin";
  import PinOff from "@lucide/svelte/icons/pin-off";
  import Quote from "@lucide/svelte/icons/quote";
  import Repeat2 from "@lucide/svelte/icons/repeat-2";
  import Reply from "@lucide/svelte/icons/reply";
  import Share from "@lucide/svelte/icons/share";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import EyeOff from "@lucide/svelte/icons/eye-off";
  import VolumeX from "@lucide/svelte/icons/volume-x";
  import PostAvatar from "./PostAvatar.svelte";
  import PostEmbed from "../embeds/PostEmbed.svelte";
  import ReportDialog from "../moderation/ReportDialog.svelte";
  import PostInspectorDialog from "./PostInspectorDialog.svelte";
  import RichText from "./RichText.svelte";
  import VerifiedBadge from "../profile/VerifiedBadge.svelte";
  import { Button } from "$lib/components/ui/button";
  import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
  import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
  import { copyToClipboard } from "$lib/domain/clipboard";
  import { openQuote, openReply } from "$lib/state/compose.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import {
    navigate,
    openProfileView,
    openThreadView,
  } from "$lib/state/navigation.svelte";
  import { postWebUrl, type TimelinePost } from "$lib/domain/post";
  import { profileState } from "$lib/state/profile.svelte";
  import {
    contentWarningLabel,
    isPostHidden,
  } from "$lib/domain/postFilter";
  import { settingsState } from "$lib/state/settings.svelte";
  import { localPrefs } from "$lib/state/localPrefs.svelte";
  import {
    translatePost,
    translationFor,
  } from "$lib/state/translation.svelte";
  import {
    actionFor,
    blockPostAuthor,
    deletePost,
    hidePost,
    mutePostAuthor,
    toggleBookmark,
    toggleLike,
    togglePinPost,
    toggleRepost,
  } from "$lib/state/postActions.svelte";
  import { formatRelativeTime } from "$lib/domain/time";
  import { cn } from "$lib/domain/utils";
  import { postFocus } from "$lib/state/postFocus.svelte";
  import { openPostReactions } from "$lib/state/postReactions.svelte";
  import { canEditPost } from "$lib/domain/postEdit";
  import SlidersHorizontal from "@lucide/svelte/icons/sliders-horizontal";
  import { openPostGates } from "$lib/state/postGates.svelte";
  import {
    openEditPost,
    openPostHistory,
  } from "$lib/state/postEdit.svelte";

  let {
    post,
    compact = false,
    pinned = false,
  }: { post: TimelinePost; compact?: boolean; pinned?: boolean } = $props();

  let copied = $state(false);
  let reportOpen = $state(false);
  let inspectorOpen = $state(false);
  let copyTimer: ReturnType<typeof setTimeout> | undefined;

  onDestroy(() => clearTimeout(copyTimer));

  function flashCopied() {
    copied = true;
    clearTimeout(copyTimer);
    copyTimer = setTimeout(() => {
      copied = false;
    }, 1600);
  }

  async function copyLink() {
    if (await copyToClipboard(postWebUrl(post))) flashCopied();
  }

  async function copyText() {
    if (post.text && (await copyToClipboard(post.text))) flashCopied();
  }

  async function openInBrowser() {
    const uri = postWebUrl(post);
    if (isTauriRuntime()) {
      try {
        await openUrl(uri);
        return;
      } catch {
        // Fall through to window.open for preview/web contexts.
      }
    }
    window.open(uri, "_blank", "noopener,noreferrer");
  }

  const isOwn = $derived(
    Boolean(post.author.did && post.author.did === auth.account?.did),
  );
  const editable = $derived(canEditPost(post, auth.account?.did));
  const isPinned = $derived(
    pinned ||
      Boolean(
        isOwn &&
          profileState.profile?.did === post.author.did &&
          profileState.profile?.pinnedPost === post.id,
      ),
  );
  const reportSubject = $derived(
    post.cid ? { type: "post" as const, uri: post.id, cid: post.cid } : null,
  );
  const action = $derived(actionFor(post));
  const hidden = $derived(
    isPostHidden(post, {
      mutedWords: settingsState.mutedWords,
      contentSettings: settingsState.content,
      hiddenPosts: settingsState.hiddenPosts,
      localMutedKeywords: localPrefs.localMutedKeywords,
      localMutedRegexes: localPrefs.localMutedRegexes,
      repostMutedActors: localPrefs.repostMutedActors,
      contentLanguages: localPrefs.contentLanguages,
      hidden: action.hidden,
    }),
  );
  const translateTarget = $derived(localPrefs.translationLanguage);
  const translation = $derived(translationFor(post.id, translateTarget));
  const hideCounts = $derived(
    localPrefs.hideReactionCounts || localPrefs.zenMode,
  );
  let showOriginal = $state(false);

  $effect(() => {
    if (!localPrefs.autoTranslate) return;
    const text = post.text?.trim();
    if (!text) return;
    const target = translateTarget.toLowerCase().split("-")[0];
    const langs = post.langs ?? [];
    if (langs.length === 0) return;
    if (
      langs.some((lang) => lang.toLowerCase().split("-")[0] === target)
    ) {
      return;
    }
    if (translationFor(post.id, translateTarget)) return;
    void translatePost(post.id, text, translateTarget);
  });
  const warningLabel = $derived(
    contentWarningLabel(post, settingsState.content),
  );
  let revealedWarning = $state(false);

  function labelName(label: string): string {
    const key = `settings.label.${label}`;
    const text = t(key);
    return text === key ? label : text;
  }

  const liked = $derived(action.liked);
  const reposted = $derived(action.reposted);
  const bookmarked = $derived(action.bookmarked);
  const likes = $derived(
    Math.max(0, post.stats.likes + (liked ? 1 : 0) - (post.liked ? 1 : 0)),
  );
  const reposts = $derived(
    Math.max(
      0,
      post.stats.reposts + (reposted ? 1 : 0) - (post.reposted ? 1 : 0),
    ),
  );
  const repostedByLabel = $derived(
    post.repostedByName?.trim() ||
      (post.repostedBy ? `@${post.repostedBy}` : ""),
  );
  const reposterTarget = $derived(post.repostedByDid || post.repostedBy || "");

  function openThread() {
    openThreadView(post.id);
  }

  function handleCardClick(event: MouseEvent) {
    if (event.defaultPrevented || event.button !== 0) return;
    if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) {
      return;
    }
    const target = event.target;
    if (!(target instanceof Element)) return;
    if (
      target.closest(
        "a, button, input, textarea, select, label, [role='button'], [data-card-interactive]",
      )
    ) {
      return;
    }
    const selection = window.getSelection?.();
    if (selection && selection.toString().trim().length > 0) return;
    openThread();
  }

  function handleCardKeydown(event: KeyboardEvent) {
    if (event.target !== event.currentTarget) return;
    if (event.key !== "Enter" && event.key !== " ") return;
    event.preventDefault();
    openThread();
  }

  function openProfile() {
    const did = post.author.did;
    if (did) openProfileView(did);
  }

  const postSnippet = $derived(
    [...post.text.replace(/\s+/g, " ").trim()].slice(0, 24).join(""),
  );
  const postContext = $derived(
    `${post.author.handle} · ${formatRelativeTime(post.createdAt)}${postSnippet ? ` · ${postSnippet}` : ""}`,
  );
</script>

{#if !hidden}
<div
  data-post-id={post.id}
  role="link"
  tabindex="0"
  style="content-visibility:auto;contain-intrinsic-size:auto 180px;"
  onclick={handleCardClick}
  onkeydown={handleCardKeydown}
  class={cn(
    "group cursor-pointer border-b border-line focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-brand/55",
    compact ? "px-4 py-4" : "px-6 py-5",
    postFocus.id === post.id &&
      "bg-ink/5 ring-1 ring-inset ring-brand/40",
  )}
>
  {#if warningLabel && !revealedWarning}
    <div class="flex flex-col items-start gap-2">
      <p class="text-sm leading-relaxed text-ink">
        {t("post.labelWarning", { label: labelName(warningLabel) })}
      </p>
      <Button
        variant="outline"
        size="sm"
        onclick={() => (revealedWarning = true)}
        class="h-8 rounded-lg border-line px-3 text-xs"
      >
        {t("post.showContent")}
      </Button>
    </div>
  {:else}
  {#if repostedByLabel || (post.isReply && post.replyParentHandle)}
    <div class="mb-2 flex flex-col gap-1 pl-[52px] text-xs text-ink-faint">
      {#if repostedByLabel}
        <span class="flex min-w-0 items-center gap-1.5">
          <Repeat2 class="size-3.5 shrink-0" aria-hidden="true" />
          {#if reposterTarget}
            <button
              type="button"
              onclick={() => openProfileView(reposterTarget)}
              class="min-w-0 truncate text-left hover:text-ink hover:underline"
            >
              {t("post.repostedBy", { name: repostedByLabel })}
            </button>
          {:else}
            <span class="min-w-0 truncate">
              {t("post.repostedBy", { name: repostedByLabel })}
            </span>
          {/if}
        </span>
      {/if}
      {#if post.isReply && post.replyParentHandle}
        <span class="flex min-w-0 items-center gap-1.5">
          <Reply class="size-3.5 shrink-0" aria-hidden="true" />
          <span class="truncate">
            {t("post.replyingTo", {
              handle: `@${post.replyParentHandle}`,
            })}
          </span>
        </span>
      {/if}
    </div>
  {/if}
  <div class="flex items-start gap-3">
    <button
      type="button"
      disabled={!post.author.did}
      onclick={openProfile}
      aria-label={`${t("post.openProfile")}: ${post.author.name} (@${post.author.handle}) · ${formatRelativeTime(post.createdAt)}${postSnippet ? ` · ${postSnippet}` : ""}`}
      class="block size-10 shrink-0 overflow-hidden rounded-full cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand/55 disabled:cursor-default"
    >
      <PostAvatar author={post.author} class="size-full text-sm" />
    </button>

    <div class="min-w-0 flex-1">
      <div class="flex items-center gap-1.5">
        <button
          type="button"
          disabled={!post.author.did}
          onclick={openProfile}
          aria-label={`${post.author.name} (@${post.author.handle}) · ${formatRelativeTime(post.createdAt)}${postSnippet ? ` · ${postSnippet}` : ""}`}
          class="flex min-w-0 items-center gap-1.5 text-left hover:underline disabled:cursor-default disabled:no-underline"
        >
          <span class="truncate text-sm font-medium">{post.author.name}</span>
          {#if post.author.verified}
            <VerifiedBadge />
          {/if}
        </button>
        <DropdownMenu.Root>
          <DropdownMenu.Trigger>
            {#snippet child({ props })}
              <Button
                {...props}
                variant="ghost"
                size="icon-sm"
                class="ml-auto -mr-1 size-7 rounded-md text-ink-faint opacity-0 transition-[color,background-color,opacity] hover:bg-panel hover:text-ink focus-visible:opacity-100 group-hover:opacity-100 group-focus-within:opacity-100"
                aria-label={`${t("post.more")}: ${postContext}`}
              >
                <Ellipsis />
              </Button>
            {/snippet}
          </DropdownMenu.Trigger>
          <DropdownMenu.Content align="end" class="w-48">
            <DropdownMenu.Item
              disabled={!post.cid || post.replyDisabled}
              onSelect={() => openReply(post)}
            >
              <Reply data-icon="inline-start" />
              {t("post.reply")}
            </DropdownMenu.Item>
            <DropdownMenu.Item
              disabled={!post.cid}
              onSelect={() => openQuote(post)}
            >
              <Quote data-icon="inline-start" />
              {t("post.quote")}
            </DropdownMenu.Item>
            <DropdownMenu.Separator />
            <DropdownMenu.Item onSelect={() => void openInBrowser()}>
              <ExternalLink data-icon="inline-start" />
              {t("post.openInBrowser")}
            </DropdownMenu.Item>
            <DropdownMenu.Item onSelect={() => void copyLink()}>
              <Link data-icon="inline-start" />
              {t("post.copyLink")}
            </DropdownMenu.Item>
            <DropdownMenu.Item disabled={!post.text} onSelect={() => void copyText()}>
              <Copy data-icon="inline-start" />
              {t("post.copyText")}
            </DropdownMenu.Item>
            {#if post.editedAt}
              <DropdownMenu.Item onSelect={() => void openPostHistory(post)}>
                <History data-icon="inline-start" />
                {t("post.editHistory")}
              </DropdownMenu.Item>
            {/if}
            <DropdownMenu.Item
              disabled={!post.text}
              onSelect={() => {
                showOriginal = false;
                void translatePost(post.id, post.text, translateTarget);
              }}
            >
              <Languages data-icon="inline-start" />
              {t("post.translate")}
            </DropdownMenu.Item>
            <DropdownMenu.Separator />
            <DropdownMenu.Item onSelect={() => openPostReactions(post, "likes")}>
              <Heart data-icon="inline-start" />
              {t("post.viewLikes")}
            </DropdownMenu.Item>
            <DropdownMenu.Item onSelect={() => openPostReactions(post, "reposts")}>
              <Repeat2 data-icon="inline-start" />
              {t("post.viewReposts")}
            </DropdownMenu.Item>
            <DropdownMenu.Item onSelect={() => openPostReactions(post, "quotes")}>
              <Quote data-icon="inline-start" />
              {t("post.viewQuotes")}
            </DropdownMenu.Item>
            <DropdownMenu.Separator />
            <DropdownMenu.Item onSelect={() => (inspectorOpen = true)}>
              <Info data-icon="inline-start" />
              {t("post.inspect")}
            </DropdownMenu.Item>
            <DropdownMenu.Separator />
            <DropdownMenu.Item disabled={!post.cid} onSelect={() => (reportOpen = true)}>
              <Flag data-icon="inline-start" />
              {t("post.report")}
            </DropdownMenu.Item>
            <DropdownMenu.Separator />
            <DropdownMenu.Item onSelect={() => void hidePost(post)}>
              <EyeOff data-icon="inline-start" />
              {t("post.hide")}
            </DropdownMenu.Item>
            {#if !isOwn && post.author.did}
              <DropdownMenu.Separator />
              <DropdownMenu.Item onSelect={() => void mutePostAuthor(post)}>
                <VolumeX data-icon="inline-start" />
                {t("post.mute")}
              </DropdownMenu.Item>
              <DropdownMenu.Item onSelect={() => void blockPostAuthor(post)}>
                <Ban data-icon="inline-start" />
                {t("post.block")}
              </DropdownMenu.Item>
            {/if}
            {#if isOwn}
              <DropdownMenu.Separator />
              <DropdownMenu.Item
                disabled={action.pendingPin || !post.cid}
                onSelect={() => void togglePinPost(post)}
              >
                {#if isPinned}
                  <PinOff data-icon="inline-start" />
                {:else}
                  <Pin data-icon="inline-start" />
                {/if}
                {isPinned ? t("post.unpin") : t("post.pin")}
              </DropdownMenu.Item>
              <DropdownMenu.Item
                disabled={!post.cid}
                onSelect={() => openPostGates(post)}
              >
                <SlidersHorizontal data-icon="inline-start" />
                {t("post.gates")}
              </DropdownMenu.Item>
              <DropdownMenu.Item
                disabled={!post.cid || !editable}
                onSelect={() => void openEditPost(post)}
              >
                <Pencil data-icon="inline-start" />
                {t("post.edit")}
              </DropdownMenu.Item>
              <DropdownMenu.Item
                disabled={action.pendingDelete}
                onSelect={() => void deletePost(post)}
              >
                <Trash2 data-icon="inline-start" />
                {t("post.delete")}
              </DropdownMenu.Item>
            {/if}
          </DropdownMenu.Content>
        </DropdownMenu.Root>
      </div>
      <div
        class="mt-1 flex min-w-0 flex-wrap items-center gap-x-1.5 gap-y-0.5 text-xs text-ink-faint"
      >
        <button
          type="button"
          disabled={!post.author.did}
          onclick={openProfile}
          aria-label={postContext}
          class="min-w-0 truncate text-left hover:underline disabled:cursor-default disabled:no-underline"
        >
          @{post.author.handle}
        </button>
        <button
          type="button"
          onclick={openThread}
          aria-label={`${formatRelativeTime(post.createdAt)}${postSnippet ? ` · ${postSnippet}` : ""}`}
          class="shrink-0 tabular-nums hover:underline"
        >
          · {formatRelativeTime(post.createdAt)}
        </button>
        {#if post.editedAt}
          <button
            type="button"
            onclick={() => void openPostHistory(post)}
            aria-label={`${t("post.editHistory")}: ${postContext}`}
            class="shrink-0 hover:underline"
            title={t("post.editHistory")}
          >
            · {t("post.edited")}
          </button>
        {/if}
        {#if pinned}
          <span
            class="flex shrink-0 items-center gap-1"
            title={t("post.pinned")}
          >
            <Pin class="size-3.5" aria-hidden="true" />
            {t("post.pinned")}
          </span>
        {/if}
      </div>

      {#if post.text}
        {#if translation?.status === "ready" && translation.text && !showOriginal}
          <p class="mt-2.5 whitespace-pre-wrap text-sm leading-relaxed">
            {translation.text}
          </p>
          <button
            type="button"
            onclick={() => (showOriginal = true)}
            class="mt-1 text-xs text-ink-faint transition-colors hover:text-ink"
          >
            {t("post.showOriginal")}
          </button>
        {:else}
          <RichText text={post.text} facets={post.facets} class="mt-2.5" />
          {#if translation?.status === "ready"}
            <button
              type="button"
              onclick={() => (showOriginal = false)}
              class="mt-1 text-xs text-ink-faint transition-colors hover:text-ink"
            >
              {t("post.showTranslation")}
            </button>
          {/if}
        {/if}
        {#if translation?.status === "loading"}
          <p class="mt-1 text-xs text-ink-faint">{t("post.translating")}</p>
        {/if}
        {#if translation?.status === "error"}
          <p class="mt-1 text-xs leading-relaxed text-danger">
            {t("post.translateError", {
              detail: translation.error?.detail ?? "",
            })}
          </p>
        {/if}
      {/if}

      {#if post.embed}
        <div class="mt-3" data-card-interactive>
          <PostEmbed embed={post.embed} quotedCid={post.quotedCid} />
        </div>
      {/if}

      {#if post.via}
        <p class="mt-2 truncate text-right text-xs text-ink-faint">
          {t("post.via", { client: post.via })}
        </p>
      {/if}

      <div class="mt-3.5 flex items-center gap-1.5 text-ink-faint">
        <Button
          variant="ghost"
          size="sm"
          aria-label={`${t("thread.open")}: ${postContext}`}
          onclick={openThread}
          class="h-8 gap-1.5 rounded-lg px-2 text-xs font-normal tabular-nums text-ink-faint hover:bg-panel-2 hover:text-ink"
        >
          <MessageSquare data-icon="inline-start" />
          {#if !hideCounts}{post.stats.replies}{/if}
        </Button>
        <DropdownMenu.Root>
          <DropdownMenu.Trigger>
            {#snippet child({ props })}
              <Button
                {...props}
                variant="ghost"
                size="sm"
                disabled={action.pendingRepost}
                aria-label={`${reposted ? t("post.unrepost") : t("post.repost")}: ${postContext}`}
                title={reposted ? t("post.unrepost") : t("post.repost")}
                class={cn(
                  "h-8 gap-1.5 rounded-lg px-2 text-xs font-normal tabular-nums transition-colors",
                  reposted
                    ? "text-brand hover:text-brand"
                    : "text-ink-faint hover:bg-panel-2 hover:text-ink",
                )}
              >
                <Repeat2 data-icon="inline-start" />
                {#if !hideCounts}{reposts}{/if}
              </Button>
            {/snippet}
          </DropdownMenu.Trigger>
          <DropdownMenu.Content align="start" class="w-44">
            <DropdownMenu.Item
              disabled={action.pendingRepost}
              onSelect={() => void toggleRepost(post)}
            >
              <Repeat2 data-icon="inline-start" />
              {reposted ? t("post.unrepost") : t("post.repost")}
            </DropdownMenu.Item>
            <DropdownMenu.Item
              disabled={!post.cid}
              onSelect={() => openQuote(post)}
            >
              <Quote data-icon="inline-start" />
              {t("post.quote")}
            </DropdownMenu.Item>
          </DropdownMenu.Content>
        </DropdownMenu.Root>
        <Button
          variant="ghost"
          size="sm"
          disabled={action.pendingLike}
          aria-label={`${t("post.like")}: ${postContext}`}
          aria-pressed={liked}
          onclick={() => void toggleLike(post)}
          class={cn(
            "h-8 gap-1.5 rounded-lg px-2 text-xs font-normal tabular-nums transition-colors",
            liked
              ? "text-danger hover:text-danger"
              : "text-ink-faint hover:bg-panel-2 hover:text-ink",
          )}
        >
          <Heart
            data-icon="inline-start"
            fill={liked ? "currentColor" : "none"}
          />
          {#if !hideCounts}{likes}{/if}
        </Button>
        <Button
          variant="ghost"
          size="icon-sm"
          onclick={() => void copyLink()}
          class={cn(
            "size-8 rounded-lg transition-colors",
            copied
              ? "text-brand hover:text-brand"
              : "text-ink-faint hover:bg-panel-2 hover:text-ink",
          )}
          aria-label={`${copied ? t("post.copied") : t("post.share")}: ${postContext}`}
          title={copied ? t("post.copied") : t("post.share")}
        >
          {#if copied}
            <Check />
          {:else}
            <Share />
          {/if}
        </Button>
        <Button
          variant="ghost"
          size="icon-sm"
          disabled={action.pendingBookmark}
          aria-pressed={bookmarked}
          onclick={() => void toggleBookmark(post)}
          class={cn(
            "ml-auto size-8 rounded-lg transition-colors",
            bookmarked
              ? "text-brand hover:text-brand"
              : "text-ink-faint hover:bg-panel-2 hover:text-ink",
          )}
          aria-label={`${t("post.bookmark")}: ${postContext}`}
        >
          <Bookmark fill={bookmarked ? "currentColor" : "none"} />
        </Button>
      </div>
      {#if action.error}
        <p class="mt-1 text-xs leading-relaxed text-danger">
          {t("action.error", { detail: action.error.detail ?? "" })}
        </p>
      {/if}
    </div>
  </div>
  {/if}
</div>
{#if reportOpen}
  <ReportDialog bind:open={reportOpen} subject={reportSubject} />
{/if}
{#if inspectorOpen}
  <PostInspectorDialog bind:open={inspectorOpen} {post} />
{/if}
{/if}
