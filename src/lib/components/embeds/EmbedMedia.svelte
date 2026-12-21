<script lang="ts">
  import ArrowUpRight from "@lucide/svelte/icons/arrow-up-right";
  import AtSign from "@lucide/svelte/icons/at-sign";
  import Check from "@lucide/svelte/icons/check";
  import ChevronLeft from "@lucide/svelte/icons/chevron-left";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import Link from "@lucide/svelte/icons/link";
  import { Spinner } from "$lib/components/ui/spinner";
  import Play from "@lucide/svelte/icons/play";
  import RotateCcw from "@lucide/svelte/icons/rotate-ccw";
  import ZoomIn from "@lucide/svelte/icons/zoom-in";
  import ZoomOut from "@lucide/svelte/icons/zoom-out";
  import Plus from "@lucide/svelte/icons/plus";
  import { openUrl } from "$lib/api/opener";
  import EmbedLoop from "./EmbedLoop.svelte";
  import EmbedPoll from "./EmbedPoll.svelte";
  import EmbedVideo from "./EmbedVideo.svelte";
  import StandardSiteLogo from "../brand/StandardSiteLogo.svelte";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { isTauriRuntime } from "$lib/state/auth.svelte";
  import {
    extractGiphy,
    extractKlipy,
    extractPollUrl,
    extractTenor,
    extractXPost,
  } from "$lib/domain/embedProviders";
  import { extractExternalEmbedPlayer } from "$lib/domain/externalPlayer";
  import { t } from "$lib/state/i18n.svelte";
  import {
    standardSiteActionFor,
    toggleStandardSite,
  } from "$lib/state/standardSiteActions.svelte";
  import {
    hostOf,
    type ExternalEmbed,
    type ImagesEmbed,
    type PostImage,
    type VideoEmbed,
  } from "$lib/domain/post";
  import { theme } from "$lib/state/theme.svelte";
  import { localPrefs } from "$lib/state/localPrefs.svelte";
  import { cn } from "$lib/domain/utils";

  let {
    embed,
    compact = false,
  }: {
    embed: ExternalEmbed | ImagesEmbed | VideoEmbed;
    compact?: boolean;
  } = $props();

  let viewerOpen = $state(false);
  let viewerIndex = $state(0);
  let viewerZoom = $state(1);
  let pointerStartX: number | null = null;
  let showPlayer = $state(false);

  const externalEmbed = $derived(embed.kind === "external" ? embed : null);
  const imageEmbed = $derived(embed.kind === "images" ? embed : null);
  const videoEmbed = $derived(embed.kind === "video" ? embed : null);
  const pollInfo = $derived(
    externalEmbed ? extractPollUrl(externalEmbed.uri) : null,
  );
  const xPost = $derived(
    externalEmbed ? extractXPost(externalEmbed.uri) : null,
  );
  const giphy = $derived(
    externalEmbed ? extractGiphy(externalEmbed.uri) : null,
  );
  const loopMedia = $derived(
    externalEmbed
      ? (extractTenor(externalEmbed.uri) ?? extractKlipy(externalEmbed.uri))
      : null,
  );
  const externalPlayer = $derived(
    externalEmbed && !pollInfo && !xPost && !giphy && !loopMedia
      ? extractExternalEmbedPlayer(externalEmbed.uri)
      : null,
  );
  const xEmbedUrl = $derived(
    xPost
      ? `https://platform.twitter.com/embed/Tweet.html?id=${xPost.id}&dnt=true&theme=${theme.mode}`
      : null,
  );
  const standardSite = $derived(externalEmbed?.standardSite ?? null);
  const standardSiteAction = $derived(
    standardSite ? standardSiteActionFor(standardSite) : null,
  );
  const embedSite = $derived(
    externalEmbed
      ? externalEmbed.source?.trim() || hostOf(externalEmbed.uri)
      : "",
  );
  const embedMeta = $derived.by(() => {
    const external = externalEmbed;
    if (!external) return "";
    if (external.readingTimeMinutes) {
      return t("post.articleMeta", { n: external.readingTimeMinutes });
    }
    return external.article ? t("post.article") : "";
  });
  const images = $derived(imageEmbed?.images ?? []);
  const activeImage = $derived(viewerOpen ? (images[viewerIndex] ?? null) : null);

  function openImage(index: number) {
    viewerIndex = index;
    viewerZoom = 1;
    viewerOpen = true;
  }

  function stepImage(delta: number) {
    if (images.length < 2) return;
    viewerIndex = (viewerIndex + delta + images.length) % images.length;
    viewerZoom = 1;
  }

  function setZoom(next: number) {
    viewerZoom = Math.min(4, Math.max(1, Math.round(next * 100) / 100));
  }

  function handleWheel(event: WheelEvent) {
    if (!viewerOpen) return;
    event.preventDefault();
    setZoom(viewerZoom + (event.deltaY < 0 ? 0.25 : -0.25));
  }

  function handlePointerDown(event: PointerEvent) {
    if (event.pointerType === "mouse") return;
    pointerStartX = event.clientX;
  }

  function handlePointerUp(event: PointerEvent) {
    if (pointerStartX === null) return;
    const delta = event.clientX - pointerStartX;
    pointerStartX = null;
    if (Math.abs(delta) < 48) return;
    if (viewerZoom > 1) return;
    stepImage(delta < 0 ? 1 : -1);
  }

  function handleKeydown(event: KeyboardEvent) {
    if (!viewerOpen) return;
    if (event.key === "ArrowLeft") {
      event.preventDefault();
      stepImage(-1);
    } else if (event.key === "ArrowRight") {
      event.preventDefault();
      stepImage(1);
    } else if (event.key === "+" || event.key === "=") {
      event.preventDefault();
      setZoom(viewerZoom + 0.25);
    } else if (event.key === "-" || event.key === "_") {
      event.preventDefault();
      setZoom(viewerZoom - 0.25);
    } else if (event.key === "0") {
      event.preventDefault();
      viewerZoom = 1;
    }
  }

  function imageStyle(image: PostImage, count: number): string | undefined {
    if (count !== 1 || !image.width || !image.height) return undefined;
    const ratio = Math.min(3 / 2, Math.max(2 / 3, image.width / image.height));
    return `aspect-ratio: ${ratio};`;
  }

  async function openExternal(event: MouseEvent, uri: string) {
    event.preventDefault();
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
</script>

<svelte:window onkeydown={handleKeydown} />

{#if externalEmbed}
  {@const external = externalEmbed}
  {#if pollInfo}
    <EmbedPoll
      info={pollInfo}
      title={external.title && external.title !== external.uri
        ? external.title
        : ""}
      url={external.uri}
    />
  {:else if xPost && xEmbedUrl}
    <div class="overflow-hidden rounded-xl border border-line bg-panel">
      {#if showPlayer}
        <div class={compact ? "h-[320px] w-full bg-panel-2" : "h-[380px] w-full bg-panel-2"}>
          <iframe
            class="block size-full border-0"
            src={xEmbedUrl}
            title={t("embed.xPost")}
            loading="lazy"
            allow="autoplay; encrypted-media; picture-in-picture; fullscreen"
            allowfullscreen
            referrerpolicy="strict-origin-when-cross-origin"
          ></iframe>
        </div>
      {:else}
        <button
          type="button"
          onclick={() => (showPlayer = true)}
          class="flex w-full items-center justify-center gap-2 bg-panel-2 px-4 py-5 text-sm font-medium text-ink-muted transition-colors hover:bg-panel hover:text-ink"
          aria-label={t("embed.loadX")}
        >
          <AtSign />
          {t("embed.loadX")}
        </button>
      {/if}
    </div>
  {:else if giphy || loopMedia}
    <div class="overflow-hidden rounded-xl border border-line bg-panel">
      {#if giphy}
        <a
          href={external.uri}
          onclick={(event) => void openExternal(event, external.uri)}
          aria-label={`${t("post.openInBrowser")}: ${external.title || embedSite}`}
          class="block bg-panel-2"
        >
          <img
            src={giphy.imageUrl}
            alt=""
            loading="lazy"
            decoding="async"
            class={compact
              ? "mx-auto block max-h-64 w-full object-contain"
              : "mx-auto block max-h-[420px] w-full object-contain"}
          />
        </a>
      {:else if loopMedia}
        <EmbedLoop media={loopMedia} {compact} />
      {/if}
      <div
        class="flex items-center justify-between gap-3 border-t border-line px-4 py-2.5 text-xs text-ink-faint"
      >
        <span>{embedSite}</span>
        <a
          href={external.uri}
          onclick={(event) => void openExternal(event, external.uri)}
          aria-label={`${t("post.read")}: ${external.title || embedSite}`}
          class="flex items-center gap-1 font-medium text-brand hover:underline"
        >
          {t("post.read")}
          <ArrowUpRight />
        </a>
      </div>
    </div>
  {:else}
  <div class="overflow-hidden rounded-xl border border-line bg-panel">
    {#if showPlayer && externalPlayer}
      <div
        class="bg-panel-2"
        style="aspect-ratio: {externalPlayer.aspectRatio};"
      >
        <iframe
          class="block size-full border-0"
          src={externalPlayer.embedUrl}
          title={external.title || embedSite}
          allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; fullscreen"
          allowfullscreen
          referrerpolicy="strict-origin-when-cross-origin"
        ></iframe>
      </div>
    {:else if externalPlayer}
      <button
        type="button"
        onclick={() => (showPlayer = true)}
        class="group relative block w-full cursor-pointer"
        aria-label={t("embed.playExternal", {
          title: external.title || embedSite,
        })}
      >
        {#if external.thumb}
          <img
            src={external.thumb}
            alt=""
            loading="lazy"
            decoding="async"
            class={cn(
              "block w-full object-cover",
              compact ? "aspect-[2/1]" : "aspect-[1.91/1]",
            )}
          />
        {:else}
          <span
            class={cn(
              "grid w-full place-items-center bg-panel-2 text-ink-faint",
              compact ? "aspect-[2/1]" : "aspect-[1.91/1]",
            )}
          >
            <Link />
          </span>
        {/if}
        <span
          class="absolute inset-0 grid place-items-center bg-black/10 transition-colors group-hover:bg-black/20"
        >
          <span
            class="grid size-11 place-items-center rounded-full bg-black/65 text-white"
          >
            <Play fill="currentColor" />
          </span>
        </span>
      </button>
    {:else if external.thumb}
      <a
        href={external.uri}
        onclick={(event) => void openExternal(event, external.uri)}
        aria-label={`${t("post.openInBrowser")}: ${external.title || embedSite}`}
        class="block"
      >
        <img
          src={external.thumb}
          alt=""
          loading="lazy"
            decoding="async"
          class={cn(
            "block w-full object-cover",
            compact ? "aspect-[2/1]" : "aspect-[1.91/1]",
          )}
        />
      </a>
    {/if}

    <div class={cn("px-4 pt-4", compact && "px-3 pt-3")}>
      <a
        href={external.uri}
        onclick={(event) => void openExternal(event, external.uri)}
        aria-label={external.title || embedSite}
        class="block"
      >
        <div class="flex items-start gap-3">
          <span
            class="grid size-8 shrink-0 place-items-center rounded-lg bg-brand-soft text-brand"
          >
            {#if standardSite || external.article}
              <StandardSiteLogo />
            {:else}
              <Link />
            {/if}
          </span>
          <div class="min-w-0">
            <div class="flex min-w-0 flex-wrap items-center gap-x-1.5 text-xs text-ink-faint">
              {#if standardSite}
                <span class="inline-flex items-center gap-1 font-medium text-brand">
                  <StandardSiteLogo />
                  {standardSite.kind === "publication"
                    ? t("embed.standardSite.publication")
                    : t("embed.standardSite.document")}
                </span>
                <span aria-hidden="true">·</span>
              {/if}
              <span class="truncate">{embedSite}</span>
            </div>
            <div
              class={cn(
                "mt-1 line-clamp-2 break-words font-medium leading-snug text-ink",
                compact ? "text-sm" : "text-lg",
              )}
            >
              {external.title || embedSite}
            </div>
          </div>
        </div>
        {#if external.description}
          <p
            class="mt-3 line-clamp-2 break-words text-sm leading-relaxed text-ink-muted"
          >
            {external.description}
          </p>
        {/if}
      </a>
    </div>
    <div
      class="mt-3 flex flex-wrap items-center justify-between gap-2 border-t border-line px-4 py-2.5 text-xs text-ink-faint"
    >
      <span>{embedMeta}</span>
      <div class="flex items-center gap-2">
        {#if standardSite && standardSiteAction}
          <Button
            variant="ghost"
            size="sm"
            disabled={standardSiteAction.pending}
            aria-pressed={standardSiteAction.reacted}
            onclick={(event) => {
              event.preventDefault();
              event.stopPropagation();
              void toggleStandardSite(standardSite);
            }}
            class={cn(
              "h-7 gap-1.5 rounded-lg px-2 text-xs font-normal tabular-nums transition-colors",
              standardSiteAction.reacted
                ? "text-brand hover:bg-brand-soft hover:text-brand"
                : "text-ink-muted hover:bg-panel-2 hover:text-ink",
            )}
          >
            {#if standardSiteAction.pending}
              <Spinner data-icon="inline-start" class="animate-spin" />
            {:else if standardSiteAction.reacted}
              <Check data-icon="inline-start" />
            {:else}
              <Plus data-icon="inline-start" />
            {/if}
            {standardSite.kind === "publication"
              ? t("embed.standardSite.subscribe")
              : t("embed.standardSite.recommend")}
            {#if standardSiteAction.count > 0}
              <span
                class={standardSiteAction.reacted
                  ? "text-brand"
                  : "text-ink-faint"}
              >
                {standardSiteAction.count}
              </span>
            {/if}
          </Button>
        {/if}
        <a
          href={external.uri}
          onclick={(event) => void openExternal(event, external.uri)}
          aria-label={`${t("post.read")}: ${external.title || embedSite}`}
          class="flex items-center gap-1 font-medium text-brand hover:underline"
        >
          {t("post.read")}
          <ArrowUpRight />
        </a>
      </div>
    </div>
    {#if standardSiteAction?.error}
      <p class="px-4 pb-3 text-xs leading-relaxed text-danger">
        {t("embed.standardSite.error", {
          detail: standardSiteAction.error.detail ?? "",
        })}
      </p>
    {/if}
  </div>
  {/if}
{:else if videoEmbed}
  <EmbedVideo embed={videoEmbed} {compact} />
{:else if imageEmbed}
  {#if localPrefs.imageLayoutMode === "horizontal" && images.length > 1}
    <div
      class={cn(
        "flex gap-1 overflow-x-auto rounded-xl border border-line p-1",
        localPrefs.hideHorizontalScrollbars && "hide-horizontal-scrollbar",
      )}
    >
      {#each images as image, index (image)}
        <button
          type="button"
          onclick={() => openImage(index)}
          class="group relative block size-40 shrink-0 cursor-zoom-in overflow-hidden rounded-lg bg-panel"
          aria-label={t("embed.openImage", { index: index + 1 })}
        >
          <img
            src={image.url}
            alt={image.alt}
            loading="lazy"
            decoding="async"
            class="block size-full object-cover transition-opacity group-hover:opacity-95"
          />
        </button>
      {/each}
    </div>
  {:else}
  <div
    class={cn(
      "grid gap-1 overflow-hidden rounded-xl border border-line",
      images.length === 1
        ? "grid-cols-1"
        : images.length === 3 && !compact
          ? "aspect-[4/3] grid-cols-2 grid-rows-2"
          : images.length === 3
            ? "grid-cols-3"
            : "grid-cols-2",
    )}
  >
    {#each images as image, index (image)}
      <button
        type="button"
        onclick={() => openImage(index)}
        class={cn(
          "group relative block cursor-zoom-in overflow-hidden bg-panel",
          images.length === 1
            ? cn("aspect-[16/9] w-full", compact ? "max-h-56" : "max-h-[420px]")
            : images.length === 3 && !compact && index === 0
              ? "row-span-2 size-full"
              : images.length === 3 && !compact
                ? "size-full"
                : "aspect-square w-full",
        )}
        style={imageStyle(image, images.length)}
        aria-label={t("embed.openImage", { index: index + 1 })}
      >
        <img
          src={image.url}
          alt={image.alt}
          loading="lazy"
            decoding="async"
          class="block size-full object-cover transition-opacity group-hover:opacity-95"
        />
      </button>
    {/each}
  </div>
  {/if}
{/if}

<Dialog.Root bind:open={viewerOpen}>
  <Dialog.Content
    class="flex h-[85vh] max-h-[85vh] w-[85vw] max-w-[85vw] flex-col gap-3 p-4 sm:max-w-[85vw]"
  >
    <Dialog.Header class="shrink-0 gap-1 pr-8">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div class="flex flex-col gap-1">
          <Dialog.Title class="text-sm font-medium text-ink">
            {t("embed.imageViewer")}
          </Dialog.Title>
          {#if activeImage}
            <Dialog.Description class="text-xs text-ink-muted">
              {t("embed.imageCounter", {
                current: viewerIndex + 1,
                total: images.length,
              })}
            </Dialog.Description>
          {/if}
        </div>
        <div class="flex items-center gap-1">
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={t("embed.zoomOut")}
            title={t("embed.zoomOut")}
            disabled={viewerZoom <= 1}
            onclick={() => setZoom(viewerZoom - 0.25)}
            class="size-8 rounded-lg text-ink-muted hover:bg-panel-2 hover:text-ink disabled:opacity-40"
          >
            <ZoomOut />
          </Button>
          <span class="w-12 text-center font-mono text-xs tabular-nums text-ink-muted">
            {Math.round(viewerZoom * 100)}%
          </span>
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={t("embed.zoomIn")}
            title={t("embed.zoomIn")}
            disabled={viewerZoom >= 4}
            onclick={() => setZoom(viewerZoom + 0.25)}
            class="size-8 rounded-lg text-ink-muted hover:bg-panel-2 hover:text-ink disabled:opacity-40"
          >
            <ZoomIn />
          </Button>
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={t("embed.zoomReset")}
            title={t("embed.zoomReset")}
            disabled={viewerZoom === 1}
            onclick={() => setZoom(1)}
            class="size-8 rounded-lg text-ink-muted hover:bg-panel-2 hover:text-ink disabled:opacity-40"
          >
            <RotateCcw />
          </Button>
        </div>
      </div>
    </Dialog.Header>
    <div
      role="group"
      aria-label={t("embed.imageViewer")}
      class="flex min-h-0 flex-1 items-center justify-center gap-2"
      onpointerdown={handlePointerDown}
      onpointerup={handlePointerUp}
      onwheel={handleWheel}
      ondblclick={() => setZoom(viewerZoom === 1 ? 2 : 1)}
    >
      {#if images.length > 1}
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("embed.previousImage")}
          onclick={() => stepImage(-1)}
          class="size-8 shrink-0 rounded-lg text-ink-muted hover:bg-panel-2 hover:text-ink"
        >
          <ChevronLeft />
        </Button>
      {/if}
      {#if activeImage}
        <div
          class="flex min-h-0 min-w-0 flex-1 items-center justify-center self-stretch overflow-auto rounded-lg bg-canvas"
        >
          <img
            src={activeImage.url}
            alt={activeImage.alt}
            class="mx-auto block max-h-full max-w-full origin-center object-contain transition-transform"
            style="transform: scale({viewerZoom});"
          />
        </div>
      {/if}
      {#if images.length > 1}
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("embed.nextImage")}
          onclick={() => stepImage(1)}
          class="size-8 shrink-0 rounded-lg text-ink-muted hover:bg-panel-2 hover:text-ink"
        >
          <ChevronRight />
        </Button>
      {/if}
    </div>
    {#if activeImage?.alt}
      <p
        class="mx-auto max-w-[640px] shrink-0 text-xs leading-relaxed text-ink-muted"
      >
        {activeImage.alt}
      </p>
    {/if}
  </Dialog.Content>
</Dialog.Root>
