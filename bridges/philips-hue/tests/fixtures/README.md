# Hue image contract

Run `python3 bridges/philips-hue/tests/fixtures/check_hue_image.py <image>` from the repository root after building `hue-node:baseline` as described in the migration quickstart. The temporary broker and Hue API stub do not publish host ports.

The script captures two active instances and a disabled instance, discovery and flattening, command acknowledgments, wrong-instance and unknown-light rejection, manual refresh, and HTTP CORS and health across broker loss. The Node tests cover cancellation of superseded discovery, shutdown cancellation, and configured polling.

Candidate-specific cases to exercise through Cargo:

- Resolve `CONFIG_FILE` before `--config`, then `config/config.yml`; load process variables before `.env`. Parse `config-compatibility.yml` without changing the types of its empty strings, aliases, or fractional intervals.
- A rejected SUBACK or a partially accepted batch leaves `/readyz` at 503; all command filters must succeed before it returns 200. With every instance disabled, an established broker connection alone is sufficient.
- Starting a newer write to the same light cancels the previous request and its follow-up refresh; a newer refresh supersedes the older discovery.
