<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "./Icon.svelte";
  import { Avatar, AvatarFallback, AvatarImage } from "$lib/components/ui/avatar";
  import { Badge } from "$lib/components/ui/badge";
  import { Button } from "$lib/components/ui/button";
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

<section
  class="panel-shadow overflow-hidden rounded-3xl border border-line bg-panel-2"
>
  <div class="flex items-center gap-2.5 border-b border-line px-4 py-3">
    <span
      class="grid h-7 w-7 place-items-center rounded-full bg-brand-soft text-brand"
    >
      <Icon name="leaf" size={15} />
    </span>
    <div class="min-w-0 flex-1 leading-tight">
      <div class="text-[12.5px] font-semibold">アカウント</div>
      <div class="text-[10.5px] text-ink-faint">OAuth 2.1 + DPoP</div>
    </div>
    {#if auth.status === "ready"}
      <Badge class="border-transparent bg-brand-soft text-brand">
        <Icon name="check" size={11} />
        接続済み
      </Badge>
    {:else if inProgress}
      <span class="text-[10px] text-ink-faint">認証中…</span>
    {/if}
  </div>

  <div class="px-4 py-3.5">
    {#if auth.status === "ready" && auth.account}
      <div class="flex items-start gap-3">
        <Avatar class="size-10">
          {#if auth.account.avatar}
            <AvatarImage src={auth.account.avatar} alt={profileName} />
          {/if}
          <AvatarFallback class="bg-brand-soft text-[13px] font-semibold text-brand">
            {profileName.slice(0, 1).toUpperCase() || "U"}
          </AvatarFallback>
        </Avatar>
        <div class="min-w-0 flex-1">
          <div class="truncate text-[13px] font-semibold">{profileName}</div>
          <div class="truncate text-[11.5px] text-ink-muted">
            @{auth.account.handle}
          </div>
          <div
            class="mt-1 truncate font-mono text-[10px] text-ink-faint"
            title={auth.account.did}
          >
            {shortDid(auth.account.did)}
          </div>
        </div>
      </div>

      {#if auth.account.description}
        <p class="mt-2.5 line-clamp-2 text-[11.5px] leading-relaxed text-ink-muted">
          {auth.account.description}
        </p>
      {/if}

      <div class="mt-3 flex flex-wrap gap-1.5">
        <Badge variant="outline" class="font-normal text-ink-faint">
          ATrium OAuth
        </Badge>
        <Badge variant="outline" class="font-normal text-ink-faint">
          PKCE S256
        </Badge>
        <Badge variant="outline" class="font-normal text-ink-faint">
          DPoP-bound
        </Badge>
      </div>

      <Separator class="my-3.5 bg-line" />

      <div class="flex items-center gap-2">
        <Button
          variant="outline"
          size="sm"
          class="rounded-full border-line text-[11px] text-ink-muted hover:text-ink"
          onclick={() => void verifyProfile()}
        >
          プロフィール再取得
        </Button>
        <Button
          variant="ghost"
          size="sm"
          class="ml-auto text-[11px] text-ink-faint hover:text-danger"
          onclick={() => void signOut()}
        >
          切断
        </Button>
      </div>
      <p class="mt-2 text-[10px] leading-relaxed text-ink-faint">
        ATrium (atrium-oauth) がトークンの自動更新を管理しています。セッション保存は現在メモリ内のみです（OS キーチェーン保存は次のステップ）。
      </p>
    {:else if inProgress}
      <div class="flex items-center gap-2.5 text-[12px] text-ink-muted">
        <Icon name="loader" size={16} class="animate-spin text-brand" />
        {#if auth.status === "starting"}
          PDS と認可サーバーを確認しています…
        {:else if auth.status === "waiting"}
          ブラウザで認証を完了してください。このウィンドウに戻ると自動で続行します。
        {:else}
          トークンを交換し、DPoP でプロフィールを取得しています…
        {/if}
      </div>
      <Button
        variant="ghost"
        size="sm"
        class="mt-2 h-7 px-2 text-[11px] text-ink-faint hover:text-ink"
        onclick={() => void signOut()}
      >
        キャンセル
      </Button>
    {:else}
      <form onsubmit={submit} class="space-y-2.5">
        <label class="block">
          <span class="text-[11px] text-ink-muted">ハンドル / DID</span>
          <div class="relative mt-1">
            <Icon
              name="globe"
              size={15}
              class="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 text-ink-faint"
            />
            <Input
              type="text"
              bind:value={handle}
              placeholder="handle.bsky.social"
              autocomplete="username"
              spellcheck="false"
              class="h-9 rounded-xl border-line bg-panel pl-9 text-[12.5px] text-ink placeholder:text-ink-faint focus-visible:border-brand/50 focus-visible:ring-brand/20"
            />
          </div>
        </label>
        <Button
          type="submit"
          disabled={!tauri || handle.trim().length === 0}
          class="h-9 w-full rounded-xl bg-brand text-[12px] font-semibold text-brand-ink hover:bg-brand/90"
        >
          <Icon name="external" size={14} />
          OAuth でログイン
        </Button>
      </form>
      <p class="mt-2.5 text-[10.5px] leading-relaxed text-ink-faint">
        パスワードは Urara に入力しません。ブラウザで認可画面を開き、ループバック + PKCE + DPoP で接続します。
      </p>
      {#if !tauri}
        <p
          class="mt-2 rounded-xl border border-line bg-panel px-3 py-2 text-[10.5px] leading-relaxed text-ink-muted"
        >
          ブラウザプレビューではログインできません。<code>pnpm tauri dev</code>
          で起動したデスクトップアプリから実行してください。
        </p>
      {/if}
    {/if}

    {#if auth.error}
      <p
        class="mt-3 rounded-xl border border-danger/25 bg-danger/8 px-3 py-2 text-[11px] leading-relaxed text-danger"
      >
        {auth.error}
      </p>
    {/if}
  </div>
</section>
