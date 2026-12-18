<script lang="ts">
  import { Spinner } from "$lib/components/ui/spinner";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import * as Select from "$lib/components/ui/select";
  import { Textarea } from "$lib/components/ui/textarea";
  import { LANGUAGE_OPTIONS } from "$lib/domain/composeModel";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { cn } from "$lib/domain/utils";
  import { t } from "$lib/state/i18n.svelte";
  import {
    closeEditPost,
    postEditUi,
    savePostEdit,
  } from "$lib/state/postEdit.svelte";

  const maxLength = 300;

  let text = $state("");
  let lang = $state("");
  let loadedFor = "";

  $effect(() => {
    const post = postEditUi.editing;
    if (!post) {
      loadedFor = "";
      return;
    }
    if (post.id === loadedFor) return;
    loadedFor = post.id;
    text = post.text;
    lang = post.langs?.[0] ?? "";
  });

  const length = $derived([...text].length);
  const canSave = $derived(
    !postEditUi.saving &&
      text.trim().length > 0 &&
      length <= maxLength,
  );
  const langOptions = $derived(
    lang && !LANGUAGE_OPTIONS.some((option) => option.id === lang)
      ? [{ id: lang, labelKey: lang }, ...LANGUAGE_OPTIONS]
      : LANGUAGE_OPTIONS,
  );
  const langItems = $derived(
    langOptions.map((option) => ({
      value: option.id || "auto",
      label: t(option.labelKey),
    })),
  );

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const post = postEditUi.editing;
    if (!post || !canSave) return;
    await savePostEdit(post, text, lang ? [lang] : []);
  }
</script>

<Dialog.Root
  open={postEditUi.editing !== null}
  onOpenChange={(open) => {
    if (!open) closeEditPost();
  }}
>
  <Dialog.Content class={settingsDialogClass("medium")}>
    <Dialog.Header>
      <Dialog.Title>{t("post.edit")}</Dialog.Title>
    </Dialog.Header>

    <form onsubmit={submit} class="flex min-h-0 min-w-0 flex-1 flex-col gap-4">
      <div class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto pr-1">
        <Textarea
          bind:value={text}
          rows={5}
          disabled={postEditUi.saving}
          class="min-h-28 rounded-lg"
        />
        <div class="flex items-center justify-between gap-2 text-xs text-ink-muted">
          <label class="flex items-center gap-2">
            <span>{t("compose.language")}</span>
            <Select.Root
              type="single"
              value={lang || "auto"}
              items={langItems}
              onValueChange={(value) => (lang = value === "auto" ? "" : value)}
              disabled={postEditUi.saving}
            >
              <Select.Trigger size="sm" aria-label={t("compose.language")}>
                <Select.Value />
              </Select.Trigger>
              <Select.Content>
                <Select.Group>
                  {#each langOptions as option (option.id)}
                    <Select.Item
                      value={option.id || "auto"}
                      label={t(option.labelKey)}
                    >
                      {t(option.labelKey)}
                    </Select.Item>
                  {/each}
                </Select.Group>
              </Select.Content>
            </Select.Root>
          </label>
          <span
            class={cn(
              "font-mono tabular-nums",
              length > maxLength ? "text-danger" : "text-ink-faint",
            )}
          >
            {length} / {maxLength}
          </span>
        </div>
        {#if postEditUi.error}
          <p class="text-xs leading-relaxed text-danger">
            {t("post.editError", { detail: postEditUi.error })}
          </p>
        {/if}
        <p class="text-xs leading-relaxed text-ink-faint">
          {t("post.editHint")}
        </p>
      </div>

      <Dialog.Footer>
        <Button
          type="button"
          variant="outline"
          size="sm"
          disabled={postEditUi.saving}
          onclick={closeEditPost}
          class="h-8 rounded-lg px-3 text-sm font-medium"
        >
          {t("common.cancel")}
        </Button>
        <Button
          type="submit"
          size="sm"
          disabled={!canSave}
          class="h-8 gap-1.5 rounded-lg px-4 text-sm font-medium"
        >
          {#if postEditUi.saving}
            <Spinner class="animate-spin" />
          {/if}
          {t("common.save")}
        </Button>
      </Dialog.Footer>
    </form>
  </Dialog.Content>
</Dialog.Root>
