<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { Textarea } from "$lib/components/ui/textarea";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { t } from "$lib/state/i18n.svelte";
  import { navigate } from "$lib/state/navigation.svelte";
  import {
    closeCreateStarterPack,
    createStarterPack,
    starterPackCreateUi,
  } from "$lib/state/starterPack.svelte";

  let name = $state("");
  let description = $state("");
  let members = $state("");

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!name.trim() || starterPackCreateUi.saving) return;
    const list = members
      .split(/[\n,]+/)
      .map((value) => value.trim())
      .filter(Boolean);
    void createStarterPack(name, description, list);
  }

  function openCreated() {
    const created = starterPackCreateUi.created;
    if (!created) return;
    closeCreateStarterPack();
    navigate({ kind: "starterPack", uri: created.uri });
  }
</script>

<Dialog.Root
  open={starterPackCreateUi.open}
  onOpenChange={(open) => {
    if (!open) closeCreateStarterPack();
  }}
>
  <Dialog.Content class={settingsDialogClass("small")}>
    <Dialog.Header>
      <Dialog.Title>{t("starterPack.createTitle")}</Dialog.Title>
      <Dialog.Description>
        {t("starterPack.createDescription")}
      </Dialog.Description>
    </Dialog.Header>

    {#if starterPackCreateUi.created}
      {@const created = starterPackCreateUi.created}
      <div class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto pr-1">
        <p class="text-sm text-ink">
          {t("starterPack.createdResult", { added: created.added })}
        </p>
        <p class="break-all font-mono text-xs text-ink-faint">
          {created.uri}
        </p>
        {#if created.failed.length > 0}
          <div class="rounded-lg border border-line px-3 py-2">
            <p class="text-xs font-medium text-ink-muted">
              {t("starterPack.failedMembers")}
            </p>
            <ul class="mt-1 flex flex-col gap-0.5 text-xs text-ink-faint">
              {#each created.failed as failure (failure)}
                <li class="break-words">{failure}</li>
              {/each}
            </ul>
          </div>
        {/if}
      </div>
      <Dialog.Footer>
        <Button
          size="sm"
          onclick={openCreated}
          class="h-8 rounded-lg px-3 text-sm font-medium"
        >
          {t("starterPack.openCreated")}
        </Button>
        <Button
          variant="outline"
          size="sm"
          onclick={closeCreateStarterPack}
          class="h-8 rounded-lg px-3 text-sm"
        >
          {t("common.close")}
        </Button>
      </Dialog.Footer>
    {:else}
      <form onsubmit={submit} class="flex min-h-0 flex-1 flex-col gap-3">
        <div class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto pr-1">
          <label class="flex flex-col gap-1 text-xs text-ink-muted">
            <span>{t("starterPack.name")}</span>
            <Input
              bind:value={name}
              maxlength={100}
              placeholder={t("starterPack.namePlaceholder")}
              class="h-9 rounded-lg border-line bg-panel-2 text-sm text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
            />
          </label>
          <label class="flex flex-col gap-1 text-xs text-ink-muted">
            <span>{t("starterPack.description")}</span>
            <Textarea
              bind:value={description}
              rows={3}
              maxlength={3000}
              placeholder={t("starterPack.descriptionPlaceholder")}
              class="min-h-16 resize-y rounded-lg border-line bg-panel-2 text-sm text-ink placeholder:text-ink-faint"
            />
          </label>
          <label class="flex flex-col gap-1 text-xs text-ink-muted">
            <span>{t("starterPack.membersInput")}</span>
            <Textarea
              bind:value={members}
              rows={4}
              placeholder={t("starterPack.membersPlaceholder")}
              class="min-h-20 resize-y rounded-lg border-line bg-panel-2 font-mono text-xs text-ink placeholder:text-ink-faint"
            />
          </label>
          {#if starterPackCreateUi.error}
            <p class="text-xs leading-relaxed text-danger">
              {t("starterPack.createError", {
                detail: starterPackCreateUi.error.detail ?? "",
              })}
            </p>
          {/if}
        </div>
        <Dialog.Footer>
          <Button
            type="submit"
            size="sm"
            disabled={starterPackCreateUi.saving || !name.trim()}
            class="h-8 gap-1.5 rounded-lg px-3 text-sm font-medium"
          >
            {#if starterPackCreateUi.saving}
              <LoaderCircle class="animate-spin" />
            {/if}
            {t("starterPack.create")}
          </Button>
          <Button
            type="button"
            variant="outline"
            size="sm"
            onclick={closeCreateStarterPack}
            class="h-8 rounded-lg px-3 text-sm"
          >
            {t("common.cancel")}
          </Button>
        </Dialog.Footer>
      </form>
    {/if}
  </Dialog.Content>
</Dialog.Root>
