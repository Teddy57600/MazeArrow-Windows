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

    /// <summary>
    /// Flèche libre la plus utile à sortir : celle qui libère le plus de flèches d'un coup, puis celle
    /// que le plus de flèches attendent, puis la première. Null si aucune flèche ne peut sortir.
    /// <paramref name="frees"/> = flèches dont elle est le seul obstacle ;
    /// <paramref name="awaited"/> = flèches dont elle coupe la trajectoire.
    /// </summary>
    public Arrow? BestHint(out int frees, out int awaited)
    {
        int n = Arrows.Count;
        var freed = new int[n];
        var waiting = new int[n];
        var isFree = new bool[n];
        var seen = new List<int>();
        foreach (var a in Arrows)
        {
            if (a.Removed) continue;
            seen.Clear();
            int x = a.Head.X + a.Dx, y = a.Head.Y + a.Dy;
            while (InBounds(x, y))
            {
                int id = Owner[x, y];
                if (id >= 0 && !seen.Contains(id)) seen.Add(id);
                x += a.Dx;
                y += a.Dy;
            }
            if (seen.Count == 0) isFree[a.Id] = true;
            if (seen.Count == 1) freed[seen[0]]++;
            foreach (int id in seen) waiting[id]++;
        }

        Arrow? best = null;
        foreach (var a in Arrows)
        {
            if (!isFree[a.Id]) continue;
            if (best == null || freed[a.Id] > freed[best.Id]
                || (freed[a.Id] == freed[best.Id] && waiting[a.Id] > waiting[best.Id]))
                best = a;
        }
        frees = best == null ? 0 : freed[best.Id];
        awaited = best == null ? 0 : waiting[best.Id];
        return best;
    }

    public void Remove(Arrow a)
    {
        a.Removed = true;
        foreach (var c in a.Cells) Owner[c.X, c.Y] = -1;
    }
}
