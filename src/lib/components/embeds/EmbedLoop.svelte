<script lang="ts">
  import Play from "@lucide/svelte/icons/play";
  import type { LoopMedia } from "$lib/domain/embedProviders";
  import { t } from "$lib/state/i18n.svelte";

  let {
    media,
    compact = false,
  }: { media: LoopMedia; compact?: boolean } = $props();

  let paused = $state(false);
  let videoEl = $state<HTMLVideoElement | null>(null);

  const aspectStyle = $derived(
    media.width && media.height
      ? `aspect-ratio: ${media.width} / ${media.height};`
      : "aspect-ratio: 16 / 9;",
  );

  function togglePlayback() {
    const video = videoEl;
    if (!video) return;
    if (video.paused) {
      paused = false;
      void video.play();
    } else {
      paused = true;
      video.pause();
    }
  }
</script>

{#if media.mp4Url}
  <div
    class={compact
      ? "relative max-h-64 w-full overflow-hidden bg-panel-2"
      : "relative max-h-[420px] w-full overflow-hidden bg-panel-2"}
    style={aspectStyle}
  >
    <video
      bind:this={videoEl}
      src={media.mp4Url}
      class="block size-full object-contain"
      autoplay
      muted
      loop
      playsinline
      onplay={() => (paused = false)}
      onpause={() => (paused = true)}
    ></video>
    <button
      type="button"
      onclick={togglePlayback}
      class="absolute inset-0 grid cursor-pointer place-items-center bg-transparent"
      aria-label={paused
        ? t("embed.playAnimation")
        : t("embed.pauseAnimation")}
    >
      {#if paused}
        <span
          class="grid size-11 place-items-center rounded-full bg-black/60 text-white"
        >
          <Play fill="currentColor" />
        </span>
      {/if}
    </button>
  </div>
{:else}
  <img
    src={media.url}
    alt=""
    loading="lazy"
    class={compact
      ? "block max-h-64 w-full bg-panel-2 object-contain"
      : "block max-h-[420px] w-full bg-panel-2 object-contain"}
  />
{/if}
