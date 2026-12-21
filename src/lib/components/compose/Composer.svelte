<script lang="ts">
  import { onDestroy, tick, untrack } from "svelte";
  import Clock from "@lucide/svelte/icons/clock";
  import Clapperboard from "@lucide/svelte/icons/clapperboard";
  import FilePen from "@lucide/svelte/icons/file-pen";
  import Film from "@lucide/svelte/icons/film";
  import ImagePlus from "@lucide/svelte/icons/image-plus";
  import LinkIcon from "@lucide/svelte/icons/link";
  import ListChecks from "@lucide/svelte/icons/list-checks";
  import { Spinner } from "$lib/components/ui/spinner";
  import Plus from "@lucide/svelte/icons/plus";
  import SmilePlus from "@lucide/svelte/icons/smile-plus";
  import Tags from "@lucide/svelte/icons/tags";
  import X from "@lucide/svelte/icons/x";
  import DraftsDialog from "./DraftsDialog.svelte";
  import ScheduleDialog from "./ScheduleDialog.svelte";
  import EmojiPicker from "./EmojiPicker.svelte";
  import GifPicker from "./GifPicker.svelte";
  import PostAvatar from "../post/PostAvatar.svelte";
  import { Avatar, AvatarFallback } from "$lib/components/ui/avatar";
  import { Button } from "$lib/components/ui/button";
  import { Card, CardContent } from "$lib/components/ui/card";
  import { Textarea } from "$lib/components/ui/textarea";
  import { Input } from "$lib/components/ui/input";
  import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
  import * as Select from "$lib/components/ui/select";
  import * as Tooltip from "$lib/components/ui/tooltip";
  import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
  import { searchActors } from "$lib/api/search";
  import { fetchLinkCard, type LinkCardPreview } from "$lib/api/compose";
  import type { ActorResult } from "$lib/domain/actorModel";
  import {
    publishPost,
    type ComposePrefill,
  } from "$lib/state/compose.svelte";
  import {
    LANGUAGE_OPTIONS,
    POLL_DURATIONS,
    POLL_MAX_OPTIONS,
    QUOTE_RESTRICTIONS,
    REPLY_RESTRICTIONS,
    SELF_LABEL_OPTIONS,
    insertLinkText,
    splitThreadText,
    type ComposeImage,
    type ComposeMode,
    type PollDuration,
    type PostRef,
    type ReplyRestriction,
    type StoredDraft,
    type StoredDraftImage,
  } from "$lib/domain/composeModel";
  import { settingsState } from "$lib/state/settings.svelte";
  import { localPrefs } from "$lib/state/localPrefs.svelte";
  import {
    draftsState,
    loadDrafts,
    newDraftId,
    removeDraft,
    upsertDraft,
    type DraftEntry,
  } from "$lib/state/drafts.svelte";
  import { addScheduledPost } from "$lib/state/scheduledPosts.svelte";
  import { toAppError, type AppError } from "$lib/domain/errors";
  import { isValidImageFile, isValidMp4File } from "$lib/domain/mediaValidation";
  import { t } from "$lib/state/i18n.svelte";
  import { errorText } from "$lib/state/errorText";
  import type { TimelinePost } from "$lib/domain/post";
  import { cn } from "$lib/domain/utils";

  let {
    framed = true,
    fill = false,
    mode = "new",
    target = null,
    prefill = null,
    onSubmitted,
  }: {
    framed?: boolean;
    fill?: boolean;
    mode?: ComposeMode;
    target?: TimelinePost | null;
    prefill?: ComposePrefill | null;
    onSubmitted?: () => void;
  } = $props();

  const maxLength = 300;
  const maxThreadPosts = 25;
  const maxImages = 4;
  const maxImageBytes = 1_000_000;
  const allowedImageTypes = ["image/jpeg", "image/png", "image/webp"];
  const maxVideoBytes = 50 * 1024 * 1024;
  const allowedVideoTypes = ["video/mp4"];

  interface DraftImage {
    id: string;
    file: File;
    url: string;
    dataUrl: string;
    mimeType: string;
    alt: string;
    width?: number;
    height?: number;
  }

  interface DraftVideo {
    file: File;
    url: string;
    alt: string;
    width?: number;
    height?: number;
  }

  let draft = $state("");
  let images = $state<DraftImage[]>([]);
  let video = $state<DraftVideo | null>(null);
  let videoInput = $state<HTMLInputElement | null>(null);
  let linkPanelOpen = $state(false);
  let linkUrl = $state("");
  let linkLoading = $state(false);
  let linkError = $state<string | null>(null);
  let linkCard = $state<LinkCardPreview | null>(null);
  let imageError = $state<string | null>(null);
  let submitting = $state(false);
  let error = $state<AppError | null>(null);
  let fileInput = $state<HTMLInputElement | null>(null);
  let textInput = $state<HTMLTextAreaElement | null>(null);
  let threadRoot = $state<PostRef | null>(null);
  let threadParent = $state<PostRef | null>(null);
  let threadActive = $state(false);
  interface ThreadDraftEntry {
    id: number;
    text: string;
  }
  let threadDrafts = $state<ThreadDraftEntry[]>([]);
  let threadSeq = 0;
  let pollActive = $state(false);
  interface PollOption {
    id: number;
    value: string;
  }
  let pollOptionId = 0;
  function createPollOption(value = ""): PollOption {
    pollOptionId += 1;
    return { id: pollOptionId, value };
  }
  let pollOptions = $state<PollOption[]>([
    createPollOption(),
    createPollOption(),
  ]);
  let pollDuration = $state<PollDuration>("1d");
  let replyRestriction = $state<ReplyRestriction>("everyone");
  let allowQuotes = $state(true);
  let selfLabels = $state<string[]>([]);
  let postLang = $state("");
  const pollDurationItems = $derived(
    POLL_DURATIONS.map((duration) => ({
      value: duration.id,
      label: t(duration.labelKey),
    })),
  );
  const replyRestrictionItems = $derived(
    REPLY_RESTRICTIONS.map((option) => ({
      value: option.id,
      label: t(option.labelKey),
    })),
  );
  const quoteRestrictionItems = $derived(
    QUOTE_RESTRICTIONS.map((option) => ({
      value: String(option.id),
      label: t(option.labelKey),
    })),
  );
  const postLanguageItems = $derived(
    LANGUAGE_OPTIONS.map((option) => ({
      value: option.id || "auto",
      label: t(option.labelKey),
    })),
  );
  let emojiOpen = $state(false);
  let gifOpen = $state(false);
  let appliedPostDefaults = false;
  let restoring = $state(false);
  let draftId = $state("");
  let draftsOpen = $state(false);
  let scheduleOpen = $state(false);
  let imageSeq = 0;
  let mentionStart = $state<number | null>(null);
  let mentionQuery = $state("");
  let mentionSuggestions = $state<ActorResult[]>([]);
  let mentionIndex = $state(0);
  let mentionLoading = $state(false);
  let mentionTimer: ReturnType<typeof setTimeout> | null = null;
  let mentionRequest = 0;

  const length = $derived([...draft].length);
  const accountInitial = $derived(
    (
      [...(auth.account?.displayName?.trim() || auth.account?.handle || "U")][0] ??
      "U"
    ).toUpperCase(),
  );
  const trimmedPollOptions = $derived(
    pollOptions.map((option) => option.value.trim()).filter(Boolean),
  );
  const pollInvalid = $derived(pollActive && trimmedPollOptions.length < 2);
  const mediaSelected = $derived(
    images.length > 0 || video !== null || linkCard !== null,
  );
  const pollConflict = $derived(pollActive && mediaSelected);
  const altMissing = $derived(
    (images.length > 0 && images.some((image) => !image.alt.trim())) ||
      (video !== null && !video.alt.trim()),
  );
  const showPostSettings = $derived(mode !== "reply" && !threadRoot);
  const threadPartLengths = $derived(
    threadDrafts.map((item) => [...item.text].length),
  );
  const threadPostsOverLimit = $derived(
    threadPartLengths.some((count) => count > maxLength),
  );
  const filledThreadPosts = $derived(
    threadDrafts
      .map((item) => item.text.trim())
      .filter((text) => text.length > 0),
  );
  const canSplit = $derived(
    !submitting &&
      mode === "new" &&
      length > maxLength &&
      images.length === 0 &&
      video === null &&
      linkCard === null &&
      !pollActive &&
      draft.trim().length > 0,
  );

  $effect(() => {
    const pref = settingsState.postInteraction?.replyRestriction;
    if (!pref || appliedPostDefaults) return;
    appliedPostDefaults = true;
    replyRestriction = pref;
  });
  const canSubmit = $derived(
    !submitting &&
      length <= maxLength &&
      !threadPostsOverLimit &&
      !pollInvalid &&
      !pollConflict &&
      !(localPrefs.requireAltText && altMissing) &&
      (mode === "quote" ||
        draft.trim().length > 0 ||
        images.length > 0 ||
        video !== null ||
        linkCard !== null ||
        pollActive),
  );
  const contextLabel = $derived.by(() => {
    if (!target) return "";
    if (mode === "reply") {
      return t("compose.replyTo", { name: target.author.name });
    }
    if (mode === "quote") {
      return t("compose.quoteTo", { name: target.author.name });
    }
    return "";
  });
  const draftAccount = $derived(
    mode === "new" && auth.account?.did ? auth.account.did : null,
  );
  let loadedDraftAccount = "";
  let restoreSeq = 0;

  // Load drafts for the active account and open its last active draft.
  $effect(() => {
    const did = draftAccount;
    if (!did || did === loadedDraftAccount) return;
    loadedDraftAccount = did;
    untrack(() => {
      loadDrafts(did);
      const entry =
        draftsState.items.find((item) => item.id === draftsState.activeId) ??
        null;
      applyDraft(entry);
    });
  });

  // Append text passed by actions like "post with this hashtag" once.
  let appliedPrefillId = 0;
  $effect(() => {
    const incoming = prefill;
    if (!incoming || incoming.id === appliedPrefillId) return;
    appliedPrefillId = incoming.id;
    if (mode !== "new") return;
    untrack(() => {
      const value = incoming.text.trim();
      if (!value) return;
      const current = draft;
      const separator =
        current.length === 0 || /\s$/.test(current) ? "" : " ";
      const next = `${current}${separator}${value} `;
      draft = next;
      mentionStart = null;
      mentionSuggestions = [];
      void tick().then(() => {
        if (!textInput) return;
        textInput.focus();
        const end = textInput.value.length;
        textInput.setSelectionRange(end, end);
      });
    });
  });

  // Persist the active new-post draft as the user types.
  $effect(() => {
    const did = draftAccount;
    const id = draftId;
    const snap = snapshotDraft();
    const isRestoring = restoring;
    if (isRestoring || !did || !id) return;
    untrack(() => {
      if (!hasDraftContent(snap)) {
        removeDraft(did, id);
        return;
      }
      upsertDraft(did, id, snap);
    });
  });

  onDestroy(() => {
    for (const image of images) URL.revokeObjectURL(image.url);
    if (video) URL.revokeObjectURL(video.url);
    if (mentionTimer) clearTimeout(mentionTimer);
  });

  function clearImages() {
    for (const image of images) URL.revokeObjectURL(image.url);
    images = [];
  }

  function clearVideo() {
    if (video) URL.revokeObjectURL(video.url);
    video = null;
  }

  function snapshotDraft(): StoredDraft {
    return {
      text: draft,
      images: images.map((image) => ({
        dataUrl: image.dataUrl,
        mimeType: image.mimeType,
        alt: image.alt,
        width: image.width,
        height: image.height,
      })),
      threadRoot,
      threadParent,
      threadActive,
      threadPosts: threadDrafts.map((item) => item.text),
      poll: pollActive
        ? {
            options: pollOptions.map((option) => option.value),
            duration: pollDuration,
          }
        : null,
      langs: postLang ? [postLang] : [],
      replyRestriction,
      allowQuotes,
      selfLabels,
    };
  }

  function hasDraftContent(data: StoredDraft): boolean {
    return (
      data.text.trim().length > 0 ||
      (data.threadPosts?.some((text) => text.trim().length > 0) ?? false) ||
      (data.images?.length ?? 0) > 0 ||
      Boolean(
        data.threadRoot ||
          data.threadParent ||
          data.threadActive ||
          data.poll,
      )
    );
  }

  function applyDraft(entry: DraftEntry | null) {
    const seq = ++restoreSeq;
    restoring = true;
    draftId = entry?.id ?? newDraftId();
    const stored: StoredDraft = entry ?? { text: "" };
    draft = stored.text;
    threadRoot = stored.threadRoot ?? null;
    threadParent = stored.threadParent ?? null;
    threadActive = Boolean(stored.threadActive);
    threadDrafts = (stored.threadPosts ?? []).map((text) => {
      threadSeq += 1;
      return { id: threadSeq, text };
    });
    pollActive = Boolean(stored.poll?.options?.length);
    pollOptions =
      stored.poll?.options && stored.poll.options.length >= 2
        ? stored.poll.options
            .slice(0, POLL_MAX_OPTIONS)
            .map((value) => createPollOption(value))
        : [createPollOption(), createPollOption()];
    pollDuration = stored.poll?.duration ?? "1d";
    replyRestriction =
      stored.replyRestriction ??
      settingsState.postInteraction?.replyRestriction ??
      "everyone";
    allowQuotes = stored.allowQuotes ?? true;
    selfLabels = stored.selfLabels ?? [];
    postLang = stored.langs?.[0] ?? localPrefs.defaultPostLanguage;
    error = null;
    imageError = null;
    linkError = null;
    linkCard = null;
    linkUrl = "";
    linkPanelOpen = false;
    clearVideo();
    clearImages();
    const savedImages = (stored.images ?? []).slice(0, maxImages);
    if (savedImages.length === 0) {
      restoring = false;
      return;
    }
    void restoreImages(savedImages, seq);
  }

  async function restoreImages(savedImages: StoredDraftImage[], seq: number) {
    const restored: DraftImage[] = [];
    for (const [index, saved] of savedImages.entries()) {
      try {
        const blob = await (await fetch(saved.dataUrl)).blob();
        const ext = saved.mimeType.split("/")[1] ?? "img";
        const file = new File([blob], `draft-${index}.${ext}`, {
          type: saved.mimeType,
        });
        const url = URL.createObjectURL(file);
        restored.push({
          id: `img-restore-${seq}-${index}`,
          file,
          url,
          dataUrl: saved.dataUrl,
          mimeType: saved.mimeType,
          alt: saved.alt ?? "",
          width: saved.width,
          height: saved.height,
        });
      } catch {
        // Skip an unreadable stored image rather than losing the whole draft.
      }
    }
    if (seq !== restoreSeq) {
      for (const image of restored) URL.revokeObjectURL(image.url);
      return;
    }
    images = restored;
    restoring = false;
  }

  function saveCurrentDraft(): void {
    const did = draftAccount;
    if (!did || !draftId || restoring) return;
    const snap = snapshotDraft();
    if (!hasDraftContent(snap)) {
      removeDraft(did, draftId);
      return;
    }
    upsertDraft(did, draftId, snap);
  }

  function openDraftEntry(entry: DraftEntry): void {
    if (entry.id === draftId) return;
    saveCurrentDraft();
    applyDraft(entry);
  }

  function deleteDraftEntry(id: string): void {
    const did = draftAccount;
    if (!did) return;
    const wasCurrent = id === draftId;
    removeDraft(did, id);
    if (wasCurrent) applyDraft(null);
  }

  function startNewDraft(): void {
    saveCurrentDraft();
    applyDraft(null);
  }

  function scheduleCurrent(dueAt: number): void {
    const did = draftAccount;
    if (!did || mode !== "new") return;
    const snap = snapshotDraft();
    if (!hasDraftContent(snap)) return;
    if (!addScheduledPost(snap, dueAt)) return;
    if (draftId) removeDraft(did, draftId);
    applyDraft(null);
  }

  function measureImage(url: string): Promise<{ width?: number; height?: number }> {
    return new Promise((resolve) => {
      const img = new Image();
      img.onload = () =>
        resolve({ width: img.naturalWidth, height: img.naturalHeight });
      img.onerror = () => resolve({});
      img.src = url;
    });
  }

  async function onFiles(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const files = Array.from(input.files ?? []);
    input.value = "";
    imageError = null;
    for (const file of files) {
      if (images.length >= maxImages) break;
      if (!allowedImageTypes.includes(file.type)) {
        imageError = t("compose.unsupportedImage");
        continue;
      }
      if (file.size > maxImageBytes) {
        imageError = t("compose.imageTooLarge");
        continue;
      }
      if (!(await isValidImageFile(file))) {
        imageError = t("compose.unsupportedImage");
        continue;
      }
      const url = URL.createObjectURL(file);
      const [dims, dataUrl] = await Promise.all([
        measureImage(url),
        readFileDataUrl(file),
      ]);
      imageSeq += 1;
      images = [
        ...images,
        {
          id: `img-${imageSeq}`,
          file,
          url,
          dataUrl,
          mimeType: file.type,
          alt: "",
          ...dims,
        },
      ];
    }
  }

  function removeImage(id: string) {
    const found = images.find((image) => image.id === id);
    if (found) URL.revokeObjectURL(found.url);
    images = images.filter((image) => image.id !== id);
  }

  function setAlt(id: string, value: string) {
    const found = images.find((image) => image.id === id);
    if (found) found.alt = value;
  }

  function setVideoAlt(value: string): void {
    if (video) video.alt = value;
  }

  function measureVideo(url: string): Promise<{ width?: number; height?: number }> {
    return new Promise((resolve) => {
      const element = document.createElement("video");
      element.preload = "metadata";
      element.onloadedmetadata = () =>
        resolve({
          width: element.videoWidth > 0 ? element.videoWidth : undefined,
          height: element.videoHeight > 0 ? element.videoHeight : undefined,
        });
      element.onerror = () => resolve({});
      element.src = url;
    });
  }

  async function onVideoFile(event: Event): Promise<void> {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    imageError = null;
    if (!file) return;
    if (!allowedVideoTypes.includes(file.type)) {
      imageError = t("compose.unsupportedVideo");
      return;
    }
    if (file.size > maxVideoBytes) {
      imageError = t("compose.videoTooLarge");
      return;
    }
    if (!(await isValidMp4File(file))) {
      imageError = t("compose.unsupportedVideo");
      return;
    }
    clearVideo();
    const url = URL.createObjectURL(file);
    const dims = await measureVideo(url);
    video = { file, url, alt: "", ...dims };
  }

  async function loadLinkCard(): Promise<void> {
    if (linkLoading || !linkUrl.trim()) return;
    linkLoading = true;
    linkError = null;
    try {
      linkCard = await fetchLinkCard(linkUrl.trim());
    } catch (error) {
      linkError = t("compose.linkFetchError", {
        detail: toAppError(error, "compose").detail ?? "",
      });
    } finally {
      linkLoading = false;
    }
  }

  async function insertLinkUrl(url: string): Promise<void> {
    const element = textInput;
    const start = element?.selectionStart ?? draft.length;
    const end = element?.selectionEnd ?? draft.length;
    const inserted = insertLinkText(draft, start, end, url);
    if (!inserted || [...inserted.text].length > maxLength) return;
    draft = inserted.text;
    linkUrl = "";
    linkError = null;
    linkPanelOpen = false;
    await tick();
    textInput?.focus();
    textInput?.setSelectionRange(inserted.cursor, inserted.cursor);
  }

  function removeLinkCard(): void {
    linkCard = null;
    linkUrl = "";
    linkError = null;
    linkPanelOpen = false;
  }

  function readFileDataUrl(file: File): Promise<string> {
    return new Promise((resolve, reject) => {
      const reader = new FileReader();
      reader.onload = () => {
        resolve(typeof reader.result === "string" ? reader.result : "");
      };
      reader.onerror = () => reject(reader.error ?? new Error("read failed"));
      reader.readAsDataURL(file);
    });
  }

  async function fileToBase64(file: File): Promise<string> {
    const result = await readFileDataUrl(file);
    const comma = result.indexOf(",");
    return comma >= 0 ? result.slice(comma + 1) : result;
  }

  function closeMentions(): void {
    mentionStart = null;
    mentionQuery = "";
    mentionSuggestions = [];
    mentionIndex = 0;
    mentionLoading = false;
    if (mentionTimer) {
      clearTimeout(mentionTimer);
      mentionTimer = null;
    }
    mentionRequest += 1;
  }

  function updateMentionFromInput(element: HTMLTextAreaElement): void {
    const cursor = element.selectionStart ?? element.value.length;
    const before = element.value.slice(0, cursor);
    const match = before.match(/(?:^|\s)@([A-Za-z0-9._-]*)$/);
    if (!match) {
      closeMentions();
      return;
    }
    const query = match[1] ?? "";
    mentionStart = cursor - query.length - 1;
    mentionQuery = query;
    if (!isTauriRuntime() || auth.status !== "ready" || query.length === 0) {
      mentionSuggestions = [];
      mentionLoading = false;
      return;
    }
    mentionLoading = true;
    if (mentionTimer) clearTimeout(mentionTimer);
    const request = ++mentionRequest;
    mentionTimer = setTimeout(() => {
      void (async () => {
        try {
          const page = await searchActors(query, null);
          if (request !== mentionRequest) return;
          mentionSuggestions = page.actors.slice(0, 6);
          mentionIndex = 0;
        } catch {
          if (request === mentionRequest) mentionSuggestions = [];
        } finally {
          if (request === mentionRequest) mentionLoading = false;
        }
      })();
    }, 180);
  }

  function insertMention(actor: ActorResult): void {
    if (mentionStart === null) return;
    const element = textInput;
    const cursor = element?.selectionStart ?? draft.length;
    const replacement = `@${actor.handle} `;
    const next =
      draft.slice(0, mentionStart) + replacement + draft.slice(cursor);
    if ([...next].length > maxLength) return;
    const position = mentionStart + replacement.length;
    draft = next;
    closeMentions();
    void tick().then(() => {
      textInput?.focus();
      textInput?.setSelectionRange(position, position);
    });
  }

  function handleMentionKeydown(event: KeyboardEvent): void {
    if (mentionStart === null || mentionSuggestions.length === 0) return;
    if (event.key === "ArrowDown") {
      event.preventDefault();
      mentionIndex = (mentionIndex + 1) % mentionSuggestions.length;
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      mentionIndex =
        (mentionIndex - 1 + mentionSuggestions.length) %
        mentionSuggestions.length;
    } else if (event.key === "Enter") {
      const actor = mentionSuggestions[mentionIndex];
      if (actor) {
        event.preventDefault();
        insertMention(actor);
      }
    } else if (event.key === "Escape") {
      event.preventDefault();
      closeMentions();
    }
  }

  async function insertAtCursor(value: string) {
    const element = textInput;
    const start = element?.selectionStart ?? draft.length;
    const end = element?.selectionEnd ?? draft.length;
    const next = draft.slice(0, start) + value + draft.slice(end);
    if ([...next].length > maxLength) return;
    draft = next;
    await tick();
    textInput?.focus();
    const position = start + value.length;
    textInput?.setSelectionRange(position, position);
  }

  function setPollOption(index: number, value: string) {
    pollOptions = pollOptions.map((option, current) =>
      current === index ? { ...option, value } : option,
    );
  }

  function addPollOption() {
    if (pollOptions.length < POLL_MAX_OPTIONS) {
      pollOptions = [...pollOptions, createPollOption()];
    }
  }

  function removePollOption(index: number) {
    if (pollOptions.length > 2) {
      pollOptions = pollOptions.filter((_, current) => current !== index);
    }
  }

  function toggleSelfLabel(value: string) {
    selfLabels = selfLabels.includes(value)
      ? selfLabels.filter((item) => item !== value)
      : [...selfLabels, value];
  }

  function addThreadDraft() {
    if (mode !== "new" || 1 + threadDrafts.length >= maxThreadPosts) return;
    threadSeq += 1;
    const id = threadSeq;
    threadDrafts = [...threadDrafts, { id, text: "" }];
    void tick().then(() => {
      document
        .querySelector<HTMLTextAreaElement>(`[data-thread-draft="${id}"]`)
        ?.focus();
    });
  }

  function updateThreadDraft(id: number, text: string) {
    threadDrafts = threadDrafts.map((item) =>
      item.id === id ? { ...item, text } : item,
    );
  }

  function removeThreadDraft(id: number) {
    threadDrafts = threadDrafts.filter((item) => item.id !== id);
  }

  function resetAfterPublish() {
    draft = "";
    clearImages();
    clearVideo();
    linkCard = null;
    linkUrl = "";
    linkPanelOpen = false;
    linkError = null;
    pollActive = false;
    pollOptions = [createPollOption(), createPollOption()];
    pollDuration = "1d";
    selfLabels = [];
    imageError = null;
  }

  function finishThread() {
    const did = draftAccount;
    if (did && draftId) removeDraft(did, draftId);
    threadRoot = null;
    threadParent = null;
    threadActive = false;
    threadDrafts = [];
    replyRestriction =
      settingsState.postInteraction?.replyRestriction ?? "everyone";
    allowQuotes = true;
    selfLabels = [];
    postLang = localPrefs.defaultPostLanguage;
    emojiOpen = false;
    gifOpen = false;
    draftId = newDraftId();
    onSubmitted?.();
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!canSubmit) return;
    submitting = true;
    error = null;
    try {
      const payloadImages: ComposeImage[] = await Promise.all(
        images.map(async (image) => ({
          data: await fileToBase64(image.file),
          mimeType: image.file.type,
          alt: image.alt,
          width: image.width,
          height: image.height,
        })),
      );
      const thread =
        threadRoot && threadParent
          ? { replyRoot: threadRoot, replyParent: threadParent }
          : {};
      const postSettings = showPostSettings
        ? {
            langs: postLang ? [postLang] : undefined,
            replyRestriction,
            allowQuotes,
            selfLabels: [...selfLabels],
          }
        : {};
      const poll = pollActive
        ? { options: trimmedPollOptions, duration: pollDuration }
        : undefined;
      const videoPayload = video
        ? {
            data: await fileToBase64(video.file),
            mimeType: video.file.type,
            alt: video.alt.trim(),
            width: video.width,
            height: video.height,
          }
        : undefined;
      const externalPayload = linkCard
        ? {
            uri: linkCard.uri,
            title: linkCard.title.trim(),
            description: linkCard.description.trim(),
            thumbUrl: linkCard.thumbUrl ?? null,
            associatedRefs: linkCard.associatedRefs ?? [],
          }
        : undefined;
      const extras = mode === "new" ? [...filledThreadPosts] : [];
      if (mode === "new" && extras.length > 0) {
        const first = await publishPost(draft, "new", null, {
          images: payloadImages,
          video: videoPayload,
          external: externalPayload,
          ...thread,
          poll,
          ...postSettings,
        });
        const root = threadRoot ?? first;
        threadRoot = root;
        threadParent = first;
        threadActive = true;
        resetAfterPublish();
        let parent = first;
        let index = 0;
        while (index < extras.length) {
          const nextText = extras[index]!;
          draft = nextText;
          threadDrafts = extras.slice(index + 1).map((text) => {
            threadSeq += 1;
            return { id: threadSeq, text };
          });
          const next = await publishPost(nextText, "new", null, {
            replyRoot: root,
            replyParent: parent,
            ...postSettings,
          });
          parent = next;
          threadRoot = root;
          threadParent = parent;
          index += 1;
        }
        draft = "";
        threadDrafts = [];
        return;
      }
      const created = await publishPost(draft, mode, target, {
        images: payloadImages,
        video: videoPayload,
        external: externalPayload,
        ...thread,
        poll,
        ...postSettings,
      });
      resetAfterPublish();
      if (mode === "new") {
        threadRoot = threadRoot ?? created;
        threadParent = created;
        threadActive = true;
      } else {
        onSubmitted?.();
      }
    } catch (submitError) {
      error = toAppError(submitError, "compose");
    } finally {
      submitting = false;
    }
  }

  async function splitThread() {
    if (!canSplit) return;
    const chunks = splitThreadText(draft, maxLength);
    if (chunks.length < 2) return;
    submitting = true;
    error = null;
    try {
      let root = threadRoot;
      let parent = threadParent;
      for (const [index, chunk] of chunks.entries()) {
        const appliesSettings = showPostSettings && index === 0;
        const created = await publishPost(chunk, "new", null, {
          ...(root && parent ? { replyRoot: root, replyParent: parent } : {}),
          ...(appliesSettings
            ? {
                langs: postLang ? [postLang] : undefined,
                replyRestriction,
                allowQuotes,
                selfLabels,
              }
            : {}),
        });
        root = root ?? created;
        parent = created;
      }
      draft = "";
      images = [];
      threadRoot = root;
      threadParent = parent;
      threadActive = true;
      selfLabels = [];
      imageError = null;
    } catch (splitError) {
      error = toAppError(splitError, "compose");
    } finally {
      submitting = false;
    }
  }
