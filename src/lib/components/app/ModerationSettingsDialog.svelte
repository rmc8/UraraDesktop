<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { Avatar, AvatarFallback, AvatarImage } from "$lib/components/ui/avatar";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { toAppError } from "$lib/domain/errors";
  import { t } from "$lib/state/i18n.svelte";
  import {
    loadModerationLists,
    moderationUi,
    unblockActor,
    unmuteActor,
  } from "$lib/state/moderation.svelte";
  import type {
    BlockedActor,
    ModerationActor,
  } from "$lib/domain/moderationModel";

  let pendingKey = $state<string | null>(null);
  let actionError = $state("");

  function label(actor: ModerationActor): string {
    return actor.displayName?.trim() || actor.handle;
  }

  function initial(actor: ModerationActor): string {
    return [...label(actor)][0]?.toUpperCase() || "U";
  }

  async function unmute(actor: ModerationActor) {
    if (pendingKey) return;
    pendingKey = `mute:${actor.did}`;
    actionError = "";
    try {
      await unmuteActor(actor.did);
      moderationUi.mutes = moderationUi.mutes.filter(
        (item) => item.did !== actor.did,
      );
    } catch (error) {
      actionError = t("moderation.actionError", {
        detail: toAppError(error, "moderation").detail ?? "",
      });
    } finally {
      pendingKey = null;
    }
  }

  async function unblock(block: BlockedActor) {
    if (pendingKey) return;
    pendingKey = `block:${block.blockUri}`;
    actionError = "";
    try {
      await unblockActor(block.blockUri);
      moderationUi.blocks = moderationUi.blocks.filter(
        (item) => item.blockUri !== block.blockUri,
      );
    } catch (error) {
      actionError = t("moderation.actionError", {
        detail: toAppError(error, "moderation").detail ?? "",
      });
    } finally {
      pendingKey = null;
    }
  }
</script>

<Dialog.Root bind:open={moderationUi.open}>
  <Dialog.Content class={settingsDialogClass("medium")}>
    <Dialog.Header>
      <Dialog.Title>{t("moderation.title")}</Dialog.Title>
    </Dialog.Header>

    <div class="flex min-h-0 min-w-0 flex-1 flex-col gap-5 overflow-y-auto pr-1">
      {#if moderationUi.loading}
        <div class="flex items-center gap-2 py-8 text-xs text-ink-faint">
          <LoaderCircle class="size-4 animate-spin" />
          {t("moderation.loading")}
        </div>
      {:else if moderationUi.error}
        <div class="flex flex-col items-start gap-2">
          <p class="text-xs leading-relaxed text-danger">
            {t("moderation.loadError", {
              detail: moderationUi.error.detail ?? "",
            })}
          </p>
          <Button
            variant="outline"
            size="sm"
            onclick={() => void loadModerationLists()}
            class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
          >
            {t("common.refresh")}
          </Button>
        </div>
      {:else}
        {#if actionError}
          <p class="text-xs leading-relaxed text-danger">{actionError}</p>
        {/if}

        <section class="flex flex-col gap-2">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("moderation.muted")}
            <span class="ml-1 font-mono tabular-nums text-ink-faint">
              {moderationUi.mutes.length}
            </span>
          </h2>
          {#if moderationUi.mutes.length === 0}
            <p class="text-xs text-ink-faint">{t("moderation.emptyMutes")}</p>
          {:else}
            <div class="flex flex-col gap-1">
              {#each moderationUi.mutes as actor (actor.did)}
                <div
                  class="flex items-center gap-3 rounded-lg border border-line px-3 py-2"
                >
                  <Avatar class="size-8">
                    {#if actor.avatar}
                      <AvatarImage src={actor.avatar} alt="" />
                    {/if}
                    <AvatarFallback
                      class="bg-brand-soft text-xs font-medium text-brand"
                    >
                      {initial(actor)}
                    </AvatarFallback>
                  </Avatar>
                  <div class="min-w-0 flex-1 leading-tight">
                    <div class="truncate text-sm font-medium">
                      {label(actor)}
                    </div>
                    <div class="truncate text-xs text-ink-faint">
                      @{actor.handle}
                    </div>
                  </div>
                  <Button
                    variant="outline"
                    size="sm"
                    disabled={pendingKey !== null}
                    onclick={() => void unmute(actor)}
                    class="h-8 shrink-0 rounded-md border-line px-3 text-xs text-ink hover:bg-panel-2"
                  >
                    {t("moderation.unmute")}
                  </Button>
                </div>
              {/each}
            </div>
          {/if}
        </section>

        <section class="flex flex-col gap-2">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("moderation.blocked")}
            <span class="ml-1 font-mono tabular-nums text-ink-faint">
              {moderationUi.blocks.length}
            </span>
          </h2>
          {#if moderationUi.blocks.length === 0}
            <p class="text-xs text-ink-faint">{t("moderation.emptyBlocks")}</p>
          {:else}
            <div class="flex flex-col gap-1">
              {#each moderationUi.blocks as block (block.blockUri)}
                <div
                  class="flex items-center gap-3 rounded-lg border border-line px-3 py-2"
                >
                  <Avatar class="size-8">
                    {#if block.avatar}
                      <AvatarImage src={block.avatar} alt="" />
                    {/if}
                    <AvatarFallback
                      class="bg-brand-soft text-xs font-medium text-brand"
                    >
                      {initial(block)}
                    </AvatarFallback>
                  </Avatar>
                  <div class="min-w-0 flex-1 leading-tight">
                    <div class="truncate text-sm font-medium">
                      {label(block)}
                    </div>
                    <div class="truncate text-xs text-ink-faint">
                      @{block.handle}
                    </div>
                  </div>
                  <Button
                    variant="outline"
                    size="sm"
                    disabled={pendingKey !== null}
                    onclick={() => void unblock(block)}
                    class="h-8 shrink-0 rounded-md border-line px-3 text-xs text-ink hover:bg-panel-2"
                  >
                    {t("moderation.unblock")}
                  </Button>
                </div>
              {/each}
            </div>
          {/if}
        </section>
      {/if}
    </div>

    <Dialog.Footer>
      <Button
        variant="outline"
        size="sm"
        onclick={() => (moderationUi.open = false)}
        class="h-8 rounded-lg px-3 text-sm font-medium"
      >
        {t("common.close")}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
