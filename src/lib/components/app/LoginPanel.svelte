<script lang="ts">
  import { onMount } from "svelte";
  import ExternalLink from "@lucide/svelte/icons/external-link";
  import Globe from "@lucide/svelte/icons/globe";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import UserPlus from "@lucide/svelte/icons/user-plus";
  import X from "@lucide/svelte/icons/x";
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
    accountList,
    auth,
    cancelAuthAttempt,
    isAuthInProgress,
    isTauriRuntime,
    loadAccounts,
    refreshSession,
    removeAccount,
    signIn,
    signInWithPassword,
    signOut,
    switchAccount,
  } from "$lib/state/auth.svelte";
  import type { AccountSummary } from "$lib/domain/authModel";
  import { t } from "$lib/state/i18n.svelte";

  let { plain = false }: { plain?: boolean } = $props();

  let tauri = $state(true);
  let showPassword = $state(false);
  let addingAccount = $state(false);
  let identifier = $state("");
  let password = $state("");

  let seenSelection = auth.selection;
  $effect(() => {
    const selection = auth.selection;
    if (selection !== seenSelection) {
      seenSelection = selection;
      addingAccount = false;
      showPassword = false;
    }
  });

  onMount(() => {
    tauri = isTauriRuntime();
    void loadAccounts();
  });

  const inProgress = $derived(isAuthInProgress());

  const profileName = $derived(
    auth.account?.displayName?.trim() || auth.account?.handle || "",
  );

  const accounts = $derived(accountList.items);

  function displayName(account: AccountSummary): string {
    return account.displayName?.trim() || account.handle;
  }

  function shortDid(did: string): string {
    return did.length > 28 ? `${did.slice(0, 18)}…${did.slice(-6)}` : did;
  }

  async function submitPassword(event: SubmitEvent) {
    event.preventDefault();
    if (!identifier.trim() || !password || inProgress) return;
    await signInWithPassword(identifier, password);
  }

  const status = $derived(
    auth.status === "ready"
      ? "connected"
      : inProgress
        ? "inProgress"
        : "idle",
  );
</script>

