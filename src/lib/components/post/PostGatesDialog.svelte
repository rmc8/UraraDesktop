<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { REPLY_RESTRICTIONS } from "$lib/domain/composeModel";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { t } from "$lib/state/i18n.svelte";
  import {
    closePostGates,
    loadPostGates,
    postGatesUi,
    savePostGates,
  } from "$lib/state/postGates.svelte";

  let replyRestriction = $state("everyone");
  let allowQuotes = $state(true);
  let loadedFor = "";

  $effect(() => {
    const post = postGatesUi.post;
    if (!post) {
      loadedFor = "";
      return;
    }
    if (postGatesUi.status !== "ready") return;
    const key = `${post.id}:${postGatesUi.replyRestriction}:${postGatesUi.allowQuotes}`;
    if (key === loadedFor) return;
    loadedFor = key;
    replyRestriction = postGatesUi.replyRestriction;
    allowQuotes = postGatesUi.allowQuotes;
  });

  const hasListRestriction = $derived(postGatesUi.replyRestriction === "list");
  const saving = $derived(postGatesUi.saving);
  const ready = $derived(postGatesUi.status === "ready");

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!ready || saving) return;
    await savePostGates(replyRestriction, allowQuotes);
  }
</script>

<Dialog.Root
  open={postGatesUi.post !== null}
  onOpenChange={(open) => {
    if (!open) closePostGates();
  }}
>
  <Dialog.Content class={settingsDialogClass("small")}>
    <Dialog.Header>
      <Dialog.Title>{t("post.gatesTitle")}</Dialog.Title>
      <Dialog.Description>{t("post.gatesDescription")}</Dialog.Description>
    </Dialog.Header>

    {#if postGatesUi.status === "loading"}
      <div
        class="flex items-center justify-center gap-2 py-8 text-xs text-ink-faint"
      >
        <LoaderCircle class="size-4 animate-spin" />
        {t("timeline.loading")}
      </div>
    {:else if postGatesUi.status === "error"}
      <div class="flex flex-col items-center gap-3 py-6">
        <p class="text-xs leading-relaxed text-danger">
          {postGatesUi.error}
        </p>
        <Button
          variant="outline"
          size="sm"
          onclick={() => void loadPostGates()}
          class="h-8 rounded-lg border-line px-3 text-xs"
        >
          {t("timeline.retry")}
        </Button>
      </div>
    {:else if ready}
      <form onsubmit={submit} class="flex min-h-0 flex-1 flex-col gap-4">
        <div class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto">
          <label class="flex flex-col gap-1.5 text-xs text-ink-muted">
            <span>{t("post.gatesReplyRestriction")}</span>
            <select
              bind:value={replyRestriction}
              disabled={saving}
              aria-label={t("post.gatesReplyRestriction")}
              class="h-9 rounded-lg border border-line bg-panel-2 px-2 text-sm text-ink outline-none focus-visible:border-line-strong"
            >
              {#each REPLY_RESTRICTIONS as option (option.id)}
                <option value={option.id}>{t(option.labelKey)}</option>
              {/each}
              {#if hasListRestriction}
                <option value="list">{t("post.gatesListRestriction")}</option>
              {/if}
            </select>
          </label>

          <label
            class="flex cursor-pointer items-center justify-between gap-3 rounded-lg border border-line px-3 py-2 text-sm text-ink"
          >
            <span>{t("post.gatesAllowQuotes")}</span>
            <input
              type="checkbox"
              bind:checked={allowQuotes}
              disabled={saving}
              class="size-4 accent-brand"
            />
          </label>

          {#if postGatesUi.error}
            <p class="text-xs leading-relaxed text-danger">
              {postGatesUi.error}
            </p>
          {/if}
        </div>

        <Dialog.Footer>
          <Button
            type="button"
            variant="outline"
            size="sm"
            disabled={saving}
            onclick={closePostGates}
            class="h-8 rounded-lg px-3 text-sm font-medium"
          >
            {t("common.cancel")}
          </Button>
          <Button
            type="submit"
            size="sm"
            disabled={saving}
            class="h-8 gap-1.5 rounded-lg px-4 text-sm font-medium"
          >
            {#if saving}
              <LoaderCircle class="animate-spin" />
            {/if}
            {t("common.save")}
          </Button>
        </Dialog.Footer>
      </form>
    {/if}
  </Dialog.Content>
</Dialog.Root>
