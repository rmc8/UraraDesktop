<script lang="ts">
  import { Spinner } from "$lib/components/ui/spinner";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import { Avatar, AvatarFallback, AvatarImage } from "$lib/components/ui/avatar";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { toAppError } from "$lib/domain/errors";
  import { restoreHiddenPost, settingsState } from "$lib/state/settings.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import {
    addModerationListMember,
    blockModerationList,
    createModerationList,
    deleteModerationList,
    fetchModerationListMembers,
    loadModerationLists,
    moderationUi,
    muteModerationList,
    removeModerationListMember,
    renameModerationList,
    subscribeLabeler,
    unblockActor,
    unblockModerationList,
    unmuteActor,
    unmuteModerationList,
    unsubscribeLabeler,
  } from "$lib/state/moderation.svelte";
  import type {
    BlockedActor,
    ModerationActor,
    ModerationListSummary,
  } from "$lib/domain/moderationModel";
  import type { ListMemberSummary } from "$lib/domain/savedModel";

  let pendingKey = $state<string | null>(null);
  let actionError = $state("");
  let labelerDraft = $state("");
  let listNameDraft = $state("");
  let listDescriptionDraft = $state("");
  let activeListUri = $state<string | null>(null);
  let listMembers = $state<ListMemberSummary[]>([]);
  let listMembersCursor = $state<string | null>(null);
  let listMembersLoading = $state(false);
  let memberDraft = $state("");
  let editListName = $state("");
  let editListDescription = $state("");

  function moderationError(error: unknown): string {
    return t("moderation.actionError", {
      detail: toAppError(error, "moderation").detail ?? "",
    });
  }

  async function createList(event: SubmitEvent) {
    event.preventDefault();
    if (pendingKey || !listNameDraft.trim()) return;
    pendingKey = "modlist:create";
    actionError = "";
    try {
      await createModerationList(listNameDraft, listDescriptionDraft);
      listNameDraft = "";
      listDescriptionDraft = "";
    } catch (error) {
      actionError = moderationError(error);
    } finally {
      pendingKey = null;
    }
  }

  async function runListAction(key: string, action: () => Promise<void>) {
    if (pendingKey) return;
    pendingKey = key;
    actionError = "";
    try {
      await action();
    } catch (error) {
      actionError = moderationError(error);
    } finally {
      pendingKey = null;
    }
  }

  async function restoreHidden(uri: string) {
    await runListAction(`unhide:${uri}`, () => restoreHiddenPost(uri));
  }

  async function loadListMembers(uri: string, more = false) {
    if (listMembersLoading) return;
    listMembersLoading = true;
    actionError = "";
    try {
      const page = await fetchModerationListMembers(
        uri,
        more ? listMembersCursor : null,
      );
      if (activeListUri !== uri) return;
      if (more) {
        const existing = new Set(listMembers.map((item) => item.uri));
        listMembers = [
          ...listMembers,
          ...page.members.filter((item) => !existing.has(item.uri)),
        ];
      } else {
        listMembers = page.members;
      }
      listMembersCursor = page.cursor ?? null;
    } catch (error) {
      actionError = moderationError(error);
    } finally {
      listMembersLoading = false;
    }
  }

  function toggleManageList(list: ModerationListSummary) {
    if (activeListUri === list.uri) {
      activeListUri = null;
      listMembers = [];
      listMembersCursor = null;
      return;
    }
    activeListUri = list.uri;
    listMembers = [];
    listMembersCursor = null;
    memberDraft = "";
    editListName = list.name;
    editListDescription = list.description ?? "";
    void loadListMembers(list.uri);
  }

  async function addMember(event: SubmitEvent) {
    event.preventDefault();
    const uri = activeListUri;
    if (!uri || pendingKey || !memberDraft.trim()) return;
    pendingKey = "modlist:member";
    actionError = "";
    try {
      await addModerationListMember(uri, memberDraft);
      memberDraft = "";
      await loadListMembers(uri);
    } catch (error) {
      actionError = moderationError(error);
    } finally {
      pendingKey = null;
    }
  }

  async function removeMember(member: ListMemberSummary) {
    const uri = activeListUri;
    if (!uri || pendingKey) return;
    await runListAction(`modlist:member:${member.uri}`, async () => {
      await removeModerationListMember(member.uri);
      listMembers = listMembers.filter((item) => item.uri !== member.uri);
    });
  }

  async function saveListMetadata(event: SubmitEvent) {
    event.preventDefault();
    const uri = activeListUri;
    if (!uri || pendingKey || !editListName.trim()) return;
    await runListAction("modlist:rename", async () => {
      await renameModerationList(uri, editListName, editListDescription);
    });
  }

  async function deleteList(list: ModerationListSummary) {
    await runListAction(`modlist:delete:${list.uri}`, async () => {
      await deleteModerationList(list.uri);
      if (activeListUri === list.uri) {
        activeListUri = null;
        listMembers = [];
        listMembersCursor = null;
      }
    });
  }

  async function subscribe() {
    const value = labelerDraft.trim();
    if (!value || pendingKey) return;
    pendingKey = "labeler:add";
    actionError = "";
    try {
      await subscribeLabeler(value);
      labelerDraft = "";
    } catch (error) {
      actionError = t("moderation.actionError", {
        detail: toAppError(error, "moderation").detail ?? "",
      });
    } finally {
      pendingKey = null;
    }
  }

  async function unsubscribe(did: string) {
    if (pendingKey) return;
    pendingKey = `labeler:${did}`;
    actionError = "";
    try {
      await unsubscribeLabeler(did);
    } catch (error) {
      actionError = t("moderation.actionError", {
        detail: toAppError(error, "moderation").detail ?? "",
      });
    } finally {
      pendingKey = null;
    }
  }

  function label(actor: ModerationActor): string {
    return actor.displayName?.trim() || actor.handle;
  }

  function initial(actor: ModerationActor): string {
    return [...label(actor)][0]?.toUpperCase() || "U";
  }

  async function unmute(actor: ModerationActor) {
    if (pendingKey) return;
    pendingKey = `mute:${actor.did}`;
    actionError = "";
    try {
      await unmuteActor(actor.did);
      moderationUi.mutes = moderationUi.mutes.filter(
        (item) => item.did !== actor.did,
      );
    } catch (error) {
      actionError = t("moderation.actionError", {
        detail: toAppError(error, "moderation").detail ?? "",
      });
    } finally {
      pendingKey = null;
    }
  }

  async function unblock(block: BlockedActor) {
    if (pendingKey) return;
    pendingKey = `block:${block.blockUri}`;
    actionError = "";
    try {
      await unblockActor(block.blockUri);
      moderationUi.blocks = moderationUi.blocks.filter(
        (item) => item.blockUri !== block.blockUri,
      );
    } catch (error) {
      actionError = t("moderation.actionError", {
        detail: toAppError(error, "moderation").detail ?? "",
      });
    } finally {
      pendingKey = null;
    }
  }
