"""Convert selected assets from the original game's packs to PNG.

Data.pack / Ru.pack are ZIP archives. Entries named .dds are often really
JNG (JPEG color + PNG grayscale alpha); real DDS goes through Pillow.
Output: assets/<flattened name>.png, next to this script's parent dir.
"""
import io, struct, sys, zipfile, zlib
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
GAME = Path(r"D:\ferma\Data")

WANTED = [
    "Game/Back/back.dds", "Game/grass.dds",
    "Game/Pets/Chicken/eat.dds", "Game/Pets/Chicken/down.dds",
    "Game/Pets/Chicken/up.dds", "Game/Pets/Chicken/left.dds",
    "Game/Pets/Chicken/down_left.dds", "Game/Pets/Chicken/up_left.dds",
    "Game/Pets/Chicken/pic.dds",
    "Game/Pets/Pig/eat.dds", "Game/Pets/Pig/down.dds", "Game/Pets/Pig/up.dds",
    "Game/Pets/Pig/left.dds", "Game/Pets/Pig/down_left.dds", "Game/Pets/Pig/up_left.dds",
    "Game/Pets/Pig/pic.dds",
    "Game/Pets/Cow/eat.dds", "Game/Pets/Cow/down.dds", "Game/Pets/Cow/up.dds",
    "Game/Pets/Cow/left.dds", "Game/Pets/Cow/down_left.dds", "Game/Pets/Cow/up_left.dds",
    "Game/Pets/Cow/pic.dds",
    "Game/Pets/Bear0Panda/left.dds", "Game/Pets/Bear0Panda/down.dds",
    "Game/Pets/Bear0Panda/up.dds", "Game/Pets/Bear0Panda/pic.dds",
    "Game/Products/Egg/normal.dds", "Game/Products/Plume/normal.dds", "Game/Products/Milk/normal.dds",
    "Game/Products/Meat/normal.dds",
    "Game/Service/Car/01.dds", "Game/Service/Depot/01.dds",
    "Game/Service/Well/01.dds", "Game/Service/Airplane/01.dds",
    # UI: main menu / map / shop / panels (layouts come from the UI/*.xml files)
    "UI/MainMenu/mainmenu.jng", "UI/MenuButton/mainbutton.dds",
    "UI/MenuButton/middle.jng", "UI/MenuButton/little_middle.jng",
    "UI/GameUI/options_menu.dds", "UI/GameUI/game_menu.dds",
    "Map/Back/map.dds", "Map/Back/panel.jng",
    "Shop/back.dds", "Shop/tile_enabled.dds",
    "Awards/awards_back.jng",
    "UI/GameUI/LevelResults.dds",
    "Game/Pets/Ostrich/pic.dds", "Game/Pets/Ostrich/eat.dds",
    "Game/Pets/Ostrich/down.dds", "Game/Pets/Ostrich/left.dds",
    "Game/Pets/Dog0/pic.dds", "Game/Pets/Dog0/down.dds", "Game/Pets/Dog0/left.dds",
    "Game/Pets/Cat0/pic.dds", "Game/Pets/Cat0/down.dds", "Game/Pets/Cat0/left.dds",
    "Game/Cages/build01.dds",
    # all products (factory chains, imports, caged bears)
    "Game/Products/DriedEggs/normal.dds", "Game/Products/Cake/normal.dds",
    "Game/Products/FlouryCake/normal.dds", "Game/Products/MeatSirloin/normal.dds",
    "Game/Products/MeatBacon/normal.dds", "Game/Products/MeatPacket/normal.dds",
    "Game/Products/SourCream/normal.dds", "Game/Products/Butter/normal.dds",
    "Game/Products/Cheese/normal.dds", "Game/Products/Fan/normal.dds",
    "Game/Products/PlumedHat/normal.dds", "Game/Products/CarnivalDress/normal.dds",
    "Game/Products/Flour/normal.dds", "Game/Products/MeatPack/normal.dds",
    "Game/Products/CheeseFerment/normal.dds", "Game/Products/Hat/normal.dds",
    "Game/Products/Textile/normal.dds",
    "Game/Products/CagedBears/01.dds", "Game/Products/CagedBears/02.dds",
    "Game/Products/CagedBears/03.dds", "Game/Products/CagedBears/04.dds",
    # bear types 1..3 (brown/grizzly/white; panda is Bear0Panda above)
    "Game/Pets/Bear1Brown/left.dds", "Game/Pets/Bear1Brown/down.dds", "Game/Pets/Bear1Brown/up.dds", "Game/Pets/Bear1Brown/pic.dds",
    "Game/Pets/Bear2Grizzly/left.dds", "Game/Pets/Bear2Grizzly/down.dds", "Game/Pets/Bear2Grizzly/up.dds", "Game/Pets/Bear2Grizzly/pic.dds",
    "Game/Pets/Bear3White/left.dds", "Game/Pets/Bear3White/down.dds", "Game/Pets/Bear3White/up.dds", "Game/Pets/Bear3White/pic.dds",
    # awards 00..18
    "Awards/00.dds", "Awards/01.jng", "Awards/02.jng", "Awards/03.jng", "Awards/04.jng",
    "Awards/05.jng", "Awards/06.jng", "Awards/07.jng", "Awards/08.jng", "Awards/09.jng",
    "Awards/10.jng", "Awards/11.jng", "Awards/12.jng", "Awards/13.jng", "Awards/14.jng",
    "Awards/15.jng", "Awards/16.jng", "Awards/17.dds", "Awards/18.dds",
]
# factory house frames: 12 houses x 5 upgrade levels (01.dds .. 05.dds)
for _folder in ["DriedEggs", "Cake", "FlouryCake", "Meat", "MeatSpice", "MeatPacket",
                "SourCream", "Butter", "Cheese", "Fan", "PlumedHat", "CarnivalDress"]:
    for _lvl in ["01", "02", "03", "04", "05"]:
        WANTED.append(f"Game/Houses/{_folder}/{_lvl}.dds")


