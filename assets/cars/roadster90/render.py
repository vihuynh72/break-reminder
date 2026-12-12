"""Build the car and render check pictures with coupe90's render script.

    blender -b -P assets/cars/roadster90/render.py -- <out dir> [views]

views is a comma list of: ext, top, side, wire, cockpit (default all but wire).
"""
import os
import runpy
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.dont_write_bytecode = True

import layout  # noqa: E402
import build  # noqa: E402,F401  (coupe90's script imports `build`; this car's is the one loaded)
import common  # noqa: E402

# The cockpit cameras sit at common.EYE.
common.EYE = layout.EYE
runpy.run_path(os.path.join(HERE, "..", "coupe90", "render.py"), run_name="__main__")
