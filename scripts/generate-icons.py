from pathlib import Path
from PIL import Image, ImageDraw
import sys

def render(size=256):
    scale = size // 64
    image = Image.new("RGBA", (256*scale, 256*scale))
    d = ImageDraw.Draw(image)
    def box(coords):
        return tuple(round(v*scale) for v in coords)
    def rounded(coords, radius, fill, outline=None, width=1):
        d.rounded_rectangle(box(coords), radius=round(radius*scale), fill=fill,
                            outline=outline, width=round(width*scale))
    def polygon(points, fill):
        d.polygon([(round(x*scale), round(y*scale)) for x,y in points], fill=fill)
    rounded((12,12,244,244), 51, "#070a12")
    rounded((15,15,241,241), 48, "#121929", "#263650", 2)
    rounded((52,43,196,214), 16, "#080d17")
    rounded((56,41,194,207), 15, "#3d5fb5")
    rounded((65,45,190,199), 11, "#d6e1fa")
    rounded((65,44,190,190), 11, "#c4d2f1")
    rounded((65,44,79,190), 7, "#819bd6")
    polygon([(146,44),(165,44),(165,83),(155.5,76),(146,83)], "#3d5fb5")
    for y, end in [(104,165),(121,165),(138,151)]:
        rounded((93,y,end,y+4), 2, "#5776bd")
    rounded((80,190,185,193), 1.5, "#819bd6")
    return image.resize((size,size), Image.Resampling.LANCZOS)

if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    im = render()
    im.save(out / "TM-Notes.png")
    (out / "TM-Notes.rgba").write_bytes(im.tobytes())
    im.save(out / "TM-Notes.ico", sizes=[(16,16),(24,24),(32,32),(48,48),(64,64),(128,128),(256,256)])
    render(1024).save(out / "TM-Notes.icns")
