<script lang="ts">
  import Icon, { type IconName } from "./Icon.svelte";
  import { Avatar, AvatarFallback, AvatarImage } from "$lib/components/ui/avatar";
  import { Badge } from "$lib/components/ui/badge";
  import { Button } from "$lib/components/ui/button";
  import { Separator } from "$lib/components/ui/separator";
  import { auth } from "$lib/auth.svelte";
  import { theme, toggleTheme } from "$lib/theme.svelte";

  interface NavItem {
    id: string;
    label: string;
    icon: IconName;
    badge?: number;
    accentDot?: boolean;
  }

  const groups: NavItem[][] = [
    [
      { id: "home", label: "ホーム", icon: "home" },
      { id: "search", label: "検索", icon: "search" },
      { id: "notifications", label: "通知", icon: "bell", badge: 3 },
      { id: "chat", label: "メッセージ", icon: "mail", accentDot: true },
    ],
    [
      { id: "feeds", label: "フィード", icon: "layers" },
      { id: "lists", label: "リスト", icon: "list" },
      { id: "bookmarks", label: "ブックマーク", icon: "bookmark" },
      { id: "standard", label: "Standard.site", icon: "file" },
    ],
  ];

  let active = $state("home");
  let { onCompose }: { onCompose?: () => void } = $props();

  const accountName = $derived(
    auth.account?.displayName?.trim() || auth.account?.handle || "ゲスト",
  );
  const accountSub = $derived(
    auth.account ? `@${auth.account.handle}` : "OAuth 未接続",
  );
  const accountInitial = $derived(accountName.slice(0, 1).toUpperCase() || "U");
</script>

<aside
  class="glass flex h-full w-[236px] shrink-0 flex-col border-r border-line px-3.5 pb-4 pt-5"
>
  <div class="flex items-center gap-2.5 px-1.5">
    <div
      class="grid h-9 w-9 place-items-center rounded-2xl text-brand-ink shadow-[0_10px_22px_-10px_color-mix(in_srgb,var(--u-brand)_70%,transparent)]"
      style="background: linear-gradient(135deg, var(--u-brand), color-mix(in srgb, var(--u-brand) 62%, var(--u-sun)));"
    >
      <Icon name="leaf" size={19} stroke={1.9} />
    </div>
    <div class="leading-tight">
      <div class="font-display text-[22px] tracking-tight">Urara</div>
      <div class="text-[10px] uppercase tracking-[0.24em] text-ink-faint">
        麗らか · desktop
      </div>
    </div>
  </div>

  <Button
    onclick={() => onCompose?.()}
    class="mt-6 h-11 w-full rounded-2xl border-0 px-4 text-sm font-semibold text-brand-ink shadow-[0_14px_28px_-14px_color-mix(in_srgb,var(--u-brand)_80%,transparent)] transition hover:brightness-105 active:translate-y-px"
    style="background: linear-gradient(135deg, var(--u-brand), color-mix(in srgb, var(--u-brand) 74%, var(--u-sun)));"
  >
    <Icon name="pen" size={17} />
    投稿する
  </Button>

  <nav class="mt-5 flex flex-1 flex-col gap-5 overflow-y-auto">
    {#each groups as group}
      <div class="flex flex-col gap-1">
        {#each group as item}
          <Button
            variant="ghost"
            onclick={() => (active = item.id)}
            class="h-10 w-full justify-start gap-3 rounded-xl px-3 text-left text-[13.5px] font-normal transition
              {active === item.id
                ? 'bg-brand-soft font-medium text-brand hover:bg-brand-soft hover:text-brand'
                : 'text-ink-muted hover:bg-panel-2 hover:text-ink'}"
          >
            <span class="relative">
              <Icon name={item.icon} size={19} />
              {#if item.accentDot}
                <span
                  class="absolute -right-0.5 -top-0.5 h-2 w-2 rounded-full bg-sun ring-2 ring-panel"
                ></span>
              {/if}
            </span>
            <span class="flex-1">{item.label}</span>
            {#if item.badge}
              <Badge
                class="h-5 min-w-5 justify-center border-transparent bg-brand px-1.5 text-[10px] font-semibold text-brand-ink"
              >
                {item.badge}
              </Badge>
            {/if}
          </Button>
        {/each}
      </div>
    {/each}
  </nav>

  <Separator class="mt-4 bg-line" />

  <div class="mt-4 flex flex-col gap-2">
    <div
      class="flex items-center gap-2.5 rounded-2xl border border-line bg-panel-2/80 px-3 py-2.5"
    >
      <Avatar class="size-8">
        {#if auth.account?.avatar}
          <AvatarImage src={auth.account.avatar} alt={accountName} />
        {/if}
        <AvatarFallback class="bg-brand-soft text-[12px] font-semibold text-brand">
          {accountInitial}
        </AvatarFallback>
      </Avatar>
      <div class="min-w-0 flex-1 leading-tight">
        <div class="truncate text-[12.5px] font-medium">{accountName}</div>
        <div class="truncate text-[11px] text-ink-faint">{accountSub}</div>
      </div>
      <Icon name="settings" size={17} class="text-ink-faint transition hover:text-ink" />
    </div>

    <Button
      variant="ghost"
      onclick={toggleTheme}
      class="h-9 w-full justify-between rounded-xl px-3 text-[12px] font-normal text-ink-muted hover:bg-panel-2 hover:text-ink"
    >
      <span class="flex items-center gap-2">
        <Icon name={theme.mode === "dark" ? "moon" : "sun"} size={16} />
        外観
      </span>
      <Badge variant="outline" class="border-line font-normal text-[10px] text-ink-faint">
        {theme.mode === "dark" ? "Dark" : "Light"}
      </Badge>
    </Button>
  </div>
</aside>
