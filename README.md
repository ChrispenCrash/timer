# timer

A `sleep` with progress.

---

Timer is a small CLI, similar to the `sleep` everyone already knows and loves, with a couple of extra features:

- a progress bar indicating the progression of said timer
- a timer showing how much time is left
- named timers
- multiple consecutive timers (pomodoro-style sequences)
- optional parallel mode for running multiple timers at once
- recurrent mode to loop timers a fixed number of times or forever

## Usage

```sh
timer <duration>
timer -n <name> <duration>
timer <name:duration> [<name:duration> ...]
timer -p <name:duration> [<name:duration> ...]
timer -r [<count>] <name:duration> [<name:duration> ...]
timer --help
```

It is possible to pass a time unit for `<duration>`.

Valid time units are "ns", "us" (or "µs"), "ms", "s", "m", "h". If no unit is passed, it defaults to seconds ("s").

If you want to show the start time in 24-hour format, use `--format 24h`. For example:

```sh
timer 5s --format 24h -n Demo
```

Currently, the two formats supported by the `--format` option are:

- `kitchen`: the default, example: `9:16PM`.
- `24h`: 24-hour time format, example: `21:16`.

### Multiple timers

Run a sequence of named timers (e.g. pomodoro) by passing `name:duration` pairs. Timers run one after another by default:

```sh
timer Work:25m Break:5m Work:25m Break:5m
```

To run all timers at the same time instead, use `-p` / `--parallel`:

```sh
timer -p Work:25m Break:5m
```

### Recurrent timers

Use `-r` / `--recurrent` to loop the whole sequence. Provide a count right after
the flag to repeat that many times:

```sh
timer -r 2 Work:40m Break:10m
```

This runs the `Work` timer, then the `Break` timer, then `Work`, then `Break`
(the sequence twice).

Omit the count to loop forever until you quit:

```sh
timer -r Work:40m Break:10m
```

This alternates `Work` and `Break` indefinitely. A running cycle counter is shown
in the header (e.g. `Cycle 1/2`, or just `Cycle 1` when looping forever).

The count must be a bare integer placed immediately after `-r`. Recurrent mode
works with a single timer too, e.g. `timer -r 3 5m` runs a 5-minute timer three
times.

### Keys

- `q` or `esc` — quit
- `ctrl+c` — interrupt (exits with error)

## Install

Build from source:

```sh
cargo build --release
```

The binary will be at `target/release/timer`.

## Inspired by

This project is a Rust reimplementation of [caarlos0/timer](https://github.com/caarlos0/timer), extended with multi-timer support.
