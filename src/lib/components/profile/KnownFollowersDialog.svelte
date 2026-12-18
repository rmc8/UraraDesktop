<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Button } from "$lib/components/ui/button";
  import VerifiedBadge from "./VerifiedBadge.svelte";
  import {
    closeKnownFollowers,
    knownFollowersState,
    loadKnownFollowers,
    loadMoreKnownFollowers,
  } from "$lib/state/knownFollowers.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import { navigate } from "$lib/state/navigation.svelte";
  import type { ActorResult } from "$lib/domain/actorModel";

  function openActor(actor: ActorResult) {
    closeKnownFollowers();
    navigate({ kind: "profile", actor: actor.did });
  }
</script>

<Dialog.Root bind:open={knownFollowersState.open}>
  <Dialog.Content
    class="flex max-h-[70vh] flex-col gap-0 overflow-hidden p-0 sm:max-w-md"
  >
    <Dialog.Header class="gap-1 border-b border-line px-5 pb-4 pt-4 text-left">
      <Dialog.Title class="text-base">
        {t("profile.knownFollowersTitle")}
      </Dialog.Title>
    </Dialog.Header>

    <div class="min-h-0 flex-1 overflow-y-auto">
      {#if knownFollowersState.status === "idle" ||
        knownFollowersState.status === "loading"}
        <p
          class="flex items-center justify-center gap-2 px-5 py-8 text-sm text-ink-faint"
        >
          <LoaderCircle class="animate-spin" />
          {t("timeline.loading")}
        </p>
      {:else if knownFollowersState.status === "error"}
        <div class="flex flex-col items-center gap-3 px-5 py-8 text-center">
          <p class="text-sm text-ink-muted">
            {t("profile.followListError", {
              detail: knownFollowersState.error?.detail ?? "",
            })}
          </p>
          <Button
            variant="outline"
            size="sm"
            class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
            onclick={() => void loadKnownFollowers()}
          >
            {t("timeline.retry")}
          </Button>
        </div>
      {:else if knownFollowersState.actors.length === 0}
        <p class="px-5 py-8 text-center text-sm text-ink-faint">
          {t("profile.knownFollowersEmpty")}
        </p>
      {:else}
        <div>
          {#each knownFollowersState.actors as actor (actor.did)}
            {@const name = actor.displayName?.trim() || actor.handle}
            <button
              type="button"
              onclick={() => openActor(actor)}
              class="flex w-full items-start gap-3 border-b border-line px-5 py-4 text-left transition-colors hover:bg-panel-2/60"
            >
              {#if actor.avatar}
                <img
                  src={actor.avatar}
                  alt=""
                  loading="lazy"
                  class="size-10 shrink-0 rounded-full bg-panel-2 object-cover"
                />
              {:else}
                <span
                  class="grid size-10 shrink-0 place-items-center rounded-full bg-panel-2 text-sm font-medium text-ink-muted"
                >
                  {[...name][0]?.toUpperCase() || "U"}
                </span>
              {/if}
              <span class="min-w-0 flex-1">
                <span class="flex items-center gap-1 text-sm font-medium">
                  <span class="truncate">{name}</span>
                  {#if actor.verified}
                    <VerifiedBadge />
                  {/if}
                </span>
                <span class="block truncate text-xs text-ink-faint">
                  @{actor.handle}
                </span>
                {#if actor.description}
                  <span
                    class="mt-1 block line-clamp-2 text-sm leading-relaxed text-ink-muted"
                  >
                    {actor.description}
                  </span>
                {/if}
              </span>
            </button>
          {/each}
        </div>
        {#if knownFollowersState.loadingMore ||
          knownFollowersState.loadMoreError ||
          knownFollowersState.cursor}
          <div class="flex flex-col items-center gap-2 px-5 py-4">
            {#if knownFollowersState.loadingMore}
              <span class="flex items-center gap-2 text-xs text-ink-faint">
                <LoaderCircle class="animate-spin" />
                {t("timeline.loadingMore")}
              </span>
            {:else if knownFollowersState.loadMoreError}
              <p class="text-xs text-ink-faint">
                {t("profile.followListError", {
                  detail: knownFollowersState.loadMoreError.detail ?? "",
                })}
              </p>
              <Button
                variant="outline"
                size="sm"
                class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
                onclick={() => void loadMoreKnownFollowers()}
              >
                {t("timeline.retry")}
              </Button>
            {:else if knownFollowersState.cursor}
              <Button
                variant="outline"
                size="sm"
                class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
                onclick={() => void loadMoreKnownFollowers()}
              >
                {t("common.loadMore")}
              </Button>
            {/if}
          </div>
        {/if}
      {/if}
    </div>
  </Dialog.Content>
</Dialog.Root>
