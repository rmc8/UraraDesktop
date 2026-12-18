<script lang="ts">
  import * as Empty from "$lib/components/ui/empty";
  import { Button } from "$lib/components/ui/button";
  import { Spinner } from "$lib/components/ui/spinner";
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

<Empty.Root class="flex-1 px-6 py-16">
  <Empty.Header>
    {#if loading}
      <Empty.Media>
        <Spinner aria-label={t("timeline.loading")} class="text-ink-muted" />
      </Empty.Media>
    {/if}
    <Empty.Description class="max-w-sm text-ink-muted">
      {message}
    </Empty.Description>
  </Empty.Header>
  {#if onRetry}
    <Empty.Content>
      <Button variant="outline" size="sm" onclick={onRetry}>
        {t("timeline.retry")}
      </Button>
    </Empty.Content>
  {/if}
</Empty.Root>