def unfilter(raw, w, h, bpp=1):
    stride = w * bpp
    out = bytearray(w * h * bpp)
    prev = bytearray(stride)
    for y in range(h):
        f = raw[y * (stride + 1) + 0]
        line = bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
        for x in range(stride):
            a = line[x - bpp] if x >= bpp else 0
            b = prev[x]
            c = prev[x - bpp] if x >= bpp else 0
            if f == 1:
                line[x] = (line[x] + a) & 255
            elif f == 2:
                line[x] = (line[x] + b) & 255
            elif f == 3:
                line[x] = (line[x] + ((a + b) // 2)) & 255
            elif f == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pr = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
                line[x] = (line[x] + pr) & 255
        out[y * stride:(y + 1) * stride] = line
        prev = line
    return bytes(out)


def decode_jng(data):
    chunks, i = {}, 8
    while i + 8 <= len(data):
        ln, typ = struct.unpack_from(">I4s", data, i)
        chunks[typ] = chunks.get(typ, b"") + data[i + 8:i + 8 + ln]
        i += 12 + ln
        if typ == b"IEND":
            break
    w, h = struct.unpack_from(">II", chunks[b"JHDR"], 0)
    img = Image.open(io.BytesIO(chunks[b"JDAT"])).convert("RGBA")
    if b"IDAT" in chunks:
        raw = zlib.decompress(chunks[b"IDAT"])
        if len(raw) == h * (w + 1):  # 8-bit grayscale alpha
            alpha = unfilter(raw, w, h, 1)
            img.putalpha(Image.frombytes("L", (w, h), alpha))
        elif len(raw) == h * (w * 2 + 1):  # 16-bit alpha, take high byte
            a16 = unfilter(raw, w, h, 2)
            alpha = a16[0::2]
            img.putalpha(Image.frombytes("L", (w, h), alpha))
    if img.size != (w, h):
        img = img.resize((w, h))
    return img


def decode(data):
    if data[:4] == b"DDS ":
        im = Image.open(io.BytesIO(data))
        im.load()
        return im.convert("RGBA")
    if data[:8] == b"\x8bJNG\r\n\x1a\n":
        return decode_jng(data)
    raise ValueError(f"unknown format {data[:8]!r}")


def main():
    pack = GAME / "Data.pack"
    z = zipfile.ZipFile(pack)
    out = ROOT / "assets"
    out.mkdir(exist_ok=True)
    for name in WANTED:
        im = decode(z.read(name))
        flat = name.replace("/", "_").rsplit(".", 1)[0] + ".png"
        im.save(out / flat)
        print(f"{name} -> {flat} {im.size}")
    # white silhouettes of animals (locked buy icons in the HUD)
    for kind in ["Chicken", "Pig", "Cow", "Ostrich"]:
        src = out / f"Game_Pets_{kind}_pic.png"
        im = Image.open(src).convert("RGBA")
        a = im.getchannel("A")
        sil = Image.new("RGBA", im.size, (255, 255, 255, 0))
        sil.putalpha(a)
        sil.save(out / f"sil_{kind}.png")
    for kind, folder in [("Dog", "Dog0"), ("Cat", "Cat0")]:
        im = Image.open(out / f"Game_Pets_{folder}_pic.png").convert("RGBA")
        sil = Image.new("RGBA", im.size, (255, 255, 255, 0))
        sil.putalpha(im.getchannel("A"))
        sil.save(out / f"sil_{kind}.png")
    # well icon: crop frame 0 of the 4x4 atlas to its content bbox
    well = Image.open(out / "Game_Service_Well_01.png").convert("RGBA")
    fw, fh = well.width // 4, well.height // 4
    frame0 = well.crop((0, 0, fw, fh))
    bbox = frame0.getchannel("A").getbbox()
    if bbox:
        pad = 4
        box = (max(0, bbox[0] - pad), max(0, bbox[1] - pad), min(fw, bbox[2] + pad), min(fh, bbox[3] + pad))
        frame0.crop(box).save(out / "well_icon.png")
        print("well_icon.png", box)
    # also dump the level table for reference while porting
    (ROOT / "tools").mkdir(exist_ok=True)
    (ROOT / "tools" / "LevelsRecords.xml").write_bytes(z.read("LevelsRecords.xml"))
    print("wrote tools/LevelsRecords.xml")


if __name__ == "__main__":
    sys.exit(main())
