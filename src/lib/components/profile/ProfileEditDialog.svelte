<script lang="ts">
  import { Spinner } from "$lib/components/ui/spinner";
  import Plus from "@lucide/svelte/icons/plus";
  import X from "@lucide/svelte/icons/x";
  import ImageCropDialog, { type CroppedImage } from "./ImageCropDialog.svelte";
  import { updateProfile, updateProfileLinks } from "$lib/api/profile";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { Textarea } from "$lib/components/ui/textarea";
  import { refreshSession } from "$lib/state/auth.svelte";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { toAppError } from "$lib/domain/errors";
  import { isValidImageFile } from "$lib/domain/mediaValidation";
  import { cn } from "$lib/domain/utils";
  import { t } from "$lib/state/i18n.svelte";
  import type { ProfileSummary } from "$lib/domain/profileModel";

  interface PickedImage {
    data: string;
    mimeType: string;
    preview: string;
  }

  let {
    open = $bindable(false),
    profile,
    onSaved,
  }: {
    open?: boolean;
    profile: ProfileSummary | null;
    onSaved?: () => void;
  } = $props();

  const maxDisplayName = 64;
  const maxDescription = 2560;
  const maxPronouns = 100;
  const maxImageBytes = 1_000_000;
  const allowedImageTypes = ["image/jpeg", "image/png", "image/webp"];

  let displayName = $state("");
  let description = $state("");
  let pronouns = $state("");
  let avatarData = $state<PickedImage | null>(null);
  let bannerData = $state<PickedImage | null>(null);
  let avatarRemoved = $state(false);
  let bannerRemoved = $state(false);
  let avatarInput = $state<HTMLInputElement | null>(null);
  let bannerInput = $state<HTMLInputElement | null>(null);
  interface EditableLink {
    id: number;
    uri?: string | null;
    cid?: string | null;
    url: string;
    title: string;
  }
  let linkId = 0;
  function createLink(link: Omit<EditableLink, "id">): EditableLink {
    linkId += 1;
    return { ...link, id: linkId };
  }
  let links = $state<EditableLink[]>([]);
  let cropOpen = $state(false);
  let cropSrc = $state<string | null>(null);
  let cropTarget = $state<"avatar" | "banner">("avatar");
  let cropMime = $state("image/jpeg");
  let saving = $state(false);
  let error = $state("");

  $effect(() => {
    if (!open) return;
    const current = profile;
    displayName = current?.displayName ?? "";
    description = current?.description ?? "";
    pronouns = current?.pronouns ?? "";
    links = (current?.links ?? []).map((link) =>
      createLink({
        uri: link.uri,
        cid: link.cid,
        url: link.url,
        title: link.title ?? "",
      }),
    );
    avatarData = null;
    bannerData = null;
    avatarRemoved = false;
    bannerRemoved = false;
    saving = false;
    error = "";
  });

  const avatarPreview = $derived(
    avatarData?.preview ?? (avatarRemoved ? null : (profile?.avatar ?? null)),
  );
  const bannerPreview = $derived(
    bannerData?.preview ?? (bannerRemoved ? null : (profile?.banner ?? null)),
  );
  const nameLength = $derived([...displayName].length);
  const descriptionLength = $derived([...description].length);
  const pronounsLength = $derived([...pronouns].length);
  const canSave = $derived(
    !saving &&
      nameLength <= maxDisplayName &&
      descriptionLength <= maxDescription &&
      pronounsLength <= maxPronouns,
  );

  function readImage(file: File): Promise<PickedImage> {
    return new Promise((resolve, reject) => {
      const reader = new FileReader();
      reader.onload = () => {
        const preview =
          typeof reader.result === "string" ? reader.result : "";
        const comma = preview.indexOf(",");
        resolve({
          preview,
          data: comma >= 0 ? preview.slice(comma + 1) : preview,
          mimeType: file.type,
        });
      };
      reader.onerror = () => reject(reader.error ?? new Error("read failed"));
      reader.readAsDataURL(file);
    });
  }

  async function pickImage(kind: "avatar" | "banner", event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    error = "";
    if (!file) return;
    if (!allowedImageTypes.includes(file.type)) {
      error = t("compose.unsupportedImage");
      return;
    }
    if (file.size > maxImageBytes) {
      error = t("compose.imageTooLarge");
      return;
    }
    if (!(await isValidImageFile(file))) {
      error = t("compose.unsupportedImage");
      return;
    }
    try {
      const image = await readImage(file);
      cropTarget = kind;
      cropSrc = image.preview;
      cropMime = image.mimeType;
      cropOpen = true;
    } catch (readError) {
      error = t("profile.editError", {
        detail: toAppError(readError, "profile").detail ?? "",
      });
    }
  }

  function applyCrop(image: CroppedImage) {
    if (cropTarget === "avatar") {
      avatarData = image;
      avatarRemoved = false;
    } else {
      bannerData = image;
      bannerRemoved = false;
    }
  }

  function addLink() {
    if (links.length >= 10) return;
    links = [...links, createLink({ url: "", title: "" })];
  }

  function removeLink(index: number) {
    links = links.filter((_, current) => current !== index);
  }

  function setLinkUrl(index: number, value: string) {
    links = links.map((link, current) =>
      current === index ? { ...link, url: value } : link,
    );
  }

  function setLinkTitle(index: number, value: string) {
    links = links.map((link, current) =>
      current === index ? { ...link, title: value } : link,
    );
  }

  function removeAvatar() {
    avatarData = null;
    avatarRemoved = true;
  }

  function removeBanner() {
    bannerData = null;
    bannerRemoved = true;
  }

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (!canSave) return;
    saving = true;
    error = "";
    try {
      await updateProfile({
        displayName: displayName.trim(),
        description: description.trim(),
        pronouns: pronouns.trim(),
        avatar: avatarData
          ? { data: avatarData.data, mimeType: avatarData.mimeType }
          : null,
        banner: bannerData
          ? { data: bannerData.data, mimeType: bannerData.mimeType }
          : null,
        removeAvatar: avatarRemoved && !avatarData,
        removeBanner: bannerRemoved && !bannerData,
      });
      const cleanedLinks = links
        .map((link) => ({
          uri: link.uri ?? undefined,
          cid: link.cid ?? undefined,
          url: link.url.trim(),
          title: link.title.trim() || undefined,
        }))
        .filter((link) => link.url.length > 0);
      const originalLinks = (profile?.links ?? []).map((link) => ({
        url: link.url,
        title: link.title ?? undefined,
      }));
      const nextLinks = cleanedLinks.map((link) => ({
        url: link.url,
        title: link.title,
      }));
      if (JSON.stringify(originalLinks) !== JSON.stringify(nextLinks)) {
        await updateProfileLinks(cleanedLinks);
      }
      await refreshSession(true);
      open = false;
      onSaved?.();
    } catch (saveError) {
      error = t("profile.editError", {
        detail: toAppError(saveError, "profile").detail ?? "",
      });
    } finally {
      saving = false;
    }
  }
