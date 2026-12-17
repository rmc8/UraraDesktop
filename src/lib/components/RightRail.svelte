<script lang="ts">
  import Icon from "./Icon.svelte";
  import LoginPanel from "./LoginPanel.svelte";
  import { Badge } from "$lib/components/ui/badge";
  import { Input } from "$lib/components/ui/input";
  import { railShortcuts } from "$lib/demo";
</script>

<aside
  class="hidden h-full w-[336px] shrink-0 flex-col gap-4 overflow-y-auto px-5 py-5 lg:flex"
>
  <div class="relative">
    <Icon
      name="search"
      size={16}
      class="pointer-events-none absolute left-3.5 top-1/2 -translate-y-1/2 text-ink-faint"
    />
    <Input
      type="search"
      placeholder="検索 / コマンド"
      class="h-10 rounded-2xl border-line bg-panel-2/85 pl-10 pr-14 text-[13px] text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
    />
    <kbd
      class="pointer-events-none absolute right-3 top-1/2 -translate-y-1/2 rounded-md border border-line bg-panel px-1.5 py-0.5 font-mono text-[10px] text-ink-faint"
    >
      ⌘K
    </kbd>
  </div>

  <LoginPanel />

  <section
    class="panel-shadow overflow-hidden rounded-3xl border border-line bg-panel-2"
  >
    <div class="flex items-center gap-2.5 border-b border-line px-4 py-3">
      <span
        class="grid h-7 w-7 place-items-center rounded-full bg-brand-soft text-brand"
      >
        <Icon name="sparkles" size={15} />
      </span>
      <div class="leading-tight">
        <div class="text-[12.5px] font-semibold">Standard.site</div>
        <div class="text-[10.5px] text-ink-faint">記事を読む・書くをひとつに</div>
      </div>
    </div>
    <div class="space-y-2.5 px-4 py-3.5">
      <p class="text-[12px] leading-relaxed text-ink-muted">
        長文の記事を AT Protocol から直接読み込んで、タイムラインでそのまま開けます。
      </p>
      <Badge variant="secondary" class="gap-1 bg-brand-soft text-brand">
        <Icon name="arrow-up-right" size={12} />
        記事カードと購読アクションに対応
      </Badge>
    </div>
  </section>

  <section
    class="panel-shadow rounded-3xl border border-line bg-panel-2 px-4 py-4"
  >
    <div class="flex items-center justify-between">
      <h2 class="text-[12.5px] font-semibold">ショートカット</h2>
      <Icon name="command" size={15} class="text-ink-faint" />
    </div>
    <ul class="mt-3 space-y-2.5">
      {#each railShortcuts as shortcut}
        <li class="flex items-center justify-between text-[12px] text-ink-muted">
          <span>{shortcut.label}</span>
          <span class="flex items-center gap-1">
            {#each shortcut.keys as key}
              <Badge
                variant="outline"
                class="min-w-5 justify-center border-line px-1.5 py-0.5 font-mono text-[10px] font-normal text-ink-faint"
              >
                {key}
              </Badge>
            {/each}
          </span>
        </li>
      {/each}
    </ul>
  </section>

  <p class="mt-auto px-1 text-[10.5px] leading-relaxed text-ink-faint">
    Urara Desktop 0.1.0 · OAuth + DPoP · GPL-3.0
  </p>
</aside>
