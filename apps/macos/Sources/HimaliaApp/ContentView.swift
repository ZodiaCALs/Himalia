import SwiftUI

struct ContentView: View {
    @EnvironmentObject private var store: HimaliaStore
    var body: some View {
        ZStack {
            store.palette.canvas.ignoresSafeArea()
            VStack(spacing: 12) {
                HStack(spacing: 10) {
                    BrushstrokeTileView(size: 28)
                    Text("Himalia").font(.headline).foregroundStyle(store.palette.ink90)
                    Spacer()
                    TextField("Search mail", text: $store.searchQuery).textFieldStyle(.roundedBorder).frame(width: 220)
                    Button("Replay") { store.showOpening = true }
                    Button(store.showSettings ? "Mail" : "Settings") { store.showSettings.toggle() }
                }
                .padding(12)
                .background(RoundedRectangle(cornerRadius: store.settings.cornerStyle.cardRadius).fill(store.palette.cell))

                if store.showSettings {
                    VStack(alignment: .leading, spacing: 14) {
                        if store.hasUnsavedLook {
                            HStack {
                                Text("Trying a new look.").font(.headline)
                                Spacer()
                                Button("Undo") { store.undoLook() }
                                Button("Keep") { store.keepLook() }.buttonStyle(.borderedProminent).tint(store.accentColor)
                            }.padding(12).background(RoundedRectangle(cornerRadius: 14).fill(store.palette.elevated))
                        }
                        Picker("Theme", selection: $store.settings.appearance) {
                            Text("Light").tag(AppearanceMode.light)
                            Text("Dark").tag(AppearanceMode.dark)
                        }.pickerStyle(.segmented)
                        Picker("Background", selection: $store.settings.backgroundStyle) {
                            ForEach(BackgroundStyle.allCases, id: \.self) { Text($0.label).tag($0) }
                        }
                        Toggle("Reduce Motion", isOn: $store.settings.reduceMotion)
                        Spacer()
                    }.padding(20)
                } else {
                    HStack(spacing: 12) {
                        VStack(alignment: .leading, spacing: 6) {
                            ForEach(store.accounts) { acc in
                                Button(acc.name) { store.activeAccountId = acc.id }.buttonStyle(.plain)
                                    .padding(8).frame(maxWidth: .infinity, alignment: .leading)
                                    .background(RoundedRectangle(cornerRadius: 10).fill(store.activeAccountId == acc.id ? store.accentColor.opacity(0.16) : .clear))
                            }
                            Spacer()
                        }.padding(10).frame(width: 190).background(RoundedRectangle(cornerRadius: store.settings.cornerStyle.cardRadius).fill(store.palette.cell))

                        List(store.filteredMessages, selection: $store.selectedMessageId) { msg in
                            VStack(alignment: .leading, spacing: 3) {
                                Text(msg.sender).font(.subheadline.bold())
                                Text(msg.subject).font(.caption)
                            }
                        }.frame(width: 300).clipShape(RoundedRectangle(cornerRadius: store.settings.cornerStyle.cardRadius))

                        VStack(alignment: .leading, spacing: 12) {
                            if let msg = store.selectedMessage {
                                Text(msg.subject).font(.title3.bold())
                                Text(msg.bodyText).padding(16).frame(maxWidth: .infinity, alignment: .leading)
                                    .background(RoundedRectangle(cornerRadius: 14).fill(.white)).foregroundStyle(.black)
                            }
                            Spacer()
                        }.padding(16).frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
                         .background(RoundedRectangle(cornerRadius: store.settings.cornerStyle.cardRadius).fill(store.palette.cell))
                    }
                }
            }.padding(14)
            if store.showOpening { OpeningAnimationView { store.showOpening = false }.zIndex(50) }
        }
    }
}
