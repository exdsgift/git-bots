# Changelog

All notable changes to git-bots are recorded here, following
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.1] - 2026-12-28

### Added

- The Action warns when it finds no agent to draw, instead of leaving the profile
  without a picture and without a word.

### Changed

- The README shows every option and every agent, and has a prompt that lets a
  coding agent do the setup.

## [0.2.0] - 2026-12-28

### Added

- Four scenes by day: a meadow, cherry trees in bloom, a beach and falling snow.
- The `height` input and `--height`: a low, medium or tall band, 108, 144 or 180
  pixels high, round agents of the same size.
- The `edge` input and `--edge`: a clean cut, or a scene that ends in thinning
  pixels, in mist or in a torn outline.

### Changed

- The band is medium high unless you choose otherwise, 840×144 where it was
  840×108, and the land outgrows the agents: trees, gates and columns now stand
  higher than they do.
- The band has no frame any more, only round corners.

### Removed

- The forest and the bare night. The crypt stays, as the last of the five scenes.

## [0.1.0] - 2026-12-28

### Added

- 27 coding agents as pixel-art pets, with their provider's icon and name over
  their heads, on an 840×108 band that loops without a seam.
- Finding the agents that signed an account's public pull requests, how often,
  and how many of those were merged, written to `bots.json`.
- Friendship: merged pull requests feed an agent and bring you closer; without
  one for two weeks it dreams of the next.
- Things to do alone, such as coding, singing or dozing off, and scenes for two,
  such as tossing a ball or handing over a present.
- Three scenes that take turns: forest, crypt and night.
- A GitHub Action that redraws the band on a schedule.

[Unreleased]: https://github.com/exdsgift/git-bots/compare/v0.2.1...HEAD
[0.2.1]: https://github.com/exdsgift/git-bots/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/exdsgift/git-bots/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/exdsgift/git-bots/releases/tag/v0.1.0
