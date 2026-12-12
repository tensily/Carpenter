# ADR-030: notebook math delimiters and the practice floor

Date: 2026-12-12 · Status: Accepted

## Context

Lesson markdown is copied into notebook cells unchanged. Jupyter's markdown
parser (marked, and nbconvert's mistune) treats `\` as an escape, so a cell
authored as `\(x_1\)` renders as `(x_1)` and the learner reads raw TeX.
`$...$` and `$$...$$` are the delimiters the notebook docs prescribe and the
only pair that also typesets in JupyterLab, nbconvert, and the other notebook
viewers a learner actually opens.

Lessons were also landing as a fact sheet plus one practice and one quiz. A
`**Think:**` line does not make the learner move the idea. The problem set is
the course: the same concept, again, from another angle, then in another
costume.

## Decision

Authoring discipline, not a schema check. `lesson create` still accepts a
one-practice spec — the CLI does not grow a pedagogy validator.

- **Math.** Inline `$...$`. Display `$$...$$` on its own line. Do not write
  `\(...\)` or `\[...\]`. AMS environments stay inside `$$`. Prompts are
  markdown cells, so the same rule applies. Render does not rewrite
  delimiters.
- **Floor.** One concept. At least four practices, each with at least three
  cases: the object, a plausible wrong implementation that fails, an
  invariance (duplicate or shift the input; say what stays still), and a case
  study that is the same structure under different names. At least two quizzes
  recombine those moves. A "where it's used" sentence is not a case study.

The skill Pedagogy, the content walkthrough, and
`examples/self-contained-lesson.md` are the copies. They must not drift.

## Consequences

+ A learner opening `lesson.ipynb` sees typeset math, and a lesson is too
  short to finish by transcribing one function.
+ An agent that copies `build-a-course.md` gets the command shape only. That
  scenario says so.
+ Existing courses authored with `\(...\)` stay unreadable until their specs
  are rewritten and the lesson is re-rendered. This ADR does not migrate them.
