"""Fixed OpenType shaper for the controlled Hebrew cases. No system font discovery."""
import ctypes as c
from hashlib import sha256
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
FACE = ROOT / "crates/engine/src/font/fixture/LiberationSerif-Regular.ttf"
LIBRARIES = {
    "darwin": ("/opt/homebrew/opt/harfbuzz/lib/libharfbuzz.0.dylib",
               "5d6edab75abfae005f79104e97ec0132fd88b97e643e3c63ab3df80aa19eb4fb"),
    "linux": ("/usr/lib/x86_64-linux-gnu/libharfbuzz.so.0",
              "c7d363532f53305c05ed129850c4cd93da1874f671f96cecdfba058570f75443"),
}
FONT_DIGEST = "705903ae1382f0150f115d6f10a30f5b2f3d6ade649c474afe6366c39174fb65"
LIMIT = 4096
P, U, I, S = c.c_void_p, c.c_uint32, c.c_int32, c.c_char_p


class Info(c.Structure):
    _fields_ = [(name, U) for name in ("glyph", "mask", "cluster", "var1", "var2")]


class Position(c.Structure):
    _fields_ = [(name, I) for name in ("ax", "ay", "dx", "dy", "var")]


def functions():
    name, digest = LIBRARIES[sys.platform]
    if sha256(Path(name).read_bytes()).hexdigest() != digest:
        raise ValueError("review local shaper version")
    lib = c.CDLL(name)
    # Declare the exact ABI before any call. ctypes defaults would silently
    # truncate a returned pointer to a C int on either 64-bit fixture host.
    types = {
        "blob_create": (P, S, U, I, P, P), "face_create": (P, P, U),
        "face_get_upem": (U, P), "font_create": (P, P),
        "ot_font_set_funcs": (None, P), "font_set_scale": (None, P, I, I),
        "buffer_create": (P,), "buffer_add_utf8": (None, P, S, I, U, I),
        "buffer_set_direction": (None, P, I), "buffer_set_script": (None, P, U),
        "language_from_string": (P, S, I), "buffer_set_language": (None, P, P),
        "shape_full": (I, P, P, P, U, c.POINTER(S)), "buffer_get_length": (U, P),
        "buffer_allocation_successful": (I, P),
        "buffer_get_glyph_infos": (c.POINTER(Info), P, c.POINTER(U)),
        "buffer_get_glyph_positions": (c.POINTER(Position), P, c.POINTER(U)),
        "version_string": (S,),
    }
    for obj in ("buffer", "font", "face", "blob"):
        types[obj + "_destroy"] = (None, P)
    for symbol, (result, *args) in types.items():
        f = getattr(lib, "hb_" + symbol)
        f.argtypes, f.restype = args, result
    return lib


def shape(text):
    if not 0 < len(text) <= LIMIT or any(ch != " " and not 0x590 <= ord(ch) <= 0x5ff for ch in text):
        raise ValueError("expected a bounded Hebrew run")
    font_bytes = FACE.read_bytes()
    if sha256(font_bytes).hexdigest() != FONT_DIGEST:
        raise ValueError("unexpected typeface")
    lib = functions()
    owned = []

    def hold(kind, pointer):
        if not pointer:
            raise ValueError("shaper allocation")
        owned.append((getattr(lib, "hb_" + kind + "_destroy"), pointer))
        return pointer

    try:
        # Duplicate the pinned bytes, then release every handle in reverse
        # order. Never return borrowed offsets or native pointers to Rust.
        blob = hold("blob", lib.hb_blob_create(font_bytes, len(font_bytes), 0, None, None))
        face = hold("face", lib.hb_face_create(blob, 0))
        if lib.hb_face_get_upem(face) != 2048:
            raise ValueError("unexpected scale")
        font = hold("font", lib.hb_font_create(face))
        lib.hb_ot_font_set_funcs(font)
        lib.hb_font_set_scale(font, 2048, 2048)
        buf = hold("buffer", lib.hb_buffer_create())
        data = text.encode()
        lib.hb_buffer_add_utf8(buf, data, len(data), 0, len(data))
        lib.hb_buffer_set_direction(buf, 5)  # HB_DIRECTION_RTL.
        lib.hb_buffer_set_script(buf, int.from_bytes(b"Hebr", "big"))
        lib.hb_buffer_set_language(buf, lib.hb_language_from_string(b"he", 2))
        if not lib.hb_shape_full(font, buf, None, 0, (S * 2)(b"ot", None)):
            raise ValueError("OpenType shaping failed")
        count = lib.hb_buffer_get_length(buf)
        n, m = U(), U()
        infos = lib.hb_buffer_get_glyph_infos(buf, c.byref(n))
        pos = lib.hb_buffer_get_glyph_positions(buf, c.byref(m))
        if not (0 < count <= LIMIT and count == n.value == m.value and infos and pos
                and lib.hb_buffer_allocation_successful(buf)):
            raise ValueError("unexpected glyph count")
        if any(pos[i].ay for i in range(count)):
            raise ValueError("vertical advance")
        return [(infos[i].glyph, infos[i].cluster, pos[i].dx, pos[i].dy, pos[i].ax)
                for i in range(count)]
    finally:
        for release, obj in reversed(owned):
            release(obj)
