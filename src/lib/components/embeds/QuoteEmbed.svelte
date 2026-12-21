<script lang="ts">
  import List from "@lucide/svelte/icons/list";
  import Rss from "@lucide/svelte/icons/rss";
  import Users from "@lucide/svelte/icons/users";
  import EmbedMedia from "./EmbedMedia.svelte";
  import PostAvatar from "../post/PostAvatar.svelte";
  import VerifiedBadge from "../profile/VerifiedBadge.svelte";
  import RichText from "../post/RichText.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import {
    navigate,
    openFeedView,
    openThreadView,
  } from "$lib/state/navigation.svelte";
  import { formatRelativeTime } from "$lib/domain/time";
  import type {
    QuotedCollection,
    QuotedCollectionKind,
    QuotedPost,
    QuoteUnavailable,
  } from "$lib/domain/post";

  let {
    record = null,
    collection = null,
    unavailable = null,
    quotedCid = null,
  }: {
    record?: QuotedPost | null;
    collection?: QuotedCollection | null;
    unavailable?: QuoteUnavailable | null;
    quotedCid?: string | null;
  } = $props();

  const editedAfterQuote = $derived(
    Boolean(
      record?.editedAt &&
        quotedCid &&
        record.cid &&
        record.cid !== quotedCid,
    ),
  );

  const reason = $derived(
    unavailable ?? (record || collection ? null : "unsupported"),
  );

  function openQuoted() {
    if (record?.uri) openThreadView(record.uri);
  }

  function openCollection() {
    if (!collection?.uri) return;
    if (collection.kind === "feed") {
      openFeedView({ kind: "feed", uri: collection.uri }, collection.name);
    } else if (collection.kind === "list") {
      openFeedView({ kind: "list", uri: collection.uri }, collection.name);
    } else {
      navigate({ kind: "starterPack", uri: collection.uri });
    }
  }

  function collectionIcon(kind: QuotedCollectionKind) {
    return kind === "feed" ? Rss : kind === "list" ? List : Users;
  }
</script>

{#if collection}
  {@const Icon = collectionIcon(collection.kind)}
  <div class="overflow-hidden rounded-xl border border-line bg-panel-2/60">
    <div class="p-4">
      <button
        type="button"
        onclick={openCollection}
        aria-label={`${collection.name} @${collection.creatorHandle}`}
        class="group flex w-full items-center gap-3 text-left"
      >
        <span
          class="grid size-10 shrink-0 place-items-center overflow-hidden rounded-lg border border-line bg-panel text-ink-muted"
        >
          {#if collection.avatar}
            <img
              src={collection.avatar}
              alt=""
              loading="lazy"
              class="size-full object-cover"
            />
          {:else}
            <Icon />
          {/if}
        </span>
        <span class="min-w-0 flex-1">
          <span
            class="block truncate text-sm font-medium text-ink group-hover:underline"
          >
            {collection.name}
          </span>
          <span class="block truncate text-xs text-ink-faint">
            @{collection.creatorHandle}
          </span>
        </span>
        <span
          class="shrink-0 rounded-md border border-line bg-panel px-2 py-0.5 text-[11px] text-ink-muted"
        >
          {t(`embed.collection.${collection.kind}`)}
        </span>
      </button>
      {#if collection.description}
        <p class="mt-2 line-clamp-3 whitespace-pre-wrap text-xs leading-relaxed text-ink-muted">
          {collection.description}
        </p>
      {/if}
    </div>
  </div>
{:else if record}
  <div class="overflow-hidden rounded-xl border border-line bg-panel-2/60">
    <div class="p-4">
      <button
        type="button"
        onclick={openQuoted}
        aria-label={`${record.author.name} (@${record.author.handle})${record.createdAt ? ` · ${formatRelativeTime(record.createdAt)}` : ""}`}
        class="group flex w-full items-center gap-2 text-left"
      >
        <PostAvatar author={record.author} class="size-5 text-xs" />
        <span
          class="min-w-0 truncate text-sm font-medium text-ink group-hover:underline"
        >
          {record.author.name}
        </span>
        {#if record.author.verified}
          <VerifiedBadge />
        {/if}
        <span class="min-w-0 truncate text-xs text-ink-faint">
          @{record.author.handle}
        </span>
        {#if record.createdAt}
          <span class="ml-auto shrink-0 text-xs text-ink-faint">
            {formatRelativeTime(record.createdAt)}
          </span>
        {/if}
        {#if record.editedAt}
          <span class="shrink-0 text-[11px] text-ink-faint">
            {t("post.edited")}
          </span>
        {/if}
      </button>
      {#if record.text}
        <div class="mt-2">
          <RichText
            text={record.text}
            facets={record.facets}
            class="line-clamp-6"
          />
        </div>
      {/if}
      {#if editedAfterQuote}
        <p class="mt-2 text-xs text-ink-faint">{t("post.editedAfterQuote")}</p>
      {/if}
    </div>
    {#if record.media}
      <div class="px-4 pb-4">
        <EmbedMedia embed={record.media} compact />
      </div>
    {/if}
  </div>
{:else}
  <div
    class="rounded-xl border border-line bg-panel-2/60 px-4 py-3 text-sm text-ink-muted"
  >
    {t(`embed.quote.${reason ?? "unsupported"}`)}
  </div>
{/if}
