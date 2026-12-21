<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import Film from "@lucide/svelte/icons/film";
  import Maximize2 from "@lucide/svelte/icons/maximize-2";
  import Play from "@lucide/svelte/icons/play";
  import PictureInPicture2 from "@lucide/svelte/icons/picture-in-picture-2";
  import Volume2 from "@lucide/svelte/icons/volume-2";
  import VolumeX from "@lucide/svelte/icons/volume-x";
  import type Hls from "hls.js";
  import type { VideoEmbed } from "$lib/domain/post";
  import Slider from "$lib/components/app/AccessibleSlider.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import { localPrefs } from "$lib/state/localPrefs.svelte";
  import { cn } from "$lib/domain/utils";
  import { isRendered } from "$lib/domain/visibility";
  import { layout } from "$lib/state/layout.svelte";

  let { embed, compact = false }: { embed: VideoEmbed; compact?: boolean } =
    $props();

  let playing = $state(false);
  let starting = $state(false);
  let failed = $state(false);
  let muted = $state(false);
  let volume = $state(1);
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
        if (
          !entries.some((entry) => entry.isIntersecting) ||
          !isRendered(target)
        ) {
          return;
        }
        autoStarted = true;
        observer.disconnect();
        void startPlayback();
      },
      { rootMargin: "100px 0px" },
    );
    observer.observe(target);
    return () => observer.disconnect();
  });

  // Pause playback when the containing home layout is hidden.
  $effect(() => {
    void layout.mode;
    const target = containerEl;
    if (!target || isRendered(target)) return;
    videoEl?.pause();
    playing = false;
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
      videoEl.muted = muted;
      videoEl.volume = volume;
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

  function toggleMute() {
    muted = !muted;
    if (videoEl) videoEl.muted = muted;
  }

  function setVolume(next: number) {
    volume = Math.min(1, Math.max(0, next));
    if (videoEl) {
      videoEl.volume = volume;
      if (volume > 0 && muted) {
        muted = false;
        videoEl.muted = false;
      }
    }
  }

  async function togglePip() {
    const element = videoEl;
    if (!element) return;
    try {
      if (document.pictureInPictureElement) {
        await document.exitPictureInPicture();
      } else {
        await element.requestPictureInPicture();
      }
    } catch {
      // Picture-in-picture is not available in every webview.
    }
  }

  async function toggleFullscreen() {
    const element = videoEl;
    if (!element) return;
    try {
      if (document.fullscreenElement) {
        await document.exitFullscreen();
      } else {
        await element.requestFullscreen();
      }
    } catch {
      // Fullscreen can be denied by the host webview.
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
      bind:muted
      bind:volume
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
    <div
      class="absolute bottom-12 left-2 flex items-center gap-1 rounded-lg bg-black/65 px-1.5 py-1 text-white backdrop-blur-sm"
    >
      <button
        type="button"
        onclick={toggleMute}
        aria-label={muted ? t("embed.unmute") : t("embed.mute")}
        title={muted ? t("embed.unmute") : t("embed.mute")}
        class="grid size-7 place-items-center rounded-md transition-colors hover:bg-white/15"
      >
        {#if muted || volume === 0}
          <VolumeX />
        {:else}
          <Volume2 />
        {/if}
      </button>
      <Slider
        type="single"
        min={0}
        max={1}
        step={0.05}
        value={muted ? 0 : volume}
        onValueChange={(value) => setVolume(value)}
        label={t("embed.volume")}
        title={t("embed.volume")}
        class="w-16"
      />
      <button
        type="button"
        onclick={() => void togglePip()}
        aria-label={t("embed.pictureInPicture")}
        title={t("embed.pictureInPicture")}
        class="grid size-7 place-items-center rounded-md transition-colors hover:bg-white/15"
      >
        <PictureInPicture2 />
      </button>
      <button
        type="button"
        onclick={() => void toggleFullscreen()}
        aria-label={t("embed.fullscreen")}
        title={t("embed.fullscreen")}
        class="grid size-7 place-items-center rounded-md transition-colors hover:bg-white/15"
      >
        <Maximize2 />
      </button>
    </div>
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
