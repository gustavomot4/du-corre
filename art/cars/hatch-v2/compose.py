from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from vao import compose


if __name__ == "__main__":
    compose(
        HERE,
        wheels=((.42, 1), (.912, .80)),
        lights=((.29, .302), (.059, .317)),
    )