</script>

{#snippet charRing(count: number)}
  {@const remaining = maxLength - count}
  {@const ratio = Math.max(0, Math.min(1, remaining / maxLength))}
  {@const circumference = 2 * Math.PI * 14}
  {@const label =
    remaining >= 0
      ? t("compose.charsRemaining", { count: remaining })
      : t("compose.charsOver", { count: Math.abs(remaining) })}
  <span
    role="progressbar"
    aria-valuemin={0}
    aria-valuemax={maxLength}
    aria-valuenow={Math.max(0, Math.min(maxLength, remaining))}
    aria-label={label}
    title={label}
    class={cn(
      "relative grid size-8 shrink-0 place-items-center",
      remaining <= 20 ? "text-danger" : "text-brand",
    )}
  >
    <svg
      viewBox="0 0 36 36"
      class="absolute inset-0 size-full -rotate-90"
      aria-hidden="true"
    >
      <circle
        cx="18"
        cy="18"
        r="14"
        fill="none"
        stroke="currentColor"
        stroke-opacity="0.18"
        stroke-width="3"
      />
      <circle
        cx="18"
        cy="18"
        r="14"
        fill="none"
        stroke="currentColor"
        stroke-width="3"
        stroke-linecap="round"
        stroke-dasharray={circumference}
        stroke-dashoffset={circumference * (1 - ratio)}
      />
    </svg>
    <span
      class="relative font-mono text-[10px] font-medium leading-none tabular-nums"
    >
      {remaining}
    </span>
  </span>
{/snippet}

{#snippet body()}
  <form onsubmit={submit} class="flex min-h-0 min-w-0 flex-1 gap-3">
    <Avatar class="size-9 shrink-0">
      <AvatarFallback class="bg-brand-soft text-xs font-medium text-brand">
        {accountInitial}
      </AvatarFallback>
    </Avatar>
    <div
      class={cn(
        "min-w-0 flex-1",
        fill && "flex min-h-0 flex-col overflow-y-auto pr-1",
      )}
    >
      {#if threadActive}
        <div
          class="mb-2 flex items-center justify-between gap-2 rounded-lg border border-line bg-panel-2/50 px-3 py-1.5 text-xs text-ink-muted"
        >
          <span>{t("compose.threadPosted")}</span>
          <Button
            type="button"
            variant="ghost"
            size="sm"
            onclick={finishThread}
            class="h-7 rounded-md px-2 text-xs"
          >
            {t("compose.threadDone")}
          </Button>
        </div>
      {/if}
      {#if contextLabel}
        <p class="mb-1.5 truncate text-xs text-ink-faint">{contextLabel}</p>
      {/if}
      {#if target && (mode === "reply" || mode === "quote")}
        <div class="mb-2 rounded-lg border border-line bg-panel-2/50 px-3 py-2">
          <div class="flex min-w-0 items-center gap-2">
            <PostAvatar author={target.author} class="size-5 text-xs" />
            <span class="truncate text-xs font-medium">
              {target.author.name}
            </span>
            <span class="min-w-0 truncate text-xs text-ink-faint">
              @{target.author.handle}
            </span>
          </div>
          {#if target.text}
            <p
              class="mt-1 line-clamp-3 whitespace-pre-wrap text-xs leading-relaxed text-ink-muted"
            >
              {target.text}
            </p>
          {/if}
        </div>
      {/if}
      <Textarea
        bind:ref={textInput}
        bind:value={draft}
        rows={2}
        disabled={submitting}
        placeholder={t("compose.placeholder")}
        aria-label={t("compose.placeholder")}
        oninput={(event) => updateMentionFromInput(event.currentTarget)}
        onkeydown={handleMentionKeydown}
        class={cn(
          "min-h-0 resize-none border-0 bg-transparent px-0 py-0 text-sm leading-relaxed text-ink placeholder:text-ink-faint focus-visible:border-transparent focus-visible:ring-0 disabled:opacity-60",
          fill && "min-h-24 flex-1",
        )}
      ></Textarea>
      {#if mentionStart !== null && (mentionLoading || mentionSuggestions.length > 0)}
        <div
          class="mt-1 rounded-lg border border-line bg-panel p-1 shadow-sm"
          role="listbox"
          aria-label={t("compose.mentions")}
        >
          {#if mentionLoading && mentionSuggestions.length === 0}
            <div class="flex items-center gap-2 px-2 py-1.5 text-xs text-ink-faint">
              <Spinner class="size-3.5 animate-spin" />
              {t("timeline.loading")}
            </div>
          {:else}
            {#each mentionSuggestions as actor, index (actor.did)}
              <button
                type="button"
                role="option"
                aria-selected={index === mentionIndex}
                onmousedown={(event) => event.preventDefault()}
                onclick={() => insertMention(actor)}
                class={cn(
                  "flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-xs",
                  index === mentionIndex
                    ? "bg-panel-2 text-ink"
                    : "text-ink-muted hover:bg-panel-2 hover:text-ink",
                )}
              >
                {#if actor.avatar}
                  <img
                    src={actor.avatar}
                    alt=""
                    class="size-5 shrink-0 rounded-full object-cover"
                  />
                {:else}
                  <span
                    class="grid size-5 shrink-0 place-items-center rounded-full bg-brand-soft text-[10px] font-medium text-brand"
                  >
                    {[...(actor.displayName?.trim() || actor.handle)][0]?.toUpperCase() ||
                      "U"}
                  </span>
                {/if}
                <span class="truncate font-medium">
                  {actor.displayName?.trim() || actor.handle}
                </span>
                <span class="truncate text-ink-faint">@{actor.handle}</span>
              </button>
            {/each}
          {/if}
        </div>
      {/if}
      {#if mode === "new"}
        {#if threadDrafts.length > 0}
          <div class="mt-2 flex flex-col gap-2">
            {#each threadDrafts as item, index (item.id)}
              <div
                class="rounded-lg border border-line bg-panel-2/30 p-2"
              >
                <div class="mb-1 flex items-center justify-between gap-2">
                  <span class="text-[11px] font-medium text-ink-faint">
                    {t("compose.threadPostLabel", { index: index + 2 })}
                  </span>
                  <div class="flex items-center gap-1.5">
                    {@render charRing([...item.text].length)}
                    <Button
                      type="button"
                      variant="ghost"
                      size="icon-sm"
                      onclick={() => removeThreadDraft(item.id)}
                      disabled={submitting}
                      aria-label={t("compose.removeThreadPost")}
                      title={t("compose.removeThreadPost")}
                      class="size-7 rounded-md text-ink-faint hover:bg-panel-2 hover:text-ink"
                    >
                      <X />
                    </Button>
                  </div>
                </div>
                <Textarea
                  value={item.text}
                  oninput={(event) =>
                    updateThreadDraft(item.id, event.currentTarget.value)}
                  data-thread-draft={item.id}
                  rows={2}
                  disabled={submitting}
                  placeholder={t("compose.threadPlaceholder")}
                  aria-label={t("compose.threadPostLabel", {
                    index: index + 2,
                  })}
                  class="min-h-16 resize-none border-0 bg-transparent px-0 py-0 text-sm leading-relaxed text-ink placeholder:text-ink-faint focus-visible:border-transparent focus-visible:ring-0 disabled:opacity-60"
                ></Textarea>
              </div>
            {/each}
          </div>
        {/if}
        <div class="mt-2 flex items-center">
          <Button
            type="button"
            variant="ghost"
            size="sm"
            disabled={submitting || 1 + threadDrafts.length >= maxThreadPosts}
            onclick={addThreadDraft}
            aria-label={t("compose.addThreadPost")}
            class="h-7 gap-1 rounded-md px-2 text-xs text-ink-muted hover:bg-panel-2 hover:text-ink"
          >
            <Plus class="size-3.5" />
            {t("compose.addThreadPost")}
          </Button>
        </div>
      {/if}
      {#if pollActive}
        <div
          class="mt-2 flex flex-col gap-2 rounded-lg border border-line bg-panel-2/40 p-3"
        >
          {#each pollOptions as option, index (option.id)}
            <div class="flex items-center gap-2">
              <Input
                value={option.value}
                oninput={(event) =>
                  setPollOption(index, event.currentTarget.value)}
                maxlength={25}
                disabled={submitting}
                placeholder={t("compose.pollOption", { index: index + 1 })}
                aria-label={t("compose.pollOption", { index: index + 1 })}
                class="h-8 min-w-0 flex-1 rounded-md text-sm"
              />
              {#if pollOptions.length > 2}
                <Button
                  type="button"
                  variant="ghost"
                  size="icon-sm"
                  onclick={() => removePollOption(index)}
                  disabled={submitting}
                  aria-label={t("compose.pollRemoveOption", {
                    index: index + 1,
                  })}
                  title={t("compose.pollRemoveOption", { index: index + 1 })}
                >
                  <X />
                </Button>
              {/if}
            </div>
          {/each}
          <div class="flex items-center justify-between gap-2">
            {#if pollOptions.length < POLL_MAX_OPTIONS}
              <Button
                type="button"
                variant="ghost"
                size="sm"
                disabled={submitting}
                onclick={addPollOption}
                class="h-7 gap-1.5 rounded-md px-2 text-xs text-ink-muted hover:text-ink"
              >
                <Plus data-icon="inline-start" />
                {t("compose.pollAddOption")}
              </Button>
            {:else}
              <span></span>
            {/if}
            <label class="flex items-center gap-2 text-xs text-ink-muted">
              <span>{t("compose.pollDuration")}</span>
              <Select.Root
                type="single"
                value={pollDuration}
                items={pollDurationItems}
                onValueChange={(value) =>
                  (pollDuration = value as PollDuration)}
                disabled={submitting}
              >
                <Select.Trigger
                  size="sm"
                  class="w-36"
                  aria-label={t("compose.pollDuration")}
                >
                  <Select.Value />
                </Select.Trigger>
                <Select.Content>
                  <Select.Group>
                    {#each POLL_DURATIONS as duration (duration.id)}
                      <Select.Item
                        value={duration.id}
                        label={t(duration.labelKey)}
                      >
                        {t(duration.labelKey)}
                      </Select.Item>
                    {/each}
                  </Select.Group>
                </Select.Content>
              </Select.Root>
            </label>
          </div>
          {#if pollInvalid}
            <p class="text-xs leading-relaxed text-danger">
              {t("compose.pollNeedsOptions")}
            </p>
          {/if}
          {#if pollConflict}
            <p class="text-xs leading-relaxed text-danger">
              {t("compose.pollImagesConflict")}
            </p>
          {/if}
        </div>
      {/if}
      {#if emojiOpen}
        <div class="mt-2">
          <EmojiPicker onpick={(emoji) => void insertAtCursor(emoji)} />
        </div>
      {/if}
      {#if gifOpen}
        <div class="mt-2">
          <GifPicker
            onpick={(url) => {
              void insertAtCursor(url);
              gifOpen = false;
            }}
          />
        </div>
      {/if}
      {#if linkPanelOpen || linkCard}
        <div
          class="mt-2 flex flex-col gap-2 rounded-lg border border-line bg-panel-2/40 p-3"
        >
          {#if linkCard}
            {@const linkUri = linkCard.uri}
            <div class="flex items-start gap-3">
              {#if linkCard.thumbUrl}
                <img
                  src={linkCard.thumbUrl}
                  alt=""
                  class="h-16 w-24 shrink-0 rounded-md border border-line object-cover"
                />
              {/if}
              <div class="flex min-w-0 flex-1 flex-col gap-1">
                <Input
                  value={linkCard.title}
                  oninput={(event) => {
                    if (linkCard) linkCard.title = event.currentTarget.value;
                  }}
                  placeholder={t("compose.linkTitle")}
                  aria-label={t("compose.linkTitle")}
                  disabled={submitting}
                  class="h-8 rounded-md text-xs"
                />
                <Input
                  value={linkCard.description}
                  oninput={(event) => {
                    if (linkCard)
                      linkCard.description = event.currentTarget.value;
                  }}
                  placeholder={t("compose.linkDescription")}
                  aria-label={t("compose.linkDescription")}
                  disabled={submitting}
                  class="h-8 rounded-md text-xs"
                />
                <span class="truncate text-[11px] text-ink-faint">
                  {linkCard.uri}
                </span>
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  disabled={submitting}
                  onclick={() => void insertLinkUrl(linkUri)}
                  class="mt-0.5 h-7 w-fit shrink-0 rounded-md px-2 text-xs"
                >
                  {t("compose.linkInsert")}
                </Button>
              </div>
              <Button
                type="button"
                variant="ghost"
                size="icon-sm"
                onclick={removeLinkCard}
                disabled={submitting}
                aria-label={t("compose.removeLink")}
                title={t("compose.removeLink")}
              >
                <X />
              </Button>
            </div>
          {:else}
            <div class="flex flex-wrap items-center gap-2">
              <Input
                bind:value={linkUrl}
                placeholder={t("compose.linkUrlPlaceholder")}
                aria-label={t("compose.linkUrlPlaceholder")}
                disabled={linkLoading}
                class="h-8 min-w-40 flex-1 rounded-md text-xs"
              />
              <Button
                type="button"
                variant="outline"
                size="sm"
                disabled={linkLoading || !linkUrl.trim()}
                onclick={() => void loadLinkCard()}
                class="h-8 shrink-0 rounded-md px-3 text-xs"
              >
                {#if linkLoading}
                  <Spinner class="animate-spin" />
                {/if}
                {t("compose.linkLoad")}
              </Button>
              <Button
                type="button"
                variant="default"
                size="sm"
                disabled={linkLoading || !linkUrl.trim()}
                onclick={() => void insertLinkUrl(linkUrl)}
                class="h-8 shrink-0 rounded-md px-3 text-xs"
              >
                {t("compose.linkInsert")}
              </Button>
              <Button
                type="button"
                variant="ghost"
                size="icon-sm"
                onclick={() => {
                  linkPanelOpen = false;
                  linkError = null;
                }}
                aria-label={t("common.close")}
                title={t("common.close")}
              >
                <X />
              </Button>
            </div>
          {/if}
          {#if linkError}
            <p class="text-xs leading-relaxed text-danger">{linkError}</p>
          {/if}
        </div>
      {/if}
      {#if video}
        <div class="mt-2 rounded-lg border border-line bg-panel-2/40 p-1.5">
          <div class="relative overflow-hidden rounded-md bg-black">
            <video
              src={video.url}
              controls
              muted
              playsinline
              class="max-h-64 w-full object-contain"
            ></video>
            <Button
              type="button"
              variant="ghost"
              size="icon-sm"
              onclick={clearVideo}
              disabled={submitting}
              aria-label={t("compose.removeVideo")}
              title={t("compose.removeVideo")}
              class="absolute right-1 top-1 bg-panel/90"
            >
              <X />
            </Button>
          </div>
          <Input
            type="text"
            value={video.alt}
            oninput={(event) => setVideoAlt(event.currentTarget.value)}
            maxlength={1000}
            disabled={submitting}
            placeholder={t("compose.addAlt")}
            aria-label={t("compose.addAlt")}
            class="mt-1 h-7 w-full text-xs"
          />
        </div>
      {/if}
      {#if images.length > 0}
        <div class="mt-2 grid grid-cols-2 gap-2">
          {#each images as image (image.id)}
            <div class="rounded-lg border border-line bg-panel-2/40 p-1.5">
              <div class="relative overflow-hidden rounded-md">
                <img
                  src={image.url}
                  alt={image.alt}
                  class="h-24 w-full object-cover"
                />
                <Button
                  type="button"
                  variant="ghost"
                  size="icon-sm"
                  onclick={() => removeImage(image.id)}
                  disabled={submitting}
                  aria-label={t("compose.removeImage")}
                  title={t("compose.removeImage")}
                  class="absolute right-1 top-1 bg-panel/90"
                >
                  <X />
                </Button>
              </div>
              <Input
                type="text"
                value={image.alt}
                oninput={(event) =>
                  setAlt(image.id, event.currentTarget.value)}
                maxlength={1000}
                disabled={submitting}
                placeholder={t("compose.addAlt")}
                aria-label={t("compose.addAlt")}
                class="mt-1 h-7 w-full text-xs"
              />
            </div>
          {/each}
        </div>
      {/if}
      {#if altMissing}
        <p
          class={cn(
            "mt-1 text-xs leading-relaxed",
            localPrefs.requireAltText ? "text-danger" : "text-ink-faint",
          )}
        >
          {t("compose.altMissing")}
        </p>
      {/if}
      {#if imageError}
        <p class="mt-1 text-xs leading-relaxed text-danger">{imageError}</p>
      {/if}
      {#if error}
        <p class="mt-1 text-xs leading-relaxed text-danger">
          {errorText("compose.error", error)}
        </p>
      {/if}
      {#if showPostSettings}
        <div
          class="mt-3 flex flex-wrap items-center gap-x-4 gap-y-2 rounded-lg border border-line bg-panel-2/40 px-3 py-2 text-xs text-ink-muted"
        >
          <label class="flex items-center gap-2">
            <span>{t("compose.replyRestriction")}</span>
            <Select.Root
              type="single"
              value={replyRestriction}
              items={replyRestrictionItems}
              onValueChange={(value) =>
                (replyRestriction = value as ReplyRestriction)}
              disabled={submitting}
            >
              <Select.Trigger
                size="sm"
                class="w-56"
                aria-label={t("compose.replyRestriction")}
              >
                <Select.Value />
              </Select.Trigger>
              <Select.Content>
                <Select.Group>
                  {#each REPLY_RESTRICTIONS as option (option.id)}
                    <Select.Item value={option.id} label={t(option.labelKey)}>
                      {t(option.labelKey)}
                    </Select.Item>
                  {/each}
                </Select.Group>
              </Select.Content>
            </Select.Root>
          </label>
          <label class="flex items-center gap-2">
            <span>{t("compose.allowQuotes")}</span>
            <Select.Root
              type="single"
              value={allowQuotes ? "true" : "false"}
              items={quoteRestrictionItems}
              onValueChange={(value) => (allowQuotes = value === "true")}
              disabled={submitting}
            >
              <Select.Trigger
                size="sm"
                class="w-32"
                aria-label={t("compose.allowQuotes")}
              >
                <Select.Value />
              </Select.Trigger>
              <Select.Content>
                <Select.Group>
                  {#each QUOTE_RESTRICTIONS as option (option.id)}
                    <Select.Item
                      value={String(option.id)}
                      label={t(option.labelKey)}
                    >
                      {t(option.labelKey)}
                    </Select.Item>
                  {/each}
                </Select.Group>
              </Select.Content>
            </Select.Root>
          </label>
          <label class="flex items-center gap-2">
            <span>{t("compose.language")}</span>
            <Select.Root
              type="single"
              value={postLang || "auto"}
              items={postLanguageItems}
              onValueChange={(value) =>
                (postLang = value === "auto" ? "" : value)}
              disabled={submitting}
            >
              <Select.Trigger
                size="sm"
                class="w-36"
                aria-label={t("compose.language")}
              >
                <Select.Value />
              </Select.Trigger>
              <Select.Content>
                <Select.Group>
                  {#each LANGUAGE_OPTIONS as option (option.id)}
                    <Select.Item
                      value={option.id || "auto"}
                      label={t(option.labelKey)}
                    >
                      {t(option.labelKey)}
                    </Select.Item>
                  {/each}
                </Select.Group>
              </Select.Content>
            </Select.Root>
          </label>
          <DropdownMenu.Root>
            <DropdownMenu.Trigger>
              {#snippet child({ props })}
                <Button
                  {...props}
                  type="button"
                  variant="outline"
                  size="sm"
                  disabled={submitting}
                  aria-label={t("compose.selfLabels")}
                  class={cn(
                    "h-8 gap-1.5 rounded-md px-2.5 text-xs font-normal",
                    selfLabels.length > 0
                      ? "border-brand/40 bg-brand-soft text-brand"
                      : "border-line text-ink-muted hover:bg-panel-2 hover:text-ink",
                  )}
                >
                  <Tags class="size-3.5" />
                  {t("compose.selfLabels")}
                  {#if selfLabels.length > 0}
                    <span class="font-mono text-[11px] tabular-nums">
                      {selfLabels.length}
                    </span>
                  {/if}
                </Button>
              {/snippet}
            </DropdownMenu.Trigger>
            <DropdownMenu.Content align="start" class="w-52">
              {#each SELF_LABEL_OPTIONS as option (option.id)}
                <DropdownMenu.CheckboxItem
                  checked={selfLabels.includes(option.id)}
                  disabled={submitting}
                  onCheckedChange={(checked) => {
                    const has = selfLabels.includes(option.id);
                    if (has !== checked) toggleSelfLabel(option.id);
                  }}
                >
                  {t(option.labelKey)}
                </DropdownMenu.CheckboxItem>
              {/each}
            </DropdownMenu.Content>
          </DropdownMenu.Root>
        </div>
      {/if}
      <div class="mt-3 flex flex-wrap items-center gap-1.5">
        <input
          bind:this={fileInput}
          type="file"
          accept="image/jpeg,image/png,image/webp"
          multiple
          class="hidden"
          onchange={onFiles}
        />
        <input
          bind:this={videoInput}
          type="file"
          accept="video/mp4"
          class="hidden"
          onchange={onVideoFile}
        />
        <Tooltip.Root>
          <Tooltip.Trigger>
            {#snippet child({ props })}
              <Button
                {...props}
                type="button"
                variant="ghost"
                size="icon-sm"
                disabled={submitting}
                onclick={() => {
                  emojiOpen = !emojiOpen;
                  gifOpen = false;
                }}
                aria-pressed={emojiOpen}
                aria-label={t("compose.emoji")}
                class={cn(
                  "size-8 rounded-lg hover:bg-panel-2",
                  emojiOpen
                    ? "bg-brand-soft text-brand hover:text-brand"
                    : "text-ink-faint hover:text-ink",
                )}
              >
                <SmilePlus />
              </Button>
            {/snippet}
          </Tooltip.Trigger>
          <Tooltip.Content>{t("compose.emoji")}</Tooltip.Content>
        </Tooltip.Root>
        <Tooltip.Root>
          <Tooltip.Trigger>
            {#snippet child({ props })}
              <Button
                {...props}
                type="button"
                variant="ghost"
                size="icon-sm"
                disabled={submitting}
                onclick={() => {
                  gifOpen = !gifOpen;
                  emojiOpen = false;
                }}
                aria-pressed={gifOpen}
                aria-label={t("compose.gif")}
                class={cn(
                  "size-8 rounded-lg hover:bg-panel-2",
                  gifOpen
                    ? "bg-brand-soft text-brand hover:text-brand"
                    : "text-ink-faint hover:text-ink",
                )}
              >
                <Film />
              </Button>
            {/snippet}
          </Tooltip.Trigger>
          <Tooltip.Content>{t("compose.gif")}</Tooltip.Content>
        </Tooltip.Root>
        <Tooltip.Root>
          <Tooltip.Trigger>
            {#snippet child({ props })}
              <Button
                {...props}
                type="button"
                variant="ghost"
                size="icon-sm"
                disabled={submitting ||
                  images.length > 0 ||
                  video !== null ||
                  pollActive}
                aria-pressed={linkPanelOpen || linkCard !== null}
                onclick={() => (linkPanelOpen = !linkPanelOpen)}
                aria-label={t("compose.link")}
                class={cn(
                  "size-8 rounded-lg hover:bg-panel-2",
                  linkPanelOpen || linkCard !== null
                    ? "bg-brand-soft text-brand hover:text-brand"
                    : "text-ink-faint hover:text-ink",
                )}
              >
                <LinkIcon />
              </Button>
            {/snippet}
          </Tooltip.Trigger>
          <Tooltip.Content>{t("compose.link")}</Tooltip.Content>
        </Tooltip.Root>
        <Tooltip.Root>
          <Tooltip.Trigger>
            {#snippet child({ props })}
              <Button
                {...props}
                type="button"
                variant="ghost"
                size="icon-sm"
                disabled={submitting ||
                  video !== null ||
                  images.length > 0 ||
                  pollActive ||
                  linkCard !== null}
                onclick={() => videoInput?.click()}
                aria-label={t("compose.addVideo")}
                class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
              >
                <Clapperboard />
              </Button>
            {/snippet}
          </Tooltip.Trigger>
          <Tooltip.Content>{t("compose.addVideo")}</Tooltip.Content>
        </Tooltip.Root>
        <Tooltip.Root>
          <Tooltip.Trigger>
            {#snippet child({ props })}
              <Button
                {...props}
                type="button"
                variant="ghost"
                size="icon-sm"
                disabled={submitting ||
                  images.length >= maxImages ||
                  pollActive ||
                  video !== null ||
                  linkCard !== null}
                onclick={() => fileInput?.click()}
                aria-label={t("compose.addImage")}
                class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
              >
                <ImagePlus />
              </Button>
            {/snippet}
          </Tooltip.Trigger>
          <Tooltip.Content>{t("compose.addImage")}</Tooltip.Content>
        </Tooltip.Root>
        <Tooltip.Root>
          <Tooltip.Trigger>
            {#snippet child({ props })}
              <Button
                {...props}
                type="button"
                variant="ghost"
                size="icon-sm"
                disabled={submitting || mediaSelected}
                onclick={() => (pollActive = !pollActive)}
                aria-pressed={pollActive}
                aria-label={t("compose.pollToggle")}
                class={cn(
                  "size-8 rounded-lg hover:bg-panel-2",
                  pollActive
                    ? "bg-brand-soft text-brand hover:text-brand"
                    : "text-ink-faint hover:text-ink",
                )}
              >
                <ListChecks />
              </Button>
            {/snippet}
          </Tooltip.Trigger>
          <Tooltip.Content>{t("compose.pollToggle")}</Tooltip.Content>
        </Tooltip.Root>
        {#if mode === "new"}
          <Tooltip.Root>
            <Tooltip.Trigger>
              {#snippet child({ props })}
                <Button
                  {...props}
                  type="button"
                  variant="ghost"
                  size="icon-sm"
                  disabled={submitting}
                  onclick={() => (draftsOpen = true)}
                  aria-label={t("compose.drafts")}
                  class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
                >
                  <FilePen />
                </Button>
              {/snippet}
            </Tooltip.Trigger>
            <Tooltip.Content>{t("compose.drafts")}</Tooltip.Content>
          </Tooltip.Root>
          <Tooltip.Root>
            <Tooltip.Trigger>
              {#snippet child({ props })}
                <Button
                  {...props}
                  type="button"
                  variant="ghost"
                  size="icon-sm"
                  disabled={submitting}
                  onclick={() => (scheduleOpen = true)}
                  aria-label={t("compose.schedule")}
                  class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
                >
                  <Clock />
                </Button>
              {/snippet}
            </Tooltip.Trigger>
            <Tooltip.Content>{t("compose.schedule")}</Tooltip.Content>
          </Tooltip.Root>
        {/if}
        <span class="shrink-0 whitespace-nowrap font-mono text-xs tabular-nums text-ink-faint">
          {images.length} / {maxImages}
        </span>
        <div class="ml-auto flex shrink-0 items-center gap-2.5">
          {#if mode === "new" && length > maxLength}
            <Button
              type="button"
              variant="outline"
              size="sm"
              disabled={!canSplit}
              onclick={() => void splitThread()}
              aria-label={t("compose.splitThread")}
              title={canSplit
                ? t("compose.splitThread")
                : t("compose.splitThreadUnavailable")}
              class="h-8 rounded-lg px-3 text-xs"
            >
              {t("compose.splitThread")}
            </Button>
          {/if}
          {@render charRing(length)}
          <Button
            type="submit"
            size="sm"
            disabled={!canSubmit}
            class="h-8 gap-1.5 rounded-lg px-4 text-sm font-medium"
          >
            {#if submitting}
              <Spinner class="animate-spin" />
            {/if}
            {mode === "quote" ? t("post.quote") : t("compose.submit")}
          </Button>
        </div>
      </div>
    </div>
  </form>
  {#if mode === "new"}
    <DraftsDialog
      bind:open={draftsOpen}
      items={draftsState.items}
      activeId={draftId}
      onOpenDraft={openDraftEntry}
      onDeleteDraft={deleteDraftEntry}
      onNewDraft={startNewDraft}
    />
    <ScheduleDialog bind:open={scheduleOpen} onSchedule={scheduleCurrent} />
  {/if}
{/snippet}

{#if framed}
  <Card class="gap-0 py-0 ring-line">
    <CardContent class="px-4 py-4">
      {@render body()}
    </CardContent>
  </Card>
{:else}
  {@render body()}
{/if}
