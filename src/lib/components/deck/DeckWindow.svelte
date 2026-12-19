<script lang="ts">
  import * as Dialog from "$lib/components/ui/dialog";
  import ProfileView from "../profile/ProfileView.svelte";
  import ThreadDetailView from "../thread/ThreadDetailView.svelte";
  import { auth } from "$lib/state/auth.svelte";
  import {
    backDeckWindow,
    closeDeckWindow,
    deckWindow,
  } from "$lib/state/deckWindow.svelte";
  import { t } from "$lib/state/i18n.svelte";

  let lastSelection = auth.selection;
  $effect(() => {
    const selection = auth.selection;
    if (selection !== lastSelection) {
      lastSelection = selection;
      closeDeckWindow();
    }
  });
</script>

<Dialog.Root
  open={deckWindow.view !== null}
  onOpenChange={(open) => {
    if (!open) closeDeckWindow();
  }}
>
  <Dialog.Content
    showCloseButton={false}
    class="flex h-[85dvh] w-[85vw] max-w-[85vw] flex-col gap-0 overflow-hidden rounded-xl p-0 sm:max-w-[85vw]"
  >
    {#if deckWindow.view}
      <Dialog.Title class="sr-only">
        {deckWindow.view.kind === "profile"
          ? t("profile.title")
          : t("thread.title")}
      </Dialog.Title>
      {#if deckWindow.view.kind === "profile"}
        <ProfileView
          actor={deckWindow.view.actor}
          inWindow
          onClose={backDeckWindow}
        />
      {:else}
        <ThreadDetailView
          uri={deckWindow.view.uri}
          inWindow
          onClose={backDeckWindow}
        />
      {/if}
    {/if}
  </Dialog.Content>
</Dialog.Root>
