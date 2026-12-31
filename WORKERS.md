# Maintaining the Workers fork

The adapter supports one Laravel release line at a time. The active release is Laravel 0.7 on `workers/0.7`. The `workers/0.3` and `workers/0.2` branches and their release tags remain available for pinned applications. Keep Cloudflare bindings and deployment code in the adapter. When upstream adopts an equivalent fix, remove the corresponding fork patch on the next upgrade.

## Upgrade Laravel

1. Fetch `0.x` from [the upstream framework](https://github.com/laravel/rust-framework) and choose an exact commit on the supported release line.
2. Open a PR into the corresponding Workers release branch that merges the chosen upstream commit. Resolve any conflicts and run the relevant native framework tests. Record the upstream commit in the fork release.
3. Tag the fork candidate as `workers-v<laravel-version>.<revision>` and use its full commit SHA in an [adapter PR](https://github.com/bosunski/laravel-workers-adapter). The adapter PR runs the Wasm build and local workerd checks. Release the adapter only when that PR passes. Keep published tags fixed.
4. Publish the fork release with its upstream commit and link to it from the adapter release. Keep the prior adapter release and pin available for rollback.

The first maintained release tracks upstream commit [`eb0a7abd`](https://github.com/laravel/rust-framework/commit/eb0a7abda9bb998232ab8f8dc0c409dfa711f904). The [adapter release guide](https://github.com/bosunski/laravel-workers-adapter/blob/main/RELEASING.md) documents how to validate and publish that pair.
