# Monorepo To-Do

1. Migrate the docs script to the monorepo. Currently Fluster is embedding some of the docs so it's using the docgen crate in the Fluster repo to embed the docs, but this should definitely be moved to this repo and cleaned up **significantly**.
2. Completely decouple the build script from Fluster. Currently it still depends on the `scripts/post_cross_language_modifications.ts` file. This should be pretty easy to clean up, just deleting the stuff from the the opposing package in each script and executing them selectively in the appropriate places.
