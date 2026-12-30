using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using System;
using System.Runtime.InteropServices;

namespace Himalia;

public sealed class MainWindow : Window
{
    [DllImport("himalia_core.dll", CallingConvention = CallingConvention.Cdecl)]
    private static extern IntPtr himalia_smoke_summary_json();

    [DllImport("himalia_core.dll", CallingConvention = CallingConvention.Cdecl)]
    private static extern void himalia_free_string(IntPtr ptr);

    public MainWindow()
    {
        Title = "Himalia v0.0.1";
        SystemBackdrop = new MicaBackdrop();
        ExtendsContentIntoTitleBar = true;

        var webView = new WebView2();
        Content = webView;
        webView.Loaded += async (_, _) =>
        {
            await webView.EnsureCoreWebView2Async();
            var htmlPath = System.IO.Path.Combine(AppContext.BaseDirectory, "website", "index.html");
            if (System.IO.File.Exists(htmlPath))
            {
                webView.Source = new Uri(htmlPath);
            }
        };
    }

    public static string ReadCoreSummary()
    {
        var ptr = himalia_smoke_summary_json();
        try { return Marshal.PtrToStringUTF8(ptr) ?? "{}"; }
        finally { himalia_free_string(ptr); }
    }
}
