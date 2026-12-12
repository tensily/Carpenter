# Author a pedagogically complete lesson

A lesson that teaches itself: every notebook carpenter renders should be
self-contained — it opens with a story that motivates the concept, defines the
concept from scratch, teaches the mechanics, and closes with the moral — before
any practice or quiz appears. This scenario authors one such lesson end-to-end:
lock the answer key, create the lesson, and verify the notebook runs clean.
Running example: a convolution lesson in the `signals` course (assumed to exist
with its venv from here on; `build-a-course.md` scaffolds both).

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
| opening story | first section, markdown snippet | a concrete vignette ending in the question the lesson answers |
| the concept | second section, markdown snippet | the lesson's building block from two angles: **what it is** (minimal formula, every symbol named, `$` / `$$` math), **how it works** (a worked example in real numbers, not a graded case), **where it's used** (2–4 domains — a sentence, not a case study), **why it's a building block** |
| foundation walk | the section immediately before each practice | the same operation, step by step, on an analogous input that is not a graded case. A `**Think:**` line is a guess before the cell, not a substitute for the practice. When the operation is code, the walk is a `kind: code` cell whose helper is not the graded function |
| four practices | attached to the section that earned them | one concept, four angles, each ≥3 cases: write the object; a case a plausible wrong implementation fails; what stays still when the input is duplicated or shifted; a case study (same structure, different names) |
| two quizzes | end of the lesson | recombine those moves. Do not repeat a practice under a new name with the same numbers |
| the moral | last section, markdown snippet | 2–3 sentences tying story → concept; never reveals a solution |

Discipline:

- **Self-containment** — the lesson may not assume an external lecture: every
  building block and every invoked tool (`np.convolve`, `signal.lfilter`, …)
  gets a plain-language line at point of use.
- **Guide-don't-give** — teaching prose never states a practice/quiz answer.
  Worked examples use *analogous* numbers, not the graded ones; the answer key
  lives only in the `solution:` fields, which `lesson verify` locks and the
  rendered notebook never shows.
- **Foundation, not context** — before a practice or quiz, walk the method
  step by step on an analogous input. A prose conclusion with no walk is not
  enough. When the operation is code, the runnable helper is not named the
  graded function, and it does not use a graded case.
- **One concept per lesson** — story, both angles, all four practices, and both
  quizzes point at the same building block. A second concept is not how you
  fill the exercise count.
