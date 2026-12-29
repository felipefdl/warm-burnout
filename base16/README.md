# Warm Burnout for Base16

One palette for every app with a Base16 template. Your dotfiles can burn out together.

## Install with Tinty

Install [Tinty](https://github.com/tinted-theming/tinty) and run these commands from this directory or the unpacked release zip:

```sh
tinty sync
schemes="$(tinty config --data-dir-path)/custom-schemes/base16"
mkdir -p "$schemes"
cp warm-burnout-dark.yaml warm-burnout-light.yaml "$schemes/"
tinty list --custom-schemes
tinty apply base16-warm-burnout-dark
```

For Warm Burnout Light, run `tinty apply base16-warm-burnout-light`. Tinty applies the scheme to the templates in your `config.toml`. Without a config, it uses the shell template.

## Use another Base16 builder

Choose a builder that reads the [Tinted Theming scheme format](https://github.com/tinted-theming/schemes). Put the YAML files under `base16/` in its schemes directory, render the template for your app and install the generated theme as the template directs.

These files use a nested `palette` with quoted `#RRGGBB` values. Older builders that expect `base00` at the top level won't read them.
