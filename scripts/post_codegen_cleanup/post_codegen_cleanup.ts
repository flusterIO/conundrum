import path from "path";
import fs from "fs";
import { postCodeGenCleanupSwift } from "./cleanup_by_file/conundrum_lang_swift";
import { postCodeGenCleanupSwiftPackage } from "./cleanup_by_file/conundrum_swift_package";
import { cleanupConundrumTSCodegen } from "./cleanup_by_file/conundrum_ts";
import { flattenXcframeworkHeaders } from "./cleanup_by_file/xcframework_headers";

const conundrumSwift = path.resolve(
    __dirname,
    "../../packages/swift/conundrum_swift/ConundrumSwift/Sources/ConundrumSwift/conundrum_lang.swift",
);

const conundrumSwiftPackage = path.resolve(
    __dirname,
    "../../packages/swift/conundrum_swift/ConundrumSwift/Package.swift",
);

const conundrumXcframework = path.resolve(
    __dirname,
    "../../packages/swift/conundrum_swift/ConundrumSwift/Conundrum.xcframework",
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
    flattenXcframeworkHeaders(conundrumXcframework);
};

/** Only the typeshare output, for docgen, which regenerates that file but not the Swift ones. */
export const postCodeGenCleanupTypescript = () => {
    writeFile(conundrumTS, cleanupConundrumTSCodegen);
};

// The Swift cleanups aren't idempotent, so only clean what was
// just regenerated: `--ts-only` after docgen's typeshare, everything after a Swift build.
if (process.argv.includes("--ts-only")) {
    postCodeGenCleanupTypescript();
} else {
    postCodeGenCleanup();
}
