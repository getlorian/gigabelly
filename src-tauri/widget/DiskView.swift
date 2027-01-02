import SwiftUI
import WidgetKit

struct Disk {
    let free: Int64
    let total: Int64

    var used: Double { total > 0 ? 1 - Double(free) / Double(total) : 0 }

    /// Key of the sentence about the state of the disk. Same limits as `verdict` in space.ts.
    var verdict: String {
        let part = 1 - used
        if free < 10_000_000_000 || (part < 0.05 && free < 100_000_000_000) { return "full" }
        if part <= 0.1 || (part <= 0.15 && free < 100_000_000_000) { return "low" }
        return part >= 0.5 ? "plenty" : "fine"
    }

    static func read() -> Disk? {
        let keys: Set<URLResourceKey> = [.volumeTotalCapacityKey, .volumeAvailableCapacityKey, .volumeAvailableCapacityForImportantUsageKey]
        guard let v = try? URL(fileURLWithPath: "/").resourceValues(forKeys: keys), let total = v.volumeTotalCapacity, total > 0 else { return nil }
        // The same number as in the app: it includes what macOS clears by itself. It is 0
        // when the system cannot tell.
        let free = v.volumeAvailableCapacityForImportantUsage.flatMap { $0 > 0 ? $0 : nil } ?? Int64(v.volumeAvailableCapacity ?? 0)
        return Disk(free: min(free, Int64(total)), total: Int64(total))
    }
}

struct DiskEntry: TimelineEntry {
    let date: Date
    let disk: Disk?
}

struct DiskView: View {
    let disk: Disk?
    let wide: Bool

    /// `BRAND` in ui/src/brand.ts.
    private static let orange = Color(red: 1, green: 113 / 255, blue: 57 / 255)

    var body: some View {
        if wide {
            HStack(spacing: 14) {
                // The drawing leaves room for the largest body and for the hat.
                belly.padding(.top, -34).padding(.leading, -12).padding(.bottom, -6)
                VStack(alignment: .leading, spacing: 9) {
                    if let disk {
                        Text(NSLocalizedString(disk.verdict, comment: "")).font(.system(size: 13, weight: .medium)).lineLimit(2).minimumScaleFactor(0.8)
                    }
                    numbers
                    bar
                }
            }
        } else {
            VStack(alignment: .leading, spacing: 8) {
                belly.padding(.top, -28).padding(.leading, -12).frame(maxWidth: .infinity, alignment: .leading)
                numbers
                bar
            }
        }
    }

    /// The drawing closest to the real usage. Made by ui/icon.mjs.
    private var belly: some View {
        let percent = (disk?.used ?? 0.4) * 100
        let step = [15, 40, 70, 90, 100].min { abs(Double($0) - percent) < abs(Double($1) - percent) }!
        let image = Bundle.main.url(forResource: "belly-\(step)", withExtension: "png").flatMap(NSImage.init(contentsOf:)) ?? NSImage()
        return Image(nsImage: image).resizable().inFullColor().scaledToFit().accessibilityHidden(true)
    }

    private var numbers: some View {
        VStack(alignment: .leading, spacing: 1) {
            Text(disk.map { size($0.free) } ?? "–")
                .font(.system(size: wide ? 34 : 24, weight: .light, design: .rounded))
                .monospacedDigit()
                .lineLimit(1)
                .minimumScaleFactor(0.6)
            Text(caption).font(.system(size: 12)).foregroundStyle(.secondary).lineLimit(1).minimumScaleFactor(0.8)
        }
        .accessibilityElement(children: .combine)
    }

    /// Cut to about three digits, such as 366 GB or 45.2 GB.
    private func size(_ bytes: Int64) -> String {
        let step: Int64 = bytes >= 100_000_000_000 ? 1_000_000_000 : 100_000_000
        return (bytes / step * step).formatted(.byteCount(style: .file))
    }

    private var caption: String {
        guard let disk else { return NSLocalizedString("unknown", comment: "") }
        // Rounded down, so that a disk with space left never shows 100%.
        let percent = (floor(disk.used * 100) / 100).formatted(.percent.precision(.fractionLength(0)))
        return String(format: NSLocalizedString("free, %@ full", comment: ""), percent)
    }

    private var bar: some View {
        GeometryReader { g in
            Capsule().fill(.primary.opacity(0.12))
            Capsule().fill(Self.orange).frame(width: max(g.size.height, g.size.width * (disk?.used ?? 0)))
        }
        .frame(height: 6)
        .accessibilityHidden(true)
    }
}

private extension Image {
    /// Tinted widgets would otherwise show the drawing as a plain silhouette.
    @ViewBuilder func inFullColor() -> some View {
        if #available(macOS 15, *) {
            widgetAccentedRenderingMode(.fullColor)
        } else {
            self
        }
    }
}
