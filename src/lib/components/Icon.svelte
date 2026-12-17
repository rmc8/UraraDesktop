<script lang="ts">
  export type IconName =
    | "home"
    | "search"
    | "bell"
    | "mail"
    | "layers"
    | "list"
    | "bookmark"
    | "file"
    | "settings"
    | "pen"
    | "sun"
    | "moon"
    | "heart"
    | "reply"
    | "repost"
    | "share"
    | "more"
    | "sparkles"
    | "arrow-up-right"
    | "command"
    | "external"
    | "check"
    | "loader"
    | "globe"
    | "leaf"
    | "sliders"
    | "image";

  let {
    name,
    size = 20,
    stroke = 1.7,
    class: className = "",
  }: { name: IconName; size?: number; stroke?: number; class?: string } = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width={stroke}
  stroke-linecap="round"
  stroke-linejoin="round"
  class={className}
  aria-hidden="true"
>
  {#if name === "home"}
    <path d="M3.5 10.5 12 3.5l8.5 7" />
    <path d="M5.5 9.5V20h13V9.5" />
    <path d="M9.5 20v-5.5h5V20" />
  {:else if name === "search"}
    <circle cx="11" cy="11" r="6.5" />
    <path d="m16 16 4.5 4.5" />
  {:else if name === "bell"}
    <path d="M6 9a6 6 0 1 1 12 0c0 4 1.5 5.5 2 6H4c.5-.5 2-2 2-6Z" />
    <path d="M10 18.5a2.2 2.2 0 0 0 4 0" />
  {:else if name === "mail"}
    <rect x="3" y="5" width="18" height="14" rx="3" />
    <path d="m4.5 7.5 7.5 5.5 7.5-5.5" />
  {:else if name === "layers"}
    <path d="m12 3.5 8.5 4.5L12 12.5 3.5 8 12 3.5Z" />
    <path d="m4 12 8 4.5 8-4.5" />
    <path d="m4 15.8 8 4.7 8-4.7" />
  {:else if name === "list"}
    <path d="M8.5 6.5H20" />
    <path d="M8.5 12H20" />
    <path d="M8.5 17.5H20" />
    <circle cx="4.5" cy="6.5" r="0.9" fill="currentColor" stroke="none" />
    <circle cx="4.5" cy="12" r="0.9" fill="currentColor" stroke="none" />
    <circle cx="4.5" cy="17.5" r="0.9" fill="currentColor" stroke="none" />
  {:else if name === "bookmark"}
    <path d="M6.5 4.5h11v16L12 16.8l-5.5 3.7v-16Z" />
  {:else if name === "file"}
    <path d="M7 3.5h7l4 4V20.5H7V3.5Z" />
    <path d="M14 3.5V8h4" />
    <path d="M9.5 12h5" />
    <path d="M9.5 15.5h5" />
  {:else if name === "settings"}
    <circle cx="12" cy="12" r="3" />
    <path d="M19 12a7 7 0 0 0-.1-1.2l2-1.5-2-3.4-2.3 1a7 7 0 0 0-2-1.2L14.2 3h-4.4l-.4 2.7a7 7 0 0 0-2 1.2l-2.3-1-2 3.4 2 1.5a7 7 0 0 0 0 2.4l-2 1.5 2 3.4 2.3-1a7 7 0 0 0 2 1.2l.4 2.7h4.4l.4-2.7a7 7 0 0 0 2-1.2l2.3 1 2-3.4-2-1.5c.07-.4.1-.8.1-1.2Z" />
  {:else if name === "pen"}
    <path d="M4 20l1-4.5L16.5 4l3.5 3.5L8.5 19 4 20Z" />
    <path d="m14.5 6 3.5 3.5" />
  {:else if name === "sun"}
    <circle cx="12" cy="12" r="4" />
    <path d="M12 2.5v2M12 19.5v2M4.6 4.6l1.4 1.4M18 18l1.4 1.4M2.5 12h2M19.5 12h2M4.6 19.4 6 18M18 6l1.4-1.4" />
  {:else if name === "moon"}
    <path d="M20 14.5A8.5 8.5 0 0 1 9.5 4a8.5 8.5 0 1 0 10.5 10.5Z" />
  {:else if name === "heart"}
    <path d="M12 20s-7.5-4.4-7.5-10A4.5 4.5 0 0 1 12 7.5 4.5 4.5 0 0 1 19.5 10c0 5.6-7.5 10-7.5 10Z" />
  {:else if name === "reply"}
    <path d="M20 15.5c0 2-1.5 3.5-3.5 3.5H8L4 22V8c0-2 1.5-3.5 3.5-3.5h9C18.5 4.5 20 6 20 8v7.5Z" />
  {:else if name === "repost"}
    <path d="M7 7h9.5a2.5 2.5 0 0 1 2.5 2.5V13" />
    <path d="m14 4 3 3-3 3" />
    <path d="M17 17H7.5A2.5 2.5 0 0 1 5 14.5V11" />
    <path d="m10 20-3-3 3-3" />
  {:else if name === "share"}
    <path d="M12 15V4" />
    <path d="m8 8 4-4 4 4" />
    <path d="M5 13v5.5A1.5 1.5 0 0 0 6.5 20h11a1.5 1.5 0 0 0 1.5-1.5V13" />
  {:else if name === "more"}
    <circle cx="5" cy="12" r="1.2" fill="currentColor" stroke="none" />
    <circle cx="12" cy="12" r="1.2" fill="currentColor" stroke="none" />
    <circle cx="19" cy="12" r="1.2" fill="currentColor" stroke="none" />
  {:else if name === "sparkles"}
    <path d="m12 3.5 1.7 4.8 4.8 1.7-4.8 1.7L12 16.5l-1.7-4.8L5.5 10l4.8-1.7L12 3.5Z" />
    <path d="m18.5 15 .8 2.2 2.2.8-2.2.8-.8 2.2-.8-2.2-2.2-.8 2.2-.8.8-2.2Z" />
  {:else if name === "arrow-up-right"}
    <path d="M7 17 17 7" />
    <path d="M8.5 7H17v8.5" />
  {:else if name === "command"}
    <path d="M9 9V6.5a2.5 2.5 0 1 0-2.5 2.5H9Zm0 0h6m-6 0v6m6-6v6m0-6h2.5A2.5 2.5 0 1 0 15 6.5V9Zm0 6v2.5a2.5 2.5 0 1 0 2.5-2.5H15Zm-6 0H6.5A2.5 2.5 0 1 0 9 17.5V15Z" />
  {:else if name === "external"}
    <path d="M13 5h6v6" />
    <path d="M19 5 10.5 13.5" />
    <path d="M18 14v4.5A1.5 1.5 0 0 1 16.5 20h-11A1.5 1.5 0 0 1 4 18.5v-11A1.5 1.5 0 0 1 5.5 6H10" />
  {:else if name === "check"}
    <path d="m5 12.5 4.5 4.5L19 7.5" />
  {:else if name === "loader"}
    <path d="M12 3.5a8.5 8.5 0 1 0 8.5 8.5" />
  {:else if name === "globe"}
    <circle cx="12" cy="12" r="8.5" />
    <path d="M3.5 12h17" />
    <path d="M12 3.5c2.5 2.4 3.8 5.3 3.8 8.5s-1.3 6.1-3.8 8.5c-2.5-2.4-3.8-5.3-3.8-8.5S9.5 5.9 12 3.5Z" />
  {:else if name === "leaf"}
    <path d="M5 19C5 11 9 5.5 19.5 4.5c.3 9.5-3.6 14.5-11 15.5" />
    <path d="M5 19c3-5 7-8 11.5-10" />
  {:else if name === "sliders"}
    <path d="M5 7h8M17 7h2M5 17h2M11 17h8" />
    <circle cx="15" cy="7" r="2" />
    <circle cx="9" cy="17" r="2" />
  {:else if name === "image"}
    <rect x="3.5" y="4.5" width="17" height="15" rx="3" />
    <circle cx="9" cy="10" r="1.5" />
    <path d="m5 17 4.5-4.2 3.2 2.8 2.8-2.3 4 3.7" />
  {/if}
</svg>
