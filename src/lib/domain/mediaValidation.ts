const PNG_SIGNATURE = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];

export type AllowedImageMime = "image/jpeg" | "image/png" | "image/webp";

/** Detect an allowed image MIME type from the file signature bytes. */
export function detectImageMime(bytes: Uint8Array): AllowedImageMime | null {
  if (bytes.length >= 3 && bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff) {
    return "image/jpeg";
  }
  if (
    bytes.length >= PNG_SIGNATURE.length &&
    PNG_SIGNATURE.every((value, index) => bytes[index] === value)
  ) {
    return "image/png";
  }
  if (
    bytes.length >= 12 &&
    bytes[0] === 0x52 &&
    bytes[1] === 0x49 &&
    bytes[2] === 0x46 &&
    bytes[3] === 0x46 &&
    bytes[8] === 0x57 &&
    bytes[9] === 0x45 &&
    bytes[10] === 0x42 &&
    bytes[11] === 0x50
  ) {
    return "image/webp";
  }
  return null;
}

/** Return true when the file starts with a valid MP4 (ISO BMFF) signature. */
export function isMp4Signature(bytes: Uint8Array): boolean {
  return (
    bytes.length >= 12 &&
    bytes[4] === 0x66 &&
    bytes[5] === 0x74 &&
    bytes[6] === 0x79 &&
    bytes[7] === 0x70
  );
}

/** Read the leading bytes of a file for signature validation. */
export async function readFileHeader(file: File, length = 16): Promise<Uint8Array> {
  return new Uint8Array(await file.slice(0, length).arrayBuffer());
}

/** Validate that an image file's bytes match a supported image format. */
export async function isValidImageFile(file: File): Promise<boolean> {
  const header = await readFileHeader(file);
  return detectImageMime(header) !== null;
}

/** Validate that a video file's bytes match an MP4 signature. */
export async function isValidMp4File(file: File): Promise<boolean> {
  const header = await readFileHeader(file);
  return isMp4Signature(header);
}
