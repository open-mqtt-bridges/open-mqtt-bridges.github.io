# Changelog

## Unreleased

- Replace the Node runtime with Rust while preserving YAML configuration, MQTT topics, and HTTP health.
- Preserve `/readyz` and its requirement that the current broker session acknowledge every active command subscription.
- Carry forward the legacy dependency refresh and shared configuration and MQTT setup; the Rust binary now owns both boundaries.

## 1.0.3

### Patch Changes

- [#45](https://github.com/open-mqtt-bridges/philips-hue/pull/45) [`b1b4bfa`](https://github.com/open-mqtt-bridges/philips-hue/commit/b1b4bfa1ae349de9f68392e448a80e2dee245c20) Thanks [@tobiaswaelde](https://github.com/tobiaswaelde)! - Remove unused npm and its bundled vulnerable dependencies from the runtime container image.

## 1.0.2

### Patch Changes

- Report the released package version in container health responses and reject stale versions in CI.

## 1.0.1

### Patch Changes

- [#41](https://github.com/open-mqtt-bridges/philips-hue/pull/41) [`5bbed11`](https://github.com/open-mqtt-bridges/philips-hue/commit/5bbed117aa5ac353680ca949315d4e3cec5dc604) Thanks [@tobiaswaelde](https://github.com/tobiaswaelde)! - Update compatible runtime dependencies and remediate vulnerable transitive tooling while preserving the existing MQTT and configuration contracts.

## 1.0.0

### Major Changes

- [#32](https://github.com/tobiaswaelde/hue-mqtt-bridge/pull/32) [`137423e`](https://github.com/tobiaswaelde/hue-mqtt-bridge/commit/137423ec807905cf0c9b40d96349c50d341d6cb2) Thanks [@tobiaswaelde](https://github.com/tobiaswaelde)! - Update stable dependencies and security fixes, and move development, CI, and application images to Node.js 26 LTS. Application container runtimes use Node.js 26; published library and VS Code host compatibility is preserved. TypeScript 7 builds use the TypeScript 6 compatibility API for lint and test tooling.

  Refresh compatible transitive security fixes without forcing incompatible Minimatch or Glob major versions into their upstream consumers.

## 0.1.1

### Patch Changes

- [`97574aa`](https://github.com/tobiaswaelde/hue-mqtt-bridge/commit/97574aa9517997c22a6cf11f73213b7e1e85bb62) Thanks [@tobiaswaelde](https://github.com/tobiaswaelde)! - Update development dependencies and patch vulnerable transitive dependencies.

## 0.1.0

### Minor Changes

- [`1fce655`](https://github.com/tobiaswaelde/hue-mqtt-bridge/commit/1fce6550328523ffaf6a90752f33345c2e792c52) Thanks [@tobiaswaelde](https://github.com/tobiaswaelde)! - Initial NestJS Hue MQTT bridge with multi-instance configuration, Docker, and VitePress documentation.

### Patch Changes

- [`b29c9ee`](https://github.com/tobiaswaelde/hue-mqtt-bridge/commit/b29c9ee58bac5df44ea63bb7ad09ed07dbc7ef26) Thanks [@tobiaswaelde](https://github.com/tobiaswaelde)! - Discover Hue lights automatically and publish their state through a structured MQTT topic tree.

Previous Node releases used Changesets.
