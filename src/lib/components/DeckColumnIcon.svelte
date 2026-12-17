<script lang="ts">
  import Bell from "@lucide/svelte/icons/bell";
  import Bookmark from "@lucide/svelte/icons/bookmark";
  import Globe from "@lucide/svelte/icons/globe";
  import House from "@lucide/svelte/icons/house";
  import Layers from "@lucide/svelte/icons/layers";
  import Mail from "@lucide/svelte/icons/mail";
  import MessageSquare from "@lucide/svelte/icons/message-square";
  import Search from "@lucide/svelte/icons/search";
  import User from "@lucide/svelte/icons/user";
  import type { DeckColumnKind } from "$lib/deck.svelte";

  let { kind }: { kind: DeckColumnKind } = $props();
</script>

{#if kind === "following"}
  <House />
{:else if kind === "discover"}
  <Globe />
{:else if kind === "bookmarks"}
  <Bookmark />
{:else if kind === "feed"}
  <Layers />
{:else if kind === "notifications"}
  <Bell />
{:else if kind === "messages"}
  <Mail />
{:else if kind === "search"}
  <Search />
{:else if kind === "profile"}
  <User />
{:else}
  <MessageSquare />
{/if}
