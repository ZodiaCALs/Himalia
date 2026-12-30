# Himalia

Calm, multi-mailbox manager with a zero-external-crate Rust core and native adaptations for macOS, Linux, Windows, Android, and Web.

**Version:** `v0.0.1` · **Repository:** https://github.com/ZodiaCALs/Himalia.git

## Highlights

- **Calm, Simple Backgrounds**: Default cotton-rag `Paper` (`#F7F4EE` light / `#151413` dark with subtle fiber grain), `Pure` (`#F2F2F7` / `#000000`, Apple HIG / Pizzicato), `Linen`, `Mist`, `Fluent Mica`, and opt-in `Soft Aurora`.
- **Cross-Project Design Heritage**: Misty Design Language 1.2 + **Pizzicato** (Apple HIG grouped inset lists, large titles, tactile spring motion) + **Jellyfesh** (Sidebar / Top Bar / Icon Rail, live *"Trying a new look."* Settings preview with Keep/Undo, 1.5s self-drawing brushstroke opening animation) + **Microsoft Fluent 2** (`MicaBackdrop` & Acrylic).
- **Authentic Brushstroke Identity**: Combined Orbit (A) + Convergence (B) glyph rendered with variable-width calligraphic brushstrokes (`Porcelain Sumi-Indigo`, `Warm Paper`, `Monochrome`, and `1024×1024` self-drawing `himalia-opening.svg`).
- **Portable Rust Core (`crates/himalia-core`)**: Zero external crates; 18 built-in mailbox presets (Outlook, Gmail, 163, 126, QQ, yeah.net, Foxmail, iCloud, Yahoo, Fastmail, Proton Mail Bridge, Zoho, GMX, AOL, Yandex, Aliyun, Lark/Feishu, Custom IMAP/SMTP), `AppSettings` JSON serialization/validation, RFC 3501 §5.1.3 Modified UTF-7 codec, SQLite WAL + FTS5 schema with `himalia-cid://`, and C ABI exports.
- **Installable Web App (`website/`)**: Zero external CDN dependencies, offline PWA (`manifest.json`, `sw.js`), 18-provider Add Mailbox modal, folders, Split-Compose + Undo Send, and live Settings customization.
