<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { chatState, joinGroupByLink } from "$lib/state/chat.svelte";
  import { errorText } from "$lib/state/errorText";
  import { t } from "$lib/state/i18n.svelte";

  let { open = $bindable(false) }: { open?: boolean } = $props();

  let link = $state("");
  let submitting = $state(false);
  let error = $state("");
  let notice = $state("");

  $effect(() => {
    if (!open) return;
    link = "";
    submitting = false;
    error = "";
    notice = "";
  });

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!link.trim() || submitting) return;
    submitting = true;
    error = "";
    notice = "";
    const result = await joinGroupByLink(link);
    submitting = false;
    if (!result) {
      error = errorText("messages.groupError", chatState.actionError);
      return;
    }
    if (result.convo) {
      open = false;
      return;
    }
    notice = t("messages.joinRequested");
  }
</script>

<Dialog.Root bind:open>
  <Dialog.Content class={settingsDialogClass("small")}>
    <Dialog.Header>
      <Dialog.Title>{t("messages.joinWithLink")}</Dialog.Title>
    </Dialog.Header>

    <form onsubmit={submit} class="flex min-h-0 min-w-0 flex-1 flex-col gap-3">
      <label class="flex flex-col gap-1.5">
        <span class="text-xs font-medium text-ink-muted">
          {t("messages.joinLink")}
        </span>
        <Input
          bind:value={link}
          placeholder={t("messages.joinLinkPlaceholder")}
          disabled={submitting}
          class="h-9 rounded-lg"
        />
      </label>
      {#if error}
        <p class="text-xs leading-relaxed text-danger">{error}</p>
      {/if}
      {#if notice}
        <p class="text-xs leading-relaxed text-ink-muted">{notice}</p>
      {/if}

      <Dialog.Footer>
        <Button
          type="button"
          variant="outline"
          size="sm"
          disabled={submitting}
          onclick={() => (open = false)}
          class="h-8 rounded-lg px-3 text-sm font-medium"
        >
          {t("common.cancel")}
        </Button>
        <Button
          type="submit"
          size="sm"
          disabled={submitting || !link.trim()}
          class="h-8 gap-1.5 rounded-lg px-4 text-sm font-medium"
        >
          {#if submitting}
            <LoaderCircle class="animate-spin" />
          {/if}
          {t("messages.joinGroup")}
        </Button>
      </Dialog.Footer>
    </form>
  </Dialog.Content>
</Dialog.Root>
