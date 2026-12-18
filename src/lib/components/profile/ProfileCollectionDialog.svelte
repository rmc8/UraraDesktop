<script lang="ts">
  import { untrack } from "svelte";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { getActorStarterPacks } from "$lib/api/discovery";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { toAppError } from "$lib/domain/errors";
  import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import {
    addListMember,
    loadSavedLists,
    savedLists,
  } from "$lib/state/savedLists.svelte";

  interface CollectionEntry {
    key: string;
    uri: string;
    name: string;
    description: string;
  }

  let {
    open = $bindable(false),
    mode,
    actor,
  }: {
    open?: boolean;
    mode: "list" | "starterPack";
    actor: { did: string; handle: string } | null;
  } = $props();

  let packs = $state<CollectionEntry[]>([]);
  let loading = $state(false);
  let pendingKey = $state<string | null>(null);
  let addedKeys = $state<string[]>([]);
  let error = $state("");

  const entries = $derived<CollectionEntry[]>(
    mode === "list"
      ? savedLists.items.map((item) => ({
          key: item.uri,
          uri: item.uri,
          name: item.name,
          description: item.description ?? "",
        }))
      : packs,
  );
  const title = $derived(
    mode === "list"
      ? t("profile.addToList")
      : t("profile.addToStarterPack"),
  );
  const emptyMessage = $derived(
    mode === "list" ? t("profile.listEmpty") : t("profile.starterPackEmpty"),
  );

  async function loadEntries(): Promise<void> {
    error = "";
    addedKeys = [];
    if (mode === "list") {
      await loadSavedLists();
      return;
    }
    if (!isTauriRuntime() || auth.status !== "ready" || !auth.account) {
      packs = [];
      return;
    }
    loading = true;
    try {
      const items = await getActorStarterPacks(auth.account.did);
      packs = items
        .filter((item) => Boolean(item.listUri))
        .map((item) => ({
          key: item.uri,
          uri: item.listUri ?? "",
          name: item.name,
          description: item.description ?? "",
        }));
    } catch (loadError) {
      error = t("profile.collectionError", {
        detail: toAppError(loadError, "lists").detail ?? "",
      });
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    if (!open) return;
    untrack(() => void loadEntries());
  });

  async function add(entry: CollectionEntry): Promise<void> {
    if (!actor || pendingKey || !entry.uri) return;
    pendingKey = entry.key;
    error = "";
    try {
      const ok = await addListMember(entry.uri, actor.did);
      if (ok) {
        addedKeys = [...addedKeys, entry.key];
      } else if (savedLists.error) {
        error = t("profile.collectionError", {
          detail: savedLists.error.detail ?? "",
        });
      }
    } catch (addError) {
      error = t("profile.collectionError", {
        detail: toAppError(addError, "lists").detail ?? "",
      });
    } finally {
      pendingKey = null;
    }
  }
</script>

<Dialog.Root bind:open>
  <Dialog.Content class={settingsDialogClass("small")}>
    <Dialog.Header>
      <Dialog.Title>{title}</Dialog.Title>
    </Dialog.Header>

    <div class="flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto">
      {#if loading || (mode === "list" && savedLists.loading)}
        <div class="flex items-center gap-2 py-6 text-xs text-ink-faint">
          <LoaderCircle class="size-4 animate-spin" />
          {t("timeline.loading")}
        </div>
      {:else if entries.length === 0}
        <p class="py-6 text-center text-sm text-ink-faint">{emptyMessage}</p>
      {:else}
        {#each entries as entry (entry.key)}
          {@const added = addedKeys.includes(entry.key)}
          <button
            type="button"
            disabled={added || pendingKey !== null}
            onclick={() => void add(entry)}
            class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2 text-left transition-colors hover:bg-panel-2 disabled:opacity-70"
          >
            <span class="min-w-0 flex-1">
              <span class="block truncate text-sm text-ink">{entry.name}</span>
              {#if entry.description}
                <span class="block truncate text-xs text-ink-faint">
                  {entry.description}
                </span>
              {/if}
            </span>
            <span class="shrink-0 text-xs text-ink-faint">
              {#if pendingKey === entry.key}
                <LoaderCircle class="size-4 animate-spin" />
              {:else if added}
                {t("profile.collectionAdded")}
              {:else}
                {t("lists.addMember")}
              {/if}
            </span>
          </button>
        {/each}
      {/if}
      {#if error}
        <p class="text-xs leading-relaxed text-danger">{error}</p>
      {/if}
    </div>

    <Dialog.Footer>
      <Button
        variant="outline"
        size="sm"
        onclick={() => (open = false)}
        class="h-8 rounded-lg px-3 text-sm font-medium"
      >
        {t("common.close")}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
