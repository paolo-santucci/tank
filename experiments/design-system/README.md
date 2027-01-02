# Design system trial

The Develop screen of the [toolkit trial](../toolkit/README.md), redrawn with the [proposed design system](../../docs/design-system.md). It compared three proposals on a real window. **Paolo chose A on 2027-01-02.** The toolkit is still open. The photograph and its "development" are the same stand-ins as in the toolkit trial.

| A: dark panels, mid surround | B: dark panels, dark surround | C: greys of UI-2 before the choice |
| --- | --- | --- |
| ![A](screenshots/A-dark-panels-mid-surround.png) | ![B](screenshots/B-dark-panels-dark-surround.png) | ![C](screenshots/C-spec-greys.png) |

## Run

```sh
TRIAL_STYLE=dark cargo run --release            # A; dark-surround is B, mid is C
./check-contrast.py                             # text 4.5:1, controls 3:1
./package.sh DIRECTORY_WITH_THE_BINARY tank-design-system.flatpak
```

The Flatpak installs one launcher per proposal. Build its binary in `org.gnome.Sdk//51` with the `rust-stable` extension. Colours are in `themes/`, sizes in `sizes.json`.

## Checked on 2027-01-02

On the running program, under Weston with software rendering:

- All the contrast pairs in the script pass in both themes.
- Drag, typing, arrow keys and double-click reset work, and Tab goes from the slider to its number.
- The wheel over a slider that has no focus does not change it; over one that has focus it does (CTL-8).
- Sliders and numbers have names and values in the accessibility tree.
- The panel fits at 1024×600, in Italian and English.

Not checked: a real monitor and its profile, high contrast, large text, reduced motion, a real screen reader, speed.
