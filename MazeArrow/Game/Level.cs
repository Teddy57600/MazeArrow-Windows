namespace MazeArrow.Game;

public readonly record struct Cell(int X, int Y);

/// <summary>Une flèche : un chemin de cases adjacentes, de la queue (indice 0) à la tête.</summary>
public sealed class Arrow
{
    public int Id;
    public Cell[] Cells = [];
    public int Dx, Dy;
    public int ColorIndex;
    public bool Removed;

    public Cell Head => Cells[^1];
}

public sealed class Level
{
    public int Width, Height;
    public bool[,] Mask = new bool[0, 0];
    public int[,] Owner = new int[0, 0];
    public List<Arrow> Arrows = [];
    public string ShapeName = "";
    public string DifficultyName = "";

    public int Remaining => Arrows.Count(a => !a.Removed);

    public bool InBounds(int x, int y) => x >= 0 && y >= 0 && x < Width && y < Height;

    public Arrow? ArrowAt(int x, int y)
    {
        if (!InBounds(x, y)) return null;
        int id = Owner[x, y];
        return id < 0 ? null : Arrows[id];
    }

    /// <summary>
    /// Première flèche sur la trajectoire de sortie de <paramref name="a"/> (null si la voie est libre).
    /// <paramref name="freeCells"/> = nombre de cases libres devant la tête avant l'obstacle ou le bord.
    /// </summary>
    public Arrow? FirstBlocker(Arrow a, out int freeCells)
    {
        freeCells = 0;
        int x = a.Head.X + a.Dx, y = a.Head.Y + a.Dy;
        while (InBounds(x, y))
        {
            int id = Owner[x, y];
            if (id >= 0) return Arrows[id];
            freeCells++;
            x += a.Dx;
            y += a.Dy;
        }
        return null;
    }

    public void Remove(Arrow a)
    {
        a.Removed = true;
        foreach (var c in a.Cells) Owner[c.X, c.Y] = -1;
    }
}
