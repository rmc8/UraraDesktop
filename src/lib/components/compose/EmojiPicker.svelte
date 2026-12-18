<script lang="ts">
  let { onpick }: { onpick: (emoji: string) => void } = $props();

  const emojis = [
    "😀", "😃", "😄", "😁", "😆", "😅", "😂", "🤣",
    "😊", "😇", "🙂", "🙃", "😉", "😌", "😍", "🥰",
    "😘", "😗", "😙", "😚", "😋", "😛", "😝", "😜",
    "🤩", "🤑", "😎", "🤓", "🧐", "🤔", "🤭", "🤫",
    "😐", "😑", "😶", "😏", "😒", "🙄", "😬", "😮",
    "😯", "😲", "😳", "🥺", "😦", "😧", "😨", "😰",
    "😢", "😭", "😱", "😖", "😣", "😞", "😓", "😩",
    "😫", "🥱", "😤", "😡", "😠", "🤯", "😳", "🥵",
    "❤️", "🧡", "💛", "💚", "💙", "💜", "🖤", "🤍",
    "👍", "👎", "👏", "🙌", "🤝", "🙏", "💪", "✌️",
    "👀", "🎉", "🎊", "🔥", "✨", "💯", "⭐", "🌟",
    "🌈", "☀️", "🌙", "☕", "🍣", "🍕", "🌸", "🌱",
  ];
</script>

<div
  class="max-h-56 overflow-y-auto rounded-lg border border-line bg-panel p-2"
>
  <div class="grid grid-cols-8 gap-0.5 sm:grid-cols-10">
    {#each emojis as emoji}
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
</div>
