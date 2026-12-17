import { t } from "$lib/i18n.svelte";

export interface DemoEmbed {
  kind: "standard-site";
  site: string;
  title: string;
  description: string;
  meta: string;
  tone: "teal" | "amber" | "ink";
}

export interface DemoPost {
  id: string;
  author: {
    name: string;
    handle: string;
    initial: string;
    tone: "teal" | "amber" | "rose" | "ink";
  };
  time: string;
  text: string;
  embed?: DemoEmbed;
  stats: {
    replies: number;
    reposts: number;
    likes: number;
  };
  liked?: boolean;
  reposted?: boolean;
  bookmarked?: boolean;
}

function relativeTime(minutes: number): string {
  if (minutes < 60) return t("post.minutesAgo", { n: minutes });
  return t("post.hoursAgo", { n: Math.round(minutes / 60) });
}

export function getDemoPosts(): DemoPost[] {
  return [
    {
      id: "p1",
      author: { name: "K", handle: "k.rmc-8.com", initial: "K", tone: "teal" },
      time: relativeTime(12),
      text: t("demo.p1.text"),
      embed: {
        kind: "standard-site",
        site: "Scriptone",
        title: t("demo.p1.embedTitle"),
        description: t("demo.p1.embedDescription"),
        meta: t("demo.p1.embedMeta"),
        tone: "teal",
      },
      stats: { replies: 3, reposts: 12, likes: 48 },
      liked: true,
    },
    {
      id: "p2",
      author: { name: "Mina", handle: "mina.example", initial: "M", tone: "amber" },
      time: relativeTime(48),
      text: t("demo.p2.text"),
      stats: { replies: 1, reposts: 4, likes: 23 },
    },
    {
      id: "p3",
      author: { name: "Sora", handle: "sora.dev", initial: "S", tone: "rose" },
      time: relativeTime(120),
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
