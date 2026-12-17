<script lang="ts">
  import Icon from "./Icon.svelte";
  import { railShortcuts } from "$lib/demo";
</script>

<aside
  class="hidden h-full w-[336px] shrink-0 flex-col gap-4 overflow-y-auto px-5 py-5 xl:flex"
>
  <label
    class="flex h-10 items-center gap-2.5 rounded-2xl border border-line bg-panel-2/85 px-3.5 text-[12.5px] text-faint transition focus-within:border-line-strong"
  >
    <Icon name="search" size={16} />
    <input
      type="search"
      placeholder="検索 / コマンド"
      class="min-w-0 flex-1 bg-transparent text-[13px] text-ink placeholder:text-faint focus:outline-none"
    />
    <kbd
      class="rounded-md border border-line bg-panel px-1.5 py-0.5 font-mono text-[10px] text-faint"
    >
      ⌘K
    </kbd>
  </label>

  <section
    class="panel-shadow overflow-hidden rounded-3xl border border-line bg-panel-2"
  >
    <div class="flex items-center gap-2.5 border-b border-line px-4 py-3">
      <span
        class="grid h-7 w-7 place-items-center rounded-full bg-accent-soft text-accent"
      >
        <Icon name="sparkles" size={15} />
      </span>
      <div class="leading-tight">
        <div class="text-[12.5px] font-semibold">Standard.site</div>
        <div class="text-[10.5px] text-faint">記事を読む・書くをひとつに</div>
      </div>
    </div>
    <div class="space-y-2.5 px-4 py-3.5">
      <p class="text-[12px] leading-relaxed text-muted">
        長文の記事を AT Protocol から直接読み込んで、タイムラインでそのまま開けます。
      </p>
      <div class="flex items-center gap-1.5 text-[11px] text-accent">
        <Icon name="arrow-up-right" size={13} />
        記事カードと購読アクションに対応
      </div>
    </div>
  </section>

  <section
    class="panel-shadow rounded-3xl border border-line bg-panel-2 px-4 py-4"
  >
    <div class="flex items-center justify-between">
      <h2 class="text-[12.5px] font-semibold">ショートカット</h2>
      <Icon name="command" size={15} class="text-faint" />
    </div>
    <ul class="mt-3 space-y-2.5">
      {#each railShortcuts as shortcut}
        <li class="flex items-center justify-between text-[12px] text-muted">
          <span>{shortcut.label}</span>
          <span class="flex items-center gap-1">
            {#each shortcut.keys as key}
              <kbd
                class="min-w-5 rounded-md border border-line bg-panel px-1.5 py-0.5 text-center font-mono text-[10px] text-faint"
              >
                {key}
              </kbd>
            {/each}
          </span>
        </li>
      {/each}
    </ul>
  </section>

  <p class="mt-auto px-1 text-[10.5px] leading-relaxed text-faint">
    Urara Desktop 0.1.0 · OAuth + DPoP · GPL-3.0
  </p>
</aside>
