<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Textarea } from "$lib/components/ui/textarea";
  import { createReport } from "$lib/api/moderation";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { toAppError } from "$lib/domain/errors";
  import { errorText } from "$lib/state/errorText";
  import { t } from "$lib/state/i18n.svelte";
  import { cn } from "$lib/domain/utils";

  export type ReportSubject =
    | { type: "post"; uri: string; cid: string }
    | { type: "actor"; did: string; handle?: string };

  const reasons = [
    "spam",
    "violation",
    "sexual",
    "rude",
    "misleading",
    "other",
  ] as const;
  type Reason = (typeof reasons)[number];

  let {
    open = $bindable(false),
    subject = null,
  }: { open?: boolean; subject?: ReportSubject | null } = $props();

  let reason = $state<Reason>("spam");
  let details = $state("");
  let pending = $state(false);
  let error = $state("");
  let submitted = $state(false);

  $effect(() => {
    if (!open) return;
    reason = "spam";
    details = "";
    pending = false;
    error = "";
    submitted = false;
  });

  async function submit(): Promise<void> {
    if (!subject || pending) return;
    pending = true;
    error = "";
    try {
      await createReport({
        subjectType: subject.type,
        uri: subject.type === "post" ? subject.uri : undefined,
        cid: subject.type === "post" ? subject.cid : undefined,
        did: subject.type === "actor" ? subject.did : undefined,
        reasonType: reason,
        reason: details.trim() || undefined,
      });
      submitted = true;
    } catch (err) {
      error = errorText("report.error", toAppError(err, "moderation"));
    } finally {
      pending = false;
    }
  }
</script>

<Dialog.Root bind:open>
  <Dialog.Content class={settingsDialogClass("small")}>
    <Dialog.Header>
      <Dialog.Title>{t("report.title")}</Dialog.Title>
    </Dialog.Header>

    {#if submitted}
      <div class="flex min-h-0 flex-1 flex-col gap-4">
        <p class="text-sm leading-relaxed text-ink">
          {t("report.success")}
        </p>
      </div>
      <Dialog.Footer>
        <Button
          size="sm"
          onclick={() => (open = false)}
          class="h-8 rounded-lg px-3 text-sm font-medium"
        >
          {t("common.close")}
        </Button>
      </Dialog.Footer>
    {:else if subject}
      <div class="flex min-h-0 min-w-0 flex-1 flex-col gap-5 overflow-y-auto pr-1">
        <p class="text-xs leading-relaxed text-ink-faint">
          {subject.type === "post"
            ? t("report.subtitlePost")
            : t("report.subtitleActor")}
        </p>

        <section class="flex flex-col gap-2">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("report.reasonLabel")}
          </h2>
          <div
            class="flex flex-col gap-1 rounded-lg border border-line bg-panel-2 p-1"
            role="radiogroup"
            aria-label={t("report.reasonLabel")}
          >
            {#each reasons as option (option)}
              <button
                type="button"
                role="radio"
                aria-checked={reason === option}
                onclick={() => (reason = option)}
                class={cn(
                  "h-8 rounded-md px-3 text-left text-xs transition-colors",
                  reason === option
                    ? "bg-brand-soft font-medium text-brand"
                    : "text-ink-muted hover:bg-canvas hover:text-ink",
                )}
              >
                {t(`report.reason.${option}`)}
              </button>
            {/each}
          </div>
        </section>

        <section class="flex flex-col gap-2">
          <label
            for="report-details"
            class="text-xs font-medium text-ink-muted"
          >
            {t("report.details")}
          </label>
          <Textarea
            id="report-details"
            bind:value={details}
            disabled={pending}
            maxlength={1000}
            rows={4}
            placeholder={t("report.detailsPlaceholder")}
          />
        </section>

        {#if error}
          <p class="text-xs leading-relaxed text-danger">{error}</p>
        {/if}
      </div>

      <Dialog.Footer>
        <Button
          variant="outline"
          size="sm"
          disabled={pending}
          onclick={() => (open = false)}
          class="h-8 rounded-lg px-3 text-sm font-medium"
        >
          {t("common.cancel")}
        </Button>
        <Button
          size="sm"
          disabled={pending}
          onclick={() => void submit()}
          class="h-8 gap-1.5 rounded-lg px-3 text-sm font-medium"
        >
          {#if pending}
            <LoaderCircle class="size-4 animate-spin" />
          {/if}
          {t("report.submit")}
        </Button>
      </Dialog.Footer>
    {/if}
  </Dialog.Content>
</Dialog.Root>
