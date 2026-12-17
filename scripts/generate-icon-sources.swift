// Generates platform-tailored icon sources from the Urara logo.
// Usage: swift scripts/generate-icon-sources.swift <source-image> <output-dir>
import AppKit
import CoreGraphics
import ImageIO
import UniformTypeIdentifiers

let args = CommandLine.arguments
guard args.count >= 3 else {
    fputs("usage: generate-icon-sources.swift <source-image> <output-dir>\n", stderr)
    exit(1)
}
let sourcePath = args[1]
let outputDir = URL(fileURLWithPath: args[2], isDirectory: true)

guard let sourceData = CGImageSourceCreateWithURL(URL(fileURLWithPath: sourcePath) as CFURL, nil),
      let sourceImage = CGImageSourceCreateImageAtIndex(sourceData, 0, nil)
else {
    fputs("failed to load \(sourcePath)\n", stderr)
    exit(1)
}

/// Crop the artwork to its non-white bounding box so every target can position
/// the logo by its visible size rather than the JPEG canvas.
func cropToArtwork(_ image: CGImage) -> CGImage {
    let width = image.width
    let height = image.height
    let bytesPerRow = width * 4
    var pixels = [UInt8](repeating: 0, count: height * bytesPerRow)
    let colorSpace = CGColorSpaceCreateDeviceRGB()
    pixels.withUnsafeMutableBytes { buffer in
        let context = CGContext(
            data: buffer.baseAddress,
            width: width,
            height: height,
            bitsPerComponent: 8,
            bytesPerRow: bytesPerRow,
            space: colorSpace,
            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
        )!
        context.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))
    }

    var minX = width
    var minY = height
    var maxX = 0
    var maxY = 0
    for y in 0..<height {
        for x in 0..<width {
            let offset = y * bytesPerRow + x * 4
            let r = Int(pixels[offset])
            let g = Int(pixels[offset + 1])
            let b = Int(pixels[offset + 2])
            if min(r, g, b) < 235 {
                minX = min(minX, x)
                minY = min(minY, y)
                maxX = max(maxX, x)
                maxY = max(maxY, y)
            }
        }
    }
    guard maxX > minX, maxY > minY else { return image }
    let bounding = CGRect(x: minX, y: minY, width: maxX - minX + 1, height: maxY - minY + 1)
    return image.cropping(to: bounding) ?? image
}

let logo = cropToArtwork(sourceImage)

func makeContext(_ size: Int) -> CGContext {
    let colorSpace = CGColorSpace(name: CGColorSpace.sRGB)!
    return CGContext(
        data: nil,
        width: size,
        height: size,
        bitsPerComponent: 8,
        bytesPerRow: 0,
        space: colorSpace,
        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
    )!
}

func writePNG(_ image: CGImage, _ name: String) {
    let url = outputDir.appendingPathComponent(name)
    guard let destination = CGImageDestinationCreateWithURL(
        url as CFURL,
        UTType.png.identifier as CFString,
        1,
        nil
    ) else {
        fputs("failed to create \(name)\n", stderr)
        exit(1)
    }
    CGImageDestinationAddImage(destination, image, nil)
    guard CGImageDestinationFinalize(destination) else {
        fputs("failed to write \(name)\n", stderr)
        exit(1)
    }
    print("wrote \(url.path)")
}

func centeredBox(_ size: Int, _ ratio: CGFloat) -> CGRect {
    let side = CGFloat(size) * ratio
    let inset = (CGFloat(size) - side) / 2
    return CGRect(x: inset, y: inset, width: side, height: side)
}

func drawLogo(_ context: CGContext, in box: CGRect) {
    let logoWidth = CGFloat(logo.width)
    let logoHeight = CGFloat(logo.height)
    let scale = min(box.width / logoWidth, box.height / logoHeight)
    let width = logoWidth * scale
    let height = logoHeight * scale
    let rect = CGRect(
        x: box.midX - width / 2,
        y: box.midY - height / 2,
        width: width,
        height: height
    )
    context.interpolationQuality = .high
    context.draw(logo, in: rect)
}

