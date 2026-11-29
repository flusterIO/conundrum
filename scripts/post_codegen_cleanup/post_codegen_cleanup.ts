import path from "path";
import fs from "fs";
import { postCodeGenCleanupSwift } from "./cleanup_by_file/conundrum_lang_swift";
import { cleanupConundrumTSCodegen } from "./cleanup_by_file/conundrum_ts";

const conundrumSwift = path.resolve(
    __dirname,
    "../../packages/swift/conundrum_swift/ConundrumSwift/Sources/ConundrumSwift/conundrum_lang.swift",
);

const conundrumTS = path.resolve(
    __dirname,
    "../../packages/typescript/conundrum_ts/src/code_gen/typeshare/conundrum.ts",
);

export const postCodeGenCleanup = () => {
    fs.writeFileSync(
        conundrumSwift,
        postCodeGenCleanupSwift(
            fs.readFileSync(conundrumSwift, { encoding: "utf-8" }),
        ),
    );
    fs.writeFileSync(
        conundrumTS,
        cleanupConundrumTSCodegen(
            fs.readFileSync(conundrumSwift, { encoding: "utf-8" }),
        ),
    );
};

postCodeGenCleanup();