{#snippet statusLabel()}
  {#if status === "connected"}
    <span class="flex items-center gap-1.5 text-xs text-ink-muted">
      <span class="size-1.5 rounded-full bg-brand"></span>
      {t("login.connected")}
    </span>
  {:else if status === "inProgress"}
    <span class="text-xs text-ink-faint">{t("login.inProgress")}</span>
  {/if}
{/snippet}

{#snippet accountRow(account: AccountSummary)}
  {@const active = account.did === auth.account?.did}
  <div
    class="flex items-center gap-2 rounded-lg border px-2 py-1.5 {active
      ? 'border-line bg-panel-2'
      : 'border-transparent'}"
  >
    <Avatar class="size-7">
      {#if account.avatar}
        <AvatarImage src={account.avatar} alt={displayName(account)} />
      {/if}
      <AvatarFallback class="bg-brand-soft text-xs font-medium text-brand">
        {displayName(account).slice(0, 1).toUpperCase() || "U"}
      </AvatarFallback>
    </Avatar>
    <div class="min-w-0 flex-1 leading-tight">
      <div class="truncate text-xs font-medium">{displayName(account)}</div>
      <div class="truncate text-xs text-ink-faint">@{account.handle}</div>
    </div>
    {#if active}
      <span class="flex items-center gap-1 text-xs text-ink-muted">
        <span class="size-1.5 rounded-full bg-brand"></span>
        {t("login.connected")}
      </span>
    {:else}
      <Button
        variant="outline"
        size="sm"
        class="h-7 rounded-lg border-line px-2 text-xs text-ink-muted hover:text-ink"
        onclick={() => void switchAccount(account.did)}
      >
        {t("login.switchAccount")}
      </Button>
    {/if}
    <Button
      variant="ghost"
      size="icon-sm"
      aria-label={t("login.removeAccount")}
      title={t("login.removeAccount")}
      class="size-7 rounded-lg text-ink-faint hover:text-danger"
      onclick={() => void removeAccount(account.did)}
    >
      <X data-icon="inline-start" />
    </Button>
  </div>
{/snippet}

{#snippet signInOptions()}
  <Button
    type="button"
    disabled={!tauri}
    onclick={() => void signIn()}
    class="h-9 w-full gap-2 rounded-lg text-sm font-medium"
  >
    <ExternalLink data-icon="inline-start" />
    {t("login.loginButton")}
  </Button>
  <p class="mt-3 text-xs leading-relaxed text-ink-faint">
    {t("login.passwordNote")}
  </p>
  <div class="mt-4 border-t border-line pt-3">
    <Button
      type="button"
      variant="ghost"
      size="sm"
      class="h-8 rounded-lg px-2 text-xs text-ink-muted hover:text-ink"
      aria-expanded={showPassword}
      onclick={() => (showPassword = !showPassword)}
    >
      {showPassword
        ? t("login.appPasswordHide")
        : t("login.appPasswordToggle")}
    </Button>
    {#if showPassword}
      <form onsubmit={submitPassword} class="mt-2 flex flex-col gap-3">
        <label class="flex flex-col gap-1">
          <span class="text-xs text-ink-muted">
            {t("login.identifierLabel")}
          </span>
          <span class="relative block">
            <Globe
              class="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 text-ink-faint"
            />
            <Input
              type="text"
              bind:value={identifier}
              placeholder="handle.bsky.social"
              autocomplete="username"
              spellcheck="false"
              class="h-9 rounded-lg border-line bg-panel pl-9 text-sm text-ink placeholder:text-ink-faint focus-visible:border-brand/50 focus-visible:ring-brand/20"
            />
          </span>
        </label>
        <label class="flex flex-col gap-1">
          <span class="text-xs text-ink-muted">
            {t("login.appPasswordLabel")}
          </span>
          <Input
            type="password"
            bind:value={password}
            autocomplete="current-password"
            class="h-9 rounded-lg border-line bg-panel text-sm text-ink focus-visible:border-brand/50 focus-visible:ring-brand/20"
          />
        </label>
        <Button
          type="submit"
          disabled={!tauri || !identifier.trim() || !password}
          class="h-9 w-full gap-2 rounded-lg text-sm font-medium"
        >
          {t("login.appPasswordSubmit")}
        </Button>
      </form>
      <p class="mt-2 text-xs leading-relaxed text-ink-faint">
        {t("login.appPasswordNote")}
      </p>
    {/if}
  </div>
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
{/snippet}

{#snippet body()}
  {#if accounts.length > 0 && (!auth.account || accounts.length > 1)}
    <div class="mb-4 flex flex-col gap-1">
      {#each accounts as account (account.did)}
        {@render accountRow(account)}
      {/each}
    </div>
  {/if}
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

    <div class="flex flex-wrap items-center gap-2">
      <Button
        variant="outline"
        size="sm"
        class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
        onclick={() => void refreshSession()}
      >
        {t("login.refreshSession")}
      </Button>
      <Button
        variant="ghost"
        size="sm"
        class="h-8 gap-1.5 rounded-lg px-2 text-sm text-ink-muted hover:text-ink"
        aria-expanded={addingAccount}
        onclick={() => (addingAccount = !addingAccount)}
      >
        <UserPlus data-icon="inline-start" />
        {addingAccount ? t("login.cancel") : t("login.addAccount")}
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
    {#if addingAccount}
      <Separator class="my-3 bg-line" />
      {@render signInOptions()}
    {/if}
  {:else if inProgress}
    <div class="flex items-center gap-2.5 text-sm text-ink-muted">
      <LoaderCircle class="animate-spin text-brand" />
      {#if auth.status === "starting"}
        {t("login.starting")}
      {:else if auth.status === "waiting"}
        {t("login.waiting")}
      {:else if auth.status === "signingIn"}
        {t("login.signingIn")}
      {:else}
        {t("login.exchanging")}
      {/if}
    </div>
    <Button
      variant="ghost"
      size="sm"
      class="mt-2 h-8 rounded-lg px-2 text-sm text-ink-faint hover:text-ink"
      onclick={() => void cancelAuthAttempt()}
    >
      {t("login.cancel")}
    </Button>
  {:else}
    {@render signInOptions()}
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
{/snippet}

{#if plain}
  <div class="flex flex-col">
    {#if status !== "idle"}
      <div class="mb-3 flex items-center justify-end">{@render statusLabel()}</div>
    {/if}
    {@render body()}
  </div>
{:else}
  <Card class="shrink-0 gap-0 py-0 ring-line">
    <CardHeader
      class="flex flex-row items-center justify-between gap-2 border-b border-line px-4 py-3"
    >
      <CardTitle class="text-sm">{t("login.title")}</CardTitle>
      {@render statusLabel()}
    </CardHeader>

    <CardContent class="px-4 py-4">
      {@render body()}
    </CardContent>
  </Card>
{/if}
