using System.IO;
using System.Text.Json;

namespace MazeArrow;

public sealed class SavedGame
{
    public int GenVersion { get; set; }
    public int Difficulty { get; set; }
    public int Level { get; set; }
    public List<int> Removed { get; set; } = [];
    public int Errors { get; set; }
    public int Lives { get; set; }
    public double Elapsed { get; set; }
    public bool UndoUsed { get; set; }
}

/// <summary>Meilleur résultat obtenu sur un niveau.</summary>
public sealed class LevelRecord
{
    public int Stars { get; set; }
    public double Time { get; set; }
}

/// <summary>
/// Position et taille de la fenêtre hors agrandissement : X, Y = coin de la fenêtre,
/// W, H = taille de la zone de jeu (sans le cadre), pour que les deux versions s'accordent.
/// </summary>
public sealed class WindowPlacement
{
    public double X { get; set; }
    public double Y { get; set; }
    public double W { get; set; }
    public double H { get; set; }
    public bool Maximized { get; set; }
    public bool Fullscreen { get; set; }
}

/// <summary>
/// Réglages et progression, enregistrés dans %AppData%\MazeArrow\settings.json.
/// La version Rust lit et écrit le même fichier : tout champ ajouté ici doit l'être aussi là-bas,
/// sinon il serait perdu au premier enregistrement par l'autre version.
/// </summary>
public sealed class Settings
{
    public bool Dark { get; set; }
    public bool Zen { get; set; }
    public bool Sound { get; set; } = true;
    public bool Colored { get; set; } = true;
    public int Difficulty { get; set; }

    /// <summary>Niveau en cours, par difficulté.</summary>
    public int[] Levels { get; set; } = [1, 1, 1, 1, 1];

    /// <summary>Plus haut niveau atteint, par difficulté : tous les niveaux jusqu'à celui-ci sont jouables.</summary>
    public int[] Unlocked { get; set; } = [1, 1, 1, 1, 1];

    public int TotalStars { get; set; }
    public SavedGame? Current { get; set; }
    public bool TutorialDone { get; set; }

    /// <summary>Meilleurs résultats, par clé « difficulté-niveau ».</summary>
    public Dictionary<string, LevelRecord> Records { get; set; } = new();

    public WindowPlacement? Window { get; set; }

    /// <summary>Vrai pendant l'autotest : rien n'est écrit sur le disque.</summary>
    public static bool ReadOnly { get; set; }

    public static string Key(int difficulty, int level) => $"{difficulty}-{level}";

    public LevelRecord? Record(int difficulty, int level) =>
        Records.TryGetValue(Key(difficulty, level), out var r) ? r : null;

    static string FilePath => Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "MazeArrow", "settings.json");

    public static Settings Load()
    {
        try
        {
            if (File.Exists(FilePath))
            {
                var s = JsonSerializer.Deserialize<Settings>(File.ReadAllText(FilePath));
                if (s != null)
                {
                    s.Normalize();
                    // Un joueur qui a déjà progressé (fichier d'une version antérieure) n'a pas besoin du tutoriel.
                    if (!s.TutorialDone && (s.TotalStars > 0 || s.Unlocked.Any(l => l > 1))) s.TutorialDone = true;
                    return s;
                }
            }
        }
        catch { /* fichier illisible : on repart des réglages par défaut */ }
        return new Settings { Dark = Theme.SystemPrefersDark() };
    }

    void Normalize()
    {
        if (Levels == null || Levels.Length != 5) Levels = [1, 1, 1, 1, 1];
        if (Unlocked == null || Unlocked.Length != 5) Unlocked = [1, 1, 1, 1, 1];
        for (int i = 0; i < 5; i++)
        {
            Levels[i] = Math.Max(1, Levels[i]);
            Unlocked[i] = Math.Max(Unlocked[i], Levels[i]);
        }
        Difficulty = Math.Clamp(Difficulty, 0, 4);
        Records ??= new();
    }

    public void Save()
    {
        if (ReadOnly) return;
        try
        {
            Directory.CreateDirectory(Path.GetDirectoryName(FilePath)!);
            File.WriteAllText(FilePath, JsonSerializer.Serialize(this, new JsonSerializerOptions { WriteIndented = true }));
        }
        catch { /* l'enregistrement est secondaire : ne jamais faire planter le jeu */ }
    }
}
