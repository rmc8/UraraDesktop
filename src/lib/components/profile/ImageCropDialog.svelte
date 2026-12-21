<script lang="ts">
  import { Spinner } from "$lib/components/ui/spinner";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import Slider from "$lib/components/app/AccessibleSlider.svelte";
  import { t } from "$lib/state/i18n.svelte";

  export interface CroppedImage {
    data: string;
    mimeType: string;
    preview: string;
  }

  let {
    open = $bindable(false),
    src = null,
    aspect = "square",
    mimeType = "image/jpeg",
    onApply,
  }: {
    open?: boolean;
    src?: string | null;
    aspect?: "square" | "banner";
    mimeType?: string;
    onApply: (image: CroppedImage) => void;
  } = $props();

  let zoom = $state(1);
  let applying = $state(false);
  let error = $state("");

  $effect(() => {
    if (!open) return;
    zoom = 1;
    applying = false;
    error = "";
  });

  function loadImage(source: string): Promise<HTMLImageElement> {
    return new Promise((resolve, reject) => {
      const image = new Image();
      image.onload = () => resolve(image);
      image.onerror = () => reject(new Error("image failed to load"));
      image.src = source;
    });
  }

  async function apply(): Promise<void> {
    if (!src || applying) return;
    applying = true;
    error = "";
    try {
      const image = await loadImage(src);
      const outWidth = aspect === "square" ? 400 : 1200;
      const outHeight = aspect === "square" ? 400 : 400;
      const baseScale = Math.max(outWidth / image.width, outHeight / image.height);
      const scale = baseScale * zoom;
      const drawWidth = image.width * scale;
      const drawHeight = image.height * scale;
      const canvas = document.createElement("canvas");
      canvas.width = outWidth;
      canvas.height = outHeight;
      const context = canvas.getContext("2d");
      if (!context) throw new Error("canvas unavailable");
      context.imageSmoothingQuality = "high";
      context.drawImage(
        image,
        (outWidth - drawWidth) / 2,
        (outHeight - drawHeight) / 2,
        drawWidth,
        drawHeight,
      );
      const type = mimeType === "image/png" ? "image/png" : "image/jpeg";
      const preview = canvas.toDataURL(type, 0.9);
      const comma = preview.indexOf(",");
      onApply({
        preview,
        data: comma >= 0 ? preview.slice(comma + 1) : preview,
        mimeType: type,
      });
      open = false;
    } catch (cropError) {
      error = t("profile.cropError", {
        detail: cropError instanceof Error ? cropError.message : String(cropError),
      });
    } finally {
      applying = false;
    }
  }
</script>

<Dialog.Root bind:open>
  <Dialog.Content class="max-w-lg">
    <Dialog.Header>
      <Dialog.Title>{t("profile.cropTitle")}</Dialog.Title>
    </Dialog.Header>
    {#if src}
      <div class="flex min-w-0 flex-col gap-4">
        <div
          class={aspect === "square"
            ? "mx-auto aspect-square w-full max-w-xs overflow-hidden rounded-lg border border-line bg-panel-2"
            : "aspect-[3/1] w-full overflow-hidden rounded-lg border border-line bg-panel-2"}
        >
          <img
            {src}
            alt=""
            style={`transform:scale(${zoom})`}
            class="size-full object-cover transition-transform duration-100"
          />
        </div>
        <label class="flex items-center gap-3 text-xs text-ink-muted">
          <span class="shrink-0">{t("profile.cropZoom")}</span>
          <Slider
            type="single"
            min={1}
            max={3}
            step={0.05}
            value={zoom}
            onValueChange={(value) => (zoom = value)}
            label={t("profile.cropZoom")}
          />
        </label>
        {#if error}
          <p class="text-xs leading-relaxed text-danger">{error}</p>
        {/if}
      </div>
    {/if}
    <Dialog.Footer>
      <Button
        variant="outline"
        size="sm"
        disabled={applying}
        onclick={() => (open = false)}
        class="h-8 rounded-lg px-3 text-sm font-medium"
      >
        {t("common.cancel")}
      </Button>
      <Button
        size="sm"
        disabled={applying || !src}
        onclick={() => void apply()}
        class="h-8 gap-1.5 rounded-lg px-3 text-sm font-medium"
      >
        {#if applying}
          <Spinner class="size-4 animate-spin" />
        {/if}
        {t("profile.cropApply")}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
