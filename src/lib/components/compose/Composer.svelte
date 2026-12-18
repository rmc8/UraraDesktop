<script lang="ts">
  import { onDestroy } from "svelte";
  import ImagePlus from "@lucide/svelte/icons/image-plus";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import X from "@lucide/svelte/icons/x";
  import PostAvatar from "../post/PostAvatar.svelte";
  import { Avatar, AvatarFallback } from "$lib/components/ui/avatar";
  import { Button } from "$lib/components/ui/button";
  import { Card, CardContent } from "$lib/components/ui/card";
  import { Textarea } from "$lib/components/ui/textarea";
  import { auth } from "$lib/state/auth.svelte";
  import { publishPost } from "$lib/state/compose.svelte";
  import type {
    ComposeImage,
    ComposeMode,
    PostRef,
  } from "$lib/domain/composeModel";
  import { toAppError, type AppError } from "$lib/domain/errors";
  import { t } from "$lib/state/i18n.svelte";
  import type { TimelinePost } from "$lib/domain/post";

  let {
    framed = true,
    mode = "new",
    target = null,
    onSubmitted,
  }: {
    framed?: boolean;
    mode?: ComposeMode;
    target?: TimelinePost | null;
    onSubmitted?: () => void;
  } = $props();

  const maxLength = 300;
  const maxImages = 4;
  const maxImageBytes = 1_000_000;
  const allowedImageTypes = ["image/jpeg", "image/png", "image/webp"];

  interface DraftImage {
    id: string;
    file: File;
    url: string;
    alt: string;
    width?: number;
    height?: number;
  }

  let draft = $state("");
  let images = $state<DraftImage[]>([]);
  let imageError = $state<string | null>(null);
  let submitting = $state(false);
  let error = $state<AppError | null>(null);
  let fileInput = $state<HTMLInputElement | null>(null);
  let threadRoot = $state<PostRef | null>(null);
  let threadParent = $state<PostRef | null>(null);
  let threadActive = $state(false);
  let imageSeq = 0;

  const length = $derived([...draft].length);
  const accountInitial = $derived(
    (
      [...(auth.account?.displayName?.trim() || auth.account?.handle || "U")][0] ??
      "U"
    ).toUpperCase(),
  );
  const canSubmit = $derived(
    !submitting &&
      length <= maxLength &&
      (mode === "quote" || draft.trim().length > 0 || images.length > 0),
  );
  const contextLabel = $derived.by(() => {
    if (!target) return "";
    if (mode === "reply") {
      return t("compose.replyTo", { name: target.author.name });
    }
    if (mode === "quote") {
      return t("compose.quoteTo", { name: target.author.name });
    }
    return "";
  });
  const draftKey = $derived(
    mode === "new" && auth.account?.did
      ? `urara-desktop.draft.${auth.account.did}`
      : null,
  );
  let loadedDraftKey = "";

  // Restore the stored draft once the active account is known.
  $effect(() => {
    const key = draftKey;
    if (!key || key === loadedDraftKey) return;
    loadedDraftKey = key;
    try {
      draft = localStorage.getItem(key) ?? "";
    } catch {
      draft = "";
    }
  });

  // Persist new-post drafts per account as the user types.
  $effect(() => {
    const key = draftKey;
    const value = draft;
    if (!key || key !== loadedDraftKey) return;
    try {
      if (value.trim()) localStorage.setItem(key, value);
      else localStorage.removeItem(key);
    } catch {
      // storage may be unavailable in private contexts
    }
  });

  onDestroy(() => {
    for (const image of images) URL.revokeObjectURL(image.url);
  });

  function clearImages() {
    for (const image of images) URL.revokeObjectURL(image.url);
    images = [];
  }

  function measureImage(url: string): Promise<{ width?: number; height?: number }> {
    return new Promise((resolve) => {
      const img = new Image();
      img.onload = () =>
        resolve({ width: img.naturalWidth, height: img.naturalHeight });
      img.onerror = () => resolve({});
      img.src = url;
    });
  }

  async function onFiles(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const files = Array.from(input.files ?? []);
    input.value = "";
    imageError = null;
    for (const file of files) {
      if (images.length >= maxImages) break;
      if (!allowedImageTypes.includes(file.type)) {
        imageError = t("compose.unsupportedImage");
        continue;
      }
      if (file.size > maxImageBytes) {
        imageError = t("compose.imageTooLarge");
        continue;
      }
      const url = URL.createObjectURL(file);
      const dims = await measureImage(url);
      imageSeq += 1;
      images = [
        ...images,
        { id: `img-${imageSeq}`, file, url, alt: "", ...dims },
      ];
    }
  }

  function removeImage(id: string) {
    const found = images.find((image) => image.id === id);
    if (found) URL.revokeObjectURL(found.url);
    images = images.filter((image) => image.id !== id);
  }

  function setAlt(id: string, value: string) {
    const found = images.find((image) => image.id === id);
    if (found) found.alt = value;
  }

  function fileToBase64(file: File): Promise<string> {
    return new Promise((resolve, reject) => {
      const reader = new FileReader();
      reader.onload = () => {
        const result = typeof reader.result === "string" ? reader.result : "";
        const comma = result.indexOf(",");
        resolve(comma >= 0 ? result.slice(comma + 1) : result);
      };
      reader.onerror = () => reject(reader.error ?? new Error("read failed"));
      reader.readAsDataURL(file);
    });
  }

  function finishThread() {
    threadRoot = null;
    threadParent = null;
    threadActive = false;
    onSubmitted?.();
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!canSubmit) return;
    submitting = true;
    error = null;
    try {
      const payloadImages: ComposeImage[] = await Promise.all(
        images.map(async (image) => ({
          data: await fileToBase64(image.file),
          mimeType: image.file.type,
          alt: image.alt,
          width: image.width,
          height: image.height,
        })),
      );
      const thread =
        threadRoot && threadParent
          ? { replyRoot: threadRoot, replyParent: threadParent }
          : {};
      const created = await publishPost(draft, mode, target, {
        images: payloadImages,
        ...thread,
      });
      draft = "";
      clearImages();
      imageError = null;
      if (mode === "new") {
        threadRoot = threadRoot ?? created;
        threadParent = created;
        threadActive = true;
      } else {
        onSubmitted?.();
      }
    } catch (submitError) {
      error = toAppError(submitError, "compose");
    } finally {
      submitting = false;
    }
  }
