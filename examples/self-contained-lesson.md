# Author a pedagogically complete lesson

A lesson that teaches itself: every notebook carpenter renders should be
self-contained. Pick one voice and do not mix the two inside a lesson.

**Facts** — a named object or procedure: a data structure, an algorithm, a
LeetCode pattern, an API. The first sentence says what the thing is. A term is
defined when it is first used. One walk-through, on numbers that are not
graded, comes before any practice or quiz. No opening story. No metaphor
carried from lesson to lesson.

**Story** — an idea that is hard to see until a scene makes the mechanism
visible: statistics, probability, signals, "why this operation exists." A short
scene opens the lesson and ends in the question it answers. Then the
definition, in plain sentences. The scene does not replace the definition, and
it is not stretched across the course.

This scenario authors one facts lesson end-to-end: lock the answer key, create
the lesson, and verify the notebook runs clean. Running example: a convolution
lesson in the `signals` course (assumed to exist with its venv from here on;
`build-a-course.md` scaffolds both). Convolution is a defined operation, so
the voice is facts. A mean, in a statistics course, would open with a scene
instead — see the note after the anatomy.

The fenced ` ```sh ` blocks below are the real flow; the ` ```yaml ` blocks are
the specs and the ` ```json ` blocks are the result envelopes. (Only the `sh`
blocks are counted by the compile-time scenario gate — see
`docs/adr/013-compile-enforced-scenarios.md`.)

## The lesson anatomy (markdown → spec)

Every rendered markdown cell is a `sections[].snippets[]` entry with
`kind: markdown`; runnable cells are `kind: code`. Author the snippets in this
canonical order:

| notebook cell | spec location | what it carries |
|---|---|---|
| what it is | first section, markdown snippet | facts voice: plain sentences. The first sentence names the thing. Define each term in the sentence where you first use it |
| one walk-through | next section | one example in real numbers that are not a graded case. A `kind: mermaid` snippet only when the shape is the point |
| the exercise | practice on that section, quizzes at the end | the contract: input, output, edge cases. An early practice may name the idea in plain words. A later quiz does not restate the method |

A story lesson inserts one cell before "what it is": a short scene that ends in the question. It may add a short close after the walk-through that ties the scene back to the definition. It still has the definition and the non-graded example. A mean might open like this, and then define the mean in the next cell:

```markdown
The cafe rings up 2, 9, and 4. Nobody ordered the average of those three
tickets, but the owner still asks one question: if every ticket had been the
same, what number would have brought in the same money?
```

That scene is one lesson. It is not a cafe metaphor carried into variance, the median, and the next ten lessons.

Discipline:

- **Self-containment** — the lesson may not assume an external lecture: every
  building block and every invoked tool (`np.convolve`, `signal.lfilter`, …)
  gets a plain-language line at point of use.
- **One voice** — facts or story, agreed before the first lesson. Do not mix
  them inside a lesson. Do not label sections "What it is / How it works /
  Where it's used / Why it's a building block". Do not use jargon the learner
  has not been taught.
- **Guide-don't-give** — teaching prose never states a practice/quiz answer.
  Worked examples use *analogous* numbers, not the graded ones; the answer key
  lives only in the `solution:` fields, which `lesson verify` locks and the
  rendered notebook never shows.
- **One concept per lesson** — the definition, the walk-through, the practice,
  and the quiz all point at the same idea.

## 1. Create the venv (once per course)

Required before `lesson verify` / `lesson execute` (uses `uv`).

```sh
carpenter -c signals venv create --python 3.12
```

## 2. Lock the answer key before creating

```sh
carpenter -c signals lesson verify --spec <lesson-spec>.yaml
```

`<lesson-spec>.yaml`:
```yaml
title: Convolution
slug: convolution-basics
sections:
  - title: Overlap, then add
    snippets:
      - kind: markdown
        content: |
          Convolution combines two sequences. For each output index n, flip
          the second sequence, slide it so it lines up at n, multiply the
          overlapping samples, and add those products:

          $$y[n] = \sum_k x[k]\,h[n-k]$$

          x is the input. h is the impulse response: what the system does to a
          single 1. n is the output index. k runs over the samples that
          overlap at that index. A missing sample is 0.
  - title: One short pair
    snippets:
      - kind: markdown
        content: |
          Take x = [1, 2] and h = [1, 1]. These numbers are not an exercise.

          At n = 0 the only overlap is 1·1, so y[0] = 1.
          At n = 1 the overlaps are 2·1 and 1·1, so y[1] = 3.
          At n = 2 the only overlap is 2·1, so y[2] = 2.

          [1, 2] convolved with [1, 1] is [1, 3, 2]. The output is longer than
          the input. The practice asks how long, for a general N and M. The
          cell below uses a different pair, so you can see the smear before
          you write the function.
      - kind: code
        content: |
          import numpy as np
          print(np.convolve([1, 2, 3, 4], [1, 1, 1]))
    practice:
      - name: conv_length
        signature: "def conv_length(n, m):"
        prompt: Return the length of the full convolution of a length-n signal with a length-m response, as an int.
        solution: |
          def conv_length(n, m):
              return n + m - 1
        cases:
          - compare: exact
            args:
              - 4
              - 3
            kwargs: {}
            expected: 6
          - compare: exact
            args:
              - 1
              - 1
            kwargs: {}
            expected: 1
quizzes:
  - name: echo_taps
    signature: "def echo_taps(fs, delay_s):"
    prompt: An echo delays the input by delay_s seconds. Return how many samples that is at sample rate fs, as an int (round half to even is fine).
    solution: |
      def echo_taps(fs, delay_s):
          return round(fs * delay_s)
    cases:
      - compare: exact
        args:
          - 44100
          - 0.1
        kwargs: {}
        expected: 4410
```
```json
{"status":"ok","message":"lesson verified: (spec)","data":{"lesson_id":null,"checked":2,"passing":2,"failing":0,"checkables":[{"owner_type":"practice","owner_id":"conv_length","name":"conv_length","has_solution":true,"passed":2,"total":2,"cases":[{"case_id":"conv_length-0","passed":true},{"case_id":"conv_length-1","passed":true}]},{"owner_type":"quiz","owner_id":"echo_taps","name":"echo_taps","has_solution":true,"passed":1,"total":1,"cases":[{"case_id":"echo_taps-0","passed":true}]}]}}
```

Each `solution` ran against its own cases in the course venv — the key is
proven correct *before* any learner sees the lesson
([adr/015](../docs/adr/015-reference-solution-verify.md)). The prose works an
analogous pair, [1, 2] with [1, 1], and does not print the graded length. The
practice states the contract. It does not restate the sum.

## 3. Create the lesson (renders notebook + verification-only helper)

```sh
carpenter -c signals lesson create --spec <lesson-spec>.yaml
```
```json
{"status":"ok","message":"lesson created: convolution-basics","data":{"id":"convolution-basics","slug":"convolution-basics","path":"<root>/courses/signals/lessons/01-convolution-basics","counts":{"sections":2,"practice":1,"quizzes":1,"cases":3}}}
```

## 4. Verify the notebook runs clean

```sh
carpenter -c signals lesson execute convolution-basics --allow-errors
```
```json
{"status":"ok","message":"lesson executed: convolution-basics","data":{"id":"convolution-basics","executed":true,"cells":{"total":8,"ran":8,"errored":0},"errors":[]}}
```

Fresh stubs only `raise` at call time, so `errored:0` is the expected state —
practice/quiz cells define functions; they don't raise at definition time. The
check cells printed the real contract (`PASS`/`FAIL <id> <case>` + a `k/n`
summary, never an expected value) when the learner fills the stubs.
