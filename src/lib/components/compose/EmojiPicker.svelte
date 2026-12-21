<script lang="ts">
  import { ScrollArea } from "$lib/components/ui/scroll-area";

  let { onpick }: { onpick: (emoji: string) => void } = $props();

  const emojis = [
    "😀", "😃", "😄", "😁", "😆", "😅", "😂", "🤣",
    "😊", "😇", "🙂", "🙃", "😉", "😌", "😍", "🥰",
    "😘", "😗", "😙", "😚", "😋", "😛", "😝", "😜",
    "🤩", "🤑", "😎", "🤓", "🧐", "🤔", "🤭", "🤫",
    "😐", "😑", "😶", "😏", "😒", "🙄", "😬", "😮",
    "😯", "😲", "😳", "🥺", "😦", "😧", "😨", "😰",
    "😢", "😭", "😱", "😖", "😣", "😞", "😓", "😩",
    "😫", "🥱", "😤", "😡", "😠", "🤯", "🤗", "🥵",
    "❤️", "🧡", "💛", "💚", "💙", "💜", "🖤", "🤍",
    "👍", "👎", "👏", "🙌", "🤝", "🙏", "💪", "✌️",
    "👀", "🎉", "🎊", "🔥", "✨", "💯", "⭐", "🌟",
    "🌈", "☀️", "🌙", "☕", "🍣", "🍕", "🌸", "🌱",
  ];
</script>

<ScrollArea class="h-56 rounded-lg border border-line bg-panel">
  <div class="grid grid-cols-8 gap-0.5 p-2 sm:grid-cols-10">
    {#each emojis as emoji (emoji)}
      <button
        type="button"
        aria-label={emoji}
        onclick={() => onpick(emoji)}
        class="grid size-8 place-items-center rounded-md text-base transition-colors hover:bg-panel-2"
      >
        <span aria-hidden="true">{emoji}</span>
      </button>
    {/each}
  </div>
</ScrollArea>
