"""Render the terminal screenshots on the website from screenshots/Justfile.

Run it with `just screenshots`. It needs just, just-more and rsvg-convert on the
PATH and the JetBrains Mono font installed.
"""

import os
import re
import subprocess
from html import escape
from pathlib import Path

HERE = Path(__file__).parent
IMAGES = HERE.parent / "website" / "images"

COLUMNS = 84
WIDTH = 2208
PADDING = 64
LINE = 58
# The caption sits in its own band above the terminal lines.
CAPTION = 104
# The three short screenshots share one height so the page doesn't jump.
MIN_ROWS = 16
# JetBrains Mono glyphs are 0.6 em wide.
FONT_SIZE = (WIDTH - 2 * PADDING) / COLUMNS / 0.6

BACKGROUND = "#1b1e2b"
BAND = "#252939"
MUTED = "#8a90ad"
TEXT = "#d9dbe8"
COLORS = {
    "32": "#62e0b2",
    "33": "#ffdc7f",
    "35": "#f08adf",
    "36": "#6be7ed",
    "90": "#8a90ad",
    "97": "#ffffff",
    "38;5;242": "#4d5268",
    "38;5;248": "#b3b6c9",
}


def run(command, shown=None):
    """Return the prompt line and the colored output of a just command."""
    env = os.environ | {"COLUMNS": str(COLUMNS), "FORCE_COLOR": "1"}
    env.pop("NO_COLOR", None)
    result = subprocess.run(
        command.split(), cwd=HERE, env=env, check=True, capture_output=True, text=True
    )
    output = result.stdout + result.stderr
    return f"\x1b[32m❯\x1b[0m \x1b[1;97m{shown or command}\x1b[0m\n{output.rstrip()}"


def spans(line):
    """Split a line into (column, text, color, bold) runs."""
    column, color, bold = 0, TEXT, False
    for code, text in re.findall(r"\x1b\[([\d;]*)m|([^\x1b]+)", line):
        if text:
            if text.strip():
                yield column, text, color, bold
            column += len(text)
        elif code in ("", "0"):
            color, bold = TEXT, False
        else:
            bold = code.startswith("1;") or code == "1"
            color = COLORS.get(code.removeprefix("1;").removeprefix("1"), TEXT)


def render(name, caption, *blocks):
    """Draw the caption band and the terminal lines below it into a PNG."""
    lines = "\n\n".join(blocks).split("\n")
    height = CAPTION + 2 * PADDING + max(len(lines), MIN_ROWS) * LINE
    cell = (WIDTH - 2 * PADDING) / COLUMNS
    svg = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{height}" '
        f'font-family="JetBrains Mono" font-size="{FONT_SIZE:.2f}">',
        '<clipPath id="frame"><rect width="100%" height="100%" rx="28"/></clipPath>',
        f'<rect width="100%" height="100%" rx="28" fill="{BACKGROUND}"/>',
        f'<rect width="100%" height="{CAPTION}" fill="{BAND}" clip-path="url(#frame)"/>',
        f'<text x="{PADDING}" y="{CAPTION / 2 + FONT_SIZE * 0.35:.1f}" fill="{MUTED}" '
        f'font-size="{FONT_SIZE * 0.85:.2f}">{escape(caption)}</text>',
    ]
    for row, line in enumerate(lines):
        y = CAPTION + PADDING + row * LINE + LINE * 0.7
        for column, text, color, bold in spans(line):
            x = PADDING + column * cell
            weight = ' font-weight="bold"' if bold else ""
            if set(text) == {"─"}:
                # A drawn line, because the glyphs leave gaps at some sizes.
                mid = y - FONT_SIZE * 0.32
                svg.append(
                    f'<path d="M{x:.1f} {mid:.1f}h{len(text) * cell:.1f}" '
                    f'stroke="{color}" stroke-width="3"/>'
                )
                continue
            svg.append(
                f'<text x="{x:.1f}" y="{y:.1f}" fill="{color}"{weight} '
                f'xml:space="preserve">{escape(text)}</text>'
            )
    svg.append("</svg>")
    subprocess.run(
        ["rsvg-convert", "-o", IMAGES / f"{name}.png"],
        input="\n".join(svg).encode(),
        check=True,
    )


render(
    "just-more-overview",
    "just shows a compact overview with one line for each menu",
    run("just"),
)
render(
    "just-more",
    "just help lists every command with its arguments and description",
    run("just help"),
)
render(
    "just-more-menu",
    "A menu lists its commands and runs the one you name",
    run("just test"),
    run("just test unit"),
)
render(
    "just-more-arguments",
    "Everything after a command goes to its recipe, help flags included",
    run("just test unit -k login -x"),
    run("just test unit --help"),
    run("just test unit help"),
    run("just test help unit"),
)
render(
    "just-more-help",
    "Put help in front of a command to read its long help",
    run("just test help e2e"),
)
