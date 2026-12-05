#!/usr/bin/env python3
"""Create realistic test stacks: scanned page images plus an invisible OCR
text layer (like scanners with built-in OCR produce).

    python3 tools/make_testdata.py <output-dir>

stapel_a.pdf  10 pages, with scan date in the metadata
stapel_b.pdf   6 pages, without scan date (Sortex must ask for it)
"""
import random
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont
from pypdf import PdfReader, PdfWriter
from reportlab.lib.pagesizes import A4
from reportlab.lib.utils import ImageReader
from reportlab.pdfgen import canvas

W, H = A4
DPI = 100
PX = (int(W / 72 * DPI), int(H / 72 * DPI))
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
random.seed(4)


def paper(color=(250, 250, 247)):
    img = Image.new("RGB", PX, color)
    px = img.load()
    for _ in range(PX[0] * PX[1] // 400):  # scanner noise
        x, y = random.randrange(PX[0]), random.randrange(PX[1])
        v = random.randint(-25, 10)
        px[x, y] = tuple(max(0, min(255, c + v)) for c in color)
    return img


def letter(lines, rotate=0, color=(250, 250, 247), signature=False):
    """Return (image, [(text, x_pt, y_pt, size_pt)]) for an upright letter;
    the image is rotated afterwards by `rotate` degrees clockwise."""
    img = paper(color)
    d = ImageDraw.Draw(img)
    words = []
    y = 90
    for text, size in lines:
        f = ImageFont.truetype(FONT, int(size * DPI / 72))
        d.text((80, y), text, fill=(25, 25, 30), font=f)
        words.append((text, 80, y, size))
        y += int(size * DPI / 72 * 1.9)
    if signature:
        d.line([(500, 1000), (560, 960), (600, 1010), (660, 950)], fill=(20, 40, 120), width=4)
    if rotate:
        img = img.rotate(-rotate, expand=False, fillcolor=color)
    return img, words, rotate


def blank(color=(250, 250, 247)):
    return paper(color), [], 0


def sig_only():
    img = paper()
    d = ImageDraw.Draw(img)
    d.line([(420, 900), (480, 860), (520, 910), (600, 850), (640, 905)], fill=(20, 40, 120), width=5)
    return img, [], 0


def write_stack(path, pages, creation_date):
    c = canvas.Canvas(str(path), pagesize=A4)
    for img, words, rot in pages:
        c.drawImage(ImageReader(img), 0, 0, W, H)
        t = c.beginText()
        t.setTextRenderMode(3)  # invisible OCR layer
        for text, x, y, size in words:
            # position in points, upright page coordinates
            xp, yp = x * 72 / DPI, H - (y * 72 / DPI) - size
            c.saveState()
            if rot == 180:
                c.translate(W, H)
                c.rotate(180)
            elif rot == 90:  # content turned clockwise
                c.translate(W / 2, H / 2)
                c.rotate(-90)
                c.translate(-W / 2, -H / 2)
            to = c.beginText(xp, yp)
            to.setTextRenderMode(3)
            to.setFont("Helvetica", size)
            to.textOut(text)
            c.drawText(to)
            c.restoreState()
        c.showPage()
    c.save()
    r = PdfReader(str(path))
    w = PdfWriter()
    for p in r.pages:
        w.add_page(p)
    meta = {"/Producer": "Testscanner"}
    if creation_date:
        meta["/CreationDate"] = creation_date
    w.add_metadata(meta)
    if not creation_date:
        w._info = None  # no info dictionary at all
    with open(path, "wb") as f:
        w.write(f)


def main():
    out = Path(sys.argv[1] if len(sys.argv) > 1 else "testdata")
    out.mkdir(parents=True, exist_ok=True)
    a = [
        letter([("Stadtwerke Musterstadt", 16), ("Rechnung Nr. 4711", 13), ("Datum: 03.11.2025", 11),
                ("Strom Abschlag November 2025", 11), ("Bitte zahlen bis 20.11.2025", 11)]),
        blank(),
        letter([("Allianz Versicherungs-AG", 16), ("Beitragsrechnung Kfz", 13), ("Muenchen, 12.10.2025", 11),
                ("Versicherungsschein 123/456", 11)]),
        letter([("Seite 2 der Beitragsrechnung", 11), ("Zahlungsweise jaehrlich", 11), ("Gesamt 412,50 EUR", 11)]),
        letter([("Sparkasse Kontoauszug 11/2025", 16), ("Erstellt am 1. Dezember 2025", 11),
                ("Saldo 1.234,56 EUR", 11), ("Umsaetze November", 11)], rotate=180),
        blank((246, 240, 196)),  # yellowish back side
        letter([("Finanzamt Musterstadt", 16), ("Bescheid fuer 2024 ueber Einkommensteuer", 13),
                ("vom 15.09.2025", 11), ("Erstattung 812,00 EUR", 11)]),
        blank(),
        letter([("Praxis Dr. Beispiel", 16), ("Privatrechnung", 13), ("Rechnungsdatum 21.10.2025", 11),
                ("Seite 1 von 2", 11)]),
        blank(),
    ]
    b = [
        letter([("Praxis Dr. Beispiel", 13), ("Seite 2 von 2", 11), ("Summe 86,40 EUR", 11)]),
        blank(),
        letter([("Hauptzollamt Musterstadt", 16), ("Kraftfahrzeugsteuer", 13), ("Bescheid vom 01.08.2025", 11),
                ("Kennzeichen MS-XY 123", 11)], rotate=90),
        blank((222, 236, 250)),  # light blue back side
        letter([("FitX Studio", 16), ("Kuendigungsbestaetigung", 13), ("Musterstadt, 28.11.2025", 11)]),
        sig_only(),
    ]
    write_stack(out / "stapel_a.pdf", a, "D:20251205101500+01'00'")
    write_stack(out / "stapel_b.pdf", b, None)
    print(out)


if __name__ == "__main__":
    main()
