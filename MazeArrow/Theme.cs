using System.Windows;
using System.Windows.Media;
using Microsoft.Win32;

namespace MazeArrow;

/// <summary>Thèmes clair et sombre : couleurs du plateau et ressources de l'interface.</summary>
public static class Theme
{
    public static bool Dark { get; private set; }
    public static Brush[] Palette { get; private set; } = [];
    public static Brush Dot { get; private set; } = Brushes.Gray;
    public static Brush Error { get; private set; } = Brushes.Red;
    public static Brush Hint { get; private set; } = Brushes.Green;
    public static Brush Accent { get; private set; } = Brushes.Blue;

    public static bool SystemPrefersDark()
    {
        try
        {
            using var key = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
            return key?.GetValue("AppsUseLightTheme") is int v && v == 0;
        }
        catch { return false; }
    }

    public static void Apply(bool dark)
    {
        Dark = dark;
        if (dark)
        {
            Palette = [B("#E4E9F7"), B("#8C9BFF"), B("#3DD6C6"), B("#F5C451"), B("#C792FF")];
            Dot = B("#283152");
            Error = B("#FF5C6A");
            Hint = B("#4ADE80");
            Set("BgBrush", "#0F1426");
            Set("PanelBrush", "#161C33");
            Set("CardBrush", "#1B2240");
            Set("LineBrush", "#262F52");
            Set("TextBrush", "#E8ECF8");
            Set("SubTextBrush", "#8D97BA");
            Set("ButtonBrush", "#242C4E");
            Set("ButtonHoverBrush", "#303A66");
            Set("AccentBrush", "#6C7BFF");
            Set("AccentHoverBrush", "#8290FF");
        }
        else
        {
            Palette = [B("#2B3350"), B("#4F5BD5"), B("#0E8F8A"), B("#B7791F"), B("#8E44AD")];
            Dot = B("#D5DAE8");
            Error = B("#E5484D");
            Hint = B("#16A34A");
            Set("BgBrush", "#F3F5FA");
            Set("PanelBrush", "#FFFFFF");
            Set("CardBrush", "#FFFFFF");
            Set("LineBrush", "#E1E5F0");
            Set("TextBrush", "#1F2540");
            Set("SubTextBrush", "#6B7392");
            Set("ButtonBrush", "#E9ECF5");
            Set("ButtonHoverBrush", "#DCE1EF");
            Set("AccentBrush", "#4F5BD5");
            Set("AccentHoverBrush", "#6370E0");
        }
        Accent = (Brush)Application.Current.Resources["AccentBrush"];
        Application.Current.Resources["ErrorBrush"] = Error;
        Set("StarBrush", "#F5B731");
    }

    static void Set(string key, string color) => Application.Current.Resources[key] = B(color);

    static SolidColorBrush B(string hex)
    {
        var b = new SolidColorBrush((Color)ColorConverter.ConvertFromString(hex));
        b.Freeze();
        return b;
    }
}
