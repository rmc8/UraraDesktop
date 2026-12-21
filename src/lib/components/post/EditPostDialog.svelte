<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import * as Select from "$lib/components/ui/select";
  import { Textarea } from "$lib/components/ui/textarea";
  import {
    LANGUAGE_OPTIONS,
    SELF_LABEL_OPTIONS,
  } from "$lib/domain/composeModel";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import {
    editTimeRemaining,
    formatEditRemaining,
  } from "$lib/domain/postEdit";
  import { cn } from "$lib/domain/utils";
  import { t } from "$lib/state/i18n.svelte";
  import {
    closeEditPost,
    postEditUi,
    savePostEdit,
  } from "$lib/state/postEdit.svelte";

  const maxLength = 300;

  let text = $state("");
  let primaryLang = $state("");
  let alts = $state<string[]>([]);
  let selectedLabels = $state<string[]>([]);
  let loadedFor = "";
  let now = $state(Date.now());

  const post = $derived(postEditUi.editing);
  const target = $derived(postEditUi.target);
  const lockedLabels = $derived(target?.labels ?? []);
  const availableLabels = $derived(
    SELF_LABEL_OPTIONS.filter(
      (option) => !lockedLabels.includes(option.id),
    ),
  );

  $effect(() => {
    if (!postEditUi.editing) return;
    now = Date.now();
    const interval = setInterval(() => {
      now = Date.now();
    }, 1000);
    return () => clearInterval(interval);
  });

  $effect(() => {
    const current = postEditUi.editing;
    if (!current) {
      loadedFor = "";
      return;
    }
    const currentTarget = postEditUi.target;
    if (!currentTarget) return;
    const token = `${current.id}:${currentTarget.cid}`;
    if (token === loadedFor) return;
    loadedFor = token;
    text = currentTarget.text;
    primaryLang = currentTarget.langs[0] ?? "";
    alts = [...currentTarget.imageAlts];
    selectedLabels = [];
  });

  const effectiveLangs = $derived.by(() => {
    const rest = (target?.langs ?? []).slice(1).filter((lang) => lang !== primaryLang);
    return primaryLang ? [primaryLang, ...rest] : [];
  });

  const remaining = $derived(
    post ? editTimeRemaining(post, now) : 0,
  );
  const unchanged = $derived.by(() => {
    if (!target) return true;
    if (text.trim() !== target.text.trim()) return false;
    if (effectiveLangs.join(",") !== target.langs.join(",")) return false;
    if (
      alts.length !== target.imageAlts.length ||
      alts.some((alt, index) => alt.trim() !== target.imageAlts[index]?.trim())
    ) {
      return false;
    }
    return selectedLabels.length === 0;
  });
  const length = $derived([...text].length);
  const canSave = $derived(
    !postEditUi.checking &&
      !postEditUi.saving &&
      postEditUi.blocked === null &&
      remaining > 0 &&
      !unchanged &&
      text.trim().length > 0 &&
      length <= maxLength,
  );
  const langOptions = $derived(
    primaryLang &&
      !LANGUAGE_OPTIONS.some((option) => option.id === primaryLang)
      ? [{ id: primaryLang, labelKey: primaryLang }, ...LANGUAGE_OPTIONS]
      : LANGUAGE_OPTIONS,
  );
  const langItems = $derived(
    langOptions.map((option) => ({
      value: option.id || "auto",
      label: t(option.labelKey),
    })),
  );

  function toggleLabel(id: string): void {
    selectedLabels = selectedLabels.includes(id)
      ? selectedLabels.filter((label) => label !== id)
      : [...selectedLabels, id];
  }

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const current = postEditUi.editing;
    if (!current || !canSave) return;
    await savePostEdit(
      current,
      text,
      effectiveLangs,
      alts.map((alt) => alt.trim()),
      selectedLabels,
    );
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
        {#if postEditUi.checking}
          <div class="flex items-center gap-2 py-6 text-xs text-ink-faint">
            <LoaderCircle class="size-4 animate-spin" />
            {t("timeline.loading")}
          </div>
        {:else if postEditUi.blocked === "expired"}
          <p class="text-xs leading-relaxed text-danger">
            {t("post.editExpired")}
          </p>
        {:else if postEditUi.blocked === "accountTooNew"}
          <p class="text-xs leading-relaxed text-danger">
            {t("post.editAccountTooNew", { days: postEditUi.waitDays })}
          </p>
        {:else if postEditUi.blocked === "changed"}
          <p class="text-xs leading-relaxed text-danger">
            {t("post.editStale")}
          </p>
        {:else if target}
          {#if remaining > 0}
            <p class="text-xs leading-relaxed text-ink-faint">
              {t("post.editRemaining", {
                time: formatEditRemaining(remaining),
              })}
            </p>
          {:else}
            <p class="text-xs leading-relaxed text-danger">
              {t("post.editExpired")}
            </p>
          {/if}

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
                value={primaryLang || "auto"}
                items={langItems}
                onValueChange={(value) =>
                  (primaryLang = value === "auto" ? "" : value)}
                disabled={postEditUi.saving}
              >
                <Select.Trigger
                  size="sm"
                  class="w-36"
                  aria-label={t("compose.language")}
                >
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

          {#if target.imageAlts.length > 0}
            <div class="flex flex-col gap-2">
              {#each target.imageAlts as _, index (index)}
                <label class="flex flex-col gap-1 text-xs text-ink-muted">
                  <span>{t("post.editImageAlt", { index: index + 1 })}</span>
                  <Input
                    bind:value={alts[index]}
                    disabled={postEditUi.saving}
                    class="h-8 rounded-lg text-sm"
                  />
                </label>
              {/each}
            </div>
          {/if}

          {#if target.canLabel || lockedLabels.length > 0}
            <div class="flex flex-col gap-2 text-xs text-ink-muted">
              <span class="font-medium text-ink">{t("compose.selfLabels")}</span>
              <div class="flex flex-wrap gap-1.5">
                {#each lockedLabels as label (label)}
                  <span
                    class="rounded-md border border-line bg-panel-2 px-2 py-1 text-[11px] text-ink-muted"
                  >
                    {label}
                  </span>
                {/each}
                {#each availableLabels as option (option.id)}
                  <button
                    type="button"
                    disabled={postEditUi.saving}
                    onclick={() => toggleLabel(option.id)}
                    aria-pressed={selectedLabels.includes(option.id)}
                    class="rounded-md border px-2 py-1 text-[11px] transition-colors {selectedLabels.includes(
                      option.id,
                    )
                      ? 'border-brand/60 bg-brand/15 text-ink'
                      : 'border-line bg-panel text-ink-muted hover:text-ink'}"
                  >
                    {t(option.labelKey)}
                  </button>
                {/each}
              </div>
              {#if lockedLabels.length > 0}
                <span class="text-ink-faint">{t("post.editLabelsLocked")}</span>
              {/if}
            </div>
          {/if}
        {/if}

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
            <LoaderCircle class="animate-spin" />
          {/if}
          {t("common.save")}
        </Button>
      </Dialog.Footer>
    </form>
  </Dialog.Content>
</Dialog.Root>
