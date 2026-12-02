import { execReplacers, Replacer } from "../cleanup_utils/exec_replacer";

// cargo-swift regenerates ConundrumSwift/Package.swift on every build. The Rust crate depends on
// `system-configuration` (through reqwest), so anything linking the package also needs Apple's
// SystemConfiguration framework, or the app fails to link with `_SCDynamicStore…` /
// `_SCNetwork…` undefined symbols.
const replacers: Replacer[] = [
    {
        query: `            name: "ConundrumSwift",
            dependencies: [
                .target(name: "Conundrum")
            ]
        ),`,
        dontPanicIfExists: ['.linkedFramework("SystemConfiguration")'],
        replaceWith: `            name: "ConundrumSwift",
            dependencies: [
                .target(name: "Conundrum")
            ],
            linkerSettings: [
                .linkedFramework("SystemConfiguration")
            ]
        ),`,
    },
];

export const postCodeGenCleanupSwiftPackage = (content: string): string => {
    const cleaned = execReplacers(content, replacers);
    if (!cleaned.includes('.linkedFramework("SystemConfiguration")')) {
        throw new Error(
            "Couldn't add SystemConfiguration to ConundrumSwift/Package.swift: cargo-swift's output format changed.",
        );
    }
    return cleaned;
};
