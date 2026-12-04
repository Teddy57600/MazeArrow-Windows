using System.IO;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using MazeArrow.Game;

namespace MazeArrow;

/// <summary>
/// Parcours automatique de l'interface réelle (MazeArrow.exe --autotest dossier) :
/// joue, ouvre les options, change de thème, termine un niveau et enregistre des captures.
/// Les réglages de l'utilisateur ne sont ni lus ni modifiés.
/// </summary>
public partial class MainWindow
{
    public async void RunAutoTest(string dir)
    {
        var log = new List<string>();
        try
        {
            Directory.CreateDirectory(dir);
            await Task.Delay(700);
            Snap(dir, "1-debut");

            var blocked = _level.Arrows.First(a => _level.FirstBlocker(a, out _) != null);
            Board.ClickArrow(blocked);
            await Task.Delay(130);
            Snap(dir, "2-fleche-bloquee");
            log.Add($"Flèche bloquée : vies={_lives} (attendu 2), erreurs={_errors} (attendu 1)");
            await Task.Delay(600);

            log.Add($"Indice trouvé : {Board.ShowHint()}");
            await Task.Delay(250);
            Snap(dir, "3-indice");

            OpenOptions();
            ThemeDark.IsChecked = true;
            await Task.Delay(300);
            Snap(dir, "4-options-sombre");
            CloseOptions();

            int before = _level.Remaining;
            Board.ClickArrow(_level.Arrows.First(a => !a.Removed && _level.FirstBlocker(a, out _) == null));
            await Task.Delay(140);
            Snap(dir, "5-sortie-sombre");
            log.Add($"Flèche libre : restantes {before} -> {_level.Remaining}");

            while (_level.Remaining > 0)
            {
                Board.ClickArrow(_level.Arrows.First(a => !a.Removed && _level.FirstBlocker(a, out _) == null));
                await Task.Delay(40);
            }
            await Task.Delay(1100);
            Snap(dir, "6-victoire");
            log.Add($"Victoire affichée : {WinCard.Visibility == Visibility.Visible}, niveau suivant = {_s.Levels[0]}");

            LoadLevel(false);
            _s.Levels[0] = 3;
            LoadLevel(false);
            await Task.Delay(400);
            Snap(dir, "7-silhouette-sombre");

            ThemeLight.IsChecked = true;
            Option_Changed(this, new RoutedEventArgs());
            _s.Difficulty = 4;
            _s.Levels[4] = 6;
            LoadLevel(false);
            await Task.Delay(400);
            Snap(dir, "8-expert-clair");

            // Échec en mode 3 vies
            for (int i = 0; i < 3; i++)
            {
                Board.ClickArrow(_level.Arrows.First(a => !a.Removed && _level.FirstBlocker(a, out _) != null));
                await Task.Delay(120);
            }
            await Task.Delay(700);
            Snap(dir, "9-plus-de-vies");
            log.Add($"Plus de vies affiché : {FailCard.Visibility == Visibility.Visible}");
            log.Add("Parcours terminé sans exception.");
        }
        catch (Exception ex)
        {
            log.Add("EXCEPTION : " + ex);
        }
        File.WriteAllLines(Path.Combine(dir, "autotest.txt"), log);
        Close();
    }

    void Snap(string dir, string name)
    {
        var root = (FrameworkElement)Content;
        var bmp = new RenderTargetBitmap((int)root.ActualWidth, (int)root.ActualHeight, 96, 96, PixelFormats.Pbgra32);
        var dv = new DrawingVisual();
        using (var dc = dv.RenderOpen())
            dc.DrawRectangle(new VisualBrush(root), null, new Rect(0, 0, root.ActualWidth, root.ActualHeight));
        bmp.Render(dv);
        var enc = new PngBitmapEncoder();
        enc.Frames.Add(BitmapFrame.Create(bmp));
        using var fs = File.Create(Path.Combine(dir, name + ".png"));
        enc.Save(fs);
    }
}
