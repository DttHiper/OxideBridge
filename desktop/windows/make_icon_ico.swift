import AppKit
import CoreGraphics
import Foundation
import ImageIO
import UniformTypeIdentifiers

guard CommandLine.arguments.count >= 2 else {
    fputs("Usage: make_icon_ico.swift <output_ico_path>\n", stderr)
    exit(1)
}

let outputPath = CommandLine.arguments[1]

func renderPNG(size: Int) throws -> Data {
    let s = CGFloat(size)
    let colorSpace = CGColorSpaceCreateDeviceRGB()
    let bitmapInfo = CGImageAlphaInfo.premultipliedLast.rawValue
    guard let ctx = CGContext(
        data: nil,
        width: size,
        height: size,
        bitsPerComponent: 8,
        bytesPerRow: size * 4,
        space: colorSpace,
        bitmapInfo: bitmapInfo
    ) else {
        throw NSError(domain: "OxideIcon", code: 1)
    }

    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(cgContext: ctx, flipped: false)

    let rect = NSRect(x: 0, y: 0, width: s, height: s)
    let inset = s * 0.06
    let card = rect.insetBy(dx: inset, dy: inset)
    let radius = s * 0.22
    let path = NSBezierPath(roundedRect: card, xRadius: radius, yRadius: radius)

    let bgGrad = NSGradient(
        starting: NSColor(calibratedRed: 0.07, green: 0.10, blue: 0.17, alpha: 1.0),
        ending: NSColor(calibratedRed: 0.04, green: 0.06, blue: 0.10, alpha: 1.0)
    )
    bgGrad?.draw(in: path, angle: -90)

    NSColor(calibratedWhite: 1.0, alpha: 0.14).setStroke()
    path.lineWidth = max(1.0, s * 0.015)
    path.stroke()

    if size >= 24 {
        let font = NSFont.monospacedSystemFont(ofSize: s * 0.23, weight: .bold)
        let cppAttr: [NSAttributedString.Key: Any] = [
            .font: font,
            .foregroundColor: NSColor(calibratedRed: 0.23, green: 0.51, blue: 0.96, alpha: 1.0),
        ]
        let rsAttr: [NSAttributedString.Key: Any] = [
            .font: font,
            .foregroundColor: NSColor(calibratedRed: 0.98, green: 0.45, blue: 0.09, alpha: 1.0),
        ]
        let arrowAttr: [NSAttributedString.Key: Any] = [
            .font: NSFont.systemFont(ofSize: s * 0.18, weight: .semibold),
            .foregroundColor: NSColor(calibratedWhite: 0.85, alpha: 0.9),
        ]

        NSAttributedString(string: "C++", attributes: cppAttr).draw(at: NSPoint(x: s * 0.16, y: s * 0.50))
        NSAttributedString(string: "⇄", attributes: arrowAttr).draw(at: NSPoint(x: s * 0.42, y: s * 0.34))
        NSAttributedString(string: "Rs", attributes: rsAttr).draw(at: NSPoint(x: s * 0.54, y: s * 0.22))
    }

    NSGraphicsContext.restoreGraphicsState()

    let data = NSMutableData()
    guard let cgImage = ctx.makeImage(),
          let dest = CGImageDestinationCreateWithData(data, UTType.png.identifier as CFString, 1, nil)
    else {
        throw NSError(domain: "OxideIcon", code: 2)
    }
    CGImageDestinationAddImage(dest, cgImage, nil)
    if !CGImageDestinationFinalize(dest) {
        throw NSError(domain: "OxideIcon", code: 3)
    }
    return data as Data
}

func appendU16LE(_ buf: inout Data, _ v: UInt16) {
    var le = v.littleEndian
    withUnsafeBytes(of: &le) { buf.append(contentsOf: $0) }
}

func appendU32LE(_ buf: inout Data, _ v: UInt32) {
    var le = v.littleEndian
    withUnsafeBytes(of: &le) { buf.append(contentsOf: $0) }
}

// Windows ICO with PNG-compressed images (supported since Windows Vista)
let sizes = [16, 32, 48, 64, 128, 256]
var images: [(Int, Data)] = []
for px in sizes {
    images.append((px, try renderPNG(size: px)))
}

var ico = Data()
// ICONDIR header (6 bytes)
appendU16LE(&ico, 0) // reserved
appendU16LE(&ico, 1) // type = 1 (ICO)
appendU16LE(&ico, UInt16(images.count))

var offset = UInt32(6 + images.count * 16)
for (px, png) in images {
    let dim: UInt8 = px >= 256 ? 0 : UInt8(px)
    ico.append(dim)          // bWidth
    ico.append(dim)          // bHeight
    ico.append(0)            // bColorCount
    ico.append(0)            // bReserved
    appendU16LE(&ico, 1)     // wPlanes
    appendU16LE(&ico, 32)    // wBitCount
    appendU32LE(&ico, UInt32(png.count)) // dwBytesInRes
    appendU32LE(&ico, offset)            // dwImageOffset
    offset += UInt32(png.count)
}

for (_, png) in images {
    ico.append(png)
}

try ico.write(to: URL(fileURLWithPath: outputPath))
