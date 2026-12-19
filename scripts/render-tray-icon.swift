// Renders the monochrome Urara mark into a macOS menu-bar template icon.
// Usage: swift scripts/render-tray-icon.swift <monochrome-svg> <output-png>
import AppKit

let args = CommandLine.arguments
guard args.count >= 3 else {
    fputs("usage: render-tray-icon.swift <monochrome-svg> <output-png>\n", stderr)
    exit(1)
}
let input = URL(fileURLWithPath: args[1])
let output = URL(fileURLWithPath: args[2])

guard let image = NSImage(contentsOf: input) else {
    fputs("failed to load \(input.path)\n", stderr)
    exit(1)
}

// Tauri loads tray images at 1x, and the status bar caps them at 22pt. A 44px
// canvas therefore renders at 22pt on Retina (sharp) and 22px on 1x screens,
// with the mark inset to a comfortable menu-bar glyph size.
let canvas = 44
let logo = 40
let inset = CGFloat(canvas - logo) / 2

guard let rep = NSBitmapImageRep(
    bitmapDataPlanes: nil,
    pixelsWide: canvas,
    pixelsHigh: canvas,
    bitsPerSample: 8,
    samplesPerPixel: 4,
    hasAlpha: true,
    isPlanar: false,
    colorSpaceName: .deviceRGB,
    bytesPerRow: 0,
    bitsPerPixel: 0
), let context = NSGraphicsContext(bitmapImageRep: rep) else {
    fputs("failed to create bitmap context\n", stderr)
    exit(1)
}

NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = context
NSColor.clear.set()
NSRect(x: 0, y: 0, width: canvas, height: canvas).fill()
image.draw(in: NSRect(x: inset, y: inset, width: CGFloat(logo), height: CGFloat(logo)))
NSGraphicsContext.restoreGraphicsState()

guard let data = rep.representation(using: .png, properties: [:]) else {
    fputs("failed to encode PNG\n", stderr)
    exit(1)
}
do {
    try data.write(to: output)
} catch {
    fputs("failed to write \(output.path): \(error)\n", stderr)
    exit(1)
}
print("wrote \(output.path)")
