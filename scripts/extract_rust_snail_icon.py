from pathlib import Path

from PIL import Image


root = Path(__file__).resolve().parents[1]
source = root / "Dark Mode Rust Snail Logo.png"
output = root / "assets" / "branding"
output.mkdir(parents=True, exist_ok=True)

image = Image.open(source).convert("RGBA")
snail = image.crop((20, 250, 530, 700))
pixels = snail.load()

for y in range(snail.height):
    for x in range(snail.width):
        red, green, blue, _ = pixels[x, y]
        luminance = (red + green + blue) / 3
        if luminance < 18:
            pixels[x, y] = (red, green, blue, 0)
        else:
            pixels[x, y] = (red, green, blue, 255)

bounds = snail.getbbox()
if bounds is None:
    raise RuntimeError("No snail artwork found in source logo")
snail = snail.crop(bounds)
snail.thumbnail((512, 512), Image.Resampling.LANCZOS)
canvas = Image.new("RGBA", (512, 512), (0, 0, 0, 0))
canvas.paste(
    snail,
    ((512 - snail.width) // 2, (512 - snail.height) // 2),
    snail,
)

canvas.save(output / "rust-snail-icon.png")
icon_256 = canvas.resize((256, 256), Image.Resampling.LANCZOS)
icon_256.save(output / "rust-snail-icon-256.png")
icon_256.save(
    output / "rust-snail-icon.ico",
    format="ICO",
    sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
)
print(f"source={source}")
print(f"crop_bounds={bounds}")
print(f"output={output}")
