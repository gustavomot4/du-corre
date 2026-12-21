from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from vao import compose


if __name__ == "__main__":
    compose(
        HERE,
        wheels=((.436, 1), (.905, .80)),
        lights=((.307, .29), (.082, .307)),
    )
