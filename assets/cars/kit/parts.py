"""Small parts every tail has: a plate in its recess, a finned recess under the bumper, and exhaust tips in
notches."""
import numpy as np
from mathutils import Matrix, Vector

from kit import lamps
from kit.common import lathe, mat, mirror_x, prism, rounded_rect, surface_frame, text_mesh


def plate(shell, ref, z, text, M, w=0.305, h=0.152):
    """A plate in a recess in the middle of the tail, at height z, with made-up characters."""
    frame = p, n, u, v = surface_frame(ref, (0, -3.0, z), (0, 1, 0))
    lamps.cut([shell], lamps.pocket(ref, rounded_rect(w + 0.030, h + 0.026, 0.016, 3), frame, 0.024), M["trim"], both=False)
    at = p - n * 0.013
    board = prism(rounded_rect(w, h, 0.012, 3), at, u, v, n, 0.0015, "plate", [mat("plate", "#cfd0cb", rough=0.5)])
    band = prism(rounded_rect(0.12, 0.007, 0.002, 1), at + v * (h / 2 - 0.018), u, v, n, 0.0021, "plate_band",
                 [mat("plate_band", "#8a1a1a", rough=0.5)])
    letters = text_mesh("plate_text", text, 0.1, [mat("plate_ink", "#121a38", rough=0.5)], bold=0.0022)
    letters.data.uv_layers.remove(letters.data.uv_layers[0])
    co = np.empty(3 * len(letters.data.vertices))
    letters.data.vertices.foreach_get("co", co)
    size = np.ptp(co.reshape(-1, 3), axis=0)
    # Drawn in the x-z plane facing -y: set on the board, 25 cm wide and 7 high.
    turn = Matrix((u, -n, v)).transposed().to_4x4()
    turn.translation = at + n * 0.0022 - v * 0.006
    letters.data.transform(turn @ Matrix.Diagonal((0.25 / size[0], 1, 0.070 / size[2], 1)))
    return [board, band, letters]


def valance(shell, ref, z, w, h, M, fins=4):
    """A black recess with upright fins in the middle of the bumper, at height z."""
    frame = p, n, u, v = surface_frame(ref, (0, -3.0, z), (0, 1, 0))
    lamps.cut([shell], lamps.pocket(ref, rounded_rect(w, h, 0.25 * h, 3), frame, 0.05), M["trim"], both=False)
    return [prism(rounded_rect(0.007, h - 0.007, 0.002, 1), p + u * (w * ((k + 0.5) / fins - 0.5)) - n * 0.024, u, v, n,
                  0.022, "fin", [M["trim"]]) for k in range(fins)]


def exhaust(shell, ref, x, z, r, M, out=0.018, both=True):
    """A tailpipe's tip at (x, z), of radius r, standing `out` of a round notch in the bumper: bright
    outside, black with soot within."""
    ok, p, _, _ = ref.ray_cast(Vector((x, -3.0, z)), Vector((0, 1, 0)))
    y = p.y - out
    lamps.cut([shell], lamps.hole(Vector((x, p.y, z)), (0, -1, 0), r + 0.011, 0.13), M["trim"], both)
    tip = lathe("exhaust", [(r - 0.006, y + 0.006), (r - 0.0045, y + 0.001), (r - 0.002, y), (r, y + 0.004), (r, y + 0.12)], 24,
                [M["chrome"]], axis="Y")
    bore = lathe("exhaust_in", [(0.0, y + 0.10), (r - 0.006, y + 0.10), (r - 0.006, y + 0.006)], 24, [M["trim"]], axis="Y",
                 sharp_angle=40)
    for ob in (tip, bore):
        ob.data.transform(Matrix.Translation((x, 0, z)))
    return [tip, bore] + ([mirror_x(tip, "exhaust_l"), mirror_x(bore, "exhaust_in_l")] if both else [])
