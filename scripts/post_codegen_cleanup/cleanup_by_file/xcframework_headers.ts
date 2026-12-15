import path from "path";
import fs from "fs";

// cargo-swift puts each slice's FFI headers and module map in `headers/<xcframework name>/`.
// Swift only looks for module maps directly in a header search path, so the bindings fail with
// "cannot find 'RustBuffer' in scope". Moving them up into `headers/` fixes it.
export const flattenXcframeworkHeaders = (xcframework: string): void => {
    if (!fs.existsSync(xcframework)) return;
    for (const slice of fs.readdirSync(xcframework, { withFileTypes: true })) {
        if (!slice.isDirectory()) continue;
        const headers = ["headers", "Headers"]
            .map((name) => path.join(xcframework, slice.name, name))
            .find((dir) => fs.existsSync(dir));
        if (!headers) continue;
        for (const nested of fs.readdirSync(headers, { withFileTypes: true })) {
            if (!nested.isDirectory()) continue;
            const dir = path.join(headers, nested.name);
            if (!fs.existsSync(path.join(dir, "module.modulemap"))) continue;
            for (const file of fs.readdirSync(dir)) {
                fs.renameSync(path.join(dir, file), path.join(headers, file));
            }
            fs.rmdirSync(dir);
        }
    }
};
