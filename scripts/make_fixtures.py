import random
from pathlib import Path

from PIL import Image
from stegano import lsb

FIXTURES = Path(__file__).resolve().parent.parent / "tests" / "fixtures"
CLEAN = FIXTURES / "clean"
STEGO = FIXTURES / "stego"
FILLS = [25, 50, 100]
BALANCED = [chr(c) for c in range(32, 127) if bin(c).count("1") == 4]
TEXT = "if you're reading this it's too late!"


def message_length(path, fill):
    with Image.open(path) as image:
        width, height = image.size

    target = width * height * 3 // 8 * fill // 100

    return target - len(str(target)) - 1

def embed(path, message, name):
    out = STEGO / name
    lsb.hide(str(path), message).save(out)

    print(f"{out.name}: {len(message)} chars")


STEGO.mkdir(parents=True, exist_ok=True)
rng = random.Random(42)
for path in sorted(CLEAN.glob("*.png")):
    for fill in FILLS:
        n = message_length(path, fill)
        message = "".join(rng.choice(BALANCED) for _ in range(n))
        embed(path, message, f"{path.stem}_{fill:03d}.png")
    if path.name == "photo1.png":
        n = message_length(path, 50)
        text = (TEXT * (n // len(TEXT) + 1))[:n]
        embed(path, text, f"{path.stem}_text_050.png")
