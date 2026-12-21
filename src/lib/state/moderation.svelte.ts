import {
  blockActor as requestBlockActor,
  blockModerationList as requestBlockModerationList,
  listBlocks,
  listModerationLists,
  listMutes,
  listSubscribedLabelers,
  muteActor as requestMuteActor,
  muteModerationList as requestMuteModerationList,
  subscribeLabeler as requestSubscribeLabeler,
  unblockActor as requestUnblockActor,
  unblockModerationList as requestUnblockModerationList,
  unmuteActor as requestUnmuteActor,
  unmuteModerationList as requestUnmuteModerationList,
  unsubscribeLabeler as requestUnsubscribeLabeler,
} from "$lib/api/moderation";
import {
  addListMember,
  createList,
  deleteList,
  getListMembers,
  removeListMember,
  updateList,
} from "$lib/api/savedLists";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";
import { restartTimelineStream } from "$lib/state/timelineStream.svelte";
import type {
  BlockedActor,
  LabelerSummary,
  ModerationActor,
  ModerationListSummary,
} from "$lib/domain/moderationModel";
import type { ListMemberPage } from "$lib/domain/savedModel";

export type {
  BlockedActor,
  LabelerSummary,
  ModerationActor,
  ModerationListSummary,
} from "$lib/domain/moderationModel";

export const moderationUi = $state<{
  loading: boolean;
  mutes: ModerationActor[];
  blocks: BlockedActor[];
  labelers: LabelerSummary[];
  modlists: ModerationListSummary[];
  error: AppError | null;
}>({
  loading: false,
  mutes: [],
  blocks: [],
  labelers: [],
  modlists: [],
  error: null,
});

function moderationError(detail: string): AppError {
  return { code: "moderation", detail };
}

function ensureReady(): void {
  if (!isTauriRuntime() || auth.status !== "ready") {
    throw moderationError("not authenticated");
  }
}

export function clearModeration(): void {
  moderationUi.loading = false;
  moderationUi.mutes = [];
  moderationUi.blocks = [];
  moderationUi.labelers = [];
  moderationUi.modlists = [];
  moderationUi.error = null;
}

/** Load muted and blocked actors used to filter timelines and streams. */
export async function loadModerationFilter(): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const selection = auth.selection;
  const [mutes, blocks] = await Promise.allSettled([listMutes(), listBlocks()]);
  if (auth.status !== "ready" || auth.selection !== selection) return;
  if (mutes.status === "fulfilled") {
    moderationUi.mutes = Array.isArray(mutes.value) ? mutes.value : [];
  }
  if (blocks.status === "fulfilled") {
    moderationUi.blocks = Array.isArray(blocks.value) ? blocks.value : [];
  }
}

export async function loadModerationLists(): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  moderationUi.loading = true;
  moderationUi.error = null;
  try {
    const [mutes, blocks, labelers, modlists] = await Promise.all([
      listMutes(),
      listBlocks(),
      listSubscribedLabelers(),
      listModerationLists(),
    ]);
    moderationUi.mutes = Array.isArray(mutes) ? mutes : [];
    moderationUi.blocks = Array.isArray(blocks) ? blocks : [];
    moderationUi.labelers = Array.isArray(labelers) ? labelers : [];
    moderationUi.modlists = Array.isArray(modlists) ? modlists : [];
  } catch (error) {
    moderationUi.error = toAppError(error, "moderation");
  } finally {
    moderationUi.loading = false;
  }
}

export async function muteActor(actor: string): Promise<void> {
  ensureReady();
  await requestMuteActor(actor);
  await loadModerationFilter();
  void restartTimelineStream();
}

export async function unmuteActor(actor: string): Promise<void> {
  ensureReady();
  await requestUnmuteActor(actor);
  await loadModerationFilter();
  void restartTimelineStream();
}

export async function blockActor(did: string): Promise<string> {
  ensureReady();
  const blockUri = await requestBlockActor(did);
  await loadModerationFilter();
  void restartTimelineStream();
  return blockUri;
}

export async function unblockActor(blockUri: string): Promise<void> {
  ensureReady();
  await requestUnblockActor(blockUri);
  await loadModerationFilter();
  void restartTimelineStream();
}

export async function subscribeLabeler(input: string): Promise<void> {
  ensureReady();
  moderationUi.labelers = await requestSubscribeLabeler(input);
}

export async function unsubscribeLabeler(did: string): Promise<void> {
  ensureReady();
  moderationUi.labelers = await requestUnsubscribeLabeler(did);
}

function updateModlist(
  uri: string,
  patch: Partial<ModerationListSummary>,
): void {
  moderationUi.modlists = moderationUi.modlists.map((list) =>
    list.uri === uri ? { ...list, ...patch } : list,
  );
}

export async function createModerationList(
  name: string,
  description: string,
): Promise<string> {
  ensureReady();
  const trimmedName = name.trim();
  const trimmedDescription = description.trim();
  const uri = await createList(trimmedName, trimmedDescription, "modlist");
  const summary: ModerationListSummary = {
    uri,
    name: trimmedName,
    description: trimmedDescription || null,
    listItemCount: 0,
    muted: false,
    blocked: false,
    blockUri: null,
    ...(auth.account?.handle ? { creatorHandle: auth.account.handle } : {}),
  };
  moderationUi.modlists = [
    ...moderationUi.modlists.filter((list) => list.uri !== uri),
    summary,
  ];
  return uri;
}

export async function deleteModerationList(uri: string): Promise<void> {
  ensureReady();
  await deleteList(uri);
  moderationUi.modlists = moderationUi.modlists.filter(
    (list) => list.uri !== uri,
  );
}

export async function renameModerationList(
  uri: string,
  name: string,
  description: string,
): Promise<void> {
  ensureReady();
  await updateList(uri, name.trim(), description.trim());
  updateModlist(uri, {
    name: name.trim(),
    description: description.trim() || null,
  });
}

export async function muteModerationList(uri: string): Promise<void> {
  ensureReady();
  await requestMuteModerationList(uri);
  updateModlist(uri, { muted: true });
}

export async function unmuteModerationList(uri: string): Promise<void> {
  ensureReady();
  await requestUnmuteModerationList(uri);
  updateModlist(uri, { muted: false });
}

export async function blockModerationList(uri: string): Promise<void> {
  ensureReady();
  const blockUri = await requestBlockModerationList(uri);
  updateModlist(uri, { blocked: true, blockUri });
}

export async function unblockModerationList(
  uri: string,
  blockUri: string,
): Promise<void> {
  ensureReady();
  await requestUnblockModerationList(blockUri);
  updateModlist(uri, { blocked: false, blockUri: null });
}

export function fetchModerationListMembers(
  uri: string,
  cursor: string | null = null,
): Promise<ListMemberPage> {
  return getListMembers(uri, cursor);
}

export async function addModerationListMember(
  uri: string,
  actor: string,
): Promise<void> {
  ensureReady();
  await addListMember(uri, actor.trim());
}

export async function removeModerationListMember(
  item: string,
): Promise<void> {
  ensureReady();
  await removeListMember(item);
}