- **Notebook math** — inline `$...$`, display `$$...$$` on its own line. Never
  `\(...\)` or `\[...\]`. Jupyter's markdown parser eats the backslash, and the
  learner reads raw TeX. Same rule in prompts.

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
title: "Convolution: the system's fingerprint"
slug: convolution-basics
sections:
  - title: The canyon always answers the same way
    snippets:
      - kind: markdown
        content: |
          Yodel into a canyon — or clap in a stairwell — and the wall replies
          with the same echo pattern every time: shout louder and it scales,
          shout later and it shifts. The echo pattern is the canyon's
          fingerprint, and everything you ever hear back is your voice stamped
          with it.

          An LTI system is that canyon. This lesson is about the stamping
          operation — convolution — and the one recording that predicts every
          reply: the impulse response.
  - title: What convolution is
    snippets:
      - kind: markdown
        content: |
          **What it is —** Convolution answers: "a burst that happened *then*
          is still ringing *now* — by how much?" For each output time n, flip
          the impulse response h, slide it to n, multiply with the input x
          point by point, and sum the overlaps:

          $$y[n] = \sum_k x[k]\,h[n-k]$$

          **How it works —** $x = [1, 2]$, $h = [1, 1]$: $y[0] = 1$,
          $y[1] = 3$, $y[2] = 2$. So $[1, 2] * [1, 1] = [1, 3, 2]$
          — the input, smeared over three samples instead of two. Length is
          $2 + 2 - 1 = 3$, and swapping the sample values does not change it.

          **Where it's used —** room reverb (each wall reflection is a tap of
          h); image blur and sharpening (the same sum in two dimensions); the
          probability of a sum of two independent quantities; moving averages
          in economics; the convolution layers of machine vision.

          **Why it's a building block —** h *is* the entire system: measure it
          once and convolution predicts the output to every possible input,
          forever. And in the frequency domain convolution becomes plain
          multiplication — the fact that makes filters designable at all.
  - title: Flip, slide, sum
    snippets:
      - kind: markdown
        content: |
          The sum above is mechanical: flip h, slide it to position n,
          multiply the overlaps, add them. An input of length N convolved with
          a response of length M smears into a longer output — **Think:**
          before the practice below, at how many positions can at least one
          product land? Sketch the overlaps for N = 4, M = 3 in the margin
          first, then let the cell confirm you.
      - kind: code
        content: |
          import numpy as np
          np.convolve([1, 2, 3, 4], [1, 1, 1])
    practice:
      - name: conv_length
        signature: "def conv_length(n, m):"
        prompt: Return the length of the full convolution of a length-n signal with a length-m response, as an int.
        solution: |
          def conv_length(n, m):
              return n + m - 1
        cases:
          - compare: exact
            args: [4, 3]
            kwargs: {}
            expected: 6
          - compare: exact
            args: [1, 1]
            kwargs: {}
            expected: 1
          - compare: exact
            args: [5, 5]
            kwargs: {}
            expected: 9
      - name: length_ignores_values
        signature: "def length_ignores_values(x, h):"
        prompt: |
          Return the full-convolution length of sequences `x` and `h`, as an
          int. The values do not matter — only how long each sequence is.
        solution: |
          def length_ignores_values(x, h):
              return len(x) + len(h) - 1
        cases:
          - compare: exact
            args: [[1, 2], [1, 1]]
            kwargs: {}
            expected: 3
          - compare: exact
            args: [[9, 9, 9], [1]]
            kwargs: {}
            expected: 3
          - compare: exact
            args: [[1], [1, 1, 1]]
            kwargs: {}
            expected: 4
      - name: delay_does_not_stretch
        signature: "def delay_does_not_stretch(n, m, delay):"
        prompt: |
          A length-$n$ burst and a length-$m$ response, with the burst delayed
          by `delay` samples. Return the full-convolution length, as an int.
          The delay shifts the reply; it does not make it longer.
        solution: |
          def delay_does_not_stretch(n, m, delay):
              return n + m - 1
        cases:
          - compare: exact
            args: [4, 3, 0]
            kwargs: {}
            expected: 6
          - compare: exact
            args: [4, 3, 10]
            kwargs: {}
            expected: 6
          - compare: exact
            args: [1, 1, 5]
            kwargs: {}
            expected: 1
  - title: The stairwell is the same sum
    snippets:
      - kind: markdown
        content: |
          A clap of a few samples and a stairwell that rings for a few more
          are not a new operation. The ringing is $h$, the clap is $x$, and
          the length of what you hear is the same smear as above. The names
          changed. The sum did not.
      - kind: code
        content: |
          import numpy as np
          clap = [1, 0, 1]
          ring = [1, 0.5]
          print(len(np.convolve(clap, ring)))
    practice:
      - name: stairwell_span
        signature: "def stairwell_span(clap, ring):"
        prompt: |
          `clap` and `ring` are sequences. Return how many samples you hear
          back, as an int — the full convolution length, not the longer input.
        solution: |
          def stairwell_span(clap, ring):
              return len(clap) + len(ring) - 1
        cases:
          - compare: exact
            args: [[1, 0, 1], [1, 0.5]]
            kwargs: {}
            expected: 4
          - compare: exact
            args: [[1], [1, 1, 1]]
            kwargs: {}
            expected: 4
          - compare: exact
            args: [[1, 1], [1]]
            kwargs: {}
            expected: 2
  - title: The moral of the story
    snippets:
      - kind: markdown
        content: |
          Every room you have ever clapped in was handing you its impulse
          response. Once you can read h, a filter, a phone line, and a
          cathedral are the same homework problem: convolve and find out.