func roundedPath(_ rect: CGRect, radius: CGFloat) -> CGPath {
    CGPath(roundedRect: rect, cornerWidth: radius, cornerHeight: radius, transform: nil)
}

// 1. Square opaque icon: iOS (OS applies mask), Windows, Linux, generic PNGs.
do {
    let size = 1024
    let context = makeContext(size)
    context.setFillColor(CGColor(red: 1, green: 1, blue: 1, alpha: 1))
    context.fill(CGRect(x: 0, y: 0, width: size, height: size))
    drawLogo(context, in: centeredBox(size, 0.62))
    writePNG(context.makeImage()!, "app-icon.png")
}

// 2. macOS: padded rounded tile with a soft neutral shadow, transparent outside.
do {
    let size = 1024
    let context = makeContext(size)
    let tile = CGRect(x: 100, y: 100, width: 824, height: 824)
    let radius: CGFloat = 185
    let path = roundedPath(tile, radius: radius)

    context.saveGState()
    context.setShadow(
        offset: CGSize(width: 0, height: -12),
        blur: 28,
        color: CGColor(red: 0, green: 0, blue: 0, alpha: 0.28)
    )
    context.addPath(path)
    context.setFillColor(CGColor(red: 1, green: 1, blue: 1, alpha: 1))
    context.fillPath()
    context.restoreGState()

    context.saveGState()
    context.addPath(path)
    context.clip()
    drawLogo(context, in: centeredBox(size, 0.5))
    context.restoreGState()
    writePNG(context.makeImage()!, "macos-icon.png")
}

/// Render the artwork at `size`, then convert the white JPEG matte into alpha
/// so the result works over an adaptive-icon background.
func transparentLogo(size: Int, logoRatio: CGFloat, monochrome: Bool) -> CGImage {
    let context = makeContext(size)
    context.interpolationQuality = .high
    let box = centeredBox(size, logoRatio)
    let logoWidth = CGFloat(logo.width)
    let logoHeight = CGFloat(logo.height)
    let scale = min(box.width / logoWidth, box.height / logoHeight)
    let width = logoWidth * scale
    let height = logoHeight * scale
    let rect = CGRect(
        x: box.midX - width / 2,
        y: box.midY - height / 2,
        width: width,
        height: height
    )
    context.draw(logo, in: rect)

    let bytesPerRow = size * 4
    let data = context.data!.bindMemory(to: UInt8.self, capacity: size * bytesPerRow)
    for index in stride(from: 0, to: size * bytesPerRow, by: 4) {
        if data[index + 3] == 0 { continue }
        let r = Int(data[index])
        let g = Int(data[index + 1])
        let b = Int(data[index + 2])
        // Ignore JPEG noise near white and keep the matte fully opaque on the logo.
        let white = min(r, g, b)
        let alpha = min(255, max(0, (245 - white) * 255 / 215))
        if alpha == 0 {
            data[index] = 0
            data[index + 1] = 0
            data[index + 2] = 0
            data[index + 3] = 0
            continue
        }
        if monochrome {
            data[index] = UInt8(alpha)
            data[index + 1] = UInt8(alpha)
            data[index + 2] = UInt8(alpha)
        } else {
            let inv = 255 - alpha
            data[index] = UInt8(max(0, r - inv))
            data[index + 1] = UInt8(max(0, g - inv))
            data[index + 2] = UInt8(max(0, b - inv))
        }
        data[index + 3] = UInt8(alpha)
    }
    return context.makeImage()!
}

// 3. Android adaptive icon layers (108dp canvas, artwork within the safe zone).
do {
    writePNG(transparentLogo(size: 432, logoRatio: 0.6, monochrome: false), "android-fg.png")
    writePNG(transparentLogo(size: 432, logoRatio: 0.6, monochrome: true), "android-mono.png")
    let context = makeContext(432)
    context.setFillColor(CGColor(red: 1, green: 1, blue: 1, alpha: 1))
    context.fill(CGRect(x: 0, y: 0, width: 432, height: 432))
    writePNG(context.makeImage()!, "android-bg.png")
}
