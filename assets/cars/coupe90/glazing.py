"""The kit's glazing, where the scripts of wedge91 still look for it."""
import os
import sys

sys.path.append(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from kit import glazing  # noqa: E402

sys.modules[__name__] = glazing
