# Base16

Follow the [Tinted Theming styling guide](https://github.com/tinted-theming/home/blob/main/styling.md) and the [root palette](../AGENTS.md). Keep the filenames unprefixed: Tinty adds `base16-` to the slug.

## Slot mapping

- `base00`, `base03`, `base05`: canonical background, comments and foreground.
- `base01`: VS Code dark line highlight or light sidebar background.
- `base02`: VS Code `editor.findMatchBackground`. Base16 needs an opaque selection color, and the editor selection itself uses alpha.
- `base04`: VS Code light `terminal.ansiWhite` on dark, dark `editorOverviewRuler.findMatchForeground` on light. The same-variant muted foreground would reverse the ramp between comments and text.
- `base06`, `base07`: dark uses VS Code dark `terminal.ansiWhite` and light `input.background`. Light uses dark `editor.lineHighlightBackground` and dark `input.background`.
- `base08` through `base0B`: HTML tags (shared with variables), constants, types and strings.
- `base0C` through `base0F`: regex escapes, functions, keywords and operators. The last slot covers embedded language delimiters and deprecated syntax.

Keep `base00` through `base07` in increasing luminance order for dark and decreasing order for light. Run `cargo test --test base16` to check both schemes and their contrast floors.