quizzes:
  - name: echo_taps
    signature: "def echo_taps(fs, delay_s):"
    prompt: |
      An echo delays the input by `delay_s` seconds. Return how many samples
      that is at sample rate `fs`, as an int.
    solution: |
      def echo_taps(fs, delay_s):
          return round(fs * delay_s)
    cases:
      - compare: exact
        args: [44100, 0.1]
        kwargs: {}
        expected: 4410
      - compare: exact
        args: [1000, 0.5]
        kwargs: {}
        expected: 500
      - compare: exact
        args: [8000, 0]
        kwargs: {}
        expected: 0
  - name: cathedral_span
    signature: "def cathedral_span(clap_n, reverb_m):"
    prompt: |
      A clap of `clap_n` samples in a room whose impulse response is
      `reverb_m` samples. Return how many samples the reply lasts, as an int.
      This is not `echo_taps` — seconds and a sample rate are a different
      question.
    solution: |
      def cathedral_span(clap_n, reverb_m):
          return clap_n + reverb_m - 1
    cases:
      - compare: exact
        args: [8, 4]
        kwargs: {}
        expected: 11
      - compare: exact
        args: [1, 1]
        kwargs: {}
        expected: 1
      - compare: exact
        args: [3, 3]
        kwargs: {}
        expected: 5
```
```json
{"status":"ok","message":"lesson verified: (spec)","data":{"lesson_id":null,"checked":6,"passing":6,"failing":0,"checkables":[{"owner_type":"practice","owner_id":"conv_length","name":"conv_length","has_solution":true,"passed":3,"total":3},{"owner_type":"practice","owner_id":"length_ignores_values","name":"length_ignores_values","has_solution":true,"passed":3,"total":3},{"owner_type":"practice","owner_id":"delay_does_not_stretch","name":"delay_does_not_stretch","has_solution":true,"passed":3,"total":3},{"owner_type":"practice","owner_id":"stairwell_span","name":"stairwell_span","has_solution":true,"passed":3,"total":3},{"owner_type":"quiz","owner_id":"echo_taps","name":"echo_taps","has_solution":true,"passed":3,"total":3},{"owner_type":"quiz","owner_id":"cathedral_span","name":"cathedral_span","has_solution":true,"passed":3,"total":3}]}}
```

Each `solution` ran against its own cases in the course venv — the key is
proven correct *before* any learner sees the lesson
([adr/015](../docs/adr/015-reference-solution-verify.md)). Note the
guide-don't-give discipline in the spec itself: the prose works an analogous
example ([1, 2] ∗ [1, 1]) and asks the learner to sketch the N = 4, M = 3 case,
but never states the length formula the practices grade. The third
`conv_length` case is $5+5-1=9$, so an implementation that returns $n$
("same" mode) fails. `delay_does_not_stretch` keeps the length still when
the burst is shifted. `stairwell_span` is the same sum under new names.

## 3. Create the lesson (renders notebook + verification-only helper)

```sh
carpenter -c signals lesson create --spec <lesson-spec>.yaml
```
```json
{"status":"ok","message":"lesson created: convolution-basics","data":{"id":"convolution-basics","slug":"convolution-basics","path":"<root>/courses/signals/lessons/01-convolution-basics","counts":{"sections":5,"practice":4,"quizzes":2,"cases":18}}}
```

## 4. Verify the notebook runs clean

```sh
carpenter -c signals lesson execute convolution-basics --allow-errors
```
```json
{"status":"ok","message":"lesson executed: convolution-basics","data":{"id":"convolution-basics","executed":true,"cells":{"total":27,"ran":27,"errored":0},"errors":[]}}
```

Fresh stubs only `raise` at call time, so `errored:0` is the expected state —
practice/quiz cells define functions; they don't raise at definition time. The
check cells printed the real contract (`PASS`/`FAIL <id> <case>` + a `k/n`
summary, never an expected value) when the learner fills the stubs.
