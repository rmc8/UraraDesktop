<script lang="ts">
  import Bell from "@lucide/svelte/icons/bell";
  import Bookmark from "@lucide/svelte/icons/bookmark";
  import Globe from "@lucide/svelte/icons/globe";
  import Heart from "@lucide/svelte/icons/heart";
  import Image from "@lucide/svelte/icons/image";
  import House from "@lucide/svelte/icons/house";
  import Layers from "@lucide/svelte/icons/layers";
  import ListIcon from "@lucide/svelte/icons/list";
  import Mail from "@lucide/svelte/icons/mail";
  import MessageCircle from "@lucide/svelte/icons/message-circle";
  import MessageSquare from "@lucide/svelte/icons/message-square";
  import Repeat from "@lucide/svelte/icons/repeat";
  import Search from "@lucide/svelte/icons/search";
  import User from "@lucide/svelte/icons/user";
  import type { DeckColumnKind } from "$lib/state/deck.svelte";

  let { kind }: { kind: DeckColumnKind } = $props();
</script>

{#if kind === "following"}
  <House />
{:else if kind === "discover"}
  <Globe />
{:else if kind === "bookmarks"}
  <Bookmark />
{:else if kind === "likes"}
  <Heart />
{:else if kind === "media"}
  <Image />
{:else if kind === "replies"}
  <MessageCircle />
{:else if kind === "reposts"}
  <Repeat />
{:else if kind === "feed"}
  <Layers />
{:else if kind === "author"}
  <User />
{:else if kind === "list"}
  <ListIcon />
{:else if kind === "author-likes"}
  <Heart />
{:else if kind === "author-media"}
  <Image />
{:else if kind === "author-replies"}
  <MessageCircle />
{:else if kind === "author-reposts"}
  <Repeat />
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
