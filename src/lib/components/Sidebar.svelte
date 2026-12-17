<script lang="ts">
  import Icon, { type IconName } from "./Icon.svelte";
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
</script>

<aside
  class="glass flex h-full w-[236px] shrink-0 flex-col border-r border-line px-3.5 pb-4 pt-5"
>
  <div class="flex items-center gap-2.5 px-1.5">
    <div
      class="grid h-9 w-9 place-items-center rounded-2xl text-accent-ink shadow-[0_10px_22px_-10px_color-mix(in_srgb,var(--accent)_70%,transparent)]"
      style="background: linear-gradient(135deg, var(--accent), color-mix(in srgb, var(--accent) 62%, var(--sun)));"
    >
      <Icon name="leaf" size={19} stroke={1.9} />
    </div>
    <div class="leading-tight">
      <div class="font-display text-[22px] tracking-tight">Urara</div>
      <div class="text-[10px] uppercase tracking-[0.24em] text-faint">麗らか · desktop</div>
    </div>
  </div>

  <button
    type="button"
    onclick={() => onCompose?.()}
    class="mt-6 flex h-11 items-center justify-center gap-2 rounded-2xl px-4 text-sm font-semibold text-accent-ink shadow-[0_14px_28px_-14px_color-mix(in_srgb,var(--accent)_80%,transparent)] transition hover:-translate-y-px active:translate-y-0"
    style="background: linear-gradient(135deg, var(--accent), color-mix(in srgb, var(--accent) 74%, var(--sun)));"
  >
    <Icon name="pen" size={17} />
    投稿する
  </button>

  <nav class="mt-5 flex flex-1 flex-col gap-5 overflow-y-auto">
    {#each groups as group}
      <div class="flex flex-col gap-1">
        {#each group as item}
          <button
            type="button"
            onclick={() => (active = item.id)}
            class="group flex h-10 items-center gap-3 rounded-xl px-3 text-left text-[13.5px] transition
              {active === item.id
                ? 'bg-accent-soft font-medium text-accent'
                : 'text-muted hover:bg-panel-2 hover:text-ink'}"
          >
            <span class="relative">
              <Icon name={item.icon} size={19} />
              {#if item.accentDot}
                <span class="absolute -right-0.5 -top-0.5 h-2 w-2 rounded-full bg-sun ring-2 ring-panel"></span>
              {/if}
            </span>
            <span class="flex-1">{item.label}</span>
            {#if item.badge}
              <span
                class="rounded-full bg-accent px-1.5 py-0.5 text-[10px] font-semibold leading-none text-accent-ink"
              >
                {item.badge}
              </span>
            {/if}
          </button>
        {/each}
      </div>
    {/each}
  </nav>

  <div class="mt-4 flex flex-col gap-2 border-t border-line pt-4">
    <div
      class="flex items-center gap-2.5 rounded-2xl border border-line bg-panel-2/80 px-3 py-2.5"
    >
      <div
        class="grid h-8 w-8 place-items-center rounded-full bg-accent-soft text-[12px] font-semibold text-accent"
      >
        U
      </div>
      <div class="min-w-0 flex-1 leading-tight">
        <div class="truncate text-[12.5px] font-medium">ゲスト</div>
        <div class="truncate text-[11px] text-faint">OAuth 未接続</div>
      </div>
      <Icon name="settings" size={17} class="text-faint transition hover:text-ink" />
    </div>

    <button
      type="button"
      onclick={toggleTheme}
      class="flex h-9 items-center justify-between rounded-xl px-3 text-[12px] text-muted transition hover:bg-panel-2 hover:text-ink"
    >
      <span class="flex items-center gap-2">
        <Icon name={theme.mode === "dark" ? "moon" : "sun"} size={16} />
        外観
      </span>
      <span
        class="rounded-full border border-line bg-panel-2 px-2 py-0.5 text-[10px] text-faint"
      >
        {theme.mode === "dark" ? "Dark" : "Light"}
      </span>
    </button>
  </div>
</aside>