</script>

{#snippet body()}
  <form onsubmit={submit} class="flex min-w-0 flex-1 gap-3">
    <Avatar class="size-9 shrink-0">
      <AvatarFallback class="bg-brand-soft text-xs font-medium text-brand">
        {accountInitial}
      </AvatarFallback>
    </Avatar>
    <div class="min-w-0 flex-1">
      {#if threadActive}
        <div
          class="mb-2 flex items-center justify-between gap-2 rounded-lg border border-line bg-panel-2/50 px-3 py-1.5 text-xs text-ink-muted"
        >
          <span>{t("compose.threadPosted")}</span>
          <Button
            type="button"
            variant="ghost"
            size="sm"
            onclick={finishThread}
            class="h-7 rounded-md px-2 text-xs"
          >
            {t("compose.threadDone")}
          </Button>
        </div>
      {/if}
      {#if contextLabel}
        <p class="mb-1.5 truncate text-xs text-ink-faint">{contextLabel}</p>
      {/if}
      {#if target && (mode === "reply" || mode === "quote")}
        <div class="mb-2 rounded-lg border border-line bg-panel-2/50 px-3 py-2">
          <div class="flex min-w-0 items-center gap-2">
            <PostAvatar author={target.author} class="size-5 text-xs" />
            <span class="truncate text-xs font-medium">
              {target.author.name}
            </span>
            <span class="min-w-0 truncate text-xs text-ink-faint">
              @{target.author.handle}
            </span>
          </div>
          {#if target.text}
            <p
              class="mt-1 line-clamp-3 whitespace-pre-wrap text-xs leading-relaxed text-ink-muted"
            >
              {target.text}
            </p>
          {/if}
        </div>
      {/if}
      <Textarea
        bind:value={draft}
        rows={2}
        disabled={submitting}
        placeholder={t("compose.placeholder")}
        aria-label={t("compose.placeholder")}
        class="min-h-0 resize-none border-0 bg-transparent px-0 py-0 text-sm leading-relaxed text-ink placeholder:text-ink-faint focus-visible:border-transparent focus-visible:ring-0 disabled:opacity-60"
      ></Textarea>
      {#if images.length > 0}
        <div class="mt-2 grid grid-cols-2 gap-2">
          {#each images as image (image.id)}
            <div class="rounded-lg border border-line bg-panel-2/40 p-1.5">
              <div class="relative overflow-hidden rounded-md">
                <img
                  src={image.url}
                  alt={image.alt}
                  class="h-24 w-full object-cover"
                />
                <button
                  type="button"
                  onclick={() => removeImage(image.id)}
                  disabled={submitting}
                  aria-label={t("compose.removeImage")}
                  title={t("compose.removeImage")}
                  class="absolute right-1 top-1 grid size-6 place-items-center rounded-md bg-panel/90 text-ink-muted transition-colors hover:text-ink disabled:opacity-60"
                >
                  <X />
                </button>
              </div>
              <input
                type="text"
                value={image.alt}
                oninput={(event) =>
                  setAlt(image.id, event.currentTarget.value)}
                maxlength={1000}
                disabled={submitting}
                placeholder={t("compose.addAlt")}
                aria-label={t("compose.addAlt")}
                class="mt-1 h-7 w-full rounded-md border-0 bg-transparent px-1 text-xs text-ink placeholder:text-ink-faint focus-visible:outline-none disabled:opacity-60"
              />
            </div>
          {/each}
        </div>
      {/if}
      {#if imageError}
        <p class="mt-1 text-xs leading-relaxed text-danger">{imageError}</p>
      {/if}
      {#if error}
        <p class="mt-1 text-xs leading-relaxed text-danger">
          {t("compose.error", { detail: error.detail ?? "" })}
        </p>
      {/if}
      <div class="mt-2 flex items-center gap-2">
        <input
          bind:this={fileInput}
          type="file"
          accept="image/jpeg,image/png,image/webp"
          multiple
          class="hidden"
          onchange={onFiles}
        />
        <Button
          type="button"
          variant="ghost"
          size="icon-sm"
          disabled={submitting || images.length >= maxImages}
          onclick={() => fileInput?.click()}
          aria-label={t("compose.addImage")}
          title={t("compose.addImage")}
          class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
        >
          <ImagePlus />
        </Button>
        <span class="font-mono text-xs tabular-nums text-ink-faint">
          {images.length} / {maxImages}
        </span>
        <div class="ml-auto flex items-center gap-3">
          <span
            class="font-mono text-xs tabular-nums"
            class:text-danger={length > maxLength}
            class:text-ink-faint={length <= maxLength}
          >
            {length} / {maxLength}
          </span>
          <Button
            type="submit"
            size="sm"
            disabled={!canSubmit}
            class="h-8 gap-1.5 rounded-lg px-4 text-sm font-medium"
          >
            {#if submitting}
              <LoaderCircle class="animate-spin" />
            {/if}
            {t("compose.submit")}
          </Button>
        </div>
      </div>
    </div>
  </form>
{/snippet}

{#if framed}
  <Card class="gap-0 py-0 ring-line">
    <CardContent class="px-4 py-4">
      {@render body()}
    </CardContent>
  </Card>
{:else}
  {@render body()}
{/if}
