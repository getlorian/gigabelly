import SwiftUI
import WidgetKit

struct DiskTimeline: TimelineProvider {
    func placeholder(in context: Context) -> DiskEntry {
        DiskEntry(date: .now, disk: Disk(free: 180_000_000_000, total: 500_000_000_000))
    }
    func getSnapshot(in context: Context, completion: @escaping (DiskEntry) -> Void) {
        completion(DiskEntry(date: .now, disk: Disk.read()))
    }
    func getTimeline(in context: Context, completion: @escaping (Timeline<DiskEntry>) -> Void) {
        // macOS limits how often widgets run, so it may take longer than this.
        completion(Timeline(entries: [DiskEntry(date: .now, disk: Disk.read())], policy: .after(.now + 15 * 60)))
    }
}

private struct Sized: View {
    @Environment(\.widgetFamily) private var family
    let entry: DiskEntry

    var body: some View {
        let view = DiskView(disk: entry.disk, wide: family == .systemMedium)
        if #available(macOS 14, *) {
            view.containerBackground(.background, for: .widget)
        } else {
            view.padding()
        }
    }
}

@main
struct DiskWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "disk", provider: DiskTimeline()) { Sized(entry: $0) }
            .configurationDisplayName("GigaBelly")
            .description(LocalizedStringKey("description"))
            .supportedFamilies([.systemSmall, .systemMedium])
    }
}
