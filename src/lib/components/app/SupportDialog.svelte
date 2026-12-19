<script lang="ts">
  import ExternalLink from "@lucide/svelte/icons/external-link";
  import Heart from "@lucide/svelte/icons/heart";
  import { openUrl } from "$lib/api/opener";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import {
    REPOSITORY_LINK,
    SUPPORT_LINKS,
    type ExternalLink as ExternalLinkModel,
  } from "$lib/domain/supportLinks";
  import { cn } from "$lib/domain/utils";
  import { t } from "$lib/state/i18n.svelte";
  import { supportUi } from "$lib/state/support.svelte";
  import { isTauriRuntime } from "$lib/state/auth.svelte";

  async function openSupport(uri: string) {
    if (isTauriRuntime()) {
      try {
        await openUrl(uri);
        return;
      } catch {
        // Fall through to window.open for preview/web contexts.
      }
    }
    window.open(uri, "_blank", "noopener,noreferrer");
  }
</script>

{#snippet linkRow(link: ExternalLinkModel)}
  <a
    href={link.url}
    onclick={(event) => {
      event.preventDefault();
      void openSupport(link.url);
    }}
    class="flex items-center gap-3 rounded-lg border border-line px-3 py-2.5 transition-colors hover:bg-panel-2"
  >
    <span
      class="grid size-10 shrink-0 place-items-center rounded-lg border border-line bg-panel-2"
    >
      <img
        src={link.icon}
        alt=""
        class={cn("size-6 object-contain", link.mono && "dark:invert")}
      />
    </span>
    <span class="min-w-0 flex-1">
      <span class="block text-sm font-medium text-ink">
        {t(link.labelKey)}
      </span>
      <span class="block truncate text-xs text-ink-faint">
        {link.handle}
      </span>
    </span>
    <ExternalLink class="shrink-0 text-ink-faint" />
  </a>
{/snippet}

<Dialog.Root bind:open={supportUi.open}>
  <Dialog.Content class={settingsDialogClass("small")}>
    <Dialog.Header>
      <Dialog.Title>{t("support.title")}</Dialog.Title>
      <Dialog.Description>{t("support.description")}</Dialog.Description>
    </Dialog.Header>

    <div class="flex min-h-0 min-w-0 flex-1 flex-col gap-2 overflow-y-auto pr-1">
      {#each SUPPORT_LINKS as link (link.id)}
        {@render linkRow(link)}
      {/each}
      <div class="my-0.5 border-t border-line"></div>
      {@render linkRow(REPOSITORY_LINK)}
      <p class="text-xs leading-relaxed text-ink-faint">
        {t("support.note")}
      </p>
    </div>

    <Dialog.Footer>
      <Button
        variant="outline"
        size="sm"
        onclick={() => (supportUi.open = false)}
        class="h-8 gap-1.5 rounded-lg px-3 text-sm font-medium"
      >
        <Heart data-icon="inline-start" />
        {t("common.close")}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
