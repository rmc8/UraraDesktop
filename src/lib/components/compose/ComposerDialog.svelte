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
  <Dialog.Content class="sm:max-w-2xl max-h-[90dvh] overflow-y-auto">
    <Dialog.Header>
      <Dialog.Title>{title}</Dialog.Title>
    </Dialog.Header>
    <Composer
      framed={false}
      mode={composeState.mode}
      target={composeState.target}
      onSubmitted={closeComposer}
    />
  </Dialog.Content>
</Dialog.Root>
