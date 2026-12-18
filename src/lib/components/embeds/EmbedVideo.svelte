<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import Film from "@lucide/svelte/icons/film";
  import Play from "@lucide/svelte/icons/play";
  import type Hls from "hls.js";
  import type { VideoEmbed } from "$lib/domain/post";
  import { t } from "$lib/state/i18n.svelte";
  import { localPrefs } from "$lib/state/localPrefs.svelte";
  import { cn } from "$lib/domain/utils";

  let { embed, compact = false }: { embed: VideoEmbed; compact?: boolean } =
    $props();

  let playing = $state(false);
  let starting = $state(false);
  let failed = $state(false);
  let videoEl = $state<HTMLVideoElement | null>(null);
  let hls: Hls | null = null;
  let disposed = false;
  let containerEl = $state<HTMLDivElement | null>(null);
  let autoStarted = false;

  $effect(() => {
    if (!localPrefs.autoplayVideos || autoStarted) return;
    const target = containerEl;
    if (!target || typeof IntersectionObserver === "undefined") return;
    const observer = new IntersectionObserver(
      (entries) => {
        if (!entries.some((entry) => entry.isIntersecting)) return;
        autoStarted = true;
        observer.disconnect();
        void startPlayback();
      },
      { rootMargin: "100px 0px" },
    );
    observer.observe(target);
    return () => observer.disconnect();
  });

  const aspectRatio = $derived(
    embed.width && embed.height
      ? `${embed.width} / ${embed.height}`
      : "16 / 9",
  );

  async function startPlayback() {
    if (starting || playing) return;
    starting = true;
    failed = false;
    playing = true;
    await tick();
    if (disposed || !videoEl) {
      starting = false;
      return;
    }
    try {
      if (videoEl.canPlayType("application/vnd.apple.mpegurl")) {
        videoEl.src = embed.playlist;
      } else {
        const { default: HlsCtor } = await import("hls.js");
        if (HlsCtor.isSupported()) {
          hls = new HlsCtor();
          hls.loadSource(embed.playlist);
          hls.attachMedia(videoEl);
        } else {
          videoEl.src = embed.playlist;
        }
      }
      try {
        await videoEl.play();
      } catch {
        // Controls stay visible so the user can start playback manually.
      }
    } catch {
      failed = true;
    } finally {
      starting = false;
    }
  }

  onDestroy(() => {
    disposed = true;
    hls?.destroy();
    hls = null;
  });
</script>

<div
  bind:this={containerEl}
  class={cn(
    "relative overflow-hidden rounded-xl border border-line bg-panel-2",
    compact ? "max-h-64" : "max-h-[600px]",
  )}
  style="aspect-ratio: {aspectRatio};"
>
  {#if playing}
    <video
      bind:this={videoEl}
      class="block size-full bg-black object-contain"
      controls
      playsinline
      poster={embed.thumbnail ?? undefined}
      onerror={() => (failed = true)}
    ></video>
    {#if failed}
      <div
        class="absolute inset-0 grid place-items-center bg-panel-2/95 p-4 text-center text-xs leading-relaxed text-ink-muted"
      >
        {t("embed.videoError")}
      </div>
    {/if}
  {:else}
    <button
      type="button"
      onclick={() => void startPlayback()}
      class="group relative block size-full cursor-pointer"
      aria-label={t("embed.playVideo")}
    >
      {#if embed.thumbnail}
        <img
          src={embed.thumbnail}
          alt={embed.alt ?? ""}
          loading="lazy"
          class="block size-full object-cover"
        />
      {:else}
        <span class="grid size-full place-items-center bg-panel-2 text-ink-faint">
          <Film />
        </span>
      {/if}
      <span
        class="absolute inset-0 grid place-items-center bg-black/10 transition-colors group-hover:bg-black/20"
      >
        <span
          class="grid size-12 place-items-center rounded-full bg-black/65 text-white"
        >
          <Play fill="currentColor" />
        </span>
      </span>
    </button>
  {/if}
</div>
