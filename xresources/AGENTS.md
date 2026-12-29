# Xresources

Use the [root palette and brand rules](../AGENTS.md). Match `foreground`, `background` and `cursorColor` to the canonical variant and `color0` through `color15` to the same indices in `../ghostty/warm-burnout-{dark,light}`.

Keep the `*.` prefix so clients other than xterm can use the same resources. Use `!` for comments: `xrdb` runs the C preprocessor, which treats lines starting with `#` as directives.

Run `cargo test --test xresources` after changing either variant.
