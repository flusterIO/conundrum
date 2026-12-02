import path from "path";
import fs from "fs";
import { postCodeGenCleanupSwift } from "./cleanup_by_file/conundrum_lang_swift";
import { postCodeGenCleanupSwiftPackage } from "./cleanup_by_file/conundrum_swift_package";
import { cleanupConundrumTSCodegen } from "./cleanup_by_file/conundrum_ts";

const conundrumSwift = path.resolve(
    __dirname,
    "../../packages/swift/conundrum_swift/ConundrumSwift/Sources/ConundrumSwift/conundrum_lang.swift",
);

const conundrumSwiftPackage = path.resolve(
    __dirname,
    "../../packages/swift/conundrum_swift/ConundrumSwift/Package.swift",
);

const conundrumTS = path.resolve(
    __dirname,
    "../../packages/typescript/conundrum_ts/src/code_gen/typeshare/conundrum.ts",
);

const writeFile = (fp: string, cleanup: (s: string) => string): void => {
    fs.writeFileSync(fp, cleanup(fs.readFileSync(fp, { encoding: "utf-8" })));
};

export const postCodeGenCleanup = () => {
    writeFile(conundrumSwift, postCodeGenCleanupSwift);
    writeFile(conundrumSwiftPackage, postCodeGenCleanupSwiftPackage);
    writeFile(conundrumTS, cleanupConundrumTSCodegen);
};

/** Only the typeshare output, for docgen, which regenerates that file but not the Swift ones. */
export const postCodeGenCleanupTypescript = () => {
    writeFile(conundrumTS, cleanupConundrumTSCodegen);
};

// The cleanups aren't idempotent (headers are prepended each run), so only clean what was
// just regenerated: `--ts-only` after docgen's typeshare, everything after a Swift build.
if (process.argv.includes("--ts-only")) {
    postCodeGenCleanupTypescript();
} else {
    postCodeGenCleanup();
}
