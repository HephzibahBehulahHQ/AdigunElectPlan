"""Rebuild the owned Yoruba fallback from the pinned unmodified DejaVu Sans font.

Usage: python subset_yoruba.py /path/to/DejaVuSans.ttf (requires fonttools).
The build uses the committed font directly; this script never runs in the app.
"""
from pathlib import Path
import hashlib
import sys
from fontTools import subset
from fontTools.ttLib import TTFont

source = Path(sys.argv[1])
assert hashlib.sha256(source.read_bytes()).hexdigest() == '57f73e11f51999432bf7ab22ce55b6f945d5eca1bf824404cfa9ec2e3718c84e'
font = TTFont(source)
options = subset.Options()
options.name_IDs = ['*']
options.name_legacy = True
options.name_languages = ['*']
subsetter = subset.Subsetter(options=options)
subsetter.populate(unicodes=set(range(0x20, 0x250)) | set(range(0x300, 0x370)) | set(range(0x1e00, 0x1f00)))
subsetter.subset(font)
for name in font['name'].names:
    if name.nameID in [1, 3, 4, 6, 16, 21]:
        value = 'AdigunYorubaSans' if name.nameID == 6 else 'Adigun Yoruba Sans'
        name.string = value.encode(name.getEncoding(), errors='replace')
codepoints = set().union(*(set(table.cmap) for table in font['cmap'].tables))
assert {0x300, 0x301, 0x1e62, 0x1e63, 0x1eb8, 0x1eb9, 0x1ecc, 0x1ecd} <= codepoints
font.save(Path(__file__).parent / 'fonts/AdigunYorubaSans.ttf')
