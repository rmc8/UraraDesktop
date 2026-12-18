<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import RichText from "./RichText.svelte";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { formatRelativeTime } from "$lib/domain/time";
  import { t } from "$lib/state/i18n.svelte";
  import {
    closePostHistory,
    postEditUi,
  } from "$lib/state/postEdit.svelte";

  const versions = $derived(postEditUi.historyPosts);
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