</script>

<div class="flex min-w-0 flex-col gap-5">
  {#if moderationUi.loading}
    <div class="flex items-center gap-2 py-8 text-xs text-ink-faint">
      <Spinner class="size-4 animate-spin" />
      {t("moderation.loading")}
    </div>
  {:else if moderationUi.error}
    <div class="flex flex-col items-start gap-2">
      <p class="text-xs leading-relaxed text-danger">
        {t("moderation.loadError", {
          detail: moderationUi.error.detail ?? "",
        })}
      </p>
      <Button
        variant="outline"
        size="sm"
        onclick={() => void loadModerationLists()}
        class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
      >
        {t("common.refresh")}
      </Button>
    </div>
  {:else}
    {#if actionError}
      <p class="text-xs leading-relaxed text-danger">{actionError}</p>
    {/if}

    <section class="flex flex-col gap-2">
      <h2 class="text-xs font-medium text-ink-muted">
        {t("moderation.labelersTitle")}
        <span class="ml-1 font-mono tabular-nums text-ink-faint">
          {moderationUi.labelers.length}
        </span>
      </h2>
      <p class="text-xs leading-relaxed text-ink-faint">
        {t("moderation.labelersDescription")}
      </p>
      <form
        onsubmit={(event) => {
          event.preventDefault();
          void subscribe();
        }}
        class="flex items-center gap-2"
      >
        <Input
          bind:value={labelerDraft}
          placeholder={t("moderation.labelerPlaceholder")}
          aria-label={t("moderation.labelerPlaceholder")}
          class="h-9 rounded-lg border-line bg-panel-2 text-sm text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
        />
        <Button
          type="submit"
          size="sm"
          disabled={pendingKey !== null || !labelerDraft.trim()}
          class="h-9 shrink-0 rounded-lg px-3 text-sm"
        >
          {t("moderation.subscribe")}
        </Button>
      </form>
      {#if moderationUi.labelers.length === 0}
        <p class="text-xs text-ink-faint">{t("moderation.labelerEmpty")}</p>
      {:else}
        <div class="flex flex-col gap-1">
          {#each moderationUi.labelers as labeler (labeler.did)}
            <div
              class="flex items-center gap-3 rounded-lg border border-line px-3 py-2"
            >
              <Avatar class="size-8">
                {#if labeler.avatar}
                  <AvatarImage src={labeler.avatar} alt="" />
                {/if}
                <AvatarFallback
                  class="bg-brand-soft text-xs font-medium text-brand"
                >
                  {initial(labeler)}
                </AvatarFallback>
              </Avatar>
              <div class="min-w-0 flex-1 leading-tight">
                <div class="truncate text-sm font-medium">
                  {label(labeler)}
                </div>
                <div class="truncate text-xs text-ink-faint">
                  @{labeler.handle}
                </div>
              </div>
              <Button
                variant="outline"
                size="sm"
                disabled={pendingKey !== null}
                onclick={() => void unsubscribe(labeler.did)}
                class="h-8 shrink-0 rounded-md border-line px-3 text-xs text-ink hover:bg-panel-2"
              >
                {t("moderation.unsubscribe")}
              </Button>
            </div>
          {/each}
        </div>
      {/if}
    </section>

    <section class="flex flex-col gap-2">
      <h2 class="text-xs font-medium text-ink-muted">
        {t("moderation.muted")}
        <span class="ml-1 font-mono tabular-nums text-ink-faint">
          {moderationUi.mutes.length}
        </span>
      </h2>
      {#if moderationUi.mutes.length === 0}
        <p class="text-xs text-ink-faint">{t("moderation.emptyMutes")}</p>
      {:else}
        <div class="flex flex-col gap-1">
          {#each moderationUi.mutes as actor (actor.did)}
            <div
              class="flex items-center gap-3 rounded-lg border border-line px-3 py-2"
            >
              <Avatar class="size-8">
                {#if actor.avatar}
                  <AvatarImage src={actor.avatar} alt="" />
                {/if}
                <AvatarFallback
                  class="bg-brand-soft text-xs font-medium text-brand"
                >
                  {initial(actor)}
                </AvatarFallback>
              </Avatar>
              <div class="min-w-0 flex-1 leading-tight">
                <div class="truncate text-sm font-medium">
                  {label(actor)}
                </div>
                <div class="truncate text-xs text-ink-faint">
                  @{actor.handle}
                </div>
              </div>
              <Button
                variant="outline"
                size="sm"
                disabled={pendingKey !== null}
                onclick={() => void unmute(actor)}
                class="h-8 shrink-0 rounded-md border-line px-3 text-xs text-ink hover:bg-panel-2"
              >
                {t("moderation.unmute")}
              </Button>
            </div>
          {/each}
        </div>
      {/if}
    </section>

    <section class="flex flex-col gap-2">
      <h2 class="text-xs font-medium text-ink-muted">
        {t("moderation.blocked")}
        <span class="ml-1 font-mono tabular-nums text-ink-faint">
          {moderationUi.blocks.length}
        </span>
      </h2>
      {#if moderationUi.blocks.length === 0}
        <p class="text-xs text-ink-faint">{t("moderation.emptyBlocks")}</p>
      {:else}
        <div class="flex flex-col gap-1">
          {#each moderationUi.blocks as block (block.blockUri)}
            <div
              class="flex items-center gap-3 rounded-lg border border-line px-3 py-2"
            >
              <Avatar class="size-8">
                {#if block.avatar}
                  <AvatarImage src={block.avatar} alt="" />
                {/if}
                <AvatarFallback
                  class="bg-brand-soft text-xs font-medium text-brand"
                >
                  {initial(block)}
                </AvatarFallback>
              </Avatar>
              <div class="min-w-0 flex-1 leading-tight">
                <div class="truncate text-sm font-medium">
                  {label(block)}
                </div>
                <div class="truncate text-xs text-ink-faint">
                  @{block.handle}
                </div>
              </div>
              <Button
                variant="outline"
                size="sm"
                disabled={pendingKey !== null}
                onclick={() => void unblock(block)}
                class="h-8 shrink-0 rounded-md border-line px-3 text-xs text-ink hover:bg-panel-2"
              >
                {t("moderation.unblock")}
              </Button>
            </div>
          {/each}
        </div>
      {/if}
    </section>

    <section class="flex flex-col gap-2">
      <h2 class="text-xs font-medium text-ink-muted">
        {t("moderation.modlistsTitle")}
        <span class="ml-1 font-mono tabular-nums text-ink-faint">
          {moderationUi.modlists.length}
        </span>
      </h2>
      <p class="text-xs leading-relaxed text-ink-faint">
        {t("moderation.modlistsDescription")}
      </p>
      <form onsubmit={createList} class="flex flex-col gap-2 sm:flex-row">
        <Input
          bind:value={listNameDraft}
          placeholder={t("moderation.modlistName")}
          aria-label={t("moderation.modlistName")}
          maxlength={500}
          class="h-9 rounded-lg border-line bg-panel-2 text-sm text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
        />
        <Input
          bind:value={listDescriptionDraft}
          placeholder={t("moderation.modlistDescription")}
          aria-label={t("moderation.modlistDescription")}
          maxlength={3000}
          class="h-9 rounded-lg border-line bg-panel-2 text-sm text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
        />
        <Button
          type="submit"
          size="sm"
          disabled={pendingKey !== null || !listNameDraft.trim()}
          class="h-9 shrink-0 rounded-lg px-3 text-sm"
        >
          {t("moderation.modlistCreate")}
        </Button>
      </form>
      {#if moderationUi.modlists.length === 0}
        <p class="text-xs text-ink-faint">{t("moderation.modlistEmpty")}</p>
      {:else}
        <div class="flex flex-col gap-2">
          {#each moderationUi.modlists as list (list.uri)}
            <div class="flex flex-col gap-2 rounded-lg border border-line px-3 py-2">
              <div class="flex flex-wrap items-center gap-2">
                <div class="min-w-0 flex-1 leading-tight">
                  <div class="truncate text-sm font-medium">{list.name}</div>
                  <div class="truncate text-xs text-ink-faint">
                    {t("moderation.modlistMembers", {
                      count: list.listItemCount ?? 0,
                    })}
                  </div>
                </div>
                <Button
                  variant="outline"
                  size="sm"
                  disabled={pendingKey !== null}
                  onclick={() => toggleManageList(list)}
                  class="h-7 shrink-0 rounded-md border-line px-2 text-xs text-ink hover:bg-panel-2"
                >
                  {t("moderation.modlistManage")}
                </Button>
                <Button
                  variant="outline"
                  size="sm"
                  disabled={pendingKey !== null}
                  onclick={() =>
                    void runListAction(`modlist:mute:${list.uri}`, () =>
                      list.muted
                        ? unmuteModerationList(list.uri)
                        : muteModerationList(list.uri),
                    )}
                  class="h-7 shrink-0 rounded-md border-line px-2 text-xs text-ink hover:bg-panel-2"
                >
                  {list.muted
                    ? t("moderation.unmuteList")
                    : t("moderation.muteList")}
                </Button>
                <Button
                  variant="outline"
                  size="sm"
                  disabled={pendingKey !== null}
                  onclick={() =>
                    void runListAction(`modlist:block:${list.uri}`, () =>
                      list.blocked && list.blockUri
                        ? unblockModerationList(list.uri, list.blockUri)
                        : blockModerationList(list.uri),
                    )}
                  class="h-7 shrink-0 rounded-md border-line px-2 text-xs text-ink hover:bg-panel-2"
                >
                  {list.blocked
                    ? t("moderation.unblockList")
                    : t("moderation.blockList")}
                </Button>
                <Button
                  variant="ghost"
                  size="icon-sm"
                  disabled={pendingKey !== null}
                  aria-label={t("lists.deleteList")}
                  title={t("lists.deleteList")}
                  onclick={() => void deleteList(list)}
                  class="size-7 shrink-0 rounded-md text-ink-faint hover:bg-panel-2 hover:text-danger"
                >
                  <Trash2 />
                </Button>
              </div>
              {#if activeListUri === list.uri}
                <div class="flex flex-col gap-2 border-t border-line pt-2">
                  <form onsubmit={saveListMetadata} class="flex flex-col gap-2">
                    <Input
                      bind:value={editListName}
                      aria-label={t("moderation.modlistName")}
                      maxlength={500}
                      class="h-8 rounded-md text-sm"
                    />
                    <div class="flex items-center gap-2">
                      <Input
                        bind:value={editListDescription}
                        aria-label={t("moderation.modlistDescription")}
                        maxlength={3000}
                        placeholder={t("moderation.modlistDescription")}
                        class="h-8 rounded-md text-sm"
                      />
                      <Button
                        type="submit"
                        size="sm"
                        disabled={pendingKey !== null || !editListName.trim()}
                        class="h-8 shrink-0 rounded-lg px-3 text-xs"
                      >
                        {t("common.save")}
                      </Button>
                    </div>
                  </form>
                  <form onsubmit={addMember} class="flex items-center gap-2">
                    <Input
                      bind:value={memberDraft}
                      placeholder={t("moderation.modlistMemberPlaceholder")}
                      aria-label={t("moderation.modlistMemberPlaceholder")}
                      class="h-8 rounded-md text-sm"
                    />
                    <Button
                      type="submit"
                      size="sm"
                      disabled={pendingKey !== null || !memberDraft.trim()}
                      class="h-8 shrink-0 rounded-lg px-3 text-xs"
                    >
                      {t("lists.addMember")}
                    </Button>
                  </form>
                  {#if listMembersLoading && listMembers.length === 0}
                    <p class="flex items-center gap-2 text-xs text-ink-faint">
                      <Spinner class="size-3.5 animate-spin" />
                      {t("timeline.loading")}
                    </p>
                  {:else if listMembers.length === 0}
                    <p class="text-xs text-ink-faint">
                      {t("moderation.modlistMembersEmpty")}
                    </p>
                  {:else}
                    <div class="flex flex-col gap-1">
                      {#each listMembers as member (member.uri)}
                        <div class="flex items-center gap-2 text-xs">
                          <span class="min-w-0 flex-1 truncate text-ink">
                            {member.displayName?.trim() || member.handle}
                            <span class="text-ink-faint">
                              @{member.handle}
                            </span>
                          </span>
                          <Button
                            variant="outline"
                            size="sm"
                            disabled={pendingKey !== null}
                            onclick={() => void removeMember(member)}
                            class="h-7 shrink-0 rounded-md border-line px-2 text-xs text-ink hover:bg-panel-2"
                          >
                            {t("settings.muted.remove")}
                          </Button>
                        </div>
                      {/each}
                    </div>
                  {/if}
                  {#if listMembersCursor}
                    <Button
                      variant="outline"
                      size="sm"
                      disabled={listMembersLoading}
                      onclick={() => void loadListMembers(list.uri, true)}
                      class="h-7 self-start rounded-md border-line px-2 text-xs text-ink hover:bg-panel-2"
                    >
                      {t("common.loadMore")}
                    </Button>
                  {/if}
                </div>
              {/if}
            </div>
          {/each}
        </div>
      {/if}
    </section>

    {#if settingsState.hiddenPosts && settingsState.hiddenPosts.length > 0}
      <section class="flex flex-col gap-2">
        <h2 class="text-xs font-medium text-ink-muted">
          {t("moderation.hiddenPostsTitle")}
          <span class="ml-1 font-mono tabular-nums text-ink-faint">
            {settingsState.hiddenPosts.length}
          </span>
        </h2>
        <p class="text-xs leading-relaxed text-ink-faint">
          {t("moderation.hiddenPostsDescription")}
        </p>
        <div class="flex flex-col gap-1">
          {#each settingsState.hiddenPosts as uri (uri)}
            <div
              class="flex items-center gap-2 rounded-lg border border-line px-3 py-2"
            >
              <span class="min-w-0 flex-1 truncate font-mono text-xs text-ink-muted">
                {uri}
              </span>
              <Button
                variant="outline"
                size="sm"
                disabled={pendingKey !== null}
                onclick={() => void restoreHidden(uri)}
                class="h-7 shrink-0 rounded-md border-line px-2 text-xs text-ink hover:bg-panel-2"
              >
                {t("moderation.unhidePost")}
              </Button>
            </div>
          {/each}
        </div>
      </section>
    {/if}
  {/if}
</div>
