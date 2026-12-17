<script lang="ts">
  import { onMount } from "svelte";
  import ExternalLink from "@lucide/svelte/icons/external-link";
  import Globe from "@lucide/svelte/icons/globe";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { Avatar, AvatarFallback, AvatarImage } from "$lib/components/ui/avatar";
  import { Button } from "$lib/components/ui/button";
  import {
    Card,
    CardContent,
    CardHeader,
    CardTitle,
  } from "$lib/components/ui/card";
  import { Input } from "$lib/components/ui/input";
  import { Separator } from "$lib/components/ui/separator";
  import {
    auth,
    initAuthListener,
    isTauriRuntime,
    signIn,
    signOut,
    verifyProfile,
  } from "$lib/auth.svelte";
  import { t } from "$lib/i18n.svelte";

  let handle = $state("");
  let tauri = $state(true);

  onMount(() => {
    tauri = isTauriRuntime();
    void initAuthListener();
  });

  const inProgress = $derived(
    auth.status === "starting" ||
      auth.status === "waiting" ||
      auth.status === "exchanging",
  );

  const profileName = $derived(
    auth.account?.displayName?.trim() || auth.account?.handle || "",
  );

  function shortDid(did: string): string {
    return did.length > 28 ? `${did.slice(0, 18)}…${did.slice(-6)}` : did;
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!handle.trim() || inProgress) return;
    await signIn(handle);
  }
</script>

<Card class="shrink-0 gap-0 py-0 ring-line">
  <CardHeader
    class="flex flex-row items-center justify-between gap-2 border-b border-line px-4 py-3"
  >
    <CardTitle class="text-sm">{t("login.title")}</CardTitle>
    {#if auth.status === "ready"}
      <span class="flex items-center gap-1.5 text-xs text-ink-muted">
        <span class="size-1.5 rounded-full bg-brand"></span>
        {t("login.connected")}
      </span>
    {:else if inProgress}
      <span class="text-xs text-ink-faint">{t("login.inProgress")}</span>
    {/if}
  </CardHeader>

  <CardContent class="px-4 py-4">
    {#if auth.status === "ready" && auth.account}
      <div class="flex items-start gap-3">
        <Avatar class="size-10">
          {#if auth.account.avatar}
            <AvatarImage src={auth.account.avatar} alt={profileName} />
          {/if}
          <AvatarFallback class="bg-brand-soft text-sm font-medium text-brand">
            {profileName.slice(0, 1).toUpperCase() || "U"}
          </AvatarFallback>
        </Avatar>
        <div class="min-w-0 flex-1">
          <div class="truncate text-sm font-medium">{profileName}</div>
          <div class="truncate text-xs text-ink-muted">
            @{auth.account.handle}
          </div>
          <div
            class="mt-1 truncate font-mono text-xs text-ink-faint"
            title={auth.account.did}
          >
            {shortDid(auth.account.did)}
          </div>
        </div>
      </div>

      {#if auth.account.description}
        <p class="mt-3 line-clamp-2 text-sm leading-relaxed text-ink-muted">
          {auth.account.description}
        </p>
      {/if}

      <Separator class="my-3 bg-line" />

      <div class="flex items-center gap-2">
        <Button
          variant="outline"
          size="sm"
          class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
          onclick={() => void verifyProfile()}
        >
          {t("login.refreshProfile")}
        </Button>
        <Button
          variant="ghost"
          size="sm"
          class="ml-auto h-8 rounded-lg px-2 text-sm text-ink-faint hover:text-danger"
          onclick={() => void signOut()}
        >
          {t("login.disconnect")}
        </Button>
      </div>
    {:else if inProgress}
      <div class="flex items-center gap-2.5 text-sm text-ink-muted">
        <LoaderCircle class="animate-spin text-brand" />
        {#if auth.status === "starting"}
          {t("login.starting")}
        {:else if auth.status === "waiting"}
          {t("login.waiting")}
        {:else}
          {t("login.exchanging")}
        {/if}
      </div>
      <Button
        variant="ghost"
        size="sm"
        class="mt-2 h-8 rounded-lg px-2 text-sm text-ink-faint hover:text-ink"
        onclick={() => void signOut()}
      >
        {t("login.cancel")}
      </Button>
    {:else}
      <form onsubmit={submit} class="flex flex-col gap-3">
        <label class="flex flex-col gap-1">
          <span class="text-xs text-ink-muted">{t("login.handleLabel")}</span>
          <span class="relative block">
            <Globe
              class="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 text-ink-faint"
            />
            <Input
              type="text"
              bind:value={handle}
              placeholder="handle.bsky.social"
              autocomplete="username"
              spellcheck="false"
              class="h-9 rounded-lg border-line bg-panel pl-9 text-sm text-ink placeholder:text-ink-faint focus-visible:border-brand/50 focus-visible:ring-brand/20"
            />
          </span>
        </label>
        <Button
          type="submit"
          disabled={!tauri || handle.trim().length === 0}
          class="h-9 w-full gap-2 rounded-lg text-sm font-medium"
        >
          <ExternalLink data-icon="inline-start" />
          {t("login.loginButton")}
        </Button>
      </form>
      <p class="mt-3 text-xs leading-relaxed text-ink-faint">
        {t("login.passwordNote")}
      </p>
      {#if !tauri}
        <p
          class="mt-2 rounded-lg border border-line bg-panel px-3 py-2 text-xs leading-relaxed text-ink-muted"
        >
          {t("login.browserPreviewPrefix")}
          {" "}
          <code class="font-mono">pnpm tauri dev</code>
          {" "}
          {t("login.browserPreviewSuffix")}
        </p>
      {/if}
    {/if}

    {#if auth.error}
      <p
        class="mt-3 rounded-lg border border-danger/25 bg-danger/8 px-3 py-2 text-xs leading-relaxed text-danger"
      >
        {t(`auth.error.${auth.error.code}`, {
          detail: auth.error.detail ?? "",
          command: "pnpm tauri dev",
        })}
      </p>
    {/if}
  </CardContent>
</Card>
