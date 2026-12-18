<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { t } from "$lib/state/i18n.svelte";

  let {
    open = $bindable(false),
    handle = "",
    pending = false,
    onConfirm,
  }: {
    open?: boolean;
    handle?: string;
    pending?: boolean;
    onConfirm: () => void;
  } = $props();
</script>

<Dialog.Root bind:open>
  <Dialog.Content class={settingsDialogClass("small")}>
    <Dialog.Header>
      <Dialog.Title>
        {t("profile.unfollowConfirmTitle", { handle })}
      </Dialog.Title>
    </Dialog.Header>
    <Dialog.Footer>
      <Button
        type="button"
        variant="outline"
        size="sm"
        disabled={pending}
        onclick={() => (open = false)}
        class="h-8 rounded-lg border-line px-3 text-sm font-medium text-ink"
      >
        {t("common.cancel")}
      </Button>
      <Button
        type="button"
        variant="destructive"
        size="sm"
        disabled={pending}
        onclick={() => {
          open = false;
          onConfirm();
        }}
        class="h-8 rounded-lg px-4 text-sm font-medium"
      >
        {t("profile.unfollow")}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
