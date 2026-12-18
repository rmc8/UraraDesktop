<script lang="ts">
  import * as Dialog from "$lib/components/ui/dialog";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { Textarea } from "$lib/components/ui/textarea";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { createGroupChat, chatState } from "$lib/state/chat.svelte";
  import { errorText } from "$lib/state/errorText";
  import { t } from "$lib/state/i18n.svelte";

  let { open = $bindable(false) }: { open?: boolean } = $props();

  let name = $state("");
  let membersText = $state("");
  let submitting = $state(false);
  let error = $state("");

  const members = $derived(
    membersText
      .split(/[\s,]+/)
      .map((item) => item.trim())
      .filter(Boolean),
  );
  const canSubmit = $derived(
    !submitting && name.trim().length > 0 && members.length > 0,
  );

  $effect(() => {
    if (!open) return;
    name = "";
    membersText = "";
    submitting = false;
    error = "";
  });

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!canSubmit) return;
    submitting = true;
    error = "";
    const ok = await createGroupChat(name, members);
    submitting = false;
    if (ok) {
      open = false;
      return;
    }
    error = errorText("messages.groupError", chatState.actionError);
  }
</script>

<Dialog.Root bind:open>
  <Dialog.Content class={settingsDialogClass("small")}>
    <Dialog.Header>
      <Dialog.Title>{t("messages.newGroup")}</Dialog.Title>
      <Dialog.Description>{t("messages.newGroupDescription")}</Dialog.Description>
    </Dialog.Header>

    <form onsubmit={submit} class="flex min-h-0 min-w-0 flex-1 flex-col gap-4">
      <div class="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto pr-1">
        <label class="flex flex-col gap-1.5">
          <span class="text-xs font-medium text-ink-muted">
            {t("messages.groupName")}
          </span>
          <Input
            bind:value={name}
            maxlength={500}
            disabled={submitting}
            class="h-9 rounded-lg"
          />
        </label>
        <label class="flex flex-col gap-1.5">
          <span class="text-xs font-medium text-ink-muted">
            {t("messages.groupMembers")}
          </span>
          <Textarea
            bind:value={membersText}
            rows={4}
            disabled={submitting}
            placeholder={t("messages.groupMembersPlaceholder")}
            class="min-h-24 rounded-lg"
          />
          <span class="text-xs text-ink-faint">
            {t("messages.groupMembersHint")}
          </span>
        </label>
        {#if error}
          <p class="text-xs leading-relaxed text-danger">{error}</p>
        {/if}
      </div>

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
          disabled={!canSubmit}
          class="h-8 rounded-lg px-4 text-sm font-medium"
        >
          {t("messages.createGroup")}
        </Button>
      </Dialog.Footer>
    </form>
  </Dialog.Content>
</Dialog.Root>
