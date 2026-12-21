import Cocoa
import CoreGraphics

func usage() -> Never { print("ev win <pid> | ev <cmd> x y args"); exit(1) }
let a = CommandLine.arguments
if a.count < 2 { usage() }

func winInfo(pid: Int32) -> [[String: Any]] {
  let l = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
  return l.filter { ($0[kCGWindowOwnerPID as String] as? Int32) == pid }
}
if a[1] == "win" {
  for w in winInfo(pid: Int32(a[2])!) { print(w[kCGWindowNumber as String]!, w[kCGWindowName as String] ?? "", w[kCGWindowBounds as String]!, w[kCGWindowLayer as String]!) }
  exit(0)
}
let src = CGEventSource(stateID: .hidSystemState)
func sleepMs(_ ms: Double) { usleep(UInt32(ms * 1000)) }
var flags: CGEventFlags = []
func scroll(dx: Int, dy: Int, phase: Int, mom: Int, at p: CGPoint, alt: Bool) {
  guard let e = CGEvent(scrollWheelEvent2Source: src, units: .pixel, wheelCount: 2, wheel1: Int32(dy), wheel2: Int32(dx), wheel3: 0) else { return }
  e.setIntegerValueField(.scrollWheelEventIsContinuous, value: 1)
  e.setIntegerValueField(.scrollWheelEventScrollPhase, value: Int64(phase))
  e.setIntegerValueField(.scrollWheelEventMomentumPhase, value: Int64(mom))
  e.location = p
  e.flags = alt ? .maskAlternate : []
  e.post(tap: .cghidEventTap)
}
func key(_ code: CGKeyCode, down: Bool, flags f: CGEventFlags = []) {
  let e = CGEvent(keyboardEventSource: src, virtualKey: code, keyDown: down)!
  e.flags = f
  e.post(tap: .cghidEventTap)
}
func alt(_ down: Bool) {
  let e = CGEvent(keyboardEventSource: src, virtualKey: 58, keyDown: down)!
  e.type = .flagsChanged
  e.flags = down ? .maskAlternate : []
  e.post(tap: .cghidEventTap)
}
// axis: "x" sideways or "y"; sign: +1/-1
func stroke(axis: String, total: Int, n: Int, sign: Int, at p: CGPoint, alt useAlt: Bool, momentum: Int) {
  // finger phase: ease-in/out distribution
  var sent = 0
  for i in 0..<n {
    let t0 = Double(i) / Double(n), t1 = Double(i + 1) / Double(n)
    let s = { (t: Double) in (1 - cos(t * .pi)) / 2 }
    let target = Int((s(t1) * Double(total)).rounded())
    var d = target - sent; if d == 0 { d = 0 }
    sent = target
    let v = d * sign
    scroll(dx: axis == "x" ? v : 0, dy: axis == "y" ? v : 0, phase: i == 0 ? 1 : 2, mom: 0, at: p, alt: useAlt)
    _ = t0
    sleepMs(16)
  }
  scroll(dx: 0, dy: 0, phase: 4, mom: 0, at: p, alt: useAlt)
  if momentum > 0 { sleepMs(16); tail(axis: axis, start: max(6, total / 30), n: momentum, sign: sign, at: p, alt: useAlt) }
}
func tail(axis: String, start: Int, n: Int, sign: Int, at p: CGPoint, alt useAlt: Bool) {
  var d = Double(start)
  for i in 0..<n {
    let v = max(1, Int(d.rounded())) * sign
    scroll(dx: axis == "x" ? v : 0, dy: axis == "y" ? v : 0, phase: 0, mom: i == 0 ? 1 : 2, at: p, alt: useAlt)
    d *= 0.93
    sleepMs(16)
  }
  scroll(dx: 0, dy: 0, phase: 0, mom: 3, at: p, alt: useAlt)
}
func notch(axis: String, lines: Int, at p: CGPoint, alt useAlt: Bool) {
  guard let e = CGEvent(scrollWheelEvent2Source: src, units: .line, wheelCount: 2, wheel1: Int32(axis == "y" ? lines : 0), wheel2: Int32(axis == "x" ? lines : 0), wheel3: 0) else { return }
  e.location = p
  e.flags = useAlt ? .maskAlternate : []
  e.post(tap: .cghidEventTap)
}
// ev <cmd> x y [axis sign alt]
// cmds: short long tail two notch altdown altup esc altj key:<code> move
let cmd = a[1]
func arg(_ i: Int, _ d: String) -> String { a.count > i ? a[i] : d }
let p = CGPoint(x: Double(arg(2, "0"))!, y: Double(arg(3, "0"))!)
let axis = arg(4, "x"); let sign = Int(arg(5, "1"))!; let useAlt = arg(6, "0") == "1"
switch cmd {
case "move": CGWarpMouseCursorPosition(p)
case "short": stroke(axis: axis, total: Int(arg(7, "30"))!, n: 6, sign: sign, at: p, alt: useAlt, momentum: 0)
case "nudge": stroke(axis: axis, total: Int(arg(7, "10"))!, n: 4, sign: sign, at: p, alt: useAlt, momentum: 0)
case "long": stroke(axis: axis, total: 400, n: 25, sign: sign, at: p, alt: useAlt, momentum: 40)
case "tail": tail(axis: axis, start: 20, n: 40, sign: sign, at: p, alt: useAlt)
case "two": stroke(axis: axis, total: 120, n: 8, sign: sign, at: p, alt: useAlt, momentum: 0); sleepMs(Double(arg(7, "150"))!); stroke(axis: axis, total: 120, n: 8, sign: sign, at: p, alt: useAlt, momentum: 0)
case "notch": notch(axis: axis, lines: Int(arg(7, "1"))!, at: p, alt: useAlt)
case "altdown": alt(true)
case "altup": alt(false)
case "esc": key(53, down: true, flags: flags); sleepMs(30); key(53, down: false)
case "escalt": key(53, down: true, flags: .maskAlternate); sleepMs(30); key(53, down: false, flags: .maskAlternate)
case "altj": alt(true); sleepMs(40); key(38, down: true, flags: .maskAlternate); key(38, down: false, flags: .maskAlternate); sleepMs(40); alt(false)
case "click": for d in [CGEventType.leftMouseDown, .leftMouseUp] { let e = CGEvent(mouseEventSource: src, mouseType: d, mouseCursorPosition: p, mouseButton: .left)!; e.post(tap: .cghidEventTap); sleepMs(40) }
default: usage()
}
