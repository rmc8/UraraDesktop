<script lang="ts">
  import Check from "@lucide/svelte/icons/check";
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import ChevronUp from "@lucide/svelte/icons/chevron-up";
  import GripVertical from "@lucide/svelte/icons/grip-vertical";
  import Pencil from "@lucide/svelte/icons/pencil";
  import Pin from "@lucide/svelte/icons/pin";
  import PinOff from "@lucide/svelte/icons/pin-off";
  import Plus from "@lucide/svelte/icons/plus";
  import SlidersHorizontal from "@lucide/svelte/icons/sliders-horizontal";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import X from "@lucide/svelte/icons/x";
  import DeckColumnIcon from "./DeckColumnIcon.svelte";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { Textarea } from "$lib/components/ui/textarea";
  import { closeDeckManage, deckManageUi, openColumnSettings, openDeckAddDialog } from "$lib/state/deckUi.svelte";
import {
  createWorkspace,
  deck,
  deleteWorkspace,
  moveColumn,
  removeColumn,
  renameWorkspace,
  switchWorkspace,
} from "$lib/state/deck.svelte";
  import { deckColumnTitle, displayColumnTitle } from "$lib/domain/deckPresentation";
  import {
    manageColumnDrag,
    startManageColumnDrag,
  } from "$lib/state/deckDrag.svelte";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { toAppError } from "$lib/domain/errors";
  import type {
    ListMemberSummary,
    SavedFeedSummary,
    SavedListSummary,
  } from "$lib/domain/savedModel";
  import { t } from "$lib/state/i18n.svelte";
  import {
    loadSavedFeeds,
    saveSavedFeedOrder,
    savedFeeds,
  } from "$lib/state/savedFeeds.svelte";
  import {
    addListMember,
    createSavedList,
    deleteSavedList,
    fetchListMembers,
    loadSavedLists,
    removeListMember,
    savedLists,
    updateSavedList,
  } from "$lib/state/savedLists.svelte";

  $effect(() => {
    if (deckManageUi.open) {
      void loadSavedFeeds();
      void loadSavedLists();
    }
  });

  function openColumnFromManage(columnId: string) {
    closeDeckManage();
    openColumnSettings(columnId);
  }

  function addColumnFromManage() {
    closeDeckManage();
    openDeckAddDialog();
  }

  let newDeckName = $state("");

  function submitWorkspace(event: SubmitEvent) {
    event.preventDefault();
    if (!newDeckName.trim()) return;
    createWorkspace(newDeckName);
    newDeckName = "";
  }

  let editingListUri = $state<string | null>(null);
  let listName = $state("");
  let listDescription = $state("");
  let listSaving = $state(false);
  let listActionError = $state("");
  let members = $state<ListMemberSummary[]>([]);
  let membersLoading = $state(false);
  let newMember = $state("");
  let memberBusy = $state(false);

  function moveFeed(index: number, direction: -1 | 1) {
    if (savedFeeds.saving) return;
    const target = index + direction;
    if (target < 0 || target >= savedFeeds.items.length) return;
    const items = [...savedFeeds.items];
    const [feed] = items.splice(index, 1);
    if (!feed) return;
    items.splice(target, 0, feed);
    void saveSavedFeedOrder(items);
  }

  function toggleFeedPinned(feed: SavedFeedSummary) {
    if (savedFeeds.saving) return;
    const items = savedFeeds.items.map((item) =>
      item.id === feed.id ? { ...item, pinned: !item.pinned } : item,
    );
    void saveSavedFeedOrder(items);
  }

  function resetListEditor() {
    editingListUri = null;
    listName = "";
    listDescription = "";
    listActionError = "";
    members = [];
    newMember = "";
    membersLoading = false;
  }

  function startCreateList() {
    resetListEditor();
    editingListUri = "";
  }

  async function startEditList(list: SavedListSummary) {
    resetListEditor();
    editingListUri = list.uri;
    listName = list.name;
    listDescription = list.description ?? "";
    membersLoading = true;
    try {
      const page = await fetchListMembers(list.uri);
      if (editingListUri !== list.uri) return;
      members = page.members;
    } catch (error) {
      listActionError = toAppError(error, "lists").detail ?? "";
    } finally {
      if (editingListUri === list.uri) membersLoading = false;
    }
  }

  async function submitList(event: SubmitEvent) {
    event.preventDefault();
    if (editingListUri === null || listSaving || !listName.trim()) return;
    listSaving = true;
    listActionError = "";
    const ok =
      editingListUri === ""
        ? await createSavedList(listName, listDescription)
        : await updateSavedList(editingListUri, listName, listDescription);
    listSaving = false;
    if (!ok) {
      listActionError = savedLists.error?.detail ?? "";
      return;
    }
    resetListEditor();
  }

  async function removeList(uri: string) {
    if (listSaving || savedLists.saving) return;
    listSaving = true;
    listActionError = "";
    const ok = await deleteSavedList(uri);
    listSaving = false;
    if (!ok) {
      listActionError = savedLists.error?.detail ?? "";
      return;
    }
    if (editingListUri === uri) resetListEditor();
  }

  async function submitMember(event: SubmitEvent) {
    event.preventDefault();
    if (!editingListUri || memberBusy || !newMember.trim()) return;
    memberBusy = true;
    listActionError = "";
    const ok = await addListMember(editingListUri, newMember.trim());
    if (!ok) {
      listActionError = savedLists.error?.detail ?? "";
      memberBusy = false;
      return;
    }
    newMember = "";
    try {
      const page = await fetchListMembers(editingListUri);
      members = page.members;
    } catch (error) {
      listActionError = toAppError(error, "lists").detail ?? "";
    }
    memberBusy = false;
  }

  async function removeMember(itemUri: string) {
    if (memberBusy) return;
    memberBusy = true;
    listActionError = "";
    const ok = await removeListMember(itemUri);
    memberBusy = false;
    if (!ok) {
      listActionError = savedLists.error?.detail ?? "";
      return;
    }
    members = members.filter((member) => member.uri !== itemUri);
  }
