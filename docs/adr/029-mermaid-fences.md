# ADR-029: diagram snippets render as mermaid fences

Date: 2026-12-10 · Status: Accepted

## Context

Lessons need diagrams when structure is the point (a tree, a graph, a call
flow, algorithm steps) — not as decoration. nbformat has no diagram cell.
JupyterLab 4.1 and Notebook 7.1 render a mermaid fence inside a markdown cell
with mermaid.js bundled in the app: no extension, no CDN, no extra Python
package. carpenter already installs JupyterLab and runs notebooks through
nbconvert, which skips markdown cells.

## Decision

`sections.snippets[].kind` accepts `mermaid` alongside `markdown` and `code`.
`snippets[0]` stays `markdown`.

- **Store** the authored content unchanged (bare diagram source, or exactly one
  mermaid fence). No schema migration — `snippets` is already a JSON text
  column. Empty content, an unknown kind, or a fence that is not a single
  mermaid fence is a `ValidationError`. No mermaid grammar parse; JupyterLab is
  the renderer.
- **Render** a markdown cell, `managed=section-mermaid`, whose source is one
  mermaid fence. Bare source is wrapped; a single existing fence is not wrapped
  again. Sync regenerates it wholesale, like other section cells. The managed
  key includes `section_id` and `snippet_id` so learner cells stay anchored
  per snippet.
- **Viewer floor:** course venvs depend on `jupyterlab>=4.1`, so a new
  `venv create` cannot resolve a Lab that lacks mermaid. Opening `lesson.ipynb`
  in that JupyterLab draws the diagram. `lesson execute` and `quiz run` skip
  the cell, so a diagram cannot fail the run.

## Consequences

+ Diagrams are portable nbformat: the same fence GitHub-flavored markdown and
  JupyterLab document. No new cell type, no Node toolchain, no image outputs
  for execute to wipe.
+ The agent authors `kind: mermaid` only when a figure carries the concept.
  The learner sees it by opening the notebook, not by running a cell.
− Classic Notebook 6 does not render the fence. carpenter does not install it.
− VS Code and other non-Jupyter viewers may show the fence as source. Accepted:
  the project viewer is the course JupyterLab.
− HTML export is not a carpenter path. Current nbconvert happens to render the
  fence; that is not the contract.