</script>

<Dialog.Root bind:open>
  <Dialog.Content class={settingsDialogClass("medium")}>
    <Dialog.Header>
      <Dialog.Title>{t("profile.editTitle")}</Dialog.Title>
    </Dialog.Header>

    <form onsubmit={save} class="flex min-h-0 min-w-0 flex-1 flex-col gap-4">
      <div class="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto pr-1">
        <div class="grid gap-4 md:grid-cols-2">
          <section class="flex min-w-0 flex-col gap-2">
            <span class="text-xs font-medium text-ink-muted">
              {t("profile.bannerLabel")}
            </span>
            <div
              class="aspect-[740/247] w-full overflow-hidden rounded-lg border border-line bg-panel-2"
            >
              {#if bannerPreview}
                <img
                  src={bannerPreview}
                  alt=""
                  class="size-full object-cover"
                />
              {:else}
                <div
                  class="grid size-full place-items-center text-xs text-ink-faint"
                >
                  {t("profile.noBanner")}
                </div>
              {/if}
            </div>
            <div class="flex items-center gap-2">
              <input
                bind:this={bannerInput}
                type="file"
                accept="image/jpeg,image/png,image/webp"
                class="hidden"
                onchange={(event) => void pickImage("banner", event)}
              />
              <Button
                type="button"
                variant="outline"
                size="sm"
                disabled={saving}
                onclick={() => bannerInput?.click()}
                class="h-8 rounded-lg px-3 text-xs"
              >
                {t("profile.changeImage")}
              </Button>
              {#if bannerPreview}
                <Button
                  type="button"
                  variant="ghost"
                  size="sm"
                  disabled={saving}
                  onclick={removeBanner}
                  class="h-8 rounded-lg px-3 text-xs text-ink-muted hover:text-ink"
                >
                  {t("profile.removeImage")}
                </Button>
              {/if}
            </div>
          </section>

          <section class="flex min-w-0 flex-col gap-2">
            <span class="text-xs font-medium text-ink-muted">
              {t("profile.avatarLabel")}
            </span>
            <div class="flex items-center gap-3">
              <div
                class="size-20 shrink-0 overflow-hidden rounded-full border border-line bg-panel-2"
              >
                {#if avatarPreview}
                  <img
                    src={avatarPreview}
                    alt=""
                    class="size-full object-cover"
                  />
                {:else}
                  <div
                    class="grid size-full place-items-center text-xs text-ink-faint"
                  >
                    {t("profile.noAvatar")}
                  </div>
                {/if}
              </div>
              <div class="flex flex-col gap-1.5">
                <input
                  bind:this={avatarInput}
                  type="file"
                  accept="image/jpeg,image/png,image/webp"
                  class="hidden"
                  onchange={(event) => void pickImage("avatar", event)}
                />
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  disabled={saving}
                  onclick={() => avatarInput?.click()}
                  class="h-8 rounded-lg px-3 text-xs"
                >
                  {t("profile.changeImage")}
                </Button>
                {#if avatarPreview}
                  <Button
                    type="button"
                    variant="ghost"
                    size="sm"
                    disabled={saving}
                    onclick={removeAvatar}
                    class="h-8 rounded-lg px-3 text-xs text-ink-muted hover:text-ink"
                  >
                    {t("profile.removeImage")}
                  </Button>
                {/if}
              </div>
            </div>
          </section>
        </div>

        <label class="flex flex-col gap-1.5">
          <span class="text-xs font-medium text-ink-muted">
            {t("profile.displayNameLabel")}
          </span>
          <Input
            bind:value={displayName}
            maxlength={maxDisplayName}
            disabled={saving}
            class="h-9 rounded-lg"
          />
          <span
            class={cn(
              "self-end font-mono text-xs tabular-nums",
              nameLength > maxDisplayName ? "text-danger" : "text-ink-faint",
            )}
          >
            {nameLength} / {maxDisplayName}
          </span>
        </label>

        <label class="flex flex-col gap-1.5">
          <span class="text-xs font-medium text-ink-muted">
            {t("profile.pronounsLabel")}
          </span>
          <Input
            bind:value={pronouns}
            maxlength={maxPronouns}
            disabled={saving}
            class="h-9 rounded-lg"
          />
        </label>

        <label class="flex flex-col gap-1.5">
          <span class="text-xs font-medium text-ink-muted">
            {t("profile.descriptionLabel")}
          </span>
          <Textarea
            bind:value={description}
            rows={5}
            maxlength={maxDescription}
            disabled={saving}
            class="min-h-24 rounded-lg"
          />
          <span
            class={cn(
              "self-end font-mono text-xs tabular-nums",
              descriptionLength > maxDescription ? "text-danger" : "text-ink-faint",
            )}
          >
            {descriptionLength} / {maxDescription}
          </span>
        </label>

        <section class="flex flex-col gap-2">
          <div class="flex items-center justify-between">
            <span class="text-xs font-medium text-ink-muted">
              {t("profile.linksLabel")}
            </span>
            <Button
              type="button"
              variant="ghost"
              size="sm"
              disabled={saving || links.length >= 10}
              onclick={addLink}
              class="h-7 rounded-md px-2 text-xs text-ink-muted hover:text-ink"
            >
              <Plus data-icon="inline-start" />
              {t("profile.linkAdd")}
            </Button>
          </div>
          {#if links.length === 0}
            <p class="text-xs text-ink-faint">{t("profile.linksEmpty")}</p>
          {:else}
            {#each links as link, index (link.id)}
              <div class="flex items-start gap-2">
                <div class="flex min-w-0 flex-1 flex-col gap-1">
                  <Input
                    value={link.url}
                    oninput={(event) =>
                      setLinkUrl(index, event.currentTarget.value)}
                    placeholder={t("profile.linkUrlPlaceholder")}
                    aria-label={t("profile.linkUrl")}
                    disabled={saving}
                    class="h-8 rounded-lg text-xs"
                  />
                  <Input
                    value={link.title}
                    oninput={(event) =>
                      setLinkTitle(index, event.currentTarget.value)}
                    placeholder={t("profile.linkTitlePlaceholder")}
                    aria-label={t("profile.linkTitle")}
                    maxlength={30}
                    disabled={saving}
                    class="h-8 rounded-lg text-xs"
                  />
                </div>
                <Button
                  type="button"
                  variant="ghost"
                  size="icon-sm"
                  aria-label={t("profile.linkRemove")}
                  title={t("profile.linkRemove")}
                  disabled={saving}
                  onclick={() => removeLink(index)}
                  class="size-8 shrink-0 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
                >
                  <X />
                </Button>
              </div>
            {/each}
          {/if}
        </section>

        {#if error}
          <p class="text-xs leading-relaxed text-danger">{error}</p>
        {/if}
      </div>

      <Dialog.Footer>
        <Button
          type="button"
          variant="outline"
          size="sm"
          disabled={saving}
          onclick={() => (open = false)}
          class="h-8 rounded-lg px-3 text-sm font-medium"
        >
          {t("common.cancel")}
        </Button>
        <Button
          type="submit"
          size="sm"
          disabled={!canSave}
          class="h-8 gap-1.5 rounded-lg px-4 text-sm font-medium"
        >
          {#if saving}
            <Spinner class="animate-spin" />
          {/if}
          {t("profile.save")}
        </Button>
      </Dialog.Footer>
    </form>
  </Dialog.Content>
</Dialog.Root>

<ImageCropDialog
  bind:open={cropOpen}
  src={cropSrc}
  aspect={cropTarget === "avatar" ? "square" : "banner"}
  mimeType={cropMime}
  onApply={applyCrop}
/>
