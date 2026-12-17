import { t } from "$lib/i18n.svelte";
import type { TimelinePost } from "$lib/post";

function minutesAgo(minutes: number): string {
  return new Date(Date.now() - minutes * 60_000).toISOString();
}

export function getDemoPosts(): TimelinePost[] {
  return [
    {
      id: "p1",
      author: { name: "K", handle: "k.rmc-8.com", initial: "K", tone: "teal" },
      createdAt: minutesAgo(12),
      text: t("demo.p1.text"),
      via: "Urara",
      embed: {
        kind: "external",
        uri: "https://standard.site",
        title: t("demo.p1.embedTitle"),
        description: t("demo.p1.embedDescription"),
        source: "Scriptone",
        readingTimeMinutes: 1,
        article: true,
      },
      stats: { replies: 3, reposts: 12, likes: 48 },
      liked: true,
    },
    {
      id: "p2",
      author: { name: "Mina", handle: "mina.example", initial: "M", tone: "amber" },
      createdAt: minutesAgo(48),
      text: t("demo.p2.text"),
      stats: { replies: 1, reposts: 4, likes: 23 },
    },
    {
      id: "p3",
      author: { name: "Sora", handle: "sora.dev", initial: "S", tone: "rose" },
      createdAt: minutesAgo(120),
      text: t("demo.p3.text"),
      stats: { replies: 6, reposts: 9, likes: 71 },
      bookmarked: true,
    },
  ];
}

export function getRailShortcuts() {
  return [
    { keys: ["⌘", "K"], label: t("shortcuts.search") },
    { keys: ["C"], label: t("shortcuts.compose") },
    { keys: ["G", "H"], label: t("shortcuts.home") },
    { keys: ["?"], label: t("shortcuts.list") },
  ];
}
