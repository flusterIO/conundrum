// Checks a packed npm tarball before it's published, so a broken package never reaches npm.
//
//   node verify_tarball.mjs <package.json from the tarball> <file listing from `tar -tzf`>
//
// Fails when the tarball:
//   - is marked private, or has a name npm won't accept;
//   - still has workspace:, link: or file: dependencies (they only resolve in this repo);
//   - is missing any file its main, module, types or exports point to.

import { readFileSync } from "node:fs";

const [manifestPath, listingPath] = process.argv.slice(2);
const manifest = JSON.parse(readFileSync(manifestPath, "utf8"));
const files = new Set(
    readFileSync(listingPath, "utf8")
        .split("\n")
        .filter(Boolean)
        .map((line) => line.replace(/^package\//, "")),
);
const problems = [];

if (manifest.private) problems.push(`"private": true is set`);
if (!manifest.version) problems.push(`there's no "version"`);
if (manifest.name !== manifest.name.toLowerCase()) {
    problems.push(`npm doesn't accept capital letters in new package names: ${manifest.name}`);
}

for (const field of ["dependencies", "peerDependencies", "optionalDependencies"]) {
    for (const [dependency, spec] of Object.entries(manifest[field] ?? {})) {
        if (/^(workspace|link|file):/.test(spec)) {
            problems.push(`${field}.${dependency} is "${spec}", which only resolves inside this repo`);
        }
    }
}

/** Every file path in an exports-style value. */
function targets(value) {
    if (typeof value === "string") return [value];
    if (value && typeof value === "object") return Object.values(value).flatMap(targets);
    return [];
}

const referenced = [manifest.main, manifest.module, manifest.types, ...targets(manifest.exports)]
    .filter((target) => typeof target === "string" && !target.includes("*"))
    .map((target) => target.replace(/^\.\//, ""));
for (const target of new Set(referenced)) {
    if (!files.has(target)) problems.push(`${target} is referenced but isn't in the package`);
}

if (problems.length > 0) {
    console.error(`${manifest.name}@${manifest.version} isn't ready to publish:`);
    for (const problem of problems) console.error(`  - ${problem}`);
    process.exit(1);
}
console.log(`  ${files.size} files, every entry point present.`);
