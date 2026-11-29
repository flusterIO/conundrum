import {
    execReplacer,
    execReplacers,
    Replacer,
} from "../cleanup_utils/exec_replacer";

const replacers: Replacer[] = [
    {
        query: "public enum SizableOption {",
        dontPanicIfExists: ["public enum SizableOption: Codable {"],
        replaceWith: "public enum SizableOption: Codable {",
    },
    {
        query: "public struct DocumentSpan {",
        dontPanicIfExists: ["public struct DocumentSpan: Codable {"],
        replaceWith: "public struct DocumentSpan: Codable {",
    },
    {
        query: "public struct ConundrumError {",
        dontPanicIfExists: ["public struct ConundrumError: Codable {"],
        replaceWith: "public struct ConundrumError: Codable {",
    },
    {
        query: "public enum ConundrumErrorVariant: Swift.Error {",
        dontPanicIfExists: [
            "public enum ConundrumErrorVariant: Swift.Error, Codable {",
        ],
        replaceWith: "public enum ConundrumErrorVariant: Swift.Error, Codable {",
    },
    {
        query: "public enum ConundrumErrorPurpose {",
        dontPanicIfExists: ["public enum ConundrumErrorPurpose: Codable {"],
        replaceWith: "public enum ConundrumErrorPurpose: Codable {",
    },
    {
        query: "public enum SupportedCodeBlockSyntax {",
        dontPanicIfExists: ["public enum SupportedCodeBlockSyntax: Codable {"],
        replaceWith: "public enum SupportedCodeBlockSyntax: Codable {",
    },
    {
        query: "public enum SupportedCodeBlockTheme {",
        dontPanicIfExists: [
            "public enum SupportedCodeBlockTheme: String, Codable, CaseIterable {",
        ],
        replaceWith:
            "public enum SupportedCodeBlockTheme: String, Codable, CaseIterable {",
    },
    {
        query: "public enum AnyComponentKey {",
        dontPanicIfExists: ["public enum AnyComponentKey: Codable {"],
        replaceWith: "public enum AnyComponentKey: Codable {",
    },
    {
        query: "public enum AutoInsertedComponentName {",
        dontPanicIfExists: ["public enum AutoInsertedComponentName: Codable {"],
        replaceWith: "public enum AutoInsertedComponentName: Codable {",
    },
    {
        query: "public enum EmbeddableComponentId {",
        dontPanicIfExists: ["public enum EmbeddableComponentId: Codable {"],
        replaceWith: "public enum EmbeddableComponentId: Codable {",
    },
    {
        query: "public enum WebGlueCodeGeneralFiles {",
        dontPanicIfExists: ["public enum WebGlueCodeGeneralFiles: Codable {"],
        replaceWith: "public enum WebGlueCodeGeneralFiles: Codable {",
    },
    {
        query: "public enum MarkdownElementGlueKey {",
        dontPanicIfExists: ["public enum MarkdownElementGlueKey: Codable {"],
        replaceWith: "public enum MarkdownElementGlueKey: Codable {",
    },
    {
        query: "public enum DocumentationComponentName {",
        dontPanicIfExists: ["public enum DocumentationComponentName: Codable {"],
        replaceWith: "public enum DocumentationComponentName: Codable {",
    },
    {
        query: "public struct RenderedFootnoteResult {",
        dontPanicIfExists: ["public struct RenderedFootnoteResult: Codable {"],
        replaceWith: "public struct RenderedFootnoteResult: Codable {",
    },
    {
        query: "public enum CdrmEnvVariable {",
        dontPanicIfExists: ["public enum CdrmEnvVariable: Codable {"],
        replaceWith: "public enum CdrmEnvVariable: Codable {",
    },
    {
        query: "public enum EmbeddableComponentName {",
        dontPanicIfExists: ["public enum EmbeddableComponentName: Codable {"],
        replaceWith: "public enum EmbeddableComponentName: Codable {",
    },

    {
        query: "public enum AnyComponentName {",
        dontPanicIfExists: ["public enum AnyComponentName: Codable {"],
        replaceWith: "public enum AnyComponentName: Codable {",
    },
];

export const postCodeGenCleanupSwift = (content: string): string => {
    return execReplacers(content, replacers);
};
