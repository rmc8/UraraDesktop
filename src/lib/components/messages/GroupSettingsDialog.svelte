<script lang="ts">
  import { Spinner } from "$lib/components/ui/spinner";
  import Copy from "@lucide/svelte/icons/copy";
  import { Avatar, AvatarFallback, AvatarImage } from "$lib/components/ui/avatar";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import * as RadioGroup from "$lib/components/ui/radio-group";
  import { Checkbox } from "$lib/components/ui/checkbox";
  import { Label } from "$lib/components/ui/label";
  import { Input } from "$lib/components/ui/input";
  import { copyToClipboard } from "$lib/domain/clipboard";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { toAppError } from "$lib/domain/errors";
  import { formatRelativeTime } from "$lib/domain/time";
  import { errorText } from "$lib/state/errorText";
  import {
    isGroupConvo,
    type ChatJoinRequest,
    type ChatMember,
    type ConvoSummary,
  } from "$lib/domain/chatModel";
  import { auth } from "$lib/state/auth.svelte";
  import {
    addGroupMember,
    approveGroupJoinRequest,
    chatState,
    createGroupJoinLink,
    disableGroupJoinLink,
    editGroupJoinLink,
    enableGroupJoinLink,
    fetchGroupMembers,
    fetchJoinRequests,
    leaveGroupChat,
    markGroupJoinRequestsRead,
    setGroupChatLocked,
    rejectGroupJoinRequest,
    removeGroupMember,
    renameGroupChat,
  } from "$lib/state/chat.svelte";
  import { t } from "$lib/state/i18n.svelte";

  let {
    open = $bindable(false),
    convo = null,
  }: { open?: boolean; convo?: ConvoSummary | null } = $props();

  let name = $state("");
  let members = $state<ChatMember[]>([]);
  let loading = $state(false);
  let pending = $state(false);
  let newMember = $state("");
  let error = $state("");
  let requestSeq = 0;
  let joinRule = $state("anyone");
  let requireApproval = $state(false);
  let joinLinkCopied = $state(false);
  let joinRequests = $state<ChatJoinRequest[]>([]);
  let requestsLoading = $state(false);
  let requestPendingDid = $state<string | null>(null);

  const isGroup = $derived(convo ? isGroupConvo(convo) : false);
  const myDid = $derived(auth.account?.did);
  const isOwner = $derived(
    members.some((member) => member.did === myDid && member.role === "owner") ||
      convo?.joinRequestCount !== undefined,
  );
  const locked = $derived(convo?.lockStatus === "locked");
  const joinLink = $derived(convo?.joinLink ?? null);
  const joinLinkUrl = $derived(
    joinLink ? `https://bsky.app/chat/${joinLink.code}` : "",
  );
  const joinRuleChanged = $derived(
    Boolean(
      joinLink &&
        (joinRule !== joinLink.joinRule ||
          requireApproval !== joinLink.requireApproval),
    ),
  );

  function label(member: ChatMember): string {
    return member.displayName?.trim() || member.handle;
  }

  function initial(member: ChatMember): string {
    return [...label(member)][0]?.toUpperCase() || "U";
  }

  async function loadMembers(convoId: string): Promise<void> {
    requestSeq += 1;
    const seq = requestSeq;
    loading = true;
    try {
      const page = await fetchGroupMembers(convoId);
      if (seq !== requestSeq) return;
      members = page.members;
    } catch (loadError) {
      if (seq !== requestSeq) return;
      error = errorText("messages.groupError", toAppError(loadError, "chat"));
    } finally {
      if (seq === requestSeq) loading = false;
    }
  }

  $effect(() => {
    if (!open || !convo || !isGroup) return;
    const convoId = convo.id;
    name = convo.name ?? "";
    members = [];
    newMember = "";
    loading = false;
    pending = false;
    error = "";
    joinRule = convo.joinLink?.joinRule ?? "anyone";
    requireApproval = convo.joinLink?.requireApproval ?? false;
    joinLinkCopied = false;
    joinRequests = [];
    requestsLoading = false;
    requestPendingDid = null;
    void loadMembers(convoId);
    if (convo.joinRequestCount !== undefined) {
      void loadJoinRequests(convoId);
      if (convo.joinRequestCount && convo.joinRequestCount > 0) {
        void markGroupJoinRequestsRead(convoId);
      }
    }
  });

  async function loadJoinRequests(convoId: string): Promise<void> {
    requestsLoading = true;
    try {
      const page = await fetchJoinRequests(convoId, null);
      joinRequests = page.requests;
    } catch (loadError) {
      error = errorText("messages.groupError", toAppError(loadError, "chat"));
    } finally {
      requestsLoading = false;
    }
  }

  async function copyJoinLink(): Promise<void> {
    if (!joinLinkUrl) return;
    if (await copyToClipboard(joinLinkUrl)) {
      joinLinkCopied = true;
      setTimeout(() => (joinLinkCopied = false), 1500);
    }
  }

  async function createJoinLink(): Promise<void> {
    if (!convo || pending) return;
    pending = true;
    error = "";
    const link = await createGroupJoinLink(convo.id, joinRule, requireApproval);
    pending = false;
    if (!link) error = errorText("messages.groupError", chatState.actionError);
  }

  async function saveJoinLink(): Promise<void> {
    if (!convo || pending) return;
    pending = true;
    error = "";
    const link = await editGroupJoinLink(convo.id, joinRule, requireApproval);
    pending = false;
    if (!link) error = errorText("messages.groupError", chatState.actionError);
  }

  async function toggleJoinLink(enable: boolean): Promise<void> {
    if (!convo || pending) return;
    pending = true;
    error = "";
    const link = enable
      ? await enableGroupJoinLink(convo.id)
      : await disableGroupJoinLink(convo.id);
    pending = false;
    if (!link) error = errorText("messages.groupError", chatState.actionError);
  }

  async function approveRequest(request: ChatJoinRequest): Promise<void> {
    if (!convo || requestPendingDid) return;
    requestPendingDid = request.did;
    error = "";
    const updated = await approveGroupJoinRequest(convo.id, request.did);
    requestPendingDid = null;
    if (!updated) {
      error = errorText("messages.groupError", chatState.actionError);
      return;
    }
    joinRequests = joinRequests.filter((item) => item.did !== request.did);
  }

  async function rejectRequest(request: ChatJoinRequest): Promise<void> {
    if (!convo || requestPendingDid) return;
    requestPendingDid = request.did;
    error = "";
    const ok = await rejectGroupJoinRequest(convo.id, request.did);
    requestPendingDid = null;
    if (!ok) {
      error = errorText("messages.groupError", chatState.actionError);
      return;
    }
    joinRequests = joinRequests.filter((item) => item.did !== request.did);
  }

  async function saveName(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!convo || pending || !name.trim()) return;
    if (name.trim() === (convo.name ?? "")) return;
    pending = true;
    error = "";
    const ok = await renameGroupChat(convo.id, name);
    pending = false;
    if (!ok) {
      error = errorText("messages.groupError", chatState.actionError);
    }
  }

  async function addMember(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!convo || pending || !newMember.trim()) return;
    pending = true;
    error = "";
    const ok = await addGroupMember(convo.id, newMember.trim());
    pending = false;
    if (!ok) {
      error = errorText("messages.groupError", chatState.actionError);
      return;
    }
    newMember = "";
    await loadMembers(convo.id);
  }

  async function removeMember(memberDid: string): Promise<void> {
    if (!convo || pending) return;
    pending = true;
    error = "";
    const ok = await removeGroupMember(convo.id, memberDid);
    pending = false;
    if (!ok) {
      error = errorText("messages.groupError", chatState.actionError);
      return;
    }
    members = members.filter((member) => member.did !== memberDid);
  }

  async function toggleLock(): Promise<void> {
    if (!convo || pending) return;
    pending = true;
    error = "";
    const ok = await setGroupChatLocked(convo.id, !locked);
    pending = false;
    if (!ok) {
      error = errorText("messages.groupError", chatState.actionError);
    }
  }

  async function leave(): Promise<void> {
    if (!convo || pending) return;
    pending = true;
    error = "";
    const ok = await leaveGroupChat(convo.id);
    pending = false;
    if (!ok) {
      error = errorText("messages.groupError", chatState.actionError);
      return;
    }
    open = false;
  }
