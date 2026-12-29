# Warm Burnout for Xresources

Your `.Xresources` file has outlived three jobs. Give it something warm to wear.

The `*.` prefix sets defaults for xterm, URxvt and other X clients that read these resources. For st, you need a build with the [Xresources patch](https://st.suckless.org/patches/xresources/).

## Try it for this session

From this directory or the unpacked release zip, run:

```sh
xrdb -merge warm-burnout-dark.Xresources
```

Open a new terminal window. For Warm Burnout Light, use `warm-burnout-light.Xresources` instead.

## Keep it after login

Copy both files into your home directory:

```sh
cp warm-burnout-dark.Xresources warm-burnout-light.Xresources ~/
```

Add this line to `~/.Xresources`, choosing the filename for the variant you want:

```c
#include "warm-burnout-dark.Xresources"
```

Reload the file and open a new terminal:

```sh
xrdb -merge ~/.Xresources
```

If your X session doesn't load `~/.Xresources` at login, add that command to your X startup script before launching any terminals. If a client keeps its old colors, check for more specific settings such as `XTerm*background` that override the wildcard defaults.
