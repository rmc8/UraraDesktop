export interface SupportLink {
  id: "github" | "bmac" | "ofuse";
  labelKey: string;
  url: string;
  handle: string;
}

export const SUPPORT_LINKS: SupportLink[] = [
  {
    id: "github",
    labelKey: "support.github",
    url: "https://github.com/sponsors/rmc8",
    handle: "github.com/sponsors/rmc8",
  },
  {
    id: "bmac",
    labelKey: "support.bmac",
    url: "https://buymeacoffee.com/rmc8",
    handle: "buymeacoffee.com/rmc8",
  },
  {
    id: "ofuse",
    labelKey: "support.ofuse",
    url: "https://ofuse.me/rmc8",
    handle: "ofuse.me/rmc8",
  },
];
