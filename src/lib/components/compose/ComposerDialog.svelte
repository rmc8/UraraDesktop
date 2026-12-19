<script lang="ts">
  import Composer from "./Composer.svelte";
  import * as Dialog from "$lib/components/ui/dialog";
  import { closeComposer, composeState } from "$lib/state/compose.svelte";
  import { t } from "$lib/state/i18n.svelte";

  const title = $derived(
    composeState.mode === "reply"
      ? t("compose.replyTitle")
      : composeState.mode === "quote"
        ? t("compose.quoteTitle")
        : t("compose.title"),
  );
</script>

<Dialog.Root bind:open={composeState.open}>
  <Dialog.Content class="sm:max-w-2xl flex h-[80dvh] max-h-[80dvh] flex-col overflow-hidden">
    <Dialog.Header class="shrink-0">
      <Dialog.Title>{title}</Dialog.Title>
    </Dialog.Header>
    <Composer
      framed={false}
      fill
      mode={composeState.mode}
      target={composeState.target}
      prefill={composeState.prefill}
      onSubmitted={closeComposer}
    />
  </Dialog.Content>
</Dialog.Root>
