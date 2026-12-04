using System.IO;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using MazeArrow.Game;

namespace MazeArrow;

/// <summary>
/// Parcours automatique de l'interface réelle (MazeArrow.exe --autotest dossier) :
/// suit le tutoriel, joue, annule une erreur, ouvre les options et l'écran des niveaux, change de
/// thème, termine un niveau et enregistre des captures.
/// Les réglages de l'utilisateur ne sont ni lus ni modifiés.
/// </summary>
public partial class MainWindow
{
    Arrow? FirstArrow(bool free) =>
        _level.Arrows.FirstOrDefault(a => !a.Removed && (_level.FirstBlocker(a, out _) == null) == free);

    public async void RunAutoTest(string dir)
    {
        var log = new List<string>();
        try
        {
            Directory.CreateDirectory(dir);
            await Task.Delay(700);
            Snap(dir, "0-tutoriel-etape1");
            log.Add($"Tutoriel au premier lancement : étape {_tutorial} (attendu 1)");
            Board.ClickArrow(FirstArrow(true)!);
            await Task.Delay(700);
            Snap(dir, "0-tutoriel-etape2");
            log.Add($"Après une flèche libre : étape {_tutorial} (attendu 2)");
            Board.ClickArrow(FirstArrow(false)!);
            await Task.Delay(500);
            log.Add($"Après une flèche bloquée : étape {_tutorial} (attendu 3), vies={_lives} (attendu 3)");
            SkipTutorial_Click(this, new RoutedEventArgs());
            await Task.Delay(500);
            log.Add($"Tutoriel passé : terminé={_s.TutorialDone}, niveau {_levelNumber} (attendu 1)");
            Snap(dir, "1-debut");

            Board.ClickArrow(FirstArrow(false)!);
            await Task.Delay(130);
            Snap(dir, "2-fleche-bloquee");
            log.Add($"Flèche bloquée : vies={_lives} (attendu 2), erreurs={_errors} (attendu 1)");
            await Task.Delay(600);
            Undo();
            log.Add($"Annulation : vies={_lives} (attendu 3), erreurs={_errors} (attendu 0)");
            Board.ClickArrow(FirstArrow(false)!);
            await Task.Delay(500);
            Undo();
            log.Add($"Seconde annulation refusée : vies={_lives} (attendu 2), erreurs={_errors} (attendu 1)");

            var best = _level.BestHint(out int frees, out int awaited);
            log.Add($"Meilleur indice : flèche {best?.Id ?? -1}, en libère {frees}, attendue par {awaited}");
            log.Add($"Indice trouvé : {Board.ShowHint()}");
            await Task.Delay(250);
            Snap(dir, "3-indice");

            // Vue zoomée et poussée hors de l'écran : l'indice doit la ramener sur la flèche.
            Board.SetView(4, 2000, 1500);
            await Task.Delay(100);
            log.Add($"Vue déplacée : indice visible = {Board.HintInView} (attendu False)");
            Board.ShowHint();
            await Task.Delay(600);
            log.Add($"Indice recentré : visible = {Board.HintInView} (attendu True)");
            Snap(dir, "3b-indice-recentre");
            Board.ResetView();
            await Task.Delay(100);

            OpenOptions();
            ThemeDark.IsChecked = true;
            await Task.Delay(300);
            Snap(dir, "4-options-sombre");
            CloseOptions();

            int before = _level.Remaining;
            Board.ClickArrow(FirstArrow(true)!);
            await Task.Delay(140);
            Snap(dir, "5-sortie-sombre");
            log.Add($"Flèche libre : restantes {before} -> {_level.Remaining}");
            log.Add($"Barre de progression : {(int)Math.Floor(_progress * 100 + 0.001)} %");

            while (_level.Remaining > 0)
            {
                Board.ClickArrow(FirstArrow(true)!);
                await Task.Delay(40);
            }
            await Task.Delay(1100);
            Snap(dir, "6-victoire");
            var record = _s.Record(0, 1);
            log.Add($"Victoire affichée : {WinCard.Visibility == Visibility.Visible}, niveau suivant = {_s.Levels[0]}, " +
                    $"record du niveau 1 = {record?.Stars} étoiles (attendu 2), débloqué = {_s.Unlocked[0]} (attendu 2)");

            LoadLevel(false);
            OpenLevels();
            await Task.Delay(300);
            Snap(dir, "6-niveaux-sombre");
            log.Add($"Écran des niveaux : {LevelsCard.Visibility == Visibility.Visible}, {LevelsInfo.Text}");
            PickLevel(1);
            await Task.Delay(200);
            log.Add($"Niveau choisi dans la grille : {_levelNumber} (attendu 1)");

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

            // Échec en mode 3 vies, puis annulation depuis la carte
            for (int i = 0; i < 3; i++)
            {
                Board.ClickArrow(FirstArrow(false)!);
                await Task.Delay(120);
            }
            await Task.Delay(700);
            Snap(dir, "9-plus-de-vies");
            log.Add($"Plus de vies affiché : {FailCard.Visibility == Visibility.Visible}");
            Undo();
            await Task.Delay(200);
            log.Add($"Annulation depuis la carte : vies={_lives} (attendu 1), carte fermée = {FailCard.Visibility != Visibility.Visible}");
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
        {
            // Le fond appartient à la fenêtre, pas à son contenu : on le peint d'abord.
            dc.DrawRectangle(Background, null, new Rect(0, 0, root.ActualWidth, root.ActualHeight));
            dc.DrawRectangle(new VisualBrush(root), null, new Rect(0, 0, root.ActualWidth, root.ActualHeight));
        }
        bmp.Render(dv);
        var enc = new PngBitmapEncoder();
        enc.Frames.Add(BitmapFrame.Create(bmp));
        using var fs = File.Create(Path.Combine(dir, name + ".png"));
        enc.Save(fs);
    }
}
