<script lang="ts">
  import Composer from "./Composer.svelte";
  import * as Dialog from "$lib/components/ui/dialog";
  import { t } from "$lib/i18n.svelte";

  let { open = $bindable(false) }: { open?: boolean } = $props();
</script>

<Dialog.Root bind:open>
  <Dialog.Content class="sm:max-w-lg">
    <Dialog.Header>
      <Dialog.Title>{t("compose.title")}</Dialog.Title>
    </Dialog.Header>
    <Composer framed={false} />
  </Dialog.Content>
</Dialog.Root>
