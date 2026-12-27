# Changelog

## [0.11.8](https://github.com/cook-md/sync-agent/compare/v0.11.7...v0.11.8) (2026-12-27)


### Bug Fixes

* Linux startup crash, and recipes deleted when a share disconnects ([12ffc5a](https://github.com/cook-md/sync-agent/commit/12ffc5ae919af1e6b55176c31fab3a9137535aa4))
* **linux:** start again on desktops where 0.11.5 to 0.11.7 crashed ([4cb9f25](https://github.com/cook-md/sync-agent/commit/4cb9f25edf8ef6c02a5e5a41cfe5ca442a2de100))
* **sync:** never delete recipes because a share or drive is disconnected ([5aae0b6](https://github.com/cook-md/sync-agent/commit/5aae0b6158b6380beb19eef1da1a4a8c238acfcc))

## [0.11.7](https://github.com/cook-md/sync-agent/compare/v0.11.6...v0.11.7) (2026-12-19)


### Bug Fixes

* **sync:** keep photos of types an older sync client does not list ([#153](https://github.com/cook-md/sync-agent/issues/153)) ([095b390](https://github.com/cook-md/sync-agent/commit/095b390c2b660fabc90883892539c7824d698cfa))

## [0.11.6](https://github.com/cook-md/sync-agent/compare/v0.11.5...v0.11.6) (2026-11-26)


### Bug Fixes

* keep welcome screen open until browser sign-in completes ([6542728](https://github.com/cook-md/sync-agent/commit/65427285083f0bd63fc70d6f2e585fbf53f19588))
* use template tray icon on macOS ([64324c8](https://github.com/cook-md/sync-agent/commit/64324c8bd85835f98b2f1e2716019a404369416e))

## [0.11.5](https://github.com/cook-md/sync-agent/compare/v0.11.4...v0.11.5) (2026-11-20)


### Miscellaneous Chores

* release 0.11.5 (ksni 0.3, rfd 0.18, dependency updates) ([7a0d105](https://github.com/cook-md/sync-agent/commit/7a0d10538d711f94ae2b60ab1da3032118018359))

## [0.11.4](https://github.com/cook-md/sync-agent/compare/v0.11.3...v0.11.4) (2026-11-10)


### Miscellaneous Chores

* **deps:** auto-launch 0.6, tray-icon 0.26, dark-light 3, jsonwebtoken 11 ([#139](https://github.com/cook-md/sync-agent/issues/139)) ([eea9be6](https://github.com/cook-md/sync-agent/commit/eea9be64e5a55d33f00618ba30ac4606c7e7f570))

## [0.11.3](https://github.com/cook-md/sync-agent/compare/v0.11.2...v0.11.3) (2026-10-14)


### Bug Fixes

* **tray:** Subscribe opens /pricing?from=sync_agent with the account email ([73bc9ab](https://github.com/cook-md/sync-agent/commit/73bc9abb60b2a53a334ffda83030fe127f044470))

## [0.11.2](https://github.com/cook-md/sync-agent/compare/v0.11.1...v0.11.2) (2026-10-01)


### Bug Fixes

* say sync needs Cook Basic in the welcome window and README ([18b919c](https://github.com/cook-md/sync-agent/commit/18b919c817d2587f3b19a090fe3e7cd8c9156aea))
* say sync needs Cook Basic in the welcome window and README ([a816bc4](https://github.com/cook-md/sync-agent/commit/a816bc4b8439873d0f0889c173febfeb0674ce52))

## [0.11.1](https://github.com/cook-md/sync-agent/compare/v0.11.0...v0.11.1) (2026-09-12)


### Bug Fixes

* **sync:** never run two sync clients when the recipes folder changes ([949e861](https://github.com/cook-md/sync-agent/commit/949e86106056cae7bf61a7be61b16ad38fabfb6f))
* **sync:** never run two sync clients when the recipes folder changes ([210b70e](https://github.com/cook-md/sync-agent/commit/210b70ee9dc1b411329bfa2958c36786e709ecf2)), closes [#104](https://github.com/cook-md/sync-agent/issues/104)

## [0.11.0](https://github.com/cook-md/sync-agent/compare/v0.10.1...v0.11.0) (2026-08-28)


### Features

* **sync:** add NeedsPlan state for 402 payment-required responses ([88f867a](https://github.com/cook-md/sync-agent/commit/88f867af435f107048b7ed42521719cc12bb2ba2))

## [0.10.1](https://github.com/cook-md/sync-agent/compare/v0.10.0...v0.10.1) (2026-08-13)


### Bug Fixes

* **tray:** show human-readable sync errors instead of debug dumps ([6b324c8](https://github.com/cook-md/sync-agent/commit/6b324c8308637bdde6bcb85437981899872c0cfa))
* **tray:** show human-readable sync errors instead of debug dumps ([62302e9](https://github.com/cook-md/sync-agent/commit/62302e995af01e03f1cc1811a0b461c63f9735f2))

## [0.10.0](https://github.com/cook-md/sync-agent/compare/v0.9.8...v0.10.0) (2026-06-08)


### Features

* **auth:** add device_login terminal flow ([2ec6007](https://github.com/cook-md/sync-agent/commit/2ec60074be048f6dab39e39514a80e558c020754))
* **auth:** add device-code request and token polling ([59a615a](https://github.com/cook-md/sync-agent/commit/59a615a8730829d8ad279490fef7992f7977df8a))
* **auth:** add device-flow protocol types and token-response interpreter ([11ac30f](https://github.com/cook-md/sync-agent/commit/11ac30f9ed00f920a30a3b9c8e02819405f58eb5))
* **auth:** add refresh_due daily-rotation decision helper ([8137831](https://github.com/cook-md/sync-agent/commit/8137831c96e19cf0c0978e099b50d6b368cfc73e))
* **auth:** persist last_refresh timestamp in secure store ([0151265](https://github.com/cook-md/sync-agent/commit/015126579e0b2f70bc90083d6027b297ef6c389b))
* **auth:** rotate JWT at least daily via refresh_due ([9c9a98f](https://github.com/cook-md/sync-agent/commit/9c9a98fae9e37dc8bdc6e9bce41cd863fa7ca9d2))
* **cli:** add --headless flag and device-flow dispatch to login ([#96](https://github.com/cook-md/sync-agent/issues/96)) ([356f62c](https://github.com/cook-md/sync-agent/commit/356f62c3a6493d21a2735250c2255e337a0f12be))
* **cli:** add prefer_device_flow detection for headless login ([d7ad157](https://github.com/cook-md/sync-agent/commit/d7ad157043bd0cbf3f66ebd32b0bfbdedef378f0))
* headless device-code login for servers and Docker ([#96](https://github.com/cook-md/sync-agent/issues/96)) ([372b03c](https://github.com/cook-md/sync-agent/commit/372b03c785f194ff7ec1d827f1bb2e74b5d1e20b))


### Bug Fixes

* **auth:** add per-request timeout to device-flow HTTP calls ([17c74a8](https://github.com/cook-md/sync-agent/commit/17c74a8a82971e1b7c1752190e3822aa7927ee12))
* **auth:** keep session on transient refresh failure; log refresh-timestamp errors ([a213719](https://github.com/cook-md/sync-agent/commit/a21371994038c82245df4c7081f0aa19dc25860e))
* **cli:** let login own dispatch messaging on welcome-screen path ([31b59db](https://github.com/cook-md/sync-agent/commit/31b59db663fa6adc05ac01498120155cecbe71a9))

## [0.9.8](https://github.com/cook-md/sync-agent/compare/v0.9.7...v0.9.8) (2026-05-27)


### Bug Fixes

* keep auth listener alive when browser fails to open ([22f1dd1](https://github.com/cook-md/sync-agent/commit/22f1dd1460859bc4f26b5e8e4fd1570ac25287b7)), closes [#89](https://github.com/cook-md/sync-agent/issues/89)
* keep auth listener alive when browser fails to open ([#89](https://github.com/cook-md/sync-agent/issues/89)) ([f867ee9](https://github.com/cook-md/sync-agent/commit/f867ee95adbc241d89cb6457e998170830f8a66a))
* keep daemon running when welcome screen fails to initialize ([88f971a](https://github.com/cook-md/sync-agent/commit/88f971a874768b95a23b05351e249892b15c72c5))
* keep daemon running when welcome screen fails to initialize ([4536e68](https://github.com/cook-md/sync-agent/commit/4536e6838f138f38f29bd0b3c48a7f71662d489e))
* surface login URL via clipboard + zenity when browser open fails ([1a4b128](https://github.com/cook-md/sync-agent/commit/1a4b128a496df3e32de93c83321779a125a5fa73)), closes [#89](https://github.com/cook-md/sync-agent/issues/89)

## [0.9.7](https://github.com/cook-md/sync-agent/compare/v0.9.6...v0.9.7) (2026-05-27)


### Bug Fixes

* bump cooklang-sync-client to 0.5.0 ([a4ccf0d](https://github.com/cook-md/sync-agent/commit/a4ccf0daa34dc5173a64e55610827524b35eb8ea))
* Linux tray starves tokio I/O reactor, breaking login and updates ([6e80595](https://github.com/cook-md/sync-agent/commit/6e805957ca39d447a1c1b8942fc8196de86ce0a1))
* use runtime_handle.spawn() for Linux tray async tasks ([4b0b0f2](https://github.com/cook-md/sync-agent/commit/4b0b0f2e64b6d5a78434c5ff4da3cd3b988f9885))
* use spawn() instead of block_on() in SetFolder handler ([f1dad84](https://github.com/cook-md/sync-agent/commit/f1dad8495f8ba7132831b3d0814631fced9d3dcd))

## [0.9.6](https://github.com/cook-md/sync-agent/compare/v0.9.5...v0.9.6) (2026-03-12)


### Bug Fixes

* move Linux tray loop to blocking thread to unblock tokio I/O ([9c9c6f8](https://github.com/cook-md/sync-agent/commit/9c9c6f84e78e3f776fafe2240119d3c1a1bd820b))
* move Linux tray loop to blocking thread to unblock tokio I/O ([d1dac4b](https://github.com/cook-md/sync-agent/commit/d1dac4b3eb682531b806507e602ffd142d3c35fc))

## [0.9.5](https://github.com/cook-md/sync-agent/compare/v0.9.4...v0.9.5) (2026-03-12)


### Bug Fixes

* remove PID file before exec() so app restarts after update on Linux ([3297054](https://github.com/cook-md/sync-agent/commit/3297054d63b394d059725d343cbdea40bbf3fe48))

## [0.9.4](https://github.com/cook-md/sync-agent/compare/v0.9.3...v0.9.4) (2026-03-11)


### Bug Fixes

* use DE-specific dark mode detection for Linux tray icon ([d235f75](https://github.com/cook-md/sync-agent/commit/d235f75a819def54d39bf903c196020a14366c17))

## [0.9.3](https://github.com/cook-md/sync-agent/compare/v0.9.2...v0.9.3) (2026-03-11)


### Bug Fixes

* add missing warn macro import for Linux build ([ac81307](https://github.com/cook-md/sync-agent/commit/ac81307b4929a919eff29a3e26429fcfcfe30847))

## [0.9.2](https://github.com/cook-md/sync-agent/compare/v0.9.1...v0.9.2) (2026-03-11)


### Bug Fixes

* resolve Linux login, tray icon, and app icon issues ([46ca5bf](https://github.com/cook-md/sync-agent/commit/46ca5bf38be911bc28161ef514d2ac065899657e))

## [0.9.1](https://github.com/cook-md/sync-agent/compare/v0.9.0...v0.9.1) (2026-03-11)


### Bug Fixes

* resolve AppImage issues with update restart, zenity crashes, and missing icons ([e040c2e](https://github.com/cook-md/sync-agent/commit/e040c2e36c421aa6cb6306bf4a94acdae97dd51d))

## [0.9.0](https://github.com/cook-md/sync-agent/compare/v0.8.3...v0.9.0) (2026-03-10)


### Features

* add AppImage self-relocation from transient locations ([f198f8f](https://github.com/cook-md/sync-agent/commit/f198f8f679b190078d65278f17f7c3f72eefd7f5))
* AppImage self-relocation from transient locations ([f587243](https://github.com/cook-md/sync-agent/commit/f58724388896d676aed966855e6f510933d4fa74))


### Bug Fixes

* clean up relocation-declined marker during reset ([b50a564](https://github.com/cook-md/sync-agent/commit/b50a56494d34930575d4dab066075bedaef88433))
* make AppImage removal best-effort and use generic dialog text ([6c6f7df](https://github.com/cook-md/sync-agent/commit/6c6f7df206017ecd9e54ba34dc9a1ea3fd49f166))

## [0.8.3](https://github.com/cook-md/sync-agent/compare/v0.8.2...v0.8.3) (2026-03-10)


### Bug Fixes

* accept DMG EULA when extracting .app for update archive ([f70401d](https://github.com/cook-md/sync-agent/commit/f70401d46cd9333a8833f07d17daa94c6a51cdd5))

## [0.8.2](https://github.com/cook-md/sync-agent/compare/v0.8.1...v0.8.2) (2026-03-10)


### Bug Fixes

* hdiutil attach failure when extracting .app from DMG ([a36ea0f](https://github.com/cook-md/sync-agent/commit/a36ea0fd2e9b1fee4f61f121ecba2a09f3fa43ea))

## [0.8.1](https://github.com/cook-md/sync-agent/compare/v0.8.0...v0.8.1) (2026-03-10)


### Bug Fixes

* extract .app from DMG for tar.gz archive creation ([dda79d7](https://github.com/cook-md/sync-agent/commit/dda79d76f9088442c73012847a0397dc629d5cff))
* extract .app from DMG for tar.gz archive creation ([5a8eff7](https://github.com/cook-md/sync-agent/commit/5a8eff7b11a116b84e763b409eee8ff7401dd941))

## [0.8.0](https://github.com/cook-md/sync-agent/compare/v0.7.13...v0.8.0) (2026-03-10)


### Features

* seamless self-update with automatic restart ([d212972](https://github.com/cook-md/sync-agent/commit/d212972e4711cabbcb422d90d2ada133cf48a7be))
* seamless self-update with automatic restart on all platforms ([92bb908](https://github.com/cook-md/sync-agent/commit/92bb9082b04f10efa96cfc0b49cae4c1a236b795))


### Bug Fixes

* add CORS headers to login callback HTTP responses ([db0adc1](https://github.com/cook-md/sync-agent/commit/db0adc12763edab9ec8507f91ab2d673bc2dbee0))
* unused log::error import on Linux in keyring_store ([7a4ac6f](https://github.com/cook-md/sync-agent/commit/7a4ac6ff7f84dd0f80c9be5699a2616ce1009084))

## [0.7.13](https://github.com/cook-md/sync-agent/compare/v0.7.12...v0.7.13) (2026-03-10)


### Bug Fixes

* Linux about dialog not opening due to silent zenity failures ([624a226](https://github.com/cook-md/sync-agent/commit/624a226958005b0167551988a66d51d8742434f8))
* remove needless return flagged by newer clippy ([82c85c2](https://github.com/cook-md/sync-agent/commit/82c85c29a834415f39398e74546436e20ac02f8c))
* use file-based session storage on Linux instead of keyring ([7491209](https://github.com/cook-md/sync-agent/commit/74912098c4f1793717e554185286bd6fda880b14))

## [0.7.12](https://github.com/cook-md/sync-agent/compare/v0.7.11...v0.7.12) (2026-03-09)


### Bug Fixes

* Linux tray menu not updating status and auth state ([906f5ce](https://github.com/cook-md/sync-agent/commit/906f5ceb86b47efb83b80c3ab1b444b2238aa967))

## [0.7.11](https://github.com/cook-md/sync-agent/compare/v0.7.10...v0.7.11) (2026-03-09)


### Bug Fixes

* Linux About dialog not showing due to missing GTK context ([947c00e](https://github.com/cook-md/sync-agent/commit/947c00e91a5615a3ca7e976425376a254f0fc532))
* Windows CLI commands produce no output due to missing console ([a97e1b6](https://github.com/cook-md/sync-agent/commit/a97e1b697b2f1e59379017ff0ed8ccf12aa0a5f7))

## [0.7.10](https://github.com/cook-md/sync-agent/compare/v0.7.9...v0.7.10) (2026-03-09)


### Bug Fixes

* Windows icon, auto-start, and update signature verification ([d8f73f3](https://github.com/cook-md/sync-agent/commit/d8f73f382696ab009b52fb46c6fd98eb5503bfc1))

## [0.7.9](https://github.com/cook-md/sync-agent/compare/v0.7.8...v0.7.9) (2026-03-09)


### Bug Fixes

* Linux tray not showing auth state and About dialog not opening ([1b883b1](https://github.com/cook-md/sync-agent/commit/1b883b192ec31f62125e310072bf540992d574e0))
* Linux tray not showing auth state and About dialog not opening ([99bd6f1](https://github.com/cook-md/sync-agent/commit/99bd6f1ce4b28338b0070087cd61cf3c2561da01))
* regenerate icons with proper padding for macOS Dock sizing ([424b77e](https://github.com/cook-md/sync-agent/commit/424b77ed605688abbc3b8dab919d339dd4bc53e9))
* set macOS notification bundle identifier to prevent "use_default" dialog ([72bae1f](https://github.com/cook-md/sync-agent/commit/72bae1f0fdb228b8729035034c5469e528e1d889))
* set macOS notification bundle identifier to prevent use_default dialog ([2972e32](https://github.com/cook-md/sync-agent/commit/2972e32a23f33cfebb994608c97fa4e2f7da2a56))

## [0.7.8](https://github.com/cook-md/sync-agent/compare/v0.7.7...v0.7.8) (2026-03-05)


### Bug Fixes

* use correct release tag format in update manifest ([2f7797e](https://github.com/cook-md/sync-agent/commit/2f7797eaa9db090ab846ecea835a21710c64e3cd))
* use correct release tag format in update manifest ([4fdbc01](https://github.com/cook-md/sync-agent/commit/4fdbc01deea0120bb92010cab584c414ce50f4e1))

## [0.7.7](https://github.com/cook-md/sync-agent/compare/v0.7.6...v0.7.7) (2026-03-04)


### Bug Fixes

* auto-start on Windows and Linux after system restart ([f54f40e](https://github.com/cook-md/sync-agent/commit/f54f40e2c339954de3eda038383246fbaefeae8a))
* auto-start on Windows and Linux after system restart ([a4ae9ea](https://github.com/cook-md/sync-agent/commit/a4ae9eab6bc9562cd46fe49b48732975afa39d09))

## [0.7.6](https://github.com/cook-md/sync-agent/compare/v0.7.5...v0.7.6) (2026-03-03)


### Bug Fixes

* pass listener to sync client so tray status updates correctly ([fbbf056](https://github.com/cook-md/sync-agent/commit/fbbf0563402de09c3a54e2d92aa00e5c5b5cc052))

## [0.7.5](https://github.com/cook-md/sync-agent/compare/v0.7.4...v0.7.5) (2026-03-03)


### Bug Fixes

* restore macOS x64 DMG and fix manifest missing macOS entries ([bfc4c19](https://github.com/cook-md/sync-agent/commit/bfc4c19790acc6ffe0312667184b4960ec6f8224))
* updated sync ([de4f413](https://github.com/cook-md/sync-agent/commit/de4f413ff16c2c8988f9b11d78f8bd7aba7e57e0))

## [0.7.4](https://github.com/cook-md/sync-agent/compare/v0.7.3...v0.7.4) (2026-02-23)


### Bug Fixes

* use correct platform keys in update manifest and surface update errors ([eb0d71b](https://github.com/cook-md/sync-agent/commit/eb0d71be3e480dd0ad3d4e6affa027ae686ccf2b))

## [0.7.3](https://github.com/cook-md/sync-agent/compare/v0.7.2...v0.7.3) (2026-02-22)


### Bug Fixes

* copy cross-compiled binary to target/release for cargo-packager ([2bc947a](https://github.com/cook-md/sync-agent/commit/2bc947a61cd904363da2f1cb58fd8e36664bf4ce))

## [0.7.2](https://github.com/cook-md/sync-agent/compare/v0.7.1...v0.7.2) (2026-02-22)


### Bug Fixes

* update macOS runner from retired macos-13 to macos-15 ([f6cc5d3](https://github.com/cook-md/sync-agent/commit/f6cc5d3385af423d65c109ae4324b280eda15bc9))

## [0.7.1](https://github.com/cook-md/sync-agent/compare/v0.7.0...v0.7.1) (2026-02-06)


### Bug Fixes

* test ([4aa392d](https://github.com/cook-md/sync-agent/commit/4aa392dec7b3e95eb697d03021c6b8c5e36b5365))
* ui ([f2e13fb](https://github.com/cook-md/sync-agent/commit/f2e13fb306164dd53dee21ed96d2f5c9c605eff8))
* welcome screen icon and checkbox styling ([c0b623a](https://github.com/cook-md/sync-agent/commit/c0b623ab8e9289df3e1c4f16ad89264ce0fcad61))
* welcome screen styling ([e62d9ea](https://github.com/cook-md/sync-agent/commit/e62d9ea6e4a19567ddf0e6ceafee3f20f6ba2f18))

## [0.7.0](https://github.com/cook-md/sync-agent/compare/v0.6.40...v0.7.0) (2025-11-21)


### Features

* first commit ([760e865](https://github.com/cook-md/sync-agent/commit/760e8653421f3b392967b19abb6bb1643b9cde83))
* migrate to cargo-packager ([02d3c5b](https://github.com/cook-md/sync-agent/commit/02d3c5ba7485f7b4a376911719af616be9750e4d))
* migrate to cargo-packager ([33315b4](https://github.com/cook-md/sync-agent/commit/33315b46f9eafa252ac6015a54666b1a1bc301bc))
* unify release workflows into single conditional workflow ([bcaa770](https://github.com/cook-md/sync-agent/commit/bcaa77066a2395bdcac6b29f8e0c6c13962783b9))
* welcome screen ([ab305bd](https://github.com/cook-md/sync-agent/commit/ab305bd07fd9df3522e9f69035ebd616e2807b43))
* welcome screen ([dab4de3](https://github.com/cook-md/sync-agent/commit/dab4de3e3c2847398cf7cea1c719b88586a391e4))


### Bug Fixes

* add --target back to cargo packager command ([10388b2](https://github.com/cook-md/sync-agent/commit/10388b237cda5aa857fea7a7c615b179d68d042f))
* add hardened runtime and entitlements for macOS notarization ([5ce1381](https://github.com/cook-md/sync-agent/commit/5ce13819b019fcec0eac7da82217e9fcd257c78a))
* add usr/lib/cook-sync to icon search paths for AppImage ([5dd1286](https://github.com/cook-md/sync-agent/commit/5dd128655e41630bf15fb68bc6c4622e18648406))
* allow cargo-dist to accept modified release.yml ([c1f0fd5](https://github.com/cook-md/sync-agent/commit/c1f0fd58ed359cf8489eb658e27278504172458b))
* app indicator ([f0f77d8](https://github.com/cook-md/sync-agent/commit/f0f77d8e81810405beb702415cc2624f7ec35c5e))
* app install ([c1e8538](https://github.com/cook-md/sync-agent/commit/c1e853880b9b6bb8593af9a432bfd2ff75a21fb8))
* app warning ([10f98a6](https://github.com/cook-md/sync-agent/commit/10f98a690827422e128e8889a144a3278c831b97))
* autostart ([df82715](https://github.com/cook-md/sync-agent/commit/df827151b34931bac9cd2daf317f51b017835cb3))
* cargo-packager cache key for cross-architecture builds ([a4efe98](https://github.com/cook-md/sync-agent/commit/a4efe987b4fa845aa68daeb0e75d770e6a3a7342))
* ci jobs ([1a2ab8c](https://github.com/cook-md/sync-agent/commit/1a2ab8c25de3e2e0a571ad567a6190aaa06dc054))
* ci jobs ([a72074e](https://github.com/cook-md/sync-agent/commit/a72074e5fbdc009eeecc821e862cb99bb6d182b2))
* ci jobs ([6f7c284](https://github.com/cook-md/sync-agent/commit/6f7c2849d86081086376924d7de1ff732e230187))
* ci jobs ([200b4da](https://github.com/cook-md/sync-agent/commit/200b4da3d67ce004c8eee527ec17799d329786ac))
* ci jobs ([2df2d61](https://github.com/cook-md/sync-agent/commit/2df2d61faec525302c362347cc2eea9954071653))
* ci jobs ([0273d59](https://github.com/cook-md/sync-agent/commit/0273d5992372ddc12fb937102decef8dad15e915))
* claude ([8c7bb2c](https://github.com/cook-md/sync-agent/commit/8c7bb2c530e7dbd3d0cff5bef3a6b6355028b2e9))
* cleanup ([886612b](https://github.com/cook-md/sync-agent/commit/886612b664e37a9eebd90f2946a31181c0842a28))
* cleanup ([726cb39](https://github.com/cook-md/sync-agent/commit/726cb397ed505a0e587c607c1a2ddeea7445040b))
* clippy ([02fb8fa](https://github.com/cook-md/sync-agent/commit/02fb8faa802e88922de6ca5e87e06708d1bd4ace))
* clippy ([837d6c1](https://github.com/cook-md/sync-agent/commit/837d6c14d8b5b8f11163c74f5e489ded54940e28))
* complete ksni Linux tray implementation ([d390d89](https://github.com/cook-md/sync-agent/commit/d390d898562180bb1ece49eb8dc89fc9672b6bdc))
* Configure correct binary paths for cross-compilation ([7a1f50d](https://github.com/cook-md/sync-agent/commit/7a1f50dcb7dc0b4cf0ce0c8e4263f5f7ad9e747b))
* Configure correct binary paths for cross-compilation ([6a5171d](https://github.com/cook-md/sync-agent/commit/6a5171d54a718acc95ed7487b8f1f4fce6215953))
* conflict ([34c9c56](https://github.com/cook-md/sync-agent/commit/34c9c5693a34320a45829fc048252773e1635017))
* correct binary path for cross-compilation targets ([cf35086](https://github.com/cook-md/sync-agent/commit/cf3508683573183730ccaf2b2904be17c388bd5a))
* correct binary path for cross-compilation targets ([195fb49](https://github.com/cook-md/sync-agent/commit/195fb49f91a2fbc899e55b04c1c5dd7278a045a2))
* correct icon configuration in Packager.toml ([38081b7](https://github.com/cook-md/sync-agent/commit/38081b7fc395ca878a5949b1b007274a529ab4c6))
* dashboard ([6152bcf](https://github.com/cook-md/sync-agent/commit/6152bcf31662ebac26de8c08d3fbaa7b38392e18))
* dashboard ([f0930b7](https://github.com/cook-md/sync-agent/commit/f0930b75dabb065b01f6113aa9588bff9e477b22))
* fmt ([bb67290](https://github.com/cook-md/sync-agent/commit/bb672906d2e76655dcda6c5ca363f00eeb5228af))
* fmt ([5fadd5c](https://github.com/cook-md/sync-agent/commit/5fadd5cf25e87c5ca6b9c61d4ba709681053d9bb))
* format ([ce6b5c9](https://github.com/cook-md/sync-agent/commit/ce6b5c9914fcda8c462539efcb3154e7f815c789))
* format ([d65e1b1](https://github.com/cook-md/sync-agent/commit/d65e1b17c29a34aab9a90b2aff7889ee2fa1abbc))
* format ([50fe9fa](https://github.com/cook-md/sync-agent/commit/50fe9fa71be801653579d02b8ddf8a76ab3262f3))
* format ([c81a742](https://github.com/cook-md/sync-agent/commit/c81a7429ee35918e9e20863f9b0af55cbd4d6506))
* icons ([0f18181](https://github.com/cook-md/sync-agent/commit/0f18181b93cf37c1aba05fcb25732c04851dfe06))
* improve macOS release build process ([f28723a](https://github.com/cook-md/sync-agent/commit/f28723a69d84c211cd3b3bab6dc37f0ecb4bd804))
* license ([b59679b](https://github.com/cook-md/sync-agent/commit/b59679baa9f9cb283f2ecb0fdf79f52919a767cf))
* migrate Linux tray from tray-icon to ksni ([78f5773](https://github.com/cook-md/sync-agent/commit/78f577303462d5c1357d50badf8843e6df8e5032))
* next ([c87720a](https://github.com/cook-md/sync-agent/commit/c87720a6ab8e790d389985a43c30dd43546de539))
* next ([0cc3f8e](https://github.com/cook-md/sync-agent/commit/0cc3f8ea13b9fea88ff56bfd2fe649dd62712373))
* next ([c9c964f](https://github.com/cook-md/sync-agent/commit/c9c964f2302ecdfa31dde3064341c9178c325b1d))
* notar ([44ab35b](https://github.com/cook-md/sync-agent/commit/44ab35b0638e09076378513b8b86ef1d94d8839f))
* notar ([d719a89](https://github.com/cook-md/sync-agent/commit/d719a89a813efd13b79076b081aac9a332bf0887))
* notar ([17a0f6d](https://github.com/cook-md/sync-agent/commit/17a0f6df2b31c051c91771212e837e9d86a1a69c))
* notar ([4b670b9](https://github.com/cook-md/sync-agent/commit/4b670b9b25d61b7f96a5a8b9d45cf6b7a944d930))
* notar ([deb82b8](https://github.com/cook-md/sync-agent/commit/deb82b814e0569b168a3149f4a56dd2f1bab28f4))
* notar ([8002a74](https://github.com/cook-md/sync-agent/commit/8002a7463dc4745bd4130456828d2ee490238685))
* notar ([8b491a7](https://github.com/cook-md/sync-agent/commit/8b491a72841932244ed589203d739a44ff02f0eb))
* notar ([749a4d5](https://github.com/cook-md/sync-agent/commit/749a4d5adb2567dd2c4539866aff7950bceac0dc))
* Phase 1 - Critical release pipeline fixes ([af9c114](https://github.com/cook-md/sync-agent/commit/af9c114893022d3f42895e00a0f4c19ef7d39e82))
* publisher config ([0e0a742](https://github.com/cook-md/sync-agent/commit/0e0a7428ab269f92ad0f4c6223aaa19028354a75))
* release ([010f7a7](https://github.com/cook-md/sync-agent/commit/010f7a780e9717c34e2c3bf6283d19d51060e956))
* release ([66bc22b](https://github.com/cook-md/sync-agent/commit/66bc22bc469b93596b1f15369e791e4db29aae46))
* release ([741c019](https://github.com/cook-md/sync-agent/commit/741c0193a53a59fa9552e56ded9a64c71f84555b))
* release ([8ddb547](https://github.com/cook-md/sync-agent/commit/8ddb547ac1a130b7696a92afba06f464eb2e5f9d))
* release ([7a0edcd](https://github.com/cook-md/sync-agent/commit/7a0edcdc893ef6bbdb5e92e394b79d85a444117a))
* release ([2ad5e03](https://github.com/cook-md/sync-agent/commit/2ad5e039dec752b2682589c12bedb2bb0fd03760))
* release ([02f3786](https://github.com/cook-md/sync-agent/commit/02f37867d232d98430e44f4773ff24c030a109bf))
* release ([aafb760](https://github.com/cook-md/sync-agent/commit/aafb76034cc0e9a81dad7708d9357a991b21b1d3))
* release ([5d9fe98](https://github.com/cook-md/sync-agent/commit/5d9fe9879c71439a51a18b50291f3121fa20d336))
* release ([9070bc1](https://github.com/cook-md/sync-agent/commit/9070bc1c37e9e42c1535c2e27074b581afc09383))
* release ([b6c218a](https://github.com/cook-md/sync-agent/commit/b6c218a805ea9a970d2ec0be6e35017f3a232ad0))
* remove broken cargo-dist apt dependencies, rely on manual installation ([4637a61](https://github.com/cook-md/sync-agent/commit/4637a61fe6609106af05aabf50caafd2844be607))
* remove conflicting libappindicator3-dev from CI workflow and docs ([a013293](https://github.com/cook-md/sync-agent/commit/a013293cc550b0c15b8e7b1e59667973262f7b4a))
* remove conflicting libappindicator3-dev package ([66b553d](https://github.com/cook-md/sync-agent/commit/66b553da4204ad9f69786a393c987d18441fd4a8))
* remove leftover handle references and fix session.email type ([cea84ed](https://github.com/cook-md/sync-agent/commit/cea84ed96f9d78b8aecd7953b9fdd1191695acdf))
* remove unnecessary clone() calls on Copy type SyncStatus ([1510d63](https://github.com/cook-md/sync-agent/commit/1510d6328d8cdef221a6cc0cacf7765096d97162))
* resolve additional release workflow issues ([bd57817](https://github.com/cook-md/sync-agent/commit/bd57817d86df6fbbcb3b93f6e4cde3700a16718c))
* resolve Linux compilation errors in ksni tray implementation ([038766e](https://github.com/cook-md/sync-agent/commit/038766e19310ff29084b44216a206316e419de01))
* resolve release workflow failures for all platforms ([e315e7e](https://github.com/cook-md/sync-agent/commit/e315e7e632470052c2ae1de329df0a8874cb725c))
* restore required version field in Packager.toml ([6c016b8](https://github.com/cook-md/sync-agent/commit/6c016b85908d3e6e3967823b8543526b1aace2d6))
* simplify macOS packaging and improve cache reuse ([6d15882](https://github.com/cook-md/sync-agent/commit/6d1588230d71c2e0a84a6e257f9ef2b7b08312c5))
* status update immedeate ([856ab77](https://github.com/cook-md/sync-agent/commit/856ab779c04c91ed0d005ba7c4ee9d80643ab83e))
* status update immedeate ([be46bfe](https://github.com/cook-md/sync-agent/commit/be46bfe692e971b1e47b6c3bc1b0000d17327465))
* sync dep ([16b9184](https://github.com/cook-md/sync-agent/commit/16b9184ac94349c08903d4ed6d3b90119d93ec06))
* tray icon ([b5d9abb](https://github.com/cook-md/sync-agent/commit/b5d9abb81311a3f100824141f06aabd39dd91df2))
* update artifact paths to match cargo-packager output location ([3b7ca1c](https://github.com/cook-md/sync-agent/commit/3b7ca1cef4fd2619fa26f335bbbf2c9eb00fe9f8))


### Performance Improvements

* implement aggressive caching for faster builds ([1fc98ec](https://github.com/cook-md/sync-agent/commit/1fc98ecf426c01e4d3310c7deb513998eee3af26))

## [0.6.40](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.39...cook-sync-v0.6.40) (2025-11-20)


### Bug Fixes

* fmt ([bb67290](https://github.com/cook-md/sync-agent/commit/bb672906d2e76655dcda6c5ca363f00eeb5228af))
* status update immedeate ([856ab77](https://github.com/cook-md/sync-agent/commit/856ab779c04c91ed0d005ba7c4ee9d80643ab83e))
* status update immedeate ([be46bfe](https://github.com/cook-md/sync-agent/commit/be46bfe692e971b1e47b6c3bc1b0000d17327465))

## [0.6.39](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.38...cook-sync-v0.6.39) (2025-11-14)


### Bug Fixes

* sync dep ([16b9184](https://github.com/cook-md/sync-agent/commit/16b9184ac94349c08903d4ed6d3b90119d93ec06))

## [0.6.38](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.37...cook-sync-v0.6.38) (2025-11-14)


### Bug Fixes

* autostart ([df82715](https://github.com/cook-md/sync-agent/commit/df827151b34931bac9cd2daf317f51b017835cb3))
* icons ([0f18181](https://github.com/cook-md/sync-agent/commit/0f18181b93cf37c1aba05fcb25732c04851dfe06))

## [0.6.37](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.36...cook-sync-v0.6.37) (2025-11-13)


### Bug Fixes

* clippy ([02fb8fa](https://github.com/cook-md/sync-agent/commit/02fb8faa802e88922de6ca5e87e06708d1bd4ace))
* complete ksni Linux tray implementation ([d390d89](https://github.com/cook-md/sync-agent/commit/d390d898562180bb1ece49eb8dc89fc9672b6bdc))
* format ([ce6b5c9](https://github.com/cook-md/sync-agent/commit/ce6b5c9914fcda8c462539efcb3154e7f815c789))
* format ([d65e1b1](https://github.com/cook-md/sync-agent/commit/d65e1b17c29a34aab9a90b2aff7889ee2fa1abbc))
* format ([50fe9fa](https://github.com/cook-md/sync-agent/commit/50fe9fa71be801653579d02b8ddf8a76ab3262f3))
* format ([c81a742](https://github.com/cook-md/sync-agent/commit/c81a7429ee35918e9e20863f9b0af55cbd4d6506))
* remove leftover handle references and fix session.email type ([cea84ed](https://github.com/cook-md/sync-agent/commit/cea84ed96f9d78b8aecd7953b9fdd1191695acdf))
* remove unnecessary clone() calls on Copy type SyncStatus ([1510d63](https://github.com/cook-md/sync-agent/commit/1510d6328d8cdef221a6cc0cacf7765096d97162))
* resolve Linux compilation errors in ksni tray implementation ([038766e](https://github.com/cook-md/sync-agent/commit/038766e19310ff29084b44216a206316e419de01))

## [0.6.36](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.35...cook-sync-v0.6.36) (2025-11-13)


### Bug Fixes

* migrate Linux tray from tray-icon to ksni ([78f5773](https://github.com/cook-md/sync-agent/commit/78f577303462d5c1357d50badf8843e6df8e5032))

## [0.6.35](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.34...cook-sync-v0.6.35) (2025-11-13)


### Bug Fixes

* add usr/lib/cook-sync to icon search paths for AppImage ([5dd1286](https://github.com/cook-md/sync-agent/commit/5dd128655e41630bf15fb68bc6c4622e18648406))

## [0.6.34](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.33...cook-sync-v0.6.34) (2025-11-12)


### Bug Fixes

* remove conflicting libappindicator3-dev from CI workflow and docs ([a013293](https://github.com/cook-md/sync-agent/commit/a013293cc550b0c15b8e7b1e59667973262f7b4a))

## [0.6.33](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.32...cook-sync-v0.6.33) (2025-11-12)


### Bug Fixes

* app warning ([10f98a6](https://github.com/cook-md/sync-agent/commit/10f98a690827422e128e8889a144a3278c831b97))

## [0.6.32](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.31...cook-sync-v0.6.32) (2025-11-12)


### Bug Fixes

* remove conflicting libappindicator3-dev package ([66b553d](https://github.com/cook-md/sync-agent/commit/66b553da4204ad9f69786a393c987d18441fd4a8))

## [0.6.31](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.30...cook-sync-v0.6.31) (2025-11-12)


### Bug Fixes

* app indicator ([f0f77d8](https://github.com/cook-md/sync-agent/commit/f0f77d8e81810405beb702415cc2624f7ec35c5e))
* cargo-packager cache key for cross-architecture builds ([a4efe98](https://github.com/cook-md/sync-agent/commit/a4efe987b4fa845aa68daeb0e75d770e6a3a7342))

## [0.6.30](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.29...cook-sync-v0.6.30) (2025-11-12)


### Bug Fixes

* app install ([c1e8538](https://github.com/cook-md/sync-agent/commit/c1e853880b9b6bb8593af9a432bfd2ff75a21fb8))

## [0.6.29](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.28...cook-sync-v0.6.29) (2025-11-12)


### Bug Fixes

* next ([c87720a](https://github.com/cook-md/sync-agent/commit/c87720a6ab8e790d389985a43c30dd43546de539))

## [0.6.28](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.27...cook-sync-v0.6.28) (2025-11-12)


### Bug Fixes

* next ([0cc3f8e](https://github.com/cook-md/sync-agent/commit/0cc3f8ea13b9fea88ff56bfd2fe649dd62712373))

## [0.6.27](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.26...cook-sync-v0.6.27) (2025-11-11)


### Bug Fixes

* next ([c9c964f](https://github.com/cook-md/sync-agent/commit/c9c964f2302ecdfa31dde3064341c9178c325b1d))

## [0.6.26](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.25...cook-sync-v0.6.26) (2025-11-11)


### Bug Fixes

* cleanup ([886612b](https://github.com/cook-md/sync-agent/commit/886612b664e37a9eebd90f2946a31181c0842a28))

## [0.6.25](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.24...cook-sync-v0.6.25) (2025-11-11)


### Bug Fixes

* cleanup ([726cb39](https://github.com/cook-md/sync-agent/commit/726cb397ed505a0e587c607c1a2ddeea7445040b))

## [0.6.24](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.23...cook-sync-v0.6.24) (2025-11-11)


### Bug Fixes

* add --target back to cargo packager command ([10388b2](https://github.com/cook-md/sync-agent/commit/10388b237cda5aa857fea7a7c615b179d68d042f))

## [0.6.23](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.22...cook-sync-v0.6.23) (2025-11-11)


### Bug Fixes

* simplify macOS packaging and improve cache reuse ([6d15882](https://github.com/cook-md/sync-agent/commit/6d1588230d71c2e0a84a6e257f9ef2b7b08312c5))

## [0.6.22](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.21...cook-sync-v0.6.22) (2025-11-11)


### Bug Fixes

* Configure correct binary paths for cross-compilation ([7a1f50d](https://github.com/cook-md/sync-agent/commit/7a1f50dcb7dc0b4cf0ce0c8e4263f5f7ad9e747b))
* Configure correct binary paths for cross-compilation ([6a5171d](https://github.com/cook-md/sync-agent/commit/6a5171d54a718acc95ed7487b8f1f4fce6215953))

## [0.6.21](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.20...cook-sync-v0.6.21) (2025-11-11)


### Bug Fixes

* Phase 1 - Critical release pipeline fixes ([af9c114](https://github.com/cook-md/sync-agent/commit/af9c114893022d3f42895e00a0f4c19ef7d39e82))

## [0.6.20](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.19...cook-sync-v0.6.20) (2025-11-08)


### Bug Fixes

* publisher config ([0e0a742](https://github.com/cook-md/sync-agent/commit/0e0a7428ab269f92ad0f4c6223aaa19028354a75))

## [0.6.19](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.18...cook-sync-v0.6.19) (2025-11-08)


### Bug Fixes

* correct binary path for cross-compilation targets ([cf35086](https://github.com/cook-md/sync-agent/commit/cf3508683573183730ccaf2b2904be17c388bd5a))
* correct binary path for cross-compilation targets ([195fb49](https://github.com/cook-md/sync-agent/commit/195fb49f91a2fbc899e55b04c1c5dd7278a045a2))

## [0.6.18](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.17...cook-sync-v0.6.18) (2025-11-08)


### Bug Fixes

* improve macOS release build process ([f28723a](https://github.com/cook-md/sync-agent/commit/f28723a69d84c211cd3b3bab6dc37f0ecb4bd804))

## [0.6.17](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.16...cook-sync-v0.6.17) (2025-11-08)


### Bug Fixes

* notar ([44ab35b](https://github.com/cook-md/sync-agent/commit/44ab35b0638e09076378513b8b86ef1d94d8839f))

## [0.6.16](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.15...cook-sync-v0.6.16) (2025-11-08)


### Bug Fixes

* notar ([d719a89](https://github.com/cook-md/sync-agent/commit/d719a89a813efd13b79076b081aac9a332bf0887))

## [0.6.15](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.14...cook-sync-v0.6.15) (2025-11-07)


### Bug Fixes

* dashboard ([6152bcf](https://github.com/cook-md/sync-agent/commit/6152bcf31662ebac26de8c08d3fbaa7b38392e18))

## [0.6.14](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.13...cook-sync-v0.6.14) (2025-11-07)


### Bug Fixes

* dashboard ([f0930b7](https://github.com/cook-md/sync-agent/commit/f0930b75dabb065b01f6113aa9588bff9e477b22))

## [0.6.13](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.12...cook-sync-v0.6.13) (2025-11-07)


### Bug Fixes

* notar ([17a0f6d](https://github.com/cook-md/sync-agent/commit/17a0f6df2b31c051c91771212e837e9d86a1a69c))
* notar ([4b670b9](https://github.com/cook-md/sync-agent/commit/4b670b9b25d61b7f96a5a8b9d45cf6b7a944d930))

## [0.6.12](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.11...cook-sync-v0.6.12) (2025-11-07)


### Bug Fixes

* notar ([deb82b8](https://github.com/cook-md/sync-agent/commit/deb82b814e0569b168a3149f4a56dd2f1bab28f4))

## [0.6.11](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.10...cook-sync-v0.6.11) (2025-11-07)


### Bug Fixes

* notar ([8002a74](https://github.com/cook-md/sync-agent/commit/8002a7463dc4745bd4130456828d2ee490238685))

## [0.6.10](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.9...cook-sync-v0.6.10) (2025-11-07)


### Bug Fixes

* notar ([8b491a7](https://github.com/cook-md/sync-agent/commit/8b491a72841932244ed589203d739a44ff02f0eb))

## [0.6.9](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.8...cook-sync-v0.6.9) (2025-11-07)


### Bug Fixes

* notar ([749a4d5](https://github.com/cook-md/sync-agent/commit/749a4d5adb2567dd2c4539866aff7950bceac0dc))

## [0.6.8](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.7...cook-sync-v0.6.8) (2025-11-07)


### Bug Fixes

* add hardened runtime and entitlements for macOS notarization ([5ce1381](https://github.com/cook-md/sync-agent/commit/5ce13819b019fcec0eac7da82217e9fcd257c78a))
* fmt ([5fadd5c](https://github.com/cook-md/sync-agent/commit/5fadd5cf25e87c5ca6b9c61d4ba709681053d9bb))

## [0.6.7](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.6...cook-sync-v0.6.7) (2025-11-07)


### Bug Fixes

* tray icon ([b5d9abb](https://github.com/cook-md/sync-agent/commit/b5d9abb81311a3f100824141f06aabd39dd91df2))


### Performance Improvements

* implement aggressive caching for faster builds ([1fc98ec](https://github.com/cook-md/sync-agent/commit/1fc98ecf426c01e4d3310c7deb513998eee3af26))

## [0.6.6](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.5...cook-sync-v0.6.6) (2025-10-20)


### Bug Fixes

* update artifact paths to match cargo-packager output location ([3b7ca1c](https://github.com/cook-md/sync-agent/commit/3b7ca1cef4fd2619fa26f335bbbf2c9eb00fe9f8))

## [0.6.5](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.4...cook-sync-v0.6.5) (2025-10-20)


### Bug Fixes

* correct icon configuration in Packager.toml ([38081b7](https://github.com/cook-md/sync-agent/commit/38081b7fc395ca878a5949b1b007274a529ab4c6))

## [0.6.4](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.3...cook-sync-v0.6.4) (2025-10-20)


### Bug Fixes

* restore required version field in Packager.toml ([6c016b8](https://github.com/cook-md/sync-agent/commit/6c016b85908d3e6e3967823b8543526b1aace2d6))

## [0.6.3](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.2...cook-sync-v0.6.3) (2025-10-20)


### Bug Fixes

* resolve additional release workflow issues ([bd57817](https://github.com/cook-md/sync-agent/commit/bd57817d86df6fbbcb3b93f6e4cde3700a16718c))

## [0.6.2](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.1...cook-sync-v0.6.2) (2025-10-20)


### Bug Fixes

* resolve release workflow failures for all platforms ([e315e7e](https://github.com/cook-md/sync-agent/commit/e315e7e632470052c2ae1de329df0a8874cb725c))

## [0.6.1](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.6.0...cook-sync-v0.6.1) (2025-10-19)


### Bug Fixes

* license ([b59679b](https://github.com/cook-md/sync-agent/commit/b59679baa9f9cb283f2ecb0fdf79f52919a767cf))

## [0.6.0](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.5.0...cook-sync-v0.6.0) (2025-10-18)


### Features

* unify release workflows into single conditional workflow ([bcaa770](https://github.com/cook-md/sync-agent/commit/bcaa77066a2395bdcac6b29f8e0c6c13962783b9))

## [0.5.0](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.4.2...cook-sync-v0.5.0) (2025-10-17)


### Features

* migrate to cargo-packager ([02d3c5b](https://github.com/cook-md/sync-agent/commit/02d3c5ba7485f7b4a376911719af616be9750e4d))
* migrate to cargo-packager ([33315b4](https://github.com/cook-md/sync-agent/commit/33315b46f9eafa252ac6015a54666b1a1bc301bc))


### Bug Fixes

* claude ([8c7bb2c](https://github.com/cook-md/sync-agent/commit/8c7bb2c530e7dbd3d0cff5bef3a6b6355028b2e9))
* clippy ([837d6c1](https://github.com/cook-md/sync-agent/commit/837d6c14d8b5b8f11163c74f5e489ded54940e28))
* conflict ([34c9c56](https://github.com/cook-md/sync-agent/commit/34c9c5693a34320a45829fc048252773e1635017))

## [0.4.2](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.4.1...cook-sync-v0.4.2) (2025-10-17)


### Bug Fixes

* allow cargo-dist to accept modified release.yml ([c1f0fd5](https://github.com/cook-md/sync-agent/commit/c1f0fd58ed359cf8489eb658e27278504172458b))
* release ([010f7a7](https://github.com/cook-md/sync-agent/commit/010f7a780e9717c34e2c3bf6283d19d51060e956))
* release ([66bc22b](https://github.com/cook-md/sync-agent/commit/66bc22bc469b93596b1f15369e791e4db29aae46))
* remove broken cargo-dist apt dependencies, rely on manual installation ([4637a61](https://github.com/cook-md/sync-agent/commit/4637a61fe6609106af05aabf50caafd2844be607))

## [0.4.1](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.4.0...cook-sync-v0.4.1) (2025-10-16)


### Bug Fixes

* release ([741c019](https://github.com/cook-md/sync-agent/commit/741c0193a53a59fa9552e56ded9a64c71f84555b))
* release ([8ddb547](https://github.com/cook-md/sync-agent/commit/8ddb547ac1a130b7696a92afba06f464eb2e5f9d))
* release ([7a0edcd](https://github.com/cook-md/sync-agent/commit/7a0edcdc893ef6bbdb5e92e394b79d85a444117a))
* release ([2ad5e03](https://github.com/cook-md/sync-agent/commit/2ad5e039dec752b2682589c12bedb2bb0fd03760))
* release ([02f3786](https://github.com/cook-md/sync-agent/commit/02f37867d232d98430e44f4773ff24c030a109bf))
* release ([aafb760](https://github.com/cook-md/sync-agent/commit/aafb76034cc0e9a81dad7708d9357a991b21b1d3))
* release ([5d9fe98](https://github.com/cook-md/sync-agent/commit/5d9fe9879c71439a51a18b50291f3121fa20d336))
* release ([9070bc1](https://github.com/cook-md/sync-agent/commit/9070bc1c37e9e42c1535c2e27074b581afc09383))
* release ([b6c218a](https://github.com/cook-md/sync-agent/commit/b6c218a805ea9a970d2ec0be6e35017f3a232ad0))

## [0.4.0](https://github.com/cook-md/sync-agent/compare/cook-sync-v0.3.8...cook-sync-v0.4.0) (2025-10-10)


### Features

* first commit ([760e865](https://github.com/cook-md/sync-agent/commit/760e8653421f3b392967b19abb6bb1643b9cde83))


### Bug Fixes

* ci jobs ([1a2ab8c](https://github.com/cook-md/sync-agent/commit/1a2ab8c25de3e2e0a571ad567a6190aaa06dc054))
* ci jobs ([a72074e](https://github.com/cook-md/sync-agent/commit/a72074e5fbdc009eeecc821e862cb99bb6d182b2))
* ci jobs ([6f7c284](https://github.com/cook-md/sync-agent/commit/6f7c2849d86081086376924d7de1ff732e230187))
* ci jobs ([200b4da](https://github.com/cook-md/sync-agent/commit/200b4da3d67ce004c8eee527ec17799d329786ac))
* ci jobs ([2df2d61](https://github.com/cook-md/sync-agent/commit/2df2d61faec525302c362347cc2eea9954071653))
* ci jobs ([0273d59](https://github.com/cook-md/sync-agent/commit/0273d5992372ddc12fb937102decef8dad15e915))

## [0.3.8](https://github.com/cooklang/thereciper/compare/cook-sync-v0.3.7...cook-sync-v0.3.8) (2025-10-05)


### Bug Fixes

* fmt ([1f0941c](https://github.com/cooklang/thereciper/commit/1f0941ce2e3fce89b8ed4e3d71e5faf5ffbe52ba))
* icons ([ec5f817](https://github.com/cooklang/thereciper/commit/ec5f817a5c37f52422a52d2e8066ea8de537191e))

## [0.3.7](https://github.com/cooklang/thereciper/compare/cook-sync-v0.3.6...cook-sync-v0.3.7) (2025-10-03)


### Bug Fixes

* build ([0290aa6](https://github.com/cooklang/thereciper/commit/0290aa6f9479a055e97998593b96b7c2e1a54dcc))
* build ([f267801](https://github.com/cooklang/thereciper/commit/f267801f415c6c718941a63ec439742147e0cd5d))

## [0.3.6](https://github.com/cooklang/thereciper/compare/cook-sync-v0.3.5...cook-sync-v0.3.6) (2025-10-03)


### Bug Fixes

* packaging ([4f3e7f9](https://github.com/cooklang/thereciper/commit/4f3e7f9e6edca3211d95e52fb2a0c08ea6e7a081))

## [0.3.5](https://github.com/cooklang/thereciper/compare/cook-sync-v0.3.4...cook-sync-v0.3.5) (2025-10-03)


### Bug Fixes

* clippy ([4f432cf](https://github.com/cooklang/thereciper/commit/4f432cfe7ce7131bfe0add66a69d6a1248187f40))
* ubuntu icons ([b75eb6e](https://github.com/cooklang/thereciper/commit/b75eb6e30deb8bce0409d0da8951cb4605972497))
* ubuntu tests ([eb749f9](https://github.com/cooklang/thereciper/commit/eb749f90a584e889191a95c9e7d10060fd50829c))
* win ([dbf6f9a](https://github.com/cooklang/thereciper/commit/dbf6f9aa2e0a45dedbe49e9efb19d81494e01024))

## [0.3.4](https://github.com/cooklang/thereciper/compare/cook-sync-v0.3.3...cook-sync-v0.3.4) (2025-10-03)


### Bug Fixes

* build ([0b60b8f](https://github.com/cooklang/thereciper/commit/0b60b8fbcbfab864d24e33bec6083dfdc9bc3c49))
* build ([b475c4c](https://github.com/cooklang/thereciper/commit/b475c4c7c5cf53cf290b64e7a02df90c9c1b5977))
* win fix ([bebedbf](https://github.com/cooklang/thereciper/commit/bebedbf309cdd8c46117b05d31bdc992b2d13daa))

## [0.3.3](https://github.com/cooklang/thereciper/compare/cook-sync-v0.3.2...cook-sync-v0.3.3) (2025-10-02)


### Bug Fixes

* clippy ([a632a74](https://github.com/cooklang/thereciper/commit/a632a7452e30e81e29f06f27cbc7ce39148b1178))
* linux ([eaa64cb](https://github.com/cooklang/thereciper/commit/eaa64cb041afeb5c08eb320534d27eb5ed0e1197))
* notification ([1dd5686](https://github.com/cooklang/thereciper/commit/1dd5686192d82b522f08feea0cc32e903f01471e))

## [0.3.2](https://github.com/cooklang/thereciper/compare/cook-sync-v0.3.1...cook-sync-v0.3.2) (2025-10-02)


### Bug Fixes

* autostart ([fa73603](https://github.com/cooklang/thereciper/commit/fa736030c626c0d284585441546bff9b1eb24076))
* autostart ([12255f6](https://github.com/cooklang/thereciper/commit/12255f681107325ea45abb5abe28799241b6debc))
* ci ([c438a99](https://github.com/cooklang/thereciper/commit/c438a99543cce7674b382b705d5f7a87719fa499))
* deps ([18fcbbf](https://github.com/cooklang/thereciper/commit/18fcbbfb925f46eae4630713a473a7c418701d90))
* fmt ([8ccd73b](https://github.com/cooklang/thereciper/commit/8ccd73b94a606409b11e127499d27ca8b5ab1312))
* remove signature ([130b615](https://github.com/cooklang/thereciper/commit/130b6155d3554646cf7aec1c87ae61d044db2730))
* rust cache ([3f95af2](https://github.com/cooklang/thereciper/commit/3f95af25cd0393608da50e46036274a120ecd767))
* upload ([135f4a9](https://github.com/cooklang/thereciper/commit/135f4a9ea7b7e4e54415d28642de2cea2231dc57))

## [0.3.1](https://github.com/cooklang/thereciper/compare/cook-sync-v0.3.0...cook-sync-v0.3.1) (2025-10-01)


### Bug Fixes

* improve Rust build cache efficiency ([20bf73e](https://github.com/cooklang/thereciper/commit/20bf73ec9cb346cb8fe06583fdc8e2aefc0fc4a4))

## [0.3.0](https://github.com/cooklang/thereciper/compare/cook-sync-v0.2.0...cook-sync-v0.3.0) (2025-10-01)


### Features

* increase log file size and retention for better debugging ([ee1ee7a](https://github.com/cooklang/thereciper/commit/ee1ee7a54008eb4c28e5bb8ec2f29f1f2ad512f1))


### Bug Fixes

* better name ([214f51e](https://github.com/cooklang/thereciper/commit/214f51ec430c36a3f2d28559b760ac1f84ec1d8f))
* reorganize release-please for monorepo structure ([0592ecf](https://github.com/cooklang/thereciper/commit/0592ecf3ec368b072b3dc4bdd103f933f3af7b79))
* update CLI description for consistency ([c99f8a3](https://github.com/cooklang/thereciper/commit/c99f8a3980ec38cec4c3d142f3780077f0847bc8))

## [0.2.0](https://github.com/cooklang/thereciper/compare/cook-sync-v0.1.4...cook-sync-v0.2.0) (2025-10-01)


### Features

* auth login ([dd3bbe3](https://github.com/cooklang/thereciper/commit/dd3bbe3975228c3ae4ee244d4e19a6e5a23bd3ed))
* self update ([ebe7507](https://github.com/cooklang/thereciper/commit/ebe75070b6b02ff9d5d3dfaba03041c844bbddcd))
* sync working ([d8a5d75](https://github.com/cooklang/thereciper/commit/d8a5d75bfe904d1ea4a25ab5c807aa4de955a1cd))
* sync-agent ([88c3804](https://github.com/cooklang/thereciper/commit/88c3804a6200fd593c099e19c7d4259999293c3a))


### Bug Fixes

* add real dev key ([15d965b](https://github.com/cooklang/thereciper/commit/15d965beab3127337577fbc8d3765769b062fa2a))
* add real dev key ([468e393](https://github.com/cooklang/thereciper/commit/468e39365b2604a87aa7bf1953af481ff53ea19f))
* add secrets ([db02af8](https://github.com/cooklang/thereciper/commit/db02af84a5a2ef389107896b2c9dfd18b88f9482))
* clippy ([69195c8](https://github.com/cooklang/thereciper/commit/69195c85031ed18e2110b0a7582053167e41ce01))
* clippy ([af44896](https://github.com/cooklang/thereciper/commit/af448966b3ae9af4eaf05957ea6ef7895c40f8fb))
* conflict ([44d0486](https://github.com/cooklang/thereciper/commit/44d048617339c50815c36fe3911d411cd7bea44c))
* dark mode switch ([f960df6](https://github.com/cooklang/thereciper/commit/f960df6153ca17c106541c9ef320ab4767e7ae71))
* darkmode poller ([1479ce6](https://github.com/cooklang/thereciper/commit/1479ce671768f687ce2b3aa51f8c1a5447a45002))
* darkmode poller ([520cbaf](https://github.com/cooklang/thereciper/commit/520cbafbb50b804bfa0b82042c227038f35cb8ea))
* don't use settings for api ([99754ad](https://github.com/cooklang/thereciper/commit/99754ad736afca45f42be08561fe1d382dc9dbce))
* fmt ([8df4a59](https://github.com/cooklang/thereciper/commit/8df4a59225a05ca24a90e8dc3b5e4692dcad8809))
* icons ([e46a372](https://github.com/cooklang/thereciper/commit/e46a372cd6b01dc6a0349e78d1ba41b1c9f34bf1))
* icons ([5a94f19](https://github.com/cooklang/thereciper/commit/5a94f194dc1d9dc5b1ca94f0b5958d2a1dafeeb0))
* icons ([d9c3552](https://github.com/cooklang/thereciper/commit/d9c35525abcab1325c299c271b1c68e453861c77))
* logging ([a50fa7b](https://github.com/cooklang/thereciper/commit/a50fa7ba43aaa8e41c9a045458dcf784dea97980))
* no tokio runtime crash ([b2027fc](https://github.com/cooklang/thereciper/commit/b2027fc6ba57f0cf681162d9380dcd28a962fa09))
* no tokio runtime crash ([f8b596f](https://github.com/cooklang/thereciper/commit/f8b596f2f7cfcbef38d4e9355364e2541faad37b))
* recovery ([d7f538c](https://github.com/cooklang/thereciper/commit/d7f538c8002e4d7cbd8f8832717c193df31ee492))
* remove misleading comments ([3729a8d](https://github.com/cooklang/thereciper/commit/3729a8d77609ca3253abd27851fa53d122ba5816))
* review ([1529675](https://github.com/cooklang/thereciper/commit/152967561ec6ad35c90863771c279bfcf78259fe))
* review ([e5d63f2](https://github.com/cooklang/thereciper/commit/e5d63f26a665baa2241cf1ac7e81a1103300259d))
* security review ([b84f7f4](https://github.com/cooklang/thereciper/commit/b84f7f47fc1cfd1e10a31fced12f5255ff168701))
* sentry init ([1ff44b7](https://github.com/cooklang/thereciper/commit/1ff44b71eeb0cefb36fd7803b28cf4390aef7877))
* signing ([479eb78](https://github.com/cooklang/thereciper/commit/479eb782ed08bd6fca9ec6f235dbcbe726251b7b))
* sync ([fd21153](https://github.com/cooklang/thereciper/commit/fd211539db6f81bdcfbe7687f452bde73696cee4))
* sync ([c92abf4](https://github.com/cooklang/thereciper/commit/c92abf489cc328dfde7b9c8e6140d4b159353435))
* sync agent update ([3668ac8](https://github.com/cooklang/thereciper/commit/3668ac8b0b453a24c0532bc9a002db5fdbd162a8))
* sync agent update ([2d434ba](https://github.com/cooklang/thereciper/commit/2d434ba11ab3037309ef1a2efc6747097af207ef))
* version ([7aa8603](https://github.com/cooklang/thereciper/commit/7aa8603b63cd7136f143aeae25aa9cd32d2def95))
* w build ([825bbdc](https://github.com/cooklang/thereciper/commit/825bbdc577944e4378e48cb307fd8046ef507795))
* w build ([628565e](https://github.com/cooklang/thereciper/commit/628565eddc944173f7f3b75bf0c65e23473c46e7))

## [0.2.0](https://github.com/cooklang/thereciper/compare/cook-sync-v0.1.4...cook-sync-v0.2.0) (2025-09-29)


### Features

* auth login ([dd3bbe3](https://github.com/cooklang/thereciper/commit/dd3bbe3975228c3ae4ee244d4e19a6e5a23bd3ed))
* self update ([ebe7507](https://github.com/cooklang/thereciper/commit/ebe75070b6b02ff9d5d3dfaba03041c844bbddcd))
* sync working ([d8a5d75](https://github.com/cooklang/thereciper/commit/d8a5d75bfe904d1ea4a25ab5c807aa4de955a1cd))
* sync-agent ([88c3804](https://github.com/cooklang/thereciper/commit/88c3804a6200fd593c099e19c7d4259999293c3a))


### Bug Fixes

* add real dev key ([15d965b](https://github.com/cooklang/thereciper/commit/15d965beab3127337577fbc8d3765769b062fa2a))
* add real dev key ([468e393](https://github.com/cooklang/thereciper/commit/468e39365b2604a87aa7bf1953af481ff53ea19f))
* add secrets ([db02af8](https://github.com/cooklang/thereciper/commit/db02af84a5a2ef389107896b2c9dfd18b88f9482))
* clippy ([69195c8](https://github.com/cooklang/thereciper/commit/69195c85031ed18e2110b0a7582053167e41ce01))
* clippy ([af44896](https://github.com/cooklang/thereciper/commit/af448966b3ae9af4eaf05957ea6ef7895c40f8fb))
* conflict ([44d0486](https://github.com/cooklang/thereciper/commit/44d048617339c50815c36fe3911d411cd7bea44c))
* dark mode switch ([f960df6](https://github.com/cooklang/thereciper/commit/f960df6153ca17c106541c9ef320ab4767e7ae71))
* darkmode poller ([1479ce6](https://github.com/cooklang/thereciper/commit/1479ce671768f687ce2b3aa51f8c1a5447a45002))
* darkmode poller ([520cbaf](https://github.com/cooklang/thereciper/commit/520cbafbb50b804bfa0b82042c227038f35cb8ea))
* don't use settings for api ([99754ad](https://github.com/cooklang/thereciper/commit/99754ad736afca45f42be08561fe1d382dc9dbce))
* fmt ([8df4a59](https://github.com/cooklang/thereciper/commit/8df4a59225a05ca24a90e8dc3b5e4692dcad8809))
* icons ([e46a372](https://github.com/cooklang/thereciper/commit/e46a372cd6b01dc6a0349e78d1ba41b1c9f34bf1))
* icons ([5a94f19](https://github.com/cooklang/thereciper/commit/5a94f194dc1d9dc5b1ca94f0b5958d2a1dafeeb0))
* icons ([d9c3552](https://github.com/cooklang/thereciper/commit/d9c35525abcab1325c299c271b1c68e453861c77))
* logging ([a50fa7b](https://github.com/cooklang/thereciper/commit/a50fa7ba43aaa8e41c9a045458dcf784dea97980))
* no tokio runtime crash ([b2027fc](https://github.com/cooklang/thereciper/commit/b2027fc6ba57f0cf681162d9380dcd28a962fa09))
* no tokio runtime crash ([f8b596f](https://github.com/cooklang/thereciper/commit/f8b596f2f7cfcbef38d4e9355364e2541faad37b))
* recovery ([d7f538c](https://github.com/cooklang/thereciper/commit/d7f538c8002e4d7cbd8f8832717c193df31ee492))
* remove misleading comments ([3729a8d](https://github.com/cooklang/thereciper/commit/3729a8d77609ca3253abd27851fa53d122ba5816))
* review ([1529675](https://github.com/cooklang/thereciper/commit/152967561ec6ad35c90863771c279bfcf78259fe))
* review ([e5d63f2](https://github.com/cooklang/thereciper/commit/e5d63f26a665baa2241cf1ac7e81a1103300259d))
* security review ([b84f7f4](https://github.com/cooklang/thereciper/commit/b84f7f47fc1cfd1e10a31fced12f5255ff168701))
* sentry init ([1ff44b7](https://github.com/cooklang/thereciper/commit/1ff44b71eeb0cefb36fd7803b28cf4390aef7877))
* signing ([479eb78](https://github.com/cooklang/thereciper/commit/479eb782ed08bd6fca9ec6f235dbcbe726251b7b))
* sync ([fd21153](https://github.com/cooklang/thereciper/commit/fd211539db6f81bdcfbe7687f452bde73696cee4))
* sync ([c92abf4](https://github.com/cooklang/thereciper/commit/c92abf489cc328dfde7b9c8e6140d4b159353435))
* sync agent update ([3668ac8](https://github.com/cooklang/thereciper/commit/3668ac8b0b453a24c0532bc9a002db5fdbd162a8))
* sync agent update ([2d434ba](https://github.com/cooklang/thereciper/commit/2d434ba11ab3037309ef1a2efc6747097af207ef))
* w build ([825bbdc](https://github.com/cooklang/thereciper/commit/825bbdc577944e4378e48cb307fd8046ef507795))
* w build ([628565e](https://github.com/cooklang/thereciper/commit/628565eddc944173f7f3b75bf0c65e23473c46e7))

## [0.2.0](https://github.com/cooklang/thereciper/compare/cook-sync-v0.1.4...cook-sync-v0.2.0) (2025-09-26)


### Features

* auth login ([dd3bbe3](https://github.com/cooklang/thereciper/commit/dd3bbe3975228c3ae4ee244d4e19a6e5a23bd3ed))
* self update ([ebe7507](https://github.com/cooklang/thereciper/commit/ebe75070b6b02ff9d5d3dfaba03041c844bbddcd))
* sync working ([d8a5d75](https://github.com/cooklang/thereciper/commit/d8a5d75bfe904d1ea4a25ab5c807aa4de955a1cd))
* sync-agent ([88c3804](https://github.com/cooklang/thereciper/commit/88c3804a6200fd593c099e19c7d4259999293c3a))


### Bug Fixes

* add real dev key ([15d965b](https://github.com/cooklang/thereciper/commit/15d965beab3127337577fbc8d3765769b062fa2a))
* add real dev key ([468e393](https://github.com/cooklang/thereciper/commit/468e39365b2604a87aa7bf1953af481ff53ea19f))
* add secrets ([db02af8](https://github.com/cooklang/thereciper/commit/db02af84a5a2ef389107896b2c9dfd18b88f9482))
* clippy ([69195c8](https://github.com/cooklang/thereciper/commit/69195c85031ed18e2110b0a7582053167e41ce01))
* clippy ([af44896](https://github.com/cooklang/thereciper/commit/af448966b3ae9af4eaf05957ea6ef7895c40f8fb))
* conflict ([44d0486](https://github.com/cooklang/thereciper/commit/44d048617339c50815c36fe3911d411cd7bea44c))
* dark mode switch ([f960df6](https://github.com/cooklang/thereciper/commit/f960df6153ca17c106541c9ef320ab4767e7ae71))
* darkmode poller ([1479ce6](https://github.com/cooklang/thereciper/commit/1479ce671768f687ce2b3aa51f8c1a5447a45002))
* darkmode poller ([520cbaf](https://github.com/cooklang/thereciper/commit/520cbafbb50b804bfa0b82042c227038f35cb8ea))
* don't use settings for api ([99754ad](https://github.com/cooklang/thereciper/commit/99754ad736afca45f42be08561fe1d382dc9dbce))
* fmt ([8df4a59](https://github.com/cooklang/thereciper/commit/8df4a59225a05ca24a90e8dc3b5e4692dcad8809))
* icons ([e46a372](https://github.com/cooklang/thereciper/commit/e46a372cd6b01dc6a0349e78d1ba41b1c9f34bf1))
* icons ([5a94f19](https://github.com/cooklang/thereciper/commit/5a94f194dc1d9dc5b1ca94f0b5958d2a1dafeeb0))
* icons ([d9c3552](https://github.com/cooklang/thereciper/commit/d9c35525abcab1325c299c271b1c68e453861c77))
* logging ([a50fa7b](https://github.com/cooklang/thereciper/commit/a50fa7ba43aaa8e41c9a045458dcf784dea97980))
* no tokio runtime crash ([b2027fc](https://github.com/cooklang/thereciper/commit/b2027fc6ba57f0cf681162d9380dcd28a962fa09))
* no tokio runtime crash ([f8b596f](https://github.com/cooklang/thereciper/commit/f8b596f2f7cfcbef38d4e9355364e2541faad37b))
* recovery ([d7f538c](https://github.com/cooklang/thereciper/commit/d7f538c8002e4d7cbd8f8832717c193df31ee492))
* remove misleading comments ([3729a8d](https://github.com/cooklang/thereciper/commit/3729a8d77609ca3253abd27851fa53d122ba5816))
* review ([1529675](https://github.com/cooklang/thereciper/commit/152967561ec6ad35c90863771c279bfcf78259fe))
* review ([e5d63f2](https://github.com/cooklang/thereciper/commit/e5d63f26a665baa2241cf1ac7e81a1103300259d))
* security review ([b84f7f4](https://github.com/cooklang/thereciper/commit/b84f7f47fc1cfd1e10a31fced12f5255ff168701))
* sentry init ([1ff44b7](https://github.com/cooklang/thereciper/commit/1ff44b71eeb0cefb36fd7803b28cf4390aef7877))
* signing ([479eb78](https://github.com/cooklang/thereciper/commit/479eb782ed08bd6fca9ec6f235dbcbe726251b7b))
* sync ([fd21153](https://github.com/cooklang/thereciper/commit/fd211539db6f81bdcfbe7687f452bde73696cee4))
* sync ([c92abf4](https://github.com/cooklang/thereciper/commit/c92abf489cc328dfde7b9c8e6140d4b159353435))
* sync agent update ([3668ac8](https://github.com/cooklang/thereciper/commit/3668ac8b0b453a24c0532bc9a002db5fdbd162a8))
* sync agent update ([2d434ba](https://github.com/cooklang/thereciper/commit/2d434ba11ab3037309ef1a2efc6747097af207ef))
* w build ([825bbdc](https://github.com/cooklang/thereciper/commit/825bbdc577944e4378e48cb307fd8046ef507795))
* w build ([628565e](https://github.com/cooklang/thereciper/commit/628565eddc944173f7f3b75bf0c65e23473c46e7))

## [0.2.0](https://github.com/cooklang/thereciper/compare/cook-sync-v0.1.4...cook-sync-v0.2.0) (2025-09-26)


### Features

* auth login ([dd3bbe3](https://github.com/cooklang/thereciper/commit/dd3bbe3975228c3ae4ee244d4e19a6e5a23bd3ed))
* self update ([ebe7507](https://github.com/cooklang/thereciper/commit/ebe75070b6b02ff9d5d3dfaba03041c844bbddcd))
* sync working ([d8a5d75](https://github.com/cooklang/thereciper/commit/d8a5d75bfe904d1ea4a25ab5c807aa4de955a1cd))
* sync-agent ([88c3804](https://github.com/cooklang/thereciper/commit/88c3804a6200fd593c099e19c7d4259999293c3a))


### Bug Fixes

* add real dev key ([15d965b](https://github.com/cooklang/thereciper/commit/15d965beab3127337577fbc8d3765769b062fa2a))
* add real dev key ([468e393](https://github.com/cooklang/thereciper/commit/468e39365b2604a87aa7bf1953af481ff53ea19f))
* add secrets ([db02af8](https://github.com/cooklang/thereciper/commit/db02af84a5a2ef389107896b2c9dfd18b88f9482))
* clippy ([69195c8](https://github.com/cooklang/thereciper/commit/69195c85031ed18e2110b0a7582053167e41ce01))
* clippy ([af44896](https://github.com/cooklang/thereciper/commit/af448966b3ae9af4eaf05957ea6ef7895c40f8fb))
* conflict ([44d0486](https://github.com/cooklang/thereciper/commit/44d048617339c50815c36fe3911d411cd7bea44c))
* dark mode switch ([f960df6](https://github.com/cooklang/thereciper/commit/f960df6153ca17c106541c9ef320ab4767e7ae71))
* darkmode poller ([1479ce6](https://github.com/cooklang/thereciper/commit/1479ce671768f687ce2b3aa51f8c1a5447a45002))
* darkmode poller ([520cbaf](https://github.com/cooklang/thereciper/commit/520cbafbb50b804bfa0b82042c227038f35cb8ea))
* don't use settings for api ([99754ad](https://github.com/cooklang/thereciper/commit/99754ad736afca45f42be08561fe1d382dc9dbce))
* fmt ([8df4a59](https://github.com/cooklang/thereciper/commit/8df4a59225a05ca24a90e8dc3b5e4692dcad8809))
* icons ([e46a372](https://github.com/cooklang/thereciper/commit/e46a372cd6b01dc6a0349e78d1ba41b1c9f34bf1))
* icons ([5a94f19](https://github.com/cooklang/thereciper/commit/5a94f194dc1d9dc5b1ca94f0b5958d2a1dafeeb0))
* icons ([d9c3552](https://github.com/cooklang/thereciper/commit/d9c35525abcab1325c299c271b1c68e453861c77))
* logging ([a50fa7b](https://github.com/cooklang/thereciper/commit/a50fa7ba43aaa8e41c9a045458dcf784dea97980))
* no tokio runtime crash ([b2027fc](https://github.com/cooklang/thereciper/commit/b2027fc6ba57f0cf681162d9380dcd28a962fa09))
* no tokio runtime crash ([f8b596f](https://github.com/cooklang/thereciper/commit/f8b596f2f7cfcbef38d4e9355364e2541faad37b))
* recovery ([d7f538c](https://github.com/cooklang/thereciper/commit/d7f538c8002e4d7cbd8f8832717c193df31ee492))
* remove misleading comments ([3729a8d](https://github.com/cooklang/thereciper/commit/3729a8d77609ca3253abd27851fa53d122ba5816))
* review ([1529675](https://github.com/cooklang/thereciper/commit/152967561ec6ad35c90863771c279bfcf78259fe))
* review ([e5d63f2](https://github.com/cooklang/thereciper/commit/e5d63f26a665baa2241cf1ac7e81a1103300259d))
* security review ([b84f7f4](https://github.com/cooklang/thereciper/commit/b84f7f47fc1cfd1e10a31fced12f5255ff168701))
* sentry init ([1ff44b7](https://github.com/cooklang/thereciper/commit/1ff44b71eeb0cefb36fd7803b28cf4390aef7877))
* signing ([479eb78](https://github.com/cooklang/thereciper/commit/479eb782ed08bd6fca9ec6f235dbcbe726251b7b))
* sync ([fd21153](https://github.com/cooklang/thereciper/commit/fd211539db6f81bdcfbe7687f452bde73696cee4))
* sync ([c92abf4](https://github.com/cooklang/thereciper/commit/c92abf489cc328dfde7b9c8e6140d4b159353435))
* sync agent update ([3668ac8](https://github.com/cooklang/thereciper/commit/3668ac8b0b453a24c0532bc9a002db5fdbd162a8))
* sync agent update ([2d434ba](https://github.com/cooklang/thereciper/commit/2d434ba11ab3037309ef1a2efc6747097af207ef))
* w build ([825bbdc](https://github.com/cooklang/thereciper/commit/825bbdc577944e4378e48cb307fd8046ef507795))
* w build ([628565e](https://github.com/cooklang/thereciper/commit/628565eddc944173f7f3b75bf0c65e23473c46e7))
