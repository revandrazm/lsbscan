# lsbscan

[![CI](https://github.com/revandrazm/lsbscan/actions/workflows/ci.yml/badge.svg)](https://github.com/revandrazm/lsbscan/actions/workflows/ci.yml)

A Rust CLI that detects LSB (least significant bit) steganography in PNG images and estimates how much of the image carries hidden data.

## Install

```
cargo install --path .
```

## Usage

```
lsbscan [OPTIONS] <IMAGE_PATH>

  -t, --threshold <THRESHOLD>  p-value at or above which a window counts as embedded [default: 0.95]
  -s, --step <STEP>            prefix window size in percent, 1–100 [default: 5]
```

Example (output trimmed):

```
$ lsbscan tests/fixtures/stego/photo1_050.png
tests/fixtures/stego/photo1_050.png, 1512 x 1424, 2153088 pixels
threshold 0.95, step 5
Red
	5% p = 0.9999
	...
	50% p = 1.0000
	55% p = 0.0000
	...
Red:	flagged, ~50% embedded
Green:	flagged, ~50% embedded
Blue:	flagged, ~50% embedded
Result: hidden data detected
```

Exit codes: `0` clean, `1` hidden data detected, `2` error or image too small to analyze.

## How it works

- LSB replacement only flips a value inside its pair (2k ↔ 2k+1), and a random-looking payload makes the two counts of every pair nearly equal.
- lsbscan runs the chi-square attack (Westfeld & Pfitzmann) on each color channel and turns that equality into a p-value. A p-value near 1 means the pairs are suspiciously even.
- The test runs on growing prefixes of the image (5%, 10%, … 100%), so the point where p drops estimates where the payload ends.

## Results

Fixtures in `tests/fixtures/`, payload embedded with [Stegano](https://github.com/cedricbonhomme/Stegano):

| Image | Payload | Result |
| --- | --- | --- |
| `photo1–3.png` | none | clean |
| `photoN_025.png` | 25% | flagged, ~25% |
| `photoN_050.png` | 50% | flagged, ~50% |
| `photoN_100.png` | 100% | flagged, ~100% |
| `photo1_text_050.png` | 50%, plain English text | not detected |

## Limits

- Only sequential embedding can be located. Randomly scattered embedding (e.g. OpenStego RandomLSB) is hard to see at low fill rates.
- LSB matching (±1 embedding) does not equalize pairs, so the chi-square attack does not apply.
- Plain text payloads are not 50% one-bits, which hides the fingerprint (see `photo1_text_050.png`).
- PNG only; lossy formats destroy the LSBs.
- Results on small images (below about 256×256) are unreliable, since there are too few pixels for a stable verdict. Very small images report "not enough data".
- Smooth or synthetic images (gradients, flat colors, rendered graphics) can give false positives, because their natural histograms can already look like equalized pairs.
- 16-bit PNGs are converted to 8 bits before analysis, so their real lowest bits are lost and hidden data there goes undetected.

## Test fixtures

`scripts/make_fixtures.py` rebuilds `tests/fixtures/stego/` from `tests/fixtures/clean/` with a fixed seed. Payloads use characters with exactly four 1-bits, so they behave like encrypted data.

```
pip install stegano
python scripts/make_fixtures.py
```

## License

MIT