</script>

<Dialog.Root
  open={deckManageUi.open}
  onOpenChange={(open) => {
    if (!open) closeDeckManage();
  }}
>
  <Dialog.Content class={settingsDialogClass("large")}>
    <Dialog.Header>
      <Dialog.Title>{t("deck.manageTitle")}</Dialog.Title>
      <Dialog.Description>{t("deck.manageDescription")}</Dialog.Description>
    </Dialog.Header>

    <div class="min-h-0 flex-1 overflow-y-auto" data-manage-columns>
      <section class="mb-5 flex flex-col gap-2">
        <h3 class="text-xs font-medium text-ink-muted">
          {t("deck.workspacesTitle")}
        </h3>
        <div class="flex flex-col gap-1">
          {#each deck.workspaces as workspace (workspace.id)}
            <div
              class="flex h-10 items-center gap-1 rounded-lg border border-line pl-1.5 pr-1"
            >
              <Button
                variant="ghost"
                size="icon-sm"
                aria-pressed={workspace.id === deck.activeWorkspaceId}
                aria-label={t("deck.switchWorkspace")}
                title={t("deck.switchWorkspace")}
                onclick={() => switchWorkspace(workspace.id)}
                class={workspace.id === deck.activeWorkspaceId
                  ? "size-7 rounded-md text-brand hover:bg-panel-2"
                  : "size-7 rounded-md text-ink-faint hover:bg-panel-2 hover:text-ink"}
              >
                <Check />
              </Button>
              <Input
                value={workspace.name}
                maxlength={60}
                placeholder={t("deck.defaultName")}
                aria-label={t("deck.deckName")}
                onchange={(event) =>
                  renameWorkspace(workspace.id, event.currentTarget.value)}
                class="h-8 min-w-0 flex-1 rounded-md text-sm"
              />
              <Button
                variant="ghost"
                size="icon-sm"
                disabled={deck.workspaces.length <= 1}
                aria-label={t("deck.removeWorkspace")}
                title={t("deck.removeWorkspace")}
                onclick={() => deleteWorkspace(workspace.id)}
                class="size-7 rounded-md text-ink-faint hover:bg-panel-2 hover:text-danger"
              >
                <Trash2 />
              </Button>
            </div>
          {/each}
        </div>
        <form onsubmit={submitWorkspace} class="flex items-center gap-2">
          <Input
            bind:value={newDeckName}
            maxlength={60}
            placeholder={t("deck.newWorkspacePlaceholder")}
            aria-label={t("deck.newWorkspacePlaceholder")}
            class="h-8 min-w-0 flex-1 rounded-md text-sm"
          />
          <Button
            type="submit"
            variant="outline"
            size="sm"
            disabled={!newDeckName.trim()}
            class="h-8 shrink-0 rounded-lg px-3 text-xs"
          >
            <Plus data-icon="inline-start" />
            {t("deck.createWorkspace")}
          </Button>
        </form>
      </section>

      <div class="relative flex flex-col gap-1" data-manage-column-list>
        {#each deck.columns as column, index (column.id)}
          <div
            data-manage-column-id={column.id}
            class="flex h-11 items-center gap-1 rounded-lg border border-line pl-1.5 pr-1"
          >
            <button
              type="button"
              aria-label={`${t("deck.dragColumn")}: ${deckColumnTitle(column)}`}
              title={t("deck.dragColumn")}
              class="grid size-7 shrink-0 cursor-grab touch-none place-items-center rounded-md text-ink-faint transition-colors hover:bg-panel-2 hover:text-ink active:cursor-grabbing"
              onpointerdown={(event) =>
                startManageColumnDrag(event, column.id)}
            >
              <GripVertical />
            </button>
            <span class="grid size-7 shrink-0 place-items-center text-ink-muted">
              <DeckColumnIcon kind={column.kind} />
            </span>
            <span class="min-w-0 flex-1 truncate text-sm text-ink">
              {deckColumnTitle(column)}
            </span>
            <Button
              variant="ghost"
              size="icon-sm"
              disabled={index === 0}
              aria-label={t("deck.moveUp")}
              title={t("deck.moveUp")}
              onclick={() => moveColumn(column.id, -1)}
              class="size-7 rounded-md text-ink-faint hover:bg-panel-2 hover:text-ink"
            >
              <ChevronUp />
            </Button>
            <Button
              variant="ghost"
              size="icon-sm"
              disabled={index === deck.columns.length - 1}
              aria-label={t("deck.moveDown")}
              title={t("deck.moveDown")}
              onclick={() => moveColumn(column.id, 1)}
              class="size-7 rounded-md text-ink-faint hover:bg-panel-2 hover:text-ink"
            >
              <ChevronDown />
            </Button>
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={t("deck.settingsTitle")}
              title={t("deck.settingsTitle")}
              onclick={() => openColumnFromManage(column.id)}
              class="size-7 rounded-md text-ink-faint hover:bg-panel-2 hover:text-ink"
            >
              <SlidersHorizontal />
            </Button>
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={t("deck.remove")}
              title={t("deck.remove")}
              onclick={() => removeColumn(column.id)}
              class="size-7 rounded-md text-ink-faint hover:bg-panel-2 hover:text-danger"
            >
              <Trash2 />
            </Button>
          </div>
        {/each}
        {#if manageColumnDrag.dropY !== null}
          <div
            class="pointer-events-none absolute left-1 right-1 z-10 h-0.5 -translate-y-1/2 rounded-full bg-brand"
            style={`top:${manageColumnDrag.dropY}px`}
            aria-hidden="true"
          ></div>
        {/if}
      </div>

      <section class="mt-5 flex flex-col gap-2">
        <h3 class="text-xs font-medium text-ink-muted">
          {t("deck.customFeeds")}
        </h3>
        {#if savedFeeds.error && savedFeeds.items.length > 0}
          <p class="px-1 text-xs leading-relaxed text-danger">
            {t("deck.feedsError")}
            {#if savedFeeds.error.detail}
              <span>: {savedFeeds.error.detail}</span>
            {/if}
          </p>
        {/if}
        {#if savedFeeds.loading && !savedFeeds.loaded}
          <p class="px-1 py-2 text-xs text-ink-faint">
            {t("deck.loadingFeeds")}
          </p>
        {:else if savedFeeds.error && savedFeeds.items.length === 0}
          <p class="px-1 py-2 text-xs text-danger">{t("deck.feedsError")}</p>
        {:else if savedFeeds.items.length === 0}
          <p class="px-1 py-2 text-xs text-ink-faint">
            {t("deck.noSavedFeeds")}
          </p>
        {:else}
          <div class="flex flex-col gap-1">
            {#each savedFeeds.items as feed, index (feed.id)}
              <div
                class="flex h-10 items-center gap-1 rounded-lg border border-line pl-2.5 pr-1"
              >
                <span class="min-w-0 flex-1 truncate text-sm text-ink">
                  {displayColumnTitle(feed.title) || t("deck.customFeed")}
                </span>
                <Button
                  variant="ghost"
                  size="icon-sm"
                  disabled={savedFeeds.saving || index === 0}
                  aria-label={t("deck.moveUp")}
                  title={t("deck.moveUp")}
                  onclick={() => moveFeed(index, -1)}
                  class="size-7 rounded-md text-ink-faint hover:bg-panel-2 hover:text-ink"
                >
                  <ChevronUp />
                </Button>
                <Button
                  variant="ghost"
                  size="icon-sm"
                  disabled={savedFeeds.saving ||
                    index === savedFeeds.items.length - 1}
                  aria-label={t("deck.moveDown")}
                  title={t("deck.moveDown")}
                  onclick={() => moveFeed(index, 1)}
                  class="size-7 rounded-md text-ink-faint hover:bg-panel-2 hover:text-ink"
                >
                  <ChevronDown />
                </Button>
                <Button
                  variant="ghost"
                  size="icon-sm"
                  disabled={savedFeeds.saving}
                  aria-pressed={feed.pinned}
                  aria-label={feed.pinned
                    ? t("deck.unpinFeed")
                    : t("deck.pinFeed")}
                  title={feed.pinned
                    ? t("deck.unpinFeed")
                    : t("deck.pinFeed")}
                  onclick={() => toggleFeedPinned(feed)}
                  class={feed.pinned
                    ? "size-7 rounded-md text-brand hover:bg-panel-2"
                    : "size-7 rounded-md text-ink-faint hover:bg-panel-2 hover:text-ink"}
                >
                  {#if feed.pinned}
                    <Pin fill="currentColor" />
                  {:else}
                    <PinOff />
                  {/if}
                </Button>
              </div>
            {/each}
          </div>
        {/if}
      </section>

      <section class="mt-5 flex flex-col gap-2">
        <div class="flex items-center justify-between gap-2">
          <h3 class="text-xs font-medium text-ink-muted">{t("nav.lists")}</h3>
          <Button
            variant="ghost"
            size="sm"
            disabled={savedLists.saving}
            onclick={startCreateList}
            class="h-7 gap-1.5 rounded-lg px-2 text-xs text-ink-muted hover:text-ink"
          >
            <Plus data-icon="inline-start" />
            {t("lists.newList")}
          </Button>
        </div>
        {#if savedLists.loading && !savedLists.loaded}
          <p class="px-1 py-2 text-xs text-ink-faint">
            {t("deck.loadingLists")}
          </p>
        {:else if savedLists.error && savedLists.items.length === 0}
          <p class="px-1 py-2 text-xs text-danger">{t("deck.listsError")}</p>
        {:else if savedLists.items.length === 0 && editingListUri === null}
          <p class="px-1 py-2 text-xs text-ink-faint">{t("deck.noLists")}</p>
        {:else}
          <div class="flex flex-col gap-1">
            {#each savedLists.items as list (list.uri)}
              <div
                class="flex h-10 items-center gap-1 rounded-lg border border-line pl-2.5 pr-1"
              >
                <span class="min-w-0 flex-1 truncate text-sm text-ink">
                  {list.name}
                </span>
                <Button
                  variant="ghost"
                  size="icon-sm"
                  disabled={savedLists.saving}
                  aria-label={t("lists.editList")}
                  title={t("lists.editList")}
                  onclick={() => void startEditList(list)}
                  class="size-7 rounded-md text-ink-faint hover:bg-panel-2 hover:text-ink"
                >
                  <Pencil />
                </Button>
                <Button
                  variant="ghost"
                  size="icon-sm"
                  disabled={listSaving || savedLists.saving}
                  aria-label={t("lists.deleteList")}
                  title={t("lists.deleteList")}
                  onclick={() => void removeList(list.uri)}
                  class="size-7 rounded-md text-ink-faint hover:bg-panel-2 hover:text-danger"
                >
                  <Trash2 />
                </Button>
              </div>
            {/each}
          </div>
        {/if}

        {#if editingListUri !== null}
          <div
            class="mt-1 flex flex-col gap-3 rounded-lg border border-line bg-panel-2/40 p-3"
          >
            <form onsubmit={submitList} class="flex flex-col gap-2">
              <h4 class="text-xs font-medium text-ink-muted">
                {editingListUri === ""
                  ? t("lists.newList")
                  : t("lists.editList")}
              </h4>
              <label class="flex flex-col gap-1">
                <span class="text-xs text-ink-faint">{t("lists.name")}</span>
                <Input
                  bind:value={listName}
                  maxlength={500}
                  disabled={listSaving}
                  class="h-8 rounded-md text-sm"
                />
              </label>
              <label class="flex flex-col gap-1">
                <span class="text-xs text-ink-faint">
                  {t("lists.description")}
                </span>
                <Textarea
                  bind:value={listDescription}
                  rows={2}
                  maxlength={3000}
                  disabled={listSaving}
                  class="min-h-14 rounded-md text-sm"
                />
              </label>
              <div class="flex items-center justify-end gap-2">
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  disabled={listSaving}
                  onclick={resetListEditor}
                  class="h-8 rounded-lg px-3 text-xs"
                >
                  {t("common.cancel")}
                </Button>
                <Button
                  type="submit"
                  size="sm"
                  disabled={listSaving || !listName.trim()}
                  class="h-8 rounded-lg px-3 text-xs font-medium"
                >
                  {t("common.save")}
                </Button>
              </div>
            </form>

            {#if editingListUri !== ""}
              <div class="flex flex-col gap-2 border-t border-line pt-2">
                <h4 class="text-xs font-medium text-ink-muted">
                  {t("lists.members")}
                </h4>
                {#if membersLoading}
                  <p class="text-xs text-ink-faint">
                    {t("lists.loadingMembers")}
                  </p>
                {:else if members.length === 0}
                  <p class="text-xs text-ink-faint">{t("lists.noMembers")}</p>
                {:else}
                  <div class="flex flex-col gap-1">
                    {#each members as member (member.uri)}
                      <div
                        class="flex items-center gap-2 rounded-md border border-line px-2 py-1.5"
                      >
                        <span class="min-w-0 flex-1 truncate text-xs text-ink">
                          {member.displayName?.trim() || member.handle}
                        </span>
                        <span class="min-w-0 shrink truncate text-xs text-ink-faint">
                          @{member.handle}
                        </span>
                        <Button
                          variant="ghost"
                          size="icon-sm"
                          disabled={memberBusy}
                          aria-label={t("lists.removeMember")}
                          title={t("lists.removeMember")}
                          onclick={() => void removeMember(member.uri)}
                          class="size-6 rounded-md text-ink-faint hover:bg-panel-2 hover:text-danger"
                        >
                          <X />
                        </Button>
                      </div>
                    {/each}
                  </div>
                {/if}
                <form onsubmit={submitMember} class="flex items-center gap-2">
                  <Input
                    bind:value={newMember}
                    placeholder={t("lists.memberPlaceholder")}
                    aria-label={t("lists.memberPlaceholder")}
                    disabled={memberBusy}
                    class="h-8 min-w-0 flex-1 rounded-md text-sm"
                  />
                  <Button
                    type="submit"
                    variant="outline"
                    size="sm"
                    disabled={memberBusy || !newMember.trim()}
                    class="h-8 shrink-0 rounded-lg px-3 text-xs"
                  >
                    {t("lists.addMember")}
                  </Button>
                </form>
              </div>
            {/if}

            {#if listActionError}
              <p class="text-xs leading-relaxed text-danger">
                {t("lists.actionError", { detail: listActionError })}
              </p>
            {/if}
          </div>
        {/if}
      </section>
    </div>

    <Dialog.Footer>
      <Button
        variant="outline"
        size="sm"
        onclick={addColumnFromManage}
        class="h-8 gap-1.5 rounded-lg px-3 text-sm font-medium"
      >
        <Plus data-icon="inline-start" />
        {t("deck.addColumn")}
      </Button>
      <Button
        variant="default"
        size="sm"
        onclick={closeDeckManage}
        class="h-8 rounded-lg px-3 text-sm font-medium"
      >
        {t("common.close")}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
