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
  import type { DeckColumnKind } from "$lib/domain/deckModel";

  let {
    kind,
    icon = null,
  }: { kind: DeckColumnKind; icon?: string | null } = $props();

  const effective = $derived(icon ?? kind);
</script>

{#if effective === "following" || effective === "house"}
  <House />
{:else if effective === "discover" || effective === "globe"}
  <Globe />
{:else if effective === "bookmarks" || effective === "bookmark"}
  <Bookmark />
{:else if effective === "likes" || effective === "heart"}
  <Heart />
{:else if effective === "media" || effective === "image"}
  <Image />
{:else if effective === "replies" || effective === "message-circle"}
  <MessageCircle />
{:else if effective === "reposts" || effective === "repeat"}
  <Repeat />
{:else if effective === "feed" || effective === "layers"}
  <Layers />
{:else if effective === "author" || effective === "user" || effective === "profile"}
  <User />
{:else if effective === "list"}
  <ListIcon />
{:else if effective === "author-likes"}
  <Heart />
{:else if effective === "author-media"}
  <Image />
{:else if effective === "author-replies"}
  <MessageCircle />
{:else if effective === "author-reposts"}
  <Repeat />
{:else if effective === "notifications" || effective === "bell"}
  <Bell />
{:else if effective === "messages" || effective === "mail"}
  <Mail />
{:else if effective === "search"}
  <Search />
{:else}
  <MessageSquare />
{/if}
