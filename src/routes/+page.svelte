<script lang="ts">
  import Composer from "$lib/components/Composer.svelte";
  import DeckView from "$lib/components/DeckView.svelte";
  import PostCard from "$lib/components/PostCard.svelte";
  import RightRail from "$lib/components/RightRail.svelte";
  import Sidebar from "$lib/components/Sidebar.svelte";
  import * as Tabs from "$lib/components/ui/tabs";
  import { getDemoPosts } from "$lib/demo";
  import { t } from "$lib/i18n.svelte";
  import { layout } from "$lib/layout.svelte";

  let activeTab = $state<"following" | "discover">("following");

  const posts = $derived(getDemoPosts());
</script>

<div class="flex h-screen overflow-hidden">
  <Sidebar />

  {#if layout.mode === "deck"}
    <main class="flex min-w-0 flex-1">
      <DeckView />
    </main>
  {:else}
    <main class="flex min-w-0 flex-1">
      <section class="flex min-w-0 flex-1 flex-col border-r border-line">
        <div
          class="flex shrink-0 items-center border-b border-line bg-canvas"
        >
          <div class="mx-auto w-full max-w-[720px] px-6">
            <Tabs.Root
              value={activeTab}
              onValueChange={(value) =>
                (activeTab = value as "following" | "discover")}
            >
              <Tabs.List
                variant="line"
                class="h-11 w-auto justify-start gap-1 rounded-none p-0"
              >
                <Tabs.Trigger
                  value="following"
                  class="h-full flex-none px-3 text-sm font-normal text-ink-muted after:bg-brand hover:text-ink data-active:font-medium data-active:text-ink"
                >
                  {t("tabs.following")}
                </Tabs.Trigger>
                <Tabs.Trigger
                  value="discover"
                  class="h-full flex-none px-3 text-sm font-normal text-ink-muted after:bg-brand hover:text-ink data-active:font-medium data-active:text-ink"
                >
                  {t("tabs.discover")}
                </Tabs.Trigger>
              </Tabs.List>
            </Tabs.Root>
          </div>
        </div>

        <div class="flex-1 overflow-y-auto">
          <div class="mx-auto w-full max-w-[720px]">
            <div class="border-b border-line px-6 py-4">
              <Composer />
            </div>

            <div>
              {#each posts as post (post.id)}
                <PostCard {post} />
              {/each}
            </div>
          </div>
        </div>
      </section>

      <RightRail />
    </main>
  {/if}
</div>
