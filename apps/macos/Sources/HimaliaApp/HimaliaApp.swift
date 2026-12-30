import SwiftUI

enum AppearanceMode: String, CaseIterable, Codable { case light, dark }
enum BackgroundStyle: String, CaseIterable, Codable {
    case paper, pure, linen, mist, mica, aurora
    var label: String {
        switch self {
        case .paper: return "Paper"
        case .pure: return "Pure"
        case .linen: return "Linen"
        case .mist: return "Mist"
        case .mica: return "Mica"
        case .aurora: return "Soft Aurora"
        }
    }
}
enum AccentMode: String, CaseIterable, Codable { case adaptive, fixed }
enum CornerStyle: String, CaseIterable, Codable {
    case sharp, balanced, rounded
    var cardRadius: CGFloat { self == .sharp ? 8 : (self == .balanced ? 18 : 24) }
    var rowRadius: CGFloat { self == .sharp ? 6 : (self == .balanced ? 12 : 16) }
}
enum NavLayout: String, CaseIterable, Codable { case sidebar, topBar = "top_bar", iconRail = "icon_rail" }

struct HimaliaSettings: Equatable, Codable {
    var appearance: AppearanceMode = .light
    var backgroundStyle: BackgroundStyle = .paper
    var accentMode: AccentMode = .adaptive
    var accentHue: Double = 238
    var cornerStyle: CornerStyle = .balanced
    var navLayout: NavLayout = .sidebar
    var openingAnimation: Bool = true
    var reduceMotion: Bool = false
}

struct HimaliaPalette {
    let canvas: Color, cell: Color, elevated: Color, ink90: Color, ink50: Color, separator: Color
    static func resolve(_ style: BackgroundStyle, dark: Bool) -> HimaliaPalette {
        switch (style, dark) {
        case (.pure, false): return .init(canvas: Color(hex: 0xF2F2F7), cell: .white, elevated: .white, ink90: .black, ink50: .secondary, separator: Color.black.opacity(0.12))
        case (.pure, true):  return .init(canvas: .black, cell: Color(hex: 0x1C1C1E), elevated: Color(hex: 0x242426), ink90: .white, ink50: .secondary, separator: Color.white.opacity(0.16))
        case (_, true):      return .init(canvas: Color(hex: 0x151413), cell: Color(hex: 0x1E1D1B), elevated: Color(hex: 0x252320), ink90: Color(hex: 0xF4F1EA), ink50: Color(hex: 0xF4F1EA).opacity(0.55), separator: Color.white.opacity(0.11))
        default:             return .init(canvas: Color(hex: 0xF7F4EE), cell: Color(hex: 0xFDFBF7), elevated: Color(hex: 0xFFFEFA), ink90: Color(hex: 0x1D1B18), ink50: Color(hex: 0x1D1B18).opacity(0.56), separator: Color.black.opacity(0.11))
        }
    }
}

struct MailAccount: Identifiable, Hashable { let id: String; let name: String; let email: String; let hue: Double; let badge: Color }
struct MailMessage: Identifiable, Hashable { let id: String; let accountId: String; let sender: String; let fromEmail: String; let subject: String; let time: String; var unread: Bool; let snippet: String; let bodyText: String }

final class HimaliaStore: ObservableObject {
    @Published var savedSettings = HimaliaSettings()
    @Published var settings = HimaliaSettings()
    @Published var activeAccountId = "all"
    @Published var selectedMessageId: String? = "m1"
    @Published var searchQuery = ""
    @Published var showSettings = false
    @Published var showOpening = true

    let accounts: [MailAccount] = [
        .init(id: "all", name: "All inboxes", email: "Unified", hue: 238, badge: Color(hex: 0x3B5491)),
        .init(id: "outlook", name: "Outlook", email: "alex@outlook.com", hue: 235, badge: Color(hex: 0x2563EB)),
        .init(id: "gmail", name: "Gmail", email: "alex@gmail.com", hue: 24, badge: Color(hex: 0xD94B38)),
        .init(id: "163", name: "163 Mail", email: "alex@163.com", hue: 158, badge: Color(hex: 0x1E825A)),
        .init(id: "126", name: "126 Mail", email: "alex@126.com", hue: 196, badge: Color(hex: 0x0E7490)),
        .init(id: "qq", name: "QQ Mail", email: "10086@qq.com", hue: 48, badge: Color(hex: 0xB47B14))
    ]
    @Published var messages: [MailMessage] = [
        .init(id: "m1", accountId: "outlook", sender: "Design Review", fromEmail: "design@contoso.com", subject: "Q4 roadmap & Fluent surface alignment", time: "10:42", unread: true, snippet: "Revised Mica elevation notes.", bodyText: "Calm Paper and Fluent surfaces passed accessibility checks."),
        .init(id: "m2", accountId: "gmail", sender: "GitHub Releases", fromEmail: "noreply@github.com", subject: "ZodiaCALs/Himalia v0.0.1", time: "09:18", unread: true, snippet: "Cross-platform release pipeline ready.", bodyText: "XOAUTH2 sync and FTS5 local indexing ready."),
        .init(id: "m3", accountId: "163", sender: "网易云账单中心", fromEmail: "billing@163.com", subject: "月度发票与对账单 — GB18030", time: "Yesterday", unread: false, snippet: "RFC 2971 IMAP ID 握手验证通过。", bodyText: "Scoped Light Island 保持深浅色对比度稳定。")
    ]

    var activeHue: Double { settings.accentMode == .fixed ? settings.accentHue : (accounts.first { $0.id == activeAccountId }?.hue ?? 238) }
    var accentColor: Color { Color(hue: activeHue / 360.0, saturation: 0.56, brightness: settings.appearance == .dark ? 0.86 : 0.54) }
    var palette: HimaliaPalette { HimaliaPalette.resolve(settings.backgroundStyle, dark: settings.appearance == .dark) }
    var hasUnsavedLook: Bool { settings != savedSettings }
    var filteredMessages: [MailMessage] {
        messages.filter { (activeAccountId == "all" || $0.accountId == activeAccountId) && (searchQuery.isEmpty || ($0.subject + $0.sender).localizedCaseInsensitiveContains(searchQuery)) }
    }
    var selectedMessage: MailMessage? { messages.first { $0.id == selectedMessageId } ?? filteredMessages.first }
    func keepLook() { savedSettings = settings }
    func undoLook() { settings = savedSettings }
}

extension Color {
    init(hex: UInt32) {
        self.init(red: Double((hex >> 16) & 0xFF) / 255.0, green: Double((hex >> 8) & 0xFF) / 255.0, blue: Double(hex & 0xFF) / 255.0)
    }
}

@main
struct HimaliaApp: App {
    @StateObject private var store = HimaliaStore()
    var body: some Scene {
        WindowGroup {
            ContentView()
                .environmentObject(store)
                .preferredColorScheme(store.settings.appearance == .dark ? .dark : .light)
                .frame(minWidth: 960, minHeight: 620)
        }
    }
}
