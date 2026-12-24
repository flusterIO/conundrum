"""Plot how long Conundrum takes to compile each benchmark note, over time.

Reads the CSV that `just benchmark` appends to:
$FLUSTER_IOS_ROOT/apps/website/cdrm/benchmark_data.csv

    just plot_benchmarks
    just plot_benchmarks --benchmark get_title --metric median
    just plot_benchmarks --output benchmarks.html
"""

import argparse
import csv
import os
import sys
from collections import defaultdict
from datetime import datetime
from pathlib import Path

import plotly.graph_objects as go
from plotly.subplots import make_subplots

SURFACE = "#191919"
TEXT = "#efefef"
MUTED_TEXT = "#9c9c9c"
GRID = "#2c2c2a"
LINE = "#338ced"
BAND = "rgba(51, 140, 237, 0.2)"

COLUMNS = 2
NS_PER_MS = 1e6


def default_csv() -> Path:
    root = os.environ.get("FLUSTER_IOS_ROOT")
    if not root:
        sys.exit("Set FLUSTER_IOS_ROOT to the Fluster repo, or pass --csv.")
    return Path(root) / "apps" / "website" / "cdrm" / "benchmark_data.csv"


def read_notes(path: Path, benchmark: str) -> dict[str, list[dict[str, str]]]:
    """The benchmark's rows for each note, oldest first. Notes keep the order of the file."""
    if not path.exists():
        sys.exit(f"{path} doesn't exist yet. Run `just benchmark` in the Conundrum repo first.")
    notes = defaultdict(list)
    with path.open(newline="", encoding="utf-8") as file:
        for row in csv.DictReader(file):
            if row["benchmark"] == benchmark:
                notes[row["input_desc"]].append(row)
    if not notes:
        sys.exit(f"{path} has no results for `{benchmark}`.")
    for rows in notes.values():
        rows.sort(key=lambda row: float(row["ctime"]))
    return notes


def build_figure(notes: dict[str, list[dict[str, str]]], benchmark: str, metric: str) -> go.Figure:
    # A chart for each note, because the slowest takes far longer than the fastest.
    row_count = -(-len(notes) // COLUMNS)
    fig = make_subplots(rows=row_count, cols=COLUMNS, subplot_titles=list(notes),
                        vertical_spacing=0.3 / row_count, horizontal_spacing=0.09)
    for i, (note, rows) in enumerate(notes.items()):
        place = {"row": i // COLUMNS + 1, "col": i % COLUMNS + 1}

        def ms(column: str) -> list[float]:
            return [float(row[column]) / NS_PER_MS for row in rows]

        times = [datetime.fromtimestamp(float(row["ctime"]) / 1000) for row in rows]
        lower, upper = ms(f"{metric}_lower_ns"), ms(f"{metric}_upper_ns")
        fig.add_trace(go.Scatter(x=times + times[::-1], y=upper + lower[::-1], fill="toself",
                                 fillcolor=BAND, line={"width": 0}, mode="lines", hoverinfo="skip"),
                      **place)
        details = [(low, high, row["conundrum_version"], row["git_commit"])
                   for low, high, row in zip(lower, upper, rows)]
        fig.add_trace(go.Scatter(x=times, y=ms(f"{metric}_ns"), customdata=details, name=note,
                                 mode="lines+markers", line={"color": LINE, "width": 2},
                                 marker={"size": 8, "line": {"color": SURFACE, "width": 2}},
                                 hovertemplate="<b>%{y:.3~f} ms</b> (%{customdata[0]:.3~f} to %{customdata[1]:.3~f})"
                                               "<br>%{x|%b %-d, %Y %H:%M}"
                                               "<br>v%{customdata[2]}, %{customdata[3]}<extra></extra>"),
                      **place)
    fig.update_yaxes(rangemode="tozero", ticksuffix=" ms", gridcolor=GRID, zeroline=False, nticks=5)
    fig.update_xaxes(showgrid=False, linecolor=GRID, nticks=6)
    fig.update_annotations(font={"size": 15, "color": TEXT})
    fig.update_layout(title={"text": f"Conundrum benchmark: {benchmark}"
                                     f"<br><sup>{metric.capitalize()} time per run, with its 95% confidence interval. "
                                     "Lower is faster. Each chart has its own scale.</sup>"},
                      height=130 + 270 * row_count, margin={"t": 120}, showlegend=False,
                      paper_bgcolor=SURFACE, plot_bgcolor=SURFACE,
                      font={"family": "system-ui, sans-serif", "color": MUTED_TEXT}, title_font_color=TEXT)
    return fig


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--csv", type=Path, help="read this file instead")
    parser.add_argument("--benchmark", default="full_parse", choices=["full_parse", "get_title"])
    parser.add_argument("--metric", default="mean", choices=["mean", "median"])
    parser.add_argument("--output", type=Path, help="save an HTML file instead of opening the browser")
    args = parser.parse_args()

    fig = build_figure(read_notes(args.csv or default_csv(), args.benchmark), args.benchmark, args.metric)
    if args.output:
        fig.write_html(args.output)
        print(f"Saved {args.output}")
    else:
        fig.show(renderer="browser")


if __name__ == "__main__":
    main()
