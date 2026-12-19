export interface ExternalLink {
  labelKey: string;
  url: string;
  handle: string;
  icon: string;
  mono?: boolean;
}

export interface SupportLink extends ExternalLink {
  id: "github" | "bmac" | "ofuse";
}

export const SUPPORT_LINKS: SupportLink[] = [
  {
    id: "github",
    labelKey: "support.github",
    url: "https://github.com/sponsors/rmc8",
    handle: "github.com/sponsors/rmc8",
    icon: "/support/github.svg",
    mono: true,
  },
  {
    id: "bmac",
    labelKey: "support.bmac",
    url: "https://buymeacoffee.com/rmc8",
    handle: "buymeacoffee.com/rmc8",
    icon: "/support/buy-me-a-coffee.svg",
    mono: true,
  },
  {
    id: "ofuse",
    labelKey: "support.ofuse",
    url: "https://ofuse.me/rmc8",
    handle: "ofuse.me/rmc8",
    icon: "/support/ofuse.svg",
  },
];

export const REPOSITORY_LINK: ExternalLink = {
  labelKey: "support.repository",
  url: "https://github.com/rmc8/UraraDesktop",
  handle: "github.com/rmc8/UraraDesktop",
  icon: "/support/github.svg",
  mono: true,
};
