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
}

/// <summary>Réglages et progression, enregistrés dans %AppData%\MazeArrow\settings.json.</summary>
public sealed class Settings
{
    public bool Dark { get; set; }
    public bool Zen { get; set; }
    public bool Sound { get; set; } = true;
    public bool Colored { get; set; } = true;
    public int Difficulty { get; set; }
    public int[] Levels { get; set; } = [1, 1, 1, 1, 1];
    public int TotalStars { get; set; }
    public SavedGame? Current { get; set; }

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
                    if (s.Levels == null || s.Levels.Length != 5) s.Levels = [1, 1, 1, 1, 1];
                    for (int i = 0; i < 5; i++) s.Levels[i] = Math.Max(1, s.Levels[i]);
                    s.Difficulty = Math.Clamp(s.Difficulty, 0, 4);
                    return s;
                }
            }
        }
        catch { /* fichier illisible : on repart des réglages par défaut */ }
        return new Settings { Dark = Theme.SystemPrefersDark() };
    }

    /// <summary>Vrai pendant l'autotest : rien n'est écrit sur le disque.</summary>
    public static bool ReadOnly { get; set; }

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
