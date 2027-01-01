# Changelog

All notable changes to Termical are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Until 1.0.0, a minor version may contain breaking changes.

## [Unreleased]

## [0.5.0] - 2027-01-01

### Added

- Install with Homebrew on macOS and Linux: `brew install morrisonkuhlsen/termical/termical` ([#20]).
- Inference mode: 5 confidence intervals, 6 hypothesis tests, minimum sample size, power and Cohen's d. Tests show
  the statistic, the degrees of freedom, the two-sided p-value and both one-sided ones, with the tails shaded in a
  plot ([#16]).

### Fixed

- In a small window, the line under the chosen key no longer crosses its label.

## [0.4.0] - 2026-12-29

### Added

- A `PKGBUILD` to install Termical on Arch Linux as a pacman package ([#20]).
- Data mode: 15 measures of a list, from mean and quartiles to skewness and kurtosis, with a histogram ([#15]).
- Regression mode: line, correlation, R², Spearman, prediction, residual error, t and p-value, with a scatter
  plot ([#15]).
- Paste a list or two columns from a spreadsheet into any table. It goes in whole, or a message says which row
  to correct. In English, put a space, a tab or `;` between values: `1,25` is refused, because it could be one
  number or two ([#15]).
- In the window, `F6` and `F7` store and recall the memory in every mode. In Probability and Random variable,
  where other keys take the place of `MS` and `MR`, they are in the top bar ([#34], [#42]).

### Fixed

- A long number pasted into a field is no longer cut at the field limit.
- In the terminal, a number too wide for its table cell loses digits instead of its exponent ([#42]).
- A quantile much larger than the standard deviation is shown with up to 15 digits: N(1000000, 0.001²) at 0.975
  gives 1000000.00195996, not 1000000.002 ([#34]).

## [0.3.0] - 2026-12-28

### Added

- Probability mode: 15 distributions, with `≤`, `<`, `≥`, `>`, from a to b, and quantiles. Each tail is
  computed directly, and the steps are shown ([#13]).
- Plots in the terminal and in the window, with the region of the event shaded ([#13]).
- Events mode: union, conditional, intersection, total probability, Bayes, complement, difference,
  independence, at least one, and odds, with the steps. Impossible values are refused with the reason ([#14]).
- Random variable mode: expected value, second moment, variance, standard deviation and entropy from a table of
  x and P(x), typed row by row. A table that does not add up to 1 is refused ([#14]).
- In the terminal, `F9` switches to the complement and `F10` goes from a probability back to x.

### Changed

- The calculator opens in Probability mode. `F2` switches to the others.

## [0.2.0] - 2026-12-22

### Added

- Prebuilt programs for Linux, Windows and macOS, with SHA-256 checksums ([#19]).
- Counting mode: factorial down to a number, as in `60·59·58·57·56·55`.
- One-shot mode: `termical 'C(52,5)'` prints the answer and exits. It also reads one expression per line
  from a pipe, and takes `--steps` and `--json` ([#21]).
- `F8` copies the result, and pressed again copies it with the expression, in the terminal and in the
  window ([#22]).
- Expressions accept `sqrt`, `phi`, `pi` and `P(n,k)` ([#23]).
- The terminal app starts with the light or dark theme that matches the terminal background ([#24]).
- The Morrison Kühlsen logo now shows on Windows Terminal 1.22 or newer.

### Changed

- **Breaking:** MK Calc is now called Termical. The command is `termical` instead of `mkcalc`, and the
  language variable is `TERMICAL_LANG` instead of `MKCALC_LANG`. To upgrade, run
  `cargo uninstall mkcalc` and install again.
- Windows Terminal gets the 24-bit dark and light themes instead of the terminal's own colors.

### Fixed

- The message for a name that does not exist shows the whole word.
- Unavailable keys no longer look darker than the available ones in the light theme, on terminals that
  darken dim text.

## [0.1.0] - 2026-12-22

First version, under the name MK Calc.

### Added

- Counting mode: factorials, arrangements, combinations with and without repetition, circular
  permutations, derangements, multinomials, Stirling and Catalan numbers.
- Expression mode: exact fractions for everything rational, and a running error bound for roots,
  logarithms, exponentials and Φ, so that only guaranteed digits are shown.
- Step-by-step explanation of every result, history, memory and `Ans`.
- Terminal app with keyboard and mouse, dark and light themes, and the logo on terminals with the kitty
  graphics protocol.
- Desktop window with the same modes.
- English and Brazilian Portuguese.

[#13]: https://github.com/morrisonkuhlsen/termical/issues/13
[#14]: https://github.com/morrisonkuhlsen/termical/issues/14
[#15]: https://github.com/morrisonkuhlsen/termical/issues/15
[#16]: https://github.com/morrisonkuhlsen/termical/issues/16
[#19]: https://github.com/morrisonkuhlsen/termical/issues/19
[#20]: https://github.com/morrisonkuhlsen/termical/issues/20
[#21]: https://github.com/morrisonkuhlsen/termical/issues/21
[#22]: https://github.com/morrisonkuhlsen/termical/issues/22
[#23]: https://github.com/morrisonkuhlsen/termical/issues/23
[#24]: https://github.com/morrisonkuhlsen/termical/issues/24
[#34]: https://github.com/morrisonkuhlsen/termical/issues/34
[#42]: https://github.com/morrisonkuhlsen/termical/issues/42
[Unreleased]: https://github.com/morrisonkuhlsen/termical/compare/v0.5.0...HEAD
[0.5.0]: https://github.com/morrisonkuhlsen/termical/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/morrisonkuhlsen/termical/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/morrisonkuhlsen/termical/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/morrisonkuhlsen/termical/compare/b23414d...v0.2.0
[0.1.0]: https://github.com/morrisonkuhlsen/termical/tree/b23414d
