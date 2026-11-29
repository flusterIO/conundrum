import { z } from "zod";
import { aiNotepadSchema } from "./repeated_schemas/ai_notepad";
// import { UserWorkspace } from "../../code_gen/typeshare_db/conundrum_db";

export const userWorkspaceSchema = z
    .object({
        root: z.string(),
        label: z.string().nullable(),
        respect_gitignore: z.boolean(),
        ignore_hidden: z.boolean(),
        resource_dir: z.string().optional().default("/resources"),
        ctime: z.string(),
    })
    .merge(aiNotepadSchema);
