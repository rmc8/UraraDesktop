<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { Button } from "$lib/components/ui/button";
  import { t } from "$lib/state/i18n.svelte";

  let {
    loading = false,
    message,
    onRetry,
  }: {
    loading?: boolean;
    message: string;
    onRetry?: () => void;
  } = $props();
</script>

<div
  class="flex flex-1 flex-col items-center justify-center gap-3 px-6 py-16 text-center"
>
  {#if loading}
    <LoaderCircle class="animate-spin text-ink-muted" />
  {/if}
  <p class="max-w-sm text-sm leading-relaxed text-ink-muted">{message}</p>
  {#if onRetry}
    <Button
      variant="outline"
      size="sm"
      class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
      onclick={onRetry}
    >
      {t("timeline.retry")}
    </Button>
  {/if}
</div>
