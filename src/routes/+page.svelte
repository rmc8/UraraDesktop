<script lang="ts">
  import Icon from "$lib/components/Icon.svelte";
  import PostCard from "$lib/components/PostCard.svelte";
  import RightRail from "$lib/components/RightRail.svelte";
  import Sidebar from "$lib/components/Sidebar.svelte";
  import { Badge } from "$lib/components/ui/badge";
  import { Button } from "$lib/components/ui/button";
  import { demoPosts } from "$lib/demo";

  let activeTab = $state<"following" | "discover">("following");
  let draft = $state("");
  let zen = $state(false);
</script>

<div class="flex h-screen overflow-hidden">
  <Sidebar />

  <main class="flex min-w-0 flex-1">
    <section class="flex min-w-0 flex-1 flex-col border-r border-line/70">
      <header
        class="glass sticky top-0 z-10 flex h-14 shrink-0 items-center justify-between border-b border-line px-6"
      >
        <div class="flex items-center gap-3">
          <h1 class="font-display text-[21px] tracking-tight">ホーム</h1>
          <Badge
            variant="outline"
            class="border-line bg-panel-2/80 text-[10px] uppercase tracking-[0.14em] text-ink-faint"
          >
            UI preview
          </Badge>
        </div>
        <div class="flex items-center gap-1">
          <Button
            variant={zen ? "secondary" : "outline"}
            size="sm"
            class="h-8 rounded-full px-3 text-[11.5px]
              {zen
                ? 'bg-brand-soft text-brand hover:bg-brand-soft'
                : 'border-line bg-panel-2/70 text-ink-muted hover:text-ink'}"
            onclick={() => (zen = !zen)}
          >
            <Icon name="leaf" size={14} />
            Zen
          </Button>
          <Button
            variant="ghost"
            size="icon"
            class="rounded-xl text-ink-muted hover:bg-panel-2 hover:text-ink"
            aria-label="通知"
          >
            <Icon name="bell" size={18} />
          </Button>
          <Button
            variant="ghost"
            size="icon"
            class="rounded-xl text-ink-muted hover:bg-panel-2 hover:text-ink"
            aria-label="フィルター"
          >
            <Icon name="sliders" size={18} />
          </Button>
        </div>
      </header>

      <div class="flex-1 overflow-y-auto">
        <div class="mx-auto w-full max-w-[720px]">
          <div class="flex items-center gap-1 border-b border-line px-6">
            {#each ["following", "discover"] as tab}
              <button
                type="button"
                onclick={() => (activeTab = tab as "following" | "discover")}
                class="relative px-3 py-3 text-[13px] transition
                  {activeTab === tab
                    ? 'font-semibold text-ink'
                    : 'text-ink-muted hover:text-ink'}"
              >
                {tab === "following" ? "フォロー中" : "ディスカバー"}
                {#if activeTab === tab}
                  <span
                    class="absolute inset-x-3 bottom-0 h-[2px] rounded-full bg-brand"
                  ></span>
                {/if}
              </button>
            {/each}
            <div class="ml-auto flex items-center gap-2 text-[11px] text-ink-faint">
              <span>画像: グリッド</span>
              <span class="h-1 w-1 rounded-full bg-line-strong"></span>
              <span>いいね数: 非表示</span>
            </div>
          </div>

          <div class="border-b border-line px-6 py-4">
            <div
              class="panel-shadow flex gap-3.5 rounded-3xl border border-line bg-panel-2/90 px-4 py-3.5 transition focus-within:border-brand/40"
            >
              <div
                class="grid h-9 w-9 shrink-0 place-items-center rounded-full bg-brand-soft text-[12px] font-semibold text-brand"
              >
                U
              </div>
              <div class="min-w-0 flex-1">
                <textarea
                  bind:value={draft}
                  rows="2"
                  placeholder="いまの気分を、静かに綴る…"
                  class="w-full resize-none bg-transparent text-[14px] leading-relaxed text-ink placeholder:text-ink-faint focus:outline-none"
                ></textarea>
                <div class="mt-2 flex items-center justify-between">
                  <div class="flex items-center gap-1">
                    <Button
                      variant="ghost"
                      size="icon-sm"
                      class="text-ink-muted hover:bg-brand-soft hover:text-brand"
                      aria-label="画像を追加"
                    >
                      <Icon name="image" size={17} />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon-sm"
                      class="text-ink-muted hover:bg-brand-soft hover:text-brand"
                      aria-label="ALT を追加"
                    >
                      <Icon name="file" size={17} />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon-sm"
                      class="text-ink-muted hover:bg-brand-soft hover:text-brand"
                      aria-label="公開範囲"
                    >
                      <Icon name="globe" size={17} />
                    </Button>
                  </div>
                  <div class="flex items-center gap-3">
                    <span class="text-[11px] text-ink-faint"
                      >{draft.length} / 300</span
                    >
                    <Button
                      type="submit"
                      size="sm"
                      disabled={draft.trim().length === 0}
                      class="rounded-full bg-brand px-4 text-[12px] font-semibold text-brand-ink hover:bg-brand/90"
                    >
                      投稿
                    </Button>
                  </div>
                </div>
              </div>
            </div>
          </div>

          <div class="divide-y divide-line">
            {#each demoPosts as post (post.id)}
              <PostCard {post} />
            {/each}
          </div>

          <div
            class="flex items-center justify-center gap-2 py-8 text-[11px] text-ink-faint"
          >
            <Icon name="check" size={14} />
            ここから先は接続したタイムラインが読み込まれます
          </div>
        </div>
      </div>
    </section>

    <RightRail />
  </main>
</div>
