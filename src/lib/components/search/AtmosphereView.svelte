<script lang="ts">
  import { untrack } from "svelte";
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import ArrowUpRight from "@lucide/svelte/icons/arrow-up-right";
  import Compass from "@lucide/svelte/icons/compass";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { openUrl } from "$lib/api/opener";
  import { Button } from "$lib/components/ui/button";
  import TimelineState from "../post/TimelineState.svelte";
  import { getAtmosphereApps, type AtmosphereApp } from "$lib/api/atmosphere";
  import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
  import { toAppError } from "$lib/domain/errors";
  import { t } from "$lib/state/i18n.svelte";
  import { goBack, openProfileView } from "$lib/state/navigation.svelte";
  import { cn } from "$lib/domain/utils";

  type CategoryTab = "featured" | "all";
  const tabs: { id: CategoryTab; labelKey: string }[] = [
    { id: "featured", labelKey: "atmosphere.featured" },
    { id: "all", labelKey: "atmosphere.all" },
  ];

  let tab = $state<CategoryTab>("featured");
  let apps = $state<AtmosphereApp[]>([]);
  let status = $state<"idle" | "loading" | "ready" | "error">("idle");
  let error = $state("");
  let loadedKey = "";
  let requestId = 0;

  function load(currentTab: CategoryTab, token: number) {
    status = "loading";
    error = "";
    void getAtmosphereApps(currentTab === "featured" ? "featured" : undefined)
      .then((result) => {
        if (token !== requestId) return;
        apps = result;
        status = "ready";
      })
      .catch((cause) => {
        if (token !== requestId) return;
        error = toAppError(cause, "timeline").detail ?? "";
        status = "error";
      });
  }

  $effect(() => {
    const currentTab = tab;
    const authStatus = auth.status;
    const selection = auth.selection;
    const key = `${currentTab}\n${authStatus}\n${selection}`;
    if (key === loadedKey) return;
    loadedKey = key;
    const token = ++requestId;
    if (!isTauriRuntime() || authStatus !== "ready") {
      status = "error";
      return;
    }
    untrack(() => load(currentTab, token));
  });

  async function openApp(url: string) {
    if (url.startsWith("at://")) {
      openProfileView(url);
      return;
    }
    if (isTauriRuntime()) {
      try {
        await openUrl(url);
        return;
      } catch {
        // Fall through to window.open for preview/web contexts.
      }
    }
    window.open(url, "_blank", "noopener,noreferrer");
  }
</script>

<main class="flex min-w-0 flex-1">
  <section class="flex min-w-0 flex-1 flex-col border-r border-line">
    <header class="shrink-0 border-b border-line bg-canvas">
      <div class="mx-auto flex h-11 w-full max-w-content items-center gap-2 px-6">
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("feed.back")}
          title={t("feed.back")}
          onclick={goBack}
          class="size-8 rounded-lg text-ink-muted hover:bg-panel-2 hover:text-ink"
        >
          <ArrowLeft />
        </Button>
        <Compass class="size-4 text-ink-muted" aria-hidden="true" />
        <h1 class="min-w-0 flex-1 truncate text-base font-medium">
          {t("atmosphere.title")}
        </h1>
      </div>
      <div class="mx-auto flex w-full max-w-content gap-1 px-6 pb-2">
        {#each tabs as item (item.id)}
          <button
            type="button"
            aria-pressed={tab === item.id}
            onclick={() => (tab = item.id)}
            class={cn(
              "h-8 rounded-lg px-3 text-xs transition-colors",
              tab === item.id
                ? "bg-brand-soft font-medium text-brand"
                : "text-ink-muted hover:bg-panel-2 hover:text-ink",
            )}
          >
            {t(item.labelKey)}
          </button>
        {/each}
      </div>
    </header>

    <div class="flex-1 overflow-y-auto">
      <div class="mx-auto w-full max-w-content px-6 py-5">
        {#if status === "loading"}
          <div class="flex items-center justify-center gap-2 py-10 text-xs text-ink-faint">
            <LoaderCircle class="size-4 animate-spin" />
            {t("timeline.loading")}
          </div>
        {:else if status === "error"}
          <TimelineState
            message={t("atmosphere.error", { detail: error })}
            onRetry={() => {
              const token = ++requestId;
              load(tab, token);
            }}
          />
        {:else if apps.length === 0}
          <TimelineState message={t("atmosphere.empty")} />
        {:else}
          <div class="grid gap-3 sm:grid-cols-2">
            {#each apps as app (app.id)}
              <article
                class="flex flex-col gap-3 rounded-xl border border-line bg-panel p-4"
              >
                <div class="flex items-start gap-3">
                  {#if app.logo}
                    <img
                      src={app.logo}
                      alt=""
                      loading="lazy"
                      class="size-12 shrink-0 rounded-xl bg-panel-2 object-cover"
                    />
                  {:else}
                    <span class="grid size-12 shrink-0 place-items-center rounded-xl bg-brand-soft text-brand">
                      <Compass class="size-5" />
                    </span>
                  {/if}
                  <div class="min-w-0 flex-1">
                    <h2 class="truncate text-sm font-semibold">{app.title}</h2>
                    {#if app.profileHandle}
                      <button
                        type="button"
                        onclick={() =>
                          app.profileDid && openProfileView(app.profileDid)}
                        class="truncate text-xs text-ink-faint hover:underline"
                      >
                        @{app.profileHandle}
                      </button>
                    {/if}
                    {#if app.category}
                      <span class="mt-1 inline-block rounded-full bg-panel-2 px-2 py-0.5 text-[11px] text-ink-muted">
                        {app.category}
                      </span>
                    {/if}
                  </div>
                </div>
                {#if app.description}
                  <p class="line-clamp-3 text-xs leading-relaxed text-ink-muted">
                    {app.description}
                  </p>
                {/if}
                <div class="mt-auto flex items-center justify-end">
                  <Button
                    variant="outline"
                    size="sm"
                    onclick={() => void openApp(app.url)}
                    class="h-8 gap-1.5 rounded-lg border-line px-3 text-xs"
                  >
                    {t("atmosphere.open")}
                    <ArrowUpRight data-icon="inline-end" />
                  </Button>
                </div>
              </article>
            {/each}
          </div>
        {/if}
      </div>
    </div>
  </section>
</main>
