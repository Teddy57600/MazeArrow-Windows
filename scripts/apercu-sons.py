# Écrit dans resultats\sons des aperçus des sons de sortie de flèche : pour chaque proposition, huit
# sorties rapides de suite (l'enchaînement monte), comme dans le jeu. À écouter avant de choisir.
#   python scripts\apercu-sons.py
import math, os, struct, wave

RATE = 44100
OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "resultats", "sons")
PENTA = [0, 2, 4, 7, 9, 12, 14, 16]  # gamme pentatonique, en demi-tons

def note(st, base):
    return base * 2 ** (st / 12)

def actuel(t, k):
    f0 = note(PENTA[k], 392.0)
    phase = 2 * math.pi * (f0 * t + f0 * 0.5 * t * t / 0.13 * 0.5)
    return math.sin(phase) * math.exp(-t * 26) * min(t / 0.004, 1) * 0.45 if t < 0.13 else 0.0

def marimba(t, k):
    # Bois frappé : fondamentale chaude, une harmonique aiguë qui s'éteint tout de suite.
    f = note(PENTA[k], 261.63)
    a = min(t / 0.003, 1)
    return a * (math.sin(2 * math.pi * f * t) * math.exp(-t * 11)
                + 0.35 * math.sin(2 * math.pi * 4 * f * t) * math.exp(-t * 45)) * 0.42

def goutte(t, k):
    # Goutte d'eau : note grave et ronde qui remonte un peu, attaque douce.
    f = note(PENTA[k], 196.0)
    glide = 1 + 0.35 * (1 - math.exp(-t * 30))
    a = min(t / 0.012, 1)
    return a * math.sin(2 * math.pi * f * glide * t) * math.exp(-t * 14) * 0.5

def kalimba(t, k):
    # Boîte à musique : lame métallique douce, longue résonance.
    f = note(PENTA[k], 329.63)
    a = min(t / 0.002, 1)
    return a * (math.sin(2 * math.pi * f * t) * math.exp(-t * 7)
                + 0.22 * math.sin(2 * math.pi * 2.76 * f * t) * math.exp(-t * 30)
                + 0.10 * math.sin(2 * math.pi * 5.4 * f * t) * math.exp(-t * 60)) * 0.38

def harpe(t, k):
    # Corde pincée feutrée : harmoniques qui s'éteignent d'autant plus vite qu'elles sont aiguës.
    f = note(PENTA[k], 220.0)
    a = min(t / 0.004, 1)
    return a * sum(math.sin(2 * math.pi * n * f * t) / (n * n) * math.exp(-t * (5 + 4 * n)) for n in range(1, 6)) * 0.45

def ecrire(nom, son, duree):
    pas = 0.26
    total = int((7 * pas + duree + 0.2) * RATE)
    data = [0.0] * total
    for k in range(8):
        debut = int(k * pas * RATE)
        for i in range(int(duree * RATE)):
            t = i / RATE
            fin = min((duree - t) / 0.02, 1)
            data[debut + i] += son(t, k) * fin
    with wave.open(os.path.join(OUT, nom + ".wav"), "w") as w:
        w.setnchannels(1); w.setsampwidth(2); w.setframerate(RATE)
        w.writeframes(b"".join(struct.pack("<h", int(max(-1, min(1, v)) * 32767)) for v in data))

os.makedirs(OUT, exist_ok=True)
ecrire("0-actuel", actuel, 0.13)
ecrire("1-marimba", marimba, 0.45)
ecrire("2-goutte", goutte, 0.35)
ecrire("3-boite-a-musique", kalimba, 0.7)
ecrire("4-harpe", harpe, 0.7)
print("\n".join(sorted(os.listdir(OUT))))
