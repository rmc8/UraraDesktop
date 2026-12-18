export type ComposeMode = "new" | "reply" | "quote";

export interface PostRef {
  uri: string;
  cid: string;
}

/** Base64-encoded image attachment passed to the `create_post` command. */
export interface ComposeImage {
  data: string;
  mimeType: string;
  alt: string;
  width?: number;
  height?: number;
}

export interface PublishOptions {
  images?: ComposeImage[];
  replyRoot?: PostRef;
  replyParent?: PostRef;
}
