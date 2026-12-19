<script lang="ts">
  import { Spinner } from "$lib/components/ui/spinner";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Label } from "$lib/components/ui/label";
  import { Switch } from "$lib/components/ui/switch";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import type { AppError } from "$lib/domain/errors";
  import type { ProfileSummary } from "$lib/domain/profileModel";
  import { t } from "$lib/state/i18n.svelte";

  let {
    open = $bindable(false),
    profile,
    saving = false,
    error = null,
    onSave,
  }: {
    open?: boolean;
    profile: ProfileSummary | null;
    saving?: boolean;
    error?: AppError | null;
    onSave: (post: boolean, reply: boolean) => Promise<boolean>;
  } = $props();

  let post = $state(false);
  let reply = $state(false);
  let loadedFor = "";

  $effect(() => {
    const current = profile;
    const isOpen = open;
    if (!current || !isOpen) {
      loadedFor = "";
      return;
    }
    const key = `${current.did}:${current.activitySubscription?.post ?? false}:${current.activitySubscription?.reply ?? false}`;
    if (key === loadedFor) return;
    loadedFor = key;
    post = current.activitySubscription?.post ?? false;
    reply = current.activitySubscription?.reply ?? false;
  });

  async function save(): Promise<void> {
    if (saving) return;
    const ok = await onSave(post, reply);
    if (ok) open = false;
  }
</script>

<Dialog.Root
  {open}
  onOpenChange={(next) => {
    open = next;
  }}
>
  <Dialog.Content class={settingsDialogClass("small")}>
    <Dialog.Header>
      <Dialog.Title>{t("profile.activityTitle")}</Dialog.Title>
      <Dialog.Description class="text-xs leading-relaxed text-ink-muted">
        {t("profile.activityDescription")}
      </Dialog.Description>
    </Dialog.Header>
    <div class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto">
      <div
        class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2"
      >
        <Label for="subscribe-activity-posts" class="font-normal text-sm text-ink">
          {t("profile.activityPosts")}
        </Label>
        <Switch
          id="subscribe-activity-posts"
          checked={post}
          onCheckedChange={(checked) => {
            post = checked;
            if (!post) reply = false;
          }}
        />
      </div>
      <div
        class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2"
      >
        <Label for="subscribe-activity-replies" class="font-normal text-sm text-ink">
          {t("profile.activityReplies")}
        </Label>
        <Switch
          id="subscribe-activity-replies"
          checked={reply}
          onCheckedChange={(checked) => {
            reply = checked;
            if (reply) post = true;
          }}
        />
      </div>
      {#if error}
        <p class="text-xs leading-relaxed text-danger">
          {t("profile.activityError", { detail: error.detail ?? "" })}
        </p>
      {/if}
    </div>
    <Dialog.Footer>
      <Button
        type="button"
        variant="outline"
        size="sm"
        disabled={saving}
        onclick={() => (open = false)}
        class="h-8 rounded-lg border-line px-3 text-sm font-medium text-ink"
      >
        {t("common.cancel")}
      </Button>
      <Button
        type="button"
        size="sm"
        disabled={saving}
        onclick={() => void save()}
        class="h-8 gap-1.5 rounded-lg px-4 text-sm font-medium"
      >
        {#if saving}
          <Spinner class="animate-spin" />
        {/if}
        {t("common.save")}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
