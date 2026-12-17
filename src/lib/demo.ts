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

export const demoPosts: DemoPost[] = [
  {
    id: "p1",
    author: { name: "K", handle: "k.rmc-8.com", initial: "K", tone: "teal" },
    time: "12分前",
    text: "Urara Desktop のデザインシェルを組みました。落ち着いた既定の見た目で、必要なときにだけ機能が寄り添う感じにしたい。",
    embed: {
      kind: "standard-site",
      site: "Scriptone",
      title: "Blueskyのクライアントアプリを作った",
      description:
        "古き良きTwitterのように多機能で、自分好みにカスタマイズできるクライアントを目指して。Android 版の記録と、これからの展望。",
      meta: "記事 · 読了 1分",
      tone: "teal",
    },
    stats: { replies: 3, reposts: 12, likes: 48 },
    liked: true,
  },
  {
    id: "p2",
    author: { name: "Mina", handle: "mina.example", initial: "M", tone: "amber" },
    time: "48分前",
    text: "PC 版はキーボードだけで流し読みできるのが心地いい。Zen モードと組み合わせると、静かにタイムラインを眺められる。",
    stats: { replies: 1, reposts: 4, likes: 23 },
  },
  {
    id: "p3",
    author: { name: "Sora", handle: "sora.dev", initial: "S", tone: "rose" },
    time: "2時間前",
    text: "OAuth + DPoP でログインするデスクトップクライアント、セキュリティ的にも安心感がある。Standard.site の記事カードもそのまま読めるのが良い。",
    stats: { replies: 6, reposts: 9, likes: 71 },
    bookmarked: true,
  },
];

export const railShortcuts = [
  { keys: ["⌘", "K"], label: "検索 / コマンド" },
  { keys: ["C"], label: "投稿を作成" },
  { keys: ["G", "H"], label: "ホームへ戻る" },
  { keys: ["?"], label: "ショートカット一覧" },
];