</script>

<Dialog.Root bind:open>
  <Dialog.Content class={settingsDialogClass("medium")}>
    <Dialog.Header>
      <Dialog.Title>{t("messages.groupSettings")}</Dialog.Title>
    </Dialog.Header>

    {#if convo && isGroup}
      <div class="flex min-h-0 min-w-0 flex-1 flex-col gap-5 overflow-y-auto pr-1">
        <form onsubmit={saveName} class="flex flex-col gap-2">
          <label for="group-name-input" class="text-xs font-medium text-ink-muted">
            {t("messages.groupName")}
          </label>
          <div class="flex items-center gap-2">
            <Input
              id="group-name-input"
              bind:value={name}
              maxlength={500}
              disabled={pending}
              class="h-9 min-w-0 flex-1 rounded-lg"
            />
            <Button
              type="submit"
              size="sm"
              disabled={pending ||
                !name.trim() ||
                name.trim() === (convo.name ?? "")}
              class="h-9 shrink-0 rounded-lg px-3 text-sm font-medium"
            >
              {t("common.save")}
            </Button>
          </div>
        </form>

        <section class="flex flex-col gap-2">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("messages.groupMembers")}
            <span class="ml-1 font-mono tabular-nums text-ink-faint">
              {convo.memberCount ?? members.length}
            </span>
          </h2>

          {#if loading}
            <p class="flex items-center gap-2 py-2 text-xs text-ink-faint">
              <Spinner class="size-4 animate-spin" />
              {t("messages.groupLoadingMembers")}
            </p>
          {:else}
            <div class="flex flex-col gap-1">
              {#each members as member (member.did)}
                <div
                  class="flex items-center gap-3 rounded-lg border border-line px-3 py-2"
                >
                  <Avatar class="size-8">
                    {#if member.avatar}
                      <AvatarImage src={member.avatar} alt="" />
                    {/if}
                    <AvatarFallback
                      class="bg-brand-soft text-xs font-medium text-brand"
                    >
                      {initial(member)}
                    </AvatarFallback>
                  </Avatar>
                  <div class="min-w-0 flex-1 leading-tight">
                    <div class="truncate text-sm font-medium">
                      {label(member)}
                    </div>
                    <div class="truncate text-xs text-ink-faint">
                      @{member.handle}
                    </div>
                  </div>
                  {#if member.did !== myDid}
                    <Button
                      variant="outline"
                      size="sm"
                      disabled={pending}
                      onclick={() => void removeMember(member.did)}
                      class="h-8 shrink-0 rounded-md border-line px-3 text-xs text-ink hover:bg-panel-2"
                    >
                      {t("messages.removeMember")}
                    </Button>
                  {/if}
                </div>
              {/each}
            </div>
          {/if}

          <form onsubmit={addMember} class="flex items-center gap-2">
            <Input
              bind:value={newMember}
              placeholder={t("messages.addMemberPlaceholder")}
              aria-label={t("messages.addMemberPlaceholder")}
              disabled={pending}
              class="h-9 min-w-0 flex-1 rounded-lg"
            />
            <Button
              type="submit"
              variant="outline"
              size="sm"
              disabled={pending || !newMember.trim()}
              class="h-9 shrink-0 rounded-lg px-3 text-sm"
            >
              {t("messages.addMember")}
            </Button>
          </form>
        </section>

        <section class="flex flex-col gap-2">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("messages.joinLink")}
          </h2>
          {#if joinLink}
            {#if joinLink.enabledStatus === "enabled"}
              <div
                class="flex items-center gap-2 rounded-lg border border-line bg-panel-2 px-3 py-2"
              >
                <span class="min-w-0 flex-1 truncate font-mono text-[11px] text-ink">
                  {joinLinkUrl}
                </span>
                <Button
                  variant="outline"
                  size="icon-sm"
                  aria-label={t("post.copyLink")}
                  title={joinLinkCopied
                    ? t("post.copied")
                    : t("post.copyLink")}
                  onclick={() => void copyJoinLink()}
                  class="size-8 shrink-0 rounded-md border-line text-ink-muted"
                >
                  <Copy />
                </Button>
              </div>
            {:else}
              <p class="text-xs text-ink-faint">
                {t("messages.joinLinkDisabled")}
              </p>
            {/if}
          {:else}
            <p class="text-xs leading-relaxed text-ink-faint">
              {t("messages.joinLinkIntro")}
            </p>
          {/if}
          {#if !joinLink || joinLink.enabledStatus === "enabled"}
            <div class="flex flex-col gap-1.5 text-xs text-ink-muted">
              <RadioGroup.Root
                bind:value={joinRule}
                aria-label={t("messages.joinRuleAnyone")}
                class="gap-1.5"
              >
                <div class="flex items-center gap-2">
                  <RadioGroup.Item value="anyone" id="join-rule-anyone" />
                  <Label for="join-rule-anyone" class="font-normal text-xs">
                    {t("messages.joinRuleAnyone")}
                  </Label>
                </div>
                <div class="flex items-center gap-2">
                  <RadioGroup.Item
                    value="followedByOwner"
                    id="join-rule-followed"
                  />
                  <Label for="join-rule-followed" class="font-normal text-xs">
                    {t("messages.joinRuleFollowed")}
                  </Label>
                </div>
              </RadioGroup.Root>
              <div class="flex items-center gap-2">
                <Checkbox
                  id="group-require-approval"
                  bind:checked={requireApproval}
                />
                <Label for="group-require-approval" class="font-normal text-xs">
                  {t("messages.requireApproval")}
                </Label>
              </div>
            </div>
          {/if}
          <div class="flex flex-wrap gap-2">
            {#if !joinLink}
              <Button
                size="sm"
                disabled={pending}
                onclick={() => void createJoinLink()}
                class="h-8 rounded-lg px-3 text-xs"
              >
                {t("messages.createJoinLink")}
              </Button>
            {:else if joinLink.enabledStatus === "enabled"}
              {#if joinRuleChanged}
                <Button
                  size="sm"
                  disabled={pending}
                  onclick={() => void saveJoinLink()}
                  class="h-8 rounded-lg px-3 text-xs"
                >
                  {t("common.save")}
                </Button>
              {/if}
              <Button
                variant="outline"
                size="sm"
                disabled={pending}
                onclick={() => void toggleJoinLink(false)}
                class="h-8 rounded-lg border-line px-3 text-xs"
              >
                {t("messages.disableJoinLink")}
              </Button>
            {:else}
              <Button
                size="sm"
                disabled={pending}
                onclick={() => void toggleJoinLink(true)}
                class="h-8 rounded-lg px-3 text-xs"
              >
                {t("messages.enableJoinLink")}
              </Button>
            {/if}
          </div>
        </section>

        {#if convo.joinRequestCount !== undefined}
          <section class="flex flex-col gap-2">
            <h2 class="text-xs font-medium text-ink-muted">
              {t("messages.joinRequests")}
              <span class="ml-1 font-mono tabular-nums text-ink-faint">
                {joinRequests.length}
              </span>
            </h2>
            {#if requestsLoading}
              <p class="flex items-center gap-2 py-2 text-xs text-ink-faint">
                <Spinner class="size-4 animate-spin" />
                {t("timeline.loading")}
              </p>
            {:else if joinRequests.length === 0}
              <p class="text-xs text-ink-faint">
                {t("messages.joinRequestsEmpty")}
              </p>
            {:else}
              <div class="flex flex-col gap-1">
                {#each joinRequests as request (request.did)}
                  {@const requestName =
                    request.displayName?.trim() || request.handle}
                  <div
                    class="flex items-center gap-3 rounded-lg border border-line px-3 py-2"
                  >
                    <Avatar class="size-8">
                      {#if request.avatar}
                        <AvatarImage src={request.avatar} alt="" />
                      {/if}
                      <AvatarFallback
                        class="bg-brand-soft text-xs font-medium text-brand"
                      >
                        {[...requestName][0]?.toUpperCase() || "U"}
                      </AvatarFallback>
                    </Avatar>
                    <div class="min-w-0 flex-1 leading-tight">
                      <div class="truncate text-sm font-medium">
                        {requestName}
                      </div>
                      <div class="truncate text-xs text-ink-faint">
                        @{request.handle} ·
                        {formatRelativeTime(request.requestedAt)}
                      </div>
                    </div>
                    <Button
                      size="sm"
                      disabled={requestPendingDid !== null}
                      onclick={() => void approveRequest(request)}
                      class="h-8 shrink-0 rounded-md px-3 text-xs"
                    >
                      {t("messages.acceptRequest")}
                    </Button>
                    <Button
                      variant="outline"
                      size="sm"
                      disabled={requestPendingDid !== null}
                      onclick={() => void rejectRequest(request)}
                      class="h-8 shrink-0 rounded-md border-line px-3 text-xs"
                    >
                      {t("messages.reject")}
                    </Button>
                  </div>
                {/each}
              </div>
            {/if}
          </section>
        {/if}

        {#if isOwner}
          <section class="flex flex-col gap-2">
            <h2 class="text-xs font-medium text-ink-muted">
              {t("messages.groupLockTitle")}
            </h2>
            <p class="text-xs leading-relaxed text-ink-faint">
              {t("messages.groupLockHint")}
            </p>
            <div class="flex items-center gap-2">
              <Button
                variant="outline"
                size="sm"
                disabled={pending}
                onclick={() => void toggleLock()}
                class="h-8 rounded-lg border-line px-3 text-xs"
              >
                {locked
                  ? t("messages.unlockGroup")
                  : t("messages.lockGroup")}
              </Button>
              {#if locked}
                <span class="text-xs text-ink-faint">
                  {t("messages.groupLocked")}
                </span>
              {/if}
            </div>
          </section>
        {/if}

        {#if error}
          <p class="text-xs leading-relaxed text-danger">{error}</p>
        {/if}
      </div>
    {/if}

    <Dialog.Footer class="justify-between">
      <Button
        variant="ghost"
        size="sm"
        disabled={pending || (isOwner && !locked)}
        title={isOwner && !locked
          ? t("messages.leaveGroupLockFirst")
          : undefined}
        onclick={() => void leave()}
        class="h-8 rounded-lg px-3 text-sm font-medium text-danger hover:text-danger"
      >
        {t("messages.leaveGroup")}
      </Button>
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
