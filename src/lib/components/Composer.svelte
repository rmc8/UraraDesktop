<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { Avatar, AvatarFallback } from "$lib/components/ui/avatar";
  import { Button } from "$lib/components/ui/button";
  import { Card, CardContent } from "$lib/components/ui/card";
  import { Textarea } from "$lib/components/ui/textarea";
  import {
    publishPost,
    type ComposeMode,
  } from "$lib/compose.svelte";
  import { toAppError, type AppError } from "$lib/errors";
  import { t } from "$lib/i18n.svelte";
  import type { TimelinePost } from "$lib/post";

  let {
    framed = true,
    mode = "new",
    target = null,
    onSubmitted,
  }: {
    framed?: boolean;
    mode?: ComposeMode;
    target?: TimelinePost | null;
    onSubmitted?: () => void;
  } = $props();

  const maxLength = 300;
  let draft = $state("");
  let submitting = $state(false);
  let error = $state<AppError | null>(null);

  const length = $derived([...draft].length);
  const canSubmit = $derived(
    !submitting &&
      length <= maxLength &&
      (mode === "quote" || draft.trim().length > 0),
  );
  const contextLabel = $derived.by(() => {
    if (!target) return "";
    if (mode === "reply") {
      return t("compose.replyTo", { name: target.author.name });
    }
    if (mode === "quote") {
      return t("compose.quoteTo", { name: target.author.name });
    }
    return "";
  });

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!canSubmit) return;
    submitting = true;
    error = null;
    try {
      await publishPost(draft, mode, target);
      draft = "";
      onSubmitted?.();
    } catch (submitError) {
      error = toAppError(submitError, "compose");
    } finally {
      submitting = false;
    }
  }
</script>

{#snippet body()}
  <form onsubmit={submit} class="flex min-w-0 flex-1 gap-3">
    <Avatar class="size-9 shrink-0">
      <AvatarFallback class="bg-brand-soft text-xs font-medium text-brand">
        U
      </AvatarFallback>
    </Avatar>
    <div class="min-w-0 flex-1">
      {#if contextLabel}
        <p class="mb-1.5 truncate text-xs text-ink-faint">{contextLabel}</p>
      {/if}
      <Textarea
        bind:value={draft}
        rows={2}
        disabled={submitting}
        placeholder={t("compose.placeholder")}
        aria-label={t("compose.placeholder")}
        class="min-h-0 resize-none border-0 bg-transparent px-0 py-0 text-sm leading-relaxed text-ink placeholder:text-ink-faint focus-visible:border-transparent focus-visible:ring-0 disabled:opacity-60"
      ></Textarea>
      {#if error}
        <p class="mt-1 text-xs leading-relaxed text-danger">
          {t("compose.error", { detail: error.detail ?? "" })}
        </p>
      {/if}
      <div class="mt-2 flex items-center justify-end gap-3">
        <span
          class="font-mono text-xs tabular-nums"
          class:text-danger={length > maxLength}
          class:text-ink-faint={length <= maxLength}
        >
          {length} / {maxLength}
        </span>
        <Button
          type="submit"
          size="sm"
          disabled={!canSubmit}
          class="h-8 gap-1.5 rounded-lg px-4 text-sm font-medium"
        >
          {#if submitting}
            <LoaderCircle class="animate-spin" />
          {/if}
          {t("compose.submit")}
        </Button>
      </div>
    </div>
  </form>
{/snippet}

{#if framed}
  <Card class="gap-0 py-0 ring-line">
    <CardContent class="px-4 py-4">
      {@render body()}
    </CardContent>
  </Card>
{:else}
  {@render body()}
{/if}
