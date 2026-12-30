# Changelog

## [0.4.0](https://github.com/felipolis/pirates-parrot/compare/v0.3.0...v0.4.0) (2026-12-30)


### Features

* dictate with Cohere Transcribe 2, with live text that corrects itself ([afa0167](https://github.com/felipolis/pirates-parrot/commit/afa01673dc9835a327c307596388c74bdc31f1c5))
* give the app, the website and the parrots a brighter new look ([05adfc4](https://github.com/felipolis/pirates-parrot/commit/05adfc4df776de9eb7e9e2e270d7c127dfd5c102))
* remove the speech model from the computer ([19b5061](https://github.com/felipolis/pirates-parrot/commit/19b5061530a44c77fdb7d36091d7950848bc187a))


### Bug Fixes

* keep the invisible area next to the parrot from taking clicks ([80c9616](https://github.com/felipolis/pirates-parrot/commit/80c961661841d5318e7a221f77f178c08959857f))
* sharpen the drawings on high-density screens ([7a77fb5](https://github.com/felipolis/pirates-parrot/commit/7a77fb5c61adeb98852dcc302e69778a70282a6a))
* show the website in its own lettering from the first paint ([e7bd6f6](https://github.com/felipolis/pirates-parrot/commit/e7bd6f60204e5c8967e49fc1370d1c7e69cdd8c9))

## [0.3.0](https://github.com/felipolis/pirates-parrot/compare/v0.2.0...v0.3.0) (2026-11-29)


### Features

* offer new versions from signed GitHub releases ([57bfc86](https://github.com/felipolis/pirates-parrot/commit/57bfc86949204f6c80737ed6aefa182d6643bd0c))


### Bug Fixes

* an unknown value in the settings file resets only its own setting, not all of them ([57bfc86](https://github.com/felipolis/pirates-parrot/commit/57bfc86949204f6c80737ed6aefa182d6643bd0c))
* clicking the parrot during a dictation always finishes it, even while the model reloads ([57bfc86](https://github.com/felipolis/pirates-parrot/commit/57bfc86949204f6c80737ed6aefa182d6643bd0c))
* **core:** skipped microphones and ignored channel sends are now logged or explained ([2c752c4](https://github.com/felipolis/pirates-parrot/commit/2c752c46a42ea756e95eb82ea61286075eeab2d7))
* **core:** sturdier model installs and transcripts ([2c752c4](https://github.com/felipolis/pirates-parrot/commit/2c752c46a42ea756e95eb82ea61286075eeab2d7))
* deleting models and listing microphones no longer block the app, and settings open safely from menus ([57bfc86](https://github.com/felipolis/pirates-parrot/commit/57bfc86949204f6c80737ed6aefa182d6643bd0c))
* downloading a model right after cancelling another one waits for it instead of failing ([57bfc86](https://github.com/felipolis/pirates-parrot/commit/57bfc86949204f6c80737ed6aefa182d6643bd0c))
* keep the punctuation that ends each sentence ([cceacca](https://github.com/felipolis/pirates-parrot/commit/cceacca17190dd378a542338ec07a7c4bc2185b5))
* paste with the V key on Windows, so layouts without a Latin "v" no longer type the letter ([57bfc86](https://github.com/felipolis/pirates-parrot/commit/57bfc86949204f6c80737ed6aefa182d6643bd0c))
* screen readers announce the bubble's status, not every second of the timer ([57bfc86](https://github.com/felipolis/pirates-parrot/commit/57bfc86949204f6c80737ed6aefa182d6643bd0c))
* show a saved microphone that is not connected instead of a blank field ([57bfc86](https://github.com/felipolis/pirates-parrot/commit/57bfc86949204f6c80737ed6aefa182d6643bd0c))
* the website no longer offers the Mac installer to iPads ([57bfc86](https://github.com/felipolis/pirates-parrot/commit/57bfc86949204f6c80737ed6aefa182d6643bd0c))
* two quick settings changes no longer overwrite each other ([57bfc86](https://github.com/felipolis/pirates-parrot/commit/57bfc86949204f6c80737ed6aefa182d6643bd0c))
* windows only get the permissions they use ([57bfc86](https://github.com/felipolis/pirates-parrot/commit/57bfc86949204f6c80737ed6aefa182d6643bd0c))

## [0.2.0](https://github.com/felipolis/pirates-parrot/compare/v0.1.0...v0.2.0) (2026-11-20)


### Features

* tabbed settings with a first-run guide ([c008d9e](https://github.com/felipolis/pirates-parrot/commit/c008d9ebeb409928b44c295fe9532bfc67d27639))

## 0.1.0 (2026-11-20)

The first release: real-time, on-device dictation for Windows, macOS and Linux.
