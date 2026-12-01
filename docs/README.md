# Bridge guides

- [AdGuard Home](bridges/adguardhome/getting-started.md)
- [Display](bridges/display/getting-started.md)
- [Home Connect](bridges/homeconnect/getting-started.md)
- [Landroid](bridges/landroid/getting-started.md)
- [Modbus](bridges/modbus/getting-started.md)
- [Philips Hue](bridges/philips-hue/getting-started.md)
- [Ping](bridges/ping/getting-started.md)
- [PocketBase](bridges/pocketbase/getting-started.md)
- [Roborock](bridges/roborock/getting-started.md)
- [WLED](bridges/wled/getting-started.md)

Install guide tooling with `pnpm --dir docs install --frozen-lockfile`. To preview a guide, run `pnpm --dir docs dev ping` and open `/ping/getting-started` on the dev server. Build every guide with `pnpm --dir docs build`. Guide sources live under `docs/bridges/<slug>/`; the public entry point is `/<slug>/getting-started`. The assembled Pages site redirects legacy `/<slug>/` URLs to the new entry point.

See [development](development.md) for contributor tooling.

[Maintainer notes](maintainers/) contain bridge-specific security and contributor guidance. [Imported specs and initial designs](../.specify/bridges/) are kept separately.
