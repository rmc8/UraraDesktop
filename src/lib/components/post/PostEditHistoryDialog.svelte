<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import RichText from "./RichText.svelte";
  import EmbedMedia from "../embeds/EmbedMedia.svelte";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { imageAltTexts, mediaEmbed } from "$lib/domain/postEdit";
  import { formatRelativeTime } from "$lib/domain/time";
  import type { PostEmbed } from "$lib/domain/post";
  import { t } from "$lib/state/i18n.svelte";
  import {
    closePostHistory,
    postEditUi,
  } from "$lib/state/postEdit.svelte";

  const versions = $derived(postEditUi.historyPosts);

  function renderableMedia(embed: PostEmbed | null | undefined) {
    const media = mediaEmbed(embed);
    if (!media) return null;
    if (media.kind === "external" || media.kind === "images" || media.kind === "video") {
      return media;
    }
    return null;
  }

  function altsChanged(
    current: PostEmbed | null | undefined,
    previous: PostEmbed | null | undefined,
  ): boolean {
    return (
      JSON.stringify(imageAltTexts(current) ?? []) !==
      JSON.stringify(imageAltTexts(previous) ?? [])
    );
  }
</script>

<Dialog.Root
  open={postEditUi.historyUri !== null}
  onOpenChange={(open) => {
    if (!open) closePostHistory();
  }}
>
  <Dialog.Content class={settingsDialogClass("medium")}>
    <Dialog.Header>
      <Dialog.Title>{t("post.editHistory")}</Dialog.Title>
    </Dialog.Header>

    <div class="flex min-h-0 min-w-0 flex-1 flex-col gap-2 overflow-y-auto pr-1">
      {#if postEditUi.historyStatus === "loading"}
        <div class="flex items-center gap-2 py-6 text-xs text-ink-faint">
          <LoaderCircle class="size-4 animate-spin" />
          {t("timeline.loading")}
        </div>
      {:else if postEditUi.historyStatus === "error"}
        <p class="text-xs leading-relaxed text-danger">
          {t("post.editError", { detail: postEditUi.historyError })}
        </p>
      {:else if versions.length === 0}
        <p class="py-6 text-center text-sm text-ink-faint">
          {t("post.editHistoryEmpty")}
        </p>
      {:else}
        {#each versions as version, index (version.cid ?? `${version.id}-${index}`)}
          {@const previous = versions[index + 1]}
          {@const media = renderableMedia(version.embed)}
          {@const altChanged =
            !!previous && altsChanged(version.embed, previous.embed)}
          {@const langChanged =
            !!previous &&
            (version.langs ?? []).join(",") !== (previous.langs ?? []).join(",")}
          <article class="rounded-lg border border-line px-3 py-2">
            <div
              class="flex items-center justify-between gap-2 text-xs text-ink-faint"
            >
              <span class="font-medium text-ink-muted">
                {index === versions.length - 1
                  ? t("post.editOriginal")
                  : index === 0
                    ? t("post.edited")
                    : t("post.editPrevious")}
              </span>
              <span>
                {formatRelativeTime(version.editedAt ?? version.createdAt)}
              </span>
            </div>
            {#if version.text}
              <div class="mt-1.5">
                <RichText text={version.text} facets={version.facets} />
              </div>
            {/if}
            {#if media}
              <div class="mt-2">
                <EmbedMedia embed={media} compact />
              </div>
            {/if}
            {#if altChanged || langChanged}
              <div class="mt-2 flex flex-wrap gap-1.5">
                {#if altChanged}
                  <span
                    class="rounded-md border border-line bg-panel-2 px-2 py-0.5 text-[11px] text-ink-muted"
                  >
                    {t("post.editAltChanged")}
                  </span>
                {/if}
                {#if langChanged}
                  <span
                    class="rounded-md border border-line bg-panel-2 px-2 py-0.5 text-[11px] text-ink-muted"
                  >
                    {t("post.editLangChanged")}
                  </span>
                {/if}
              </div>
            {/if}
            {#if version.stats.replies || version.stats.reposts || version.stats.likes}
              <div class="mt-2 text-xs text-ink-faint tabular-nums">
                {t("post.editCounts", {
                  replies: version.stats.replies,
                  reposts: version.stats.reposts,
                  likes: version.stats.likes,
                })}
              </div>
            {/if}
          </article>
        {/each}
      {/if}
    </div>

    <Dialog.Footer>
      <Button
        variant="outline"
        size="sm"
        onclick={closePostHistory}
        class="h-8 rounded-lg px-3 text-sm font-medium"
      >
        {t("common.close")}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
