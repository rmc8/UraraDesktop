<script lang="ts">
  import FileText from "@lucide/svelte/icons/file-text";
  import Globe from "@lucide/svelte/icons/globe";
  import Image from "@lucide/svelte/icons/image";
  import { Avatar, AvatarFallback } from "$lib/components/ui/avatar";
  import { Button } from "$lib/components/ui/button";
  import { Card, CardContent } from "$lib/components/ui/card";
  import { Textarea } from "$lib/components/ui/textarea";
  import { t } from "$lib/i18n.svelte";

  let { framed = true }: { framed?: boolean } = $props();
  let draft = $state("");
</script>

{#snippet body()}
  <Avatar class="size-9 shrink-0">
    <AvatarFallback class="bg-brand-soft text-xs font-medium text-brand">
      U
    </AvatarFallback>
  </Avatar>
  <div class="min-w-0 flex-1">
    <Textarea
      bind:value={draft}
      rows={2}
      placeholder={t("compose.placeholder")}
      aria-label={t("compose.placeholder")}
      class="min-h-0 resize-none border-0 bg-transparent px-0 py-0 text-sm leading-relaxed text-ink placeholder:text-ink-faint focus-visible:border-transparent focus-visible:ring-0"
    ></Textarea>
    <div class="mt-2 flex items-center justify-between">
      <div class="flex items-center gap-1">
        <Button
          variant="ghost"
          size="icon-sm"
          class="size-8 rounded-lg text-ink-muted hover:bg-canvas hover:text-ink"
          aria-label={t("compose.addImage")}
        >
          <Image />
        </Button>
        <Button
          variant="ghost"
          size="icon-sm"
          class="size-8 rounded-lg text-ink-muted hover:bg-canvas hover:text-ink"
          aria-label={t("compose.addAlt")}
        >
          <FileText />
        </Button>
        <Button
          variant="ghost"
          size="icon-sm"
          class="size-8 rounded-lg text-ink-muted hover:bg-canvas hover:text-ink"
          aria-label={t("compose.audience")}
        >
          <Globe />
        </Button>
      </div>
      <div class="flex items-center gap-3">
        <span class="font-mono text-xs tabular-nums text-ink-faint">
          {draft.length} / 300
        </span>
        <Button
          type="submit"
          size="sm"
          disabled={draft.trim().length === 0}
          class="h-8 rounded-lg px-4 text-sm font-medium"
        >
          {t("compose.submit")}
        </Button>
      </div>
    </div>
  </div>
{/snippet}

{#if framed}
  <Card class="gap-0 py-0 ring-line">
    <CardContent class="flex gap-3 px-4 py-4">
      {@render body()}
    </CardContent>
  </Card>
{:else}
  <div class="flex gap-3">
    {@render body()}
  </div>
{/if}
