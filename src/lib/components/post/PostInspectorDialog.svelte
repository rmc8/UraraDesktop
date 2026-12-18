<script lang="ts">
  import Copy from "@lucide/svelte/icons/copy";
  import Check from "@lucide/svelte/icons/check";
  import { copyToClipboard } from "$lib/domain/clipboard";
  import { formatRelativeTime } from "$lib/domain/time";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import type { TimelinePost } from "$lib/domain/post";
  import { t } from "$lib/state/i18n.svelte";

  let {
    open = $bindable(false),
    post,
  }: {
    open?: boolean;
    post: TimelinePost;
  } = $props();

  let copied = $state(false);
  let copyTimer: ReturnType<typeof setTimeout> | undefined;

  const payload = $derived(JSON.stringify(post, null, 2));
  const created = $derived.by(() => {
    const date = new Date(post.createdAt);
    if (Number.isNaN(date.getTime())) return post.createdAt;
    return `${date.toLocaleString()} (${formatRelativeTime(post.createdAt)})`;
  });
  const embedKind = $derived(post.embed?.kind ?? t("inspector.none"));
  const flags = $derived.by(() => {
    const items: string[] = [];
    if (post.isReply) items.push(t("inspector.flagReply"));
    if (post.isRepost) items.push(t("inspector.flagRepost"));
    if (post.optimistic) items.push(t("inspector.flagOptimistic"));
    if (post.liked) items.push(t("inspector.flagLiked"));
    if (post.reposted) items.push(t("inspector.flagReposted"));
    if (post.bookmarked) items.push(t("inspector.flagBookmarked"));
    return items.length ? items.join(", ") : t("inspector.none");
  });

  async function copyJson() {
    if (!(await copyToClipboard(payload))) return;
    copied = true;
    if (copyTimer) clearTimeout(copyTimer);
    copyTimer = setTimeout(() => (copied = false), 1600);
  }
</script>

{#snippet row(label: string, value: string, mono = false)}
  <div class="flex flex-col gap-0.5 border-b border-line px-3 py-2 last:border-b-0">
    <span class="text-xs text-ink-faint">{label}</span>
    <span
      class={mono
        ? "break-all font-mono text-xs text-ink"
        : "break-words text-sm text-ink"}
    >
      {value}
    </span>
  </div>
{/snippet}

<Dialog.Root bind:open>
  <Dialog.Content class={settingsDialogClass("medium")}>
    <Dialog.Header>
      <Dialog.Title>{t("inspector.title")}</Dialog.Title>
      <Dialog.Description>{t("inspector.description")}</Dialog.Description>
    </Dialog.Header>

    <div class="flex min-h-0 min-w-0 flex-1 flex-col overflow-y-auto pr-1">
      <div class="rounded-lg border border-line">
        {@render row(t("inspector.uri"), post.id, true)}
        {@render row(t("inspector.cid"), post.cid ?? t("inspector.none"), true)}
        {@render row(
          t("inspector.author"),
          `${post.author.name} (@${post.author.handle}) ${post.author.did ?? ""}`,
        )}
        {@render row(t("inspector.createdAt"), created)}
        {@render row(t("inspector.via"), post.via ?? t("inspector.none"))}
        {@render row(t("inspector.langs"), post.langs?.join(", ") || t("inspector.none"))}
        {@render row(t("inspector.labels"), post.labels?.join(", ") || t("inspector.none"))}
        {@render row(t("inspector.facets"), String(post.facets?.length ?? 0))}
        {@render row(t("inspector.embed"), embedKind)}
        {@render row(
          t("inspector.stats"),
          `${post.stats.replies} / ${post.stats.reposts} / ${post.stats.likes}`,
        )}
        {@render row(t("inspector.flags"), flags)}
      </div>

      <details class="mt-3 rounded-lg border border-line">
        <summary class="cursor-pointer px-3 py-2 text-xs font-medium text-ink-muted">
          {t("inspector.json")}
        </summary>
        <pre class="max-h-56 overflow-auto border-t border-line px-3 py-2 font-mono text-xs leading-relaxed text-ink-muted">{payload}</pre>
      </details>
    </div>

    <Dialog.Footer>
      <Button
        variant="outline"
        size="sm"
        onclick={() => void copyJson()}
        class="h-8 gap-1.5 rounded-lg px-3 text-sm font-medium"
      >
        {#if copied}
          <Check data-icon="inline-start" />
          {t("inspector.copied")}
        {:else}
          <Copy data-icon="inline-start" />
          {t("inspector.copyJson")}
        {/if}
      </Button>
      <Button
        variant="default"
        size="sm"
        onclick={() => (open = false)}
        class="h-8 rounded-lg px-3 text-sm font-medium"
      >
        {t("common.close")}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
