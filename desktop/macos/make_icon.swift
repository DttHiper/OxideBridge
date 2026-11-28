import AppKit
import CoreGraphics
import Foundation
import ImageIO
import UniformTypeIdentifiers

guard CommandLine.arguments.count >= 2 else {
    fputs("Usage: make_icon.swift <output_icns_path>\n", stderr)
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

    if size >= 32 {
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

func appendU32BE(_ buf: inout Data, _ v: UInt32) {
    var be = v.bigEndian
    withUnsafeBytes(of: &be) { buf.append(contentsOf: $0) }
}

// Standard macOS ICNS PNG chunk types
let chunks: [(String, Int)] = [
    ("ic11", 32),   // 16x16@2x
    ("ic12", 64),   // 32x32@2x
    ("ic07", 128),  // 128x128
    ("ic13", 256),  // 128x128@2x
    ("ic08", 256),  // 256x256
    ("ic14", 512),  // 256x256@2x
    ("ic09", 512),  // 512x512
    ("ic10", 1024), // 512x512@2x
]

var body = Data()
for (tag, px) in chunks {
    let png = try renderPNG(size: px)
    body.append(contentsOf: tag.utf8)
    appendU32BE(&body, UInt32(8 + png.count))
    body.append(png)
}

var icns = Data()
icns.append(contentsOf: "icns".utf8)
appendU32BE(&icns, UInt32(8 + body.count))
icns.append(body)

try icns.write(to: URL(fileURLWithPath: outputPath))
