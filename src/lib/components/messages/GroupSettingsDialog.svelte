<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { Avatar, AvatarFallback, AvatarImage } from "$lib/components/ui/avatar";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { toAppError } from "$lib/domain/errors";
  import {
    isGroupConvo,
    type ChatMember,
    type ConvoSummary,
  } from "$lib/domain/chatModel";
  import { auth } from "$lib/state/auth.svelte";
  import {
    addGroupMember,
    chatState,
    fetchGroupMembers,
    leaveGroupChat,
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

  const isGroup = $derived(convo ? isGroupConvo(convo) : false);
  const myDid = $derived(auth.account?.did);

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
      error = t("messages.groupError", {
        detail: toAppError(loadError, "chat").detail ?? "",
      });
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
    void loadMembers(convoId);
  });

  async function saveName(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!convo || pending || !name.trim()) return;
    if (name.trim() === (convo.name ?? "")) return;
    pending = true;
    error = "";
    const ok = await renameGroupChat(convo.id, name);
    pending = false;
    if (!ok) {
      error = t("messages.groupError", {
        detail: chatState.actionError?.detail ?? "",
      });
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
      error = t("messages.groupError", {
        detail: chatState.actionError?.detail ?? "",
      });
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
      error = t("messages.groupError", {
        detail: chatState.actionError?.detail ?? "",
      });
      return;
    }
    members = members.filter((member) => member.did !== memberDid);
  }

  async function leave(): Promise<void> {
    if (!convo || pending) return;
    pending = true;
    error = "";
    const ok = await leaveGroupChat(convo.id);
    pending = false;
    if (!ok) {
      error = t("messages.groupError", {
        detail: chatState.actionError?.detail ?? "",
      });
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
              <LoaderCircle class="size-4 animate-spin" />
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

        {#if error}
          <p class="text-xs leading-relaxed text-danger">{error}</p>
        {/if}
      </div>
    {/if}

    <Dialog.Footer class="justify-between">
      <Button
        variant="ghost"
        size="sm"
        disabled={pending}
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
