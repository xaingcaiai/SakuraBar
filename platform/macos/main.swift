import AppKit
import QuartzCore
import CoreGraphics
import ServiceManagement

// Main-thread window. All pixels come from the same Rust compositor as on Windows.
final class PetView: NSView {
    weak var owner: Companion?
    var grab: CGFloat?
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
    override func mouseDown(with e: NSEvent) {
        guard let app = owner, !app.flag("locked") else { return }
        grab = NSEvent.mouseLocation.x - app.panel.frame.minX
    }
    override func mouseDragged(with e: NSEvent) {
        guard let app = owner, let dx = grab else { return }
        let f = app.screen.frame
        let k = (NSEvent.mouseLocation.x - dx - f.minX) / max(1, f.width - app.panel.frame.width)
        var p = app.cfg["positions"] as? [String: Double] ?? [:]
        p[app.key] = Double(max(0, min(1, k)))
        app.cfg["positions"] = p
        app.update()
    }
    override func mouseUp(with e: NSEvent) { grab = nil; owner?.save() }
    override func rightMouseDown(with e: NSEvent) {
        if let m = owner?.status.menu { NSMenu.popUpContextMenu(m, with: e, for: self) }
    }
}
final class Companion: NSObject, NSApplicationDelegate {
    let panel = NSPanel(contentRect: .zero, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
    let status = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
    let view = PetView()
    let home = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0].appendingPathComponent("SakuraBar")
    var file: URL { home.appendingPathComponent("config.json") }
    var cfg: [String: Any] = [:]
    var engine: UnsafeMutableRawPointer!
    var screen: NSScreen {
        NSScreen.screens.first(where: { id($0) == (cfg["screen"] as? String ?? "") }) ?? NSScreen.screens[0]
    }
    func id(_ s: NSScreen) -> String { String(describing: s.deviceDescription[NSDeviceDescriptionKey("NSScreenNumber")] ?? 0) }
    var key: String { id(screen) }
    var frames: Timer?
    var poll: Timer?
    var last = CACurrentMediaTime()
    var dockHeight: CGFloat = 56
    var lift: CGFloat = 0
    var count: Int32 = 0
    var open = true
    var hidden = false
    var full = false
    var dirty = true
    var hand: CGFloat = 0
    var alpha = Data()
    var iw = 0
    var ih = 0
    func flag(_ k: String) -> Bool { cfg[k] as? Bool ?? false }
    func number(_ k: String) -> Int { (cfg[k] as? NSNumber)?.intValue ?? 0 }
    func applicationDidFinishLaunching(_ note: Notification) {
        if let bundle = Bundle.main.bundleIdentifier, NSRunningApplication.runningApplications(withBundleIdentifier: bundle).count > 1 { NSApp.terminate(nil); return }
        try? FileManager.default.createDirectory(at: home, withIntermediateDirectories: true)
        engine = home.path.withCString { sb_open($0) }
        if let d = try? Data(contentsOf: file), let raw = try? JSONSerialization.jsonObject(with: d) { cfg = raw as? [String: Any] ?? [:] }
        panel.isOpaque = false; panel.backgroundColor = .clear; panel.hasShadow = false
        panel.hidesOnDeactivate = false; panel.level = .statusBar
        panel.collectionBehavior = [.canJoinAllSpaces,.fullScreenAuxiliary,.stationary,.ignoresCycle]
        view.owner = self; view.wantsLayer = true; panel.contentView = view
        let image = NSImage(named: "lit")
        image?.size = NSSize(width: 19,height: 19); status.button?.image = image
        if image == nil { status.button?.title = "桜" }
        for event in [NSWorkspace.didLaunchApplicationNotification, NSWorkspace.didTerminateApplicationNotification, NSWorkspace.activeSpaceDidChangeNotification, NSWorkspace.didWakeNotification, NSWorkspace.didActivateApplicationNotification] {
            NSWorkspace.shared.notificationCenter.addObserver(self, selector: #selector(refresh), name: event, object: nil)
        }
        NotificationCenter.default.addObserver(self, selector: #selector(refresh), name: NSApplication.didChangeScreenParametersNotification, object: nil)
        refresh()
        poll = Timer.scheduledTimer(withTimeInterval: 0.12, repeats: true) { [weak self] _ in self?.probe() }
    }
    @objc func refresh() {
        dirty = true
        let apps = NSWorkspace.shared.runningApplications.filter { $0.activationPolicy == .regular && $0.processIdentifier != ProcessInfo.processInfo.processIdentifier }
        count = Int32(Set(apps.map { $0.bundleIdentifier ?? String($0.processIdentifier) }).count)
        menu(); probe()
    }
    func probe() {
        guard !NSScreen.screens.isEmpty else { return }
        let s = screen, f = s.frame
        let old = lift, oldSize = dockHeight, oldCount = count
        let gap = max(0, s.visibleFrame.minY - f.minY)
        let dock = NSRunningApplication.runningApplications(withBundleIdentifier: "com.apple.dock").first?.processIdentifier
        let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String:Any]] ?? []
        let base = NSScreen.screens[0].frame.maxY
        var detected: CGFloat = 0
        var num = 0
        full = false
        let active = NSWorkspace.shared.frontmostApplication?.processIdentifier
        for w in windows {
            guard let bounds = w[kCGWindowBounds as String] as? NSDictionary, let box = CGRect(dictionaryRepresentation: bounds as CFDictionary), let pid = w[kCGWindowOwnerPID as String] as? Int32 else { continue }
            let rect = CGRect(x: box.minX, y: base - box.maxY, width: box.width,height: box.height)
            if pid == dock && rect.width > rect.height * 2 && rect.height < 240 && abs(rect.minY - f.minY) < 230 && rect.intersects(f) {
                detected = max(detected,rect.maxY - f.minY)
            }
            if (w[kCGWindowLayer as String] as? Int) == 0 && rect.width > 48 && rect.height > 32 {
                num += 1
                if pid == active && rect.insetBy(dx: -1,dy: -1).contains(f) { full = true }
            }
        }
        if number("mode") == 1 { count = Int32(num) }
        let side = s.visibleFrame.minX > f.minX + 5 || s.visibleFrame.maxX < f.maxX - 5
        if gap > 3 { dockHeight = min(130,gap) }
        else if detected > 18 { dockHeight = min(130,max(dockHeight,detected)) }
        lift = side ? 0 : min(170,max(gap,detected))
        if !flag("follow") { lift = dockHeight }
        if lift != old || side { open = side || (lift > 2 && lift >= old) }
        if lift <= 2 && !side { open = false }
        if old != lift || oldSize != dockHeight || oldCount != count { dirty = true }
        update()
    }
    func update() {
        let s = screen, f = s.frame, k = s.backingScaleFactor
        let mode = number("hide")
        if hidden || (flag("full") && full) || (mode == 2 && lift <= 2) {
            panel.orderOut(nil); frames?.invalidate(); frames = nil; dirty = true; return
        }
        let now = CACurrentMediaTime()
        if dirty || frames != nil {
            let dt = Float(min(0.05, now - last) * 1000)
            last = now; dirty = false
            var info = [Int32](repeating: 0,count: 4)
            let scale = Float(min(82,max(36,dockHeight)) / 132 * k)
            guard let bytes = sb_draw(engine,count,open ? 1 : 0,scale,dt,&info) else { return }
            iw = Int(info[0]); ih = Int(info[1]); hand = CGFloat(info[2])/k
            alpha = Data(bytes: bytes,count: iw*ih*4)
            let provider = CGDataProvider(data: alpha as CFData)!
            let flags = CGBitmapInfo.byteOrder32Little.union(CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedFirst.rawValue))
            let image = CGImage(width: iw,height: ih,bitsPerComponent: 8,bitsPerPixel: 32,bytesPerRow: iw*4,space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: flags,provider: provider,decode: nil,shouldInterpolate: true,intent: .defaultIntent)
            CATransaction.begin(); CATransaction.setDisableActions(true)
            panel.setContentSize(NSSize(width:CGFloat(iw)/k,height:CGFloat(ih)/k))
            view.layer?.contentsScale = k; view.layer?.contents = image
            CATransaction.commit()
            if info[3] != 0 && frames == nil {
                frames = Timer.scheduledTimer(withTimeInterval: 1.0/(flag("eco") ? 30.0 : 60.0), repeats:true) { [weak self] _ in self?.update() }
            } else if info[3] == 0 { frames?.invalidate(); frames = nil }
        }
        let ratios = cfg["positions"] as? [String:Double] ?? [:]
        let x = f.minX + max(0,f.width-panel.frame.width)*CGFloat(ratios[key] ?? 0.35)
        let drop = mode == 1 ? max(0,1-lift/dockHeight)*hand*0.61 : 0
        let y = f.minY + (mode == 3 ? dockHeight : lift) - panel.frame.height + hand - drop
        panel.setFrameOrigin(NSPoint(x:x.rounded(),y:y.rounded()))
        panel.alphaValue = CGFloat(number("opacity")) / 100
        if !panel.isVisible { panel.orderFrontRegardless() }
        let pt = NSEvent.mouseLocation
        let px = Int((pt.x-x)*k), py = Int((panel.frame.maxY-pt.y)*k)
        let inside = px >= 0 && px < iw*52/100 && py >= 0 && py < ih && pt.y > f.minY+2 && alpha[(py*iw+px)*4+3] > 42
        panel.ignoresMouseEvents = flag("pass") || (!inside && view.grab == nil)
    }
    func save() {
        do {
            let d = try JSONSerialization.data(withJSONObject:cfg,options:[.prettyPrinted,.sortedKeys])
            try d.write(to:file,options:.atomic)
            sb_reload(engine)
        } catch { NSAlert(error:error).runModal() }
    }
    func menu() {
        let m = NSMenu()
        func add(_ title:String,_ key:String,_ val:Any = true,_ checked:Bool = false) {
            let it = NSMenuItem(title:title,action:#selector(action(_:)),keyEquivalent:"")
            it.target = self; it.representedObject = [key,val] as [Any]; it.state = checked ? .on : .off; m.addItem(it)
        }
        for (i,n) in [("original","樱桃猫"),("silver_detective","银羽侦探")] { add(n,"skin",i,cfg["skin"] as? String == i) }
        m.addItem(.separator())
        for (i,n) in ["运行应用","屏幕窗口（近似）","应用图标（近似）","手动模拟"].enumerated(){add(n,"mode",i,number("mode")==i)}
        add("模拟计数   减少一个","manual",max(0,number("manual")-1))
        add("模拟计数   增加一个","manual",min(6,number("manual")+1))
        add("缩小   − 10%","scale",max(50,number("scale")-10));add("放大   + 10%","scale",min(250,number("scale")+10))
        for (i,n) in ["暗色保留","只露脑袋","完全隐藏","保持位置"].enumerated(){add(n,"hide",i,number("hide")==i)}
        for (k,n) in [("follow","跟随 Dock"),("locked","锁定位置"),("pass","鼠标穿透"),("full","全屏隐藏"),("idle","待机动画"),("effects","特效"),("light_fx","轻量特效"),("eco","节能模式")]{ add(n,k,!flag(k),flag(k)) }
        for s in NSScreen.screens { add(s.localizedName,"screen",id(s),key==id(s)) }
        add("登录时启动","login",true,SMAppService.mainApp.status == .enabled)
        add(hidden ? "恢复显示":"暂时隐藏","hidden");add("恢复位置","reset")
        add("关于与更新","about");add("退出 SakuraBar","quit")
        status.menu = m
    }
    @objc func action(_ item:NSMenuItem) {
        guard let a = item.representedObject as? [Any], let k = a[0] as? String else{return}
        switch k {
        case "quit": NSApp.terminate(nil); return
        case "hidden": hidden.toggle()
        case "login":
            do { if SMAppService.mainApp.status == .enabled { try SMAppService.mainApp.unregister() } else { try SMAppService.mainApp.register() } } catch { NSAlert(error:error).runModal() }
        case "reset": var p = cfg["positions"] as? [String:Double] ?? [:];p.removeValue(forKey:key);cfg["positions"]=p
        case "about": let dialog = NSAlert();dialog.messageText="SakuraBar 1.1.1";dialog.informativeText="github.com/xaingcaiai/SakuraBar\nQQ 交流群  1012024540"
            for name in ["关闭","GitHub","复制群号","发行记录"] { dialog.addButton(withTitle:name) }
            let choice = dialog.runModal().rawValue - NSApplication.ModalResponse.alertFirstButtonReturn.rawValue
            if choice == 2 { NSPasteboard.general.clearContents(); NSPasteboard.general.setString("1012024540", forType:.string) }
            if choice == 1 || choice == 3 { NSWorkspace.shared.open(URL(string:"https://github.com/xaingcaiai/SakuraBar" + (choice == 3 ? "/releases":""))!) }
            return
        default: cfg[k]=a[1]; if k == "manual" { cfg["mode"]=3 }
        }
        save();frames?.invalidate();frames=nil;refresh()
    }
    func applicationWillTerminate(_ n:Notification){ if engine != nil { sb_close(engine) } }
}
let app = NSApplication.shared
let delegate = Companion()
app.setActivationPolicy(.accessory)
app.delegate = delegate
app.run()

