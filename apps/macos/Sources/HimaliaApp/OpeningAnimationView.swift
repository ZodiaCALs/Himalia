import SwiftUI

struct OpeningAnimationView: View {
    @EnvironmentObject private var store: HimaliaStore
    @State private var progress: CGFloat = 0
    @State private var moonScale: CGFloat = 0.15
    @State private var dismissing = false
    let onFinish: () -> Void

    var body: some View {
        ZStack {
            store.palette.canvas.ignoresSafeArea()
            VStack(spacing: 14) {
                BrushstrokeTileView(size: 112, progress: progress, moonScale: moonScale)
                Text("Himalia").font(.title2.weight(.semibold)).foregroundStyle(store.palette.ink90)
            }
        }
        .opacity(dismissing ? 0 : 1)
        .onTapGesture { dismiss() }
        .onAppear {
            if store.settings.reduceMotion { progress = 1; moonScale = 1; DispatchQueue.main.asyncAfter(deadline: .now() + 0.25) { dismiss() }; return }
            withAnimation(.timingCurve(0.22, 1, 0.36, 1, duration: 0.95).delay(0.15)) { progress = 1 }
            withAnimation(.spring(response: 0.28, dampingFraction: 0.62).delay(1.05)) { moonScale = 1 }
            DispatchQueue.main.asyncAfter(deadline: .now() + 1.55) { dismiss() }
        }
    }

    private func dismiss() {
        guard !dismissing else { return }
        withAnimation(.easeOut(duration: 0.25)) { dismissing = true }
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.28) { onFinish() }
    }
}

struct BrushstrokeTileView: View {
    let size: CGFloat
    var progress: CGFloat = 1
    var moonScale: CGFloat = 1
    var body: some View {
        let s = size / 32.0
        ZStack {
            RoundedRectangle(cornerRadius: 8.6 * s, style: .continuous)
                .fill(LinearGradient(colors: [Color(hex: 0x2B3D6B), Color(hex: 0x495E96)], startPoint: .topLeading, endPoint: .bottomTrailing))
            Path { p in
                p.move(to: CGPoint(x: 5.4*s, y: 11.8*s)); p.addLine(to: CGPoint(x: 13.1*s, y: 11.7*s))
                p.move(to: CGPoint(x: 6.8*s, y: 15.8*s)); p.addLine(to: CGPoint(x: 14.7*s, y: 15.7*s))
                p.move(to: CGPoint(x: 5.5*s, y: 19.6*s)); p.addLine(to: CGPoint(x: 12.2*s, y: 19.6*s))
                p.move(to: CGPoint(x: 7.2*s, y: 22.4*s))
                p.addQuadCurve(to: CGPoint(x: 21.5*s, y: 23.6*s), control: CGPoint(x: 11.0*s, y: 23.8*s))
                p.addQuadCurve(to: CGPoint(x: 24.8*s, y: 20.8*s), control: CGPoint(x: 24.6*s, y: 23.5*s))
                p.addLine(to: CGPoint(x: 24.9*s, y: 12.8*s))
                p.move(to: CGPoint(x: 13.5*s, y: 11.5*s)); p.addLine(to: CGPoint(x: 18.2*s, y: 16.0*s)); p.addLine(to: CGPoint(x: 13.5*s, y: 20.4*s))
                p.move(to: CGPoint(x: 18.5*s, y: 15.9*s)); p.addLine(to: CGPoint(x: 25.0*s, y: 12.9*s))
                p.move(to: CGPoint(x: 5.8*s, y: 10.2*s))
                p.addCurve(to: CGPoint(x: 22.2*s, y: 7.1*s), control1: CGPoint(x: 9.5*s, y: 7.2*s), control2: CGPoint(x: 15.8*s, y: 6.0*s))
            }
            .trim(from: 0, to: progress)
            .stroke(Color(hex: 0xFAF7F0), style: StrokeStyle(lineWidth: 1.8 * s, lineCap: .round, lineJoin: .round))
            Circle().fill(Color(hex: 0xFAF7F0)).frame(width: 3.9*s, height: 3.9*s).position(x: 24.4*s, y: 8.1*s).scaleEffect(moonScale)
        }
        .frame(width: size, height: size)
    }
}
