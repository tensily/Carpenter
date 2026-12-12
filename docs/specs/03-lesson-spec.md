# LessonSpec

Authored YAML consumed by `lesson create --spec -` / `lesson update --spec -`.

<!-- BEGIN GENERATED -->
| field | type | rule |
|-------|------|------|
| title | string | required |
| slug | string? | derived from title if absent |
| order | int? | appended (max+1) if absent |
| sections[].snippets | `{kind, content}`[] | required; `kind` ∈ markdown\|code\|mermaid; **`snippets[0].kind == "markdown"`**; `mermaid` is bare diagram source or one fence, rendered as a markdown cell (JupyterLab ≥ 4.1; [adr/029](../adr/029-mermaid-fences.md)) |
| sections[].practice / quizzes | Checkable[] | array index ⇒ `ord` |
| cases[].compare | enum | `exact`(default) \| `sorted` \| `set` |
| cases[].args | array | default `[]` |
| cases[].kwargs | object | default `{}` |
| cases[].expected | any | required |
| practice[]/quizzes[].solution | string? | **author reference solution** (Python defining the fn `name`); author-only — never rendered/shown to learner; verified by `lesson verify` ([adr/015](../adr/015-reference-solution-verify.md)) |

**Checkable** (shared): `{name, signature, prompt?, cases[]}`. `expected` for a `sorted`/`set` case must be sortable/hashable else the case errors (`error:"unsortable"`/`"unhashable"`).

Example:

```yaml
title: Arrays 101
slug: arrays-101
order: 1
sections:
  - title: What is an array
    snippets: 
      - kind: markdown
        content: An array stores items contiguously…
      - kind: code
        content: |-
          import numpy as np
          np.array([1, 2, 3])
    practice: 
      - name: sum_array
        signature: "def sum_array(arr):"
        prompt: Return the sum of the array.
        cases: 
          - compare: exact
            args: 
              - 
                - 1
                - 2
                - 3
            kwargs: {}
            expected: 6
          - compare: exact
            args: 
              - []
            kwargs: {}
            expected: 0
        solution: |
          def sum_array(arr):
              return sum(arr)

quizzes:
  - name: max_value
    signature: "def max_value(arr):"
    prompt: …
    cases: 
      - compare: exact
        args: 
          - 
            - 3
            - 1
            - 2
        kwargs: {}
        expected: 3
```
<!-- END GENERATED -->

## Notebook markdown

Section markdown and prompts are copied into markdown cells unchanged. Jupyter
renders inline math as `$...$` and display math as `$$...$$` on its own line.
`\(...\)` and `\[...\]` are not safe: the markdown parser consumes the
backslash. `\begin{align}` / `\begin{equation}` belong inside `$$`.

How many practices a lesson carries is authoring discipline, not a field in
this table. The floor (four practices, two recombining quizzes, a case study
that is a graded function) lives in the skill's Pedagogy and in
`examples/self-contained-lesson.md`.

## Mermaid snippets

`kind: mermaid` is optional and cannot be `snippets[0]`. Content is bare diagram
source, or exactly one mermaid fence with a non-empty body. Render wraps bare
source in one fence and does not double-wrap a fence already present. The cell
is markdown (`managed=section-mermaid`) and is regenerated on sync like other
section cells. JupyterLab ≥ 4.1 — the course venv floor — draws the fence when
the notebook is opened. The cell is not executed by `lesson execute` or
`quiz run`. See [adr/029](../adr/029-mermaid-fences.md).
