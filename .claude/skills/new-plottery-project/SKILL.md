---
name: new-plottery-project
description: Create a new Plottery project (a Rust generative-art generator for pen plotters) from an artwork idea and get a first rendered sketch fast, then iterate. Use when the user wants a new plottery project, wants to sketch, try or prototype a plotter artwork idea, or start a new drawing generator, even if they don't say "project".
---

# New Plottery project: idea to first sketch

The goal is a first sketch of the user's idea that renders, quickly. Rough is fine. The user iterates
from there in the editor, with you changing the code. Don't polish before they have seen it.

This skill only says what to do and where to look. The details live in the sources it points to;
read them there. How to handle a project is in the `AGENTS.md` that `plottery new` generates in the
project root: reading it is step 5, and nothing in it is repeated here.

## 1. Pin down the idea

Restate the idea in one or two sentences: what is drawn, the composition, what varies. Make the open
choices yourself and say which ones you made. Ask only if the idea is too vague to draw anything, and
then together with the question in step 2, so the user answers once.
What the user will want to tune while looking at it becomes the first params.

## 2. Decide where it goes

**Already in a new project:** if the working directory is inside a Plottery project (a `*.plottery`
file in it or a parent folder) that is still the untouched template, the user made it for this idea.
Use it as it is, with its name, and skip `plottery new` in step 4. Say so in one line. Untouched means
its `<name>/src/generate.rs` still draws the template's circle spiral (compare with
`project/cargo_project_template/src/generate.rs` in the Plottery checkout) and its git repository has
no commits yet. A project with work in it is not to be built over.

**Otherwise** suggest a full path `<parent>/<name>` and ask the user to confirm it or name another:

- **Parent folder:** one of the folders the editor shows (`plottery list --roots`), or the category
  subfolder of one that fits the idea, so the project shows up in the editor.
- **Name:** snake_case and descriptive, it is also the crate name.
- If the path already exists, suggest another name instead of deleting anything.

## 3. Find starting points

Reusing a working piece is faster than writing it again. Look here, and tell the user what you build on:

- **The user's projects:** `plottery list` prints their folders. Per project,
  `<name>/src/generate.rs` shows how it draws and the png that `plottery preview <folder>` prints
  what. Grep their sources for a technique or lib type to see it used in practice.
- **Plottery's examples:** `examples/` in the Plottery checkout. Each `generate.rs` opens with a
  comment saying what it shows, and `preview.png` is its render.
- **The template:** `project/cargo_project_template/src/generate.rs`, what every new project starts with.
- **The library:** the "What Plottery already has" table in the project's `AGENTS.md`. Before the
  project exists, read it in `project/resources/AGENTS.md` in the Plottery checkout, its template.

The Plottery checkout is the one set with `plottery set-home` (`plottery_home` in
`project/src/plottery_config.rs`), or at the `path` dependency in an existing project's `Cargo.toml`.

Reuse by copying functions or modules into the new project, not by copying a project folder: a folder
carries its name, git repository and editor state.

## 4. Create the project

Skip this if you use the project you are in. Otherwise run `plottery new` at the path from step 2;
`plottery new --help` has the syntax. For the library source, use whatever the user's other projects
use. Look at their `Cargo.toml`.

## 5. Read the project's `AGENTS.md`

Never skip this, also not in a project that already existed. Read the `AGENTS.md` in the project
root completely before writing any code, and follow it from here on. It is the source for how to
handle a project: how the user works with it, layout, the CLI loop, params, layers, conventions and
when work counts as done.

## 6. Write the first sketch

Replace the template in `generate.rs`:

- A one-line comment above `Params` saying what the project draws, like the examples have.
- Only `seed`, `paper`, `draw_frame` and the two to five params that matter most for the idea. More
  come later.
- Always add `draw_frame: bool`, off by default, for the cut line as `AGENTS.md` describes under
  Conventions. The template draws the paper edge unconditionally; don't keep that.
- Fit the finished drawing into the inner rect, as Conventions also describe. Usually scale it to
  fill the inner rect, so params like a cell size or a count never leave the drawing smaller than
  the margin allows. Skip that only when the size is meant literally, like a fixed scale.
- The simplest version that shows the composition. Shortcuts are fine (straight lines before splines,
  a fixed count before a density field), but split it into small functions per element so each part
  can be refined on its own.
- If the drawing comes about over iterations (growth, a simulation, relaxation), call `snapshot` in
  that loop from the start, as `AGENTS.md` says under Conventions. It costs nothing in normal runs and
  lets the user make a video with `plottery animate`. Leave it out when nothing is built up in steps.

Build and render with the CLI as `AGENTS.md` describes, look at every png, and stop after a few rounds,
once it reads as the idea.

## 7. Hand it over

- `plottery run` once: the project is new, so it overwrites nothing of the user's, and the editor tile
  gets a thumbnail. After that, follow `AGENTS.md` on when not to use it.
- Offer `plottery open`.
- Tell the user briefly: what it draws, what it builds on, the params worth playing with, what is
  simplified, and the obvious next steps.
- Don't commit unless the user asks.
