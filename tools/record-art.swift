// Saves frames of the README artwork. Arguments: scene, width, height, seconds to skip, frames, output prefix.
import AppKit
import WebKit

let a = CommandLine.arguments
let size = NSRect(x: 0, y: 0, width: Double(a[2])!, height: Double(a[3])!)
let app = NSApplication.shared
app.setActivationPolicy(.prohibited)
let window = NSWindow(contentRect: size.offsetBy(dx: -6000, dy: -6000), styleMask: .borderless, backing: .buffered, defer: false)
let view = WKWebView(frame: size)
view.setValue(false, forKey: "drawsBackground")
window.contentView = view
window.orderFrontRegardless()
view.load(URLRequest(url: URL(string: "http://localhost:5847/art.html#\(a[1])")!))

let config = WKSnapshotConfiguration()
config.rect = size
func shoot(_ i: Int) {
  if i == Int(a[5])! { exit(0) }
  view.evaluateJavaScript("tick(40)") { _, error in
    if let error { print(error); exit(1) }
    view.takeSnapshot(with: config) { image, _ in
      let bitmap = NSBitmapImageRep(data: image!.tiffRepresentation!)!
      try! bitmap.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: a[6] + String(format: "%04d.png", i)))
      shoot(i + 1)
    }
  }
}
// Module and font loading use real time, the animation does not.
DispatchQueue.main.asyncAfter(deadline: .now() + 2.5) {
  view.evaluateJavaScript("tick(\(Double(a[4])! * 1000))") { _, error in
    if let error { print(error); exit(1) }
    shoot(0)
  }
}
DispatchQueue.main.asyncAfter(deadline: .now() + 90) { print("timed out"); exit(1) }
app.run()
